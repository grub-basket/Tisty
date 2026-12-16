use super::*;
use std::sync::Mutex as Lock;
use tisty_core::event::{DeviceId, Event, TaskAdd};
use ulid::Ulid;

// The last closing is one thing for the whole process, so these tests take turns.
static TURNS: Lock<()> = Lock::new(());

fn turn() -> std::sync::MutexGuard<'static, ()> {
    TURNS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn ev(ms: i64, op: Op) -> Event {
    Event::new(
        DeviceId("mac0".into()),
        jiff::Timestamp::from_millisecond(ms).unwrap(),
        op,
    )
}

fn added(title: &str, whole: Option<TaskId>, order: &str) -> (TaskId, Event) {
    let id = Ulid::generate();
    let mut d = TaskAdd::new(title, order);
    d.part_of = whole;
    (id, ev(1, Op::TaskAdd { id, d }))
}

struct Held {
    state: State,
    whole: TaskId,
    parts: Vec<TaskId>,
}

fn holding(titles: &[&str]) -> Held {
    let (whole, first) = added("move house", None, "a0");
    let mut log = vec![first];
    let mut parts = Vec::new();
    for (n, title) in titles.iter().enumerate() {
        let (id, event) = added(title, Some(whole), &format!("b{n}"));
        log.push(event);
        parts.push(id);
    }
    Held {
        state: State::replay(&log),
        whole,
        parts,
    }
}

fn closing(held: &Held) -> Vec<Op> {
    held.state
        .completing(held.whole, jiff::Timestamp::now().in_tz("UTC").unwrap())
}

fn said(id: TaskId) -> Vec<String> {
    let_go(id.to_string()).unwrap()
}

#[test]
fn the_parts_let_go_are_remembered_by_title_for_that_task_only() {
    let _turn = turn();
    let held = holding(&["book the van", "pack the books"]);

    remember(&held.state, held.whole, &closing(&held));

    assert_eq!(said(held.whole), ["book the van", "pack the books"]);
    assert!(said(Ulid::generate()).is_empty(), "another task has none");
}

#[test]
fn a_closing_without_parts_clears_an_earlier_one() {
    let _turn = turn();
    let held = holding(&["book the van"]);
    remember(&held.state, held.whole, &closing(&held));
    assert_eq!(said(held.whole).len(), 1);

    let (lone, add) = added("water the plants", None, "c0");
    let alone = State::replay(&[add]);
    let ops = alone.completing(lone, jiff::Timestamp::now().in_tz("UTC").unwrap());
    remember(&alone, lone, &ops);

    assert!(said(held.whole).is_empty());
    assert!(said(lone).is_empty());
    assert!(last().is_none(), "nothing to take back in one step");
}

#[test]
fn a_part_already_done_is_not_said_to_be_let_go() {
    let _turn = turn();
    let mut held = holding(&["book the van", "pack the books"]);
    held.state.apply(&ev(
        2,
        Op::TaskDone {
            id: held.parts[0],
            filled: false,
        },
    ));

    remember(&held.state, held.whole, &closing(&held));

    assert_eq!(said(held.whole), ["pack the books"]);
}

#[test]
fn a_bad_id_is_refused() {
    assert!(let_go("not an id".into()).is_err());
}

#[test]
fn what_someone_took_up_again_since_is_not_reopened_by_the_undo() {
    let _turn = turn();
    let held = holding(&["book the van", "pack the books"]);
    let ops = closing(&held);
    remember(&held.state, held.whole, &ops);
    let closed = last().take().expect("remembered");

    let mut now = held.state.clone();
    for (n, op) in ops.iter().enumerate() {
        now.apply(&ev(10 + n as i64, op.clone()));
    }
    let reopens = |state: &State| -> Vec<TaskId> {
        still_let_go(state, &closed)
            .into_iter()
            .filter_map(|op| match op {
                Op::TaskReopen { id } if held.parts.contains(&id) => Some(id),
                _ => None,
            })
            .collect()
    };
    assert_eq!(reopens(&now).len(), 2, "both are still let go");

    now.apply(&ev(50, Op::TaskReopen { id: held.parts[0] }));
    assert_eq!(reopens(&now), [held.parts[1]], "the one taken up stays");

    now.apply(&ev(
        51,
        Op::TaskDone {
            id: held.parts[0],
            filled: false,
        },
    ));
    assert_eq!(reopens(&now), [held.parts[1]], "the one finished stays");

    now.tasks.remove(&held.parts[1]);
    assert!(reopens(&now).is_empty(), "one that is gone is not reopened");
}

#[test]
fn undoing_the_closing_ops_brings_the_parts_back() {
    let _turn = turn();
    let held = holding(&["book the van"]);
    let ops = closing(&held);
    remember(&held.state, held.whole, &ops);
    let closed = last().take().expect("remembered");

    let mut now = held.state.clone();
    for (n, op) in ops.iter().enumerate() {
        now.apply(&ev(10 + n as i64, op.clone()));
    }
    assert_eq!(now.tasks[&held.parts[0]].status, Status::Dropped);
    for (n, op) in still_let_go(&now, &closed).into_iter().enumerate() {
        let mut one = ev(100 + n as i64, op);
        one.undo = true;
        now.apply(&one);
    }

    assert_eq!(now.tasks[&held.parts[0]].status, Status::Open);
    assert_eq!(now.tasks[&held.whole].status, Status::Open);
    assert_eq!(now.tasks[&held.parts[0]].part_of, Some(held.whole));
}

#[test]
fn a_closing_in_the_window_remembers_the_parts_it_added_there() {
    let _turn = turn();
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let mut session = Session::at(paths).unwrap();
    let whole = Ulid::generate();
    session
        .commit(Op::TaskAdd {
            id: whole,
            d: TaskAdd::new("move house", "a0"),
        })
        .unwrap();
    for title in ["book the van", "pack the books"] {
        let (_, ops) = super::super::parts::part_added(&session.state, whole, title).unwrap();
        session.commit_all(ops).unwrap();
    }

    super::super::mothers::kept_back(&mut session, whole, Some(Vec::new())).unwrap();
    let ops = session
        .state
        .completing(whole, jiff::Timestamp::now().in_tz("UTC").unwrap());
    remember(&session.state, whole, &ops);
    session.commit_all(ops).unwrap();

    assert_eq!(said(whole), ["book the van", "pack the books"]);
}
