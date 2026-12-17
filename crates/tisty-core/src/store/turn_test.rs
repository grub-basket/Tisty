use super::*;
use std::collections::HashSet;
use std::time::{Duration, Instant};

fn task() -> (ulid::Ulid, Op) {
    let id = ulid::Ulid::generate();
    let op = Op::TaskAdd {
        id,
        d: crate::event::TaskAdd::new("turn", "a0"),
    };
    (id, op)
}

fn ids_read(root: &Path) -> Vec<ulid::Ulid> {
    read_all(root)
        .unwrap()
        .into_iter()
        .filter_map(|one| match one.op {
            Op::TaskAdd { id, .. } => Some(id),
            _ => None,
        })
        .collect()
}

fn the_turn(dir: &Path) -> File {
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(TURN))
        .unwrap()
}

#[test]
fn the_turn_is_kept_for_one_hold_and_let_go_after_it() {
    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();

    store.append(task().1).unwrap();
    assert!(store.turn.is_none());
    assert!(store.lock.is_none());

    store
        .locked(|inside| {
            assert!(inside.turn.is_some());
            assert!(inside.lock.is_some());
            Ok(())
        })
        .unwrap();
    assert!(store.turn.is_none());
    assert!(store.lock.is_none());
}

#[test]
fn nobody_queued_behind_when_there_is_no_handle_on_the_turn() {
    assert!(!queued_behind(None));
}

#[test]
fn a_writer_alone_on_the_turn_is_never_queued_behind_however_often_it_asks() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    std::fs::create_dir_all(&dir).unwrap();
    let held = in_turn(&dir).unwrap().unwrap();
    assert!(held.turn.is_some());

    for _ in 0..500 {
        assert!(!queued_behind(held.turn.as_ref()));
    }
}

#[test]
fn a_writer_with_another_one_waiting_on_the_turn_is_queued_behind() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    std::fs::create_dir_all(&dir).unwrap();
    let held = in_turn(&dir).unwrap().unwrap();
    let waiting = the_turn(&dir);
    waiting.try_lock().unwrap();

    assert!(queued_behind(held.turn.as_ref()));

    waiting.unlock().unwrap();
    assert!(!queued_behind(held.turn.as_ref()));
}

#[test]
fn a_turn_that_cannot_be_opened_leaves_the_lock_alone_to_decide_and_nobody_crowded() {
    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    std::fs::create_dir(tmp.path().join("dev_a").join(TURN)).unwrap();
    let mut written = Vec::new();

    for _ in 0..20 {
        let (id, op) = task();
        store.append(op).unwrap();
        written.push(id);
        assert!(store.crowded.is_none());
        assert!(store.turn.is_none());
    }

    assert_eq!(ids_read(tmp.path()), written);
}

#[test]
fn alone_keeps_a_store_out_until_it_is_dropped() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    let guard = alone(&dir).unwrap();

    let started = Instant::now();
    let refused = store.append(task().1);
    let waited = started.elapsed();
    assert!(matches!(refused, Err(Error::AlreadyRunning)));
    assert!(waited >= Duration::from_millis(400), "{waited:?}");
    assert!(waited < Duration::from_secs(3), "{waited:?}");

    drop(guard);
    store.append(task().1).unwrap();
    assert_eq!(ids_read(tmp.path()).len(), 1);
}

const EACH: usize = 150;

fn appended(root: &Path, many: usize) -> (Vec<ulid::Ulid>, usize) {
    let mut store = Store::open(root, DeviceId("dev_a".into())).unwrap();
    let (mut wrote, mut refused) = (Vec::new(), 0);
    for _ in 0..many {
        let (id, op) = task();
        match store.append(op) {
            Ok(_) => wrote.push(id),
            Err(_) => refused += 1,
        }
    }
    (wrote, refused)
}

#[test]
fn turn_child_process() {
    let (Ok(dir), Ok(who)) = (
        std::env::var("TISTY_TURN_CHILD_DIR"),
        std::env::var("TISTY_TURN_CHILD_WHO"),
    ) else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let (wrote, refused) = appended(&dir, EACH);
    let ids: Vec<String> = wrote.iter().map(ToString::to_string).collect();
    std::fs::write(
        dir.join(format!("child_{who}.count")),
        format!("{refused}\n{}", ids.join("\n")),
    )
    .unwrap();
}

#[test]
fn two_other_processes_and_this_one_writing_with_no_pause_lose_and_double_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let exe = std::env::current_exe().unwrap();
    let mut children: Vec<_> = ["one", "two"]
        .iter()
        .map(|who| {
            std::process::Command::new(&exe)
                .args(["turn_child_process", "--nocapture", "--test-threads=1"])
                .env("TISTY_TURN_CHILD_DIR", tmp.path())
                .env("TISTY_TURN_CHILD_WHO", who)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();

    let (mut wrote, mut refused) = appended(tmp.path(), EACH);
    for child in &mut children {
        assert!(child.wait().unwrap().success(), "a child ran to the end");
    }
    for who in ["one", "two"] {
        let said = std::fs::read_to_string(tmp.path().join(format!("child_{who}.count"))).unwrap();
        let mut lines = said.lines();
        refused += lines.next().unwrap().parse::<usize>().unwrap();
        wrote.extend(lines.map(|id| id.parse::<ulid::Ulid>().unwrap()));
    }

    assert!(refused <= 2, "{refused} writes turned away");
    assert_eq!(wrote.len() + refused, 3 * EACH);
    let read = ids_read(tmp.path());
    assert_eq!(
        read.iter().collect::<HashSet<_>>().len(),
        read.len(),
        "an event was doubled"
    );
    assert_eq!(
        read.iter().collect::<HashSet<_>>(),
        wrote.iter().collect::<HashSet<_>>()
    );
    assert!(ends_whole(&tmp.path().join("dev_a").join(ACTIVE)));
}

#[test]
fn opening_stores_nonstop_never_turns_a_writer_away() {
    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let mut written = Vec::new();
    let mut refused = 0;

    std::thread::scope(|scope| {
        let opening = scope.spawn(|| {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
            }
        });
        for _ in 0..300 {
            let (id, op) = task();
            match store.append(op) {
                Ok(_) => written.push(id),
                Err(_) => refused += 1,
            }
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        opening.join().unwrap();
    });

    assert!(refused <= 2, "{refused} writes turned away");
    assert_eq!(ids_read(tmp.path()), written);
}

#[test]
fn a_catch_up_that_fails_lets_go_of_the_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    store.append(task().1).unwrap();
    std::fs::remove_file(dir.join(ACTIVE)).unwrap();
    std::fs::create_dir(dir.join(ACTIVE)).unwrap();

    assert!(store.append(task().1).is_err());

    assert!(store.lock.is_none());
    assert!(store.turn.is_none());
    let started = Instant::now();
    assert!(alone(&dir).is_some());
    assert!(started.elapsed() < Duration::from_millis(400));
}
