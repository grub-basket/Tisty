use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use crate::Refusal;
use crate::package::Package;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub files: usize,
    pub file_bytes: u64,
    pub total_bytes: u64,
    pub ratio: u64,
}

pub const LIMITS: Limits = Limits {
    files: 2_000,
    file_bytes: 32 << 20,
    total_bytes: 128 << 20,
    ratio: 100,
};

const RATIO_FREE_BYTES: u64 = 1 << 20;
const END_OF_DIRECTORY: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const LOCAL_HEADER: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
const LOCAL_HEADER_LEN: usize = 30;
const END_OF_DIRECTORY_LEN: usize = 22;
const LONGEST_COMMENT: usize = u16::MAX as usize;

pub fn unzip(bytes: &[u8], limits: Limits) -> Result<Package, Refusal> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|why| Refusal::ArchiveUnreadable(why.to_string()))?;
    if archive.len() > limits.files {
        return Err(Refusal::ArchiveTooBig("files"));
    }
    if listed_entries(bytes) != Some(archive.len()) {
        return Err(Refusal::ArchiveUnreadable(
            "its directory lists entries twice, or more than it can hold".into(),
        ));
    }
    let mut contents = BTreeMap::new();
    let mut total = 0u64;
    let packed = bytes.len() as u64;
    for at in 0..archive.len() {
        let entry = archive
            .by_index(at)
            .map_err(|why| Refusal::ArchiveUnreadable(why.to_string()))?;
        let name = entry
            .name()
            .map_err(|why| Refusal::ArchiveUnreadable(why.to_string()))?
            .into_owned();
        if named_locally(bytes, entry.header_start()) != Some(entry.name_raw()) {
            return Err(Refusal::ArchiveUnreadable(format!(
                "{name} goes by another name in its local header"
            )));
        }
        if entry.is_symlink() {
            return Err(Refusal::ArchiveLink(name));
        }
        if entry.encrypted() {
            return Err(Refusal::ArchiveUnreadable(format!("{name} is encrypted")));
        }
        if entry.is_dir() {
            continue;
        }
        if entry.size() > limits.file_bytes {
            return Err(Refusal::ArchiveTooBig("file"));
        }
        let body = read_at_most(entry, limits.file_bytes)?;
        total = total.saturating_add(body.len() as u64);
        if total > limits.total_bytes {
            return Err(Refusal::ArchiveTooBig("total"));
        }
        if total > RATIO_FREE_BYTES && total / packed.max(1) > limits.ratio {
            return Err(Refusal::ArchiveTooBig("ratio"));
        }
        if contents.insert(name.clone(), body).is_some() {
            return Err(Refusal::SamePath(name));
        }
    }
    Package::from_contents(contents)
}

// The reader keeps the last of two entries with one name, while another tool may show the first.
fn listed_entries(bytes: &[u8]) -> Option<usize> {
    let last = bytes.len().checked_sub(END_OF_DIRECTORY_LEN)?;
    (last.saturating_sub(LONGEST_COMMENT)..=last)
        .rev()
        .find(|&at| {
            bytes[at..at + 4] == END_OF_DIRECTORY
                && at
                    + END_OF_DIRECTORY_LEN
                    + usize::from(u16::from_le_bytes([bytes[at + 20], bytes[at + 21]]))
                    == bytes.len()
        })
        .map(|at| usize::from(u16::from_le_bytes([bytes[at + 10], bytes[at + 11]])))
        .filter(|&count| count != usize::from(u16::MAX))
}

// A tool that streams the archive reads these names, so they must be the ones the directory lists.
fn named_locally(bytes: &[u8], at: u64) -> Option<&[u8]> {
    let at = usize::try_from(at).ok()?;
    let header = bytes.get(at..at.checked_add(LOCAL_HEADER_LEN)?)?;
    if header[..4] != LOCAL_HEADER {
        return None;
    }
    let len = usize::from(u16::from_le_bytes([header[26], header[27]]));
    bytes.get(at + LOCAL_HEADER_LEN..at + LOCAL_HEADER_LEN + len)
}

// The header's size is the author's word; what decompresses is counted as it comes.
fn read_at_most(entry: impl Read, most: u64) -> Result<Vec<u8>, Refusal> {
    let mut body = Vec::new();
    entry
        .take(most.saturating_add(1))
        .read_to_end(&mut body)
        .map_err(|why| Refusal::ArchiveUnreadable(why.to_string()))?;
    if body.len() as u64 > most {
        return Err(Refusal::ArchiveTooBig("file"));
    }
    Ok(body)
}

#[cfg(test)]
#[path = "archive_test.rs"]
mod tests;
