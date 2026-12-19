use std::path::{Path, PathBuf};

/// The key each cloud is known by, kept with a chosen folder: a key never changes.
pub mod cloud {
    pub const DRIVE: &str = "drive";
    pub const ONEDRIVE: &str = "onedrive";
    pub const ICLOUD: &str = "icloud";
    pub const DROPBOX: &str = "dropbox";
    pub const PROTON: &str = "proton";
    pub const TRESORIT: &str = "tresorit";
    pub const FILEN: &str = "filen";
    pub const PCLOUD: &str = "pcloud";
    pub const SYNC_COM: &str = "synccom";
    pub const SYNCTHING: &str = "syncthing";
    pub const RESILIO: &str = "resilio";
}

use cloud::{DRIVE, DROPBOX, ICLOUD, ONEDRIVE};

const MINE: [&str; 8] = [
    "My Drive",
    "Mi unidad",
    "Mon Drive",
    "Meine Ablage",
    "Il mio Drive",
    "Meu Drive",
    "Mijn Drive",
    "マイドライブ",
];

/// Where each cloud leaves its folder. It reads names and attributes only, and talks to no cloud.
pub trait CloudFolders {
    fn ordered(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            (ICLOUD, "iCloud Drive"),
            (DRIVE, "Google Drive"),
            (ONEDRIVE, "OneDrive"),
            (DROPBOX, "Dropbox"),
        ]
    }

    /// `None` is "that cloud is not installed".
    fn found(&self, key: &str, home: &Path) -> Option<PathBuf> {
        match key {
            ICLOUD => here(home.join("Library/Mobile Documents/com~apple~CloudDocs")),
            DRIVE => beside(home, "GoogleDrive-").as_deref().and_then(mine),
            ONEDRIVE => beside(home, "OneDrive"),
            DROPBOX => beside(home, "Dropbox")
                .or_else(|| told_by(&home.join(".dropbox/info.json")))
                .or_else(|| here(home.join("Dropbox"))),
            _ => None,
        }
    }

    fn away(&self, at: &Path) -> bool;
}

fn beside(home: &Path, starting: &str) -> Option<PathBuf> {
    std::fs::read_dir(home.join("Library/CloudStorage"))
        .ok()?
        .filter_map(|one| one.ok())
        .map(|one| one.path())
        .filter(|at| at.is_dir())
        .find(|at| {
            at.file_name()
                .and_then(|named| named.to_str())
                .is_some_and(|named| named.starts_with(starting))
        })
}

pub(crate) fn told_by(at: &Path) -> Option<PathBuf> {
    let said: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(at).ok()?).ok()?;
    ["personal", "business"]
        .iter()
        .filter_map(|which| said.get(which)?.get("path")?.as_str())
        .map(PathBuf::from)
        .find(|at| at.is_dir())
}

pub(crate) fn here(at: PathBuf) -> Option<PathBuf> {
    at.is_dir().then_some(at)
}

pub(crate) fn mine(root: &Path) -> Option<PathBuf> {
    MINE.iter()
        .map(|named| root.join(named))
        .find(|at| at.is_dir())
}

#[cfg(test)]
#[path = "clouds_test.rs"]
mod tests;
