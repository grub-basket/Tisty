use crate::manifest::Reach;
use crate::record::{Grant, Installed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    TasksList,
    TasksGet,
    DocsList,
    DocsRead,
    LinksNetwork,
    LinksCard,
    StoreGet,
    StoreSet,
    StoreDelete,
    StoreKeys,
    WslList,
}

pub const METHODS: &[(&str, Method)] = &[
    ("tasks.list", Method::TasksList),
    ("tasks.get", Method::TasksGet),
    ("docs.list", Method::DocsList),
    ("docs.read", Method::DocsRead),
    ("links.network", Method::LinksNetwork),
    ("links.card", Method::LinksCard),
    ("store.get", Method::StoreGet),
    ("store.set", Method::StoreSet),
    ("store.delete", Method::StoreDelete),
    ("store.keys", Method::StoreKeys),
    ("platform.wsl.list", Method::WslList),
];

pub const LOCKED: &str = "docs.locked";

// Served by the window itself, never as bridge methods.
pub const IN_WINDOW: &[&str] = &["ui.commands", "ui.views", "ui.bars", "ui.blocks", "ui.open"];

// Served outside the bridge too: the window tells a plugin the saves it may hear, and the MCP reads its guide to agents.
pub const ELSEWHERE: &[&str] = &["events.hear", "mcp.guide"];

pub const NOT_YET: &[&str] = &[
    "tasks.write",
    "docs.write",
    "settings.own",
    "sync.status",
    "sync.round",
    "share.folio",
    "share.provider",
    "network",
    "mcp.tools",
    "linked.status",
];

impl Method {
    pub fn named(said: &str) -> Option<Self> {
        METHODS
            .iter()
            .find(|(name, _)| *name == said)
            .map(|(_, method)| *method)
    }

    pub fn permission(self) -> &'static str {
        match self {
            Self::TasksList | Self::TasksGet => "tasks.read",
            Self::DocsList | Self::DocsRead => "docs.read",
            Self::LinksNetwork | Self::LinksCard => "links.read",
            Self::StoreGet | Self::StoreSet | Self::StoreDelete | Self::StoreKeys => {
                crate::own::PERMISSION
            }
            Self::WslList => "platform.wsl",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target<'a> {
    Task {
        list: Option<&'a str>,
    },
    Doc {
        folders: &'a [String],
        held_back: bool,
        diary: bool,
    },
}

// Judged on what was loaded, never on what the call said: a task read by id answers for the list it is in.
// The list or folder the person chose wins over the reach the plugin declared.
pub fn reaches(record: &Installed, permission: &str, target: Target<'_>) -> bool {
    // The diary is reached only by its own reach: no wider one, the root included, and no place the person chose, holds it.
    let covers = |grant: &Grant| match (&grant.within, &grant.reach, target) {
        (_, Reach::Diary, Target::Doc { diary, .. }) => diary,
        (_, _, Target::Doc { diary: true, .. }) => false,
        (Some(chosen), _, Target::Task { list: Some(at) }) => chosen == at,
        (Some(chosen), _, Target::Doc { folders, .. }) => folders.contains(chosen),
        (Some(_), _, _) => false,
        (None, Reach::Everything, _) => true,
        (None, Reach::List(list), Target::Task { list: Some(at) }) => list == at,
        (None, Reach::Folder(folder), Target::Doc { folders, .. }) => folders.contains(folder),
        _ => false,
    };
    let granted = record
        .granted
        .iter()
        .any(|grant| grant.id == permission && record.within_ceiling(grant) && covers(grant));
    let open = match target {
        Target::Doc {
            held_back: true, ..
        } => unlocks(record),
        _ => true,
    };
    granted && open
}

// What the window checks is checked again here: a call reaches Rust only from a frame, and Rust trusts no frame.
pub fn holds(record: &Installed, permission: &str) -> bool {
    record
        .granted
        .iter()
        .any(|grant| grant.id == permission && record.within_ceiling(grant))
}

pub fn unlocks(record: &Installed) -> bool {
    record
        .granted
        .iter()
        .any(|grant| grant.id == LOCKED && record.within_ceiling(grant))
}

#[cfg(test)]
#[path = "bridge_test.rs"]
mod tests;
