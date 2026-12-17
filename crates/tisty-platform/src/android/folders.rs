use std::path::PathBuf;

use super::System;
use crate::{Folders, Roots};

// The app's folders come from the shell through `Paths::new`: nothing here guesses one, so a start that forgot them fails.
impl Folders for System {
    fn home(&self) -> Option<PathBuf> {
        None
    }

    fn defaults(&self) -> Option<Roots> {
        None
    }

    fn legacy_home(&self) -> Option<PathBuf> {
        None
    }
}
