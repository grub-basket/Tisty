use std::io::Write;
use std::time::Duration;

use tisty_core::event::{LogAdd, Said};
use tisty_core::history::Writer;
use tisty_core::model::TaskId;
use tisty_core::{Config, Op, Paths, Store};
use tisty_session::{Desk, Ledger};

use crate::sow::{Sown, ZONE};
use crate::timed::{Measured, Unit, timed};

pub fn ledger(paths: &Paths) -> tisty_core::Result<Ledger> {
    Ledger::open(paths.clone())
}

fn now() -> jiff::ZonedDateTime {
    jiff::Timestamp::now()
        .in_tz(ZONE)
        .unwrap_or_else(|_| jiff::ZonedDateTime::now())
}

pub struct Photo {
    pub bytes: usize,
    pub tasks: usize,
    pub json: Vec<u8>,
}

pub fn photographed(desk: &mut Ledger, today: jiff::civil::Date) -> tisty_core::Result<Photo> {
    desk.reload()?;
    let paths = desk.paths().clone();
    let spoken = Config::load(&paths.config_file())?.and_then(|one| one.locale);
    let photo =
        tisty_session::photo::taken(desk.state(), &paths, desk.config(), spoken, None, today)
            .map_err(|refused| {
                tisty_core::Error::Io(std::io::Error::other(format!("{refused:?}")))
            })?;
    let json = serde_json::to_vec(&photo)?;
    Ok(Photo {
        bytes: json.len(),
        tasks: photo.tasks.len(),
        json,
    })
}

fn cache_files(paths: &Paths) -> Vec<std::path::PathBuf> {
    ["read.db", "read.db-wal", "read.db-shm"]
        .iter()
        .map(|one| paths.cache().join(one))
        .collect()
}

pub fn opening(paths: &Paths, rounds: usize, tag: &str) -> tisty_core::Result<Vec<Measured>> {
    let mut cold = Vec::new();
    let mut warm = Vec::new();
    for _ in 0..rounds {
        for file in cache_files(paths) {
            let _ = std::fs::remove_file(file);
        }
        let (took, desk) = timed(|| ledger(paths));
        drop(desk?);
        cold.push(took);
        let (took, desk) = timed(|| ledger(paths));
        drop(desk?);
        warm.push(took);
    }
    Ok(vec![
        Measured::of_times(format!("open, no cache {tag}"), &cold),
        Measured::of_times(format!("open {tag}"), &warm),
    ])
}

pub fn snapshots(
    desk: &mut Ledger,
    sown: &Sown,
    rounds: usize,
    tag: &str,
) -> tisty_core::Result<Vec<Measured>> {
    let mut took = Vec::new();
    let mut tags = Vec::new();
    let mut last = None;
    for _ in 0..rounds {
        let (one, photo) = timed(|| photographed(desk, sown.today));
        let (counting, _) = timed(|| tisty_session::summing::tags_in_use(desk.state()));
        took.push(one);
        tags.push(counting);
        last = Some(photo?);
    }
    let mut untagged = desk.state().clone();
    for kept in untagged.docs.values_mut() {
        kept.tags.clear();
    }
    for task in untagged.tasks.values_mut() {
        task.tags
            .retain(|one| one.as_str() == tisty_core::model::AGENT_TAG);
    }
    let paths = desk.paths().clone();
    let mut rest = Vec::new();
    for _ in 0..rounds {
        let (one, photo) = timed(|| {
            tisty_session::photo::taken(&untagged, &paths, desk.config(), None, None, sown.today)
                .map(|photo| serde_json::to_vec(&photo).map(|json| json.len()))
        });
        photo.map_err(|refused| {
            tisty_core::Error::Io(std::io::Error::other(format!("{refused:?}")))
        })??;
        rest.push(one);
    }
    let photo = last.ok_or_else(|| tisty_core::Error::Io(std::io::Error::other("no rounds")))?;
    Ok(vec![
        Measured::of_times(format!("snapshot {tag}"), &took),
        Measured::of_times(format!("snapshot, counting the tags {tag}"), &tags),
        Measured::of_times(format!("snapshot, all but the tags {tag}"), &rest),
        Measured::once(
            format!("snapshot bytes {tag}"),
            Unit::Bytes,
            photo.bytes as f64,
        ),
        Measured::once(
            format!("snapshot tasks {tag}"),
            Unit::Count,
            photo.tasks as f64,
        ),
    ])
}

pub fn completing(
    desk: &mut Ledger,
    sown: &Sown,
    rounds: usize,
    tag: &str,
) -> tisty_core::Result<Vec<Measured>> {
    let mut alone = Vec::new();
    let mut with_photo = Vec::new();
    let mut written = Vec::new();
    let ids: Vec<TaskId> = sown
        .person_open
        .iter()
        .rev()
        .take(rounds)
        .copied()
        .collect();
    for id in ids {
        let before = tisty_core::store::read_all(desk.paths().store())?.len();
        let (one, done) =
            timed(|| tisty_session::tasks::complete(desk, id, &[], None, now(), |_, _| {}));
        done.map_err(|refused| {
            tisty_core::Error::Io(std::io::Error::other(format!("{refused:?}")))
        })?;
        let (photo, shot) = timed(|| photographed(desk, sown.today));
        shot?;
        alone.push(one);
        with_photo.push(one + photo);
        written.push(tisty_core::store::read_all(desk.paths().store())?.len() - before);
    }
    let events = written.iter().copied().max().unwrap_or(0);
    Ok(vec![
        Measured::of_times(format!("complete {tag}"), &alone),
        Measured::of_times(format!("complete and snapshot {tag}"), &with_photo),
        Measured::once(
            format!("events written by a complete {tag}"),
            Unit::Count,
            events as f64,
        ),
    ])
}

pub fn writing(
    desk: &mut Ledger,
    file: &str,
    rounds: usize,
    name: &str,
) -> tisty_core::Result<Measured> {
    let root = desk.paths().docs();
    let data = desk.paths().data().to_path_buf();
    let mut took = Vec::new();
    for round in 0..rounds {
        let was = tisty_core::docs::read(&root, file)?;
        let body = format!("{was}\nUna línea más, la {round}.\n");
        let (one, done) = timed(|| -> tisty_core::Result<()> {
            let alone = tisty_core::docs::hold(&root).ok_or_else(|| {
                tisty_core::Error::Io(std::io::Error::other("the documents are held"))
            })?;
            let _ = tisty_core::docs::read(&root, file)?;
            tisty_core::docs::write_by(&alone, &Writer::now(&data, None), file, &body)?;
            let _ = tisty_core::docs::told_of(&root, file);
            drop(alone);
            let mut ops = desk.state().settling(file, &body);
            if let Some(kept) = desk.state().docs.values().find(|one| one.file == file) {
                ops.push(Op::DocSaid {
                    id: kept.id,
                    d: Said::of(&body),
                });
            }
            desk.commit_all(ops)
        });
        done?;
        took.push(one);
    }
    Ok(Measured::of_times(name, &took))
}

pub fn returning(
    desk: &mut Ledger,
    sown: &Sown,
    rounds: usize,
    tag: &str,
) -> tisty_core::Result<Vec<Measured>> {
    let mut agent = Store::open(sown.paths.store(), sown.agent.clone())?
        .signing_with(tisty_core::signing::mine(&sown.paths, &sown.agent))
        .speaking_through(Some("claude-code".into()));
    let mut took = Vec::new();
    let mut reloads = Vec::new();
    for round in 0..rounds {
        let id = sown.agent_open[round % sown.agent_open.len()];
        let entry = ulid::Ulid::generate();
        agent.append_batch(vec![Op::TaskLog {
            id,
            d: LogAdd::new(entry, format!("Nota del agente {round}")).in_zone(Some(ZONE.into())),
        }])?;
        let (reload, read) = timed(|| desk.reload());
        read?;
        let (photo, shot) = timed(|| photographed(desk, sown.today));
        shot?;
        reloads.push(reload);
        took.push(reload + photo);
    }
    Ok(vec![
        Measured::of_times(format!("read again after an agent wrote {tag}"), &reloads),
        Measured::of_times(
            format!("back to the window after an agent wrote {tag}"),
            &took,
        ),
    ])
}

pub fn commit_parts(sown: &Sown, rounds: usize, tag: &str) -> tisty_core::Result<Vec<Measured>> {
    let store_root = sown.paths.store();
    let mut fsyncs = Vec::new();
    let mut prints = Vec::new();
    let mut appends = Vec::new();
    let mut advances = Vec::new();
    let mut heard = Vec::new();
    let mut store = Store::open(&store_root, sown.machine.clone())?;
    let mut state = tisty_core::cache::project(&store_root, sown.paths.cache())?;
    let mut cache = tisty_core::cache::Cache::open(sown.paths.cache())?;
    let floor = store_root
        .join(sown.machine.0.as_str())
        .join("gauge-floor.tmp");
    for round in 0..rounds {
        let (one, done) = timed(|| -> std::io::Result<()> {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&floor)?;
            file.write_all(&[b'x'; 300])?;
            file.sync_all()
        });
        done?;
        fsyncs.push(one);
        let (one, before) = timed(|| tisty_core::cache::fingerprint(&store_root));
        prints.push(one);
        let id = sown.person_open[round % sown.person_open.len()];
        let op = Op::TaskLog {
            id,
            d: LogAdd::new(ulid::Ulid::generate(), format!("medida {round}"))
                .in_zone(Some(ZONE.into())),
        };
        let (one, events) = timed(|| store.append_batch(vec![op]));
        let events = events?;
        appends.push(one);
        for event in &events {
            state.apply(event);
        }
        let (one, _) = timed(|| {
            tisty_core::cache::advance(cache.as_mut(), &state, &events, &store_root, false)
        });
        advances.push(one);
        let after = tisty_core::cache::fingerprint(&store_root);
        let (one, _) = timed(|| tisty_core::event::written_between(&before, &after));
        heard.push(one);
    }
    let _ = std::fs::remove_file(floor);
    Ok(vec![
        Measured::of_times(format!("write: fsync of one line alone {tag}"), &fsyncs),
        Measured::of_times(format!("write: fingerprint of the store {tag}"), &prints),
        Measured::of_times(format!("write: lock, line and fsync {tag}"), &appends),
        Measured::of_times(format!("write: SQLite cache {tag}"), &advances),
        Measured::of_times(format!("write: the kinds a plugin hears {tag}"), &heard),
    ])
}

pub fn beside_a_busy_writer(
    sown: &Sown,
    rounds: usize,
    tag: &str,
) -> tisty_core::Result<Vec<Measured>> {
    let store_root = sown.paths.store();
    let busy = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let other = {
        let (store_root, device, busy, ids) = (
            store_root.clone(),
            sown.machine.clone(),
            busy.clone(),
            sown.person_open.clone(),
        );
        std::thread::spawn(move || -> tisty_core::Result<usize> {
            let mut store = Store::open(&store_root, device)?;
            let mut wrote = 0;
            while busy.load(std::sync::atomic::Ordering::Relaxed) {
                let id = ids[wrote % ids.len()];
                store.append_batch(vec![Op::TaskLog {
                    id,
                    d: LogAdd::new(ulid::Ulid::generate(), "otra mano").in_zone(Some(ZONE.into())),
                }])?;
                wrote += 1;
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok(wrote)
        })
    };
    let mut store = Store::open(&store_root, sown.machine.clone())?;
    let mut took = Vec::new();
    let mut refused = 0;
    for round in 0..rounds {
        let id = sown.person_open[round % sown.person_open.len()];
        let (one, done) = timed(|| {
            store.append_batch(vec![Op::TaskLog {
                id,
                d: LogAdd::new(ulid::Ulid::generate(), "esta mano").in_zone(Some(ZONE.into())),
            }])
        });
        match done {
            Ok(_) => took.push(one),
            Err(_) => refused += 1,
        }
        std::thread::sleep(Duration::from_millis(3));
    }
    busy.store(false, std::sync::atomic::Ordering::Relaxed);
    let _ = other.join();
    Ok(vec![
        Measured::of_times(
            format!("write while another hand of the same device writes {tag}"),
            &took,
        ),
        Measured::once(
            format!("writes refused for a held lock {tag}"),
            Unit::Count,
            f64::from(refused),
        ),
    ])
}

#[cfg(test)]
#[path = "commands_test.rs"]
mod tests;
