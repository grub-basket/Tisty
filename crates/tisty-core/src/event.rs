mod draft;
mod layer;
mod names;
mod op;
mod words;

pub use crate::guarded::Guarding;
pub use draft::{Draft, DraftFile, DraftHook, DraftId, DraftMade};
pub use layer::{Layer, written_between};
pub use names::{KNOWN_OPS, RETIRED_OPS};
pub use op::{
    ALIAS_AT_MOST, Body, DeviceKind, DocAdd, Edited, Filed, Flag, FolderAdd, Gist, Held, Idea,
    ListAdd, LogAdd, LogEdit, Look, Mark, NAME_AT_MOST, Name, Op, PageChange, Paged, Proposal,
    RecordAdd, Remembered, Restage, Said, Signature, StepAdd, StepDrop, StepRef, StepReorder,
    StepText, Stitch, TaskAdd, TaskMove, TaskPatch, Tongue,
};
pub use words::{Handing, Resolve};

use serde::{Deserialize, Serialize};
use ulid::Ulid;

pub const SCHEMA_VERSION: u32 = 20;

pub const SIGNED_FROM: u32 = 16;

pub const SEALED_FROM: u32 = 17;

pub const DEEPER_FROM: u32 = 19;

/// From this schema a task written on reads as an index over its steps' pages.
pub const LAYERED_FROM: u32 = 20;

const _: () = assert!(
    SCHEMA_VERSION >= LAYERED_FROM
        && LAYERED_FROM > DEEPER_FROM
        && DEEPER_FROM >= SEALED_FROM
        && SEALED_FROM >= SIGNED_FROM
);

pub fn layered_at(version: u32) -> bool {
    version >= LAYERED_FROM
}

pub fn deepest_for(version: u32) -> usize {
    if version >= DEEPER_FROM {
        crate::model::DEEPEST
    } else {
        crate::model::DEEPEST_BEFORE
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DeviceId(pub String);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    #[serde(rename = "v")]
    pub version: u32,
    #[serde(rename = "ts")]
    pub timestamp: jiff::Timestamp,
    #[serde(rename = "by")]
    pub device: DeviceId,
    #[serde(rename = "tx", default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<Ulid>,
    #[serde(rename = "un", default, skip_serializing_if = "std::ops::Not::not")]
    pub undo: bool,
    #[serde(rename = "re", default, skip_serializing_if = "std::ops::Not::not")]
    pub redo: bool,
    #[serde(rename = "n", default, skip_serializing_if = "is_zero")]
    pub seq: u64,
    /// A reader that does not know this operation skips it instead of refusing the whole store.
    #[serde(rename = "opt", default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    #[serde(rename = "tz", default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    /// The client an assistant spoke through — «claude-code», «codex» — as the MCP session
    /// named itself; sealed by the server that wrote, read by nothing that decides.
    #[serde(rename = "via", default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(flatten)]
    pub op: Op,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

impl Event {
    pub fn new(device: DeviceId, timestamp: jiff::Timestamp, op: Op) -> Self {
        Self {
            version: SCHEMA_VERSION,
            timestamp,
            device,
            batch: None,
            undo: false,
            redo: false,
            seq: 0,
            optional: false,
            zone: None,
            via: None,
            op: op.composed(),
        }
    }

    pub fn zoned(&self) -> Option<jiff::ZonedDateTime> {
        let zone = jiff::tz::TimeZone::get(self.zone.as_deref()?).ok()?;
        Some(self.timestamp.to_zoned_datetime(zone))
    }

    pub fn sort_key(&self) -> (jiff::Timestamp, &DeviceId, u64) {
        (self.timestamp, &self.device, self.seq)
    }

    pub fn entity_id(&self) -> Option<Ulid> {
        match &self.op {
            Op::TaskAdd { id, .. }
            | Op::TaskUpdate { id, .. }
            | Op::TaskDone { id, .. }
            | Op::TaskReopen { id }
            | Op::TaskDrop { id }
            | Op::TaskDelete { id }
            | Op::TaskHide { id }
            | Op::TaskShow { id }
            | Op::TaskMove { id, .. }
            | Op::TaskDescribe { id, .. }
            | Op::TaskLog { id, .. }
            | Op::TaskLogEdit { id, .. }
            | Op::TaskResolve { id, .. }
            | Op::TaskUnresolve { id }
            | Op::TaskReopenAsk { id, .. }
            | Op::TaskReopenUnask { id }
            | Op::TaskOwner { id, .. }
            | Op::TaskOwnerAsk { id, .. }
            | Op::TaskOwnerUnask { id }
            | Op::StepAdd { id, .. }
            | Op::StepDone { id, .. }
            | Op::StepUndone { id, .. }
            | Op::StepSaid { id, .. }
            | Op::StepUnsaid { id, .. }
            | Op::StepText { id, .. }
            | Op::StepRemove { id, .. }
            | Op::StepReorder { id, .. }
            | Op::StepDrop { id, .. }
            | Op::StepUndrop { id, .. }
            | Op::TaskRecord { id, .. }
            | Op::RecordStage { id, .. }
            | Op::TaskMark { id, .. }
            | Op::TaskPaged { id, .. } => Some(*id),
            Op::ListAdd { id, .. }
            | Op::ListRename { id, .. }
            | Op::ListLook { id, .. }
            | Op::ListArchive { id }
            | Op::ListUnarchive { id }
            | Op::ListDelete { id }
            | Op::FolderAdd { id, .. }
            | Op::FolderRename { id, .. }
            | Op::FolderLook { id, .. }
            | Op::FolderMove { id, .. }
            | Op::FolderDelete { id }
            | Op::FolderArchive { id }
            | Op::FolderUnarchive { id }
            | Op::FolderGuard { id, .. }
            | Op::DocAdd { id, .. }
            | Op::DocMove { id, .. }
            | Op::DocTongue { id, .. }
            | Op::DocSaid { id, .. }
            | Op::DocDelete { id }
            | Op::DocSigned { id, .. }
            | Op::DocArchive { id }
            | Op::DocUnarchive { id }
            | Op::DocTrash { id, .. }
            | Op::DocRestore { id }
            | Op::DocPurge { id, .. }
            | Op::DocFlag { id, .. }
            | Op::DocUnflag { id }
            | Op::IdeaFlag { id, .. }
            | Op::IdeaUnflag { id, .. }
            | Op::DocCompacted { id, .. }
            | Op::DocUncompacted { id }
            | Op::DocGist { id, .. }
            | Op::DocProposal { id, .. }
            | Op::DocLock { id }
            | Op::DocUnlock { id } => Some(*id),
            Op::DeviceJoin { .. }
            | Op::DeviceHost { .. }
            | Op::DeviceKey { .. }
            | Op::DeviceRotate { .. }
            | Op::DeviceNamed { .. }
            | Op::DeviceRelease { .. }
            | Op::CloudSealed { .. }
            | Op::Signed { .. }
            | Op::SharingKept { .. }
            | Op::SharingForgotten { .. }
            | Op::DeviceRemove { .. }
            | Op::AttachKept { .. }
            | Op::AttachLetGo { .. }
            | Op::AttachRetire { .. }
            | Op::StoresJoined { .. }
            | Op::ShareKey { .. }
            | Op::ShareRoot { .. }
            | Op::ShareCertified { .. }
            | Op::ShareRevoked { .. }
            | Op::DiaryAgents { .. }
            | Op::DocPolicy { .. }
            | Op::DocAsk { .. }
            | Op::RelayPass { .. }
            | Op::AgentDraft { .. }
            | Op::RelayShow { .. } => None,
        }
    }
}

#[cfg(test)]
#[path = "event_test.rs"]
mod tests;
