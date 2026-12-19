use super::draft::{Draft, DraftId};
use super::words::{Handing, Resolve};
use serde::{Deserialize, Deserializer, Serialize};

use crate::event::DeviceId;
use crate::model::{
    DateSpec, DocId, FolderId, ListId, LogId, Priority, Reading, RecordId, RecordKind, RecordStage,
    Repeat, StepId, Tag, TaskId,
};

mod null_clears {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<T, S>(v: &Option<Option<T>>, s: S) -> Result<S::Ok, S::Error>
    where
        T: Serialize,
        S: Serializer,
    {
        v.serialize(s)
    }

    pub fn deserialize<'de, T, D>(d: D) -> Result<Option<Option<T>>, D::Error>
    where
        T: Deserialize<'de>,
        D: Deserializer<'de>,
    {
        Option::deserialize(d).map(Some)
    }
}

/// Every name `Op` serialises to. A reader uses it to tell an operation it has never heard of
/// from one it knows that arrived corrupt.
pub const KNOWN_OPS: &[&str] = &[
    "task.add",
    "task.update",
    "task.done",
    "task.reopen",
    "task.drop",
    "task.delete",
    "task.hide",
    "task.show",
    "task.move",
    "task.describe",
    "task.log",
    "task.log.edit",
    "task.resolve",
    "task.unresolve",
    "task.reopen.ask",
    "task.reopen.unask",
    "task.owner",
    "task.owner.ask",
    "task.owner.unask",
    "task.step.add",
    "task.step.done",
    "task.step.said",
    "task.step.unsaid",
    "task.step.undone",
    "task.step.text",
    "task.step.remove",
    "task.paged",
    "task.step.reorder",
    "task.step.drop",
    "task.step.undrop",
    "task.record",
    "task.record.stage",
    "task.mark",
    "list.add",
    "list.rename",
    "list.look",
    "list.archive",
    "list.unarchive",
    "list.delete",
    "folder.add",
    "folder.rename",
    "folder.look",
    "folder.move",
    "folder.delete",
    "folder.archive",
    "folder.unarchive",
    "folder.guard",
    "doc.add",
    "doc.move",
    "doc.said",
    "doc.delete",
    "doc.archive",
    "doc.unarchive",
    "doc.trash",
    "doc.restore",
    "doc.purge",
    "doc.flag",
    "doc.unflag",
    "doc.compacted",
    "doc.uncompacted",
    "doc.lock",
    "doc.unlock",
    "doc.signed",
    "device.join",
    "device.remove",
    "device.host",
    "device.key",
    "device.rotate",
    "device.named",
    "person.signed",
    "attach.kept",
    "attach.let_go",
    "attach.retire",
    "stores.joined",
    "device.release",
    "cloud.sealed",
    "share.key",
    "share.root",
    "share.certified",
    "share.revoked",
    "doc.tongue",
    "sharing.kept",
    "sharing.forgotten",
    "doc.idea.flag",
    "doc.idea.unflag",
    "diary.agents",
    "doc.policy",
    "relay.pass",
    "relay.show",
    "doc.gist",
    "doc.proposal",
    "agent.draft",
];

pub const RETIRED_OPS: &[&str] = &["share.doc", "share.version", "share.stop"];

// What a person's computers need to keep managing a share; its keys travel as safe as the rest of the log (52 and 88).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remembered {
    pub id: String,
    pub version: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_print: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words_print: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed_as: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cited: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_days: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carried: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed_under: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_root: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
}

impl Remembered {
    // The owner holds the link to manage it; whoever edits through a link holds only the token (126).
    pub fn edited_through_a_link(&self) -> bool {
        self.edit_token.is_some() && self.admin_token.is_none()
    }

    // A read link lets its holder bring newer versions in and send nothing back to that link (140).
    pub fn read_only(&self) -> bool {
        self.edit_token.is_none() && self.admin_token.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op")]
pub enum Op {
    #[serde(rename = "task.add")]
    TaskAdd { id: TaskId, d: TaskAdd },
    #[serde(rename = "task.update")]
    TaskUpdate { id: TaskId, d: TaskPatch },
    #[serde(rename = "task.done")]
    TaskDone {
        id: TaskId,
        /// Closed in bulk by the backfill: its `completed_at` is the hour of the marking, not its own.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        filled: bool,
    },
    #[serde(rename = "task.reopen")]
    TaskReopen { id: TaskId },
    #[serde(rename = "task.drop")]
    TaskDrop { id: TaskId },
    #[serde(rename = "task.delete")]
    TaskDelete { id: TaskId },
    #[serde(rename = "task.hide")]
    TaskHide { id: TaskId },
    #[serde(rename = "task.show")]
    TaskShow { id: TaskId },
    #[serde(rename = "task.move")]
    TaskMove { id: TaskId, d: TaskMove },

    #[serde(rename = "task.describe")]
    TaskDescribe { id: TaskId, d: Body },
    #[serde(rename = "task.log")]
    TaskLog { id: TaskId, d: LogAdd },
    #[serde(rename = "task.log.edit")]
    TaskLogEdit { id: TaskId, d: LogEdit },
    #[serde(rename = "task.resolve")]
    TaskResolve { id: TaskId, d: Resolve },
    #[serde(rename = "task.unresolve")]
    TaskUnresolve { id: TaskId },
    /// An agent asks the person to reopen a task they closed; only `entry`, `at`, `by` and `via`
    /// are read, and nothing reopens until the person says so.
    #[serde(rename = "task.reopen.ask")]
    TaskReopenAsk { id: TaskId, d: Resolve },
    /// The asking is answered, either way: reopened or left closed.
    #[serde(rename = "task.reopen.unask")]
    TaskReopenUnask { id: TaskId },
    #[serde(rename = "task.owner")]
    TaskOwner { id: TaskId, d: Handing },
    /// Only `entry`, `at`, `by` and `via` are read; the task stays the person's until they answer.
    #[serde(rename = "task.owner.ask")]
    TaskOwnerAsk { id: TaskId, d: Resolve },
    #[serde(rename = "task.owner.unask")]
    TaskOwnerUnask { id: TaskId },

    #[serde(rename = "task.step.add")]
    StepAdd { id: TaskId, d: StepAdd },
    #[serde(rename = "task.step.done")]
    StepDone { id: TaskId, d: StepRef },
    #[serde(rename = "task.step.undone")]
    StepUndone { id: TaskId, d: StepRef },
    /// An assistant's word that a step of the person's is done; only the person ticks it.
    #[serde(rename = "task.step.said")]
    StepSaid { id: TaskId, d: StepRef },
    #[serde(rename = "task.step.unsaid")]
    StepUnsaid { id: TaskId, d: StepRef },
    #[serde(rename = "task.step.text")]
    StepText { id: TaskId, d: StepText },
    #[serde(rename = "task.step.remove")]
    StepRemove { id: TaskId, d: StepRef },
    /// A section of the task's page added, renamed, taken off or written in; the words stay in the page.
    #[serde(rename = "task.paged")]
    TaskPaged { id: TaskId, d: Paged },
    #[serde(rename = "task.step.reorder")]
    StepReorder { id: TaskId, d: StepReorder },
    #[serde(rename = "task.step.drop")]
    StepDrop { id: TaskId, d: StepDrop },
    #[serde(rename = "task.step.undrop")]
    StepUndrop { id: TaskId, d: StepRef },
    #[serde(rename = "task.record")]
    TaskRecord { id: TaskId, d: RecordAdd },
    #[serde(rename = "task.record.stage")]
    RecordStage { id: TaskId, d: Restage },
    #[serde(rename = "task.mark")]
    TaskMark { id: TaskId, d: Mark },

    #[serde(rename = "list.add")]
    ListAdd { id: ListId, d: ListAdd },
    #[serde(rename = "list.rename")]
    ListRename { id: ListId, d: Name },
    #[serde(rename = "list.look")]
    ListLook { id: ListId, d: Look },
    #[serde(rename = "list.archive")]
    ListArchive { id: ListId },
    #[serde(rename = "list.unarchive")]
    ListUnarchive { id: ListId },
    #[serde(rename = "list.delete")]
    ListDelete { id: ListId },

    #[serde(rename = "folder.add")]
    FolderAdd { id: FolderId, d: FolderAdd },
    #[serde(rename = "folder.rename")]
    FolderRename { id: FolderId, d: Name },
    #[serde(rename = "folder.look")]
    FolderLook { id: FolderId, d: Look },
    #[serde(rename = "folder.move")]
    FolderMove { id: FolderId, d: Filed },
    #[serde(rename = "folder.delete")]
    FolderDelete { id: FolderId },
    #[serde(rename = "folder.archive")]
    FolderArchive { id: FolderId },
    #[serde(rename = "folder.unarchive")]
    FolderUnarchive { id: FolderId },
    /// The person guards a folder: from then on it keeps its name, its look and its place.
    #[serde(rename = "folder.guard")]
    FolderGuard {
        id: FolderId,
        #[serde(default)]
        d: crate::guarded::Guarding,
    },

    #[serde(rename = "doc.add")]
    DocAdd { id: DocId, d: DocAdd },
    #[serde(rename = "doc.move")]
    DocMove { id: DocId, d: Filed },
    #[serde(rename = "doc.said")]
    DocSaid { id: DocId, d: Said },
    #[serde(rename = "doc.delete")]
    DocDelete { id: DocId },
    #[serde(rename = "doc.archive")]
    DocArchive { id: DocId },
    #[serde(rename = "doc.unarchive")]
    DocUnarchive { id: DocId },
    #[serde(rename = "doc.trash")]
    DocTrash {
        id: DocId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        with: Option<DocId>,
    },
    #[serde(rename = "doc.restore")]
    DocRestore { id: DocId },
    /// Only the throw it names: a restore since, or a later throw, outlives it.
    #[serde(rename = "doc.purge")]
    DocPurge { id: DocId, thrown: jiff::Timestamp },
    #[serde(rename = "doc.flag")]
    DocFlag { id: DocId, d: Flag },
    #[serde(rename = "doc.unflag")]
    DocUnflag { id: DocId },
    /// Its own operation, so a build that knows only `doc.flag` skips it instead of marking the whole sheet.
    #[serde(rename = "doc.idea.flag")]
    IdeaFlag { id: DocId, idea: Idea, d: Flag },
    #[serde(rename = "doc.idea.unflag")]
    IdeaUnflag { id: DocId, idea: Idea },
    #[serde(rename = "doc.compacted")]
    DocCompacted {
        id: DocId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        print: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<String>,
    },
    #[serde(rename = "doc.uncompacted")]
    DocUncompacted { id: DocId },
    /// What an agent left the next agent about a document; the person never reads it.
    #[serde(rename = "doc.gist")]
    DocGist { id: DocId, d: Gist },
    /// An assistant's change to an AGENTS document, kept apart from the text the person approved.
    #[serde(rename = "doc.proposal")]
    DocProposal { id: DocId, d: Proposal },
    /// What an assistant proposes to make in AGENTS, kept outside it until the person approves it.
    #[serde(rename = "agent.draft")]
    AgentDraft { id: DraftId, d: Draft },
    #[serde(rename = "doc.lock")]
    DocLock { id: DocId },
    #[serde(rename = "doc.unlock")]
    DocUnlock { id: DocId },

    #[serde(rename = "doc.signed")]
    DocSigned { id: DocId, d: String },
    /// Puts a document among the languages of another, or takes it out with `of: null`.
    #[serde(rename = "doc.tongue")]
    DocTongue { id: DocId, d: Tongue },
    /// The person lets agents into the diary, or shuts them out again.
    #[serde(rename = "diary.agents")]
    DiaryAgents { open: bool },
    #[serde(rename = "doc.policy")]
    DocPolicy(crate::policy::Declared),
    /// The person takes a task out of Pick up until an agent writes on it again. `seen` is when
    /// the agent last wrote on it as the row showed, so another computer's clock cannot move it.
    #[serde(rename = "relay.pass")]
    RelayPass { task: TaskId, seen: jiff::Timestamp },
    /// The person brings a task they took out back into Pick up.
    #[serde(rename = "relay.show")]
    RelayShow { task: TaskId },

    #[serde(rename = "device.join")]
    DeviceJoin {
        d: DeviceId,
        /// Absent means the writer had nothing to say about it, which is not the same as saying
        /// it is a machine: an event from before this field existed must not demote an agent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        k: Option<DeviceKind>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        p: Option<String>,
    },
    #[serde(rename = "device.remove")]
    DeviceRemove { d: DeviceId },
    /// The machine an agent device is hosted on: the join itself is written as the agent, and
    /// said nothing about where. Optional, so a build that predates it skips it.
    /// With `p`, written by the host: its word for its agent's key.
    #[serde(rename = "device.host")]
    DeviceHost {
        d: DeviceId,
        of: DeviceId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        p: Option<String>,
    },
    /// Said apart from the join, which every machine in a log took before keys travelled with it
    /// and which a second one would read as a machine seating itself again.
    #[serde(rename = "device.key")]
    DeviceKey { d: DeviceId, p: String },
    #[serde(rename = "device.rotate")]
    DeviceRotate { d: DeviceId, p: String },
    /// What the person calls that computer, so a machine waiting to be confirmed can be found.
    #[serde(rename = "device.named")]
    DeviceNamed {
        d: DeviceId,
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        os: Option<String>,
    },

    #[serde(rename = "person.signed")]
    Signed { d: Signature },

    #[serde(rename = "sharing.kept")]
    SharingKept { file: String, d: Remembered },

    #[serde(rename = "sharing.forgotten")]
    SharingForgotten {
        file: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stopped: Option<String>,
    },

    #[serde(rename = "attach.kept")]
    AttachKept { d: Held },
    #[serde(rename = "attach.let_go")]
    AttachLetGo { d: String },
    #[serde(rename = "attach.retire")]
    AttachRetire {
        d: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },

    #[serde(rename = "stores.joined")]
    StoresJoined { d: Stitch },

    #[serde(rename = "device.release")]
    DeviceRelease { r: String },

    #[serde(rename = "cloud.sealed")]
    CloudSealed {
        s: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        k: Option<String>,
    },

    #[serde(rename = "share.key")]
    ShareKey { p: String },
    /// A machine's own word for the person it answers to; a certificate from any other root speaks for nobody here.
    #[serde(rename = "share.root")]
    ShareRoot { r: String },
    #[serde(rename = "share.certified")]
    ShareCertified {
        c: tisty_share_proto::identity::Certificate,
    },
    #[serde(rename = "share.revoked")]
    ShareRevoked {
        r: tisty_share_proto::identity::Revocation,
        /// The person taking a machine back, not a key it stopped using: only this keeps it out.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        machine: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gist {
    pub print: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

/// With a body, what an assistant proposes over the approved text printed `base`; without one,
/// the person settled the proposal printed `settles`, and a newer one stays.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settles: Option<String>,
    /// Settled by approving it, so the approved text remembers it came from an assistant's proposal.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub taken: bool,
}

/// The document whose languages this one joins: the anchor of the group, never one of its members.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tongue {
    pub of: Option<DocId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    pub at: String,
    pub sha256: String,
    pub bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub came: Option<String>,
}

impl Held {
    pub fn of(at: String, sha256: String, bytes: u64) -> Self {
        Self {
            at,
            sha256,
            bytes,
            came: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stitch {
    #[serde(rename = "was")]
    pub absorbed: String,
    #[serde(rename = "now")]
    pub survivor: String,
    #[serde(rename = "mine")]
    pub ours: std::collections::BTreeSet<DeviceId>,
    #[serde(rename = "theirs")]
    pub theirs: std::collections::BTreeSet<DeviceId>,
}

impl Op {
    pub fn destroys(&self) -> bool {
        matches!(
            self,
            Op::TaskDelete { .. }
                | Op::ListDelete { .. }
                | Op::FolderDelete { .. }
                | Op::DocDelete { .. }
                | Op::DocPurge { .. }
                | Op::DeviceRemove { .. }
                | Op::AttachRetire { .. }
        )
    }

    /// Settles by itself, so undo steps over it rather than stopping there. Signing is not a
    /// change to take back — it has no inverse — but it must not bar the way to what is behind.
    pub fn settles(&self) -> bool {
        matches!(
            self,
            Op::AttachKept { .. }
                | Op::AttachLetGo { .. }
                | Op::TaskPaged { .. }
                | Op::DocSaid { .. }
                | Op::DocFlag { .. }
                | Op::DocUnflag { .. }
                | Op::IdeaFlag { .. }
                | Op::IdeaUnflag { .. }
                | Op::DocCompacted { .. }
                | Op::DocUncompacted { .. }
                | Op::DocGist { .. }
                | Op::DocProposal { .. }
                | Op::FolderGuard { .. }
                | Op::DiaryAgents { .. }
                | Op::DocPolicy { .. }
                | Op::RelayPass { .. }
                | Op::RelayShow { .. }
                | Op::Signed { .. }
                | Op::SharingKept { .. }
                | Op::SharingForgotten { .. }
                | Op::DocSigned { .. }
                | Op::DeviceHost { .. }
                | Op::DeviceKey { .. }
                | Op::DeviceRotate { .. }
                | Op::DeviceNamed { .. }
                | Op::DeviceRelease { .. }
                | Op::CloudSealed { .. }
                | Op::ShareKey { .. }
                | Op::ShareRoot { .. }
                | Op::ShareCertified { .. }
                | Op::ShareRevoked { .. }
                | Op::DocMove {
                    d: Filed {
                        folder: None,
                        page_of: None,
                        order: Some(_)
                    },
                    ..
                }
        )
    }

    pub fn is_optional(&self) -> bool {
        matches!(
            self,
            Op::Signed { .. }
                | Op::SharingKept { .. }
                | Op::SharingForgotten { .. }
                | Op::ShareKey { .. }
                | Op::ShareRoot { .. }
                | Op::ShareCertified { .. }
                | Op::ShareRevoked { .. }
                | Op::DeviceHost { .. }
                | Op::DeviceNamed { .. }
                | Op::DeviceRelease { .. }
                | Op::CloudSealed { .. }
                | Op::DocFlag { .. }
                | Op::DocUnflag { .. }
                | Op::IdeaFlag { .. }
                | Op::IdeaUnflag { .. }
                | Op::DocCompacted { .. }
                | Op::DocUncompacted { .. }
                | Op::DocGist { .. }
                | Op::DocProposal { .. }
                | Op::AgentDraft { .. }
                | Op::FolderGuard { .. }
                | Op::DocTongue { .. }
                | Op::DocTrash { .. }
                | Op::DocRestore { .. }
                | Op::DocPurge { .. }
                | Op::DiaryAgents { .. }
                | Op::DocPolicy { .. }
                | Op::RelayPass { .. }
                | Op::RelayShow { .. }
                | Op::TaskPaged { .. }
                | Op::StepSaid { .. }
                | Op::StepUnsaid { .. }
                | Op::TaskReopenAsk { .. }
                | Op::TaskReopenUnask { .. }
                | Op::TaskOwner { .. }
                | Op::TaskOwnerAsk { .. }
                | Op::TaskOwnerUnask { .. }
        )
    }

    pub fn about(self, id: TaskId) -> Self {
        match self {
            Op::TaskAdd { d, .. } => Op::TaskAdd { id, d },
            Op::TaskUpdate { d, .. } => Op::TaskUpdate { id, d },
            Op::TaskDone { filled, .. } => Op::TaskDone { id, filled },
            Op::TaskReopen { .. } => Op::TaskReopen { id },
            Op::TaskDrop { .. } => Op::TaskDrop { id },
            Op::TaskDelete { .. } => Op::TaskDelete { id },
            Op::TaskHide { .. } => Op::TaskHide { id },
            Op::TaskShow { .. } => Op::TaskShow { id },
            Op::TaskMove { d, .. } => Op::TaskMove { id, d },
            Op::TaskDescribe { d, .. } => Op::TaskDescribe { id, d },
            Op::TaskLog { d, .. } => Op::TaskLog { id, d },
            Op::TaskLogEdit { d, .. } => Op::TaskLogEdit { id, d },
            Op::TaskResolve { d, .. } => Op::TaskResolve { id, d },
            Op::TaskUnresolve { .. } => Op::TaskUnresolve { id },
            Op::TaskReopenAsk { d, .. } => Op::TaskReopenAsk { id, d },
            Op::TaskReopenUnask { .. } => Op::TaskReopenUnask { id },
            Op::TaskOwner { d, .. } => Op::TaskOwner { id, d },
            Op::TaskOwnerAsk { d, .. } => Op::TaskOwnerAsk { id, d },
            Op::TaskOwnerUnask { .. } => Op::TaskOwnerUnask { id },
            Op::StepAdd { d, .. } => Op::StepAdd { id, d },
            Op::StepDone { d, .. } => Op::StepDone { id, d },
            Op::StepUndone { d, .. } => Op::StepUndone { id, d },
            Op::StepSaid { d, .. } => Op::StepSaid { id, d },
            Op::StepUnsaid { d, .. } => Op::StepUnsaid { id, d },
            Op::StepText { d, .. } => Op::StepText { id, d },
            Op::StepRemove { d, .. } => Op::StepRemove { id, d },
            Op::TaskPaged { d, .. } => Op::TaskPaged { id, d },
            Op::StepReorder { d, .. } => Op::StepReorder { id, d },
            Op::StepDrop { d, .. } => Op::StepDrop { id, d },
            Op::StepUndrop { d, .. } => Op::StepUndrop { id, d },
            Op::TaskRecord { d, .. } => Op::TaskRecord { id, d },
            Op::RecordStage { d, .. } => Op::RecordStage { id, d },
            Op::TaskMark { d, .. } => Op::TaskMark { id, d },
            Op::ListAdd { d, .. } => Op::ListAdd { id, d },
            Op::ListRename { d, .. } => Op::ListRename { id, d },
            Op::ListLook { d, .. } => Op::ListLook { id, d },
            Op::ListArchive { .. } => Op::ListArchive { id },
            Op::ListUnarchive { .. } => Op::ListUnarchive { id },
            Op::ListDelete { .. } => Op::ListDelete { id },
            Op::FolderAdd { d, .. } => Op::FolderAdd { id, d },
            Op::FolderRename { d, .. } => Op::FolderRename { id, d },
            Op::FolderLook { d, .. } => Op::FolderLook { id, d },
            Op::FolderMove { d, .. } => Op::FolderMove { id, d },
            Op::FolderDelete { .. } => Op::FolderDelete { id },
            Op::FolderArchive { .. } => Op::FolderArchive { id },
            Op::FolderUnarchive { .. } => Op::FolderUnarchive { id },
            Op::FolderGuard { d, .. } => Op::FolderGuard { id, d },
            Op::DocAdd { d, .. } => Op::DocAdd { id, d },
            Op::DocMove { d, .. } => Op::DocMove { id, d },
            Op::DocSaid { d, .. } => Op::DocSaid { id, d },
            Op::DocSigned { d, .. } => Op::DocSigned { id, d },
            Op::DocDelete { .. } => Op::DocDelete { id },
            Op::DocArchive { .. } => Op::DocArchive { id },
            Op::DocFlag { d, .. } => Op::DocFlag { id, d },
            Op::DocUnflag { .. } => Op::DocUnflag { id },
            Op::IdeaFlag { idea, d, .. } => Op::IdeaFlag { id, idea, d },
            Op::IdeaUnflag { idea, .. } => Op::IdeaUnflag { id, idea },
            Op::DocCompacted { print, before, .. } => Op::DocCompacted { id, print, before },
            Op::DocUncompacted { .. } => Op::DocUncompacted { id },
            Op::DocGist { d, .. } => Op::DocGist { id, d },
            Op::DocProposal { d, .. } => Op::DocProposal { id, d },
            Op::DocUnarchive { .. } => Op::DocUnarchive { id },
            Op::DocTrash { with, .. } => Op::DocTrash { id, with },
            Op::DocRestore { .. } => Op::DocRestore { id },
            Op::DocPurge { thrown, .. } => Op::DocPurge { id, thrown },
            Op::DocLock { .. } => Op::DocLock { id },
            Op::DocUnlock { .. } => Op::DocUnlock { id },
            Op::DocTongue { d, .. } => Op::DocTongue { id, d },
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
            | Op::RelayPass { .. }
            | Op::AgentDraft { .. }
            | Op::RelayShow { .. } => self,
        }
    }

    pub fn composed(self) -> Self {
        use crate::text::composed;
        let one = |text: String| composed(&text);
        let maybe = |text: Option<String>| text.map(|one| composed(&one));

        match self {
            Op::TaskAdd { id, mut d } => {
                d.title = one(d.title);
                Op::TaskAdd { id, d }
            }
            Op::TaskUpdate { id, mut d } => {
                d.title = maybe(d.title);
                Op::TaskUpdate { id, d }
            }
            Op::TaskDescribe { id, mut d } => {
                d.body = maybe(d.body);
                Op::TaskDescribe { id, d }
            }
            Op::TaskLog { id, mut d } => {
                d.body = one(d.body);
                Op::TaskLog { id, d }
            }
            Op::TaskLogEdit { id, mut d } => {
                d.body = one(d.body);
                Op::TaskLogEdit { id, d }
            }
            Op::DocFlag { id, mut d } => {
                d.body = one(d.body);
                Op::DocFlag { id, d }
            }
            Op::StepAdd { id, mut d } => {
                d.text = one(d.text);
                Op::StepAdd { id, d }
            }
            Op::StepText { id, mut d } => {
                d.text = one(d.text);
                Op::StepText { id, d }
            }
            Op::StepDrop { id, mut d } => {
                d.why = one(d.why);
                Op::StepDrop { id, d }
            }
            Op::TaskRecord { id, mut d } => {
                d.title = one(d.title);
                d.why = maybe(d.why);
                Op::TaskRecord { id, d }
            }
            Op::RecordStage { id, mut d } => {
                d.why = maybe(d.why);
                Op::RecordStage { id, d }
            }
            Op::ListAdd { id, mut d } => {
                d.name = one(d.name);
                Op::ListAdd { id, d }
            }
            Op::FolderAdd { id, mut d } => {
                d.name = one(d.name);
                Op::FolderAdd { id, d }
            }
            Op::FolderRename { id, mut d } => {
                d.name = one(d.name);
                Op::FolderRename { id, d }
            }
            Op::ListRename { id, mut d } => {
                d.name = one(d.name);
                Op::ListRename { id, d }
            }
            Op::DocAdd { id, mut d } => {
                d.by = maybe(d.by);
                if let Some(said) = d.said.as_mut() {
                    said.by = maybe(said.by.take());
                }
                Op::DocAdd { id, d }
            }
            Op::DocSaid { id, mut d } => {
                d.by = maybe(d.by);
                Op::DocSaid { id, d }
            }
            Op::DocSigned { id, d } => Op::DocSigned { id, d: one(d) },
            Op::Signed { mut d } => {
                d.alias = maybe(d.alias);
                d.name = maybe(d.name);
                d.email = maybe(d.email);
                Op::Signed { d }
            }
            plain => plain,
        }
    }

    pub fn about_whom(&self) -> Option<TaskId> {
        match self {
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
            | Op::TaskPaged { id, .. }
            | Op::ListAdd { id, .. }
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
            | Op::DocSaid { id, .. }
            | Op::DocSigned { id, .. }
            | Op::DocDelete { id }
            | Op::DocArchive { id }
            | Op::DocUnarchive { id }
            | Op::DocFlag { id, .. }
            | Op::DocUnflag { id }
            | Op::IdeaFlag { id, .. }
            | Op::IdeaUnflag { id, .. }
            | Op::DocCompacted { id, .. }
            | Op::DocUncompacted { id }
            | Op::DocGist { id, .. }
            | Op::DocProposal { id, .. }
            | Op::DocLock { id }
            | Op::DocUnlock { id }
            | Op::DocTrash { id, .. }
            | Op::DocRestore { id }
            | Op::DocPurge { id, .. }
            | Op::DocTongue { id, .. } => Some(*id),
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
            | Op::RelayPass { .. }
            | Op::AgentDraft { .. }
            | Op::RelayShow { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskAdd {
    pub title: String,
    pub order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<DateSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<DateSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<ListId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reminders: Vec<DateSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<TaskId>,
    /// An older build reads past it and sees the part as a task of its own, which is all it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_of: Option<TaskId>,
    /// What this task was written from, so the same thing is not filed twice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub for_person: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceKind {
    #[default]
    Machine,
    Agent,
}

impl TaskAdd {
    pub fn new(title: impl Into<String>, order: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            order: order.into(),
            date: None,
            deadline: None,
            priority: None,
            list: None,
            tags: Vec::new(),
            reminders: Vec::new(),
            repeat: None,
            after: None,
            part_of: None,
            source: None,
            for_person: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaskPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub date: Option<Option<DateSpec>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub deadline: Option<Option<DateSpec>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<Tag>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminders: Option<Vec<DateSpec>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub repeat: Option<Option<Repeat>>,
    /// The layer the person converted it to; null reads it by what it holds again, which is
    /// what undo writes and what `--read-as auto` asks for.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub read_as: Option<Option<Reading>>,
    /// Whether an assistant may fill the task in; only the person writes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_to_agents: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaskMove {
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub list: Option<Option<ListId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub part_of: Option<Option<TaskId>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Body {
    pub body: Option<String>,
}

/// A null clears the text, so an event that names no body is refused rather than read as one.
impl<'de> Deserialize<'de> for Body {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(expecting = "struct Body")]
        struct Written {
            #[serde(default, with = "null_clears")]
            body: Option<Option<String>>,
        }
        Written::deserialize(d)?
            .body
            .map(|body| Body { body })
            .ok_or_else(|| serde::de::Error::missing_field("body"))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogAdd {
    pub entry: LogId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tz: Option<String>,
    pub body: String,
    /// A reader that does not know it reads a plain note, and the one it replaces stays as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<LogId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepId>,
}

impl LogAdd {
    pub fn new(entry: LogId, body: impl Into<String>) -> Self {
        Self {
            entry,
            tz: None,
            body: body.into(),
            replaces: None,
            step: None,
        }
    }

    pub fn on_step(mut self, step: Option<StepId>) -> Self {
        self.step = step;
        self
    }

    pub fn in_zone(mut self, tz: Option<String>) -> Self {
        self.tz = tz;
        self
    }

    pub fn replacing(mut self, note: Option<LogId>) -> Self {
        self.replaces = note;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogEdit {
    pub entry: LogId,
    pub body: String,
}

/// An idea named by what it says, not where it sits: the sheet may be reordered after the mark.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Idea {
    pub heading: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flag {
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
}

impl Flag {
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            at: None,
            by: None,
            via: None,
            reason: None,
            instead: None,
        }
    }

    pub fn because(mut self, reason: Option<String>, instead: Option<String>) -> Self {
        self.reason = reason;
        self.instead = instead;
        self
    }

    pub fn said_by(mut self, at: jiff::Timestamp, by: DeviceId) -> Self {
        self.at = Some(at);
        self.by = Some(by);
        self
    }

    pub fn through(mut self, via: Option<String>) -> Self {
        self.via = via;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepAdd {
    pub step: StepId,
    pub text: String,
    pub order: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepRef {
    pub step: StepId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paged {
    pub section: String,
    #[serde(flatten)]
    pub change: PageChange,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "change", rename_all = "lowercase")]
pub enum PageChange {
    Added,
    Renamed { from: String },
    Removed,
    Written,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepText {
    pub step: StepId,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepReorder {
    pub step: StepId,
    pub order: String,
}

/// `at`, `by` and `via` are said only by an undo, which puts back whose drop it was.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepDrop {
    pub step: StepId,
    pub why: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

impl StepDrop {
    pub fn new(step: StepId, why: impl Into<String>) -> Self {
        Self {
            step,
            why: why.into(),
            at: None,
            by: None,
            via: None,
        }
    }
}

/// Said again with the same `record`, it converges: who wrote it first stays, the rest is the latest word.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecordAdd {
    pub record: RecordId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepId>,
    pub kind: RecordKind,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    pub stage: RecordStage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// Takes the record out: only an undo of its first writing says it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

impl RecordAdd {
    pub fn new(
        record: RecordId,
        kind: RecordKind,
        title: impl Into<String>,
        stage: RecordStage,
    ) -> Self {
        Self {
            record,
            step: None,
            kind,
            title: title.into(),
            url: None,
            stage,
            why: None,
            repo: None,
            branch: None,
            commit: None,
            gone: false,
            at: None,
            by: None,
            via: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Restage {
    pub record: RecordId,
    pub stage: RecordStage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Said only when the pull request moved on; left out, the record keeps its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

/// `target` is a step or a record of the task; `at`, `by` and `via` are said only by an undo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub target: ulid::Ulid,
    pub on: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

impl Mark {
    pub fn new(target: ulid::Ulid, on: bool) -> Self {
        Self {
            target,
            on,
            at: None,
            by: None,
            via: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ListAdd {
    pub name: String,
    pub order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Name {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FolderAdd {
    pub name: String,
    pub order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<FolderId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The computer whose own agent files this folder of AGENTS holds; only that computer may say so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub computer: Option<DeviceId>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Said {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// None from a version that did not read tags at all — which is not the same as a body
    /// that has none, and telling them apart is what keeps a sync from wiping them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<crate::model::Tag>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print: Option<String>,
    /// Absent from a build that never read it; null when the body names no language.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub lang: Option<Option<String>>,
    /// The `translationKey:` a body brought in names, by which its other languages find it.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub key: Option<Option<String>>,
    // Said only when true, so no other document's note grows; a sheet that stops being one is read to tell.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub brainstorm: bool,
    // Kept once said, like a sheet: a build that never read it must not open a diary to agents.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub diary: bool,
    // Only the person's hand says it, never a body read back from disk; an assistant saying it is not believed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub agreed: bool,
    // Said of an agent's document by a build that reads which computer it is for: an older one rewrites such words as a plain page.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub knows_computers: bool,
    /// The task its `with_task:` line names; absent from a build that never read it, null when none.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub with_task: Option<Option<TaskId>>,
    // Only the person's hand confirms that line, apart from `agreed`: going back to a version says that too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub with_task_agreed: bool,
}

impl Said {
    pub fn of(body: &str) -> Self {
        let settled = crate::docs::settled(body);
        let card = crate::agents::Card::of(body);
        Self {
            title: crate::docs::titled(body),
            print: Some(crate::attach::printed(settled.as_bytes())),
            // What the file will hold, not what was handed in: a body without its last newline
            // is written with one, and noting the shorter count makes every later read look
            // like news and write another note.
            bytes: Some(settled.len() as u64),
            // An assistant's file keeps its #words as written: they are its text, never Tisty tags.
            tags: Some(match &card {
                Some(_) => Vec::new(),
                None => crate::tagging::tags_in(body),
            }),
            by: None,
            lang: Some(tisty_markdown::front::lang(body)),
            key: Some(crate::tongues::key_of(body)),
            brainstorm: tisty_markdown::front::brainstorm(body),
            diary: tisty_markdown::front::diary(body),
            agreed: false,
            knows_computers: card.is_some(),
            with_task: Some(crate::task_docs::with_task_in(body)),
            with_task_agreed: false,
        }
    }

    pub fn by(mut self, who: Option<String>) -> Self {
        self.by = who;
        self
    }

    pub fn agreed(mut self) -> Self {
        self.agreed = true;
        self
    }

    /// The person's own word that the document goes with the task its line names.
    pub fn with_task_agreed(mut self) -> Self {
        self.with_task_agreed = true;
        self
    }

    pub fn news_for(&self, kept: &crate::model::Kept) -> bool {
        kept.title.as_deref() != Some(self.title.as_str())
            || kept.bytes != self.bytes
            || self.tags.as_ref().is_some_and(|one| *one != kept.tags)
            || self.lang.as_ref().is_some_and(|one| *one != kept.lang)
            || self.key.as_ref().is_some_and(|one| *one != kept.key)
            || (self.print.is_some() && self.print != kept.print)
            || (self.brainstorm && !kept.brainstorm)
            || (self.diary && !kept.diary)
            || (self.agreed && self.print.is_some() && self.print != kept.agreed)
            || (self.agreed && self.knows_computers && !kept.agreed_knowing)
            || self
                .with_task
                .as_ref()
                .is_some_and(|one| *one != kept.with_task)
            || (self.with_task_agreed
                && self.with_task.flatten().or(kept.with_task) != kept.with_task_agreed)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DocAdd {
    pub file: String,
    pub order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrote: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub guest: bool,
    /// Said only by the sowing of Tisty's guide: a copy or a version kept of it never says so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sown: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<Said>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<FolderId>,
    /// The document this one is a page of. A page never has pages of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_of: Option<DocId>,
    /// The task whose words this document holds; it lives with that task, not among the documents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_of: Option<crate::model::TaskId>,
    /// The step whose page this is, under its task's document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_of: Option<StepId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited: Option<Edited>,
}

/// Who edited a document under Folio, as the signer of the parcel it came in tells it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edited {
    pub folio: String,
    pub root: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    pub editors: serde_json::Value,
}

pub const ALIAS_AT_MOST: usize = 40;
pub const NAME_AT_MOST: usize = 80;

/// Kept whole so an address can be filled in later without the log learning a new shape.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Filed {
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub folder: Option<Option<FolderId>>,
    /// Sent as null to make a page a document of its own.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub page_of: Option<Option<DocId>>,
    /// Where it sits among its new neighbours. Left out, hanging it puts it last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Look {
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub icon: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "null_clears")]
    pub color: Option<Option<String>>,
}
