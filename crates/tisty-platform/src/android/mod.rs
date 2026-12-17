//! Android: what a phone says of itself, with the app's own folders named by the shell and never guessed here.

mod clouds;
mod facts;
mod folders;
mod identity;
mod placeholders;

/// This system, as every contract sees it: no data, named wherever it is needed.
#[derive(Debug, Clone, Copy, Default)]
pub struct System;
