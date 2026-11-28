//! Desktop-owned Plaid credentials, scoped to one ledger and feed.

use std::{fs, path::PathBuf};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use beankeeper_cli::{
    cli::Cli,
    db::{
        Actor, Db,
        bank_feed::{
            self, ConnectArgs, FeedConnectionId, FeedError, PlaidCredentialSource, PlaidCredentials,
        },
        companies::CompanySlug,
    },
    error::CliError,
    identity,
    mcp::LedgerTarget,
    passphrase::resolve_passphrase,
};
use clap::Args;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};

use crate::{
    DesktopError,
    backups::LocalBackups,
    instance::BooksPath,
    private_file::{BEARER_FILE_LIMIT, PrivateFile},
    service,
    setup::{self, OwnerCredential},
};

const KEYRING_SERVICE: &str = "beankeeper-desktop-plaid";
const CREDENTIALS_FILE_LIMIT: usize = 16 * 1024;

/// Arguments for the local owner's Plaid authorization command.
#[derive(Args)]
pub struct AuthorizeOptions {
    /// Private JSON with the Plaid client ID, secret and Item access token.
    #[arg(long, value_name = "PRIVATE_FILE")]
    credentials_file: PathBuf,
    #[command(flatten)]
    mapping: ConnectArgs,
}

#[derive(Clone)]
pub(crate) struct NativePlaidCredentials {
    books: BooksPath,
}

impl From<BooksPath> for NativePlaidCredentials {
    fn from(books: BooksPath) -> Self {
        Self { books }
    }
}

impl NativePlaidCredentials {
    fn entry(
        &self,
        company: &CompanySlug,
        feed: &FeedConnectionId,
    ) -> Result<keyring::Entry, FeedError> {
        let digest = Sha256::digest(self.books.as_ref().as_os_str().as_encoded_bytes());
        let digest = URL_SAFE_NO_PAD.encode(digest);
        let account = format!("{digest}:{company}:{feed}");
        keyring::Entry::new(KEYRING_SERVICE, &account).map_err(|_| FeedError::InvalidCredentials)
    }

    fn store(
        &self,
        company: &CompanySlug,
        feed: &FeedConnectionId,
        credentials: &SecretString,
    ) -> Result<(), FeedError> {
        self.entry(company, feed)?
            .set_password(credentials.expose_secret())
            .map_err(|_| FeedError::InvalidCredentials)
    }
}

impl PlaidCredentialSource for NativePlaidCredentials {
    fn credentials(
        &self,
        company: &CompanySlug,
        feed: &FeedConnectionId,
    ) -> Result<PlaidCredentials, FeedError> {
        let value = self
            .entry(company, feed)?
            .get_password()
            .map_err(|error| match error {
                keyring::Error::NoEntry => FeedError::MissingCredentials,
                _ => FeedError::InvalidCredentials,
            })?;
        PlaidCredentials::try_from(&SecretString::from(value))
    }
}

fn owner(db: &Db, books: &BooksPath) -> Result<Actor, CliError> {
    let credential = PrivateFile::open(&books.as_ref().with_extension("owner-token"))
        .and_then(|input| input.read_secret(BEARER_FILE_LIMIT))
        .map_err(|_| {
            CliError::Unauthorized(
                "read the private Desktop owner credential before authorizing a feed".into(),
            )
        })?;
    let verified = identity::verify(db.read(), credential.expose_secret().trim())?;
    let verified = OwnerCredential::try_from(verified)?;
    Actor::try_from(verified).map_err(|error| CliError::General(error.to_string()))
}

/// Let the local owner map a Plaid account and authorize its native credential.
///
/// # Errors
/// Returns a ledger authorization, storage or private credential error.
pub fn authorize(
    mut cli: Cli,
    options: &AuthorizeOptions,
    use_managed_books: bool,
) -> Result<(), DesktopError> {
    if use_managed_books
        && let Some(books) =
            service::managed_books().map_err(|error| DesktopError::Service(Box::new(error)))?
    {
        cli.db = books;
    }
    cli.db = fs::canonicalize(&cli.db)?;
    let _guard =
        setup::stored_passphrase(&mut cli).map_err(|error| DesktopError::Setup(Box::new(error)))?;
    let key = resolve_passphrase(
        cli.passphrase.passphrase_fd,
        cli.passphrase.passphrase_file.as_deref(),
        false,
    )?;
    let books = BooksPath::try_from(cli.db.as_path())?;
    let db = LocalBackups::new(books.clone(), key).open_protected(LedgerTarget::default())?;
    let actor = owner(&db, &books)?;
    let company = cli
        .company
        .as_ref()
        .ok_or_else(|| CliError::Usage("provide --company to authorize a bank feed".into()))?;
    let credentials =
        PrivateFile::open(&options.credentials_file)?.read_secret(CREDENTIALS_FILE_LIMIT)?;
    PlaidCredentials::try_from(&credentials).map_err(CliError::from)?;
    let store = NativePlaidCredentials::from(books);
    let feed = bank_feed::connect(&db, &actor, company, &options.mapping)?;
    store
        .store(company, feed.id(), &credentials)
        .map_err(CliError::from)?;
    if cli.is_json() {
        println!(
            "{}",
            serde_json::to_string(&feed).map_err(|error| CliError::General(error.to_string()))?
        );
    } else {
        println!("Authorized bank feed {} for {company}.", feed.id());
    }
    Ok(())
}
