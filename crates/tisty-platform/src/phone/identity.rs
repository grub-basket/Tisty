use super::System;
use crate::{Facts, Identity, installed};

impl Identity for System {
    // A phone has no name of its own to read here: the person sees the default one.
    fn computer_name(&self) -> Option<String> {
        None
    }

    fn user_name(&self) -> Option<String> {
        None
    }

    fn machine_id(&self) -> Option<String> {
        installed::kept()
    }

    fn os_version(&self) -> String {
        Self::NAME.into()
    }
}
