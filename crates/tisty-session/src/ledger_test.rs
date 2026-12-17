use tisty_core::Paths;
use tisty_core::event::TaskAdd;
use ulid::Ulid;

use super::*;

fn paths_in(room: &tempfile::TempDir) -> Paths {
    Paths::new(room.path().join("data"), room.path().join("config"))
}

fn titles(desk: &Ledger) -> Vec<String> {
    let mut all: Vec<String> = desk
        .state()
        .tasks
        .values()
        .map(|task| task.title.clone())
        .collect();
    all.sort();
    all
}

fn add(title: &str) -> Op {
    Op::TaskAdd {
        id: Ulid::generate(),
        d: TaskAdd::new(title, "a0"),
    }
}

#[test]
fn what_one_ledger_commits_a_second_one_opened_later_sees() {
    let room = tempfile::tempdir().unwrap();
    let mut first = Ledger::open(paths_in(&room)).unwrap();
    first
        .commit_all(vec![add("write the report"), add("call the bank")])
        .unwrap();

    let second = Ledger::open(paths_in(&room)).unwrap();

    assert_eq!(titles(&second), ["call the bank", "write the report"]);
    assert_eq!(second.config().device_id, first.config().device_id);
}

#[test]
fn a_ledger_that_commits_sees_its_own_change_at_once() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = Ledger::open(paths_in(&room)).unwrap();

    desk.commit_all(vec![add("write the report")]).unwrap();

    assert_eq!(titles(&desk), ["write the report"]);
    assert!(!desk.stale());
}

#[test]
fn reloading_with_nothing_changed_says_so() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = Ledger::open(paths_in(&room)).unwrap();
    desk.commit_all(vec![add("write the report")]).unwrap();

    assert!(!desk.reload().unwrap());
}

#[test]
fn reloading_after_another_ledger_wrote_picks_up_its_change() {
    let room = tempfile::tempdir().unwrap();
    let mut watcher = Ledger::open(paths_in(&room)).unwrap();
    let mut writer = Ledger::open(paths_in(&room)).unwrap();
    writer.commit_all(vec![add("call the bank")]).unwrap();
    assert!(titles(&watcher).is_empty());

    assert!(watcher.reload().unwrap());

    assert_eq!(titles(&watcher), ["call the bank"]);
    assert!(!watcher.reload().unwrap());
}
