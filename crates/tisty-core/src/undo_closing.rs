use super::*;
use crate::door::AGENTS_WIDER_FROM;
use crate::event::{DeviceId, DeviceKind, Resolve, StepAdd, StepRef, TaskAdd};
use crate::model::{Status, TaskId};
use ulid::Ulid;

const AGENT: &str = "dev_agent";
const PERSON: &str = "mac0";

fn ev(ms: i64, who: &str, op: Op) -> Event {
    Event::new(
        DeviceId(who.into()),
        jiff::Timestamp::from_millisecond(AGENTS_WIDER_FROM.as_millisecond() + ms).unwrap(),
        op,
    )
}

fn task(ms: i64, who: &str, id: TaskId, whole: Option<TaskId>, for_person: bool) -> Event {
    let mut d = TaskAdd::new("a task", "a0");
    d.part_of = whole;
    d.for_person = for_person;
    ev(ms, who, Op::TaskAdd { id, d })
}

fn step(ms: i64, id: TaskId, step: Ulid, order: &str) -> Event {
    ev(
        ms,
        AGENT,
        Op::StepAdd {
            id,
            d: StepAdd {
                step,
                text: "a step".into(),
                order: order.into(),
            },
        },
    )
}

fn said_step(ms: i64, id: TaskId, step: Ulid) -> Event {
    ev(
        ms,
        AGENT,
        Op::StepSaid {
            id,
            d: StepRef { step },
        },
    )
}

fn said_done(ms: i64, id: TaskId) -> Event {
    ev(
        ms,
        AGENT,
        Op::TaskResolve {
            id,
            d: Resolve::new(Ulid::generate()).as_word(true),
        },
    )
}

fn said_drop(ms: i64, id: TaskId) -> Event {
    ev(
        ms,
        AGENT,
        Op::TaskResolve {
            id,
            d: Resolve::new(Ulid::generate()).as_word(true).dropping(true),
        },
    )
}

fn with_an_agent(mut log: Vec<Event>) -> State {
    log.insert(
        0,
        ev(
            1,
            AGENT,
            Op::DeviceJoin {
                d: DeviceId(AGENT.into()),
                k: Some(DeviceKind::Agent),
                p: None,
            },
        ),
    );
    State::replay(&log)
}

type Shape = (Status, bool, Vec<(bool, bool)>, bool, Option<TaskId>);

fn shape(state: &State, id: TaskId) -> Shape {
    let one = &state.tasks[&id];
    (
        one.status,
        one.resolved.is_some(),
        one.steps.iter().map(|s| (s.done, s.said)).collect(),
        one.hidden,
        one.part_of,
    )
}

/// Closes `whole` as the person does, then takes the closing back in one step.
fn closed_then_undone(before: &State, whole: TaskId) -> (State, State, Vec<Op>) {
    let now = jiff::Timestamp::now().in_tz("UTC").unwrap();
    let ops = before.completing(whole, now);
    let back = inverse_all(before, &ops).expect("a closing with no inverse");

    let mut closed = before.clone();
    for (n, op) in ops.iter().enumerate() {
        closed.apply(&ev(100 + n as i64, PERSON, op.clone()));
    }
    let mut undone = closed.clone();
    for (n, op) in back.iter().enumerate() {
        let mut one = ev(200 + n as i64, PERSON, op.clone());
        one.undo = true;
        undone.apply(&one);
    }
    (closed, undone, ops)
}

fn same(before: &State, undone: &State) {
    for id in before.tasks.keys() {
        assert_eq!(shape(before, *id), shape(undone, *id), "{id}");
    }
}

#[test]
fn an_open_part_let_go_comes_back_open_under_its_mother() {
    let (whole, part) = (Ulid::generate(), Ulid::generate());
    let before = with_an_agent(vec![
        task(2, PERSON, whole, None, false),
        task(3, PERSON, part, Some(whole), false),
    ]);

    let (closed, undone, _) = closed_then_undone(&before, whole);

    assert_eq!(closed.tasks[&part].status, Status::Dropped);
    assert_eq!(closed.tasks[&whole].status, Status::Done);
    assert_eq!(undone.tasks[&part].status, Status::Open);
    assert_eq!(undone.tasks[&part].part_of, Some(whole));
    same(&before, &undone);
}

#[test]
fn a_part_an_agent_said_done_is_ticked_and_undone_to_said_open() {
    let (whole, part, ticked, plain) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let before = with_an_agent(vec![
        task(2, PERSON, whole, None, false),
        task(3, AGENT, part, Some(whole), false),
        step(4, part, ticked, "a0"),
        step(5, part, plain, "b0"),
        said_step(6, part, ticked),
        said_done(7, part),
    ]);
    assert!(before.tasks[&part].resolved.is_some());

    let (closed, undone, _) = closed_then_undone(&before, whole);

    assert_eq!(closed.tasks[&part].status, Status::Done);
    assert!(closed.tasks[&part].step(ticked).unwrap().done);
    assert_eq!(undone.tasks[&part].status, Status::Open);
    let back = undone.tasks[&part].step(ticked).unwrap();
    assert!(back.said && !back.done, "the step is said again, not done");
    assert!(undone.tasks[&part].resolved.is_some());
    same(&before, &undone);
}

#[test]
fn the_persons_part_under_an_agents_whole_is_left_open_and_stays_so() {
    let (whole, mine, other) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let before = with_an_agent(vec![
        task(2, AGENT, whole, None, false),
        task(3, AGENT, mine, Some(whole), true),
        task(4, AGENT, other, Some(whole), false),
    ]);

    let (closed, undone, ops) = closed_then_undone(&before, whole);

    assert_eq!(closed.tasks[&mine].status, Status::Open);
    assert!(
        !ops.iter()
            .any(|op| matches!(op, Op::TaskDrop { id } if *id == mine))
    );
    assert_eq!(closed.tasks[&other].status, Status::Dropped);
    assert_eq!(undone.tasks[&mine].status, Status::Open);
    assert_eq!(undone.tasks[&mine].part_of, Some(whole));
    same(&before, &undone);
}

#[test]
fn a_part_already_done_or_dropped_stays_as_it_was() {
    let (whole, done, dropped, open) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let before = with_an_agent(vec![
        task(2, PERSON, whole, None, false),
        task(3, PERSON, done, Some(whole), false),
        task(4, PERSON, dropped, Some(whole), false),
        task(5, PERSON, open, Some(whole), false),
        ev(
            6,
            PERSON,
            Op::TaskDone {
                id: done,
                filled: false,
            },
        ),
        ev(7, PERSON, Op::TaskDrop { id: dropped }),
    ]);

    let (_, undone, _) = closed_then_undone(&before, whole);

    assert_eq!(undone.tasks[&done].status, Status::Done);
    assert_eq!(undone.tasks[&dropped].status, Status::Dropped);
    assert_eq!(undone.tasks[&open].status, Status::Open);
    same(&before, &undone);
}

#[test]
fn a_part_said_not_to_be_done_is_let_go_and_comes_back() {
    let (whole, part) = (Ulid::generate(), Ulid::generate());
    let before = with_an_agent(vec![
        task(2, PERSON, whole, None, false),
        task(3, AGENT, part, Some(whole), false),
        said_drop(4, part),
    ]);

    let (closed, undone, _) = closed_then_undone(&before, whole);

    assert_eq!(closed.tasks[&part].status, Status::Dropped);
    assert_eq!(undone.tasks[&part].status, Status::Open);
    same(&before, &undone);
}

#[test]
fn several_parts_of_mixed_kinds_are_taken_back_together() {
    // A part holds no parts, so a part with parts of its own cannot exist; several parts of mixed kinds is the nearest.
    let (whole, one, two, said) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let before = with_an_agent(vec![
        task(2, PERSON, whole, None, false),
        task(3, PERSON, one, Some(whole), false),
        task(4, AGENT, two, Some(whole), false),
        step(5, two, said, "a0"),
        said_step(6, two, said),
    ]);

    let (closed, undone, _) = closed_then_undone(&before, whole);

    assert_eq!(closed.tasks[&one].status, Status::Dropped);
    assert_eq!(closed.tasks[&two].status, Status::Dropped);
    same(&before, &undone);
}

#[test]
fn the_mothers_own_said_steps_go_back_to_said_not_done() {
    let (whole, part, said, plain) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let before = with_an_agent(vec![
        task(2, PERSON, whole, None, false),
        task(3, PERSON, part, Some(whole), false),
        step(4, whole, said, "a0"),
        step(5, whole, plain, "b0"),
        said_step(6, whole, said),
    ]);

    let (closed, undone, _) = closed_then_undone(&before, whole);

    assert!(closed.tasks[&whole].step(said).unwrap().done);
    let back = undone.tasks[&whole].step(said).unwrap();
    assert!(back.said && !back.done);
    assert!(!undone.tasks[&whole].step(plain).unwrap().done);
    assert_eq!(undone.tasks[&whole].status, Status::Open);
    same(&before, &undone);
}

#[test]
fn a_mother_with_nothing_open_below_it_is_taken_back_too() {
    let whole = Ulid::generate();
    let before = with_an_agent(vec![task(2, PERSON, whole, None, false)]);

    let (closed, undone, _) = closed_then_undone(&before, whole);

    assert_eq!(closed.tasks[&whole].status, Status::Done);
    same(&before, &undone);
}

#[test]
fn nothing_comes_back_when_an_operation_has_no_inverse() {
    let (whole, part) = (Ulid::generate(), Ulid::generate());
    let before = with_an_agent(vec![
        task(2, PERSON, whole, None, false),
        task(3, PERSON, part, Some(whole), false),
    ]);
    let ops = vec![Op::TaskDrop { id: part }, Op::TaskDelete { id: whole }];

    assert!(inverse_all(&before, &ops).is_none());
}
