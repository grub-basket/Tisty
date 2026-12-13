use super::*;
use crate::event::{
    LogAdd, Mark, PageChange, Paged, RecordAdd, Restage, StepAdd, StepRef, TaskAdd,
};
use ulid::Ulid;

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(crate::door::ANY_TASK_FROM.as_second() + seconds).unwrap()
}

fn event(seconds: i64, op: Op) -> Event {
    Event::new(DeviceId("dev_here".into()), at(seconds), op)
}

fn born(id: TaskId, title: &str) -> Event {
    event(
        0,
        Op::TaskAdd {
            id,
            d: TaskAdd::new(title, "a0"),
        },
    )
}

fn step_added(seconds: i64, id: TaskId, step: StepId, text: &str) -> Event {
    event(
        seconds,
        Op::StepAdd {
            id,
            d: StepAdd {
                step,
                text: text.into(),
                order: format!("a{seconds}"),
            },
        },
    )
}

fn step_op(seconds: i64, step: StepId, make: fn(TaskId, StepRef) -> Op, id: TaskId) -> Event {
    event(seconds, make(id, StepRef { step }))
}

fn ticked(seconds: i64, id: TaskId, step: StepId) -> Event {
    step_op(seconds, step, |id, d| Op::StepDone { id, d }, id)
}

fn unticked(seconds: i64, id: TaskId, step: StepId) -> Event {
    step_op(seconds, step, |id, d| Op::StepUndone { id, d }, id)
}

fn said(seconds: i64, id: TaskId, step: StepId) -> Event {
    step_op(seconds, step, |id, d| Op::StepSaid { id, d }, id)
}

fn dropped(seconds: i64, id: TaskId, step: StepId, why: &str) -> Event {
    event(
        seconds,
        Op::StepDrop {
            id,
            d: crate::event::StepDrop::new(step, why),
        },
    )
}

fn undropped(seconds: i64, id: TaskId, step: StepId) -> Event {
    step_op(seconds, step, |id, d| Op::StepUndrop { id, d }, id)
}

fn page_written(seconds: i64, id: TaskId, step: StepId) -> Event {
    event(
        seconds,
        Op::TaskPaged {
            id,
            d: Paged {
                section: crate::paged::step_section(step),
                change: PageChange::Written,
            },
        },
    )
}

fn noted(seconds: i64, id: TaskId, step: Option<StepId>, body: &str) -> Event {
    event(
        seconds,
        Op::TaskLog {
            id,
            d: LogAdd {
                step,
                ..LogAdd::new(Ulid::generate(), body)
            },
        },
    )
}

fn pr(record: Ulid, title: &str, stage: RecordStage) -> RecordAdd {
    RecordAdd::new(record, RecordKind::Pr, title, stage)
}

fn recorded(seconds: i64, id: TaskId, d: RecordAdd) -> Event {
    event(seconds, Op::TaskRecord { id, d })
}

fn restaged(seconds: i64, id: TaskId, record: Ulid, stage: RecordStage, why: &str) -> Event {
    event(
        seconds,
        Op::RecordStage {
            id,
            d: Restage {
                record,
                stage,
                why: Some(why.into()),
                branch: None,
                commit: None,
            },
        },
    )
}

fn chapters(story: &Story) -> Vec<&Chapter> {
    story.pages.iter().map(|page| &page.chapter).collect()
}

fn last(story: &Story) -> &Page {
    story.pages.last().unwrap()
}

#[test]
fn a_step_page_reads_as_the_steps_title_and_starts_it() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        page_written(2, id, step),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::StepWritten {
            text: "write it".into()
        }
    );
    assert_eq!(last(&told).step, Some(step));
    assert_eq!(last(&told).stage, Some(StepStage::Doing));
}

#[test]
fn writing_a_step_page_again_within_the_hour_folds_and_no_section_leaks() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        page_written(2, id, step),
        page_written(2 + 20 * 60, id, step),
    ];

    let told = story(&log, id);

    let written = told
        .pages
        .iter()
        .filter(|one| matches!(one.chapter, Chapter::StepWritten { .. }))
        .count();
    assert_eq!(written, 1, "{:?}", chapters(&told));
    assert!(told.pages.iter().all(|one| !matches!(
        &one.chapter,
        Chapter::SectionWritten { section } if section.starts_with("step:")
    )));
}

#[test]
fn a_step_page_on_another_step_does_not_fold() {
    let (id, one, two) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, one, "write it"),
        step_added(2, id, two, "test it"),
        page_written(3, id, one),
        page_written(4, id, two),
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told)[3..],
        [
            &Chapter::StepWritten {
                text: "write it".into()
            },
            &Chapter::StepWritten {
                text: "test it".into()
            }
        ]
    );
}

#[test]
fn the_stage_a_page_moved_its_step_to_is_told_on_the_page() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        said(2, id, step),
        ticked(3, id, step),
        unticked(4, id, step),
        dropped(5, id, step, "not needed"),
        undropped(6, id, step),
    ];

    let told = story(&log, id);
    let stages: Vec<_> = told.pages.iter().map(|one| one.stage).collect();

    assert_eq!(
        stages,
        [
            None,
            None,
            Some(StepStage::Said),
            Some(StepStage::Done),
            Some(StepStage::Todo),
            Some(StepStage::Discarded),
            Some(StepStage::Todo),
        ]
    );
    assert_eq!(
        told.pages[2].chapter,
        Chapter::Said {
            text: "write it".into()
        }
    );
    assert_eq!(
        told.pages[5].chapter,
        Chapter::StepDropped {
            text: "write it".into(),
            why: "not needed".into()
        }
    );
}

#[test]
fn a_first_note_on_a_pending_step_starts_it_and_a_second_does_not() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        noted(2, id, Some(step), "first words"),
        noted(3, id, Some(step), "more words"),
    ];

    let told = story(&log, id);

    assert!(matches!(told.pages[2].chapter, Chapter::Wrote { .. }));
    assert_eq!(told.pages[2].stage, Some(StepStage::Doing));
    assert_eq!(told.pages[2].step, Some(step));
    assert_eq!(told.pages[3].stage, None);
}

#[test]
fn a_page_carries_the_via_the_author_and_the_time_of_its_event() {
    let id = Ulid::generate();
    let mut word = noted(5, id, None, "hello");
    word.via = Some("claude-code".into());
    word.device = DeviceId("dev_other".into());

    let told = story(&[born(id, "ship it"), word], id);

    assert_eq!(told.pages[0].via, None);
    assert_eq!(last(&told).via.as_deref(), Some("claude-code"));
    assert_eq!(last(&told).by, DeviceId("dev_other".into()));
    assert_eq!(last(&told).at, at(5));
}

#[test]
fn a_record_is_told_with_what_it_carries_and_where_it_belongs() {
    let (id, step, record) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let full = RecordAdd {
        step: Some(step),
        url: Some("https://x.test/1".into()),
        why: Some("it fixes it".into()),
        branch: Some("fix/it".into()),
        commit: Some("abc123".into()),
        ..pr(record, "Fix", RecordStage::Open)
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        recorded(2, id, full),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::Recorded {
            kind: RecordKind::Pr,
            title: "Fix".into(),
            stage: RecordStage::Open,
            url: Some("https://x.test/1".into()),
            why: Some("it fixes it".into()),
            branch: Some("fix/it".into()),
            commit: Some("abc123".into()),
        }
    );
    assert_eq!(last(&told).step, Some(step));
    assert_eq!(last(&told).record, Some(record));
}

#[test]
fn a_record_told_again_is_a_chapter_only_for_what_it_changed() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let first = RecordAdd {
        why: Some("it fixes it".into()),
        branch: Some("fix/it".into()),
        ..pr(record, "Fix", RecordStage::Open)
    };
    let log = vec![
        born(id, "ship it"),
        recorded(1, id, first.clone()),
        recorded(2, id, first.clone()),
        recorded(
            3,
            id,
            RecordAdd {
                commit: Some("abc123".into()),
                ..first.clone()
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(told.pages.len(), 3, "{:?}", chapters(&told));
    assert_eq!(
        last(&told).chapter,
        Chapter::Restaged {
            kind: RecordKind::Pr,
            title: "Fix".into(),
            stage: RecordStage::Open,
            changes: vec![RecordChange::Commit {
                from: None,
                to: Some("abc123".into()),
            }],
        }
    );
    assert_eq!(last(&told).record, Some(record));
}

#[test]
fn a_restage_with_a_why_tells_that_why() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        recorded(1, id, pr(record, "Fix", RecordStage::Open)),
        restaged(2, id, record, RecordStage::Failed, "ci is red"),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::Restaged {
            kind: RecordKind::Pr,
            title: "Fix".into(),
            stage: RecordStage::Failed,
            changes: vec![
                RecordChange::Stage {
                    from: RecordStage::Open,
                    to: RecordStage::Failed,
                },
                RecordChange::Why {
                    from: None,
                    to: Some("ci is red".into()),
                },
            ],
        }
    );
    assert_eq!(last(&told).record, Some(record));
}

#[test]
fn a_record_told_again_keeps_every_field_it_changed_a_cleared_why_too() {
    let (id, record, one, two) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let first = RecordAdd {
        step: Some(one),
        url: Some("https://x.test/1".into()),
        why: Some("it fixes it".into()),
        ..pr(record, "Fix", RecordStage::Open)
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, one, "write it"),
        step_added(2, id, two, "ship it"),
        recorded(3, id, first.clone()),
        recorded(
            4,
            id,
            RecordAdd {
                step: Some(two),
                title: "Fix it".into(),
                url: Some("https://x.test/2".into()),
                why: None,
                ..first
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::Restaged {
            kind: RecordKind::Pr,
            title: "Fix it".into(),
            stage: RecordStage::Open,
            changes: vec![
                RecordChange::Title {
                    from: "Fix".into(),
                    to: "Fix it".into(),
                },
                RecordChange::Step {
                    from: Some(one),
                    to: Some(two),
                },
                RecordChange::Url {
                    from: Some("https://x.test/1".into()),
                    to: Some("https://x.test/2".into()),
                },
                RecordChange::Why {
                    from: Some("it fixes it".into()),
                    to: None,
                },
            ],
        }
    );
    assert_eq!(last(&told).step, Some(two));
}

#[test]
fn a_mark_on_a_record_is_told_by_its_title() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        recorded(1, id, pr(record, "Fix", RecordStage::Open)),
        event(
            2,
            Op::TaskMark {
                id,
                d: Mark::new(record, true),
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::Marked {
            text: "Fix".into(),
            on: true
        }
    );
    assert_eq!(last(&told).record, Some(record));
}

#[test]
fn a_mark_on_a_note_is_told_by_its_first_line_and_belongs_to_the_notes_step() {
    let (id, step, note) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let mark = |seconds, on| {
        event(
            seconds,
            Op::TaskMark {
                id,
                d: Mark::new(note, on),
            },
        )
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        event(
            2,
            Op::TaskLog {
                id,
                d: LogAdd {
                    step: Some(step),
                    ..LogAdd::new(note, "\n  Decided: keep the cache\nbecause it is cheap")
                },
            },
        ),
        mark(3, true),
        mark(4, false),
    ];

    let told = story(&log, id);

    let marks: Vec<&Page> = told
        .pages
        .iter()
        .filter(|page| matches!(page.chapter, Chapter::Marked { .. }))
        .collect();
    assert_eq!(marks.len(), 2, "{:?}", told.pages);
    assert_eq!(
        marks[0].chapter,
        Chapter::Marked {
            text: "Decided: keep the cache".into(),
            on: true
        }
    );
    assert_eq!(
        marks[1].chapter,
        Chapter::Marked {
            text: "Decided: keep the cache".into(),
            on: false
        }
    );
    assert_eq!(marks[0].step, Some(step));
    assert_eq!(marks[0].record, None);
}

#[test]
fn one_steps_trail_holds_only_its_pages_and_the_task_keeps_the_rest() {
    let (id, one, two, record) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, one, "write it"),
        step_added(2, id, two, "test it"),
        noted(3, id, Some(one), "on the first"),
        noted(4, id, None, "on the task"),
        recorded(
            5,
            id,
            RecordAdd {
                step: Some(two),
                ..pr(record, "Fix", RecordStage::Open)
            },
        ),
        event(
            6,
            Op::TaskUpdate {
                id,
                d: crate::event::TaskPatch {
                    title: Some("ship it now".into()),
                    ..Default::default()
                },
            },
        ),
    ];

    let told = story(&log, id);

    let on_one: Vec<_> = told.on(Some(one)).map(|page| &page.chapter).collect();
    assert_eq!(on_one.len(), 2, "{on_one:?}");
    assert!(matches!(on_one[1], Chapter::Wrote { .. }));
    let on_two: Vec<_> = told.on(Some(two)).map(|page| &page.chapter).collect();
    assert_eq!(on_two.len(), 2, "{on_two:?}");
    assert!(matches!(on_two[1], Chapter::Recorded { .. }));
    let whole: Vec<_> = told.on(None).map(|page| &page.chapter).collect();
    assert_eq!(whole.len(), 3, "{whole:?}");
    assert!(matches!(whole[0], Chapter::Born { .. }));
    assert!(matches!(whole[1], Chapter::Wrote { .. }));
    assert!(matches!(whole[2], Chapter::Retitled { .. }));
}

#[test]
fn a_step_page_an_assistant_wrote_on_a_task_closed_to_it_is_no_chapter() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let agent = DeviceId("dev_agent".into());
    let mut joined = event(
        1,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent.clone();
    let mut refused = [
        said(7, id, step),
        dropped(8, id, step, "closed to it"),
        page_written(9, id, step),
    ];
    for one in &mut refused {
        one.device = agent.clone();
    }
    let mut log = vec![
        joined,
        born(id, "ship it"),
        step_added(2, id, step, "write it"),
        event(5, Op::TaskDone { id, filled: false }),
    ];
    log.extend(refused);

    let told = story(&log, id);

    assert_eq!(told.pages.len(), 3, "{:?}", chapters(&told));
}

#[test]
fn a_record_moved_to_another_step_tells_its_move_on_the_step_it_lands_on() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let (one, two) = (Ulid::generate(), Ulid::generate());
    let first = RecordAdd {
        step: Some(one),
        ..pr(record, "Fix", RecordStage::Open)
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, one, "write it"),
        step_added(2, id, two, "test it"),
        recorded(3, id, first.clone()),
        recorded(
            4,
            id,
            RecordAdd {
                step: Some(two),
                ..first
            },
        ),
        restaged(5, id, record, RecordStage::Failed, "ci is red"),
    ];

    let told = story(&log, id);

    let on = |step| {
        told.on(Some(step))
            .filter(|page| page.record == Some(record))
            .map(|page| &page.chapter)
            .collect::<Vec<_>>()
    };
    // The move names the step it lands on, and every later word on the record follows it there.
    let moved = on(two);
    assert_eq!(moved.len(), 2, "{moved:?}");
    assert!(matches!(
        moved[0],
        Chapter::Restaged { changes, .. }
            if changes.contains(&RecordChange::Step { from: Some(one), to: Some(two) })
    ));
    assert!(matches!(
        moved[1],
        Chapter::Restaged {
            stage: RecordStage::Failed,
            ..
        }
    ));
    let left = on(one);
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(matches!(left[0], Chapter::Recorded { .. }));
}

fn late(seconds: i64) -> Timestamp {
    Timestamp::from_second(crate::door::AGENTS_WIDER_FROM.as_second() + seconds).unwrap()
}

fn by(who: &DeviceId, seconds: i64, op: Op) -> Event {
    Event::new(who.clone(), late(seconds), op)
}

fn an_agent(name: &str) -> (DeviceId, Event) {
    let who = DeviceId(name.into());
    let joined = by(
        &who,
        1,
        Op::DeviceJoin {
            d: who.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    (who, joined)
}

fn word(who: &DeviceId, seconds: i64, id: TaskId, drop: bool) -> Event {
    by(
        who,
        seconds,
        Op::TaskResolve {
            id,
            d: crate::event::Resolve::new(Ulid::generate())
                .as_word(true)
                .dropping(drop),
        },
    )
}

fn born_late(id: TaskId) -> Event {
    by(
        &DeviceId("dev_here".into()),
        0,
        Op::TaskAdd {
            id,
            d: TaskAdd::new("ship it", "a0"),
        },
    )
}

fn corrections(told: &Story) -> Vec<Correction> {
    told.corrections().collect()
}

#[test]
fn an_agents_word_that_it_is_done_or_not_to_be_done_is_a_chapter_with_its_author() {
    let (agent, joined) = an_agent("dev_agent");
    let (id, other) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        joined.clone(),
        born_late(id),
        word(&agent, 10, id, false),
        born_late(other),
        word(&agent, 11, other, true),
    ];

    let done = story(&log, id);
    assert_eq!(
        chapters(&done).last().copied(),
        Some(&Chapter::SaidDone),
        "{:?}",
        chapters(&done)
    );
    assert_eq!(last(&done).by, agent);
    assert!(!last(&done).undoing);

    let not_doing = story(&log, other);
    assert_eq!(last(&not_doing).chapter, Chapter::SaidNotDoing);
    assert_eq!(last(&not_doing).by, agent);
}

#[test]
fn a_word_the_core_refuses_leaves_no_chapter_and_the_next_valid_one_does() {
    let (first, joined_first) = an_agent("dev_first");
    let (second, joined_second) = an_agent("dev_second");
    let id = Ulid::generate();
    let log = vec![
        joined_first,
        joined_second,
        born_late(id),
        word(&first, 10, id, false),
        // Two agents speaking: the second never turns the first's word into its own.
        word(&second, 11, id, true),
    ];
    let told = story(&log, id);
    assert_eq!(
        chapters(&told)
            .iter()
            .filter(|c| matches!(c, Chapter::SaidDone | Chapter::SaidNotDoing))
            .count(),
        1,
        "{:?}",
        chapters(&told)
    );
    assert_eq!(last(&told).chapter, Chapter::SaidDone);

    // A said-done on a task the agent has no hand in (no `word`) is refused as well.
    let mut closed_to_it = log.clone();
    closed_to_it.push(by(&first, 12, Op::TaskUnresolve { id }));
    closed_to_it.push(by(
        &second,
        13,
        Op::TaskResolve {
            id,
            d: crate::event::Resolve::new(Ulid::generate()),
        },
    ));
    let refused = story(&closed_to_it, id);
    assert_eq!(
        chapters(&refused).last().copied(),
        Some(&Chapter::Withdrew { drop: false }),
        "{:?}",
        chapters(&refused)
    );

    closed_to_it.push(word(&second, 14, id, true));
    let valid = story(&closed_to_it, id);
    assert_eq!(last(&valid).chapter, Chapter::SaidNotDoing);
    assert_eq!(last(&valid).by, second);
}

#[test]
fn taking_the_word_back_is_a_chapter_that_counts_as_a_correction() {
    let (agent, joined) = an_agent("dev_agent");
    let (id, other) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        joined,
        born_late(id),
        word(&agent, 10, id, false),
        by(&agent, 11, Op::TaskUnresolve { id }),
        born_late(other),
        word(&agent, 12, other, true),
        by(&agent, 13, Op::TaskUnresolve { id: other }),
    ];

    let told = story(&log, id);
    assert_eq!(last(&told).chapter, Chapter::Withdrew { drop: false });
    assert_eq!(last(&told).by, agent);
    assert_eq!(corrections(&told), vec![Correction::Withdrawn]);

    let not_doing = story(&log, other);
    assert_eq!(last(&not_doing).chapter, Chapter::Withdrew { drop: true });
    assert_eq!(corrections(&not_doing), vec![Correction::Withdrawn]);
}

#[test]
fn taking_back_a_word_that_was_never_said_leaves_nothing() {
    let (agent, joined) = an_agent("dev_agent");
    let id = Ulid::generate();
    let log = vec![
        joined,
        born_late(id),
        by(&agent, 10, Op::TaskUnresolve { id }),
        by(&DeviceId("dev_here".into()), 11, Op::TaskUnresolve { id }),
    ];

    let told = story(&log, id);

    assert_eq!(told.pages.len(), 1, "{:?}", chapters(&told));
    assert!(corrections(&told).is_empty());
}

#[test]
fn reopening_a_task_with_a_word_tells_only_that_it_was_reopened_and_so_does_undoing_it() {
    let (agent, joined) = an_agent("dev_agent");
    let me = DeviceId("dev_here".into());
    let (id, closing, undoing) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let mut reopen = by(&me, 30, Op::TaskReopen { id });
    let mut unmark = by(&me, 30, Op::TaskUnresolve { id });
    reopen.batch = Some(closing);
    unmark.batch = Some(closing);
    // The undoing is the inverse pair, in one batch of its own.
    let mut close = by(&me, 40, Op::TaskDone { id, filled: false });
    let mut mark = by(
        &me,
        40,
        Op::TaskResolve {
            id,
            d: crate::event::Resolve::new(Ulid::generate()).as_word(true),
        },
    );
    for one in [&mut close, &mut mark] {
        one.batch = Some(undoing);
        one.undo = true;
    }
    let log = vec![
        joined,
        born_late(id),
        word(&agent, 10, id, false),
        by(&me, 20, Op::TaskDone { id, filled: false }),
        reopen,
        unmark,
        close,
        mark,
    ];

    let told = story(&log, id);

    let all = chapters(&told);
    let said = all
        .iter()
        .filter(|c| matches!(c, Chapter::SaidDone))
        .count();
    assert_eq!(said, 1, "{all:?}");
    assert!(
        !all.iter().any(|c| matches!(c, Chapter::Withdrew { .. })),
        "{all:?}"
    );
    assert!(all.contains(&&Chapter::Reopened), "{all:?}");
    assert_eq!(
        corrections(&told),
        vec![Correction::TaskReopened, Correction::Undone]
    );
}

#[test]
fn undoing_a_word_is_one_undone_correction_and_not_two() {
    let (agent, joined) = an_agent("dev_agent");
    let id = Ulid::generate();
    let mut undone = by(&DeviceId("dev_here".into()), 20, Op::TaskUnresolve { id });
    undone.undo = true;
    let log = vec![joined, born_late(id), word(&agent, 10, id, false), undone];

    let told = story(&log, id);

    assert_eq!(last(&told).chapter, Chapter::Withdrew { drop: false });
    assert!(last(&told).undoing);
    assert_eq!(corrections(&told), vec![Correction::Undone]);
}

#[test]
fn writing_that_runs_on_in_one_chapter_says_until_when() {
    let id = Ulid::generate();
    let page = |seconds: i64| {
        event(
            seconds,
            Op::TaskPaged {
                id,
                d: Paged {
                    section: "Notes".into(),
                    change: PageChange::Written,
                },
            },
        )
    };

    let alone = story(&[born(id, "ship it"), page(60)], id);
    assert_eq!(alone.pages.len(), 2);
    assert_eq!(last(&alone).until, None);

    let ran_on = story(&[born(id, "ship it"), page(60), page(660)], id);
    assert_eq!(ran_on.pages.len(), 2, "{:?}", chapters(&ran_on));
    assert_eq!(last(&ran_on).at, at(60));
    assert_eq!(last(&ran_on).until, Some(at(660)));
}
