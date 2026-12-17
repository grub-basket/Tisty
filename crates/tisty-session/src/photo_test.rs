use tisty_core::event::TaskAdd;
use tisty_core::model::DateSpec;
use tisty_core::{Op, Paths};
use ulid::Ulid;

use super::*;
use crate::{Desk, Ledger};

const TODAY: jiff::civil::Date = jiff::civil::date(2026, 3, 2);

fn desk_in(room: &tempfile::TempDir) -> Ledger {
    Ledger::open(Paths::new(
        room.path().join("data"),
        room.path().join("config"),
    ))
    .unwrap()
}

fn add(desk: &mut Ledger, d: TaskAdd) -> TaskId {
    let id = Ulid::generate();
    desk.commit_all(vec![Op::TaskAdd { id, d }]).unwrap();
    id
}

fn photo_of(desk: &Ledger) -> Snapshot {
    taken(
        desk.state(),
        desk.paths(),
        desk.config(),
        Some("es".to_string()),
        None,
        TODAY,
    )
    .unwrap()
}

#[test]
fn the_photo_counts_every_open_task_and_the_ones_due_today() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let mut dated = TaskAdd::new("pay the rent", "a0");
    dated.date = Some(DateSpec::floating(TODAY.at(9, 0, 0, 0), "UTC"));
    add(&mut desk, dated);
    add(&mut desk, TaskAdd::new("someday maybe", "a1"));
    let mut later = TaskAdd::new("renew the passport", "a2");
    later.date = Some(DateSpec::floating(
        TODAY
            .checked_add(jiff::Span::new().days(9))
            .unwrap()
            .at(9, 0, 0, 0),
        "UTC",
    ));
    add(&mut desk, later);

    let photo = photo_of(&desk);

    assert_eq!(photo.total, 3);
    assert_eq!(photo.tasks.len(), 3);
    assert_eq!(photo.counts["tasks"], 2);
    assert_eq!(photo.counts["upcoming"], 1);
    assert_eq!(photo.counts["all"], 3);
    assert_eq!(photo.locale.as_deref(), Some("es"));
}

#[test]
fn the_photo_names_this_machine_by_its_device_id() {
    let room = tempfile::tempdir().unwrap();
    let desk = desk_in(&room);

    let photo = photo_of(&desk);

    assert_eq!(photo.machine_here, desk.config().device_id.0);
}

#[test]
fn wholes_count_their_open_and_closed_parts() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let whole = add(&mut desk, TaskAdd::new("move house", "a0"));
    let mut first = TaskAdd::new("book the van", "b0");
    first.part_of = Some(whole);
    let mut second = TaskAdd::new("pack the books", "b1");
    second.part_of = Some(whole);
    let done = add(&mut desk, first);
    add(&mut desk, second);
    desk.commit_all(vec![Op::TaskDone {
        id: done,
        filled: false,
    }])
    .unwrap();

    let photo = photo_of(&desk);

    let counted = &photo.wholes[&whole.to_string()];
    assert_eq!(counted.title, "move house");
    assert_eq!((counted.open, counted.closed, counted.away), (1, 1, 0));
    assert!(counted.working);
}

#[test]
fn a_task_without_parts_is_no_whole() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    add(&mut desk, TaskAdd::new("water the plants", "a0"));

    assert!(wholes(desk.state()).is_empty());
    assert!(photo_of(&desk).wholes.is_empty());
}
