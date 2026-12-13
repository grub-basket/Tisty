use super::*;
use crate::event::DeviceId;
use crate::model::{Marked, TaskId};
use crate::state::State;
use ulid::Ulid;

fn step(text: &str, order: &str) -> Step {
    Step {
        id: Ulid::generate(),
        text: text.into(),
        order: order.into(),
        ..Step::default()
    }
}

fn record(step: StepId, kind: RecordKind, stage: RecordStage) -> Record {
    Record {
        id: Ulid::generate(),
        step: Some(step),
        kind,
        title: "one".into(),
        url: None,
        stage,
        why: None,
        repo: None,
        branch: None,
        commit: None,
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

fn marked() -> Marked {
    Marked {
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

fn task(texts: &[&str]) -> Task {
    let mut task = Task::new(TaskId::generate(), "Ship it", "a0");
    task.steps = texts
        .iter()
        .enumerate()
        .map(|(at, text)| step(text, &format!("a{at}")))
        .collect();
    task
}

fn first(task: &Task) -> Option<(StepId, Why)> {
    in_line(task).first().map(|one| match one.what {
        Ahead::Step(id) => (id, one.why),
        Ahead::Part(_) => unreachable!("a task alone has no parts"),
    })
}

#[test]
fn with_nothing_on_it_the_first_open_step_is_up_next() {
    let mut task = task(&["one", "two", "three"]);
    task.steps[0].done = true;

    assert_eq!(first(&task), Some((task.steps[1].id, Why::Todo)));
}

#[test]
fn a_failed_pull_request_goes_before_a_step_under_way() {
    let mut task = task(&["one", "two", "three"]);
    task.steps[0].paged = true;
    let failing = task.steps[2].id;
    task.records
        .push(record(failing, RecordKind::Pr, RecordStage::Failed));

    assert_eq!(first(&task), Some((failing, Why::FailedPr)));
    task.records[0].stage = RecordStage::Fixed;
    assert_eq!(first(&task), Some((task.steps[0].id, Why::Doing)));
}

#[test]
fn a_marked_step_goes_first_and_a_discarded_one_never_counts() {
    let mut task = task(&["one", "two", "three"]);
    let marked_id = task.steps[2].id;
    task.marks.insert(marked_id, marked());

    assert_eq!(first(&task), Some((marked_id, Why::Important)));
    task.steps[2].dropped = Some(crate::model::Dropped {
        why: "not now".into(),
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        via: None,
    });
    assert_eq!(first(&task), Some((task.steps[0].id, Why::Todo)));
}

fn dropped() -> crate::model::Dropped {
    crate::model::Dropped {
        why: "not now".into(),
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

#[test]
fn an_open_issue_raises_its_step_and_a_pending_record_does_not() {
    let mut task = task(&["one", "two", "three"]);
    let id = task.steps[2].id;
    task.records
        .push(record(id, RecordKind::Pending, RecordStage::Open));
    assert_eq!(first(&task), Some((id, Why::Doing)));

    task.records
        .push(record(id, RecordKind::Issue, RecordStage::Open));
    assert_eq!(first(&task), Some((id, Why::OpenIssue)));

    task.records[1].stage = RecordStage::Solved;
    assert_eq!(first(&task), Some((id, Why::Doing)));
}

#[test]
fn a_marked_open_record_raises_its_step_and_a_marked_merged_one_does_not() {
    let mut task = task(&["one", "two"]);
    let id = task.steps[1].id;
    let held = record(id, RecordKind::Pr, RecordStage::Open);
    task.marks.insert(held.id, marked());
    task.records.push(held);
    assert_eq!(first(&task), Some((id, Why::Important)));

    task.records[0].stage = RecordStage::Merged;
    assert_eq!(first(&task), Some((id, Why::Doing)));
}

#[test]
fn a_record_with_no_step_raises_nothing() {
    let mut task = task(&["one", "two"]);
    let mut loose = record(task.steps[1].id, RecordKind::Pr, RecordStage::Failed);
    loose.step = None;
    task.marks.insert(loose.id, marked());
    task.records.push(loose);

    assert_eq!(first(&task), Some((task.steps[0].id, Why::Todo)));
}

#[test]
fn said_and_done_steps_are_never_in_line() {
    let mut task = task(&["one", "two", "three"]);
    task.steps[0].done = true;
    task.steps[1].said = true;
    let ids: Vec<Ahead> = in_line(&task).iter().map(|one| one.what).collect();

    assert_eq!(ids, vec![Ahead::Step(task.steps[2].id)]);
}

#[test]
fn within_the_important_level_steps_keep_their_order() {
    let mut task = task(&["one", "two", "three", "four"]);
    let (one, three) = (task.steps[0].id, task.steps[2].id);
    task.records
        .push(record(three, RecordKind::Pr, RecordStage::Failed));
    task.marks.insert(one, marked());
    let line = in_line(&task);

    assert_eq!(line[0].what, Ahead::Step(one));
    assert_eq!(line[1].what, Ahead::Step(three));
    assert_eq!(line[1].why, Why::FailedPr);
    assert_eq!(line[2].why, Why::Todo);
}

#[test]
fn a_step_under_way_goes_before_a_todo_one() {
    let mut task = task(&["one", "two", "three"]);
    task.steps[2].paged = true;
    let line = in_line(&task);

    assert_eq!(line[0].what, Ahead::Step(task.steps[2].id));
    assert_eq!(line[0].why, Why::Doing);
    assert_eq!(line[1].why, Why::Todo);
}

#[test]
fn a_step_with_a_record_on_it_counts_as_under_way() {
    let mut task = task(&["one", "two"]);
    let id = task.steps[1].id;
    task.records
        .push(record(id, RecordKind::Pr, RecordStage::Open));

    assert_eq!(first(&task), Some((id, Why::Doing)));
}

#[test]
fn a_failed_pull_request_outranks_an_open_issue_and_a_mark_on_the_same_step() {
    let mut task = task(&["one"]);
    let id = task.steps[0].id;
    task.marks.insert(id, marked());
    assert_eq!(first(&task), Some((id, Why::Important)));

    task.records
        .push(record(id, RecordKind::Issue, RecordStage::Open));
    assert_eq!(first(&task), Some((id, Why::OpenIssue)));

    task.records
        .push(record(id, RecordKind::Pr, RecordStage::Failed));
    assert_eq!(first(&task), Some((id, Why::FailedPr)));
}

fn state_with(task: Task) -> (State, TaskId) {
    let id = task.id;
    let mut state = State::default();
    state.tasks.insert(id, task);
    (state, id)
}

#[test]
fn up_next_names_the_step_of_an_open_task_and_nothing_when_all_are_done() {
    let (mut state, id) = state_with(task(&["one", "two"]));
    let named = up_next(&state, &state.tasks[&id]).unwrap();
    assert_eq!(named.what, Ahead::Step(state.tasks[&id].steps[0].id));
    assert_eq!(up_next_step(&state, &state.tasks[&id]).unwrap().text, "one");

    for step in &mut state.tasks.get_mut(&id).unwrap().steps {
        step.done = true;
    }
    assert!(up_next(&state, &state.tasks[&id]).is_none());
}

#[test]
fn up_next_is_none_for_a_closed_task() {
    let (mut state, id) = state_with(task(&["one"]));
    state.tasks.get_mut(&id).unwrap().status = crate::model::Status::Done;

    assert!(up_next(&state, &state.tasks[&id]).is_none());
    assert!(up_next_step(&state, &state.tasks[&id]).is_none());
}

#[test]
fn a_part_of_the_persons_never_comes_up_and_the_own_step_does() {
    let (mut state, id) = state_with(task(&["one"]));
    let mut part = Task::new(TaskId::generate(), "A part", "a1");
    part.part_of = Some(id);
    state.tasks.insert(part.id, part);

    let named = up_next(&state, &state.tasks[&id]).unwrap();
    assert_eq!(named.what, Ahead::Step(state.tasks[&id].steps[0].id));
}

#[test]
fn a_marked_note_never_changes_what_is_up_next() {
    let mut task = task(&["one", "two"]);
    let before = in_line(&task).len();
    let without = first(&task);
    let note = crate::model::LogEntry {
        id: Ulid::generate(),
        at: jiff::Timestamp::UNIX_EPOCH,
        tz: None,
        body: "Decided".into(),
        by: None,
        via: None,
        replaces: None,
        step: Some(task.steps[1].id),
    };
    let id = note.id;
    task.log.push(note);

    task.marks.insert(id, marked());

    // An important note does not begin its step either, so the line reads as with no note at all.
    assert_eq!(in_line(&task).len(), before);
    assert_eq!(first(&task), without);
    assert!(
        in_line(&task).iter().all(|one| one.why != Why::Important),
        "a marked note raised nothing"
    );
}

#[test]
fn a_discarded_step_is_never_in_line() {
    let mut task = task(&["one", "two"]);
    task.steps[0].dropped = Some(dropped());

    assert_eq!(first(&task), Some((task.steps[1].id, Why::Todo)));
}

fn with_part(texts: &[&str]) -> (State, TaskId, TaskId) {
    let (mut state, id) = state_with(task(&["own"]));
    let agent = DeviceId("dev_a".into());
    state.assistants.insert(agent.clone());
    state.tasks.get_mut(&id).unwrap().created_by = Some(agent.clone());
    let mut part = task(texts);
    part.created_by = Some(agent);
    part.part_of = Some(id);
    let part_id = part.id;
    state.tasks.insert(part_id, part);
    (state, id, part_id)
}

fn next(state: &State, id: TaskId) -> Option<InLine> {
    up_next(state, &state.tasks[&id])
}

#[test]
fn a_part_with_a_failed_pull_request_goes_before_an_own_step_to_do() {
    let (mut state, id, part) = with_part(&["one"]);
    let on = state.tasks[&part].steps[0].id;
    state.tasks.get_mut(&part).unwrap().records.push(record(
        on,
        RecordKind::Pr,
        RecordStage::Failed,
    ));

    let named = next(&state, id).unwrap();
    assert_eq!(named.what, Ahead::Part(part));
    assert_eq!(named.why, Why::FailedPr);
    assert!(up_next_step(&state, &state.tasks[&id]).is_none());
}

#[test]
fn at_the_same_level_the_own_step_goes_before_the_part() {
    let (state, id, _) = with_part(&["one"]);

    let named = next(&state, id).unwrap();
    assert_eq!(named.what, Ahead::Step(state.tasks[&id].steps[0].id));
    assert_eq!(line_of(&state, &state.tasks[&id]).len(), 2);
    assert_eq!(up_next_step(&state, &state.tasks[&id]).unwrap().text, "own");
}

#[test]
fn a_part_with_work_under_way_goes_before_an_own_step_to_do() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;

    let named = next(&state, id).unwrap();
    assert_eq!((named.what, named.why), (Ahead::Part(part), Why::Doing));
}

#[test]
fn a_part_of_the_persons_never_comes_up_however_urgent() {
    let (mut state, id, part) = with_part(&["one"]);
    let on = state.tasks[&part].steps[0].id;
    let held = state.tasks.get_mut(&part).unwrap();
    held.for_person = true;
    held.records
        .push(record(on, RecordKind::Pr, RecordStage::Failed));

    assert_eq!(
        next(&state, id).unwrap().what,
        Ahead::Step(state.tasks[&id].steps[0].id)
    );
}

#[test]
fn a_part_no_agent_filed_never_comes_up() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().created_by = Some(DeviceId("dev_person".into()));
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;

    assert!(matches!(next(&state, id).unwrap().what, Ahead::Step(_)));
}

#[test]
fn a_hidden_part_never_comes_up() {
    let (mut state, id, part) = with_part(&["one"]);
    let held = state.tasks.get_mut(&part).unwrap();
    held.steps[0].paged = true;
    held.hidden = true;

    assert!(matches!(next(&state, id).unwrap().what, Ahead::Step(_)));
}

#[test]
fn a_part_waiting_on_the_persons_word_or_already_closed_never_comes_up() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;
    let said = crate::model::Resolved {
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        entry: Ulid::generate(),
        via: None,
        drop: false,
        branch: None,
        pr: None,
    };
    state.tasks.get_mut(&part).unwrap().resolved = Some(said);
    assert!(matches!(next(&state, id).unwrap().what, Ahead::Step(_)));

    let held = state.tasks.get_mut(&part).unwrap();
    held.resolved = None;
    held.status = crate::model::Status::Done;
    assert!(matches!(next(&state, id).unwrap().what, Ahead::Step(_)));
}

#[test]
fn a_part_with_no_open_steps_sits_at_todo_when_nothing_is_written_and_at_doing_when_it_is() {
    let (mut state, id, part) = with_part(&[]);
    state.tasks.get_mut(&id).unwrap().steps.clear();
    assert_eq!(
        next(&state, id).map(|one| (one.what, one.why)),
        Some((Ahead::Part(part), Why::Todo))
    );

    state.tasks.get_mut(&part).unwrap().records.push(record(
        Ulid::generate(),
        RecordKind::Pending,
        RecordStage::Open,
    ));
    state.tasks.get_mut(&part).unwrap().records[0].step = None;
    assert_eq!(next(&state, id).unwrap().why, Why::Doing);
}

fn tick_every_step(state: &mut State, part: TaskId) {
    let held = state.tasks.get_mut(&part).unwrap();
    for one in &mut held.steps {
        one.done = true;
    }
    held.retally();
}

#[test]
fn a_part_with_every_step_ticked_waits_behind_real_work_and_says_why() {
    let (mut state, id, part) = with_part(&["one"]);
    tick_every_step(&mut state, part);

    let own = state.tasks[&id].steps[0].id;
    let order: Vec<_> = line_of(&state, &state.tasks[&id])
        .into_iter()
        .map(|one| (one.what, one.why))
        .collect();
    assert_eq!(
        order,
        vec![
            (Ahead::Step(own), Why::Todo),
            (Ahead::Part(part), Why::SayDone)
        ]
    );
    assert_eq!(Why::SayDone.said(), "say_done");
    assert_eq!(Why::SayDone.level(), Level::SayDone);
    assert!(Level::Todo < Level::SayDone);
}

#[test]
fn it_comes_up_when_nothing_else_is_left() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&id).unwrap().steps[0].done = true;
    state.tasks.get_mut(&id).unwrap().retally();
    tick_every_step(&mut state, part);

    assert_eq!(
        next(&state, id).map(|one| (one.what, one.why)),
        Some((Ahead::Part(part), Why::SayDone))
    );
}

#[test]
fn a_ticked_part_with_a_failed_pull_request_on_a_ticked_step_is_not_to_say_done() {
    let (mut state, id, part) = with_part(&["one"]);
    tick_every_step(&mut state, part);
    let on = state.tasks[&part].steps[0].id;
    state.tasks.get_mut(&part).unwrap().records.push(record(
        on,
        RecordKind::Pr,
        RecordStage::Failed,
    ));

    let named = next(&state, id).unwrap();
    assert_eq!((named.what, named.why), (Ahead::Part(part), Why::FailedPr));
    assert_eq!(
        up_next_step(&state, &state.tasks[&part]).map(|one| one.id),
        Some(on)
    );
}

#[test]
fn a_ticked_step_with_a_failed_pull_request_or_an_open_issue_comes_up_again() {
    for (kind, stage, why) in [
        (RecordKind::Pr, RecordStage::Failed, Why::FailedPr),
        (RecordKind::Issue, RecordStage::Open, Why::OpenIssue),
    ] {
        let (mut state, id) = state_with(task(&["one", "two"]));
        let held = state.tasks.get_mut(&id).unwrap();
        for one in &mut held.steps {
            one.done = true;
        }
        let last = held.steps[1].id;
        held.records.push(record(last, kind, stage));

        let named = up_next(&state, &state.tasks[&id]).unwrap();
        assert_eq!((named.what, named.why), (Ahead::Step(last), why));
        assert_eq!(up_next_step(&state, &state.tasks[&id]).unwrap().id, last);

        let held = state.tasks.get_mut(&id).unwrap();
        held.steps[1].done = false;
        held.steps[1].said = true;
        assert_eq!(
            up_next(&state, &state.tasks[&id]).map(|one| one.why),
            Some(why)
        );
    }
}

#[test]
fn a_ticked_step_with_a_fixed_pull_request_a_mark_or_discarded_never_comes_up() {
    let (mut state, id) = state_with(task(&["one"]));
    let held = state.tasks.get_mut(&id).unwrap();
    held.steps[0].done = true;
    let on = held.steps[0].id;

    held.records
        .push(record(on, RecordKind::Pr, RecordStage::Merged));
    assert!(up_next(&state, &state.tasks[&id]).is_none());

    let held = state.tasks.get_mut(&id).unwrap();
    let open = record(on, RecordKind::Pr, RecordStage::Open);
    held.marks.insert(open.id, marked());
    held.records.push(open);
    held.marks.insert(on, marked());
    assert!(up_next(&state, &state.tasks[&id]).is_none());

    let held = state.tasks.get_mut(&id).unwrap();
    held.records
        .push(record(on, RecordKind::Pr, RecordStage::Failed));
    held.steps[0].done = false;
    held.steps[0].dropped = Some(dropped());
    assert!(up_next(&state, &state.tasks[&id]).is_none());
}

#[test]
fn a_ticked_part_with_an_open_pending_item_is_not_to_say_done() {
    let (mut state, id, part) = with_part(&["one"]);
    tick_every_step(&mut state, part);
    let on = state.tasks[&part].steps[0].id;
    state.tasks.get_mut(&part).unwrap().records.push(record(
        on,
        RecordKind::Pending,
        RecordStage::Open,
    ));
    state.tasks.get_mut(&id).unwrap().steps[0].done = true;
    state.tasks.get_mut(&id).unwrap().retally();

    let named = next(&state, id).unwrap();
    assert_eq!(named.what, Ahead::Part(part));
    assert_ne!(named.why, Why::SayDone);
}

#[test]
fn a_part_with_every_step_discarded_and_none_done_is_not_to_say_done() {
    let (mut state, id, part) = with_part(&["one"]);
    let held = state.tasks.get_mut(&part).unwrap();
    held.steps[0].dropped = Some(dropped());
    held.retally();
    state.tasks.get_mut(&id).unwrap().steps[0].done = true;
    state.tasks.get_mut(&id).unwrap().retally();

    let named = next(&state, id).unwrap();
    assert_ne!(named.why, Why::SayDone);
}

#[test]
fn a_failed_pull_request_on_no_step_of_the_part_raises_the_part() {
    let (mut state, id, part) = with_part(&["one"]);
    let mut loose = record(Ulid::generate(), RecordKind::Pr, RecordStage::Failed);
    loose.step = None;
    state.tasks.get_mut(&part).unwrap().records.push(loose);

    let named = next(&state, id).unwrap();
    assert_eq!((named.what, named.why), (Ahead::Part(part), Why::FailedPr));
}

#[test]
fn an_open_issue_or_a_mark_on_a_loose_record_raises_the_part_and_a_closed_one_does_not() {
    let (mut state, id, part) = with_part(&["one"]);
    let mut issue = record(Ulid::generate(), RecordKind::Issue, RecordStage::Open);
    issue.step = None;
    state.tasks.get_mut(&part).unwrap().records.push(issue);
    assert_eq!(next(&state, id).unwrap().why, Why::OpenIssue);

    state.tasks.get_mut(&part).unwrap().records[0].stage = RecordStage::Solved;
    assert_eq!(
        next(&state, id).unwrap().what,
        Ahead::Step(state.tasks[&id].steps[0].id)
    );

    let mut pending = record(Ulid::generate(), RecordKind::Pending, RecordStage::Open);
    pending.step = None;
    let held = state.tasks.get_mut(&part).unwrap();
    held.marks.insert(pending.id, marked());
    held.records.push(pending);
    assert_eq!(next(&state, id).unwrap().why, Why::Important);
}

#[test]
fn a_part_takes_the_best_of_its_first_step_and_its_loose_records() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;
    let mut loose = record(Ulid::generate(), RecordKind::Pr, RecordStage::Failed);
    loose.step = None;
    state.tasks.get_mut(&part).unwrap().records.push(loose);

    assert_eq!(part_why(&state, &state.tasks[&part]), Some(Why::FailedPr));
    assert_eq!(next(&state, id).unwrap().what, Ahead::Part(part));
}

fn ts(second: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_800_000_000 + second).unwrap()
}

fn note_on(task: &mut Task, step: Option<StepId>, at: jiff::Timestamp) {
    task.log.push(crate::model::LogEntry {
        id: Ulid::generate(),
        at,
        tz: None,
        body: "moved".into(),
        by: None,
        via: None,
        replaces: None,
        step,
    });
}

fn order_of(state: &State, id: TaskId) -> Vec<Ahead> {
    line_of(state, &state.tasks[&id])
        .into_iter()
        .map(|one| one.what)
        .collect()
}

fn another_part(state: &mut State, whole: TaskId, texts: &[&str], order: &str) -> TaskId {
    let mut part = task(texts);
    part.created_by = Some(DeviceId("dev_a".into()));
    part.part_of = Some(whole);
    part.order = order.into();
    let id = part.id;
    state.tasks.insert(id, part);
    id
}

#[test]
fn of_two_steps_under_way_the_one_moved_last_goes_first_and_it_flips() {
    let mut task = task(&["one", "two", "three"]);
    for step in &mut task.steps {
        step.paged = true;
    }
    let (one, two, three) = (task.steps[0].id, task.steps[1].id, task.steps[2].id);
    note_on(&mut task, Some(one), ts(1));
    note_on(&mut task, Some(two), ts(2));
    let (mut state, id) = state_with(task);

    assert_eq!(
        order_of(&state, id),
        vec![Ahead::Step(two), Ahead::Step(one), Ahead::Step(three)]
    );
    // `in_line` keeps the task's order: it only says each step's level.
    let plain: Vec<Ahead> = in_line(&state.tasks[&id]).iter().map(|x| x.what).collect();
    assert_eq!(
        plain,
        vec![Ahead::Step(one), Ahead::Step(two), Ahead::Step(three)]
    );
    note_on(state.tasks.get_mut(&id).unwrap(), Some(one), ts(3));
    assert_eq!(
        order_of(&state, id),
        vec![Ahead::Step(one), Ahead::Step(two), Ahead::Step(three)]
    );
}

#[test]
fn a_record_moves_its_step_and_an_empty_note_or_one_on_another_step_does_not() {
    let mut task = task(&["one", "two"]);
    for step in &mut task.steps {
        step.paged = true;
    }
    let (one, two) = (task.steps[0].id, task.steps[1].id);
    let mut held = record(two, RecordKind::Pending, RecordStage::Open);
    held.at = ts(5);
    task.records.push(held);
    note_on(&mut task, Some(one), ts(9));
    task.log.last_mut().unwrap().body = "  ".into();
    let (state, id) = state_with(task.clone());

    assert_eq!(order_of(&state, id)[0], Ahead::Step(two));
    assert_eq!(worked_at(&State::default(), &task, Ahead::Step(one)), None);
    assert_eq!(
        worked_at(&State::default(), &task, Ahead::Step(two)),
        Some(ts(5))
    );
}

#[test]
fn of_two_parts_under_way_the_one_moved_later_is_up_next() {
    let (mut state, id, first_part) = with_part(&["one"]);
    state.tasks.get_mut(&first_part).unwrap().order = "a1".into();
    let second = another_part(&mut state, id, &["one"], "a2");
    for part in [first_part, second] {
        state.tasks.get_mut(&part).unwrap().steps[0].paged = true;
    }
    note_on(state.tasks.get_mut(&first_part).unwrap(), None, ts(1));
    note_on(state.tasks.get_mut(&second).unwrap(), None, ts(2));

    assert_eq!(next(&state, id).unwrap().what, Ahead::Part(second));
    note_on(state.tasks.get_mut(&first_part).unwrap(), None, ts(3));
    assert_eq!(next(&state, id).unwrap().what, Ahead::Part(first_part));
    assert_eq!(
        worked_at(&state, &state.tasks[&id], Ahead::Part(second)),
        Some(ts(2))
    );
}

#[test]
fn a_part_in_alert_beats_a_doing_one_moved_more_recently_and_todo_parts_keep_their_order() {
    let (mut state, id, alert) = with_part(&["one"]);
    state.tasks.get_mut(&alert).unwrap().order = "a1".into();
    let doing = another_part(&mut state, id, &["one"], "a2");
    state.tasks.get_mut(&doing).unwrap().steps[0].paged = true;
    let on = state.tasks[&alert].steps[0].id;
    let mut failed = record(on, RecordKind::Pr, RecordStage::Failed);
    failed.at = ts(1);
    state.tasks.get_mut(&alert).unwrap().records.push(failed);
    note_on(state.tasks.get_mut(&doing).unwrap(), None, ts(9));
    state.tasks.get_mut(&id).unwrap().steps.clear();

    assert_eq!(
        order_of(&state, id),
        vec![Ahead::Part(alert), Ahead::Part(doing)]
    );

    let (mut state, id, early) = with_part(&["one"]);
    state.tasks.get_mut(&early).unwrap().order = "a1".into();
    let late = another_part(&mut state, id, &["one"], "a2");
    state.tasks.get_mut(&id).unwrap().steps.clear();
    state.tasks.get_mut(&early).unwrap().steps_moved_at = Some(ts(1));
    state.tasks.get_mut(&late).unwrap().steps_moved_at = Some(ts(9));
    assert_eq!(
        order_of(&state, id),
        vec![Ahead::Part(early), Ahead::Part(late)],
        "Todo parts keep their order whatever their times"
    );
}

#[test]
fn last_worked_is_none_when_up_next_is_also_the_latest() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;
    note_on(state.tasks.get_mut(&part).unwrap(), None, ts(4));

    assert_eq!(next(&state, id).unwrap().what, Ahead::Part(part));
    assert!(last_worked(&state, &state.tasks[&id]).is_none());
}

#[test]
fn last_worked_names_the_doing_part_when_an_older_alert_heads_the_line() {
    let (mut state, id, alert) = with_part(&["one"]);
    state.tasks.get_mut(&alert).unwrap().order = "a1".into();
    let doing = another_part(&mut state, id, &["one"], "a2");
    state.tasks.get_mut(&doing).unwrap().steps[0].paged = true;
    let on = state.tasks[&alert].steps[0].id;
    let mut failed = record(on, RecordKind::Pr, RecordStage::Failed);
    failed.at = ts(1);
    state.tasks.get_mut(&alert).unwrap().records.push(failed);
    note_on(state.tasks.get_mut(&doing).unwrap(), None, ts(9));

    assert_eq!(next(&state, id).unwrap().what, Ahead::Part(alert));
    let (named, at) = last_worked(&state, &state.tasks[&id]).unwrap();
    assert_eq!(
        (named.what, named.why, at),
        (Ahead::Part(doing), Why::Doing, ts(9))
    );
}

#[test]
fn last_worked_is_none_on_a_closed_task_and_ignores_a_part_made_but_never_moved() {
    let (mut state, id, alert) = with_part(&["one"]);
    state.tasks.get_mut(&alert).unwrap().order = "a1".into();
    let on = state.tasks[&alert].steps[0].id;
    let mut failed = record(on, RecordKind::Pr, RecordStage::Failed);
    failed.at = ts(1);
    state.tasks.get_mut(&alert).unwrap().records.push(failed);
    let fresh = another_part(&mut state, id, &["one"], "a2");
    state.tasks.get_mut(&fresh).unwrap().steps[0].paged = true;

    assert_eq!(
        worked_at(&state, &state.tasks[&id], Ahead::Part(fresh)),
        None
    );
    assert!(last_worked(&state, &state.tasks[&id]).is_none());

    note_on(state.tasks.get_mut(&fresh).unwrap(), None, ts(9));
    assert_eq!(
        last_worked(&state, &state.tasks[&id]).unwrap().0.what,
        Ahead::Part(fresh)
    );
    state.tasks.get_mut(&id).unwrap().status = crate::model::Status::Done;
    assert!(last_worked(&state, &state.tasks[&id]).is_none());
}

#[test]
fn raised_by_names_the_record_of_a_step_a_loose_one_of_a_part_and_none_for_a_mark() {
    let mut own = task(&["one", "two"]);
    let (one, two) = (own.steps[0].id, own.steps[1].id);
    let failed = record(one, RecordKind::Pr, RecordStage::Failed);
    let failed_id = failed.id;
    own.records.push(failed);
    own.marks.insert(two, marked());
    let (state, id) = state_with(own);
    let line = line_of(&state, &state.tasks[&id]);
    let (holder, held) = raised_by(&state, &state.tasks[&id], line[0]).unwrap();
    assert_eq!((holder.id, held.id), (id, failed_id));
    let marked_step = line.iter().find(|x| x.what == Ahead::Step(two)).unwrap();
    assert_eq!(marked_step.why, Why::Important);
    assert!(raised_by(&state, &state.tasks[&id], *marked_step).is_none());

    let (mut state2, id2, part) = with_part(&["one"]);
    let mut issue = record(Ulid::generate(), RecordKind::Issue, RecordStage::Open);
    issue.step = None;
    let issue_id = issue.id;
    state2.tasks.get_mut(&part).unwrap().records.push(issue);
    let ahead = next(&state2, id2).unwrap();
    assert_eq!((ahead.what, ahead.why), (Ahead::Part(part), Why::OpenIssue));
    let (holder, held) = raised_by(&state2, &state2.tasks[&id2], ahead).unwrap();
    assert_eq!((holder.id, held.id), (part, issue_id));

    state2.tasks.get_mut(&part).unwrap().records.clear();
    let on = state2.tasks[&part].steps[0].id;
    let on_step = record(on, RecordKind::Pr, RecordStage::Failed);
    let on_step_id = on_step.id;
    state2.tasks.get_mut(&part).unwrap().records.push(on_step);
    let ahead = next(&state2, id2).unwrap();
    let (holder, held) = raised_by(&state2, &state2.tasks[&id2], ahead).unwrap();
    assert_eq!((holder.id, held.id), (part, on_step_id));
}

fn page_of_step(state: &mut State, step: StepId, wrote: jiff::Timestamp) {
    let id = Ulid::generate();
    let page: crate::model::Kept = serde_json::from_value(serde_json::json!({
        "id": id.to_string(), "file": format!("page-{id}"), "order": "a0",
        "step_of": step.to_string(), "wrote": wrote,
    }))
    .unwrap();
    state.docs.insert(id, page);
}

#[test]
fn a_step_written_on_its_page_moved_as_one_with_a_note_did() {
    let mut task = task(&["one", "two"]);
    let (one, two) = (task.steps[0].id, task.steps[1].id);
    task.steps[0].paged = true;
    note_on(&mut task, Some(two), ts(2));
    let (mut state, id) = state_with(task);

    assert_eq!(
        order_of(&state, id),
        vec![Ahead::Step(two), Ahead::Step(one)]
    );
    page_of_step(&mut state, one, ts(5));
    assert_eq!(
        order_of(&state, id),
        vec![Ahead::Step(one), Ahead::Step(two)]
    );
    assert_eq!(
        worked_at(&state, &state.tasks[&id], Ahead::Step(one)),
        Some(ts(5))
    );
}

#[test]
fn a_part_written_on_its_step_pages_moved_too() {
    let (mut state, id, part) = with_part(&["one"]);
    let on = state.tasks[&part].steps[0].id;
    let whole = state.tasks[&id].clone();
    assert_eq!(worked_at(&state, &whole, Ahead::Part(part)), None);

    page_of_step(&mut state, on, ts(7));
    let whole = state.tasks[&id].clone();
    assert_eq!(worked_at(&state, &whole, Ahead::Part(part)), Some(ts(7)));
}
