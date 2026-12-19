use serde::Serialize;

use crate::platform::{Current, Distros};
use crate::wiring::places::Registered;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WslDistro {
    pub id: String,
    pub name: String,
    pub running: bool,
}

// Read from what is registered and what runs: a distro's own files are never opened, since that would start it.
pub fn distros() -> Vec<WslDistro> {
    listed(Current.registered(), &Current.running())
}

pub fn listed(registered: Vec<Registered>, running: &[String]) -> Vec<WslDistro> {
    registered
        .into_iter()
        .map(|one| WslDistro {
            running: running.contains(&one.name),
            id: one.id,
            name: one.name,
        })
        .collect()
}

#[cfg(test)]
#[path = "plugin_bridge_platform_test.rs"]
mod tests;
