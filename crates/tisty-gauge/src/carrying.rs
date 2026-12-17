use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tisty_carrier::{Carrier, Folder, Here, Moved, Reached, Round, Stage, Way};
use tisty_core::event::LogAdd;
use tisty_core::{Config, DeviceKind, Op, Paths, Store, signing, vouched};
use tisty_session::{Desk, Ledger};

use crate::commands::photographed;
use crate::sow::{Sown, ZONE, paths_under};
use crate::timed::{Measured, Unit, timed};

pub struct Twin {
    pub paths: Paths,
    pub here: Here,
    pub desk: Ledger,
}

#[derive(Default, Clone, Copy)]
pub struct Stages {
    pub log: Duration,
    pub papers: Duration,
    pub attachments: Duration,
    pub rest: Duration,
    pub whole: Duration,
}

pub struct Rounded {
    pub moved: Moved,
    pub stages: Stages,
}

fn trouble(why: impl std::fmt::Debug) -> tisty_core::Error {
    tisty_core::Error::Io(std::io::Error::other(format!("{why:?}")))
}

fn stages_of(began: Instant, heard: &[(Instant, Reached)], ended: Instant) -> Stages {
    let pages = |said: &Reached| {
        matches!(
            said,
            Reached::Papers
                | Reached::Along {
                    stage: Stage::Papers,
                    ..
                }
        )
    };
    let taken = |said: &Reached| {
        matches!(
            said,
            Reached::Kept { .. }
                | Reached::Along {
                    stage: Stage::Attachments,
                    ..
                }
        )
    };
    let first_page = heard
        .iter()
        .find(|(_, said)| pages(said))
        .map(|(at, _)| *at);
    let last_page = heard
        .iter()
        .rev()
        .find(|(_, said)| pages(said))
        .map(|(at, _)| *at);
    let log_end = first_page.unwrap_or_else(|| {
        heard
            .iter()
            .filter(|(_, said)| {
                matches!(
                    said,
                    Reached::Log
                        | Reached::Along {
                            stage: Stage::Log,
                            ..
                        }
                )
            })
            .map(|(at, _)| *at)
            .max()
            .unwrap_or(began)
    });
    let pages_end = last_page.unwrap_or(log_end).max(log_end);
    let attachments_end = heard
        .iter()
        .filter(|(at, said)| taken(said) && *at >= pages_end)
        .map(|(at, _)| *at)
        .max()
        .unwrap_or(pages_end);
    Stages {
        log: log_end - began,
        papers: pages_end - log_end,
        attachments: attachments_end - pages_end,
        rest: ended.saturating_duration_since(attachments_end),
        whole: ended - began,
    }
}

pub fn round(twin: &Twin, folder: &Folder, way: Way) -> tisty_core::Result<Rounded> {
    let alive: Vec<String> = twin
        .desk
        .state()
        .docs
        .values()
        .map(|one| one.file.clone())
        .collect();
    let holds = twin.desk.config().holds();
    let mut heard: Vec<(Instant, Reached)> = Vec::new();
    let began = Instant::now();
    let moved = {
        let mut saying = |said: Reached| heard.push((Instant::now(), said));
        folder
            .carry(
                &twin.here,
                Round {
                    way,
                    alive: &alive,
                    holds,
                    saying: &mut saying,
                },
            )
            .map_err(trouble)?
    };
    let ended = Instant::now();
    Ok(Rounded {
        moved,
        stages: stages_of(began, &heard, ended),
    })
}

fn twin_of(paths: Paths) -> tisty_core::Result<Twin> {
    let desk = Ledger::open(paths.clone())?;
    let here = Here::of(&paths, desk.config());
    Ok(Twin { paths, here, desk })
}

fn trusted(one: &Paths, other: &Paths) -> tisty_core::Result<()> {
    for (who, said) in vouched::all_confirmed(other.data()) {
        vouched::confirm(one.data(), &who, &said.key);
    }
    Ok(())
}

pub fn joined(root: &Path, sown: &Sown) -> tisty_core::Result<(Twin, Twin, Folder)> {
    let shared = root.join("shared");
    std::fs::create_dir_all(&shared)?;
    let other = paths_under(&root.join("other"));
    let mut config = Config::load_or_init(&other)?;
    config.locale = Some("es".into());
    config.save(&other)?;
    let key = signing::mine(&other, &config.device_id);
    if let Some(key) = &key {
        vouched::confirm(other.data(), &config.device_id, &signing::shown(key));
    }
    trusted(&other, &sown.paths)?;
    trusted(&sown.paths, &other)?;
    Ok((
        twin_of(sown.paths.clone())?,
        twin_of(other)?,
        Folder::at(shared),
    ))
}

fn staged(name: &str, rounded: &[Stages]) -> Vec<Measured> {
    let pick = |part: fn(&Stages) -> Duration| rounded.iter().map(part).collect::<Vec<_>>();
    vec![
        Measured::of_times(format!("{name}: whole"), &pick(|one| one.whole)),
        Measured::of_times(
            format!("{name}: log, until the pages"),
            &pick(|one| one.log),
        ),
        Measured::of_times(format!("{name}: pages"), &pick(|one| one.papers)),
        Measured::of_times(
            format!("{name}: attachments taken"),
            &pick(|one| one.attachments),
        ),
        Measured::of_times(format!("{name}: the rest"), &pick(|one| one.rest)),
    ]
}

pub fn first_rounds(
    near: &mut Twin,
    far: &mut Twin,
    folder: &Folder,
) -> tisty_core::Result<Vec<Measured>> {
    let sent = round(near, folder, Way::Both)?;
    let taken = round(far, folder, Way::Both)?;
    let (caught_up, read) = timed(|| far.desk.reproject());
    read?;
    let device = far.desk.config().device_id.clone();
    let key = signing::mine(&far.paths, &device);
    far.desk.commit_all(vec![Op::DeviceJoin {
        d: device,
        k: Some(DeviceKind::Machine),
        p: key.as_ref().map(signing::shown),
    }])?;
    round(far, folder, Way::Push)?;
    let back = round(near, folder, Way::Both)?;
    near.desk.reproject()?;
    let mut out = staged(
        "sync: first round, the machine with the store",
        &[sent.stages],
    );
    out.extend(staged(
        "sync: first round, a machine that joins",
        &[taken.stages],
    ));
    out.push(Measured::once(
        "sync: pieces a joining machine brought",
        Unit::Count,
        taken.moved.brought as f64,
    ));
    out.push(Measured::of_times(
        "sync: reading the store again after joining",
        &[caught_up],
    ));
    out.push(Measured::of_times(
        "sync: the first machine hears of the second",
        &[back.stages.whole],
    ));
    Ok(out)
}

pub fn idle_rounds(
    near: &mut Twin,
    folder: &Folder,
    rounds: usize,
) -> tisty_core::Result<Vec<Measured>> {
    let mut took = Vec::new();
    for _ in 0..rounds {
        took.push(round(near, folder, Way::Both)?.stages.whole);
    }
    Ok(vec![Measured::of_times(
        "sync: a round with nothing new",
        &took,
    )])
}

pub struct Crossing {
    pub pushed: Vec<Stages>,
    pub pulled: Vec<Stages>,
    pub read: Vec<Duration>,
    pub whole: Vec<Duration>,
    pub missed: usize,
}

pub fn crossing(
    near: &mut Twin,
    far: &mut Twin,
    folder: &Folder,
    sown: &Sown,
    rounds: usize,
    by_agent: bool,
) -> tisty_core::Result<Crossing> {
    let mut agent = Store::open(sown.paths.store(), sown.agent.clone())?
        .signing_with(signing::mine(&sown.paths, &sown.agent))
        .speaking_through(Some("claude-code".into()));
    let mut out = Crossing {
        pushed: Vec::new(),
        pulled: Vec::new(),
        read: Vec::new(),
        whole: Vec::new(),
        missed: 0,
    };
    for n in 0..rounds {
        let id = sown.agent_open[n % sown.agent_open.len()];
        let entry = ulid::Ulid::generate();
        let op = Op::TaskLog {
            id,
            d: LogAdd::new(entry, format!("Cambio {n}")).in_zone(Some(ZONE.into())),
        };
        let began = Instant::now();
        match by_agent {
            true => {
                agent.append_batch(vec![op])?;
                near.desk.reload()?;
            }
            false => near.desk.commit_all(vec![op])?,
        }
        let pushed = round(near, folder, Way::Push)?;
        let pulled = round(far, folder, Way::Pull)?;
        let (read, photo) = timed(|| photographed(&mut far.desk, sown.today));
        photo?;
        out.whole.push(began.elapsed());
        let seen = far
            .desk
            .state()
            .tasks
            .get(&id)
            .is_some_and(|task| task.log.iter().any(|one| one.id == entry));
        if !seen {
            out.missed += 1;
        }
        out.pushed.push(pushed.stages);
        out.pulled.push(pulled.stages);
        out.read.push(read);
    }
    Ok(out)
}

pub fn crossing_measured(name: &str, crossed: &Crossing) -> Vec<Measured> {
    let mut out = vec![Measured::of_times(
        format!("{name}: work from the change to the other screen"),
        &crossed.whole,
    )];
    out.extend(staged(
        &format!("{name}: the round that sends"),
        &crossed.pushed,
    ));
    out.extend(staged(
        &format!("{name}: the round that brings"),
        &crossed.pulled,
    ));
    out.push(Measured::of_times(
        format!("{name}: the other window reads and paints"),
        &crossed.read,
    ));
    out.push(Measured::once(
        format!("{name}: changes not seen on the other machine"),
        Unit::Count,
        crossed.missed as f64,
    ));
    out
}

pub fn a_page_crossing(
    near: &mut Twin,
    far: &mut Twin,
    folder: &Folder,
    file: &str,
    rounds: usize,
) -> tisty_core::Result<Vec<Measured>> {
    let mut pushed = Vec::new();
    let mut pulled = Vec::new();
    for _ in 0..rounds {
        crate::commands::writing(&mut near.desk, file, 1, "")?;
        pushed.push(round(near, folder, Way::Push)?.stages);
        pulled.push(round(far, folder, Way::Pull)?.stages);
        far.desk.reload()?;
    }
    let mut out = staged("sync: a page edited, the round that sends", &pushed);
    out.extend(staged(
        "sync: a page edited, the round that brings",
        &pulled,
    ));
    Ok(out)
}

pub fn ticks_during_a_round(
    near: Twin,
    far: &mut Twin,
    folder: &Folder,
    sown: &Sown,
    inflow: usize,
) -> tisty_core::Result<(Twin, Vec<Measured>)> {
    let device = far.desk.config().device_id.clone();
    let mut theirs = Store::open(far.paths.store(), device)?
        .signing_with(signing::mine(&far.paths, &far.desk.config().device_id));
    let ids: Vec<_> = sown.person_open.clone();
    let mut ops = Vec::new();
    for n in 0..inflow {
        ops.push(Op::TaskLog {
            id: ids[n % ids.len()],
            d: LogAdd::new(ulid::Ulid::generate(), format!("Desde el otro equipo {n}"))
                .in_zone(Some(ZONE.into())),
        });
    }
    theirs.append_batch(ops)?;
    far.desk.reload()?;
    round(far, folder, Way::Push)?;

    let calm = ticked_while(near.desk, &sown.person_open, None)?;
    let desk = calm.desk;
    let here = near.here.clone();
    let paths = near.paths.clone();
    let rounding = Arc::new(AtomicBool::new(true));
    let folder_there = folder.clone();
    let carrying = {
        let rounding = rounding.clone();
        let near_shadow = Twin {
            paths: paths.clone(),
            here: here.clone(),
            desk: Ledger::open(paths.clone())?,
        };
        std::thread::spawn(move || {
            let done = round(&near_shadow, &folder_there, Way::Pull);
            rounding.store(false, Ordering::Relaxed);
            done.map(|one| one.stages.whole)
        })
    };
    let busy = ticked_while(desk, &sown.person_open, Some(rounding.clone()));
    let took = carrying
        .join()
        .map_err(|_| trouble("the round panicked"))??;
    let busy = busy?;
    let mut desk = busy.desk;
    let (caught_up, read) = timed(|| desk.reproject());
    read?;
    let out = vec![
        Measured::of_times("sync: a tick with no round running", &calm.ticks),
        Measured::of_times("sync: a tick while a round brings lines", &busy.ticks),
        Measured::once(
            "sync: ticks during that round",
            Unit::Count,
            busy.ticks.len() as f64,
        ),
        Measured::of_times(format!("sync: a round that brings {inflow} lines"), &[took]),
        Measured::of_times(
            format!("sync: reading the store again after {inflow} lines"),
            &[caught_up],
        ),
    ];
    Ok((Twin { paths, here, desk }, out))
}

struct Ticked {
    desk: Ledger,
    ticks: Vec<Duration>,
}

fn ticked_while(
    mut desk: Ledger,
    ids: &[tisty_core::model::TaskId],
    until: Option<Arc<AtomicBool>>,
) -> tisty_core::Result<Ticked> {
    let mut ticks = Vec::new();
    let mut n = 0;
    loop {
        let going = until
            .as_ref()
            .map_or(n < 15, |flag| flag.load(Ordering::Relaxed));
        if !going || n > 400 {
            break;
        }
        let id = ids[(n * 7) % ids.len()];
        let op = Op::TaskLog {
            id,
            d: LogAdd::new(ulid::Ulid::generate(), format!("tic {n}")).in_zone(Some(ZONE.into())),
        };
        let (took, done) = timed(|| desk.commit_all(vec![op]));
        done?;
        ticks.push(took);
        n += 1;
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(Ticked { desk, ticks })
}

#[cfg(test)]
#[path = "carrying_test.rs"]
mod tests;
