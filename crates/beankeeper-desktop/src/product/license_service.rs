//! Which license issuer deployment Desktop may contact, resolved once per request.
//!
//! The process environment is read in exactly one place,
//! [`LicenseServiceSettings::from_process`], and parsed into types there. The
//! pure [`TryFrom`] conversion then decides the endpoint, so the CI guard is
//! testable without touching the network or the process environment.

use std::{ffi::OsStr, fmt, str::FromStr};

use super::{ProductError, activation::service_url::LicenseServiceUrl};

/// Runtime selection of the license issuer deployment.
const ENVIRONMENT_VAR: &str = "BEANKEEPER_LICENSE_ENVIRONMENT";
/// Runtime override of the license service origin.
const SERVICE_URL_VAR: &str = "BEANKEEPER_LICENSE_SERVICE_URL";
/// Set to `true` by GitHub on every Actions runner.
const GITHUB_ACTIONS_VAR: &str = "GITHUB_ACTIONS";

/// A Govcraft license issuer deployment.
///
/// Production issues real trials and licenses. Staging signs with its own
/// keys, which release builds never trust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LicenseEnvironment {
    Production,
    Staging,
}

impl LicenseEnvironment {
    const ALL: [Self; 2] = [Self::Production, Self::Staging];

    /// The issuer host for this deployment.
    #[must_use]
    pub const fn host(self) -> &'static str {
        match self {
            Self::Production => "license.beankeeper.govcraft.ai",
            Self::Staging => "license-staging.beankeeper.govcraft.ai",
        }
    }

    /// The HTTPS origin for this deployment.
    #[must_use]
    pub const fn origin(self) -> &'static str {
        match self {
            Self::Production => "https://license.beankeeper.govcraft.ai",
            Self::Staging => "https://license-staging.beankeeper.govcraft.ai",
        }
    }

    /// The deployment served from `host`, if it is a known issuer host.
    #[must_use]
    pub fn from_host(host: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|environment| environment.host().eq_ignore_ascii_case(host))
    }
}

impl fmt::Display for LicenseEnvironment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Production => "production",
            Self::Staging => "staging",
        })
    }
}

impl FromStr for LicenseEnvironment {
    type Err = ProductError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "production" => Ok(Self::Production),
            "staging" => Ok(Self::Staging),
            _ => Err(ProductError::LicenseEnvironmentInvalid),
        }
    }
}

impl TryFrom<LicenseEnvironment> for LicenseServiceUrl {
    type Error = ProductError;

    fn try_from(environment: LicenseEnvironment) -> Result<Self, Self::Error> {
        environment.origin().parse()
    }
}

/// The automation, if any, running this process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::product) enum Runner {
    GitHubActions,
    Unattributed,
}

impl From<Option<&OsStr>> for Runner {
    /// Interprets the value of `GITHUB_ACTIONS`.
    fn from(value: Option<&OsStr>) -> Self {
        if value == Some(OsStr::new("true")) {
            Self::GitHubActions
        } else {
            Self::Unattributed
        }
    }
}

/// Why Desktop refused to contact the production license service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductionRefusal {
    /// `BEANKEEPER_LICENSE_ENVIRONMENT=staging` was selected.
    StagingSelected,
    /// A GitHub Actions runner did not explicitly select production.
    GitHubActions,
}

impl fmt::Display for ProductionRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StagingSelected => write!(
                f,
                "{ENVIRONMENT_VAR}=staging does not allow the production license service. \
                 Point {SERVICE_URL_VAR} at staging or a local test service."
            ),
            Self::GitHubActions => write!(
                f,
                "Desktop does not contact the production license service from GitHub Actions. \
                 Set {ENVIRONMENT_VAR}=staging for tests, or {ENVIRONMENT_VAR}=production to use \
                 real licenses."
            ),
        }
    }
}

/// Typed license service inputs, parsed once from the process environment.
pub(in crate::product) struct LicenseServiceSettings {
    /// `BEANKEEPER_LICENSE_ENVIRONMENT`, when set.
    pub(in crate::product) selected: Option<LicenseEnvironment>,
    /// The automation detected from `GITHUB_ACTIONS`.
    pub(in crate::product) runner: Runner,
    /// `BEANKEEPER_LICENSE_SERVICE_URL`, when set.
    pub(in crate::product) configured: Option<LicenseServiceUrl>,
    /// The origin compiled into a release build.
    pub(in crate::product) embedded: Option<LicenseServiceUrl>,
}

impl LicenseServiceSettings {
    /// The only place license service configuration leaves the environment.
    ///
    /// # Errors
    /// Returns a named error for an unknown environment or an invalid URL.
    pub(in crate::product) fn from_process() -> Result<Self, ProductError> {
        let nonempty = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        Ok(Self {
            selected: nonempty(ENVIRONMENT_VAR)
                .map(|value| value.parse())
                .transpose()?,
            runner: Runner::from(std::env::var_os(GITHUB_ACTIONS_VAR).as_deref()),
            configured: nonempty(SERVICE_URL_VAR)
                .map(|value| value.parse())
                .transpose()?,
            embedded: super::embedded_license_trust()
                .service_url
                .map(str::parse)
                .transpose()?,
        })
    }

    /// The deployment that may not be contacted, and why.
    fn refusal(&self) -> Option<ProductionRefusal> {
        match (self.selected, self.runner) {
            (Some(LicenseEnvironment::Staging), _) => Some(ProductionRefusal::StagingSelected),
            (None, Runner::GitHubActions) => Some(ProductionRefusal::GitHubActions),
            (Some(LicenseEnvironment::Production), _) | (None, Runner::Unattributed) => None,
        }
    }
}

impl TryFrom<LicenseServiceSettings> for LicenseServiceUrl {
    type Error = ProductError;

    /// An explicit URL wins. Selecting staging defaults to the staging origin;
    /// otherwise the compiled-in origin applies. The production origin is
    /// refused when staging is selected or GitHub Actions did not opt in.
    fn try_from(settings: LicenseServiceSettings) -> Result<Self, Self::Error> {
        let refusal = settings.refusal();
        let fallback = match settings.selected {
            Some(LicenseEnvironment::Staging) => Some(Self::try_from(LicenseEnvironment::Staging)?),
            Some(LicenseEnvironment::Production) | None => settings.embedded,
        };
        let url = settings
            .configured
            .or(fallback)
            .ok_or(ProductError::ServiceUrlMissing)?;
        match (url.environment(), refusal) {
            (Some(LicenseEnvironment::Production), Some(reason)) => {
                Err(ProductError::ProductionLicenseServiceRefused(reason))
            }
            _ => Ok(url),
        }
    }
}

impl LicenseServiceUrl {
    /// Resolve the license service for one network request.
    ///
    /// # Errors
    /// Returns named configuration errors, including the production refusal.
    pub(in crate::product) fn from_process() -> Result<Self, ProductError> {
        LicenseServiceSettings::from_process()?.try_into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const PRODUCTION: LicenseEnvironment = LicenseEnvironment::Production;
    const STAGING: LicenseEnvironment = LicenseEnvironment::Staging;

    fn settings(
        selected: Option<LicenseEnvironment>,
        runner: Runner,
        configured: Option<&str>,
        embedded: Option<&str>,
    ) -> Result<LicenseServiceSettings, ProductError> {
        Ok(LicenseServiceSettings {
            selected,
            runner,
            configured: configured.map(str::parse).transpose()?,
            embedded: embedded.map(str::parse).transpose()?,
        })
    }

    fn resolve(
        selected: Option<LicenseEnvironment>,
        runner: Runner,
        configured: Option<&str>,
        embedded: Option<&str>,
    ) -> Result<Option<LicenseEnvironment>, ProductError> {
        LicenseServiceUrl::try_from(settings(selected, runner, configured, embedded)?)
            .map(|url| url.environment())
    }

    #[test]
    fn environment_round_trips_through_its_text_form() -> TestResult {
        for environment in LicenseEnvironment::ALL {
            assert_eq!(
                environment.to_string().parse::<LicenseEnvironment>()?,
                environment
            );
            assert_eq!(
                environment.origin(),
                format!("https://{}", environment.host())
            );
            assert_eq!(
                LicenseServiceUrl::try_from(environment)?.environment(),
                Some(environment)
            );
        }
        for invalid in ["", "prod", "Staging", "staging ", "test"] {
            assert!(matches!(
                invalid.parse::<LicenseEnvironment>(),
                Err(ProductError::LicenseEnvironmentInvalid)
            ));
        }
        Ok(())
    }

    #[test]
    fn classifies_issuer_hosts_without_matching_lookalikes() -> TestResult {
        for (url, expected) in [
            ("https://license.beankeeper.govcraft.ai", Some(PRODUCTION)),
            (
                "https://LICENSE.beankeeper.govcraft.ai:8443/x",
                Some(PRODUCTION),
            ),
            (
                "https://license-staging.beankeeper.govcraft.ai/",
                Some(STAGING),
            ),
            ("https://license.beankeeper.govcraft.ai.example.com", None),
            ("https://beankeeper.govcraft.ai", None),
            ("http://127.0.0.1:8080", None),
        ] {
            assert_eq!(
                url.parse::<LicenseServiceUrl>()?.environment(),
                expected,
                "{url}"
            );
        }
        Ok(())
    }

    #[test]
    fn owners_keep_the_compiled_or_configured_service() -> TestResult {
        let owner = Runner::Unattributed;
        let prod = Some(PRODUCTION.origin());
        assert_eq!(resolve(None, owner, None, prod)?, Some(PRODUCTION));
        assert_eq!(
            resolve(Some(PRODUCTION), owner, None, prod)?,
            Some(PRODUCTION)
        );
        assert_eq!(
            resolve(None, owner, Some(STAGING.origin()), prod)?,
            Some(STAGING)
        );
        assert_eq!(
            resolve(None, owner, Some("http://127.0.0.1:1"), prod)?,
            None
        );
        assert!(matches!(
            resolve(None, owner, None, None),
            Err(ProductError::ServiceUrlMissing)
        ));
        Ok(())
    }

    #[test]
    fn github_actions_refuses_production_unless_explicitly_selected() -> TestResult {
        let ci = Runner::GitHubActions;
        let prod = Some(PRODUCTION.origin());
        for (configured, embedded) in [(None, prod), (prod, None), (prod, Some(STAGING.origin()))] {
            assert!(matches!(
                resolve(None, ci, configured, embedded),
                Err(ProductError::ProductionLicenseServiceRefused(
                    ProductionRefusal::GitHubActions
                ))
            ));
        }
        assert_eq!(resolve(Some(PRODUCTION), ci, None, prod)?, Some(PRODUCTION));
        assert_eq!(
            resolve(None, ci, Some(STAGING.origin()), prod)?,
            Some(STAGING)
        );
        assert_eq!(resolve(None, ci, Some("http://127.0.0.1:1"), prod)?, None);
        // Unbaked debug builds still make no request at all.
        assert!(matches!(
            resolve(None, ci, None, None),
            Err(ProductError::ServiceUrlMissing)
        ));
        Ok(())
    }

    #[test]
    fn staging_selects_staging_and_refuses_production_everywhere() -> TestResult {
        let prod = Some(PRODUCTION.origin());
        for runner in [Runner::GitHubActions, Runner::Unattributed] {
            assert_eq!(resolve(Some(STAGING), runner, None, prod)?, Some(STAGING));
            assert_eq!(resolve(Some(STAGING), runner, None, None)?, Some(STAGING));
            assert_eq!(
                resolve(Some(STAGING), runner, Some("http://127.0.0.1:1"), prod)?,
                None
            );
            assert!(matches!(
                resolve(Some(STAGING), runner, prod, prod),
                Err(ProductError::ProductionLicenseServiceRefused(
                    ProductionRefusal::StagingSelected
                ))
            ));
        }
        Ok(())
    }

    #[test]
    fn detects_github_actions_only_from_its_documented_value() {
        assert_eq!(
            Runner::from(Some(OsStr::new("true"))),
            Runner::GitHubActions
        );
        for value in [None, Some(""), Some("false"), Some("1"), Some("TRUE")] {
            assert_eq!(Runner::from(value.map(OsStr::new)), Runner::Unattributed);
        }
    }

    #[test]
    fn committed_trust_matches_each_environment_and_never_overlaps() -> TestResult {
        let release: serde_json::Value =
            serde_json::from_str(include_str!("../../../../packaging/license-embed.json"))?;
        assert_eq!(release["service_url"], PRODUCTION.origin());
        let staging: serde_json::Map<String, serde_json::Value> = serde_json::from_str(
            include_str!("../../../../packaging/license-staging-keys.json"),
        )?;
        let production = release["public_keys"]
            .as_object()
            .ok_or("release public_keys must be an object")?;
        assert!(!staging.is_empty() && !production.is_empty());
        for (id, key) in &staging {
            assert!(!production.contains_key(id), "{id}");
            assert!(!production.values().any(|value| value == key), "{id}");
        }
        crate::license::TrustedKeys::from_json(include_bytes!(
            "../../../../packaging/license-staging-keys.json"
        ))?;
        Ok(())
    }
}
