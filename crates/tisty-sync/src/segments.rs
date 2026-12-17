use std::path::Path;

use tisty_core::witness::{self, Fact, channel};

use crate::{STORE, Trouble, copy_lines_onto, copy_onto, copy_unless_there, io, plainly};

pub(crate) type Named = std::collections::BTreeSet<std::ffi::OsString>;

#[derive(Clone, Copy)]
pub(crate) enum Toward {
    Folder,
    Home,
}

#[derive(Default)]
pub(crate) struct Alike(std::collections::BTreeMap<String, Named>);

impl Alike {
    pub(crate) fn of(&mut self, who: &str, theirs: &Path, mine: &Path) -> &Named {
        self.0
            .entry(who.to_string())
            .or_insert_with(|| alike_in(theirs, mine))
    }

    pub(crate) fn settled(&mut self, who: &str, theirs: &Path, mine: &Path, way: Toward) -> bool {
        let from = from_to(theirs, mine, way).0.to_path_buf();
        all_of(&from, self.of(who, theirs, mine))
    }

    pub(crate) fn carried(
        &mut self,
        who: &str,
        theirs: &Path,
        mine: &Path,
        way: Toward,
        again: bool,
    ) -> Result<usize, Trouble> {
        let (from, into) = from_to(theirs, mine, way);
        let (from, into) = (from.to_path_buf(), into.to_path_buf());
        let (done, beside) = copy_segments(&from, &into, again, self.of(who, theirs, mine))?;
        if done > 0 || beside > 0 {
            self.0.remove(who);
        }
        Ok(done)
    }
}

fn from_to<'a>(theirs: &'a Path, mine: &'a Path, way: Toward) -> (&'a Path, &'a Path) {
    match way {
        Toward::Folder => (mine, theirs),
        Toward::Home => (theirs, mine),
    }
}

fn alike_in(theirs: &Path, mine: &Path) -> Named {
    let Ok(offered) = tisty_core::store::segments_in(theirs) else {
        return Named::default();
    };
    offered
        .iter()
        .filter(|at| {
            at.file_name()
                .is_some_and(|named| same(at, &mine.join(named)))
        })
        .filter_map(|at| at.file_name().map(std::ffi::OsStr::to_os_string))
        .collect()
}

fn all_of(dir: &Path, known: &Named) -> bool {
    tisty_core::store::segments_in(dir)
        .map(|held| {
            !held.is_empty()
                && held
                    .iter()
                    .filter_map(|at| at.file_name())
                    .all(|named| known.contains(named))
        })
        .unwrap_or(false)
}

/// Segments and what sits beside them are counted apart: the first is what the round says it
/// brought home, the second only says the memo of what both sides hold is out of date.
pub(crate) fn copy_segments(
    from: &Path,
    into: &Path,
    again: bool,
    known: &Named,
) -> Result<(usize, usize), Trouble> {
    let carried = match tisty_core::store::segments_in(from) {
        Ok(carried) => carried,
        Err(e) => {
            if !matches!(&e, tisty_core::Error::Io(io) if io.kind() == std::io::ErrorKind::NotFound)
            {
                witness::warn(
                    channel::SYNC,
                    "segments unlistable",
                    &[
                        ("at", Fact::Path(from.to_path_buf())),
                        ("why", Fact::Why(e.to_string())),
                    ],
                );
            }
            return Ok((0, 0));
        }
    };
    if carried.is_empty() {
        return Ok((0, 0));
    }
    std::fs::create_dir_all(into).map_err(io)?;
    sweep(into);
    let found = beside_each(from);
    let mut done = 0;
    let mut beside_it = 0;
    for at in &carried {
        let Some(named) = at.file_name() else {
            continue;
        };
        let target = into.join(named);
        let closed = named.to_str().is_some_and(tisty_core::store::is_closed);
        let stands = !again
            && ((closed && known.contains(named))
                || same(at, &target)
                || (!closed && same_lines(at, &target)));
        if !stands {
            let spent = !closed
                && std::fs::read(at)
                    .is_ok_and(|bytes| tisty_core::store::left_over(&carried, at, &bytes));
            if spent {
                continue;
            }
            match closed {
                true => copy_onto(at, &target)?,
                false => copy_lines_onto(at, &target)?,
            }
            done += 1;
        }

        // After the segment, never before: a signature copied first would answer for fewer bytes
        // than the segment beside it, and read as a segment somebody tampered with.
        for kind in beside_this(&found, named) {
            let beside = at.with_extension(&kind);
            let there = target.with_extension(&kind);
            match beside.is_file() {
                true if again || !same(&beside, &there) => {
                    copy_onto(&beside, &there)?;
                    beside_it += 1;
                }
                true => {}
                // Nothing is taken away for being absent over there: whoever can write in that
                // folder could delete a signature, and taking ours with it is the downgrade.
                false => {}
            }
        }
    }
    Ok((done, beside_it))
}

type Kinds = std::collections::BTreeMap<String, std::collections::BTreeSet<String>>;

fn beside_each(dir: &Path) -> Kinds {
    let mut found = Kinds::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return found;
    };
    for named in entries
        .filter_map(|one| one.ok())
        .map(|one| one.file_name())
    {
        if let Some(named) = named.to_str()
            && let Some((stem, kind)) = tisty_core::store::beside_a_segment(named)
        {
            found
                .entry(stem.to_string())
                .or_default()
                .insert(kind.to_string());
        }
    }
    found
}

/// What this build knows to look for, and whatever else the far side happened to leave beside
/// the segment: a sibling a later build writes must travel, or it is lost as surely as deleted.
fn beside_this(found: &Kinds, segment: &std::ffi::OsStr) -> std::collections::BTreeSet<String> {
    let mut kinds: std::collections::BTreeSet<String> =
        ["count", tisty_core::signing::SIG].map(String::from).into();
    if let Some(stem) = Path::new(segment).file_stem().and_then(|one| one.to_str())
        && let Some(theirs) = found.get(stem)
    {
        kinds.extend(theirs.iter().cloned());
    }
    kinds
}

// A signature or a count changed beside segments held the same is still something new to check.
pub(crate) fn beside_differs(theirs: &Path, mine: &Path) -> bool {
    let Ok(segments) = tisty_core::store::segments_in(theirs) else {
        return false;
    };
    let found = beside_each(theirs);
    segments
        .iter()
        .filter_map(|at| at.file_name())
        .any(|named| {
            beside_this(&found, named).into_iter().any(|kind| {
                let there = theirs.join(named).with_extension(&kind);
                there.is_file() && !same(&there, &mine.join(named).with_extension(&kind))
            })
        })
}

// Checked and installed from this copy, so the folder changing in between changes nothing taken in.
pub(crate) fn staged(
    theirs: &Path,
    mine: &Path,
    known: &Named,
    into: &Path,
) -> std::io::Result<()> {
    let _ = std::fs::remove_dir_all(into);
    std::fs::create_dir_all(into)?;
    for entry in std::fs::read_dir(theirs)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let named = entry.file_name();
        let from = match known.contains(&named) && mine.join(&named).is_file() {
            true => mine.join(&named),
            false => entry.path(),
        };
        std::fs::copy(&from, into.join(&named))?;
    }
    Ok(())
}

pub(crate) fn sweep(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for at in entries.filter_map(|e| e.ok()).map(|e| e.path()) {
        let gone = at
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| tisty_core::parting::spent(&at, n));
        if gone && let Err(e) = std::fs::remove_file(&at) {
            witness::warn(
                channel::SYNC,
                "leftover not removed",
                &[
                    ("at", Fact::Path(at.clone())),
                    ("why", Fact::Why(e.to_string())),
                ],
            );
        }
    }
}

/// A live segment whose last line is still half written was copied without it, and stays copied.
fn same_lines(from: &Path, to: &Path) -> bool {
    let (Ok(here), Ok(there)) = (std::fs::read(from), std::fs::read(to)) else {
        return false;
    };
    let whole = here
        .iter()
        .rposition(|one| *one == b'\n')
        .map_or(0, |at| at + 1);
    whole < here.len() && here[..whole] == there[..]
}

pub(crate) fn same(from: &Path, to: &Path) -> bool {
    let (Ok(a), Ok(b)) = (std::fs::metadata(from), std::fs::metadata(to)) else {
        return false;
    };
    a.len() == b.len() && (a.len() == 0 || begins(to, from))
}

/// Every byte of `part` opens `whole`.
fn begins(whole: &Path, part: &Path) -> bool {
    use std::io::Read;

    let (Ok(here), Ok(there)) = (std::fs::File::open(whole), std::fs::File::open(part)) else {
        return false;
    };
    tisty_core::counting::opened();
    tisty_core::counting::opened();
    let mut here = std::io::BufReader::new(here);
    let mut there = std::io::BufReader::new(there);
    let mut one = [0u8; 16 * 1024];
    let mut two = [0u8; 16 * 1024];
    loop {
        let read = match there.read(&mut two) {
            Ok(0) => return true,
            Ok(read) => read,
            Err(_) => return false,
        };
        if here.read_exact(&mut one[..read]).is_err() || one[..read] != two[..read] {
            return false;
        }
    }
}

pub(crate) enum Grew {
    Yes,
    No,
    Cannot,
    Unread,
}

enum Whole {
    Said(Vec<u8>),
    Empty,
    Unread,
}

fn whole_of(device_dir: &Path) -> Whole {
    let Ok(segments) = tisty_core::store::segments_in(device_dir) else {
        return Whole::Unread;
    };
    let mut said = Vec::new();
    for at in &segments {
        let Ok(more) = std::fs::read(at) else {
            return Whole::Unread;
        };
        if tisty_core::store::left_over(&segments, at, &more) {
            continue;
        }
        said.extend(more);
    }
    if said.is_empty() {
        Whole::Empty
    } else {
        Whole::Said(said)
    }
}

pub(crate) fn one_grew_from_the_other(here: &Path, there: &Path) -> Grew {
    let (ours, theirs) = match (whole_of(here), whole_of(there)) {
        (Whole::Said(ours), Whole::Said(theirs)) => (ours, theirs),
        (Whole::Unread, _) | (_, Whole::Unread) => return Grew::Unread,
        _ => return Grew::Cannot,
    };
    let grew = if ours.len() <= theirs.len() {
        theirs.starts_with(&ours)
    } else {
        ours.starts_with(&theirs)
    };
    if grew { Grew::Yes } else { Grew::No }
}

#[cfg(test)]
pub(crate) fn hand_on(
    store: &Path,
    device: &str,
    dest: &Path,
    again: bool,
    alike: &mut Alike,
) -> Result<usize, Trouble> {
    hand_on_leaving(store, device, dest, again, alike).map(|(sent, _)| sent)
}

/// What was handed on, and the histories left behind that the folder holds no copy of.
pub(crate) fn hand_on_leaving(
    store: &Path,
    device: &str,
    dest: &Path,
    again: bool,
    alike: &mut Alike,
) -> Result<(usize, std::collections::BTreeSet<String>), Trouble> {
    let there = dest.join(STORE);
    let mut behind = std::collections::BTreeSet::new();
    let Ok(entries) = std::fs::read_dir(store) else {
        return Ok((0, behind));
    };
    let mut sent = 0;
    for entry in entries.filter_map(|e| e.ok()) {
        let named = entry.file_name();
        let Some(named) = named.to_str() else {
            continue;
        };
        if named.eq_ignore_ascii_case(device) || !entry.path().is_dir() {
            continue;
        }
        let theirs = there.join(named);
        if alike.settled(named, &theirs, &entry.path(), Toward::Folder) {
            put_back_beside(named, &entry.path(), &theirs);
            continue;
        }
        if !ours_reaches_further(&entry.path(), &theirs) {
            if !matches!(one_grew_from_the_other(&entry.path(), &theirs), Grew::Yes) {
                witness::warn(
                    channel::SYNC,
                    "a history this machine holds for another and the folder's copy have gone separate ways, so it was not handed on",
                    &[("at", Fact::Id(named.to_string()))],
                );
                behind.insert(named.to_string());
            }
            put_back_beside(named, &entry.path(), &theirs);
            continue;
        }
        plainly(&theirs)?;
        let done = alike.carried(named, &theirs, &entry.path(), Toward::Folder, again)?;
        if done > 0 {
            witness::note(
                channel::SYNC,
                "a history this machine was holding for another was handed on",
                &[
                    ("at", Fact::Id(named.to_string())),
                    ("sent", Fact::Count(done)),
                ],
            );
        }
        sent += done;
    }
    Ok((sent, behind))
}

fn put_back_beside(named: &str, mine: &Path, theirs: &Path) {
    let put_back = restore_beside(mine, theirs);
    if put_back > 0 {
        witness::note(
            channel::SYNC,
            "what sits beside a history this machine was keeping for another was put back",
            &[
                ("at", Fact::Id(named.to_string())),
                ("put", Fact::Count(put_back)),
            ],
        );
    }
}

fn restore_beside(mine: &Path, theirs: &Path) -> usize {
    let ours = beside_each(mine);
    let linked = std::fs::symlink_metadata(theirs).is_ok_and(|one| one.file_type().is_symlink());
    if ours.is_empty() || linked {
        return 0;
    }
    let (Ok(segments), Some(over_there)) = (
        tisty_core::store::segments_in(mine),
        beside_there_with_placeholders(theirs),
    ) else {
        return 0;
    };
    let mut put_back = 0;
    for at in segments {
        let Some(named) = at.file_name() else {
            continue;
        };
        let Some(kinds) = Path::new(named)
            .file_stem()
            .and_then(|one| one.to_str())
            .and_then(|stem| Some((ours.get(stem)?, over_there.get(stem))))
        else {
            continue;
        };
        let missing: Vec<&String> = kinds
            .0
            .iter()
            .filter(|kind| !kinds.1.is_some_and(|there| there.contains(*kind)))
            .collect();
        let target = theirs.join(named);
        if missing.is_empty() || !same(&at, &target) {
            continue;
        }
        for kind in missing {
            let from = at.with_extension(kind);
            match copy_unless_there(&from, &target.with_extension(kind)) {
                Ok(true) => put_back += 1,
                Ok(false) => {}
                Err(why) => witness::warn(
                    channel::SYNC,
                    "a signature or count beside a history kept for another could not be put back",
                    &[
                        ("at", Fact::Path(from)),
                        ("why", Fact::Why(format!("{why:?}"))),
                    ],
                ),
            }
        }
    }
    put_back
}

fn beside_there_with_placeholders(dir: &Path) -> Option<Kinds> {
    let mut found = Kinds::new();
    for named in std::fs::read_dir(dir)
        .ok()?
        .filter_map(|one| one.ok())
        .map(|one| one.file_name())
    {
        let Some(named) = named.to_str() else {
            continue;
        };
        let real = tisty_core::holes::named_away(named).unwrap_or(named);
        if let Some((stem, kind)) = tisty_core::store::beside_a_segment(real) {
            found
                .entry(stem.to_string())
                .or_default()
                .insert(kind.to_string());
        }
    }
    Some(found)
}

pub(crate) fn ours_went_missing(mine: &Path, theirs: &Path, known: &Named) -> bool {
    // A folder holding only lines of ours cannot hold more of them, so neither side is counted.
    if each_opens_ours(mine, theirs, known) {
        return false;
    }
    let held = match tisty_core::store::distinct_in(mine) {
        Ok(held) => held,
        Err(tisty_core::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => 0,
        Err(_) => return false,
    };
    if tisty_core::store::check_device(theirs).is_err() {
        return false;
    }
    let Ok(coming) = tisty_core::store::distinct_in(theirs) else {
        return false;
    };
    coming > held && (held == 0 || matches!(one_grew_from_the_other(mine, theirs), Grew::Yes))
}

fn each_opens_ours(mine: &Path, theirs: &Path, known: &Named) -> bool {
    let Ok(segments) = tisty_core::store::segments_in(theirs) else {
        return false;
    };
    segments.iter().all(|at| {
        at.file_name().is_some_and(|named| {
            let closed = named.to_str().is_some_and(tisty_core::store::is_closed);
            (closed && known.contains(named)) || opens(&mine.join(named), at)
        })
    })
}

fn opens(whole: &Path, part: &Path) -> bool {
    let (Ok(long), Ok(short)) = (std::fs::metadata(whole), std::fs::metadata(part)) else {
        return false;
    };
    long.is_file() && short.is_file() && short.len() <= long.len() && begins(whole, part)
}

fn unmeasured(at: &Path, e: &tisty_core::Error) -> bool {
    witness::warn(
        channel::SYNC,
        "a history could not be measured, so it was not handed on this round",
        &[
            ("at", Fact::Path(at.to_path_buf())),
            ("why", Fact::Why(e.to_string())),
        ],
    );
    false
}

pub(crate) fn ours_reaches_further(mine: &Path, theirs: &Path) -> bool {
    let ours = match tisty_core::store::distinct_in(mine) {
        Ok(ours) => ours,
        Err(e) => return unmeasured(mine, &e),
    };
    match tisty_core::store::check_device(theirs) {
        Ok(_) => {}
        Err(tisty_core::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            return ours > 0;
        }
        Err(e) => return unmeasured(theirs, &e),
    }
    let held = match tisty_core::store::distinct_in(theirs) {
        Ok(held) => held,
        Err(e) => return unmeasured(theirs, &e),
    };
    ours > held && (held == 0 || matches!(one_grew_from_the_other(mine, theirs), Grew::Yes))
}

#[cfg(test)]
#[path = "segments_test.rs"]
mod tests;
