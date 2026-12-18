use std::path::Path;

use super::Refused;

pub use crate::linked::{KEPT_AT_MOST, Kept};

// AGENTS keeps its backups under its own folder of Tisty's data, as it always did.
pub(super) fn keep(data: &Path, at: &Path, bytes: &[u8]) -> Result<u64, Refused> {
    crate::linked::keep(&super::folder(data), at, bytes).map_err(Refused::from)
}

pub fn kept(data: &Path, at: &Path) -> Vec<Kept> {
    crate::linked::kept(&super::folder(data), at)
}

pub fn read_kept(data: &Path, at: &Path, n: u64) -> Result<Vec<u8>, Refused> {
    crate::linked::read_kept(&super::folder(data), at, n).map_err(Refused::from)
}

#[cfg(test)]
#[path = "kept_test.rs"]
mod tests;
