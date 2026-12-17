use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tisty_core::store::Ledger;

// A segment only grows, so its length and time tell it moved; one written this close to now may still move unseen.
const RACY: Duration = Duration::from_secs(3);

static KEPT: Mutex<Option<(String, Ledger)>> = Mutex::new(None);

pub(crate) fn ledger(store: &Path) -> tisty_core::Result<Ledger> {
    let Some(print) = stamped(store) else {
        return tisty_core::store::ledger(store);
    };
    if let Ok(kept) = KEPT.lock()
        && let Some((was, told)) = kept.as_ref()
        && *was == print
    {
        return Ok(told.clone());
    }
    let told = tisty_core::store::ledger(store)?;
    if stamped(store).as_ref() == Some(&print)
        && let Ok(mut kept) = KEPT.lock()
    {
        *kept = Some((print, told.clone()));
    }
    Ok(told)
}

fn stamped(store: &Path) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    let mut lines = vec![store.display().to_string()];
    for device in std::fs::read_dir(store).ok()? {
        let device = device.ok()?;
        if !device.file_type().ok()?.is_dir() {
            continue;
        }
        for entry in std::fs::read_dir(device.path()).ok()? {
            let entry = entry.ok()?;
            // A listing lags a segment still held open for writing; a stat by path does not.
            let told = std::fs::metadata(entry.path()).ok()?;
            let written = told.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
            if written + RACY > now {
                return None;
            }
            lines.push(format!(
                "{}/{}\t{}\t{}",
                device.file_name().to_string_lossy(),
                entry.file_name().to_string_lossy(),
                told.len(),
                written.as_nanos()
            ));
        }
    }
    lines.sort();
    Some(lines.join("\n"))
}

#[cfg(test)]
#[path = "ledgered_test.rs"]
mod tests;
