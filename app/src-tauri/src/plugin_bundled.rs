use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use tisty_core::api::documents::guide_seal::MAKER_ROOT;
use tisty_plugin::archive::LIMITS;
use tisty_plugin::bundled::{self, Settled};
use tisty_plugin::package::Package;
use tisty_plugin::record::{Installed, PACKAGES, RECORDS, REMOVED};

// The officials the installer carries, each under `plugins/<id>/` among its resources.
pub const OFFICIALS: [&str; 1] = ["cerebro"];
pub const CARRIED: &str = "plugins";

// Two windows, or one effect run twice, must not lay the same copy down at once.
static SETTLING: Mutex<()> = Mutex::new(());

fn read(folder: &Path, under: &str, into: &mut BTreeMap<String, Vec<u8>>) -> Option<()> {
    for entry in std::fs::read_dir(folder).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name().into_string().ok()?;
        let path = if under.is_empty() {
            name
        } else {
            format!("{under}/{name}")
        };
        let kind = entry.file_type().ok()?;
        if kind.is_dir() {
            read(&entry.path(), &path, into)?;
        } else if kind.is_file() {
            into.insert(path, std::fs::read(entry.path()).ok()?);
            if into.len() > LIMITS.files {
                return None;
            }
        }
    }
    Some(())
}

fn record_in(cache: &Path, id: &str) -> Option<Installed> {
    let bytes = std::fs::read(cache.join(RECORDS).join(format!("{id}.json"))).ok()?;
    serde_json::from_slice(&bytes).ok()
}

// The package lands whole beside the old one and takes its name in one rename; the record follows it.
fn place(
    cache: &Path,
    record: &Installed,
    contents: &BTreeMap<String, Vec<u8>>,
) -> std::io::Result<()> {
    let packages = cache.join(PACKAGES);
    let (incoming, outgoing, live) = (
        packages.join(format!(".{}.incoming", record.id)),
        packages.join(format!(".{}.outgoing", record.id)),
        packages.join(&record.id),
    );
    let _ = std::fs::remove_dir_all(&incoming);
    let _ = std::fs::remove_dir_all(&outgoing);
    for (name, bytes) in contents {
        let file = incoming.join(name);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, bytes)?;
    }
    if live.exists() {
        std::fs::rename(&live, &outgoing)?;
    }
    std::fs::rename(&incoming, &live)?;
    let _ = std::fs::remove_dir_all(&outgoing);
    let records = cache.join(RECORDS);
    std::fs::create_dir_all(&records)?;
    let written = records.join(format!(".{}.json.incoming", record.id));
    let said = serde_json::to_vec_pretty(record).map_err(std::io::Error::other)?;
    std::fs::write(&written, said)?;
    std::fs::rename(written, records.join(format!("{}.json", record.id)))
}

fn intact(cache: &Path, record: &Installed) -> bool {
    let mut cached = BTreeMap::new();
    read(&cache.join(PACKAGES).join(&record.id), "", &mut cached).is_some()
        && Package::from_contents(cached).is_ok_and(|one| one.print() == record.print)
}

// Err when the copy is not there to read or cannot be put in place; the person's own plugins are never touched.
pub fn settle_one(
    carried: &Path,
    cache: &Path,
    id: &str,
    makers: &[&str],
) -> Result<Settled, String> {
    let mut contents = BTreeMap::new();
    read(&carried.join(id), "", &mut contents).ok_or("the installer carries no readable copy")?;
    let package = Package::from_contents(contents.clone()).map_err(|why| why.to_string())?;
    let current = record_in(cache, id);
    let removed = cache.join(REMOVED).join(id).exists();
    let settled = bundled::settle_by(&package, current.as_ref(), removed, makers, &[]);
    match (&settled, current.as_ref()) {
        (Settled::Installed(record) | Settled::Updated(record), _) => {
            place(cache, record, &contents).map_err(|why| why.to_string())?;
        }
        // The record matches, but the copy in the cache may not: a damaged one is laid down again, grants kept.
        (Settled::Current, Some(record))
            if record.print == package.print() && !intact(cache, record) =>
        {
            place(cache, record, &contents).map_err(|why| why.to_string())?;
        }
        _ => {}
    }
    Ok(settled)
}

// Each official the installer carries: installed once, kept up to date, never back after the person removed it.
pub fn settle_officials(
    resources: &Path,
    cache: &Path,
) -> Vec<(&'static str, Result<Settled, String>)> {
    let _alone = SETTLING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let makers = bundled::makers(MAKER_ROOT);
    OFFICIALS
        .into_iter()
        .map(|id| (id, settle_one(&resources.join(CARRIED), cache, id, &makers)))
        .collect()
}

#[cfg(test)]
#[path = "plugin_bundled_test.rs"]
mod tests;
