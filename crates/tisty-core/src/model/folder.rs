use serde::{Deserialize, Serialize};
use ulid::Ulid;

pub type FolderId = Ulid;
pub type DocId = Ulid;

/// A move past this depth is refused while projecting, not only while writing, so two machines that
/// disagree would build different trees from one log. Raising it raises SCHEMA_VERSION with it.
pub const DEEPEST: usize = 6;

/// The limit a move written before `DEEPER_FROM` was held to, so it lands or not as it did then.
pub const DEEPEST_BEFORE: usize = 4;

/// Longer than this and the name stops fitting the rail it is read from.
pub const FOLDER_NAME_AT_MOST: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: FolderId,
    pub name: String,
    pub order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<FolderId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
    /// Whoever last made, named, moved or archived it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placed_by: Option<crate::event::DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub computer: Option<crate::event::DeviceId>,
}

impl Folder {
    pub fn new(id: FolderId, name: impl Into<String>, order: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            order: order.into(),
            parent: None,
            icon: None,
            color: None,
            archived: false,
            placed_by: None,
            computer: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flagged {
    pub at: jiff::Timestamp,
    pub by: crate::event::DeviceId,
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    /// One of `FLAG_REASONS`, kept as written so a reason a later build adds still reads here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlaggedIdea {
    pub idea: crate::event::Idea,
    pub mark: Flagged,
}

pub const FLAG_REASONS: [&str; 6] = [
    "duplicate_of",
    "moved",
    "superseded",
    "wrong",
    "obsolete",
    "scratch",
];

pub fn reason_points_elsewhere(reason: &str) -> bool {
    matches!(reason, "duplicate_of" | "moved" | "superseded")
}

/// Kept apart from `Kept`, which reaches the window and the parcel: the person never sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentNote {
    pub print: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    pub at: jiff::Timestamp,
    pub by: crate::event::DeviceId,
}

/// Kept apart from `Kept` too, so no reader of the document mistakes it for the approved text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposed {
    pub body: String,
    pub print: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    pub at: jiff::Timestamp,
    pub by: crate::event::DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drafted {
    pub made: crate::event::DraftMade,
    pub print: String,
    pub at: jiff::Timestamp,
    pub by: crate::event::DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

/// The proposal an approved text came from: shown while the approved text is still `print`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Came {
    pub print: String,
    pub at: jiff::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Compacted {
    pub at: jiff::Timestamp,
    pub by: crate::event::DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

impl Compacted {
    pub fn still_last(&self, body: &str) -> bool {
        self.print.as_deref() == Some(crate::attach::printed(body.as_bytes()).as_str())
    }

    /// Going back past it, however many writes later, takes the compaction back too.
    pub fn undone_by(&self, now: &str, put_back: &str) -> bool {
        self.still_last(now)
            || self.before.as_deref() == Some(crate::attach::printed(put_back.as_bytes()).as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub id: DocId,
    pub file: String,
    pub order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print: Option<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub told: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrote: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_by: Option<crate::event::DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrote_by: Option<crate::event::DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrote_via: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub born_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_by: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub guest: bool,
    /// Sown as Tisty's own guide: a copy of it, or of anything signed with Tisty's name, never is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sown: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sown_print: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<FolderId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_of: Option<DocId>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<crate::model::Tag>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flagged: Option<Flagged>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ideas_flagged: Vec<FlaggedIdea>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub brainstorm: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub diary: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compacted: Option<Compacted>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_was: Option<Vec<String>>,
    /// The AGENTS root and the folder names it sat under when deleting that folder lifted it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifted_from: Option<(FolderId, Vec<String>)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_of: Option<crate::model::TaskId>,
    /// The step whose page this is, hung under its task's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_of: Option<crate::model::StepId>,
    /// The task its `with_task:` line names, which it is put away with once that task is closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_task: Option<crate::model::TaskId>,
    /// When that line last changed what it names, not when a body saying the same was read again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_task_at: Option<jiff::Timestamp>,
    /// The task the person's own hand confirmed it goes with, so a line put back later is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_task_agreed: Option<crate::model::TaskId>,
    /// The language its body says it is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// The anchor of the languages it is one of; the anchor itself names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation_of: Option<DocId>,
    /// When it joined them, which decides who keeps a language two of them say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined: Option<jiff::Timestamp>,
    /// The `translationKey:` it came in with, so a language brought in later finds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited: Option<crate::event::Edited>,
    /// The print the person last wrote by hand, and who did: the only words an agent's file may take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreed_by: Option<crate::event::DeviceId>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub agreed_knowing: bool,
    /// Whoever last put it where it is: made, moved, archived or brought back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placed_by: Option<crate::event::DeviceId>,
}

#[cfg(test)]
#[path = "folder_test.rs"]
mod tests;
