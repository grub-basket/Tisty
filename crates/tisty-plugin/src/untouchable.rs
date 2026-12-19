use crate::record::{Installed, Standing};

pub const EDITOR: &str = "editor.inside";
pub const CHANGE_TISTY: &str = "settings.tisty";

// What the person approves with: no seal, grant or reserved id reaches it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Approved {
    PermissionsDialog,
    Installing,
    PluginsSettings,
    SealCheck,
    About,
    Privacy,
    AgentsConnection,
    NetworkApproved,
    LinkedTargets,
    LinkedWrite,
    ProcessYes,
    FolderGuard,
}

pub const APPROVED: &[Approved] = &[
    Approved::PermissionsDialog,
    Approved::Installing,
    Approved::PluginsSettings,
    Approved::SealCheck,
    Approved::About,
    Approved::Privacy,
    Approved::AgentsConnection,
    Approved::NetworkApproved,
    Approved::LinkedTargets,
    Approved::LinkedWrite,
    Approved::ProcessYes,
    Approved::FolderGuard,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Approved(Approved),
    Editor,
    Tisty,
}

pub fn may_change(installed: &Installed, served: &[(u64, u64)], part: Part) -> bool {
    if installed.standing(served) != Standing::Ready {
        return false;
    }
    match part {
        Part::Approved(_) => false,
        Part::Editor => holds(installed, EDITOR),
        Part::Tisty => holds(installed, CHANGE_TISTY),
    }
}

fn holds(installed: &Installed, id: &str) -> bool {
    installed
        .granted
        .iter()
        .any(|one| one.id == id && installed.within_ceiling(one))
}

#[cfg(test)]
#[path = "untouchable_test.rs"]
mod tests;
