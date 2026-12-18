use std::path::{Component, Path};

use super::{Book, Fault};
use crate::docs::{Move, READ_AT_MOST, moved};

/// Where a linked file stands, weighed from what Tisty last wrote, what it wants there and what the disk holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stand {
    UpToDate,
    /// The disk already holds what Tisty wants, though the book says otherwise: only the book moves.
    Agreed,
    Write,
    /// Tisty wrote it, and it was taken away outside.
    Gone,
    /// Changed outside since Tisty last wrote it, while Tisty wants what it wrote.
    Outside {
        now: Vec<u8>,
    },
    Both {
        now: Vec<u8>,
    },
}

pub fn printed(bytes: &[u8]) -> String {
    crate::attach::printed(bytes)
}

/// The three sides of one file: `base` is the print last written, `here` the print Tisty wants.
pub fn weigh(base: Option<&str>, here: &str, now: Option<Vec<u8>>) -> Stand {
    let there = now.as_deref().map(printed);
    if base.is_some() && now.is_none() {
        return Stand::Gone;
    }
    match moved(base, Some(here), there.as_deref()) {
        Move::Nothing if base == Some(here) => Stand::UpToDate,
        Move::Nothing => Stand::Agreed,
        Move::Send => Stand::Write,
        Move::Bring => Stand::Outside {
            now: now.unwrap_or_default(),
        },
        Move::TheyDecide => Stand::Both {
            now: now.unwrap_or_default(),
        },
    }
}

// A link anywhere from the linked folder down would send the write into whatever it points at.
pub fn escapes(root: &Path, at: &Path) -> bool {
    let stepped_out = at.components().any(|step| {
        !matches!(
            step,
            Component::Normal(_) | Component::RootDir | Component::Prefix(_)
        )
    });
    if stepped_out || !root.is_absolute() || !at.starts_with(root) {
        return true;
    }
    at.ancestors()
        .take_while(|step| step.starts_with(root))
        .any(super::link)
}

pub fn on_disk(at: &Path) -> Result<Option<Vec<u8>>, Fault> {
    let meta = match std::fs::metadata(at) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if meta.len() > READ_AT_MOST {
        return Err(Fault::TooBig);
    }
    Ok(Some(std::fs::read(at)?))
}

/// Writes over the file, keeping what it covered under `base` first. With `seen`, the file must
/// still read as it was looked at, or nothing is written.
pub fn write_over(
    base: &Path,
    at: &Path,
    bytes: &[u8],
    seen: Option<&Option<String>>,
) -> Result<(), Fault> {
    let was = on_disk(at)?;
    if seen.is_some_and(|seen| *seen != was.as_deref().map(printed)) {
        return Err(Fault::Changed);
    }
    if let Some(was) = was
        && was != bytes
    {
        super::keep(base, at, &was)?;
    }
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent)?;
    }
    crate::store::write_atomic(at, bytes)?;
    Ok(())
}

// A folder left with nothing in it goes, up to the linked folder and the ones right under it,
// which stay. Removing a link to a folder takes the link away whatever the folder holds, so a link stops the climb.
pub fn emptied_up(root: &Path, at: &Path) {
    if !root.is_absolute() {
        return;
    }
    for up in at.ancestors().skip(1) {
        let own = up == root || up.parent().is_none_or(|parent| parent == root);
        if own || !up.starts_with(root) || super::link(up) {
            return;
        }
        if std::fs::remove_dir(up).is_err() {
            return;
        }
    }
}

/// Where a linked file stands now.
pub fn stand(book: &impl Book, root: &Path, at: &Path, wanted: &[u8]) -> Result<Stand, Fault> {
    if escapes(root, at) {
        return Err(Fault::Linked);
    }
    let now = on_disk(at)?;
    Ok(weigh(book.written(at), &printed(wanted), now))
}

/// Writes what Tisty wants, with a backup of what was there, and records it as written.
pub fn write(
    base: &Path,
    book: &mut impl Book,
    root: &Path,
    at: &Path,
    wanted: &[u8],
    seen: Option<&Option<String>>,
) -> Result<(), Fault> {
    if escapes(root, at) {
        return Err(Fault::Linked);
    }
    write_over(base, at, wanted, seen)?;
    book.settle(at, wanted);
    Ok(())
}

/// Takes the file away with a backup first, and forgets it was written. Whether there was one to take.
pub fn remove(base: &Path, book: &mut impl Book, root: &Path, at: &Path) -> Result<bool, Fault> {
    if escapes(root, at) {
        return Err(Fault::Linked);
    }
    let gone = match on_disk(at)? {
        Some(was) => {
            super::keep(base, at, &was)?;
            std::fs::remove_file(at)?;
            emptied_up(root, at);
            true
        }
        None => false,
    };
    book.forget(at);
    Ok(gone)
}

/// Puts a backup back over the file, keeping what it covered.
pub fn restore(base: &Path, root: &Path, at: &Path, n: u64) -> Result<(), Fault> {
    if escapes(root, at) {
        return Err(Fault::Linked);
    }
    let bytes = super::read_kept(base, at, n)?;
    write_over(base, at, &bytes, None)
}
