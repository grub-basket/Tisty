use std::path::Path;

use tisty_core::model::{AGENT_TAG, TaskId};
use tisty_core::{Config, Paths, State};

use crate::carrying;
use crate::commands::{self, ledger};
use crate::sow::{Sowing, Sown, sow};
use crate::timed::{Measured, ratio};

#[derive(Clone, Copy, Debug)]
pub struct Asked {
    pub rounds: usize,
    pub sync: bool,
    pub small: usize,
    pub large: usize,
    pub attachments: bool,
}

fn named<'a>(all: &'a [Measured], name: &str) -> Option<&'a Measured> {
    all.iter().find(|one| one.name == name)
}

pub fn at(sown: &Sown, rounds: usize, tag: &str) -> tisty_core::Result<Vec<Measured>> {
    let mut out = commands::opening(&sown.paths, rounds.div_ceil(3).max(3), tag)?;
    let mut desk = ledger(&sown.paths)?;
    out.extend(commands::snapshots(&mut desk, sown, rounds, tag)?);
    out.extend(commands::completing(&mut desk, sown, rounds, tag)?);
    out.push(commands::writing(
        &mut desk,
        &sown.big_doc,
        rounds,
        &format!("save a large page {tag}"),
    )?);
    out.push(commands::writing(
        &mut desk,
        &sown.small_doc,
        rounds,
        &format!("save a short page {tag}"),
    )?);
    out.extend(commands::returning(&mut desk, sown, rounds, tag)?);
    drop(desk);
    out.extend(commands::commit_parts(sown, rounds, tag)?);
    out.extend(commands::beside_a_busy_writer(sown, rounds, tag)?);
    Ok(out)
}

pub fn synced(root: &Path, sown: &Sown, rounds: usize) -> tisty_core::Result<Vec<Measured>> {
    let (mut near, mut far, folder) = carrying::joined(root, sown)?;
    let mut out = carrying::first_rounds(&mut near, &mut far, &folder)?;
    out.extend(carrying::idle_rounds(&mut near, &folder, rounds)?);
    let crossed = carrying::crossing(&mut near, &mut far, &folder, sown, rounds, false)?;
    out.extend(carrying::crossing_measured(
        "sync: a tick on one machine",
        &crossed,
    ));
    let crossed = carrying::crossing(&mut near, &mut far, &folder, sown, rounds, true)?;
    out.extend(carrying::crossing_measured(
        "sync: an agent writes on one machine",
        &crossed,
    ));
    out.extend(carrying::a_page_crossing(
        &mut near,
        &mut far,
        &folder,
        &sown.small_doc,
        rounds.min(5),
    )?);
    let (_, during) = carrying::ticks_during_a_round(near, &mut far, &folder, sown, 3_000)?;
    out.extend(during);
    Ok(out)
}

pub fn synthetic(asked: Asked) -> tisty_core::Result<Vec<Measured>> {
    let today = jiff::ZonedDateTime::now().date();
    let small_room = tempfile::tempdir()?;
    let large_room = tempfile::tempdir()?;
    let small = sow(small_room.path(), &Sowing::of(asked.small), today)?;
    let large = sow(large_room.path(), &Sowing::of(asked.large), today)?;
    let (few, many) = (
        format!("{} open", asked.small),
        format!("{} open", asked.large),
    );
    let mut out = at(&small, asked.rounds, &few)?;
    out.extend(at(&large, asked.rounds, &many)?);
    let scaled = |what: &str| -> Option<Measured> {
        let over = named(&out, &format!("{what} {many}"))?;
        let under = named(&out, &format!("{what} {few}"))?;
        Some(ratio(format!("{what}: {many} over {few}"), over, under))
    };
    let ratios: Vec<Measured> = [
        "snapshot",
        "snapshot, counting the tags",
        "snapshot, all but the tags",
        "complete",
        "open",
        "snapshot bytes",
        "read again after an agent wrote",
        "back to the window after an agent wrote",
    ]
    .iter()
    .filter_map(|what| scaled(what))
    .collect();
    out.extend(ratios);
    if let (Some(large_page), Some(short_page)) = (
        named(&out, &format!("save a large page {many}")),
        named(&out, &format!("save a short page {many}")),
    ) {
        let page = ratio("save a page: 200 KB over 2 KB", large_page, short_page);
        out.push(page);
    }
    if asked.sync {
        out.extend(synced(large_room.path(), &large, asked.rounds)?);
    }
    Ok(out)
}

fn copied(from: &Path, into: &Path, leaving: &[&str]) -> std::io::Result<()> {
    std::fs::create_dir_all(into)?;
    for leaf in std::fs::read_dir(from)? {
        let leaf = leaf?;
        if leaving.iter().any(|one| leaf.file_name() == *one) {
            continue;
        }
        let to = into.join(leaf.file_name());
        match leaf.file_type()?.is_dir() {
            true => copied(&leaf.path(), &to, &[])?,
            false => {
                std::fs::copy(leaf.path(), to)?;
            }
        }
    }
    Ok(())
}

pub fn sandbox_only(data: &Path, config: &Path) -> Result<(), String> {
    let settled = |at: &Path| {
        at.canonicalize()
            .map_err(|e| format!("{}: {e}", at.display()))
    };
    let (data, config) = (settled(data)?, settled(config)?);
    let a_profile = |at: &Path| {
        at.parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name.eq_ignore_ascii_case("sandboxes"))
    };
    if !a_profile(&data) || !a_profile(&config) {
        return Err(
            "only a sandbox profile is measured: each folder is sandboxes/<profile>".into(),
        );
    }
    if Paths::new(&data, &config).the_persons_own() {
        return Err("these folders are the person's own store".into());
    }
    Ok(())
}

fn adopted(paths: Paths) -> tisty_core::Result<Sown> {
    let config = Config::load_or_init(&paths)?;
    let state: State = tisty_core::cache::project(&paths.store(), paths.cache())?;
    let open = |agent: bool| -> Vec<TaskId> {
        state
            .tasks
            .values()
            .filter(|task| task.is_open() && task.repeat.is_none())
            .filter(|task| task.tags.iter().any(|tag| tag.as_str() == AGENT_TAG) == agent)
            .map(|task| task.id)
            .collect()
    };
    let person_open = open(false);
    if person_open.is_empty() {
        return Err(tisty_core::Error::Io(std::io::Error::other(
            "the profile holds no open task of the person's to measure",
        )));
    }
    let agent_open = match open(true) {
        some if !some.is_empty() => some,
        _ => person_open.clone(),
    };
    let sized = |file: &str| {
        tisty_core::docs::resolve(&paths.docs(), file)
            .ok()
            .and_then(|at| std::fs::metadata(at).ok())
            .map_or(0, |told| told.len())
    };
    let mut docs: Vec<(u64, String)> = state
        .docs
        .values()
        .filter(|one| one.task_of.is_none())
        .map(|one| (sized(&one.file), one.file.clone()))
        .filter(|(bytes, _)| *bytes > 0)
        .collect();
    docs.sort();
    let big_doc = docs.last().map(|one| one.1.clone()).unwrap_or_default();
    let small_doc = docs
        .iter()
        .min_by_key(|(bytes, _)| bytes.abs_diff(2 * 1024))
        .map(|one| one.1.clone())
        .unwrap_or_default();
    Ok(Sown {
        machine: config.device_id.clone(),
        agent: config
            .agent_id
            .clone()
            .unwrap_or_else(|| config.device_id.clone()),
        paths,
        big_doc,
        small_doc,
        person_open,
        agent_open,
        today: jiff::ZonedDateTime::now().date(),
    })
}

pub fn profile(data: &Path, config: &Path, asked: Asked) -> Result<Vec<Measured>, String> {
    sandbox_only(data, config)?;
    let room = tempfile::tempdir().map_err(|e| e.to_string())?;
    let paths = crate::sow::paths_under(room.path());
    let leaving: &[&str] = if asked.attachments {
        &[]
    } else {
        &["attachments"]
    };
    copied(data, paths.data(), leaving).map_err(|e| e.to_string())?;
    copied(config, paths.config(), &[]).map_err(|e| e.to_string())?;
    let sown = adopted(paths).map_err(|e| e.to_string())?;
    let mut out = at(&sown, asked.rounds, "the profile").map_err(|e| e.to_string())?;
    if asked.sync {
        out.extend(synced(room.path(), &sown, asked.rounds).map_err(|e| e.to_string())?);
    }
    drop(room);
    Ok(out)
}

#[cfg(test)]
#[path = "run_test.rs"]
mod tests;
