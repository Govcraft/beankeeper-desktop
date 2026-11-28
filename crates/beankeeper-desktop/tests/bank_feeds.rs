//! Desktop bank feed ownership and discovery over the real CLI and MCP router.

pub mod common;

use beankeeper::types::{AccountType, Currency};
use beankeeper_cli::{
    db::{
        self, CreateAccountParams,
        bank_feed::{self, ConnectArgs, PlaidEnvironment},
    },
    identity::{Admin, Granted},
};
use common::{Ledger, Server, TestResult, rpc, token};
use serde_json::json;

fn account(ledger: &Ledger) -> TestResult {
    let db = ledger.db()?;
    Granted::<Admin>::with_db(&db, ledger.owner(), |grant| {
        db::create_account(
            grant,
            &CreateAccountParams {
                company_slug: &"acme".parse()?,
                code: "1000",
                name: "Checking",
                account_type: AccountType::Asset,
                default_tax_category: None,
            },
        )
    })?;
    Ok(())
}

#[test]
fn desktop_agents_discover_refresh_without_owner_controls() -> TestResult {
    let ledger = Ledger::new()?;
    account(&ledger)?;
    let company = "acme".parse()?;
    let db = ledger.db()?;
    let feed = bank_feed::connect(
        &db,
        ledger.owner(),
        &company,
        &ConnectArgs {
            account: "1000".parse()?,
            provider_account: "private-fixture-id".parse()?,
            currency: Currency::USD,
            environment: PlaidEnvironment::Sandbox,
        },
    )?;

    let writer = token(&ledger.writer)?;
    let reader = token(&ledger.reader)?;
    let mut server = Server::start(&ledger, &["serve"], None)?;
    server.initialize(Some(writer))?;
    for (bearer, can_sync) in [(writer, true), (reader, false)] {
        let listed = rpc(server.request("tools/list", json!({}), Some(bearer))?)?;
        let listed = listed["result"]["tools"]
            .as_array()
            .ok_or("missing tools")?;
        let has = |name| listed.iter().any(|tool| tool["name"] == name);
        assert_eq!(has("bank_feed_sync"), can_sync);
        assert!(has("bank_feed_connections"));
        assert!(!has("bank_feed_connect"));
        assert!(!has("bank_feed_disconnect"));
    }

    let request = json!({
        "name": "bank_feed_connections",
        "arguments": {"company":"acme"},
    });
    let directory = rpc(server.request("tools/call", request, Some(writer))?)?;
    assert_eq!(
        directory["result"]["structuredContent"]["connections"][0]["id"],
        json!(feed.id())
    );
    assert!(!directory.to_string().contains("private-fixture-id"));

    let sync = json!({
        "name": "bank_feed_sync",
        "arguments": {"company":"acme", "feed": feed.id()},
    });
    let denied = rpc(server.request("tools/call", sync.clone(), Some(reader))?)?;
    assert_eq!(denied["result"]["isError"], true);
    let unconfigured = rpc(server.request("tools/call", sync, Some(writer))?)?;
    assert_eq!(unconfigured["result"]["isError"], true);
    assert!(
        unconfigured
            .to_string()
            .contains("bank provider credentials")
    );
    let count: i64 = db
        .read()
        .query_row("SELECT COUNT(*) FROM bank_feed_items", [], |row| row.get(0))?;
    assert_eq!(count, 0);
    Ok(())
}

#[test]
fn owner_authorization_rejects_invalid_secret_files_before_mapping() -> TestResult {
    let ledger = Ledger::new()?;
    account(&ledger)?;
    ledger.enable_browser_review()?;
    let input = ledger.path.with_extension("plaid-fixture");
    std::fs::write(
        &input,
        r#"{"access_token":"do-not-print", "extra":"invalid fixture"}"#,
    )?;
    beankeeper_desktop::setup::keychain::restrict_file(&input)?;
    let output = ledger
        .command()
        .args([
            "--company",
            "acme",
            "bank-feed",
            "authorize",
            "--account",
            "1000",
            "--provider-account",
            "private-fixture-id",
            "--currency",
            "USD",
            "--credentials-file",
        ])
        .arg(&input)
        .output()?;
    let diagnostic = String::from_utf8(output.stderr)?;
    assert!(!output.status.success());
    assert!(
        diagnostic.contains("bank provider credentials"),
        "{diagnostic}"
    );
    assert!(!diagnostic.contains("do-not-print"));
    let db = ledger.db()?;
    let count: i64 =
        db.read()
            .query_row("SELECT COUNT(*) FROM bank_feed_connections", [], |row| {
                row.get(0)
            })?;
    assert_eq!(count, 0);
    Ok(())
}
