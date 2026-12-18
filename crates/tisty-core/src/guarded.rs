//! A guarded folder keeps its name, its look and its place, and is not deleted while it holds
//! anything. The reducer runs on every computer and on the phone, so what guards a folder is
//! read from the log alone, never from what one computer has installed.
//!
//! AGENTS is guarded by its name and icon on every build, as it always was. Any other folder is
//! guarded only by the person's word in the log, and only from [`GUARDS_FROM`] on.

use serde::{Deserialize, Serialize};

use crate::State;
use crate::event::{DeviceId, Event, Op, Said};
use crate::model::FolderId;

/// A word to guard a folder dated before this guards nothing, so a log replayed by any build
/// lands the same way. No build writes one before it.
pub const GUARDS_FROM: jiff::Timestamp = jiff::Timestamp::constant(1_801_440_000, 0);

/// Who asked for a folder to be guarded: a name of their own, so that whoever guarded it can be told apart later.
/// Read leniently, whatever shape a later build gives it: a known op that fails to parse refuses the whole store.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "serde_json::Value")]
pub struct Guarding {
    pub by: String,
}

impl From<serde_json::Value> for Guarding {
    fn from(said: serde_json::Value) -> Self {
        let by = said
            .get("by")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        Self { by: by.to_owned() }
    }
}

/// What a folder keeps once guarded: its name and its icon as they stood, and who asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guarded {
    pub by: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub since: jiff::Timestamp,
}

/// Why an event was let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loosened {
    Agents,
    Guarded,
}

impl Loosened {
    pub fn said(self) -> &'static str {
        match self {
            Self::Agents => "an event would have unhooked the AGENTS folder, and was let go",
            Self::Guarded => "an event would have loosened a guarded folder, and was let go",
        }
    }
}

/// Only a person's hand guards a folder or approves words: an assistant's never does.
pub fn by_a_person(state: &State, device: &DeviceId) -> bool {
    !state.assistants.contains(device)
}

/// The words a person approved with this write, if they did.
pub fn approved(state: &State, event: &Event, d: &Said) -> Option<String> {
    (d.agreed && by_a_person(state, &event.device))
        .then(|| d.print.clone())
        .flatten()
}

/// The guard a folder holds now: one the log declared, while the folder is here and not archived.
pub fn guard_of<'a>(state: &'a State, id: &FolderId) -> Option<&'a Guarded> {
    let here = state.folders.get(id).is_some_and(|one| !one.archived);
    state.guards.get(id).filter(|_| here)
}

/// Every folder the log guards now, AGENTS aside.
pub fn guarded(state: &State) -> Vec<FolderId> {
    state
        .guards
        .keys()
        .filter(|id| guard_of(state, id).is_some())
        .copied()
        .collect()
}

/// Whether this event would loosen a guarded folder, and which rule held it.
pub fn loosens(state: &State, op: &Op) -> Option<Loosened> {
    if crate::agents::unhooks(state, op) {
        return Some(Loosened::Agents);
    }
    let held =
        |id: &FolderId| guard_of(state, id).map(|one| (one.name.as_str(), one.icon.as_deref()));
    breaks(state, op, held).then_some(Loosened::Guarded)
}

/// The rule every guarded folder keeps, given what each one keeps: off its place, renamed,
/// re-iconed, archived, made again or deleted while it holds anything, it would stop guarding.
pub fn breaks<'a>(
    state: &State,
    op: &Op,
    held: impl Fn(&FolderId) -> Option<(&'a str, Option<&'a str>)>,
) -> bool {
    match op {
        Op::FolderAdd { id, .. } | Op::FolderArchive { id } => held(id).is_some(),
        Op::FolderMove { id, d } => {
            held(id).is_some()
                && d.folder
                    .is_some_and(|to| to != state.folders.get(id).and_then(|one| one.parent))
        }
        Op::FolderRename { id, d } => {
            held(id).is_some_and(|(name, _)| crate::text::plainly(&d.name) != name)
        }
        Op::FolderLook { id, d } => held(id)
            .is_some_and(|(_, icon)| d.icon.as_ref().is_some_and(|said| said.as_deref() != icon)),
        Op::FolderDelete { id } => held(id).is_some() && holds_anything(state, *id),
        _ => false,
    }
}

pub(crate) fn holds_anything(state: &State, folder: FolderId) -> bool {
    state.folders.values().any(|one| one.parent == Some(folder))
        || state.docs.values().any(|one| one.folder == Some(folder))
}

/// The person's word to guard a folder: the first one stands, and later ones change nothing.
pub(crate) fn declared(state: &mut State, event: &Event, id: FolderId, d: &Guarding) {
    if event.timestamp < GUARDS_FROM
        || !by_a_person(state, &event.device)
        || state.guards.contains_key(&id)
    {
        return;
    }
    let Some(folder) = state.folders.get(&id) else {
        return;
    };
    let guard = Guarded {
        by: d.by.clone(),
        name: folder.name.clone(),
        icon: folder.icon.clone(),
        since: event.timestamp,
    };
    state.guards.insert(id, guard);
}

#[cfg(test)]
#[path = "guarded_test.rs"]
mod tests;
