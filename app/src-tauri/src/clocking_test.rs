use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tisty_core::event::{DocAdd, LogAdd, PageChange, Paged, Said, TaskAdd};
use tisty_core::{Op, Paths, TaskId};

use super::Clock;
use crate::Session;

const TASKS: usize = 2_000;
const PAGED: usize = 300;
const NOTES: usize = 8;
const ROUNDS: usize = 60;
const CLICKS: Duration = Duration::from_millis(15);

fn somewhere(kept: &tempfile::TempDir) -> Paths {
    Paths::new(kept.path().join("data"), kept.path().join("config"))
}

fn state_heading() -> &'static str {
    tisty_core::task_state::headings()[0]
}

fn seeded(paths: &Paths) -> (Session, Vec<TaskId>) {
    let mut session = Session::at(paths.clone()).unwrap();
    let ids: Vec<TaskId> = (0..TASKS).map(|_| ulid::Ulid::generate()).collect();
    for (n, lot) in ids.chunks(200).enumerate() {
        let ops = lot
            .iter()
            .enumerate()
            .map(|(i, id)| Op::TaskAdd {
                id: *id,
                d: TaskAdd::new(format!("tarea {n}-{i}"), format!("a{n:03}{i:03}")),
            })
            .collect();
        session.commit_all(ops).unwrap();
    }
    let root = paths.docs();
    let section = state_heading().trim_start_matches("## ").to_string();
    for (n, id) in ids.iter().take(PAGED).enumerate() {
        let said = match n % 3 {
            0 => "Bloqueada: esperando la llave",
            _ => "Avanza: falta revisar el informe",
        };
        let body = format!(
            "# tarea {n}\n\n{}\n\n{said}\n\n## Notas\n\n{}\n",
            state_heading(),
            "Una línea de contexto que hace crecer la página.\n".repeat(40)
        );
        let file = tisty_core::task_docs::file_at(*id, 0);
        tisty_core::docs::write(&root, &file, &body).unwrap();
        let mut ops = vec![
            Op::DocAdd {
                id: tisty_core::task_docs::id_at(*id, 0),
                d: DocAdd {
                    file,
                    order: format!("d{n:05}"),
                    said: Some(Said::of(&body)),
                    task_of: Some(*id),
                    ..DocAdd::default()
                },
            },
            Op::TaskPaged {
                id: *id,
                d: Paged {
                    section: section.clone(),
                    change: PageChange::Added,
                },
            },
        ];
        ops.extend((0..NOTES).map(|k| Op::TaskLog {
            id: *id,
            d: LogAdd::new(
                ulid::Ulid::generate(),
                format!("nota {k} con algo de texto para pesar como una real"),
            ),
        }));
        session.commit_all(ops).unwrap();
    }
    (session, ids)
}

struct Times {
    waited: Vec<Duration>,
    worked: Vec<Duration>,
}

impl Times {
    fn new() -> Self {
        Self {
            waited: Vec::new(),
            worked: Vec::new(),
        }
    }

    fn take(&mut self, clock: &Clock) {
        self.waited.push(clock.waited());
        self.worked.push(clock.worked());
    }

    fn told(&mut self, what: &str) {
        let (w50, w95) = spread(&mut self.waited);
        let (k50, k95) = spread(&mut self.worked);
        println!(
            "| {what} | {} | {:.2} | {:.2} | {:.2} | {:.2} |",
            self.worked.len(),
            w50,
            w95,
            k50,
            k95
        );
    }
}

fn spread(all: &mut [Duration]) -> (f64, f64) {
    all.sort();
    let at = |q: f64| all[((all.len() - 1) as f64 * q).round() as usize].as_secs_f64() * 1e3;
    (at(0.5), at(0.95))
}

#[test]
#[ignore = "a measurement: cargo test -p tisty-gui --release --lib weighs -- --ignored --nocapture"]
fn weighs_the_hot_commands_with_and_without_a_snapshot_running_beside() {
    let kept = tempfile::tempdir().unwrap();
    let paths = somewhere(&kept);
    let (session, ids) = seeded(&paths);

    let began = Instant::now();
    let copies = 20;
    for _ in 0..copies {
        std::hint::black_box(tisty_core::State::clone(&session.state));
    }
    let copied = began.elapsed().as_secs_f64() * 1e3 / copies as f64;
    let session = Arc::new(Mutex::new(session));

    println!("\n{TASKS} tasks, {PAGED} with a page and a state, {NOTES} notes each on those");
    println!("State::clone: {copied:.2} ms\n");
    println!("| command | n | wait p50 ms | wait p95 ms | work p50 ms | work p95 ms |");
    println!("| :-- | --: | --: | --: | --: | --: |");

    let mut alone = Times::new();
    for _ in 0..20 {
        let mut clock = Clock::start("snapshot");
        crate::answers::tasks::photographed(&session, &mut clock, None).unwrap();
        alone.take(&clock);
    }
    alone.told("snapshot, alone");

    let (mut owed, mut done, mut patched) = (Times::new(), Times::new(), Times::new());
    let run = |owed: &mut Times, done: &mut Times, patched: &mut Times, from: usize| {
        for (n, id) in ids.iter().skip(from).take(ROUNDS).enumerate() {
            let mut clock = Clock::start("owed");
            crate::answers::attaching::owed_by(&session, &mut clock, id.to_string()).unwrap();
            owed.take(&clock);
            std::thread::sleep(CLICKS);
            let mut clock = Clock::start("patch");
            let change = crate::Change {
                title: Some(format!("renombrada {n}")),
                ..Default::default()
            };
            crate::answers::tasks::patched(
                &session,
                &mut clock,
                id.to_string(),
                change,
                "es".into(),
            )
            .unwrap();
            patched.take(&clock);
            std::thread::sleep(CLICKS);
            let mut clock = Clock::start("complete");
            crate::answers::attaching::completed(
                &session,
                &mut clock,
                id.to_string(),
                None,
                None,
                None,
            )
            .unwrap();
            done.take(&clock);
            std::thread::sleep(CLICKS);
        }
    };
    run(&mut owed, &mut done, &mut patched, PAGED);
    owed.told("owed, alone");
    patched.told("patch, alone");
    done.told("complete, alone");

    let busy = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let beside = {
        let (session, busy) = (session.clone(), busy.clone());
        std::thread::spawn(move || {
            let mut times = Times::new();
            while busy.load(std::sync::atomic::Ordering::Acquire) {
                let mut clock = Clock::start("snapshot");
                crate::answers::tasks::photographed(&session, &mut clock, None).unwrap();
                times.take(&clock);
            }
            times
        })
    };
    let (mut owed, mut done, mut patched) = (Times::new(), Times::new(), Times::new());
    run(&mut owed, &mut done, &mut patched, PAGED + ROUNDS);
    busy.store(false, std::sync::atomic::Ordering::Release);
    let mut beside = beside.join().unwrap();
    owed.told("owed, snapshot beside");
    patched.told("patch, snapshot beside");
    done.told("complete, snapshot beside");
    beside.told("snapshot, writes beside");
}
