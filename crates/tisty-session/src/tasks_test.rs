use std::cell::RefCell;

use tisty_core::event::TaskAdd;
use tisty_core::model::{Cadence, DateSpec, Repeat, Status, Unit};
use ulid::Ulid;

use super::*;
use crate::Ledger;

fn desk_in(room: &tempfile::TempDir) -> Ledger {
    Ledger::open(tisty_core::Paths::new(
        room.path().join("data"),
        room.path().join("config"),
    ))
    .unwrap()
}

fn noon(day: jiff::civil::Date) -> jiff::ZonedDateTime {
    day.at(12, 0, 0, 0).in_tz("UTC").unwrap()
}

fn on(day: jiff::civil::Date) -> DateSpec {
    DateSpec::floating(day.at(9, 0, 0, 0), "UTC")
}

fn added(desk: &mut Ledger, d: TaskAdd) -> TaskId {
    let id = Ulid::generate();
    desk.commit_all(vec![Op::TaskAdd { id, d }]).unwrap();
    id
}

fn plain(desk: &mut Ledger) -> TaskId {
    added(desk, TaskAdd::new("water the plants", "a0"))
}

#[test]
fn a_plain_task_completed_comes_back_done() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let id = plain(&mut desk);

    let task = complete(
        &mut desk,
        id,
        &[],
        None,
        noon(jiff::civil::date(2026, 3, 2)),
        |_, _| {},
    )
    .unwrap();

    assert_eq!(task.status, Status::Done);
    assert_eq!(desk.state().tasks[&id].status, Status::Done);
}

#[test]
fn a_task_reopened_comes_back_open() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let id = plain(&mut desk);
    complete(
        &mut desk,
        id,
        &[],
        None,
        noon(jiff::civil::date(2026, 3, 2)),
        |_, _| {},
    )
    .unwrap();

    let task = reopen(&mut desk, id).unwrap();

    assert_eq!(task.status, Status::Open);
}

#[test]
fn a_recurring_task_completed_leaves_the_next_one_open() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let day = jiff::civil::date(2026, 3, 2);
    let mut d = TaskAdd::new("take the bins out", "a0");
    d.date = Some(on(day));
    d.repeat = Some(Repeat::due(Cadence {
        every: 1,
        unit: Unit::Week,
    }));
    let id = added(&mut desk, d);

    let done = complete(&mut desk, id, &[], None, noon(day), |_, _| {}).unwrap();

    assert_eq!(done.status, Status::Done);
    let next: Vec<_> = desk
        .state()
        .tasks
        .values()
        .filter(|one| one.id != id && one.is_open() && one.title == "take the bins out")
        .collect();
    assert_eq!(next.len(), 1);
    let at = next[0].date.as_ref().unwrap().at.date();
    assert!(at > day, "the next one is dated {at}");
}

#[test]
fn completing_an_unknown_id_is_refused_as_not_a_task() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);

    let refused = complete(
        &mut desk,
        Ulid::generate(),
        &[],
        None,
        noon(jiff::civil::date(2026, 3, 2)),
        |_, _| {},
    )
    .unwrap_err();

    assert_eq!(refused.code, "notATaskId");
}

#[test]
fn a_malformed_task_id_is_refused_as_not_a_task() {
    assert_eq!(task_id("not-an-id").unwrap_err().code, "notATaskId");
    let id = Ulid::generate();
    assert_eq!(task_id(&id.to_string()).unwrap(), id);
}

#[test]
fn the_callback_sees_the_state_before_the_commit_and_the_ops_committed() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let id = plain(&mut desk);
    let seen: RefCell<Option<(Status, Vec<Op>)>> = RefCell::new(None);

    complete(
        &mut desk,
        id,
        &[],
        None,
        noon(jiff::civil::date(2026, 3, 2)),
        |state, ops| {
            *seen.borrow_mut() = Some((state.tasks[&id].status, ops.to_vec()));
        },
    )
    .unwrap();

    let (status, ops) = seen.into_inner().unwrap();
    assert_eq!(status, Status::Open);
    assert_eq!(ops, vec![Op::TaskDone { id, filled: false }]);
    assert_eq!(desk.state().tasks[&id].status, Status::Done);
}
