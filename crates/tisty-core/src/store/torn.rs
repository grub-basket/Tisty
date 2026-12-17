use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;

use super::{ACTIVE, LOCK, Stamped, TORN, write_atomic};
use crate::witness::{self, Fact, channel};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tended {
    Whole,
    SetAside,
    Busy,
    Stuck,
}

/// A tail set aside never became a change, so it is kept no longer than a hook's runs are.
pub const TORN_KEPT_DAYS: u64 = 30;

fn own_dirs(paths: &crate::Paths) -> Vec<std::path::PathBuf> {
    let Ok(config) = crate::Config::load_or_init(paths) else {
        return Vec::new();
    };
    let store = paths.store();
    std::iter::once(config.device_id)
        .chain(config.agent_id)
        .map(|who| store.join(who.0))
        .collect()
}

/// Another machine's history arrives whole through sync or not at all, so only this install's own logs are mended.
pub fn tend_own(paths: &crate::Paths) -> Tended {
    tend_each(paths).into_iter().max().unwrap_or(Tended::Whole)
}

/// One answer per own log, so a tail set aside in one is not hidden by the other being busy.
pub fn tend_each(paths: &crate::Paths) -> Vec<Tended> {
    own_dirs(paths).iter().map(|dir| tend(dir)).collect()
}

/// The age counts from the last tail set aside, since each one is appended to the same file.
pub fn forget_old_tails(paths: &crate::Paths, now: std::time::SystemTime) -> usize {
    own_dirs(paths)
        .iter()
        .filter(|dir| forget_old_tail(dir, now))
        .count()
}

pub fn forget_old_tail(device_dir: &Path, now: std::time::SystemTime) -> bool {
    let aside = device_dir.join(ACTIVE).with_extension(TORN);
    let old = std::fs::metadata(&aside)
        .and_then(|kept| kept.modified())
        .ok()
        .and_then(|at| now.duration_since(at).ok())
        .is_some_and(|age| age.as_secs() > TORN_KEPT_DAYS * 24 * 60 * 60);
    if !old {
        return false;
    }
    let Ok(_guard) = held(device_dir) else {
        return false;
    };
    std::fs::remove_file(&aside).is_ok()
}

pub fn tend(device_dir: &Path) -> Tended {
    let active = device_dir.join(ACTIVE);
    if ends_whole(&active) {
        return Tended::Whole;
    }
    let _guard = match held(device_dir) {
        Ok(guard) => guard,
        Err(std::fs::TryLockError::WouldBlock) => return Tended::Busy,
        Err(std::fs::TryLockError::Error(_)) => return Tended::Stuck,
    };
    match mended(&active) {
        Mended::SetAside => Tended::SetAside,
        _ if ends_whole(&active) => Tended::Whole,
        _ => Tended::Stuck,
    }
}

fn held(device_dir: &Path) -> Result<super::Alone, std::fs::TryLockError> {
    let guard = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(device_dir.join(LOCK))
        .map_err(std::fs::TryLockError::Error)?;
    guard.try_lock()?;
    Ok(super::Alone(guard))
}

/// Paid by every store opened, so a torn log alone waits its turn, never cutting ahead of a queued writer.
pub(super) fn mend(dir: &Path) {
    let active = dir.join(ACTIVE);
    if ends_whole(&active) {
        return;
    }
    if let Some(_guard) = super::alone(dir) {
        let _ = mended(&active);
    }
}

pub(super) fn ends_whole(path: &Path) -> bool {
    use std::io::{Read, Seek};

    let Ok(mut file) = File::open(path) else {
        return true;
    };
    let Ok(weighs) = file.metadata().map(|m| m.len()) else {
        return true;
    };
    if weighs == 0 {
        return true;
    }
    let mut last = [0u8; 1];
    file.seek(std::io::SeekFrom::Start(weighs - 1))
        .and_then(|_| file.read_exact(&mut last))
        .map_or(true, |()| last[0] == b'\n')
}

pub(super) enum Mended {
    Nothing,
    Newline,
    SetAside,
    Failed,
}

pub(super) fn mended(path: &Path) -> Mended {
    let whole = match std::fs::read(path) {
        Ok(whole) => whole,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Mended::Nothing,
        Err(why) => {
            witness::warn(
                channel::STORE,
                "the log could not be read to see whether a power cut left it torn",
                &[
                    ("at", Fact::Path(path.to_path_buf())),
                    ("why", Fact::Why(why.to_string())),
                ],
            );
            return Mended::Failed;
        }
    };
    let shut = whole.iter().rposition(|one| *one == b'\n');
    let tail = match shut {
        Some(at) => &whole[at + 1..],
        None => &whole[..],
    };
    if tail.is_empty() {
        return Mended::Nothing;
    }

    // A tail that parses is a whole event whose newline the cut took: an append would glue onto it.
    let said = std::str::from_utf8(tail).ok();
    if said.is_some_and(|one| one.trim().is_empty() || serde_json::from_str::<Stamped>(one).is_ok())
    {
        let mut kept = whole.clone();
        kept.push(b'\n');
        let _ = std::fs::remove_file(path.with_extension(crate::signing::SIG));
        if let Err(why) = write_atomic(path, &kept) {
            witness::warn(
                channel::STORE,
                "the last line of the log could not be given its newline back",
                &[
                    ("at", Fact::Path(path.to_path_buf())),
                    ("why", Fact::Why(why.to_string())),
                ],
            );
            return Mended::Failed;
        }
        return Mended::Newline;
    }

    let aside = path.with_extension(TORN);
    let set_aside = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&aside)
        .and_then(|mut kept| {
            kept.write_all(tail)?;
            kept.write_all(b"\n")?;
            kept.sync_all()
        });
    if let Err(why) = set_aside {
        witness::error(
            channel::STORE,
            "a torn tail was found and could not be set aside, so the log is left as it is",
            &[
                ("at", Fact::Path(aside.clone())),
                ("bytes", Fact::Bytes(tail.len() as u64)),
                ("why", Fact::Why(why.to_string())),
            ],
        );
        return Mended::Failed;
    }
    let kept: &[u8] = match shut {
        Some(at) => &whole[..=at],
        None => &[],
    };
    let _ = std::fs::remove_file(path.with_extension(crate::signing::SIG));
    if let Err(why) = write_atomic(path, kept) {
        witness::warn(
            channel::STORE,
            "the half line a power cut left could not be set aside",
            &[
                ("at", Fact::Path(path.to_path_buf())),
                ("why", Fact::Why(why.to_string())),
            ],
        );
        return Mended::Failed;
    }
    witness::warn(
        channel::STORE,
        "a half written event was set aside so the rest of the history could be read",
        &[
            ("at", Fact::Path(path.to_path_buf())),
            ("kept", Fact::Path(aside)),
            ("bytes", Fact::Count(tail.len())),
        ],
    );
    Mended::SetAside
}

/// Tisty never leaves a segment with nothing in it, so one that holds no bytes lost what it had.
pub fn emptied(device_dir: &Path) -> bool {
    super::segments_in(device_dir).is_ok_and(|found| {
        !found.is_empty()
            && found
                .iter()
                .all(|at| std::fs::metadata(at).is_ok_and(|m| m.len() == 0))
    })
}

#[cfg(test)]
#[path = "torn_test.rs"]
mod tests;
