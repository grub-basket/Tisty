use super::super::{DeviceId, Error, LOCK, Op, Store, TURN};
use super::*;
use std::time::{Duration, Instant};

fn task(title: &str) -> Op {
    Op::TaskAdd {
        id: ulid::Ulid::generate(),
        d: crate::event::TaskAdd::new(title, "a0"),
    }
}

fn written(root: &Path, titles: &[&str]) -> std::path::PathBuf {
    let mut store = Store::open(root, DeviceId("dev_a".into())).unwrap();
    for title in titles {
        store.append(task(title)).unwrap();
    }
    root.join("dev_a")
}

fn cut_short(at: &Path, bytes: usize) {
    let whole = std::fs::read(at).unwrap();
    std::fs::write(at, &whole[..whole.len() - bytes]).unwrap();
}

fn held(dir: &Path, name: &str) -> File {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(name))
        .unwrap();
    file.try_lock().unwrap();
    file
}

#[test]
fn a_whole_log_is_left_byte_for_byte_and_takes_no_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(ACTIVE), b"{\"a\":1}\n{\"a\":2}\n").unwrap();

    mend(&dir);

    assert_eq!(
        std::fs::read(dir.join(ACTIVE)).unwrap(),
        b"{\"a\":1}\n{\"a\":2}\n"
    );
    assert!(!dir.join(LOCK).exists());
    assert!(!dir.join(TURN).exists());
}

#[test]
fn a_whole_log_does_not_wait_for_a_writer_holding_the_lock_and_the_turn() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = written(tmp.path(), &["one", "two"]);
    let before = std::fs::read(dir.join(ACTIVE)).unwrap();
    let _lock = held(&dir, LOCK);
    let _turn = held(&dir, TURN);

    let started = Instant::now();
    mend(&dir);

    assert!(started.elapsed() < Duration::from_millis(300));
    assert_eq!(std::fs::read(dir.join(ACTIVE)).unwrap(), before);
}

#[test]
fn a_torn_tail_is_set_aside_and_the_log_ends_whole() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = written(tmp.path(), &["one", "two"]);
    cut_short(&dir.join(ACTIVE), 10);
    assert!(!ends_whole(&dir.join(ACTIVE)));

    mend(&dir);

    assert!(ends_whole(&dir.join(ACTIVE)));
    assert!(dir.join(ACTIVE).with_extension(TORN).is_file());
    assert_eq!(crate::store::read_all(tmp.path()).unwrap().len(), 1);
}

#[test]
fn a_tail_that_is_a_whole_event_gets_its_newline_back() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = written(tmp.path(), &["one", "two"]);
    let whole = std::fs::read(dir.join(ACTIVE)).unwrap();
    cut_short(&dir.join(ACTIVE), 1);

    mend(&dir);

    assert_eq!(std::fs::read(dir.join(ACTIVE)).unwrap(), whole);
    assert!(!dir.join(ACTIVE).with_extension(TORN).exists());
}

#[test]
fn a_torn_tail_under_a_lock_held_past_the_wait_is_left_alone_and_the_first_write_mends_it() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = written(tmp.path(), &["one", "two"]);
    cut_short(&dir.join(ACTIVE), 10);
    let torn = std::fs::read(dir.join(ACTIVE)).unwrap();
    let stuck = held(&dir, LOCK);

    let started = Instant::now();
    mend(&dir);
    let waited = started.elapsed();

    assert!(waited >= Duration::from_millis(400), "{waited:?}");
    assert!(waited < Duration::from_secs(3), "{waited:?}");
    assert_eq!(std::fs::read(dir.join(ACTIVE)).unwrap(), torn);

    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    assert_eq!(std::fs::read(dir.join(ACTIVE)).unwrap(), torn);
    assert!(matches!(
        store.append(task("blocked")),
        Err(Error::AlreadyRunning)
    ));

    drop(stuck);
    store.append(task("after")).unwrap();
    assert!(ends_whole(&dir.join(ACTIVE)));
    assert!(dir.join(ACTIVE).with_extension(TORN).is_file());
    assert_eq!(crate::store::read_all(tmp.path()).unwrap().len(), 2);
}

#[test]
fn a_torn_tail_under_a_lock_held_briefly_is_mended_once_it_is_let_go() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = written(tmp.path(), &["one", "two"]);
    cut_short(&dir.join(ACTIVE), 10);
    let brief = held(&dir, LOCK);
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        brief.unlock().unwrap();
    });

    mend(&dir);
    letting_go.join().unwrap();

    assert!(ends_whole(&dir.join(ACTIVE)));
    assert!(dir.join(ACTIVE).with_extension(TORN).is_file());
}

#[test]
fn a_torn_tail_waits_behind_whoever_holds_the_turn_even_with_the_lock_free() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = written(tmp.path(), &["one", "two"]);
    cut_short(&dir.join(ACTIVE), 10);
    let torn = std::fs::read(dir.join(ACTIVE)).unwrap();
    let _turn = held(&dir, TURN);

    let started = Instant::now();
    mend(&dir);

    assert!(started.elapsed() >= Duration::from_millis(400));
    assert_eq!(std::fs::read(dir.join(ACTIVE)).unwrap(), torn);
}
