//! What a command answers instead of doing what it was asked: a code the page words, and maybe a name.

use tisty_core::api::tasks::capture;
use tisty_core::witness::{self, Fact, channel};

/// A refusal the person could not have caused by asking for something ordinary: it says the store
/// and the window disagree, and that is worth a line in a log somebody will send us.
const TELLS_OF_TROUBLE: &[&str] = &[
    "noSuchDoc",
    "noSuchTask",
    "deleteRefused",
    "storeNewer",
    "otherStore",
    "restoredApart",
    "wouldReset",
    "syncLater",
    "settingsUnreadable",
    "saveLate",
];

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Refusal {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landed: Option<u64>,
}

/// What every command answers: its result, or the refusal the page words.
pub type Answer<T> = std::result::Result<T, Refusal>;

pub fn blamed(channel: &'static str, said: &'static str, error: tisty_core::Error) -> Refusal {
    witness::error(channel, said, &error.told());
    match error {
        tisty_core::Error::UnsupportedVersion { .. } => Refusal::of("storeNewer"),
        tisty_core::Error::BehindAPeer { device, .. } => Refusal::about("writesBehind", device),
        tisty_core::Error::NotKeptBefore { why } => Refusal::about("notKeptBefore", why),
        other => Refusal::about("internalNamed", other.to_string()),
    }
}

/// What a caller words its own way still says plainly that this machine is behind another.
pub fn or_behind(error: &tisty_core::Error, otherwise: Refusal) -> Refusal {
    match error {
        tisty_core::Error::BehindAPeer { device, .. } => {
            Refusal::about("writesBehind", device.clone())
        }
        _ => otherwise,
    }
}

impl Refusal {
    pub fn of(code: &'static str) -> Self {
        Self::told(code, None)
    }

    pub fn about(code: &'static str, name: impl Into<String>) -> Self {
        Self::told(code, Some(name.into()))
    }

    /// The name is left out on purpose: it carries what the person wrote, and this file is meant
    /// to be shared.
    pub fn told(code: &'static str, name: Option<String>) -> Self {
        let facts = [("code", Fact::Code(code))];
        if TELLS_OF_TROUBLE.contains(&code) {
            witness::warn(channel::WINDOW, "the window was refused", &facts);
        } else {
            witness::trace(channel::WINDOW, "the window was refused", &facts);
        }
        Self {
            code,
            name,
            print: None,
            landed: None,
        }
    }

    pub fn with_print(self, print: String) -> Self {
        Self {
            print: Some(print),
            ..self
        }
    }

    pub fn with_landed(self, landed: Option<u64>) -> Self {
        Self { landed, ..self }
    }
}

impl From<capture::Rejected> for Refusal {
    fn from(rejected: capture::Rejected) -> Self {
        use tisty_core::api::tasks::capture::Rejected;
        match rejected {
            Rejected::Untitled => Refusal::of("untitled"),
            Rejected::EndedAlready => Refusal::of("pastEnd"),
            Rejected::NoSuchList(name) => Refusal::about("noSuchList", name),
            Rejected::ArchivedList(name) => Refusal::about("archivedList", name),
            Rejected::AmbiguousList(name) => Refusal::about("ambiguousList", name),
        }
    }
}

impl From<tisty_core::Error> for Refusal {
    fn from(error: tisty_core::Error) -> Self {
        blamed(channel::WINDOW, "a command could not finish", error)
    }
}
