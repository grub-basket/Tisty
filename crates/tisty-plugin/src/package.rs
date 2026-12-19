use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};

use crate::Refusal;

pub const MANIFEST: &str = "manifest.json";
pub const REVIEW: &str = "review.json";
pub const LISTING: &str = "listing.json";

const LONGEST_PATH: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    files: BTreeMap<String, String>,
    manifest: Vec<u8>,
    review: Option<Vec<u8>>,
    listing: Option<Vec<u8>>,
    guides: BTreeMap<String, Vec<u8>>,
    locales: BTreeMap<String, Vec<u8>>,
}

impl Package {
    pub fn from_contents(mut contents: BTreeMap<String, Vec<u8>>) -> Result<Self, Refusal> {
        let review = contents.remove(REVIEW);
        let listing = contents.remove(LISTING);
        let manifest = contents.get(MANIFEST).cloned().ok_or(Refusal::NoManifest)?;
        let files = contents
            .iter()
            .map(|(path, bytes)| (path.clone(), sha256(bytes)))
            .collect();
        let mut package = Self::from_parts(files, manifest, review, listing)?;
        package.locales = contents
            .iter()
            .filter(|(path, _)| crate::locale::is_locale(path))
            .map(|(path, bytes)| (path.clone(), bytes.clone()))
            .collect();
        package.guides = contents
            .into_iter()
            .filter(|(path, _)| crate::guide::is_guide(path))
            .collect();
        Ok(package)
    }

    // For an installer that hashed each file as it read it: the manifest is checked against its own entry.
    pub fn from_parts(
        files: BTreeMap<String, String>,
        manifest: Vec<u8>,
        review: Option<Vec<u8>>,
        listing: Option<Vec<u8>>,
    ) -> Result<Self, Refusal> {
        let mut folded = BTreeSet::new();
        for (path, print) in &files {
            if !well_placed(path)
                || path.eq_ignore_ascii_case(REVIEW)
                || path.eq_ignore_ascii_case(LISTING)
            {
                return Err(Refusal::BadPath(path.clone()));
            }
            if !folded.insert(path.to_lowercase()) {
                return Err(Refusal::SamePath(path.clone()));
            }
            if !is_sha256(print) {
                return Err(Refusal::BadHash(path.clone()));
            }
        }
        if files.get(MANIFEST) != Some(&sha256(&manifest)) {
            return Err(Refusal::NoManifest);
        }
        Ok(Self {
            files,
            manifest,
            review,
            listing,
            guides: BTreeMap::new(),
            locales: BTreeMap::new(),
        })
    }

    pub fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }

    pub fn manifest(&self) -> &[u8] {
        &self.manifest
    }

    pub fn review(&self) -> Option<&[u8]> {
        self.review.as_deref()
    }

    pub fn listing(&self) -> Option<&[u8]> {
        self.listing.as_deref()
    }

    pub fn guides(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.guides
    }

    pub fn locales(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.locales
    }

    pub fn print(&self) -> String {
        sha256(&serde_json::to_vec(&self.files).unwrap_or_default())
    }
}

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn is_sha256(said: &str) -> bool {
    said.len() == 64 && said.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

// Every path becomes a file under `cache/addons/<id>/` on Windows too, so nothing may climb out or name a device.
fn well_placed(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= LONGEST_PATH
        && !path.starts_with('/')
        && path.chars().all(|c| c.is_ascii_graphic() || c == ' ')
        && !path.chars().any(|c| "\\:*?\"<>|".contains(c))
        && path.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with(['.', ' '])
                && !names_a_device(part)
        })
}

fn names_a_device(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (stem.len() == 4
        && (stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.as_bytes()[3].is_ascii_digit())
}

#[cfg(test)]
#[path = "package_test.rs"]
mod tests;
