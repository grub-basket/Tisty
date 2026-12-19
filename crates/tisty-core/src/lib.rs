// Every write outside the store itself goes through `Pen`; tests keep the store's own calls.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub mod address;
pub mod agent;
pub mod agents;
pub mod answering;
pub mod api;
mod applying;
pub mod arriving;
pub(crate) mod assistant_notes;
pub mod attach;
pub(crate) mod attached_text;
pub mod backup;
pub mod beside;
pub mod brainstorm;
pub mod brainsty;
pub mod bug_report;
pub mod cache;
pub(crate) mod calendar;
pub mod called;
pub mod capture;
pub(crate) mod closing;
pub mod config;
pub mod counting;
pub mod crossing;
pub(crate) mod dated;
pub mod diary;
pub mod diary_day;
pub(crate) mod diary_page;
pub mod docs;
mod door;
pub(crate) mod doubled;
pub(crate) mod dressing;
pub mod event;
pub(crate) mod forgotten;
mod growing;
pub(crate) mod guarded;
pub mod guide_seal;
pub mod herald;
pub mod history;
pub mod holes;
pub(crate) mod hook_meter;
pub mod hook_ran;
pub mod hook_runs;
pub mod hook_table;
pub mod i18n;
pub(crate) mod ics;
pub(crate) mod joining;
pub mod keepers;
pub mod kinds;
pub mod lately;
pub(crate) mod layered;
pub mod lcs;
pub mod leaving_word;
pub mod left_behind;
pub mod linked;
pub mod links;
pub mod local_git;
pub mod machine;
mod masked;
pub mod mending;
pub mod merge;
pub mod model;
pub(crate) mod mother;
pub mod moved;
pub mod moving;
pub mod news;
pub mod opened;
pub mod order;
pub(crate) mod out_of_sight;
pub mod own_store;
pub mod pace;
pub mod paged;
pub mod parcel;
pub mod parting;
mod parts;
pub mod paths;
pub mod pen;
pub mod person;
pub(crate) mod places;
pub mod platform;
pub mod policy;
pub mod processes;
pub(crate) mod record_link;
pub mod refs;
pub mod relay;
mod repeating;
pub(crate) mod review;
pub mod round;
pub mod seal;
pub(crate) mod search;
pub(crate) mod seats;
pub(crate) mod secrets_out;
pub mod series;
pub mod shape;
pub(crate) mod share_ways;
mod shelving;
pub mod signed_parcel;
pub mod signing;
pub mod skill_runs;
pub mod speaking;
pub mod stages;
pub mod standing;
pub mod state;
pub mod step_pages;
pub(crate) mod stirring;
pub mod store;
pub mod story;
pub mod tagging;
pub mod task_docs;
pub mod task_front;
pub mod task_state;
pub mod text;
pub mod tidy;
pub mod tips;
pub(crate) mod tongues;
pub mod trash;
pub mod turned;
pub mod undo;
pub mod untouched;
pub(crate) mod unvouched;
pub(crate) mod up_next;
pub mod view;
pub mod vouched;
pub mod witness;

use tisty_platform::{Current, Facts};

pub use applying::Named;
pub use config::Config;
pub use event::{DeviceId, DeviceKind, Event, Op};
pub use model::{
    DateSpec, List, ListId, LogEntry, LogId, Priority, Reading, Status, Step, StepId, Tag, Task,
    TaskId,
};

pub use door::AGENTS_WIDER_FROM;
pub use paths::Paths;
pub use pen::Pen;
pub use refs::Ref;
pub use state::State;
pub use store::Store;
pub use undo::{inverse, inverse_all};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn released(said: &str) -> Option<(u64, u64, u64, bool)> {
    let said = said.split('+').next()?;
    let (core, finished) = match said.split_once('-') {
        Some((core, _)) => (core, false),
        None => (said, true),
    };
    let mut parts = core.split('.');
    let mut next = || parts.next()?.parse().ok();
    Some((next()?, next()?, next()?, finished))
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error(
        "Tisty could not move your data out of AppData, so it stayed closed to keep the old copy safe: {0}. Close every other Tisty and open it again."
    )]
    StoreNotMoved(String),
    #[error("{0} points outside the store")]
    OutsideTheStore(String),
    #[error("{0} does not hold what its name says it holds")]
    NotForAnAgent(String),
    #[error("{0} is not a Tisty parcel")]
    NotAParcel(String),
    #[error("that parcel was written by a newer Tisty (version {0})")]
    ParcelNewer(u32),
    #[error("that parcel is locked: it was made to be carried to another machine of its own")]
    ParcelLocked,
    #[error("that is not the number this parcel was locked with")]
    WrongNumber,
    #[error("that parcel opened, and then came apart: it did not arrive whole")]
    ParcelTorn,
    #[error(
        "that parcel was locked and carries no signature, so only you can say whether you locked it"
    )]
    ParcelAsksIfMine,
    #[error(
        "that parcel was signed by {print}, and this Tisty has no phrase to tell whether that is you"
    )]
    ParcelSignedBy {
        root: String,
        print: String,
        name: Option<String>,
    },
    #[error("there is not enough room to open that here: it needs {needs} and {free} is free")]
    NoRoom { needs: u64, free: u64 },
    #[error("there is nothing here to carry out")]
    NothingToCarry,
    #[error("a folder called {0} is already there, and an export writes a new one")]
    AlreadyTakenOut(String),
    #[error("that backup belongs to another store ({theirs})")]
    OtherStore { theirs: String },

    #[error("the backup is larger than Tisty will carry")]
    TooBig,
    #[error("that file is {bytes} bytes and the limit is {limit}")]
    AttachmentTooBig { bytes: u64, limit: u64 },
    #[error("that document is {bytes} bytes and the limit is {limit}")]
    DocumentTooBig { bytes: u64, limit: u64 },
    #[error("that text is {bytes} bytes and the limit is {limit}")]
    TextTooLong { bytes: u64, limit: u64 },
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("line {line} of {} is damaged: {source}", within_the_store(file))]
    MalformedEvent {
        file: String,
        line: usize,
        source: serde_json::Error,
    },
    #[error(
        "{} holds {found} events, not what it was closed with: it arrived incomplete",
        within_the_store(file)
    )]
    TruncatedSegment {
        file: String,
        found: usize,
        declared: Option<usize>,
    },
    #[error("the last line of {} is still being written", within_the_store(file))]
    TornTail { file: String },
    #[error("segment {number:06} of {device} is missing: that slice of history is not here")]
    MissingSegment { number: usize, device: String },
    #[error(
        "event schema version {version}, written by {device}, is newer than this build understands: update Tisty on this machine before going on, or reading half of it would lose work"
    )]
    UnsupportedVersion { version: u32, device: String },
    #[error(
        "{device} writes with a newer Tisty (event schema {version}), so this one writes nothing until it is updated: update Tisty on this machine"
    )]
    BehindAPeer { version: u32, device: String },
    #[error(
        "Tisty could not keep a copy of your tasks and documents before their first change to the new way of writing them, so nothing was written: {why}"
    )]
    NotKeptBefore { why: String },
    #[error("another tisty process is using this device's store")]
    AlreadyRunning,
    #[error("could not determine the home directory")]
    NoHomeDirectory,
    #[error("config parse error: {0}")]
    ConfigParse(#[from] toml::de::Error),
    #[error("config write error: {0}")]
    ConfigWrite(#[from] toml::ser::Error),
    #[error("invalid tag: {0}")]
    Tag(#[from] model::InvalidTag),
    #[error("invalid priority: {0}")]
    Priority(#[from] model::InvalidPriority),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Said as the device and the segment alone: the folder above them is the person's account.
fn within_the_store(file: &str) -> String {
    let at = std::path::Path::new(file);
    let named = |one: Option<&std::path::Path>| {
        one.and_then(std::path::Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
    };
    match (named(at.parent()), named(Some(at))) {
        (Some(device), Some(segment)) => format!("{device}/{segment}"),
        (None, Some(segment)) => segment,
        _ => "a segment".into(),
    }
}

impl Error {
    /// A file another program holds: replacing one it shares for reading is refused as access denied.
    pub fn held_open(&self) -> bool {
        matches!(self, Error::Io(e) if Current::LOCKS_OPEN_FILES && matches!(e.raw_os_error(), Some(5 | 32 | 33)))
    }

    pub fn coded(&self) -> &'static str {
        match self {
            Error::Io(_) => "io",
            Error::StoreNotMoved(_) => "storeNotMoved",
            Error::OutsideTheStore(_) => "outsideTheStore",
            Error::NotForAnAgent(_) => "notForAnAgent",
            Error::NotAParcel(_) => "notAParcel",
            Error::ParcelNewer(_) => "parcelNewer",
            Error::ParcelLocked => "parcelLocked",
            Error::WrongNumber => "wrongNumber",
            Error::ParcelTorn => "parcelTorn",
            Error::ParcelAsksIfMine => "parcelAsksIfMine",
            Error::ParcelSignedBy { .. } => "parcelSignedBy",
            Error::NoRoom { .. } => "noRoom",
            Error::NothingToCarry => "nothingToCarry",
            Error::AlreadyTakenOut(_) => "alreadyTakenOut",
            Error::OtherStore { .. } => "otherStore",
            Error::TooBig => "tooBig",
            Error::AttachmentTooBig { .. } => "attachmentTooBig",
            Error::DocumentTooBig { .. } => "documentTooBig",
            Error::TextTooLong { .. } => "textTooLong",
            Error::Json(_) => "json",
            Error::MalformedEvent { .. } => "malformedEvent",
            Error::TruncatedSegment { .. } => "truncatedSegment",
            Error::TornTail { .. } => "tornTail",
            Error::MissingSegment { .. } => "missingSegment",
            Error::UnsupportedVersion { .. } => "unsupportedVersion",
            Error::BehindAPeer { .. } => "behindAPeer",
            Error::NotKeptBefore { .. } => "notKeptBefore",
            Error::AlreadyRunning => "alreadyRunning",
            Error::NoHomeDirectory => "noHomeDirectory",
            Error::ConfigParse(_) => "configParse",
            Error::ConfigWrite(_) => "configWrite",
            Error::Tag(_) => "badTag",
            Error::Priority(_) => "badPriority",
        }
    }

    pub fn told(&self) -> Vec<(&'static str, witness::Fact)> {
        use witness::Fact;
        let mut facts = vec![("code", Fact::Code(self.coded()))];
        match self {
            Error::Io(e) => facts.push(("why", Fact::Why(e.to_string()))),
            Error::StoreNotMoved(why) => facts.push(("why", Fact::Why(why.clone()))),
            Error::ConfigParse(e) => facts.push(("why", Fact::Why(e.to_string()))),
            Error::ConfigWrite(e) => facts.push(("why", Fact::Why(e.to_string()))),
            Error::OtherStore { theirs } => facts.push(("theirs", Fact::Id(theirs.clone()))),
            Error::MalformedEvent { file, line, .. } => {
                facts.push(("file", Fact::Path(file.into())));
                facts.push(("line", Fact::Count(*line)));
            }
            Error::TornTail { file } => facts.push(("file", Fact::Path(file.into()))),
            Error::TruncatedSegment { file, found, .. } => {
                facts.push(("file", Fact::Path(file.into())));
                facts.push(("found", Fact::Count(*found)));
            }
            Error::MissingSegment { number, device } => {
                facts.push(("number", Fact::Count(*number)));
                facts.push(("device", Fact::Id(device.clone())));
            }
            Error::UnsupportedVersion { version, device }
            | Error::BehindAPeer { version, device } => {
                facts.push(("version", Fact::Count(*version as usize)));
                facts.push(("device", Fact::Id(device.clone())));
            }
            Error::NotKeptBefore { why } => facts.push(("why", Fact::Why(why.clone()))),
            Error::AttachmentTooBig { bytes, limit } => {
                facts.push(("bytes", Fact::Bytes(*bytes)));
                facts.push(("limit", Fact::Bytes(*limit)));
            }
            _ => {}
        }
        facts
    }
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

#[cfg(test)]
#[path = "sixteen_test.rs"]
mod sixteen;
