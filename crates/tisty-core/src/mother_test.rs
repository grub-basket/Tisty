use super::*;
use crate::event::DeviceId;
use crate::model::{Cadence, Dropped, Marked, Repeat, Resolved, Unit};
use ulid::Ulid;

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(second).unwrap()
}

fn step(text: &str, order: &str) -> Step {
    Step {
        id: Ulid::generate(),
        text: text.into(),
        order: order.into(),
        ..Step::default()
    }
}

fn record(kind: RecordKind, stage: RecordStage) -> Record {
    Record {
        id: Ulid::generate(),
        step: None,
        kind,
        title: "one".into(),
        url: None,
        stage,
        why: None,
        repo: None,
        branch: None,
        commit: None,
        at: at(0),
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

fn located(url: Option<&str>, repo: Option<&str>) -> Record {
    let mut one = record(RecordKind::Pr, RecordStage::Open);
    one.url = url.map(Into::into);
    one.repo = repo.map(Into::into);
    one
}

fn marked() -> Marked {
    Marked {
        at: at(0),
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

fn dropped() -> Dropped {
    Dropped {
        why: "no".into(),
        at: at(0),
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

fn word(drop: bool) -> Resolved {
    Resolved {
        at: at(0),
        by: DeviceId("dev_a".into()),
        entry: Ulid::generate(),
        via: None,
        drop,
        branch: None,
        pr: None,
    }
}

fn task(title: &str) -> Task {
    Task::new(TaskId::generate(), title, "a0")
}

fn whole_with_parts(count: usize) -> (State, TaskId, Vec<TaskId>) {
    let whole = task("Whole");
    let id = whole.id;
    let mut state = State::default();
    state.tasks.insert(id, whole);
    let mut parts = Vec::new();
    for at in 0..count {
        let mut part = task(&format!("Part {at}"));
        part.part_of = Some(id);
        parts.push(part.id);
        state.tasks.insert(part.id, part);
    }
    (state, id, parts)
}

#[test]
fn an_open_task_has_not_finished() {
    let task = task("Ship it");
    assert!(finished(&task).is_none());
}

#[test]
fn a_part_is_todo_until_something_is_written_on_it() {
    let mut part = task("Part");
    assert_eq!(part_stage(&part), StepStage::Todo);

    part.steps.push(step("one", "a0"));
    assert_eq!(part_stage(&part), StepStage::Todo);

    part.steps[0].paged = true;
    assert_eq!(part_stage(&part), StepStage::Doing);

    part.steps[0].paged = false;
    part.records
        .push(record(RecordKind::Pending, RecordStage::Open));
    assert_eq!(part_stage(&part), StepStage::Doing);
}

#[test]
fn a_part_with_only_an_important_note_is_not_begun_and_a_plain_note_begins_it() {
    let mut part = task("Part");
    let note = |body: &str| crate::model::LogEntry {
        id: Ulid::generate(),
        at: at(1),
        tz: None,
        body: body.into(),
        by: None,
        via: None,
        replaces: None,
        step: None,
    };
    let decided = note("Decided: wait for the client");
    part.marks.insert(decided.id, marked());
    part.log.push(decided);
    assert_eq!(part_stage(&part), StepStage::Todo);

    part.log.push(note("Started"));
    assert_eq!(part_stage(&part), StepStage::Doing);
}

#[test]
fn a_part_that_said_done_or_said_not_doing_is_said_whether_written_or_not() {
    let mut part = task("Part");
    part.resolved = Some(word(false));
    assert_eq!(part_stage(&part), StepStage::Said);

    part.resolved = Some(word(true));
    assert_eq!(part_stage(&part), StepStage::Said);

    part.steps.push(step("one", "a0"));
    part.steps[0].paged = true;
    assert_eq!(part_stage(&part), StepStage::Said);
    part.resolved = Some(word(false));
    assert_eq!(part_stage(&part), StepStage::Said);
}

#[test]
fn a_closed_part_is_done_or_discarded_whatever_it_holds() {
    let mut part = task("Part");
    part.steps.push(step("one", "a0"));
    part.status = Status::Done;
    assert_eq!(part_stage(&part), StepStage::Done);

    part.status = Status::Dropped;
    assert_eq!(part_stage(&part), StepStage::Discarded);
}

#[test]
fn waiting_tells_what_an_open_part_said_and_nothing_once_it_is_closed() {
    let mut part = task("Part");
    assert_eq!(waiting(&part), None);

    part.resolved = Some(word(false));
    assert_eq!(waiting(&part), Some(Waiting::SaidDone));

    part.resolved = Some(word(true));
    assert_eq!(waiting(&part), Some(Waiting::SaidNotDoing));

    part.status = Status::Done;
    assert_eq!(waiting(&part), None);
}

#[test]
fn a_mark_counts_only_on_a_step_or_a_record_still_to_do() {
    let (mut state, whole, parts) = whole_with_parts(1);
    state.assistants.insert(DeviceId("dev_a".into()));
    let part = state.tasks.get_mut(&parts[0]).unwrap();
    part.steps.push(step("open", "a0"));
    part.steps.push(step("done", "a1"));
    part.steps[1].done = true;
    let open_id = part.steps[0].id;
    let done_id = part.steps[1].id;
    let live = record(RecordKind::Pr, RecordStage::Open);
    let merged = record(RecordKind::Pr, RecordStage::Merged);
    for id in [open_id, done_id, live.id, merged.id] {
        part.marks.insert(id, marked());
    }
    part.records.push(live);
    part.records.push(merged);

    let lines = part_lines(&state, whole);
    assert_eq!(lines[0].important, 2);
}

#[test]
fn a_part_line_counts_its_failed_pull_requests_and_open_issues_and_alerts_only_while_open() {
    let (mut state, whole, parts) = whole_with_parts(1);
    let part = state.tasks.get_mut(&parts[0]).unwrap();
    part.records
        .push(record(RecordKind::Pr, RecordStage::Failed));
    part.records.push(record(RecordKind::Pr, RecordStage::Open));
    part.records
        .push(record(RecordKind::Issue, RecordStage::Open));
    part.records
        .push(record(RecordKind::Issue, RecordStage::Solved));

    let line = &part_lines(&state, whole)[0];
    assert_eq!((line.failed, line.issues, line.important), (1, 1, 0));
    assert!(line.alert());

    state.tasks.get_mut(&parts[0]).unwrap().status = Status::Done;
    assert!(!part_lines(&state, whole)[0].alert());
}

fn note_at(second: i64, body: &str) -> LogEntry {
    LogEntry {
        id: Ulid::generate(),
        at: at(second),
        tz: None,
        body: body.into(),
        by: None,
        via: None,
        replaces: None,
        step: None,
    }
}

#[test]
fn key_notes_are_the_marked_journal_notes_newest_first() {
    let mut part = task("Part");
    let (old, plain, blank, new) = (
        note_at(1, "Old decision"),
        note_at(2, "Plain"),
        note_at(3, "  "),
        note_at(4, "New block"),
    );
    for one in [&old, &blank, &new] {
        part.marks.insert(one.id, marked());
    }
    part.log = vec![old.clone(), plain, blank, new.clone()];

    let kept: Vec<_> = key_notes(&part).iter().map(|one| one.id).collect();

    assert_eq!(kept, [new.id, old.id]);
    assert!(key_notes(&task("Empty")).is_empty());
}

#[test]
fn a_notes_first_line_is_the_first_one_that_says_something() {
    assert_eq!(
        first_line_of(
            "
  
  Decided: cache 
more"
        ),
        "Decided: cache"
    );
    assert_eq!(first_line_of("one line"), "one line");
    assert_eq!(
        first_line_of(
            " 
 "
        ),
        ""
    );
}

#[test]
fn a_part_line_counts_its_key_notes_and_a_key_note_never_makes_it_alert() {
    let (mut state, whole, parts) = whole_with_parts(1);
    let part = state.tasks.get_mut(&parts[0]).unwrap();
    part.steps.push(step("only", "a0"));
    let first = note_at(1, "Decided");
    let second = note_at(2, "Blocked");
    part.marks.insert(first.id, marked());
    part.marks.insert(second.id, marked());
    part.log = vec![first, second, note_at(3, "plain")];

    let line = &part_lines(&state, whole)[0];

    assert_eq!(line.key, 2);
    assert_eq!(line.important, 0);
    assert!(!line.alert());
}

#[test]
fn parts_come_alerting_first_then_doing_said_todo_done_and_discarded() {
    let (mut state, whole, parts) = whole_with_parts(6);
    state.tasks.get_mut(&parts[0]).unwrap().status = Status::Dropped;
    state.tasks.get_mut(&parts[1]).unwrap().status = Status::Done;
    state.tasks.get_mut(&parts[3]).unwrap().resolved = Some(word(false));
    let doing = state.tasks.get_mut(&parts[4]).unwrap();
    doing.steps.push(step("one", "a0"));
    doing.steps[0].paged = true;
    state
        .tasks
        .get_mut(&parts[5])
        .unwrap()
        .records
        .push(record(RecordKind::Issue, RecordStage::Open));

    let order: Vec<TaskId> = part_lines(&state, whole)
        .iter()
        .map(|line| line.part.id)
        .collect();
    assert_eq!(
        order,
        vec![parts[5], parts[4], parts[3], parts[2], parts[1], parts[0]]
    );
}

#[test]
fn a_part_that_said_not_doing_sorts_after_a_doing_part() {
    let (mut state, whole, parts) = whole_with_parts(3);
    let said = state.tasks.get_mut(&parts[0]).unwrap();
    said.steps.push(step("one", "a0"));
    said.steps[0].paged = true;
    said.resolved = Some(word(true));
    let doing = state.tasks.get_mut(&parts[1]).unwrap();
    doing.steps.push(step("one", "a0"));
    doing.steps[0].paged = true;

    let order: Vec<TaskId> = part_lines(&state, whole)
        .iter()
        .map(|line| line.part.id)
        .collect();
    assert_eq!(order, vec![parts[1], parts[0], parts[2]]);
}

fn ticked_part() -> Task {
    let mut part = task("Part");
    part.steps.push(step("one", "a0"));
    part.steps.push(step("two", "a1"));
    part.steps[0].done = true;
    part.steps[1].said = true;
    part.retally();
    part
}

#[test]
fn a_part_is_all_ticked_when_every_step_is_done_or_said_and_nothing_is_left_on_it() {
    let part = ticked_part();
    assert!(all_ticked(&part));

    let mut discarded = ticked_part();
    discarded.steps.push(step("three", "a2"));
    discarded.steps[2].dropped = Some(dropped());
    discarded.retally();
    assert!(all_ticked(&discarded));
}

#[test]
fn a_part_with_no_step_or_only_discarded_ones_is_not_all_ticked() {
    assert!(!all_ticked(&task("Empty")));

    let mut part = task("Dropped");
    part.steps.push(step("one", "a0"));
    part.steps[0].dropped = Some(dropped());
    part.retally();
    assert!(!all_ticked(&part));
}

#[test]
fn a_part_with_an_open_step_is_not_all_ticked() {
    let mut part = ticked_part();
    part.steps.push(step("three", "a2"));
    part.retally();
    assert!(!all_ticked(&part));
}

#[test]
fn a_closed_part_or_one_that_said_its_word_is_not_all_ticked() {
    let mut closed = ticked_part();
    closed.status = Status::Done;
    assert!(!all_ticked(&closed));

    let mut said = ticked_part();
    said.resolved = Some(word(false));
    assert!(!all_ticked(&said));
}

#[test]
fn a_failed_pull_request_an_open_issue_or_an_open_pending_item_keeps_a_part_from_all_ticked() {
    for (kind, stage) in [
        (RecordKind::Pr, RecordStage::Failed),
        (RecordKind::Issue, RecordStage::Open),
        (RecordKind::Pending, RecordStage::Open),
    ] {
        let mut loose = ticked_part();
        loose.records.push(record(kind, stage));
        assert!(!all_ticked(&loose), "{kind:?} {stage:?} on no step");

        let mut on_step = ticked_part();
        let mut one = record(kind, stage);
        one.step = Some(on_step.steps[0].id);
        on_step.records.push(one);
        assert!(!all_ticked(&on_step), "{kind:?} {stage:?} on a step");
    }
}

#[test]
fn a_merged_pull_request_or_a_solved_issue_leaves_a_part_all_ticked() {
    let mut part = ticked_part();
    part.records
        .push(record(RecordKind::Pr, RecordStage::Merged));
    part.records
        .push(record(RecordKind::Issue, RecordStage::Solved));
    part.records
        .push(record(RecordKind::Pending, RecordStage::Discarded));
    assert!(all_ticked(&part));
}

#[test]
fn a_live_mark_keeps_a_part_from_all_ticked() {
    let mut part = ticked_part();
    let live = record(RecordKind::Pr, RecordStage::Open);
    part.marks.insert(live.id, marked());
    part.records.push(live);
    assert!(!all_ticked(&part));
}

#[test]
fn only_the_agent_s_open_part_is_to_say_done_in_its_line() {
    let (mut state, whole, parts) = whole_with_parts(3);
    state.assistants.insert(DeviceId("dev_a".into()));
    for id in &parts {
        let held = state.tasks.get_mut(id).unwrap();
        *held = Task {
            id: *id,
            part_of: Some(whole),
            created_by: Some(DeviceId("dev_a".into())),
            ..ticked_part()
        };
    }
    state.tasks.get_mut(&parts[1]).unwrap().for_person = true;
    state.tasks.get_mut(&parts[2]).unwrap().hidden = true;

    let lines = part_lines(&state, whole);
    assert_eq!(lines.len(), 2);
    let flag = |id: TaskId| {
        lines
            .iter()
            .find(|line| line.part.id == id)
            .unwrap()
            .say_done
    };
    assert!(flag(parts[0]));
    assert!(!flag(parts[1]));
}

#[test]
fn a_hidden_part_is_no_part_at_all() {
    let (mut state, whole, parts) = whole_with_parts(2);
    state.tasks.get_mut(&parts[1]).unwrap().hidden = true;

    assert_eq!(parts_of(&state, whole).len(), 1);
    assert_eq!(part_lines(&state, whole).len(), 1);
}

#[test]
fn a_pull_request_noted_on_the_whole_and_on_a_part_is_kept_on_the_part_only() {
    let (mut state, whole, parts) = whole_with_parts(1);
    let shared = located(Some("https://x/pull/1"), Some("a/b"));
    state
        .tasks
        .get_mut(&parts[0])
        .unwrap()
        .records
        .push(shared.clone());
    let own = located(Some("https://x/pull/2"), Some("a/b"));
    let holder = state.tasks.get_mut(&whole).unwrap();
    holder.records.push(shared);
    holder.records.push(own.clone());

    let kept = own_records(&state, &state.tasks[&whole]);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].id, own.id);
}

#[test]
fn a_record_is_the_same_one_only_when_both_its_repo_and_its_url_are_the_same() {
    let (mut state, whole, parts) = whole_with_parts(1);
    let part = state.tasks.get_mut(&parts[0]).unwrap();
    part.records
        .push(located(Some("https://x/pull/1"), Some("a/b")));
    part.records.push(located(Some("https://x/pull/3"), None));
    part.records.push(located(None, Some("a/b")));
    let holder = state.tasks.get_mut(&whole).unwrap();
    holder
        .records
        .push(located(Some("https://x/pull/1"), Some("other/repo")));
    holder.records.push(located(Some("https://x/pull/3"), None));
    holder.records.push(located(None, Some("a/b")));

    assert_eq!(own_records(&state, &state.tasks[&whole]).len(), 3);
}

#[test]
fn a_hidden_part_does_not_take_a_record_off_the_whole() {
    let (mut state, whole, parts) = whole_with_parts(1);
    let shared = located(Some("https://x/pull/1"), Some("a/b"));
    let part = state.tasks.get_mut(&parts[0]).unwrap();
    part.hidden = true;
    part.records.push(shared.clone());
    state.tasks.get_mut(&whole).unwrap().records.push(shared);

    assert_eq!(own_records(&state, &state.tasks[&whole]).len(), 1);
}

fn chain(turns: usize) -> (State, Vec<TaskId>) {
    let mut state = State::default();
    let mut ids: Vec<TaskId> = Vec::new();
    for at in 0..turns {
        let mut turn = task("Routine");
        turn.after = ids.last().copied();
        if at == 0 {
            turn.repeat = Some(Repeat::done(Cadence {
                every: 1,
                unit: Unit::Day,
            }));
        }
        ids.push(turn.id);
        state.tasks.insert(turn.id, turn);
    }
    (state, ids)
}

#[test]
fn a_task_that_is_no_routine_has_no_turns() {
    let (state, id, _) = whole_with_parts(0);
    assert!(turns(&state, &state.tasks[&id]).is_none());
}

#[test]
fn turns_tell_where_the_turn_stands_in_its_chain_and_what_the_one_before_left() {
    let (mut state, ids) = chain(3);
    let first = state.tasks.get_mut(&ids[0]).unwrap();
    first.status = Status::Dropped;
    let before = state.tasks.get_mut(&ids[1]).unwrap();
    before.status = Status::Done;
    before.completed_at = Some(at(500));
    before.steps.push(step("one", "a0"));
    before.steps.push(step("two", "a1"));
    before.steps[0].done = true;
    before.records.push(located(Some("https://x/pull/1"), None));
    before
        .records
        .push(record(RecordKind::Pr, RecordStage::Open));
    before
        .records
        .push(record(RecordKind::Pr, RecordStage::Merged));
    before
        .records
        .push(record(RecordKind::Issue, RecordStage::Open));
    before.retally();

    let told = turns(&state, &state.tasks[&ids[2]]).unwrap();
    assert_eq!((told.at, told.of), (3, 3));
    assert_eq!((told.kept, told.dropped), (1, 1));
    let previous = told.previous.unwrap();
    assert_eq!(previous.id, ids[1]);
    assert_eq!(previous.status, Status::Done);
    assert_eq!(previous.closed, Some(at(500)));
    assert_eq!((previous.done, previous.of), (1, 2));
    assert_eq!((previous.open_prs, previous.open_issues), (1, 1));
    assert_eq!(
        previous.open_branches, 1,
        "a PR record with no link is a branch"
    );
}

#[test]
fn the_first_turn_has_no_previous_one() {
    let (state, ids) = chain(2);
    let told = turns(&state, &state.tasks[&ids[0]]).unwrap();
    assert_eq!((told.at, told.of), (1, 2));
    assert!(told.previous.is_none());
}

#[test]
fn a_previous_turn_still_open_has_no_closed_date() {
    let (mut state, ids) = chain(2);
    state.tasks.get_mut(&ids[0]).unwrap().completed_at = Some(at(9));

    let told = turns(&state, &state.tasks[&ids[1]]).unwrap();
    assert_eq!(told.previous.unwrap().closed, None);
}

#[test]
fn the_state_of_a_task_that_is_no_routine_is_its_own() {
    let (state, id, _) = whole_with_parts(0);
    assert_eq!(state_of(&state, &state.tasks[&id]), StateOf::Own);
}

#[test]
fn the_state_of_a_closed_turn_is_not_shown() {
    let (mut state, ids) = chain(2);
    let closed = state.tasks.get_mut(&ids[0]).unwrap();
    closed.status = Status::Done;
    closed.stated_at = Some(at(10));

    assert_eq!(state_of(&state, &state.tasks[&ids[0]]), StateOf::Hidden);
}

#[test]
fn the_state_of_an_open_turn_is_its_own_once_it_wrote_it() {
    let (mut state, ids) = chain(2);
    state.tasks.get_mut(&ids[1]).unwrap().stated_at = Some(at(20));

    assert_eq!(state_of(&state, &state.tasks[&ids[1]]), StateOf::Own);
}

#[test]
fn the_state_of_an_open_turn_that_wrote_none_is_the_latest_one_an_earlier_turn_wrote() {
    let (mut state, ids) = chain(3);
    state.tasks.get_mut(&ids[0]).unwrap().stated_at = Some(at(10));
    state.tasks.get_mut(&ids[1]).unwrap().stated_at = Some(at(30));
    state.tasks.get_mut(&ids[0]).unwrap().status = Status::Done;
    state.tasks.get_mut(&ids[1]).unwrap().status = Status::Done;

    assert_eq!(
        state_of(&state, &state.tasks[&ids[2]]),
        StateOf::Earlier(Some(at(30)))
    );
}

#[test]
fn no_turn_having_written_a_state_the_open_turn_holds_it_as_its_own() {
    let (state, ids) = chain(2);

    assert_eq!(state_of(&state, &state.tasks[&ids[1]]), StateOf::Own);
}

fn closed_with_steps() -> Task {
    let mut done = task("Done");
    done.status = Status::Done;
    done.steps.push(step("ticked", "a0"));
    done.steps.push(step("left", "a1"));
    done.steps.push(step("thrown", "a2"));
    done.steps[0].done = true;
    done.steps[2].dropped = Some(dropped());
    done.retally();
    done
}

#[test]
fn the_unticked_steps_of_a_closed_task_never_include_a_discarded_one() {
    let done = closed_with_steps();
    let told = finished(&done).unwrap();

    assert_eq!(told.unticked.len(), 1);
    assert_eq!(told.unticked[0].text, "left");
    assert_eq!(told.discarded.len(), 1);
    assert_eq!(told.discarded[0].text, "thrown");
    assert_eq!((told.steps.done, told.steps.all), (1, 2));
}

#[test]
fn a_closing_note_with_nothing_written_is_no_word() {
    let mut done = closed_with_steps();
    let entry = LogEntry {
        id: Ulid::generate(),
        at: at(0),
        tz: None,
        body: "   ".into(),
        by: None,
        via: None,
        replaces: None,
        step: None,
    };
    let mut said = word(false);
    said.entry = entry.id;
    done.log.push(entry);
    done.resolved = Some(said);

    assert!(finished(&done).unwrap().word.is_none());
}

#[test]
fn a_closed_task_tells_its_word_its_pull_request_and_its_branch() {
    let mut done = closed_with_steps();
    let entry = LogEntry {
        id: Ulid::generate(),
        at: at(0),
        tz: None,
        body: "shipped it".into(),
        by: None,
        via: None,
        replaces: None,
        step: None,
    };
    let mut said = word(false);
    said.entry = entry.id;
    said.pr = Some("https://x/pull/9".into());
    said.branch = Some("feat/x".into());
    done.log.push(entry);
    done.resolved = Some(said);
    done.records.push(located(Some("https://x/pull/9"), None));
    done.records.push(record(RecordKind::Pr, RecordStage::Open));
    done.records
        .push(record(RecordKind::Issue, RecordStage::Open));
    done.records
        .push(record(RecordKind::Issue, RecordStage::Solved));

    let told = finished(&done).unwrap();
    assert_eq!(told.word.unwrap().body, "shipped it");
    assert_eq!(told.pr, Some("https://x/pull/9"));
    assert_eq!(told.branch, Some("feat/x"));
    assert_eq!((told.open_prs, told.open_issues), (1, 1));
    assert_eq!(
        told.open_branches, 1,
        "a PR record with no link is a branch"
    );
    assert!(!told.dropped);
}

#[test]
fn a_dropped_task_finishes_as_dropped_and_one_with_no_word_has_none() {
    let mut gone = task("Gone");
    gone.status = Status::Dropped;

    let told = finished(&gone).unwrap();
    assert!(told.dropped);
    assert!(told.word.is_none());
    assert!(told.pr.is_none() && told.branch.is_none());
}

#[test]
fn a_done_task_left_with_an_agents_not_doing_word_tells_no_delivery() {
    let mut done = closed_with_steps();
    let entry = LogEntry {
        id: Ulid::generate(),
        at: at(0),
        tz: None,
        body: "moot".into(),
        by: None,
        via: None,
        replaces: None,
        step: None,
    };
    let mut said = word(true);
    said.entry = entry.id;
    done.log.push(entry);
    done.resolved = Some(said);

    assert!(finished(&done).unwrap().word.is_none());
}

fn branch() -> Record {
    record(RecordKind::Pr, RecordStage::Open)
}

fn pull_request(stage: RecordStage) -> Record {
    let mut one = record(RecordKind::Pr, stage);
    one.url = Some("https://github.com/o/r/pull/1".into());
    one
}

#[test]
fn a_failed_pull_request_or_branch_and_an_open_pending_item_are_against_done() {
    assert!(against_done(&pull_request(RecordStage::Failed)));
    assert!(against_done(&record(RecordKind::Pr, RecordStage::Failed)));
    assert!(against_done(&record(
        RecordKind::Pending,
        RecordStage::Open
    )));
}

#[test]
fn an_open_or_fixed_pull_request_a_branch_an_issue_and_every_closed_record_are_not_against_done() {
    assert!(!against_done(&pull_request(RecordStage::Open)));
    assert!(!against_done(&pull_request(RecordStage::Fixed)));
    assert!(!against_done(&branch()));
    assert!(!against_done(&record(RecordKind::Issue, RecordStage::Open)));
    assert!(!against_done(&pull_request(RecordStage::Merged)));
    assert!(!against_done(&record(
        RecordKind::Pending,
        RecordStage::Solved
    )));
    assert!(!against_done(&record(
        RecordKind::Pending,
        RecordStage::Discarded
    )));
}

#[test]
fn unpublished_counts_branches_pull_requests_and_issues_apart_and_leaves_out_what_is_against_done()
{
    let mut task = task("Whole");
    task.records = vec![
        branch(),
        branch(),
        pull_request(RecordStage::Open),
        pull_request(RecordStage::Fixed),
        record(RecordKind::Issue, RecordStage::Open),
        pull_request(RecordStage::Failed),
        record(RecordKind::Pending, RecordStage::Open),
        pull_request(RecordStage::Merged),
        record(RecordKind::Issue, RecordStage::Solved),
    ];

    let left = Unpublished::of(&task);

    assert_eq!(
        left,
        Unpublished {
            branches: 2,
            prs: 2,
            issues: 1
        }
    );
    assert!(left.any());
    assert_eq!(unpublished(&task).count(), 5);
}

#[test]
fn a_task_with_every_record_closed_has_nothing_unpublished() {
    let mut task = task("Whole");
    task.records = vec![
        pull_request(RecordStage::Merged),
        record(RecordKind::Issue, RecordStage::Discarded),
    ];

    assert_eq!(Unpublished::of(&task), Unpublished::default());
    assert!(!Unpublished::of(&task).any());
}

#[test]
fn unpublished_is_said_only_for_an_open_task_with_a_word_to_be_done() {
    let mut part = task("Part");
    part.records = vec![branch(), pull_request(RecordStage::Open)];
    assert_eq!(Unpublished::said_done(&part), Unpublished::default());

    part.resolved = Some(word(true));
    assert_eq!(Unpublished::said_done(&part), Unpublished::default());

    part.resolved = Some(word(false));
    assert_eq!(
        Unpublished::said_done(&part),
        Unpublished {
            branches: 1,
            prs: 1,
            issues: 0
        }
    );

    part.status = Status::Done;
    assert_eq!(Unpublished::said_done(&part), Unpublished::default());
}

#[test]
fn a_part_line_carries_what_the_part_said_done_left_unpublished() {
    let (mut state, _, parts) = whole_with_parts(1);
    let part = state.tasks.get_mut(&parts[0]).unwrap();
    part.records = vec![branch()];
    assert!(!part_line(&state, &state.tasks[&parts[0]]).unpublished.any());

    state.tasks.get_mut(&parts[0]).unwrap().resolved = Some(word(false));
    let line = part_line(&state, &state.tasks[&parts[0]]);

    assert_eq!(line.unpublished.branches, 1);
}

#[test]
fn a_line_opening_with_a_shouted_or_bold_label_is_labelled() {
    for line in [
        "OJO: x",
        "- ROOT CAUSE: x",
        "* OJO: x",
        "**Decisión:** x",
        "**Decisión**: x",
        "DECISIÓN: x",
    ] {
        assert!(label_of(line).is_some(), "{line:?}");
    }
    assert_eq!(label_of("- ROOT CAUSE: x"), Some("ROOT CAUSE"));
    assert_eq!(label_of("**Decisión:** x"), Some("Decisión"));
    assert_eq!(label_of("**Decisión**: x"), Some("Decisión"));
}

#[test]
fn a_line_without_such_a_shape_has_no_label() {
    for line in [
        "Ojo: x",
        "Hecho: x",
        "HTTP 500: x",
        "no colon",
        "OJO sin dos puntos",
        "**2026-12-12 00:40** · Claude",
        "ONE TWO THREE FOUR FIVE: x",
        "A B C D E: x",
    ] {
        assert_eq!(label_of(line), None, "{line:?}");
    }
}
