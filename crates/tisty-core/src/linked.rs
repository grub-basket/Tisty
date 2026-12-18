//! Linked files: a file or a folder of any app that Tisty writes and watches. A book keeps the
//! print of what Tisty last wrote, each round weighs that against what Tisty wants there and
//! what the disk holds, every write leaves a backup of what it covered and lands atomically.
//! Nothing here knows whose file it is: AGENTS brings its own folders, consent and documents.

mod book;
mod kept;
mod standing;

use tisty_platform::{Current, Facts};

pub use book::{Book, Written};
pub use kept::{KEPT_AT_MOST, Kept, keep, kept, read_kept};
pub use standing::{
    Stand, emptied_up, escapes, on_disk, printed, remove, restore, stand, weigh, write, write_over,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    TooBig,
    Linked,
    Changed,
    NoSuchBackup,
    Io(String),
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooBig => "the file is larger than a document may hold",
            Self::Linked => "the file is a link, and writing would replace the link",
            Self::Changed => "the file changed while it was being written, so it was left alone",
            Self::NoSuchBackup => "there is no such backup",
            Self::Io(why) => why,
        })
    }
}

impl From<std::io::Error> for Fault {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

impl From<crate::Error> for Fault {
    fn from(e: crate::Error) -> Self {
        Self::Io(e.to_string())
    }
}

pub(crate) fn link(at: &std::path::Path) -> bool {
    std::fs::symlink_metadata(at).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// One file's key the way its file system names it: Windows and macOS keep `Voice` and `voice` in one file.
pub fn path_key(at: &std::path::Path) -> String {
    let said = at.to_string_lossy();
    match Current::NAMES_FOLD_CASE {
        true => said.replace('\\', "/").to_lowercase(),
        false => said.into_owned(),
    }
}

pub fn same_file(one: &std::path::Path, other: &std::path::Path) -> bool {
    path_key(one) == path_key(other)
}

#[cfg(test)]
#[path = "linked_test.rs"]
mod tests;
