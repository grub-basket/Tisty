use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use crate::RESERVED_IDS;

// Three in a row stop a plugin: one slow answer is a bad moment, three are a plugin that stopped working.
pub const FAILURES_BEFORE_STOP: u8 = 3;
// Beside the records in the cache: what stopped and why, until the person turns it on again.
pub const HEALTH: &str = "addon-health.json";

// What a plugin fails at is what it stops doing; anything Tisty refuses it is not its failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fault {
    // A call of Tisty's (an event, a command, the watch's ping) found no answer in time.
    Silent,
    // Its answer could not be read, or was past the size the bridge takes.
    Unreadable,
    // It sent more than the bridge takes in a second.
    Flooded,
    // Its frame went to another page, which no plugin may do.
    Navigated,
}

impl Fault {
    pub fn named(said: &str) -> Option<Self> {
        match said {
            "silent" => Some(Self::Silent),
            "unreadable" => Some(Self::Unreadable),
            "flooded" => Some(Self::Flooded),
            "navigated" => Some(Self::Navigated),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Health {
    failures_in_a_row: u8,
    bundled_back: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failed {
    Again,
    Stopped,
    BundledBack,
}

impl Health {
    pub fn failed(&mut self, id: &str) -> Failed {
        self.failures_in_a_row = self.failures_in_a_row.saturating_add(1);
        if self.failures_in_a_row < FAILURES_BEFORE_STOP {
            Failed::Again
        } else if RESERVED_IDS.contains(&id) && !self.bundled_back {
            self.bundled_back = true;
            self.failures_in_a_row = 0;
            Failed::BundledBack
        } else {
            Failed::Stopped
        }
    }

    pub fn worked(&mut self) {
        self.failures_in_a_row = 0;
    }
}

// Each plugin's count, for as long as Tisty runs: a plugin has two frames, so no frame keeps it alone.
#[derive(Debug, Default)]
pub struct Ward {
    health: HashMap<String, Health>,
}

impl Ward {
    pub fn failed(&mut self, id: &str) -> Failed {
        self.health.entry(id.to_owned()).or_default().failed(id)
    }

    pub fn worked(&mut self, id: &str) {
        if let Some(health) = self.health.get_mut(id) {
            health.worked();
        }
    }

    // Turned on again by the person: it starts with no failures and may have its installer copy back once more.
    pub fn forget(&mut self, id: &str) {
        self.health.remove(id);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marks {
    #[serde(default)]
    stopped: BTreeMap<String, Fault>,
}

impl Marks {
    pub fn read(bytes: &[u8]) -> Self {
        serde_json::from_slice(bytes).unwrap_or_default()
    }

    pub fn written(&self) -> Vec<u8> {
        serde_json::to_vec_pretty(self).unwrap_or_default()
    }

    pub fn stop(&mut self, id: &str, fault: Fault) {
        self.stopped.insert(id.to_owned(), fault);
    }

    pub fn stopped(&self, id: &str) -> Option<Fault> {
        self.stopped.get(id).copied()
    }

    pub fn again(&mut self, id: &str) -> bool {
        self.stopped.remove(id).is_some()
    }
}

#[cfg(test)]
#[path = "health_test.rs"]
mod tests;
