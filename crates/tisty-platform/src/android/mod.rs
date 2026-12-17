//! Android: what a phone says of itself, with the app's own folders named by the shell and never guessed here.

#[path = "../phone/clouds.rs"]
mod clouds;
mod facts;
#[path = "../phone/folders.rs"]
mod folders;
#[path = "../phone/identity.rs"]
mod identity;
#[path = "../phone/placeholders.rs"]
mod placeholders;

/// This system, as every contract sees it: no data, named wherever it is needed.
#[derive(Debug, Clone, Copy, Default)]
pub struct System;
