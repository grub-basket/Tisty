use super::System;
use crate::{Facts, Identity};

impl Identity for System {
    fn machine_id(&self) -> Option<String> {
        machine_uid::get().ok()
    }

    fn computer_name(&self) -> Option<String> {
        sysinfo::System::host_name().ok()
    }

    // The system's list of languages is not read here: only the one `language` gives.
    fn languages(&self) -> Vec<String> {
        Vec::new()
    }

    fn os_version(&self) -> String {
        Self::NAME.into()
    }
}

#[cfg(test)]
#[path = "identity_test.rs"]
mod tests;
