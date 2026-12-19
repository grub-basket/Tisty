use std::path::{Component, Path, PathBuf, Prefix};

use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};

use super::System;
use crate::CloudFolders;
use crate::contracts::clouds::cloud::{
    DRIVE, DROPBOX, FILEN, ICLOUD, ONEDRIVE, PCLOUD, PROTON, SYNC_COM, TRESORIT,
};
use crate::contracts::clouds::{here, mine, told_by};

const SYNC_ROOTS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\SyncRootManager";

impl CloudFolders for System {
    fn ordered(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            (DRIVE, "Google Drive"),
            (ONEDRIVE, "OneDrive"),
            (DROPBOX, "Dropbox"),
            (ICLOUD, "iCloud Drive"),
            (PROTON, "Proton Drive"),
            (TRESORIT, "Tresorit"),
            (FILEN, "Filen"),
            (PCLOUD, "pCloud"),
            (SYNC_COM, "Sync.com"),
        ]
    }

    fn found(&self, key: &str, home: &Path) -> Option<PathBuf> {
        match key {
            DRIVE => my_drive(),
            ONEDRIVE => ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
                .iter()
                .filter_map(std::env::var_os)
                .map(PathBuf::from)
                .find(|at| at.is_dir()),
            DROPBOX => ["LOCALAPPDATA", "APPDATA"]
                .iter()
                .filter_map(std::env::var_os)
                .map(|at| PathBuf::from(at).join("Dropbox").join("info.json"))
                .find_map(|at| told_by(&at)),
            ICLOUD => here(home.join("iCloudDrive")),
            PROTON => shallowest(synced_roots("ProtonDrive!")),
            TRESORIT => {
                lettered(|server, _| server.to_ascii_lowercase().ends_with(".drive.tresorit.com"))
            }
            FILEN => lettered(|server, share| {
                server.eq_ignore_ascii_case("Filen") && share.eq_ignore_ascii_case("Filen")
            }),
            PCLOUD => {
                let kept = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                    .join("pCloud")
                    .join("data.db");
                kept.is_file()
                    .then(|| here(drive_of(&stored_root(&kept).unwrap_or_default())))
                    .flatten()
            }
            SYNC_COM => shallowest(synced_roots("SyncCom!")),
            _ => None,
        }
    }

    fn away(&self, at: &Path) -> bool {
        let said = at.as_os_str().to_string_lossy();
        said.starts_with("\\\\") || said.starts_with("//")
    }
}

fn my_drive() -> Option<PathBuf> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    if !local.join("Google").join("DriveFS").is_dir() {
        return None;
    }
    (b'C'..=b'Z').find_map(|letter| mine(&PathBuf::from(format!("{}:\\", letter as char))))
}

fn synced_roots(starting: &str) -> Vec<PathBuf> {
    let Ok(all) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(SYNC_ROOTS, KEY_READ)
    else {
        return Vec::new();
    };
    all.enum_keys()
        .filter_map(Result::ok)
        .filter(|named| named.starts_with(starting))
        .filter_map(|named| {
            all.open_subkey_with_flags(format!(r"{named}\UserSyncRoots"), KEY_READ)
                .ok()
        })
        .flat_map(|users| {
            users
                .enum_values()
                .filter_map(Result::ok)
                .map(|(_, value)| value.to_string())
                .collect::<Vec<_>>()
        })
        .map(PathBuf::from)
        .filter(|at| at.is_dir())
        .collect()
}

// Other computers' backups sit deeper than the folder every machine shares.
pub(crate) fn shallowest(roots: Vec<PathBuf>) -> Option<PathBuf> {
    roots.into_iter().min_by_key(|at| at.components().count())
}

// A cloud that mounts a drive letter is told by the share the letter stands for.
fn lettered(is: impl Fn(&str, &str) -> bool) -> Option<PathBuf> {
    (b'D'..=b'Z')
        .map(|letter| PathBuf::from(format!("{}:\\", letter as char)))
        .filter(|root| root.exists())
        .find(|root| {
            std::fs::canonicalize(root)
                .ok()
                .and_then(|behind| shared_as(&behind))
                .is_some_and(|(server, share)| is(&server, &share))
        })
}

pub(crate) fn stored_root(kept: &Path) -> Option<String> {
    let opened = rusqlite::Connection::open_with_flags(
        kept,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .ok()?;
    opened
        .query_row("SELECT value FROM setting WHERE id = 'fsroot'", [], |row| {
            row.get(0)
        })
        .ok()
}

// pCloud mounts the letter it stored when that one is free, and P: otherwise.
pub(crate) fn drive_of(stored: &str) -> PathBuf {
    let mut said = stored.chars();
    let letter = match (said.next(), said.next()) {
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic() => letter.to_ascii_uppercase(),
        _ => 'P',
    };
    PathBuf::from(format!("{letter}:\\"))
}

pub(crate) fn shared_as(at: &Path) -> Option<(String, String)> {
    match at.components().next()? {
        Component::Prefix(prefix) => match prefix.kind() {
            Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => Some((
                server.to_string_lossy().into_owned(),
                share.to_string_lossy().into_owned(),
            )),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
#[path = "clouds_test.rs"]
mod tests;
