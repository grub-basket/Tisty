use super::*;
use tisty_core::event::{
    Body, DeviceId, Event, LAYERED_FROM, LogAdd, Op, RecordAdd, StepAdd, StepDrop, StepRef, TaskAdd,
};
use tisty_core::model::{RecordStage, StepId};
use ulid::Ulid;

// The first second the core reads any task from; the build writes schema 19, so layered events carry theirs by hand.
const FROM: i64 = 1_794_441_600;

fn by(n: i64, op: Op) -> Event {
    let mut event = Event::new(
        DeviceId("dev_me".into()),
        jiff::Timestamp::from_second(FROM + n).unwrap(),
        op,
    );
    event.version = LAYERED_FROM;
    event
}

fn step(id: TaskId, n: i64, text: &str) -> (StepId, Event) {
    let step = Ulid::generate();
    let add = Op::StepAdd {
        id,
        d: StepAdd {
            step,
            text: text.into(),
            order: format!("a{n}"),
        },
    };
    (step, by(n, add))
}

// A pull request comes with its link: one without it is a branch, filed with `branch`.
fn record(id: TaskId, n: i64, step: Option<StepId>, kind: RecordKind, stage: RecordStage) -> Event {
    let mut d = RecordAdd::new(Ulid::generate(), kind, format!("record {n}"), stage);
    d.step = step;
    if kind == RecordKind::Pr {
        d.url = Some(format!("https://github.com/o/r/pull/{n}"));
    }
    by(n, Op::TaskRecord { id, d })
}

fn branch(id: TaskId, n: i64, step: Option<StepId>, stage: RecordStage) -> Event {
    let mut d = RecordAdd::new(
        Ulid::generate(),
        RecordKind::Pr,
        format!("branch {n}"),
        stage,
    );
    d.step = step;
    by(n, Op::TaskRecord { id, d })
}

fn layer(layers: &Layers, step: StepId) -> &StepLayer {
    let wanted = step.to_string();
    layers.steps.iter().find(|one| one.id == wanted).unwrap()
}

#[test]
fn a_task_this_store_never_held_has_no_layers() {
    let state = State::default();
    assert_eq!(layers_of(&state, TaskId::from_parts(1, 1)), None);
}

#[test]
fn a_task_without_steps_has_an_empty_list() {
    let id = TaskId::from_parts(5, 5);
    let state = State::replay(&[by(
        1,
        Op::TaskAdd {
            id,
            d: TaskAdd::new("Ship it", "a0"),
        },
    )]);

    assert_eq!(
        layers_of(&state, id),
        Some(Layers {
            steps: vec![],
            ..Layers::default()
        })
    );
}

#[test]
fn each_step_tells_its_stage_and_its_open_records_apart() {
    let id = TaskId::from_parts(5, 5);
    let (idle, idle_add) = step(id, 2, "Idle");
    let (busy, busy_add) = step(id, 3, "Busy");
    let (ticked, ticked_add) = step(id, 4, "Ticked");
    let (dropped, dropped_add) = step(id, 5, "Dropped");
    let log = vec![
        by(
            1,
            Op::TaskAdd {
                id,
                d: TaskAdd::new("Ship it", "a0"),
            },
        ),
        idle_add,
        busy_add,
        ticked_add,
        dropped_add,
        // open, failed and fixed count as open; merged and discarded do not
        record(id, 10, Some(busy), RecordKind::Pr, RecordStage::Open),
        record(id, 11, Some(busy), RecordKind::Pr, RecordStage::Failed),
        record(id, 12, Some(busy), RecordKind::Pr, RecordStage::Fixed),
        record(id, 13, Some(busy), RecordKind::Pr, RecordStage::Merged),
        record(id, 14, Some(busy), RecordKind::Pr, RecordStage::Discarded),
        record(id, 15, Some(busy), RecordKind::Issue, RecordStage::Open),
        record(id, 16, Some(busy), RecordKind::Issue, RecordStage::Solved),
        record(id, 17, Some(busy), RecordKind::Pending, RecordStage::Open),
        // a record on no step belongs to none of them
        record(id, 18, None, RecordKind::Pr, RecordStage::Open),
        by(
            20,
            Op::StepDone {
                id,
                d: StepRef { step: ticked },
            },
        ),
        by(
            21,
            Op::StepDrop {
                id,
                d: StepDrop::new(dropped, "Not needed"),
            },
        ),
    ];
    let state = State::replay(&log);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(layers.steps.len(), 4);
    let one = layer(&layers, idle);
    assert_eq!(one.stage, StepStage::Todo);
    assert_eq!((one.prs, one.issues, one.pending, one.notes), (0, 0, 0, 0));
    assert!(one.page.is_none());

    let one = layer(&layers, busy);
    assert_eq!(one.stage, StepStage::Doing);
    assert_eq!((one.prs, one.issues, one.pending, one.notes), (3, 1, 1, 0));

    assert_eq!(layer(&layers, ticked).stage, StepStage::Done);
    assert_eq!(layer(&layers, dropped).stage, StepStage::Discarded);
}

#[test]
fn a_branch_with_no_pull_request_is_not_counted_as_an_open_one() {
    let id = TaskId::from_parts(5, 5);
    let (busy, busy_add) = step(id, 2, "Busy");
    let log = vec![
        task_add(id, 1),
        busy_add,
        branch(id, 10, Some(busy), RecordStage::Open),
        branch(id, 11, Some(busy), RecordStage::Failed),
        record(id, 12, Some(busy), RecordKind::Pr, RecordStage::Open),
    ];
    let layers = layers_of(&State::replay(&log), id).unwrap();

    let one = layer(&layers, busy);
    assert_eq!((one.prs, one.branches), (1, 2));
}

#[test]
fn a_note_on_a_step_counts_for_that_step_alone_and_puts_it_in_progress() {
    let id = TaskId::from_parts(5, 5);
    let (noted, noted_add) = step(id, 2, "Noted");
    let (other, other_add) = step(id, 3, "Other");
    let on = |n: i64, step: Option<StepId>, body: &str| {
        let mut d = LogAdd::new(Ulid::generate(), body);
        d.step = step;
        by(n, Op::TaskLog { id, d })
    };
    let log = vec![
        by(
            1,
            Op::TaskAdd {
                id,
                d: TaskAdd::new("Ship it", "a0"),
            },
        ),
        noted_add,
        other_add,
        on(10, Some(noted), "first"),
        on(11, Some(noted), "second"),
        on(12, Some(noted), "   "),
        on(13, None, "about the task"),
    ];
    let state = State::replay(&log);
    let layers = layers_of(&state, id).unwrap();

    let one = layer(&layers, noted);
    assert_eq!(one.notes, 2);
    assert_eq!(one.stage, StepStage::Doing);
    let one = layer(&layers, other);
    assert_eq!(one.notes, 0);
    assert_eq!(one.stage, StepStage::Todo);
}

#[test]
fn a_step_said_done_is_to_confirm_while_the_task_is_open() {
    let id = TaskId::from_parts(5, 5);
    let (said, said_add) = step(id, 2, "Said");
    let log = vec![
        by(
            1,
            Op::TaskAdd {
                id,
                d: TaskAdd::new("Ship it", "a0"),
            },
        ),
        said_add,
        by(
            3,
            Op::StepSaid {
                id,
                d: StepRef { step: said },
            },
        ),
    ];
    let state = State::replay(&log);

    assert_eq!(
        layer(&layers_of(&state, id).unwrap(), said).stage,
        StepStage::Said
    );
}

mod closing_words {
    use super::*;
    use tisty_core::event::{DocAdd, Said};

    fn kept_page(text: &str) -> (tempfile::TempDir, Session, TaskId) {
        let tmp = tempfile::tempdir().unwrap();
        let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
        std::fs::create_dir_all(paths.docs()).unwrap();
        let mut session = Session::at(paths).unwrap();
        let id = Ulid::generate();
        session
            .commit(Op::TaskAdd {
                id,
                d: TaskAdd::new("Ship it", "a0"),
            })
            .unwrap();
        std::fs::write(session.paths.docs().join("d-0001.md"), text).unwrap();
        session
            .commit(Op::DocAdd {
                id: Ulid::generate(),
                d: DocAdd {
                    step_of: None,
                    file: "d-0001".into(),
                    order: "a0".into(),
                    made: None,
                    wrote: None,
                    by: None,
                    guest: false,
                    sown: false,
                    said: Some(Said::of(text)),
                    folder: None,
                    page_of: None,
                    task_of: Some(id),
                    edited: None,
                },
            })
            .unwrap();
        (tmp, session, id)
    }

    #[test]
    fn the_words_under_the_closing_heading_are_read_from_the_task_page() {
        let (_tmp, session, id) =
            kept_page("# Ship it\n\n## When it closes\n\n<!-- hint -->\nIt worked.\n\n## Steps\n");

        assert_eq!(
            closed_with(&session.state, &session.paths.docs(), id).as_deref(),
            Some("It worked.")
        );
    }

    #[test]
    fn a_page_without_them_says_nothing() {
        let (_tmp, session, id) = kept_page("# Ship it\n\n## Steps\n\n- one\n");

        assert_eq!(closed_with(&session.state, &session.paths.docs(), id), None);
    }

    #[test]
    fn a_task_without_a_page_says_nothing() {
        let (_tmp, session, _) = kept_page("# x\n");

        assert_eq!(
            closed_with(
                &session.state,
                &session.paths.docs(),
                TaskId::from_parts(9, 9)
            ),
            None
        );
    }
}

fn task_add(id: TaskId, n: i64) -> Event {
    by(
        n,
        Op::TaskAdd {
            id,
            d: TaskAdd::new("Ship it", "a0"),
        },
    )
}

fn note_on(id: TaskId, n: i64, step: StepId) -> Event {
    let mut d = LogAdd::new(Ulid::generate(), "working");
    d.step = Some(step);
    by(n, Op::TaskLog { id, d })
}

fn upnext(layers: &Layers) -> Vec<(String, AheadWhy)> {
    layers
        .up_next
        .iter()
        .map(|one| (one.step.clone().unwrap_or_default(), one.why))
        .collect()
}

#[test]
fn a_failed_pr_on_a_later_step_goes_first() {
    let id = TaskId::from_parts(5, 5);
    let (first, first_add) = step(id, 2, "First");
    let (later, later_add) = step(id, 3, "Later");
    let log = vec![
        task_add(id, 1),
        first_add,
        later_add,
        record(id, 10, Some(later), RecordKind::Pr, RecordStage::Failed),
    ];
    let state = State::replay(&log);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(
        upnext(&layers),
        vec![
            (later.to_string(), AheadWhy::FailedPr),
            (first.to_string(), AheadWhy::Todo),
        ]
    );
}

#[test]
fn the_line_is_cut_after_the_first_step_not_begun() {
    let id = TaskId::from_parts(5, 5);
    let (a, a_add) = step(id, 2, "A");
    let (b, b_add) = step(id, 3, "B");
    let (c, c_add) = step(id, 4, "C");
    let (d, d_add) = step(id, 5, "D");
    let log = vec![
        task_add(id, 1),
        a_add,
        b_add,
        c_add,
        d_add,
        note_on(id, 10, c),
        note_on(id, 11, d),
    ];
    let state = State::replay(&log);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(
        upnext(&layers),
        vec![
            (d.to_string(), AheadWhy::Doing),
            (c.to_string(), AheadWhy::Doing),
            (a.to_string(), AheadWhy::Todo),
        ]
    );
    assert!(
        !layers
            .up_next
            .iter()
            .any(|one| one.step == Some(b.to_string()))
    );
}

#[test]
fn a_closed_task_names_nothing_next() {
    let id = TaskId::from_parts(5, 5);
    let (_, open_add) = step(id, 2, "Open");
    let log = vec![
        task_add(id, 1),
        open_add,
        by(5, Op::TaskDone { id, filled: false }),
    ];
    let state = State::replay(&log);

    assert!(layers_of(&state, id).unwrap().up_next.is_empty());
}

fn holding_a_part(failed: bool) -> (TaskId, StepId, TaskId, State) {
    let id = TaskId::from_parts(5, 5);
    let part = TaskId::from_parts(6, 6);
    let (open, open_add) = step(id, 2, "Open");
    let mut d = TaskAdd::new("A part", "a1");
    d.part_of = Some(id);
    let agent = DeviceId("dev_agent".into());
    let mut joined = by(
        0,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(tisty_core::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent.clone();
    let mut parted = by(3, Op::TaskAdd { id: part, d });
    parted.device = agent.clone();
    let mut log = vec![joined, task_add(id, 1), open_add, parted];
    if failed {
        let mut failing = record(part, 4, None, RecordKind::Pr, RecordStage::Failed);
        failing.device = agent;
        log.push(failing);
    }
    (id, open, part, State::replay(&log))
}

#[test]
fn a_task_holding_a_part_names_its_own_step_before_a_part_at_the_same_level() {
    let (id, open, _, state) = holding_a_part(false);
    let layers = layers_of(&state, id).unwrap();

    assert!(state.holds_parts(id));
    assert_eq!(upnext(&layers), vec![(open.to_string(), AheadWhy::Todo)]);
}

#[test]
fn a_part_with_a_failed_pull_request_comes_before_an_own_step_not_begun() {
    let (id, open, part, state) = holding_a_part(true);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(layers.up_next[0].part, Some(part.to_string()));
    assert_eq!(layers.up_next[0].step, None);
    assert_eq!(layers.up_next[0].why, AheadWhy::FailedPr);
    assert_eq!(layers.up_next[1].step, Some(open.to_string()));
}

fn holding_a_ticked_part(own_done: bool) -> (TaskId, StepId, TaskId, State) {
    let (id, open, part, _) = holding_a_part(false);
    let (ticked, ticked_add) = step(part, 5, "Ticked");
    let mut log = vec![
        by(
            0,
            Op::DeviceJoin {
                d: DeviceId("dev_agent".into()),
                k: Some(tisty_core::event::DeviceKind::Agent),
                p: None,
            },
        ),
        task_add(id, 1),
        step_event(id, open, "Open"),
    ];
    log[0].device = DeviceId("dev_agent".into());
    let mut d = TaskAdd::new("A part", "a1");
    d.part_of = Some(id);
    let mut parted = by(3, Op::TaskAdd { id: part, d });
    parted.device = DeviceId("dev_agent".into());
    log.push(parted);
    log.push(ticked_add);
    log.push(by(
        6,
        Op::StepDone {
            id: part,
            d: StepRef { step: ticked },
        },
    ));
    if own_done {
        log.push(by(
            7,
            Op::StepDone {
                id,
                d: StepRef { step: open },
            },
        ));
    }
    (id, open, part, State::replay(&log))
}

fn step_event(id: TaskId, step: StepId, text: &str) -> Event {
    by(
        2,
        Op::StepAdd {
            id,
            d: StepAdd {
                step,
                text: text.into(),
                order: "a2".into(),
            },
        },
    )
}

#[test]
fn a_part_with_every_step_ticked_shows_in_up_next_only_when_no_own_step_is_left() {
    let (id, _, part, state) = holding_a_ticked_part(true);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(layers.up_next.len(), 1);
    assert_eq!(layers.up_next[0].part, Some(part.to_string()));
    assert_eq!(layers.up_next[0].step, None);
    assert_eq!(layers.up_next[0].why, AheadWhy::SayDone);
}

#[test]
fn a_part_with_every_step_ticked_is_cut_off_by_an_own_step_not_begun() {
    let (id, open, _, state) = holding_a_ticked_part(false);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(upnext(&layers), vec![(open.to_string(), AheadWhy::Todo)]);
}

#[test]
fn the_reason_is_written_camel_case() {
    let json = |why| {
        serde_json::to_string(&AheadStep {
            step: Some("s".into()),
            part: None,
            why,
        })
        .unwrap()
    };

    assert_eq!(json(AheadWhy::FailedPr), r#"{"step":"s","why":"failedPr"}"#);
    assert_eq!(
        json(AheadWhy::OpenIssue),
        r#"{"step":"s","why":"openIssue"}"#
    );
    assert_eq!(
        json(AheadWhy::Important),
        r#"{"step":"s","why":"important"}"#
    );
    assert_eq!(json(AheadWhy::Doing), r#"{"step":"s","why":"doing"}"#);
    assert_eq!(json(AheadWhy::Todo), r#"{"step":"s","why":"todo"}"#);
    assert_eq!(json(AheadWhy::SayDone), r#"{"step":"s","why":"sayDone"}"#);
    let layers = Layers {
        steps: vec![],
        up_next: vec![],
        ..Layers::default()
    };
    assert!(
        serde_json::to_string(&layers)
            .unwrap()
            .contains("\"upNext\":[]")
    );
}

mod whole {
    use super::*;
    use tisty_core::event::DeviceId;
    use tisty_core::model::{Cadence, Dropped, LogEntry, Repeat, Resolved, Status, Step, Unit};

    fn at(second: i64) -> jiff::Timestamp {
        jiff::Timestamp::from_second(FROM + second).unwrap()
    }

    fn task(title: &str) -> Task {
        Task::new(TaskId::generate(), title, "a0")
    }

    fn bare(text: &str, order: &str, done: bool) -> Step {
        Step {
            id: Ulid::generate(),
            text: text.into(),
            order: order.into(),
            done,
            ..Step::default()
        }
    }

    fn pr(url: Option<&str>, repo: Option<&str>, stage: RecordStage) -> Record {
        Record {
            id: Ulid::generate(),
            step: None,
            kind: RecordKind::Pr,
            title: "a pull request".into(),
            url: url.map(Into::into),
            stage,
            why: None,
            repo: repo.map(Into::into),
            branch: None,
            commit: None,
            at: at(0),
            by: DeviceId("dev_me".into()),
            via: None,
        }
    }

    fn word(entry: &LogEntry, drop: bool) -> Resolved {
        Resolved {
            at: at(0),
            by: DeviceId("dev_me".into()),
            entry: entry.id,
            via: None,
            drop,
            branch: None,
            pr: None,
        }
    }

    fn entry(body: &str) -> LogEntry {
        LogEntry {
            id: Ulid::generate(),
            at: at(0),
            tz: None,
            body: body.into(),
            by: None,
            via: None,
            replaces: None,
            step: None,
        }
    }

    fn with_parts(count: usize) -> (State, TaskId, Vec<TaskId>) {
        let whole = task("Whole");
        let id = whole.id;
        let mut state = State::default();
        state.tasks.insert(id, whole);
        let mut parts = Vec::new();
        for n in 0..count {
            let mut part = task(&format!("Part {n}"));
            part.part_of = Some(id);
            part.order = format!("a{n}");
            parts.push(part.id);
            state.tasks.insert(part.id, part);
        }
        (state, id, parts)
    }

    fn chain(turns: usize) -> (State, Vec<TaskId>) {
        let mut state = State::default();
        let mut ids: Vec<TaskId> = Vec::new();
        for n in 0..turns {
            let mut turn = task("Routine");
            turn.after = ids.last().copied();
            if n == 0 {
                turn.repeat = Some(Repeat::due(Cadence {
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
    fn a_whole_tells_its_visible_parts_with_an_alert_on_the_one_holding_a_failed_pull_request() {
        let (mut state, id, parts) = with_parts(3);
        state.tasks.get_mut(&parts[0]).unwrap().records.push(pr(
            Some("https://x/pull/1"),
            Some("a/b"),
            RecordStage::Failed,
        ));
        state.tasks.get_mut(&parts[2]).unwrap().hidden = true;

        let layers = layers_of(&state, id).unwrap();

        assert_eq!(layers.parts.len(), 2);
        let first = &layers.parts[0];
        assert_eq!(first.id, parts[0].to_string());
        assert_eq!(first.title, "Part 0");
        assert_eq!((first.failed, first.issues), (1, 0));
        assert!(first.alert);
        assert_eq!(first.prs.len(), 1);
        let calm = &layers.parts[1];
        assert_eq!(calm.id, parts[1].to_string());
        assert!(!calm.alert);
        assert_eq!(calm.stage, StepStage::Todo);
        assert!(
            layers
                .parts
                .iter()
                .all(|one| one.id != parts[2].to_string())
        );
    }

    #[test]
    fn a_part_tells_its_steps_and_whether_it_is_the_person_s_and_what_it_waits_on() {
        let (mut state, id, parts) = with_parts(1);
        let owner = DeviceId("dev_me".into());
        let part = state.tasks.get_mut(&parts[0]).unwrap();
        part.steps = vec![bare("one", "a0", true), bare("two", "a1", false)];
        part.retally();
        part.for_person = true;
        part.created_by = Some(owner.clone());
        state.assistants.insert(owner);
        let said = entry("done");
        let part = state.tasks.get_mut(&parts[0]).unwrap();
        part.resolved = Some(word(&said, false));
        part.log.push(said);

        let told = &layers_of(&state, id).unwrap().parts[0];

        assert_eq!((told.done, told.all), (1, 2));
        assert!(told.for_person);
        assert_eq!(told.waiting, Some("saidDone"));
        assert_eq!(told.stage, StepStage::Said);
    }

    #[test]
    fn a_part_the_agent_filed_and_never_gave_to_the_person_is_not_for_the_person() {
        let (mut state, id, parts) = with_parts(1);
        let owner = DeviceId("dev_me".into());
        state.tasks.get_mut(&parts[0]).unwrap().created_by = Some(owner.clone());
        state.assistants.insert(owner);

        assert!(!layers_of(&state, id).unwrap().parts[0].for_person);
    }

    #[test]
    fn a_part_that_said_it_will_not_be_done_waits_on_that_word() {
        let (mut state, id, parts) = with_parts(1);
        let said = entry("not doing it");
        let part = state.tasks.get_mut(&parts[0]).unwrap();
        part.resolved = Some(word(&said, true));
        part.log.push(said);

        let told = &layers_of(&state, id).unwrap().parts[0];

        assert_eq!(told.waiting, Some("saidNotDoing"));
    }

    #[test]
    fn a_part_tells_its_open_pending_records_and_its_discarded_steps() {
        let (mut state, id, parts) = with_parts(1);
        let part = state.tasks.get_mut(&parts[0]).unwrap();
        let thrown = Step {
            dropped: Some(Dropped {
                why: "no".into(),
                at: at(0),
                by: DeviceId("dev_me".into()),
                via: None,
            }),
            ..bare("d", "a1", false)
        };
        part.steps = vec![bare("one", "a0", true), thrown];
        part.retally();
        for stage in [RecordStage::Open, RecordStage::Merged] {
            let mut waiting = pr(None, None, stage);
            waiting.kind = RecordKind::Pending;
            part.records.push(waiting);
        }

        let told = &layers_of(&state, id).unwrap().parts[0];
        let json = serde_json::to_value(told).unwrap();

        assert_eq!((told.pending, told.discarded), (1, 1));
        assert_eq!(json["pending"], 1);
        assert_eq!(json["discarded"], 1);
    }

    #[test]
    fn a_record_of_the_whole_that_a_part_holds_by_repo_and_url_is_listed_on_the_parts() {
        let (mut state, id, parts) = with_parts(1);
        let shared = pr(Some("https://x/pull/1"), Some("a/b"), RecordStage::Open);
        let no_repo = pr(Some("https://x/pull/2"), None, RecordStage::Open);
        let no_url = pr(None, Some("a/b"), RecordStage::Open);
        let own = pr(Some("https://x/pull/3"), Some("a/b"), RecordStage::Open);
        let (shared_id, no_repo_id, no_url_id) = (shared.id, no_repo.id, no_url.id);
        let part = state.tasks.get_mut(&parts[0]).unwrap();
        part.records.push(shared.clone());
        part.records.push(no_repo.clone());
        part.records.push(no_url.clone());
        let whole = state.tasks.get_mut(&id).unwrap();
        whole.records = vec![shared, no_repo, no_url, own];

        let told = layers_of(&state, id).unwrap().on_parts;

        assert_eq!(told, vec![shared_id.to_string()]);
        assert!(!told.contains(&no_repo_id.to_string()));
        assert!(!told.contains(&no_url_id.to_string()));
    }

    #[test]
    fn a_routine_s_second_turn_tells_its_place_and_the_turn_before_it() {
        let (mut state, ids) = chain(2);
        let before = state.tasks.get_mut(&ids[0]).unwrap();
        before.status = Status::Done;
        before.completed_at = Some(at(500));
        before
            .records
            .push(pr(Some("https://x/pull/1"), None, RecordStage::Open));
        before.records.push(pr(None, None, RecordStage::Open));
        before.records.push(pr(None, None, RecordStage::Merged));

        let turns = layers_of(&state, ids[1]).unwrap().turns.unwrap();

        assert_eq!((turns.at, turns.of), (2, 2));
        assert_eq!(turns.kept, 1);
        let previous = turns.previous.unwrap();
        assert_eq!(previous.id, ids[0].to_string());
        assert!(!previous.dropped);
        assert!(previous.closed.is_some());
        assert_eq!(previous.open_prs, 1);
        assert_eq!(previous.open_branches, 1);
        assert_eq!(previous.open_issues, 0);
    }

    #[test]
    fn a_routine_s_first_turn_has_no_previous_one_and_a_dropped_one_before_says_so() {
        let (mut state, ids) = chain(2);
        assert_eq!(
            layers_of(&state, ids[0]).unwrap().turns.unwrap().previous,
            None
        );

        state.tasks.get_mut(&ids[0]).unwrap().status = Status::Dropped;
        let told = layers_of(&state, ids[1]).unwrap().turns.unwrap();

        assert!(told.previous.unwrap().dropped);
        assert_eq!(told.dropped, 1);
    }

    #[test]
    fn a_task_that_is_no_routine_has_neither_turns_nor_a_state_note() {
        let (state, id, _) = with_parts(0);
        let layers = layers_of(&state, id).unwrap();

        assert_eq!(layers.turns, None);
        assert_eq!(layers.state, None);
    }

    #[test]
    fn a_turn_that_wrote_no_state_reads_the_one_an_earlier_turn_wrote() {
        let (mut state, ids) = chain(2);
        let earlier = state.tasks.get_mut(&ids[0]).unwrap();
        earlier.status = Status::Done;
        earlier.stated_at = Some(at(30));

        assert_eq!(
            layers_of(&state, ids[1]).unwrap().state,
            Some(StateLayer::Earlier {
                at: Some(at(30).to_string())
            })
        );
    }

    #[test]
    fn a_turn_that_wrote_its_state_or_that_no_turn_wrote_one_for_has_no_state_note() {
        let (mut state, ids) = chain(2);
        assert_eq!(layers_of(&state, ids[1]).unwrap().state, None);

        state.tasks.get_mut(&ids[0]).unwrap().stated_at = Some(at(30));
        state.tasks.get_mut(&ids[1]).unwrap().stated_at = Some(at(40));
        assert_eq!(layers_of(&state, ids[1]).unwrap().state, None);
    }

    #[test]
    fn a_closed_turn_hides_the_state_of_its_shared_page() {
        let (mut state, ids) = chain(2);
        state.tasks.get_mut(&ids[0]).unwrap().status = Status::Done;

        assert_eq!(
            layers_of(&state, ids[0]).unwrap().state,
            Some(StateLayer::Hidden)
        );
    }

    #[test]
    fn an_open_task_has_not_finished() {
        let (state, id, _) = with_parts(0);

        assert_eq!(layers_of(&state, id).unwrap().finished, None);
    }

    #[test]
    fn a_done_task_tells_what_it_left_unticked_and_open() {
        let (mut state, id, _) = with_parts(0);
        let said = entry("shipped it");
        let whole = state.tasks.get_mut(&id).unwrap();
        let ticked = bare("t", "a0", true);
        let left = bare("l", "a1", false);
        let thrown = Step {
            dropped: Some(Dropped {
                why: "no".into(),
                at: at(0),
                by: DeviceId("dev_me".into()),
                via: None,
            }),
            ..bare("d", "a2", false)
        };
        let left_id = left.id;
        whole.steps = vec![ticked, left, thrown];
        whole.status = Status::Done;
        whole
            .records
            .push(pr(Some("https://x/pull/2"), None, RecordStage::Open));
        whole.records.push(pr(None, None, RecordStage::Open));
        whole.resolved = Some(word(&said, false));
        whole.log.push(said);

        let told = layers_of(&state, id).unwrap().finished.unwrap();

        assert!(!told.dropped);
        assert_eq!(told.word.as_deref(), Some("shipped it"));
        assert_eq!(told.unticked, vec![left_id.to_string()]);
        assert_eq!(told.open_prs, 1);
        assert_eq!(told.open_branches, 1);
    }

    #[test]
    fn a_dropped_task_never_takes_a_word_that_said_it_was_done() {
        let (mut state, id, _) = with_parts(0);
        let said = entry("all done");
        let whole = state.tasks.get_mut(&id).unwrap();
        whole.status = Status::Dropped;
        whole.resolved = Some(word(&said, false));
        whole.log.push(said);

        let told = layers_of(&state, id).unwrap().finished.unwrap();

        assert!(told.dropped);
        assert_eq!(told.word, None);
    }

    #[test]
    fn what_an_older_reader_knew_serializes_unchanged() {
        let layers = Layers {
            steps: vec![],
            ..Layers::default()
        };

        assert_eq!(
            serde_json::to_value(&layers).unwrap(),
            serde_json::json!({ "steps": [], "upNext": [] })
        );
    }

    #[test]
    fn what_a_whole_adds_is_written_in_camel_case_and_a_part_without_a_word_skips_it() {
        let layers = Layers {
            on_parts: vec!["r1".into()],
            parts: vec![PartLayer {
                id: "p".into(),
                title: "Part".into(),
                stage: StepStage::Todo,
                done: 0,
                all: 0,
                failed: 0,
                issues: 0,
                pending: 0,
                discarded: 0,
                important: 0,
                alert: false,
                for_person: true,
                waiting: None,
                prs: vec![],
            }],
            state: Some(StateLayer::Earlier { at: None }),
            ..Layers::default()
        };
        let json = serde_json::to_value(&layers).unwrap();

        assert_eq!(json["onParts"], serde_json::json!(["r1"]));
        assert_eq!(json["parts"][0]["forPerson"], true);
        assert!(json["parts"][0].get("waiting").is_none());
        assert_eq!(json["state"], serde_json::json!({ "of": "earlier" }));
        assert!(json.get("turns").is_none());
        assert!(json.get("finished").is_none());
    }
}

fn describing(id: TaskId, n: i64, body: &str) -> Event {
    by(
        n,
        Op::TaskDescribe {
            id,
            d: Body {
                body: Some(body.into()),
            },
        },
    )
}

#[test]
fn a_pull_request_only_linked_in_a_note_is_told_apart_from_the_records() {
    let id = TaskId::from_parts(5, 5);
    let state = State::replay(&[
        task_add(id, 1),
        describing(
            id,
            2,
            "https://github.com/a/b/pull/9 [two](https://github.com/a/b/pull/2) https://github.com/a/b/issues/4",
        ),
    ]);

    let layers = layers_of(&state, id).unwrap();

    let linked: Vec<(u64, Option<&str>)> = layers
        .linked
        .iter()
        .map(|one| (one.number, one.label.as_deref()))
        .collect();
    assert_eq!(linked, [(2, Some("two")), (9, None)]);
    assert_eq!(layers.linked[0].repo, "github.com/a/b");
}

#[test]
fn a_linked_pull_request_with_a_record_is_not_told_and_none_leaves_the_key_out() {
    let id = TaskId::from_parts(5, 5);
    let mut add = RecordAdd::new(Ulid::generate(), RecordKind::Pr, "Nine", RecordStage::Open);
    add.url = Some("https://github.com/a/b/pull/9".into());
    let state = State::replay(&[
        task_add(id, 1),
        describing(id, 2, "https://github.com/a/b/pull/9"),
        by(3, Op::TaskRecord { id, d: add }),
    ]);

    let layers = layers_of(&state, id).unwrap();

    assert!(layers.linked.is_empty());
    assert!(!serde_json::to_string(&layers).unwrap().contains("linked"));
}

#[test]
fn a_step_with_only_an_important_note_stays_todo_in_the_layers() {
    let id = TaskId::from_parts(5, 5);
    let (held, held_add) = step(id, 2, "Held");
    let (begun, begun_add) = step(id, 3, "Begun");
    let important = Ulid::generate();
    let on = |n: i64, id_: Ulid, step: StepId| {
        let mut d = LogAdd::new(id_, "A note");
        d.step = Some(step);
        by(n, Op::TaskLog { id, d })
    };
    let log = vec![
        task_add(id, 1),
        held_add,
        begun_add,
        on(10, important, held),
        by(
            11,
            Op::TaskMark {
                id,
                d: tisty_core::event::Mark::new(important, true),
            },
        ),
        on(12, Ulid::generate(), begun),
    ];
    let layers = layers_of(&State::replay(&log), id).unwrap();

    let one = layer(&layers, held);
    assert_eq!(one.stage, StepStage::Todo);
    assert_eq!(one.notes, 1);
    assert_eq!(layer(&layers, begun).stage, StepStage::Doing);
}
