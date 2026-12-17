use tisty_core::Paths;

use super::*;
use crate::Ledger;

fn desk_in(room: &tempfile::TempDir) -> Ledger {
    Ledger::open(Paths::new(
        room.path().join("data"),
        room.path().join("config"),
    ))
    .unwrap()
}

#[test]
fn a_fresh_machine_takes_its_seat_among_the_devices() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let who = desk.config().device_id.clone();
    assert!(!desk.state().devices.contains(&who));

    take_a_seat(&mut desk).unwrap();

    assert!(desk.state().devices.contains(&who));
    assert!(desk.state().keys.contains_key(&who));
}

#[test]
fn the_seat_survives_reopening_the_ledger() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    take_a_seat(&mut desk).unwrap();

    let again = desk_in(&room);

    assert!(again.state().devices.contains(&again.config().device_id));
}

#[test]
fn taking_the_seat_twice_commits_nothing_new() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    take_a_seat(&mut desk).unwrap();
    let writes = desk.writes();

    take_a_seat(&mut desk).unwrap();

    assert_eq!(desk.writes(), writes);
}

#[test]
fn saying_the_version_is_done_once() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    take_a_seat(&mut desk).unwrap();
    let who = desk.config().device_id.clone();
    assert!(
        desk.state()
            .runs_to_say(&who, tisty_core::VERSION)
            .is_some()
    );

    say_its_version(&mut desk).unwrap();

    assert!(
        desk.state()
            .runs_to_say(&who, tisty_core::VERSION)
            .is_none()
    );
    let writes = desk.writes();
    say_its_version(&mut desk).unwrap();
    assert_eq!(desk.writes(), writes);
}

#[test]
fn a_machine_with_no_seat_has_no_version_to_say() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let writes = desk.writes();

    say_its_version(&mut desk).unwrap();

    assert_eq!(desk.writes(), writes);
}

#[test]
fn no_ops_to_settle_commits_nothing() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let writes = desk.writes();

    settled(&mut desk, Vec::new());

    assert_eq!(desk.writes(), writes);
}
