use std::path::Path;

use tisty_core::witness::{self, channel};

use crate::finding::{Vouches, Where, handed_over_with};
use crate::{Answer, Refusal};
use tisty_core::api::documents::docs;
use tisty_core::api::syncing::holes;
use tisty_core::api::syncing::lately;

pub fn weighed(bytes: u64) -> String {
    let units = ["B", "kB", "MB", "GB"];
    let mut step = 0;
    let mut left = bytes as f64;
    while left >= 1000.0 && step < units.len() - 1 {
        left /= 1000.0;
        step += 1;
    }
    if step == 0 {
        format!("{left:.0} {}", units[step])
    } else {
        format!("{left:.1} {}", units[step])
    }
}

pub fn unreadable(e: &tisty_core::Error) -> bool {
    matches!(e, tisty_core::Error::Io(why) if why.kind() != std::io::ErrorKind::NotFound)
}

pub fn cannot_read(e: &tisty_core::Error, id: impl Into<String>) -> Refusal {
    witness::warn(
        channel::WINDOW,
        "a document is there and could not be read",
        &e.told(),
    );
    Refusal::about("cannotRead", id)
}

/// A document the log names whose body has not come down yet is coming, not missing.
pub fn doc(root: &Path, id: &str, coming: impl FnOnce() -> bool) -> Answer<String> {
    docs::read_patiently(root, id).map_err(|e| match e {
        tisty_core::Error::DocumentTooBig { bytes, limit } => {
            witness::warn(
                channel::WINDOW,
                "a document too big to hold was not opened",
                &[
                    ("id", witness::Fact::Id(id.to_string())),
                    ("bytes", witness::Fact::Bytes(bytes)),
                ],
            );
            Refusal::about("documentTooBig", weighed(limit))
        }
        e if unreadable(&e) => cannot_read(&e, id),
        _ if !root.join(format!("{id}.md")).exists() && coming() => Refusal::about("docComing", id),
        _ => Refusal::about("noSuchDoc", id),
    })
}

pub fn unopened(found: &Path, reference: &str) -> Refusal {
    match holes::a_hole(found) {
        true => Refusal::about("heldAway", reference.to_string()),
        false => Refusal::about("cannotRead", reference.to_string()),
    }
}

/// An attachment not here yet is brought down from the cloud and stays: only a shared hold lets it go.
pub fn attachment(reference: &str, at: &Where, vouches: Vouches) -> Answer<Vec<u8>> {
    let found = handed_over_with(reference, at, vouches)?;
    let body = std::fs::read(&found).map_err(|_| unopened(&found, reference))?;
    lately::used(&at.reached, reference);
    Ok(body)
}

#[cfg(test)]
#[path = "reading_test.rs"]
mod tests;
