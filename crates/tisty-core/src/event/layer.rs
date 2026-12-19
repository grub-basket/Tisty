use std::collections::BTreeSet;
use std::path::PathBuf;

use super::Op;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    Tasks,
    Docs,
}

impl Layer {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tasks => "tasks",
            Self::Docs => "docs",
        }
    }
}

impl Op {
    /// Exhaustive on purpose: a new operation does not build until it says which layer it writes.
    pub const fn layer(&self) -> Option<Layer> {
        match self {
            Op::TaskAdd { .. }
            | Op::TaskUpdate { .. }
            | Op::TaskDone { .. }
            | Op::TaskReopen { .. }
            | Op::TaskDrop { .. }
            | Op::TaskDelete { .. }
            | Op::TaskHide { .. }
            | Op::TaskShow { .. }
            | Op::TaskMove { .. }
            | Op::TaskDescribe { .. }
            | Op::TaskLog { .. }
            | Op::TaskLogEdit { .. }
            | Op::TaskResolve { .. }
            | Op::TaskUnresolve { .. }
            | Op::TaskReopenAsk { .. }
            | Op::TaskReopenUnask { .. }
            | Op::TaskOwner { .. }
            | Op::TaskOwnerAsk { .. }
            | Op::TaskOwnerUnask { .. }
            | Op::StepAdd { .. }
            | Op::StepDone { .. }
            | Op::StepUndone { .. }
            | Op::StepSaid { .. }
            | Op::StepUnsaid { .. }
            | Op::StepText { .. }
            | Op::StepRemove { .. }
            | Op::TaskPaged { .. }
            | Op::StepReorder { .. }
            | Op::StepDrop { .. }
            | Op::StepUndrop { .. }
            | Op::TaskRecord { .. }
            | Op::RecordStage { .. }
            | Op::TaskMark { .. }
            | Op::ListAdd { .. }
            | Op::ListRename { .. }
            | Op::ListLook { .. }
            | Op::ListArchive { .. }
            | Op::ListUnarchive { .. }
            | Op::ListDelete { .. } => Some(Layer::Tasks),
            Op::FolderAdd { .. }
            | Op::FolderRename { .. }
            | Op::FolderLook { .. }
            | Op::FolderMove { .. }
            | Op::FolderDelete { .. }
            | Op::FolderArchive { .. }
            | Op::FolderUnarchive { .. }
            | Op::FolderGuard { .. }
            | Op::DocAdd { .. }
            | Op::DocMove { .. }
            | Op::DocSaid { .. }
            | Op::DocDelete { .. }
            | Op::DocArchive { .. }
            | Op::DocUnarchive { .. }
            | Op::DocTrash { .. }
            | Op::DocRestore { .. }
            | Op::DocPurge { .. }
            | Op::DocFlag { .. }
            | Op::DocUnflag { .. }
            | Op::IdeaFlag { .. }
            | Op::IdeaUnflag { .. }
            | Op::DocCompacted { .. }
            | Op::DocUncompacted { .. }
            | Op::DocGist { .. }
            | Op::DocProposal { .. }
            | Op::DocLock { .. }
            | Op::DocUnlock { .. }
            | Op::DocSigned { .. }
            | Op::DocTongue { .. } => Some(Layer::Docs),
            Op::AgentDraft { .. }
            | Op::DiaryAgents { .. }
            | Op::DocPolicy { .. }
            | Op::DocAsk { .. }
            | Op::RelayPass { .. }
            | Op::RelayShow { .. }
            | Op::DeviceJoin { .. }
            | Op::DeviceRemove { .. }
            | Op::DeviceHost { .. }
            | Op::DeviceKey { .. }
            | Op::DeviceRotate { .. }
            | Op::DeviceNamed { .. }
            | Op::Signed { .. }
            | Op::SharingKept { .. }
            | Op::SharingForgotten { .. }
            | Op::AttachKept { .. }
            | Op::AttachLetGo { .. }
            | Op::AttachRetire { .. }
            | Op::StoresJoined { .. }
            | Op::DeviceRelease { .. }
            | Op::CloudSealed { .. }
            | Op::ShareKey { .. }
            | Op::ShareRoot { .. }
            | Op::ShareCertified { .. }
            | Op::ShareRevoked { .. } => None,
        }
    }
}

const MOST_READ: u64 = 4 * 1024 * 1024;

fn lengths(print: &str) -> Vec<(PathBuf, u64)> {
    print
        .split('|')
        .filter_map(|part| {
            let (at, len) = part.rsplit_once(':')?;
            Some((PathBuf::from(at), len.parse().ok()?))
        })
        .collect()
}

/// What grew between two prints of the store, read only past where each segment stood.
pub fn written_between(before: &str, now: &str) -> BTreeSet<Layer> {
    let was = lengths(before);
    let mut layers = BTreeSet::new();
    for (at, len) in lengths(now) {
        let from = match was.iter().find(|(path, _)| *path == at) {
            Some((_, had)) if *had == len => continue,
            Some((_, had)) if *had < len => *had,
            _ => 0,
        };
        // A segment met whole, as from a machine first joined, is not parsed on the watch's thread: it wrote both.
        if len - from > MOST_READ {
            layers.extend([Layer::Tasks, Layer::Docs]);
            break;
        }
        let Ok(events) = crate::store::read_tail(&at, from) else {
            continue;
        };
        layers.extend(events.iter().filter_map(|event| event.op.layer()));
        if layers.len() == 2 {
            break;
        }
    }
    layers
}

#[cfg(test)]
#[path = "layer_test.rs"]
mod tests;
