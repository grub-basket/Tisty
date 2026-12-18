use crate::Pen;
use std::io::{Read, Seek};
use std::path::{Component, Path, PathBuf};

use crate::{
    Config, Error, Paths, Result, store,
    witness::{self, Fact, channel},
};

pub const CARRIED: [&str; 4] = ["store", "docs", crate::history::FOLDER, "attachments"];
const TASKS_AND_DOCS: [&str; 3] = ["store", "docs", crate::history::FOLDER];
// A copy made before documents had a history brings the one step back each of them kept.
const ONCE_CARRIED: [&str; 1] = ["originals"];
const BEFORE_A_CHANGE: &str = "before-a-change";
const BEFORE_JOINING: &str = "before-joining";
const BEFORE_KEPT: usize = 5;
pub const AT_MOST: u64 = 8 * 1024 * 1024 * 1024;
const AT_MOST_FILES: usize = 200_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub files: usize,
    pub bytes: u64,
    pub store_id: String,
    pub left_out: usize,
    pub left_out_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restored {
    pub files: usize,
    pub devices: usize,
}

pub fn write(data: &Path, into: &Path, aside: &Path, also: Option<&Path>) -> Result<Made> {
    crate::history::adopt_originals(data);
    written(data, into, aside, also, &CARRIED)
}

/// Tasks and documents as they are on this disk, kept before the way of syncing changes; the last few stay.
pub fn before_a_change(paths: &Paths, at: jiff::Timestamp) -> Result<PathBuf> {
    let kept = paths.private().join(BEFORE_A_CHANGE);
    std::fs::create_dir_all(&kept)?;
    let _ = crate::paths::ours_alone(&kept);
    let into = kept.join(format!(
        "{}-{:03}.zip",
        at.strftime("%Y%m%d-%H%M%S"),
        at.subsec_millisecond()
    ));
    crate::history::adopt_originals(paths.data());
    written(paths.data(), &into, paths.cache(), None, &TASKS_AND_DOCS)?;
    pruned(&kept, BEFORE_KEPT)?;
    Ok(into)
}

pub(crate) fn tasks_and_docs(data: &Path, into: &Path, aside: &Path) -> Result<Made> {
    crate::history::adopt_originals(data);
    // Kept as bytes, unread: a log that does not read whole is what such a copy is for.
    written_as_told(
        data,
        into,
        aside,
        None,
        &TASKS_AND_DOCS,
        &crate::State::replay(&[]),
    )
}

fn pruned(kept: &Path, leave: usize) -> Result<()> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(kept)?
        .filter_map(|one| one.ok().map(|one| one.path()))
        .filter(|one| one.extension().is_some_and(|ext| ext == "zip"))
        .collect();
    all.sort();
    let over = all.len().saturating_sub(leave);
    for old in all.into_iter().take(over) {
        let _ = std::fs::remove_file(old);
    }
    Ok(())
}

/// Where a machine that held nothing of the person's keeps what it had before taking a place's history;
/// the last few stay.
pub fn kept_before_joining(paths: &Paths, at: jiff::Timestamp) -> Result<PathBuf> {
    let kept = paths.private().join(BEFORE_JOINING);
    std::fs::create_dir_all(&kept)?;
    let _ = crate::paths::ours_alone(&kept);
    pruned(&kept, BEFORE_KEPT - 1)?;
    Ok(kept.join(format!(
        "{}-{:03}.zip",
        at.strftime("%Y%m%d-%H%M%S"),
        at.subsec_millisecond()
    )))
}

fn written(
    data: &Path,
    into: &Path,
    aside: &Path,
    also: Option<&Path>,
    folders: &[&str],
) -> Result<Made> {
    let told = crate::State::replay(&store::read_all(data.join("store"))?);
    written_as_told(data, into, aside, also, folders, &told)
}

fn written_as_told(
    data: &Path,
    into: &Path,
    aside: &Path,
    also: Option<&Path>,
    folders: &[&str],
    told: &crate::State,
) -> Result<Made> {
    let store_id = store::identity(data.join("store"))?;

    let named = into
        .file_name()
        .map(|one| one.to_string_lossy().into_owned())
        .unwrap_or_else(|| "backup".into());
    let named = format!("{named}.{}.part", std::process::id());

    let beside = into.with_file_name(&named);
    let part = if std::fs::File::create(&beside).is_ok() {
        beside
    } else {
        std::fs::create_dir_all(aside)?;
        aside.join(&named)
    };

    match fill(data, also, &part, store_id, told, folders) {
        Ok(made) => {
            place(&part, into)?;
            let _ = std::fs::remove_file(&part);
            Ok(made)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&part);
            Err(e)
        }
    }
}

fn place(part: &Path, into: &Path) -> std::io::Result<()> {
    if std::fs::rename(part, into).is_ok() {
        return Ok(());
    }

    let beside = into.with_extension(format!("part{}", std::process::id()));
    if std::fs::copy(part, &beside).is_ok() && std::fs::rename(&beside, into).is_ok() {
        witness::warn(channel::BACKUP, "backup placed by copying beside", &[]);
        return Ok(());
    }
    let _ = std::fs::remove_file(&beside);

    witness::warn(
        channel::BACKUP,
        "backup placed by overwriting, which is not atomic",
        &[],
    );
    let done = std::fs::copy(part, into).map(|_| ());
    if let Err(e) = &done {
        witness::error(
            channel::BACKUP,
            "backup could not be placed and may be torn",
            &[
                ("at", Fact::Path(into.into())),
                ("why", Fact::Why(e.to_string())),
            ],
        );
    }
    done
}

fn fill(
    data: &Path,
    also: Option<&Path>,
    into: &Path,
    store_id: String,
    told: &crate::State,
    folders: &[&str],
) -> Result<Made> {
    let file = std::fs::File::create(into)?;
    let _ = crate::paths::ours_alone(into);
    let mut zip = zip::ZipWriter::new(file);
    let mut made = Made {
        files: 0,
        bytes: 0,
        store_id,
        left_out: 0,
        left_out_bytes: 0,
    };
    let mut written: std::collections::BTreeSet<String> = Default::default();

    for folder in folders {
        let root = data.join(folder);
        for at in walk(&root) {
            packed(&mut zip, &mut made, &mut written, data, &at)?;
        }
    }

    if let Some(also) = also {
        for folder in ["attachments", "docs"] {
            for at in walk(&also.join(folder)) {
                if !carried_alone(also, &at) {
                    continue;
                }
                packed(&mut zip, &mut made, &mut written, also, &at)?;
            }
        }
    }

    // Some cloud and network drives refuse a flush; the zip is whole either way.
    let _ = zip.finish().map_err(zipped)?.sync_all();
    for (reference, (_, bytes)) in &told.kept {
        if !told.retired.contains(reference) && !written.contains(reference) {
            made.left_out += 1;
            made.left_out_bytes += bytes;
        }
    }
    Ok(made)
}

pub fn carried_alone(root: &Path, at: &Path) -> bool {
    if let Ok(rest) = at.strip_prefix(root.join("docs")) {
        let parts: Vec<&str> = rest
            .components()
            .filter_map(|one| one.as_os_str().to_str())
            .collect();
        return matches!(parts[..], [leaf] if crate::docs::a_body(leaf));
    }
    let Ok(rest) = at.strip_prefix(root.join("attachments")) else {
        return false;
    };
    let parts: Vec<&str> = rest
        .components()
        .filter_map(|one| one.as_os_str().to_str())
        .collect();
    // A store from before the move to one flat folder still holds its shelves.
    let leaf = match parts[..] {
        [leaf] => leaf,
        [shelf, leaf] if shelf.len() == 2 && shelf.bytes().all(|b| b.is_ascii_hexdigit()) => leaf,
        _ => return false,
    };
    !leaf.ends_with(".part") && crate::attach::stamped(leaf)
}

fn packed(
    zip: &mut zip::ZipWriter<std::fs::File>,
    made: &mut Made,
    written: &mut std::collections::BTreeSet<String>,
    from: &Path,
    at: &Path,
) -> Result<()> {
    let Ok(rest) = at.strip_prefix(from) else {
        return Ok(());
    };
    let Some(parts) = named(rest) else {
        return Ok(());
    };
    if parts
        .iter()
        .any(|one| matches!(one, std::borrow::Cow::Owned(_)))
    {
        witness::warn(
            channel::BACKUP,
            "a name this copy cannot spell went in spelled as close as it can be",
            &[("at", Fact::Path(at.to_path_buf()))],
        );
    }
    if kept_out(&parts) {
        return Ok(());
    }
    let named = rest.to_string_lossy().replace('\\', "/");
    if !written.insert(named.clone()) {
        return Ok(());
    }
    let weighs = std::fs::metadata(at)?.len();

    made.files += 1;
    made.bytes += weighs;
    if made.bytes > AT_MOST || made.files > AT_MOST_FILES {
        return Err(Error::TooBig);
    }

    zip.start_file(named, zip::write::SimpleFileOptions::default())
        .map_err(zipped)?;
    let mut file = std::fs::File::open(at)?;
    std::io::copy(&mut file, zip)?;
    Ok(())
}

pub fn read(paths: &Paths, from: &Path) -> Result<Restored> {
    crate::crossing::may_write(paths.data())?;
    within(paths, from, AT_MOST)
}

pub(crate) fn within(paths: &Paths, from: &Path, at_most: u64) -> Result<Restored> {
    let data = paths.data();
    let file = std::fs::File::open(from)?;
    let mut zip = zip::ZipArchive::new(file).map_err(zipped)?;

    let root = data.join("store");
    let theirs = named_in(&mut zip)?;
    let ours = store::peek_identity(&root);
    let free = ours.is_none()
        && store::read_all(&root)
            .map(|all| all.is_empty())
            .unwrap_or(false);
    match (&ours, theirs.is_empty()) {
        (_, false) if ours.as_ref() == Some(&theirs) || free => {}
        (None, true) if free => {}
        _ => {
            return Err(Error::OtherStore {
                theirs: if theirs.is_empty() {
                    from.display().to_string()
                } else {
                    theirs
                },
            });
        }
    }

    let staged = data.join(format!(".restoring-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staged);
    let done = unpack(&mut zip, &staged, at_most).and_then(|done| {
        store::read_all(staged.join("store"))?;
        if done.files == 0 || !staged.join("store").is_dir() {
            return Err(Error::OtherStore {
                theirs: from.display().to_string(),
            });
        }
        Ok(done)
    });
    let done = match done {
        Ok(done) => {
            if let Some(first) = &done.first {
                witness::warn(
                    channel::BACKUP,
                    "a copy holds entries this version does not put back, so they were left out",
                    &[
                        ("count", Fact::Id(done.leftover.to_string())),
                        ("first", Fact::Id(first.clone())),
                    ],
                );
            }
            done
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staged);
            return Err(e);
        }
    };

    let was = Config::load_or_init(paths)?;
    let mut config = was.clone();
    config.device_id = crate::DeviceId(crate::config::new_device_id());
    // The agent now runs on the machine's new id, which has to say so again for others to place it.
    config.agent_vouched = None;
    config.synced_at = None;
    config.heard_at = None;
    config.sync = None;
    config.restored_at = Some(jiff::Timestamp::now());
    // Remembered by the stamp above, so it comes after it; choosing nobody on purpose clears it.
    config.remember_shared(match &was.sync {
        Some(chosen) => chosen.remembered(),
        None => was.once_shared(),
    });
    config.save(paths)?;

    store::kept_before_the_store_goes(paths);

    let old = data.join(format!(".replaced-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&old);
    std::fs::create_dir_all(&old)?;
    if let Err(e) = swap(data, &staged, &old) {
        if was.save(paths).is_err() {
            witness::error(
                channel::BACKUP,
                "nothing was restored and the settings could not be put back either, so this machine may answer to another name and share with nobody",
                &[
                    ("device", Fact::Id(was.device_id.0.clone())),
                    (
                        "shared",
                        Fact::Why(
                            was.sync
                                .as_ref()
                                .and_then(crate::config::Sync::place)
                                .map_or_else(|| "none".to_string(), |at| at.display().to_string()),
                        ),
                    ),
                ],
            );
        }
        let _ = std::fs::remove_dir_all(&staged);
        return Err(e);
    }
    let _ = std::fs::remove_dir_all(&staged);
    let _ = std::fs::remove_dir_all(&old);
    let _ = std::fs::remove_dir_all(paths.cache());
    if store::secret_kept(paths).is_none() {
        witness::warn(
            channel::BACKUP,
            "a copy carries the store's name and not what proves it, so parcels this store handed out before will land as a stranger's",
            &[],
        );
    }
    crate::docs::forget_what_was_carried(data);
    crate::history::adopt_originals(data);
    said_goodbye(paths, &was.device_id, &config.device_id);

    Ok(Restored {
        files: done.files,
        devices: std::fs::read_dir(data.join("store"))
            .map(|entries| {
                entries
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                    .count()
            })
            .unwrap_or(0),
    })
}

fn said_goodbye(paths: &Paths, was: &crate::DeviceId, now: &crate::DeviceId) {
    if !paths.store().join(&was.0).is_dir() {
        return;
    }
    let told = crate::Store::open(paths.store(), now.clone())
        .map(|store| store.signing_with(crate::signing::mine(paths, now)))
        .and_then(|mut store| store.write_one(crate::Op::DeviceRemove { d: was.clone() }));
    if let Err(e) = told {
        witness::warn(
            channel::BACKUP,
            "the machine this one replaces stays on the list",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
}

fn swap(data: &Path, staged: &Path, old: &Path) -> Result<()> {
    let mut moved: Vec<&str> = Vec::new();
    for folder in brought_back() {
        let at = data.join(folder);
        if !at.exists() {
            continue;
        }
        if let Err(e) = std::fs::rename(&at, old.join(folder)) {
            undo(data, old, &moved);
            return Err(Error::Io(e));
        }
        moved.push(folder);
    }

    for folder in brought_back() {
        let fresh = staged.join(folder);
        if !fresh.exists() {
            continue;
        }
        if let Err(e) = std::fs::rename(&fresh, data.join(folder)) {
            for done in brought_back() {
                let at = data.join(done);
                if at.exists() && staged.join(done).exists() {
                    continue;
                }
                let _ = std::fs::rename(&at, staged.join(done));
            }
            undo(data, old, &moved);
            return Err(Error::Io(e));
        }
    }
    Ok(())
}

fn undo(data: &Path, old: &Path, moved: &[&str]) {
    for folder in moved {
        let at = data.join(folder);
        if at.exists() {
            let _ = std::fs::remove_dir_all(&at);
        }
        if let Err(e) = std::fs::rename(old.join(folder), &at) {
            witness::error(
                channel::BACKUP,
                "folder not put back",
                &[
                    ("at", Fact::Path(at.clone())),
                    ("why", Fact::Why(e.to_string())),
                ],
            );
        }
    }
}

fn handed_on(
    paths: &Paths,
    was: &crate::DeviceId,
    now: &crate::DeviceId,
    agent: Option<crate::DeviceId>,
) {
    if !crate::signing::handed_on(paths, was, now) {
        witness::warn(
            channel::BACKUP,
            "the key this machine was let in by did not move to its new name, so the others will ask for it again",
            &[("at", Fact::Id(now.0.clone()))],
        );
        return;
    }
    let mut agents: Vec<crate::DeviceId> = store::ledger(paths.store())
        .map(|told| {
            told.vouched
                .into_iter()
                .filter(|(_, (host, _))| host == was)
                .map(|(agent, _)| agent)
                .collect()
        })
        .unwrap_or_default();
    agents.extend(agent);
    if !crate::vouched::moved_home(paths.data(), was, now, &agents) {
        witness::warn(
            channel::BACKUP,
            "what this machine answered for as its own did not move to its new name, so it will ask about the ones already there",
            &[("at", Fact::Id(now.0.clone()))],
        );
    }
}

pub fn reset(paths: &Paths, into: &Path, aside: &Path, also: Option<&Path>) -> Result<Made> {
    reset_as(paths, into, aside, also, false)
}

pub fn reset_as(
    paths: &Paths,
    into: &Path,
    aside: &Path,
    also: Option<&Path>,
    let_in: bool,
) -> Result<Made> {
    let made = write(paths.data(), into, aside, also)?;
    set_aside(paths, let_in)?;
    Ok(made)
}

/// Moves this machine's history out of the way under a new name, for a backup already written.
pub fn set_aside(paths: &Paths, let_in: bool) -> Result<()> {
    let data = paths.data();
    let mut config = Config::load_or_init(paths)?;
    let was = config.device_id.clone();
    let now = crate::DeviceId(crate::config::new_device_id());
    config.device_id = now.clone();
    config.synced_at = None;
    config.heard_at = None;
    config.save(paths)?;
    if let_in {
        handed_on(paths, &was, &now, config.agent_id.clone());
    }

    store::kept_before_the_store_goes(paths);

    let old = data.join(format!(".resetting-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&old);
    std::fs::create_dir_all(&old)?;

    let mut moved: Vec<&str> = Vec::new();
    for folder in CARRIED {
        let at = data.join(folder);
        if !at.exists() {
            continue;
        }
        if let Err(e) = std::fs::rename(&at, old.join(folder)) {
            undo(data, &old, &moved);
            let _ = std::fs::remove_dir_all(&old);
            return Err(Error::Io(e));
        }
        moved.push(folder);
    }

    let _ = std::fs::remove_dir_all(&old);
    let _ = std::fs::remove_dir_all(paths.cache());
    crate::docs::forget_what_was_carried(data);
    Ok(())
}

fn rescued(dest: &Path) {
    let Ok(entries) = std::fs::read_dir(dest) else {
        return;
    };
    for at in entries.filter_map(|e| e.ok()).map(|e| e.path()) {
        let stale = at.is_dir()
            && at
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(".taking-over-"));
        if !stale {
            continue;
        }
        for folder in CARRIED {
            let back = dest.join(folder);
            if !back.exists()
                && at.join(folder).is_dir()
                && let Err(e) = std::fs::rename(at.join(folder), &back)
            {
                witness::error(
                    channel::BACKUP,
                    "a folder left behind by an interrupted take-over could not be put back",
                    &[
                        ("at", Fact::Path(back.clone())),
                        ("why", Fact::Why(e.to_string())),
                    ],
                );
            }
        }
        if std::fs::remove_dir(&at).is_err() {
            witness::warn(
                channel::BACKUP,
                "an interrupted take-over left things behind that could not be put back, so they were kept where they are",
                &[("at", Fact::Path(at.clone()))],
            );
        }
    }
}

fn only_one_taking_over(dest: &Path) -> Result<std::fs::File> {
    let gate = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dest.join(".taking-over.lock"))?;
    match gate.try_lock() {
        Ok(()) => Ok(gate),
        Err(std::fs::TryLockError::WouldBlock) => Err(Error::AlreadyRunning),
        Err(std::fs::TryLockError::Error(why)) => Err(why.into()),
    }
}

pub fn take_over(dest: &Path, ours: &str, into: &Path, aside: &Path) -> Result<Made> {
    let _gate = only_one_taking_over(dest)?;
    rescued(dest);
    let made = write(dest, into, aside, None)?;

    let old = dest.join(format!(".taking-over-{}", std::process::id()));
    if old.exists() {
        return Err(Error::AlreadyRunning);
    }
    std::fs::create_dir_all(&old)?;

    let mut moved: Vec<&str> = Vec::new();
    for folder in CARRIED {
        let at = dest.join(folder);
        if !at.exists() {
            continue;
        }
        if let Err(e) = std::fs::rename(&at, old.join(folder)) {
            undo(dest, &old, &moved);
            let _ = std::fs::remove_dir_all(&old);
            return Err(Error::Io(e));
        }
        moved.push(folder);
    }

    let _ = std::fs::remove_dir_all(&old);

    let store = dest.join("store");
    std::fs::create_dir_all(&store)?;
    store::write_atomic(&store.join(store::MARKER), ours.as_bytes())?;
    Ok(made)
}

pub fn leftovers(data: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(data) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|at| {
            at.is_dir()
                && at.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    n.starts_with(".restoring-")
                        || n.starts_with(".replaced-")
                        || n.starts_with(".resetting-")
                })
        })
        .collect()
}

struct Unpacked {
    files: usize,
    leftover: usize,
    first: Option<String>,
}

fn unpack<R: Read + Seek>(
    zip: &mut zip::ZipArchive<R>,
    into: &Path,
    at_most: u64,
) -> Result<Unpacked> {
    if zip.len() > AT_MOST_FILES {
        return Err(Error::TooBig);
    }
    let mut files = 0;
    let mut leftover = 0;
    let mut first: Option<String> = None;
    let mut bytes = 0u64;

    for i in 0..zip.len() {
        let mut held = zip.by_index(i).map_err(zipped)?;
        if held.is_dir() {
            continue;
        }
        let named = held.name().map(|one| one.into_owned()).ok();
        if named.as_deref().is_some_and(relay_record) {
            continue;
        }
        if named.as_deref().is_some_and(torn_named) {
            continue;
        }
        let Some(rest) = named.as_deref().and_then(safe) else {
            first.get_or_insert_with(|| {
                named.unwrap_or_else(|| String::from_utf8_lossy(held.name_raw()).into_owned())
            });
            leftover += 1;
            continue;
        };
        if held.size() > at_most.saturating_sub(bytes) {
            return Err(Error::TooBig);
        }

        let at = into.join(&rest);
        if let Some(parent) = at.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::fs::File::create(&at)?;
        let _ = crate::paths::ours_alone(&at);
        let room = at_most.saturating_sub(bytes).saturating_add(1);
        let written = std::io::copy(&mut held.by_ref().take(room), &mut file)?;
        if written >= room {
            return Err(Error::TooBig);
        }
        bytes = bytes.saturating_add(written);
        files += 1;
    }
    Ok(Unpacked {
        files,
        leftover,
        first,
    })
}

fn named_in<R: Read + Seek>(zip: &mut zip::ZipArchive<R>) -> Result<String> {
    let at = format!("store/{}", store::MARKER);
    match zip.by_name(&at) {
        Ok(mut held) => {
            let mut said = String::new();
            held.read_to_string(&mut said)?;
            Ok(said.trim().to_string())
        }
        Err(_) => Ok(String::new()),
    }
}

fn named(at: &Path) -> Option<Vec<std::borrow::Cow<'_, str>>> {
    at.components()
        .map(|part| match part {
            Component::Normal(one) => Some(one.to_string_lossy()),
            _ => None,
        })
        .collect()
}

fn kept_out(parts: &[std::borrow::Cow<'_, str>]) -> bool {
    let Some(leaf) = parts.last().map(|one| one.as_ref()) else {
        return true;
    };
    let under = parts.first().map(|one| one.as_ref()).unwrap_or_default();
    leaf == store::KEEP
        || crate::docs::a_lock(leaf)
        || crate::holes::marker(leaf)
        || (under == "attachments" && leaf.starts_with('.') && leaf.ends_with(".part"))
        || (under != "attachments" && (leaf.ends_with(".part") || leaf.ends_with(".tmp")))
        || (under == "store" && leaf == crate::relay::record::FILE)
        || torn_tail(parts)
}

/// A tail set aside never became a change: it restores nothing, so a copy neither takes it nor puts it back.
fn torn_tail(parts: &[std::borrow::Cow<'_, str>]) -> bool {
    matches!(parts.first().map(|one| one.as_ref()), Some("store"))
        && parts.last().is_some_and(|leaf| {
            Path::new(leaf.as_ref())
                .extension()
                .and_then(|one| one.to_str())
                == Some(store::TORN)
        })
}

fn brought_back() -> impl Iterator<Item = &'static str> {
    CARRIED.into_iter().chain(ONCE_CARRIED)
}

fn carried(at: &Path) -> bool {
    let Some(parts) = named(at) else {
        return false;
    };
    parts
        .first()
        .is_some_and(|under| brought_back().any(|one| one == under) && parts.len() > 1)
        && !kept_out(&parts)
}

fn torn_named(named: &str) -> bool {
    let parts: Vec<std::borrow::Cow<'_, str>> = named
        .split(['/', '\\'])
        .map(std::borrow::Cow::Borrowed)
        .collect();
    torn_tail(&parts)
}

fn relay_record(named: &str) -> bool {
    let parts: Vec<&str> = named.split(['/', '\\']).collect();
    matches!(parts[..], ["store", _, leaf] if leaf == crate::relay::record::FILE)
}

fn safe(named: &str) -> Option<PathBuf> {
    let at = Path::new(named);
    carried(at).then(|| at.to_path_buf())
}

fn walk(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                witness::warn(
                    channel::BACKUP,
                    "folder left out of the copy",
                    &[
                        ("at", Fact::Path(root.to_path_buf())),
                        ("why", Fact::Why(e.to_string())),
                    ],
                );
            }
            return found;
        }
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let at = entry.path();
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => found.extend(walk(&at)),
            Ok(kind) if kind.is_file() => found.push(at),
            _ => {}
        }
    }
    found.sort();
    found
}

fn zipped(e: zip::result::ZipError) -> Error {
    Error::Io(std::io::Error::other(e.to_string()))
}

#[cfg(test)]
#[path = "backup_test.rs"]
mod tests;
