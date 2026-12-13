use super::*;
use crate::event::{DeviceId, Op};
use crate::model::{RecordKind, RecordStage, TaskId};

fn event(at: i64, op: Op) -> Event {
    Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_second(at).unwrap(),
        op,
    )
}

#[test]
fn a_record_said_twice_keeps_who_noted_it_first() {
    let id = TaskId::from_parts(1, 1);
    let mut task = Task::new(id, "Ship it", "a0");
    let first = RecordAdd::new(
        ulid::Ulid::from_parts(2, 2),
        RecordKind::Pr,
        "Fix",
        RecordStage::Open,
    );
    let later = RecordAdd {
        stage: RecordStage::Failed,
        ..first.clone()
    };
    recorded(
        &mut task,
        &event(
            10,
            Op::TaskRecord {
                id,
                d: first.clone(),
            },
        ),
        &first,
    );
    recorded(
        &mut task,
        &event(
            20,
            Op::TaskRecord {
                id,
                d: later.clone(),
            },
        ),
        &later,
    );

    assert_eq!(task.records.len(), 1);
    assert_eq!(task.records[0].stage, RecordStage::Failed);
    assert_eq!(task.records[0].at.as_second(), 10);
}

use crate::event::{DeviceKind, LogAdd, PageChange, Paged, StepAdd, StepRef, TaskAdd};
use crate::model::StepStage;
use ulid::Ulid;

fn stamp(n: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(crate::door::ANY_TASK_FROM.as_second() + n).unwrap()
}

fn by(who: &str, n: i64, op: Op) -> Event {
    let mut event = Event::new(DeviceId(who.into()), stamp(n), op);
    event.version = crate::event::LAYERED_FROM - 1;
    event
}

fn layered_by_hand(mut event: Event) -> Event {
    event.version = crate::event::LAYERED_FROM;
    event
}

fn agent_joined() -> Event {
    by(
        "dev_agent",
        0,
        Op::DeviceJoin {
            d: DeviceId("dev_agent".into()),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    )
}

fn filed(who: &str, id: TaskId) -> Event {
    by(
        who,
        1,
        Op::TaskAdd {
            id,
            d: TaskAdd::new("Ship it", "a0"),
        },
    )
}

fn planned(who: &str, n: i64, id: TaskId, step: Ulid, text: &str) -> Event {
    by(
        who,
        n,
        Op::StepAdd {
            id,
            d: StepAdd {
                step,
                text: text.into(),
                order: format!("a{n}"),
            },
        },
    )
}

fn set_aside(who: &str, n: i64, id: TaskId, step: Ulid, why: &str) -> Event {
    by(
        who,
        n,
        Op::StepDrop {
            id,
            d: StepDrop::new(step, why),
        },
    )
}

fn ticked(who: &str, n: i64, id: TaskId, step: Ulid) -> Event {
    by(
        who,
        n,
        Op::StepDone {
            id,
            d: StepRef { step },
        },
    )
}

fn pr(record: Ulid, title: &str, stage: RecordStage) -> RecordAdd {
    RecordAdd::new(record, RecordKind::Pr, title, stage)
}

fn noted(who: &str, n: i64, id: TaskId, d: RecordAdd) -> Event {
    by(who, n, Op::TaskRecord { id, d })
}

fn with_a_step() -> (Vec<Event>, TaskId, Ulid) {
    let id = TaskId::from_parts(5, 5);
    let step = Ulid::generate();
    (
        vec![
            filed("dev_me", id),
            planned("dev_me", 2, id, step, "Write it"),
        ],
        id,
        step,
    )
}

#[test]
fn a_step_set_aside_keeps_why_and_who_and_when() {
    let (mut log, id, step) = with_a_step();
    let mut drop = set_aside("dev_me", 3, id, step, "Not needed");
    drop.via = Some("cli".into());
    log.push(drop);

    let state = State::replay(&log);
    let one = &state.tasks[&id].steps[0];
    let dropped = one.dropped.as_ref().unwrap();

    assert_eq!(dropped.why, "Not needed");
    assert_eq!(dropped.at, stamp(3));
    assert_eq!(dropped.by, DeviceId("dev_me".into()));
    assert_eq!(dropped.via.as_deref(), Some("cli"));
    assert!(!one.open());
}

#[test]
fn a_done_step_is_not_set_aside() {
    let (mut log, id, step) = with_a_step();
    log.push(ticked("dev_me", 3, id, step));
    log.push(set_aside("dev_me", 4, id, step, "Changed my mind"));

    let state = State::replay(&log);

    assert!(state.tasks[&id].steps[0].done);
    assert!(state.tasks[&id].steps[0].dropped.is_none());
}

#[test]
fn setting_a_step_aside_takes_the_word_off_it() {
    let (mut log, id, step) = with_a_step();
    log.push(by(
        "dev_me",
        3,
        Op::StepSaid {
            id,
            d: StepRef { step },
        },
    ));
    assert!(State::replay(&log).tasks[&id].steps[0].said);
    log.push(set_aside("dev_me", 4, id, step, "No longer"));

    let one = &State::replay(&log).tasks[&id].steps[0].clone();

    assert!(!one.said);
    assert!(one.dropped.is_some());
}

#[test]
fn a_word_on_a_step_set_aside_does_nothing() {
    let (mut log, id, step) = with_a_step();
    log.push(set_aside("dev_me", 3, id, step, "No longer"));
    log.push(by(
        "dev_me",
        4,
        Op::StepSaid {
            id,
            d: StepRef { step },
        },
    ));

    assert!(!State::replay(&log).tasks[&id].steps[0].said);
}

#[test]
fn ticking_a_step_set_aside_brings_it_back() {
    let (mut log, id, step) = with_a_step();
    log.push(set_aside("dev_me", 3, id, step, "No longer"));
    log.push(ticked("dev_me", 4, id, step));

    let one = &State::replay(&log).tasks[&id].steps[0].clone();

    assert!(one.done);
    assert!(one.dropped.is_none());
}

#[test]
fn a_step_set_aside_comes_back_with_an_undrop() {
    let (mut log, id, step) = with_a_step();
    log.push(set_aside("dev_me", 3, id, step, "No longer"));
    log.push(by(
        "dev_me",
        4,
        Op::StepUndrop {
            id,
            d: StepRef { step },
        },
    ));

    let state = State::replay(&log);

    assert!(state.tasks[&id].steps[0].dropped.is_none());
    assert!(state.tasks[&id].steps[0].open());
}

#[test]
fn a_record_said_twice_by_two_hands_keeps_the_first_and_takes_the_latest() {
    let (mut log, id, _) = with_a_step();
    let record = Ulid::generate();
    let mut first = noted("dev_me", 3, id, pr(record, "Fix", RecordStage::Open));
    first.via = Some("cli".into());
    let later = RecordAdd {
        url: Some("https://x.test/1".into()),
        why: Some("ci red".into()),
        ..pr(record, "Fix it", RecordStage::Failed)
    };
    log.extend([first, noted("dev_other", 9, id, later)]);

    let state = State::replay(&log);
    let one = &state.tasks[&id].records[0];

    assert_eq!(state.tasks[&id].records.len(), 1);
    assert_eq!(one.title, "Fix it");
    assert_eq!(one.stage, RecordStage::Failed);
    assert_eq!(one.why.as_deref(), Some("ci red"));
    assert_eq!(one.url.as_deref(), Some("https://x.test/1"));
    assert_eq!((one.at, one.by.0.as_str()), (stamp(3), "dev_me"));
    assert_eq!(one.via.as_deref(), Some("cli"));
}

#[test]
fn a_record_in_a_stage_its_kind_does_not_take_is_ignored() {
    let (mut log, id, _) = with_a_step();
    let issue = RecordAdd::new(
        Ulid::generate(),
        RecordKind::Issue,
        "Bug",
        RecordStage::Failed,
    );
    let solved_pr = pr(Ulid::generate(), "Fix", RecordStage::Solved);
    log.extend([
        noted("dev_me", 3, id, issue),
        noted("dev_me", 4, id, solved_pr),
    ]);

    assert!(State::replay(&log).tasks[&id].records.is_empty());
}

#[test]
fn restaging_changes_stage_and_why_and_ignores_a_stage_the_kind_refuses() {
    let (mut log, id, _) = with_a_step();
    let record = Ulid::generate();
    log.push(noted("dev_me", 3, id, pr(record, "Fix", RecordStage::Open)));
    let restage = |n, stage, why: Option<&str>| {
        by(
            "dev_me",
            n,
            Op::RecordStage {
                id,
                d: Restage {
                    record,
                    stage,
                    why: why.map(Into::into),
                    branch: None,
                    commit: None,
                },
            },
        )
    };
    log.push(restage(4, RecordStage::Failed, Some("tests")));
    let state = State::replay(&log);
    assert_eq!(state.tasks[&id].records[0].stage, RecordStage::Failed);
    assert_eq!(state.tasks[&id].records[0].why.as_deref(), Some("tests"));

    log.push(restage(5, RecordStage::Solved, Some("no")));
    let state = State::replay(&log);
    assert_eq!(state.tasks[&id].records[0].stage, RecordStage::Failed);
    assert_eq!(state.tasks[&id].records[0].why.as_deref(), Some("tests"));
}

#[test]
fn a_record_taken_out_can_be_put_in_again() {
    let (mut log, id, _) = with_a_step();
    let record = Ulid::generate();
    log.push(noted("dev_me", 3, id, pr(record, "Fix", RecordStage::Open)));
    let gone = RecordAdd {
        gone: true,
        ..pr(record, "Fix", RecordStage::Open)
    };
    log.push(noted("dev_me", 4, id, gone));
    assert!(State::replay(&log).tasks[&id].records.is_empty());

    log.push(noted(
        "dev_other",
        5,
        id,
        pr(record, "Fix", RecordStage::Merged),
    ));
    let state = State::replay(&log);

    assert_eq!(state.tasks[&id].records.len(), 1);
    assert_eq!(state.tasks[&id].records[0].by.0, "dev_other");
}

#[test]
fn a_mark_remembers_who_put_it_on_and_comes_off() {
    let (mut log, id, step) = with_a_step();
    let mut on = by(
        "dev_me",
        3,
        Op::TaskMark {
            id,
            d: Mark::new(step, true),
        },
    );
    on.via = Some("app".into());
    log.push(on);

    let state = State::replay(&log);
    let marked = state.tasks[&id].important(step).unwrap();
    assert_eq!((marked.at, marked.by.0.as_str()), (stamp(3), "dev_me"));
    assert_eq!(marked.via.as_deref(), Some("app"));

    log.push(by(
        "dev_me",
        4,
        Op::TaskMark {
            id,
            d: Mark::new(step, false),
        },
    ));
    assert!(State::replay(&log).tasks[&id].marks.is_empty());
}

#[test]
fn a_mark_said_with_its_own_hand_keeps_that_hand() {
    let (mut log, id, step) = with_a_step();
    let d = Mark {
        at: Some(stamp(100)),
        by: Some(DeviceId("dev_old".into())),
        via: Some("cli".into()),
        ..Mark::new(step, true)
    };
    log.push(by("dev_me", 3, Op::TaskMark { id, d }));

    let state = State::replay(&log);
    let marked = state.tasks[&id].important(step).unwrap();

    assert_eq!((marked.at, marked.by.0.as_str()), (stamp(100), "dev_old"));
    assert_eq!(marked.via.as_deref(), Some("cli"));
}

#[test]
fn a_task_is_layered_by_a_version_twenty_write_and_not_by_nineteen() {
    let (log, id, _) = with_a_step();
    assert!(!State::replay(&log).tasks[&id].layered);

    let mut layered = log.clone();
    layered.push(layered_by_hand(by(
        "dev_me",
        5,
        Op::TaskDone { id, filled: false },
    )));

    assert!(State::replay(&layered).tasks[&id].layered);
}

#[test]
fn a_version_twenty_write_an_assistant_was_refused_does_not_layer_the_task() {
    let (mut log, id, step) = with_a_step();
    log.insert(0, agent_joined());
    log.push(by("dev_me", 4, Op::TaskDone { id, filled: false }));
    log.push(layered_by_hand(set_aside("dev_agent", 5, id, step, "Nope")));

    let state = State::replay(&log);

    assert!(!state.tasks[&id].layered, "a refused hand layered the task");
    assert!(state.tasks[&id].steps[0].dropped.is_none());
}

#[test]
fn an_assistant_cannot_set_aside_a_done_step_nor_reach_a_closed_task() {
    let id = TaskId::from_parts(6, 6);
    let step = Ulid::generate();
    let own = vec![
        agent_joined(),
        filed("dev_agent", id),
        planned("dev_agent", 2, id, step, "Write it"),
        ticked("dev_agent", 3, id, step),
        set_aside("dev_agent", 4, id, step, "Nope"),
    ];
    assert!(State::replay(&own).tasks[&id].steps[0].dropped.is_none());

    let theirs = vec![
        agent_joined(),
        filed("dev_me", id),
        planned("dev_me", 2, id, step, "Write it"),
        by("dev_me", 3, Op::TaskDone { id, filled: false }),
        set_aside("dev_agent", 4, id, step, "Nope"),
        noted(
            "dev_agent",
            5,
            id,
            pr(Ulid::generate(), "Fix", RecordStage::Open),
        ),
        by(
            "dev_agent",
            6,
            Op::TaskMark {
                id,
                d: Mark::new(step, true),
            },
        ),
    ];
    let state = State::replay(&theirs);
    let task = &state.tasks[&id];
    assert!(task.steps[0].dropped.is_none());
    assert!(task.records.is_empty());
    assert!(task.marks.is_empty());
}

#[test]
fn an_assistant_sets_aside_a_step_of_a_task_it_filed_and_notes_a_record_and_a_mark() {
    let id = TaskId::from_parts(6, 7);
    let (one, two) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        agent_joined(),
        filed("dev_agent", id),
        planned("dev_agent", 2, id, one, "Write it"),
        planned("dev_agent", 3, id, two, "Test it"),
        set_aside("dev_agent", 4, id, one, "Folded into the other"),
        noted(
            "dev_agent",
            5,
            id,
            pr(Ulid::generate(), "Fix", RecordStage::Open),
        ),
        by(
            "dev_agent",
            6,
            Op::TaskMark {
                id,
                d: Mark::new(two, true),
            },
        ),
    ];

    let task = &State::replay(&log).tasks[&id].clone();

    assert!(task.step(one).unwrap().dropped.is_some());
    assert_eq!(task.records.len(), 1);
    assert!(task.important(two).is_some());
}

#[test]
fn a_step_set_aside_leaves_the_count_and_is_counted_apart() {
    let id = TaskId::from_parts(7, 7);
    let steps: Vec<Ulid> = (0..4).map(|_| Ulid::generate()).collect();
    let mut log = vec![filed("dev_me", id)];
    for (n, step) in steps.iter().enumerate() {
        log.push(planned("dev_me", 2 + n as i64, id, *step, "Step"));
    }
    log.push(ticked("dev_me", 10, id, steps[0]));
    log.push(set_aside("dev_me", 11, id, steps[3], "Not needed"));

    let task = &State::replay(&log).tasks[&id];
    let count = task.step_count();

    assert_eq!(task.volume.steps, 3);
    assert_eq!(task.volume.steps_discarded, 1);
    assert_eq!((count.done, count.all, count.discarded), (1, 3, 1));
    assert_eq!(task.steps.len(), 4);
}

#[test]
fn setting_a_step_aside_never_lowers_the_weight_of_the_story() {
    let id = TaskId::from_parts(7, 8);
    let steps: Vec<Ulid> = (0..3).map(|_| Ulid::generate()).collect();
    let mut log = vec![filed("dev_me", id)];
    for (n, step) in steps.iter().enumerate() {
        log.push(planned("dev_me", 2 + n as i64, id, *step, "Step"));
    }
    let before = State::replay(&log).tasks[&id].volume.weight();
    log.push(set_aside("dev_me", 10, id, steps[0], "Not needed"));
    let after = State::replay(&log).tasks[&id].volume.weight();

    assert_eq!(before, after);
    assert!(after >= 1);
}

#[test]
fn a_step_reads_in_the_order_done_dropped_said_working_pending() {
    let mut task = Task::new(TaskId::from_parts(8, 8), "Ship it", "a0");
    let step = |f: fn(&mut Step)| {
        let mut one = Step {
            id: Ulid::generate(),
            text: "x".into(),
            ..Step::default()
        };
        f(&mut one);
        one
    };
    let dropped = Dropped {
        why: "no".into(),
        at: stamp(1),
        by: DeviceId("dev_a".into()),
        via: None,
    };
    let both = Step {
        done: true,
        dropped: Some(dropped.clone()),
        ..step(|_| {})
    };
    let aside_and_said = Step {
        said: true,
        dropped: Some(dropped),
        ..step(|_| {})
    };
    let said = step(|s| s.said = true);
    let paged = step(|s| s.paged = true);
    let plain = step(|_| {});

    assert_eq!(task.stage_of(&both), StepStage::Done);
    assert_eq!(task.stage_of(&aside_and_said), StepStage::Discarded);
    assert_eq!(task.stage_of(&said), StepStage::Said);
    assert_eq!(task.stage_of(&paged), StepStage::Doing);
    assert_eq!(task.stage_of(&plain), StepStage::Todo);

    task.status = crate::model::Status::Done;
    assert_eq!(task.stage_of(&said), StepStage::Todo);
}

#[test]
fn a_step_is_working_with_a_page_a_note_on_it_or_a_record_on_it() {
    let (mut log, id, step) = with_a_step();
    let stage = |log: &[Event]| {
        let task = State::replay(log).tasks[&id].clone();
        task.stage_of(task.step(step).unwrap())
    };
    assert_eq!(stage(&log), StepStage::Todo);

    let mut noted_on = log.clone();
    noted_on.push(by(
        "dev_me",
        3,
        Op::TaskLog {
            id,
            d: LogAdd::new(Ulid::generate(), "Started").on_step(Some(step)),
        },
    ));
    assert_eq!(stage(&noted_on), StepStage::Doing);

    let mut recorded_on = log.clone();
    let d = RecordAdd {
        step: Some(step),
        ..pr(Ulid::generate(), "Fix", RecordStage::Open)
    };
    recorded_on.push(noted("dev_me", 3, id, d));
    assert_eq!(stage(&recorded_on), StepStage::Doing);

    log.push(by(
        "dev_me",
        3,
        Op::TaskPaged {
            id,
            d: Paged {
                section: crate::paged::step_section(step),
                change: PageChange::Added,
            },
        },
    ));
    assert!(State::replay(&log).tasks[&id].steps[0].paged);
    assert_eq!(stage(&log), StepStage::Doing);
}

#[test]
fn an_important_note_on_a_step_does_not_start_it() {
    let (log, id, step) = with_a_step();
    let stage = |log: &[Event]| {
        let task = State::replay(log).tasks[&id].clone();
        task.stage_of(task.step(step).unwrap())
    };
    let on_step = |n: i64, note: Ulid| {
        by(
            "dev_me",
            n,
            Op::TaskLog {
                id,
                d: LogAdd::new(note, "About it").on_step(Some(step)),
            },
        )
    };

    let plain = Ulid::generate();
    let mut one = log.clone();
    one.push(on_step(3, plain));
    assert_eq!(stage(&one), StepStage::Doing);

    let important = Ulid::generate();
    let mut only = log.clone();
    only.push(on_step(3, important));
    only.push(mark_by(4, id, important, true));
    assert_eq!(stage(&only), StepStage::Todo);

    let mut both = only.clone();
    both.push(on_step(5, plain));
    assert_eq!(stage(&both), StepStage::Doing);

    // A note marked important afterwards stops counting; unmarking it brings it back.
    let mut later = log.clone();
    later.push(on_step(3, plain));
    later.push(mark_by(4, id, plain, true));
    assert_eq!(stage(&later), StepStage::Todo);
    later.push(mark_by(5, id, plain, false));
    assert_eq!(stage(&later), StepStage::Doing);

    // A record on the step still starts it, important note or not.
    let mut recorded = only.clone();
    let d = RecordAdd {
        step: Some(step),
        ..pr(Ulid::generate(), "Fix", RecordStage::Open)
    };
    recorded.push(noted("dev_me", 6, id, d));
    assert_eq!(stage(&recorded), StepStage::Doing);

    // So does a page.
    let mut paged = only;
    paged.push(by(
        "dev_me",
        6,
        Op::TaskPaged {
            id,
            d: Paged {
                section: crate::paged::step_section(step),
                change: PageChange::Added,
            },
        },
    ));
    assert_eq!(stage(&paged), StepStage::Doing);
}

#[test]
fn a_record_grows_the_task_and_taking_one_out_does_not() {
    let (log, id, _) = with_a_step();
    let record = Ulid::generate();
    let mut base = log.clone();
    base.push(noted("dev_me", 3, id, pr(record, "Fix", RecordStage::Open)));
    let grown = State::replay(&base).tasks[&id].volume.grew;

    let mut empty = vec![log[0].clone()];
    let gone = RecordAdd {
        gone: true,
        ..pr(record, "Fix", RecordStage::Open)
    };
    empty.push(noted("dev_me", 3, id, gone));

    assert!(grown > 0);
    assert_eq!(State::replay(&empty).tasks[&id].volume.grew, 0);
}

#[test]
fn a_step_dropping_or_coming_back_moves_the_steps() {
    let id = TaskId::from_parts(9, 9);
    let d = StepDrop::new(Ulid::generate(), "no");
    let back = StepRef { step: d.step };

    assert_eq!(
        crate::task_state::steps_moved(&Op::StepDrop { id, d }),
        Some(id)
    );
    assert_eq!(
        crate::task_state::steps_moved(&Op::StepUndrop { id, d: back }),
        Some(id)
    );
}

#[test]
fn the_date_a_step_was_set_aside_is_told() {
    let (mut log, id, step) = with_a_step();
    log.push(set_aside("dev_me", 7, id, step, "No longer"));
    let state = State::replay(&log);

    let told = crate::dated::dated(&log, &state.tasks[&id]);

    assert_eq!(told[0].dropped, Some(stamp(7)));
    assert_eq!(told[0].done, None);
}

#[test]
fn a_search_reads_what_a_record_and_a_drop_say() {
    let (mut log, id, step) = with_a_step();
    let d = RecordAdd {
        url: Some("https://forge.test/pull/42".into()),
        why: Some("flaky hydration".into()),
        ..pr(Ulid::generate(), "Rework tokenizer", RecordStage::Open)
    };
    log.push(noted("dev_me", 3, id, d));
    log.push(set_aside("dev_me", 4, id, step, "superseded by quokka"));
    let task = State::replay(&log).tasks[&id].clone();
    let terms = |word: &str| vec![word.to_string()];

    for word in ["tokenizer", "hydration", "pull/42", "quokka"] {
        assert!(
            crate::view::matches_query(&task, &terms(word)).is_some(),
            "{word} was not found"
        );
    }
    assert!(crate::view::matches_query(&task, &terms("zebra")).is_none());
    assert_eq!(
        crate::view::mentioned_where(&task, "hydration").map(|(kind, _)| kind),
        Some("record")
    );
    assert_eq!(
        crate::view::mentioned_where(&task, "quokka").map(|(kind, _)| kind),
        Some("step")
    );
}

#[test]
fn records_and_marks_survive_the_cache() {
    let (mut log, id, step) = with_a_step();
    log.push(noted(
        "dev_me",
        3,
        id,
        pr(Ulid::generate(), "Fix", RecordStage::Open),
    ));
    log.push(by(
        "dev_me",
        4,
        Op::TaskMark {
            id,
            d: Mark::new(step, true),
        },
    ));
    let state = State::replay(&log);
    let dir = tempfile::tempdir().unwrap();
    let mut cache = crate::cache::Cache::open(dir.path()).unwrap().unwrap();
    cache.store(&state, "fp").unwrap();

    let whole = cache.load("fp", true).unwrap();
    assert_eq!(whole.tasks[&id].records, state.tasks[&id].records);
    assert_eq!(whole.tasks[&id].marks, state.tasks[&id].marks);

    let light = cache.load("fp", false).unwrap();
    assert!(light.tasks[&id].records.is_empty());
    assert!(light.tasks[&id].marks.is_empty());
}

#[test]
fn an_assistant_cannot_take_a_record_out_but_the_person_can() {
    let id = TaskId::from_parts(6, 8);
    let record = Ulid::generate();
    let gone = RecordAdd {
        gone: true,
        ..pr(record, "Fix", RecordStage::Open)
    };
    let mut log = vec![
        agent_joined(),
        filed("dev_agent", id),
        noted("dev_agent", 2, id, pr(record, "Fix", RecordStage::Open)),
        noted("dev_agent", 3, id, gone.clone()),
    ];
    assert_eq!(State::replay(&log).tasks[&id].records.len(), 1);

    log.push(noted("dev_me", 4, id, gone));
    assert!(State::replay(&log).tasks[&id].records.is_empty());
}

#[test]
fn a_mark_lands_only_on_a_step_or_a_record_of_the_task() {
    let (mut log, id, step) = with_a_step();
    let stranger = Ulid::generate();
    let mark = |n, target, on| {
        by(
            "dev_me",
            n,
            Op::TaskMark {
                id,
                d: Mark::new(target, on),
            },
        )
    };
    log.push(mark(3, stranger, true));
    assert!(State::replay(&log).tasks[&id].marks.is_empty());

    log.push(mark(4, step, true));
    log.push(mark(5, stranger, false));
    assert!(State::replay(&log).tasks[&id].important(step).is_some());

    log.push(mark(6, step, false));
    assert!(State::replay(&log).tasks[&id].marks.is_empty());
}

fn note_by(n: i64, id: TaskId, note: Ulid, body: &str) -> Event {
    by(
        "dev_me",
        n,
        Op::TaskLog {
            id,
            d: LogAdd::new(note, body),
        },
    )
}

fn mark_by(n: i64, id: TaskId, target: Ulid, on: bool) -> Event {
    by(
        "dev_me",
        n,
        Op::TaskMark {
            id,
            d: Mark::new(target, on),
        },
    )
}

#[test]
fn a_note_of_the_journal_is_marked_and_unmarked_like_a_step() {
    let (mut log, id, _) = with_a_step();
    let note = Ulid::generate();
    log.push(note_by(3, id, note, "Decided: keep the cache"));
    log.push(mark_by(4, id, note, true));

    let state = State::replay(&log);
    let marked = state.tasks[&id].important(note).unwrap();
    assert_eq!((marked.at, marked.by.0.as_str()), (stamp(4), "dev_me"));

    log.push(mark_by(5, id, note, false));
    assert!(State::replay(&log).tasks[&id].marks.is_empty());
}

#[test]
fn a_mark_on_an_id_nothing_holds_nor_a_blank_note_is_ignored() {
    let (mut log, id, step) = with_a_step();
    let blank = Ulid::generate();
    log.push(note_by(3, id, blank, "  \n "));
    log.push(mark_by(4, id, blank, true));
    log.push(mark_by(5, id, Ulid::generate(), true));
    assert!(State::replay(&log).tasks[&id].marks.is_empty());

    let note = Ulid::generate();
    log.push(note_by(6, id, note, "Block: waiting on review"));
    log.push(mark_by(7, id, note, true));
    log.push(mark_by(8, id, step, true));
    let state = State::replay(&log);
    assert_eq!(state.tasks[&id].marks.len(), 2);
    assert!(state.tasks[&id].important(blank).is_none());
}

#[test]
fn a_mark_on_a_note_comes_back_from_the_cache() {
    let (mut log, id, _) = with_a_step();
    let note = Ulid::generate();
    log.push(note_by(3, id, note, "Decided"));
    log.push(mark_by(4, id, note, true));

    let state = State::replay(&log);
    let dir = tempfile::tempdir().unwrap();
    let mut cache = crate::cache::Cache::open(dir.path()).unwrap().unwrap();
    cache.store(&state, "fp").unwrap();

    let whole = cache.load("fp", true).unwrap();
    assert!(whole.tasks[&id].important(note).is_some());
}

#[test]
fn a_drops_reason_is_found_as_a_step_and_a_records_as_a_record() {
    let (mut log, id, step) = with_a_step();
    log.push(set_aside("dev_me", 3, id, step, "superseded by quokka"));
    log.push(noted(
        "dev_me",
        4,
        id,
        RecordAdd {
            why: Some("flaky hydration".into()),
            ..pr(Ulid::generate(), "Rework", RecordStage::Open)
        },
    ));
    let task = State::replay(&log).tasks[&id].clone();
    let kind = |word| crate::view::mentioned_where(&task, word).map(|(kind, _)| kind);

    assert_eq!(kind("quokka"), Some("step"));
    assert_eq!(kind("hydration"), Some("record"));
}

#[test]
fn setting_aside_a_step_already_set_aside_keeps_the_first_reason_and_hand() {
    let (mut log, id, step) = with_a_step();
    log.push(set_aside("dev_me", 3, id, step, "first reason"));
    log.push(set_aside("dev_other", 4, id, step, "second reason"));

    let state = State::replay(&log);
    let dropped = state.tasks[&id].steps[0].dropped.as_ref().unwrap();

    assert_eq!(dropped.why, "first reason");
    assert_eq!(dropped.by.0, "dev_me");
    assert_eq!(dropped.at, stamp(3));
}

#[test]
fn restaging_with_a_branch_and_commit_sets_them_and_without_keeps_the_old_ones() {
    let (mut log, id, _) = with_a_step();
    let record = Ulid::generate();
    log.push(noted(
        "dev_me",
        3,
        id,
        RecordAdd {
            branch: Some("old/branch".into()),
            commit: Some("old1".into()),
            ..pr(record, "Fix", RecordStage::Open)
        },
    ));
    let restage = |n, branch: Option<&str>, commit: Option<&str>| {
        by(
            "dev_me",
            n,
            Op::RecordStage {
                id,
                d: Restage {
                    record,
                    stage: RecordStage::Failed,
                    why: None,
                    branch: branch.map(Into::into),
                    commit: commit.map(Into::into),
                },
            },
        )
    };
    log.push(restage(4, None, None));
    let one = State::replay(&log).tasks[&id].records[0].clone();
    assert_eq!(one.branch.as_deref(), Some("old/branch"));
    assert_eq!(one.commit.as_deref(), Some("old1"));

    log.push(restage(5, Some("new/branch"), Some("new2")));
    let one = State::replay(&log).tasks[&id].records[0].clone();
    assert_eq!(one.branch.as_deref(), Some("new/branch"));
    assert_eq!(one.commit.as_deref(), Some("new2"));

    log.push(restage(6, None, Some("new3")));
    let one = State::replay(&log).tasks[&id].records[0].clone();
    assert_eq!(one.branch.as_deref(), Some("new/branch"));
    assert_eq!(one.commit.as_deref(), Some("new3"));
}

fn restaged(who: &str, n: i64, id: TaskId, d: Restage) -> Event {
    by(who, n, Op::RecordStage { id, d })
}

fn moved_to(record: Ulid, stage: RecordStage) -> Restage {
    Restage {
        record,
        stage,
        why: None,
        branch: None,
        commit: None,
    }
}

fn page_of(id: TaskId, n: i64, section: String) -> Event {
    by(
        "dev_agent",
        n,
        Op::TaskPaged {
            id,
            d: Paged {
                section,
                change: PageChange::Written,
            },
        },
    )
}

struct Closed {
    log: Vec<Event>,
    id: TaskId,
    step: Ulid,
    record: Ulid,
}

fn closed_task(close: Op, by_agent: bool) -> Closed {
    let id = TaskId::from_parts(11, 11);
    let (step, record) = (Ulid::generate(), Ulid::generate());
    let owner = if by_agent { "dev_agent" } else { "dev_me" };
    let mut log = vec![
        agent_joined(),
        filed(owner, id),
        planned(owner, 2, id, step, "Write it"),
        noted(owner, 3, id, pr(record, "Fix", RecordStage::Open)),
    ];
    log.push(by("dev_me", 4, close));
    Closed {
        log,
        id,
        step,
        record,
    }
}

fn done(id: TaskId) -> Op {
    Op::TaskDone { id, filled: false }
}

fn told(log: &[Event], id: TaskId) -> usize {
    crate::story::story(log, id).pages.len()
}

fn after(closed: &Closed, event: Event) -> (State, bool) {
    let mut log = closed.log.clone();
    let before = told(&log, closed.id);
    log.push(event);
    (State::replay(&log), told(&log, closed.id) > before)
}

#[test]
fn an_agent_moves_an_open_pull_request_of_a_closed_task_to_merged_and_it_stays_closed() {
    let id = TaskId::from_parts(11, 11);
    let closed = closed_task(done(id), false);

    let (state, told_it) = after(
        &closed,
        restaged(
            "dev_agent",
            5,
            id,
            moved_to(closed.record, RecordStage::Merged),
        ),
    );

    let task = &state.tasks[&id];
    assert_eq!(task.records[0].stage, RecordStage::Merged);
    assert!(!task.is_open());
    assert!(told_it);
}

#[test]
fn a_task_the_person_said_was_not_to_be_done_still_hears_how_a_pull_request_ended() {
    let id = TaskId::from_parts(11, 11);
    let closed = closed_task(Op::TaskDrop { id }, false);

    let (state, told_it) = after(
        &closed,
        restaged(
            "dev_agent",
            5,
            id,
            moved_to(closed.record, RecordStage::Discarded),
        ),
    );

    assert_eq!(
        state.tasks[&id].records[0].stage,
        RecordStage::Discarded,
        "a dropped task refused the restage"
    );
    assert!(told_it);
}

#[test]
fn a_hidden_closed_task_hears_nothing_from_an_agent() {
    let id = TaskId::from_parts(11, 11);
    let mut closed = closed_task(done(id), false);
    closed.log.push(by("dev_me", 5, Op::TaskHide { id }));
    let step = closed.step;

    let cases = [
        restaged(
            "dev_agent",
            6,
            id,
            moved_to(closed.record, RecordStage::Merged),
        ),
        noted(
            "dev_agent",
            6,
            id,
            pr(Ulid::generate(), "New", RecordStage::Open),
        ),
        set_aside("dev_agent", 6, id, step, "No"),
    ];
    for event in cases {
        let (state, told_it) = after(&closed, event);
        let task = &state.tasks[&id];
        assert_eq!(task.records.len(), 1);
        assert_eq!(task.records[0].stage, RecordStage::Open);
        assert!(task.steps[0].dropped.is_none());
        assert!(!told_it, "the trail told what the state refused");
    }
}

#[test]
fn a_closed_task_takes_no_other_word_on_its_records_from_an_agent() {
    let id = TaskId::from_parts(11, 11);
    let closed = closed_task(done(id), false);
    let record = closed.record;
    let with_branch = Restage {
        branch: Some("feat/x".into()),
        ..moved_to(record, RecordStage::Merged)
    };
    let with_commit = Restage {
        commit: Some("a".repeat(40)),
        ..moved_to(record, RecordStage::Merged)
    };
    let cases = [
        noted(
            "dev_agent",
            5,
            id,
            pr(Ulid::generate(), "New", RecordStage::Open),
        ),
        noted(
            "dev_agent",
            5,
            id,
            pr(record, "Rewritten", RecordStage::Merged),
        ),
        restaged("dev_agent", 5, id, moved_to(record, RecordStage::Open)),
        restaged("dev_agent", 5, id, with_branch),
        restaged("dev_agent", 5, id, with_commit),
    ];
    for event in cases {
        let (state, told_it) = after(&closed, event);
        let task = &state.tasks[&id];
        assert_eq!(task.records.len(), 1);
        assert_eq!(task.records[0].stage, RecordStage::Open);
        assert_eq!(task.records[0].title, "Fix");
        assert_eq!(task.records[0].branch, None);
        assert!(!told_it, "the trail told what the state refused");
    }
}

#[test]
fn a_closed_task_does_not_hear_again_of_a_record_that_already_ended() {
    let id = TaskId::from_parts(11, 11);
    let mut closed = closed_task(done(id), false);
    closed.log.push(restaged(
        "dev_agent",
        5,
        id,
        moved_to(closed.record, RecordStage::Merged),
    ));

    let (state, told_it) = after(
        &closed,
        restaged(
            "dev_agent",
            6,
            id,
            moved_to(closed.record, RecordStage::Discarded),
        ),
    );

    assert_eq!(state.tasks[&id].records[0].stage, RecordStage::Merged);
    assert!(!told_it);
}

#[test]
fn a_closed_task_takes_no_step_drop_undrop_mark_nor_step_page_from_an_agent() {
    let id = TaskId::from_parts(11, 11);
    let closed = closed_task(done(id), false);
    let step = closed.step;
    let mark = by(
        "dev_agent",
        5,
        Op::TaskMark {
            id,
            d: Mark::new(step, true),
        },
    );
    let undrop = by(
        "dev_agent",
        5,
        Op::StepUndrop {
            id,
            d: StepRef { step },
        },
    );

    let (state, told_it) = after(&closed, set_aside("dev_agent", 5, id, step, "No"));
    assert!(state.tasks[&id].steps[0].dropped.is_none());
    assert!(!told_it);

    let (state, told_it) = after(&closed, mark);
    assert!(state.tasks[&id].marks.is_empty());
    assert!(!told_it);

    let mut dropped = closed.log.clone();
    dropped.insert(4, set_aside("dev_me", 4, id, step, "Mine"));
    let with_drop = Closed {
        log: dropped,
        id,
        step,
        record: closed.record,
    };
    let (state, told_it) = after(&with_drop, undrop);
    assert!(state.tasks[&id].steps[0].dropped.is_some());
    assert!(!told_it);

    let (state, told_it) = after(&closed, page_of(id, 5, crate::paged::step_section(step)));
    assert!(!state.tasks[&id].steps[0].paged);
    assert!(!told_it);
}

#[test]
fn a_task_the_agents_filed_and_a_person_closed_keeps_its_page_rule_but_shuts_the_new_doors() {
    let id = TaskId::from_parts(11, 11);
    let closed = closed_task(done(id), true);
    let step = closed.step;

    let (state, told_it) = after(
        &closed,
        noted(
            "dev_agent",
            5,
            id,
            pr(Ulid::generate(), "New", RecordStage::Open),
        ),
    );
    assert_eq!(state.tasks[&id].records.len(), 1);
    assert!(!told_it, "replay took a new record on a closed task");

    let (state, told_it) = after(&closed, set_aside("dev_agent", 5, id, step, "No"));
    assert!(state.tasks[&id].steps[0].dropped.is_none());
    assert!(!told_it);

    let (state, told_it) = after(&closed, page_of(id, 5, crate::paged::step_section(step)));
    assert!(!state.tasks[&id].steps[0].paged);
    assert!(!told_it);

    let (_, told_it) = after(&closed, page_of(id, 5, "Notes".into()));
    assert!(told_it, "a page that is not a step's lost its old rule");

    let (state, told_it) = after(
        &closed,
        restaged(
            "dev_agent",
            5,
            id,
            moved_to(closed.record, RecordStage::Fixed),
        ),
    );
    assert_eq!(state.tasks[&id].records[0].stage, RecordStage::Fixed);
    assert!(told_it);
}

#[test]
fn on_an_open_task_an_agent_still_does_all_of_it() {
    let id = TaskId::from_parts(11, 11);
    let mut open = closed_task(done(id), false);
    open.log.pop();
    open.log.push(by(
        "dev_me",
        4,
        Op::TaskUpdate {
            id,
            d: crate::event::TaskPatch::default(),
        },
    ));
    let step = open.step;
    let fresh = Ulid::generate();

    let (state, told_it) = after(
        &open,
        noted("dev_agent", 5, id, pr(fresh, "New", RecordStage::Open)),
    );
    assert_eq!(state.tasks[&id].records.len(), 2);
    assert!(told_it);

    let (state, told_it) = after(
        &open,
        restaged(
            "dev_agent",
            5,
            id,
            moved_to(open.record, RecordStage::Merged),
        ),
    );
    assert_eq!(state.tasks[&id].records[0].stage, RecordStage::Merged);
    assert!(told_it);

    let (state, told_it) = after(&open, set_aside("dev_agent", 5, id, step, "No"));
    assert!(state.tasks[&id].steps[0].dropped.is_some());
    assert!(told_it);

    let (state, told_it) = after(
        &open,
        by(
            "dev_agent",
            5,
            Op::TaskMark {
                id,
                d: Mark::new(step, true),
            },
        ),
    );
    assert!(state.tasks[&id].important(step).is_some());
    assert!(told_it);

    let (state, told_it) = after(&open, page_of(id, 5, crate::paged::step_section(step)));
    assert!(state.tasks[&id].steps[0].paged);
    assert!(told_it);
}

fn filed_titled(who: &str, n: i64, id: TaskId, part_of: Option<TaskId>) -> Event {
    let mut d = TaskAdd::new("Task", "a0");
    d.part_of = part_of;
    by(who, n, Op::TaskAdd { id, d })
}

fn hung(who: &str, n: i64, id: TaskId, part_of: Option<TaskId>) -> Event {
    by(
        who,
        n,
        Op::TaskMove {
            id,
            d: crate::event::TaskMove {
                part_of: Some(part_of),
                ..Default::default()
            },
        },
    )
}

#[test]
fn a_part_added_at_version_twenty_layers_its_whole() {
    let whole = TaskId::from_parts(1, 1);
    let part = TaskId::from_parts(2, 2);
    let mut log = vec![filed_titled("dev_me", 1, whole, None)];
    assert!(!State::replay(&log).tasks[&whole].read_in_layers());

    log.push(layered_by_hand(filed_titled(
        "dev_me",
        2,
        part,
        Some(whole),
    )));
    let state = State::replay(&log);

    assert_eq!(state.tasks[&part].part_of, Some(whole));
    assert!(state.tasks[&whole].read_in_layers());
}

#[test]
fn a_task_hung_on_a_whole_at_version_twenty_layers_it() {
    let whole = TaskId::from_parts(1, 1);
    let part = TaskId::from_parts(2, 2);
    let mut log = vec![
        filed_titled("dev_me", 1, whole, None),
        filed_titled("dev_me", 2, part, None),
    ];
    log.push(layered_by_hand(hung("dev_me", 3, part, Some(whole))));
    let state = State::replay(&log);

    assert_eq!(state.tasks[&part].part_of, Some(whole));
    assert!(state.tasks[&whole].read_in_layers());
}

#[test]
fn a_part_added_before_version_twenty_does_not_layer_its_whole() {
    let whole = TaskId::from_parts(1, 1);
    let part = TaskId::from_parts(2, 2);
    let state = State::replay(&[
        filed_titled("dev_me", 1, whole, None),
        filed_titled("dev_me", 2, part, Some(whole)),
        hung("dev_me", 3, part, None),
        hung("dev_me", 4, part, Some(whole)),
    ]);

    assert_eq!(state.tasks[&part].part_of, Some(whole));
    assert!(!state.tasks[&whole].read_in_layers());
}

#[test]
fn letting_go_of_a_part_does_not_layer_the_former_whole() {
    let whole = TaskId::from_parts(1, 1);
    let part = TaskId::from_parts(2, 2);
    let state = State::replay(&[
        filed_titled("dev_me", 1, whole, None),
        filed_titled("dev_me", 2, part, Some(whole)),
        layered_by_hand(hung("dev_me", 3, part, None)),
    ]);

    assert_eq!(state.tasks[&part].part_of, None);
    assert!(state.tasks[&part].read_in_layers());
    assert!(!state.tasks[&whole].read_in_layers());
}

#[test]
fn a_part_refused_by_its_whole_does_not_layer_it() {
    let top = TaskId::from_parts(1, 1);
    let middle = TaskId::from_parts(2, 2);
    let part = TaskId::from_parts(3, 3);
    let state = State::replay(&[
        filed_titled("dev_me", 1, top, None),
        filed_titled("dev_me", 2, middle, Some(top)),
        layered_by_hand(filed_titled("dev_me", 3, part, Some(middle))),
    ]);

    assert_eq!(state.tasks[&part].part_of, None);
    assert!(!state.tasks[&middle].read_in_layers());

    let moved = State::replay(&[
        filed_titled("dev_me", 1, top, None),
        filed_titled("dev_me", 2, middle, Some(top)),
        filed_titled("dev_me", 3, part, None),
        layered_by_hand(hung("dev_me", 4, part, Some(middle))),
    ]);
    assert_eq!(moved.tasks[&part].part_of, None);
    assert!(!moved.tasks[&middle].read_in_layers());
}
