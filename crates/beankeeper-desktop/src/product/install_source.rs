//! Where an installation came from, recorded once and sent with the trial request.
//!
//! The channel is attribution only. It is a closed set shared with the license
//! service, so an unrecognized value becomes [`Channel::Other`] rather than an
//! error or free text, and it never carries personal data.

use std::{borrow::Cow, fmt, io, path::Path};

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use secrecy::ExposeSecret;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    license::{LicenseError, SaveMode, write_private},
    private_file::PrivateFile,
};

const FILE: &str = "install-source.json";
const RECORD_LIMIT: usize = 1024;

/// The channel a person followed to install Beankeeper.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Channel {
    Direct,
    X,
    HackerNews,
    Reddit,
    Github,
    Glama,
    McpDirectory,
    ClaudeDirectory,
    Friend,
    Other,
}

impl Channel {
    /// Every channel, in wire-name order.
    pub const ALL: [Self; 10] = [
        Self::Direct,
        Self::X,
        Self::HackerNews,
        Self::Reddit,
        Self::Github,
        Self::Glama,
        Self::McpDirectory,
        Self::ClaudeDirectory,
        Self::Friend,
        Self::Other,
    ];

    /// The `snake_case` name shared with the license service.
    #[must_use]
    pub const fn wire_name(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::X => "x",
            Self::HackerNews => "hacker_news",
            Self::Reddit => "reddit",
            Self::Github => "github",
            Self::Glama => "glama",
            Self::McpDirectory => "mcp_directory",
            Self::ClaudeDirectory => "claude_directory",
            Self::Friend => "friend",
            Self::Other => "other",
        }
    }
}

impl From<&str> for Channel {
    /// Total over all input: trims, ignores case, accepts hyphens for
    /// underscores, and maps anything unrecognized to [`Channel::Other`].
    fn from(value: &str) -> Self {
        let normalized = value.trim().to_ascii_lowercase().replace('-', "_");
        Self::ALL
            .into_iter()
            .find(|channel| channel.wire_name() == normalized)
            .unwrap_or(Self::Other)
    }
}

impl fmt::Display for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.wire_name())
    }
}

impl Serialize for Channel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.wire_name())
    }
}

impl<'de> Deserialize<'de> for Channel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Cow::<'de, str>::deserialize(deserializer).map(|value| Self::from(value.as_ref()))
    }
}

impl JsonSchema for Channel {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "Channel".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "description": "Where the person found Beankeeper. Known values: direct, x, hacker_news, reddit, github, glama, mcp_directory, claude_directory, friend. Anything else is recorded as other."
        })
    }
}

/// The first recorded channel, stored beside the machine token.
#[derive(Debug, Deserialize, Serialize)]
struct InstallSource {
    channel: Channel,
}

/// Whether [`record`] stored the channel or kept an earlier one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FirstTouch {
    Recorded,
    AlreadyStored,
}

/// Store `channel` unless this installation already recorded one.
///
/// # Errors
/// Returns file errors other than an existing record.
pub(crate) fn record(state: &Path, channel: Channel) -> io::Result<FirstTouch> {
    let bytes = serde_json::to_vec(&InstallSource { channel }).map_err(io::Error::other)?;
    match write_private(&bytes, &state.join(FILE), SaveMode::Create) {
        Ok(()) => Ok(FirstTouch::Recorded),
        Err(LicenseError::Io(error)) if error.kind() == io::ErrorKind::AlreadyExists => {
            Ok(FirstTouch::AlreadyStored)
        }
        Err(LicenseError::Io(error)) => Err(error),
        Err(error) => Err(io::Error::other(error.to_string())),
    }
}

/// Store a channel chosen at a setup boundary. Attribution never blocks setup,
/// so a storage failure is reported on stderr and otherwise ignored.
pub(crate) fn record_at_setup(state: &Path, channel: Option<Channel>) {
    if let Some(channel) = channel
        && let Err(error) = record(state, channel)
    {
        eprintln!("Desktop could not save where it was installed from: {error}");
    }
}

/// The recorded channel, if any.
///
/// # Errors
/// Returns file errors other than a missing record, or invalid record data.
pub(crate) fn load(state: &Path) -> io::Result<Option<Channel>> {
    let file = match PrivateFile::open(&state.join(FILE)) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let bytes = file.read_bytes(RECORD_LIMIT)?;
    serde_json::from_slice::<InstallSource>(bytes.expose_secret())
        .map(|record| Some(record.channel))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_names_round_trip_through_display_and_serde() -> Result<(), serde_json::Error> {
        for channel in Channel::ALL {
            assert_eq!(Channel::from(channel.to_string().as_str()), channel);
            let json = serde_json::to_string(&channel)?;
            assert_eq!(json, format!("\"{}\"", channel.wire_name()));
            assert_eq!(serde_json::from_str::<Channel>(&json)?, channel);
        }
        Ok(())
    }

    #[test]
    fn parsing_accepts_hyphens_case_and_whitespace() {
        assert_eq!(Channel::from("hacker-news"), Channel::HackerNews);
        assert_eq!(Channel::from("  Hacker_News\n"), Channel::HackerNews);
        assert_eq!(Channel::from("MCP-Directory"), Channel::McpDirectory);
        assert_eq!(Channel::from("Claude-Directory"), Channel::ClaudeDirectory);
        assert_eq!(Channel::from("X"), Channel::X);
        assert_eq!(Channel::from("GitHub"), Channel::Github);
    }

    #[test]
    fn unknown_values_become_other() -> Result<(), serde_json::Error> {
        for value in ["", "twitter", "my friend Sam", "x.com", "hacker news"] {
            assert_eq!(Channel::from(value), Channel::Other);
        }
        assert_eq!(
            serde_json::from_str::<Channel>("\"newsletter\"")?,
            Channel::Other
        );
        assert!(serde_json::from_str::<Channel>("7").is_err());
        Ok(())
    }

    #[test]
    fn first_touch_wins_and_survives_reruns() -> Result<(), Box<dyn std::error::Error>> {
        let state = tempfile::tempdir()?;
        let nested = state.path().join("beankeeper-desktop");
        assert_eq!(load(&nested)?, None);
        assert_eq!(record(&nested, Channel::Reddit)?, FirstTouch::Recorded);
        assert_eq!(record(&nested, Channel::X)?, FirstTouch::AlreadyStored);
        record_at_setup(&nested, Some(Channel::Glama));
        record_at_setup(&nested, None);
        assert_eq!(load(&nested)?, Some(Channel::Reddit));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(nested.join(FILE))?.permissions().mode() & 0o777,
                0o600
            );
        }
        Ok(())
    }
}
