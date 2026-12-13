use super::*;
use tisty_core::event::TaskAdd;
use tisty_core::model::{RecordKind, RecordStage};
#[cfg(tisty_flag = "relay")]
use tisty_core::relay::agents_events_newest_first;
use tisty_core::relay::open_tasks_left;

#[test]
fn pages_of_items_stamped_alike_walk_every_one_and_end() {
    let at: jiff::Timestamp = "2026-11-11T12:00:00Z".parse().unwrap();
    let phone = DeviceId("phone".into());
    let log: Vec<Event> = (0..=MOVED_PAGE)
        .map(|n| {
            let add = TaskAdd::new(format!("chore {n}"), "a0");
            let mut one = Event::new(
                phone.clone(),
                at,
                Op::TaskAdd {
                    id: Ulid::generate(),
                    d: add,
                },
            );
            one.seq = n as u64;
            one
        })
        .collect();
    let state = State::replay(&log);
    let mut window = Window::read("2026-11-11T11:00:00Z", &jiff::tz::TimeZone::UTC).unwrap();
    let mut heard = Vec::new();
    for _ in 0..3 {
        let since = Since::Asked(window);
        let moved = moved_since(
            &state,
            &log,
            Asked {
                since: &since,
                mine_too: true,
                seen: Seen::new(),
                heard: Default::default(),
            },
            &DeviceId("laptop".into()),
            "2026-11-11".parse().unwrap(),
        );
        heard.extend(moved.tasks.iter().map(|one| one["title"].clone()));
        if !moved.cut() {
            break;
        }
        let next = window.next(at, moved.page);
        window = Window::read(&next, &jiff::tz::TimeZone::UTC).unwrap();
    }

    assert_eq!(heard.len(), MOVED_PAGE + 1, "{heard:?}");
    assert_eq!(
        heard.last().unwrap(),
        &serde_json::json!(format!("chore {MOVED_PAGE}"))
    );
}

fn at(clock: &str) -> jiff::Timestamp {
    format!("2026-11-11T{clock}:00Z").parse().unwrap()
}

fn joined(device: &str, kind: tisty_core::event::DeviceKind) -> Event {
    let d = DeviceId(device.into());
    Event::new(
        d.clone(),
        at("08:00"),
        Op::DeviceJoin {
            d,
            k: Some(kind),
            p: None,
        },
    )
}

fn filed(device: &str, clock: &str, id: TaskId, for_person: bool) -> Event {
    let mut add = TaskAdd::new("a task", "a0");
    add.for_person = for_person;
    Event::new(
        DeviceId(device.into()),
        at(clock),
        Op::TaskAdd { id, d: add },
    )
}

fn noted(device: &str, via: Option<&str>, clock: &str, id: TaskId) -> Event {
    let mut one = Event::new(
        DeviceId(device.into()),
        at(clock),
        Op::TaskLog {
            id,
            d: tisty_core::event::LogAdd::new(Ulid::generate(), "a note"),
        },
    );
    one.via = via.map(str::to_string);
    one
}

fn newest_first(mut log: Vec<Event>) -> (State, Vec<Event>) {
    let state = State::replay(&log);
    log.sort_by(|a, b| b.sort_key().cmp(&a.sort_key()));
    (state, log)
}

fn agents_log() -> (Vec<Event>, [TaskId; 3]) {
    let ids = [Ulid::generate(), Ulid::generate(), Ulid::generate()];
    let log = vec![
        joined("laptop", tisty_core::event::DeviceKind::Machine),
        joined("agent_a", tisty_core::event::DeviceKind::Agent),
        joined("agent_b", tisty_core::event::DeviceKind::Agent),
        filed("laptop", "08:30", ids[0], false),
        filed("laptop", "08:31", ids[1], false),
        filed("laptop", "08:32", ids[2], false),
        noted("agent_a", Some("claude-code"), "10:00", ids[0]),
        noted("agent_b", Some("codex"), "11:00", ids[1]),
        noted("agent_a", None, "12:00", ids[2]),
    ];
    (log, ids)
}

#[test]
fn open_tasks_left_by_several_agents_come_newest_first_with_their_client_and_device() {
    let (log, ids) = agents_log();
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    let seen: Vec<_> = left
        .iter()
        .map(|one| (one.task, one.via.as_deref(), one.by.0.as_str()))
        .collect();
    assert_eq!(
        seen,
        vec![
            (ids[2], None, "agent_a"),
            (ids[1], Some("codex"), "agent_b"),
            (ids[0], Some("claude-code"), "agent_a"),
        ]
    );
    assert_eq!(left[1].at, at("11:00"));
}

#[test]
fn open_tasks_left_stop_at_the_number_asked() {
    let (log, ids) = agents_log();
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 2);

    assert_eq!(
        left.iter().map(|one| one.task).collect::<Vec<_>>(),
        vec![ids[2], ids[1]]
    );
}

#[test]
fn a_task_touched_twice_is_listed_once_at_its_newest_write() {
    let (mut log, ids) = agents_log();
    log.push(noted("agent_b", Some("codex"), "13:00", ids[0]));
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    assert_eq!(left.len(), 3);
    assert_eq!(left[0].task, ids[0]);
    assert_eq!(left[0].via.as_deref(), Some("codex"));
    assert_eq!(left[0].by.0, "agent_b");
}

#[test]
fn what_the_person_wrote_is_not_a_task_an_agent_left() {
    let (mut log, ids) = agents_log();
    log.push(noted("laptop", None, "14:00", ids[0]));
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    assert_eq!(left.len(), 3);
    assert_eq!(left[0].task, ids[2]);
    assert_eq!(left[2].task, ids[0]);
    assert_eq!(left[2].by.0, "agent_a");
}

#[test]
fn a_task_for_the_person_is_never_left_to_an_agent() {
    let (mut log, _) = agents_log();
    let theirs = Ulid::generate();
    log.push(filed("laptop", "09:00", theirs, true));
    log.push(noted("agent_a", Some("claude-code"), "15:00", theirs));
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    assert_eq!(left.len(), 3);
    assert!(left.iter().all(|one| one.task != theirs));
}

#[test]
fn a_task_the_person_closed_is_not_left_open() {
    let (mut log, ids) = agents_log();
    let mut done = Event::new(
        DeviceId("laptop".into()),
        at("16:00"),
        Op::TaskDone {
            id: ids[1],
            filled: false,
        },
    );
    done.seq = 1;
    log.push(done);
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    assert_eq!(
        left.iter().map(|one| one.task).collect::<Vec<_>>(),
        vec![ids[2], ids[0]]
    );
}

#[cfg(tisty_flag = "relay")]
#[test]
fn the_agents_events_are_the_newest_of_every_agent_merged() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::new(dir.path().join("data"), dir.path().join("config"));
    let (log, ids) = agents_log();
    for device in ["laptop", "agent_a", "agent_b"] {
        let mut store = tisty_core::Store::open(paths.store(), DeviceId(device.into())).unwrap();
        for one in log.iter().filter(|one| one.device.0 == device) {
            store
                .append_batch_tagged(vec![one.op.clone()], false, false)
                .unwrap();
        }
    }
    let on_disk = tisty_core::store::read_all(paths.store()).unwrap();
    let state = State::replay(&on_disk);

    let merged = agents_events_newest_first(&paths, &state.assistants);

    assert!(!merged.is_empty());
    assert!(merged.iter().all(|one| one.device.0.starts_with("agent_")));
    assert!(
        merged
            .windows(2)
            .all(|pair| pair[0].sort_key() >= pair[1].sort_key())
    );
    let touched: Vec<_> = open_tasks_left(&state, merged.iter(), 10)
        .into_iter()
        .map(|one| one.task)
        .collect();
    assert_eq!(touched.len(), 3, "{ids:?}");
}

fn asked_since<'a>(since: &'a Since, who: &str) -> (Asked<'a>, DeviceId) {
    (
        Asked {
            since,
            mine_too: true,
            seen: Seen::new(),
            heard: Default::default(),
        },
        DeviceId(who.into()),
    )
}

#[test]
fn thirty_items_with_later_events_on_the_first_are_heard_once_each_in_order_and_paging_ends() {
    let phone = DeviceId("phone".into());
    let ids: Vec<TaskId> = (0..30).map(|_| Ulid::generate()).collect();
    let mut log: Vec<Event> = Vec::new();
    for (n, id) in ids.iter().enumerate() {
        log.push(Event::new(
            phone.clone(),
            at(&format!("09:{n:02}")),
            Op::TaskAdd {
                id: *id,
                d: TaskAdd::new(format!("chore {n}"), "a0"),
            },
        ));
    }
    for (n, id) in ids.iter().enumerate().take(8) {
        log.push(noted("phone", None, &format!("10:{n:02}"), *id));
    }
    for (seq, one) in log.iter_mut().enumerate() {
        one.seq = seq as u64;
    }
    let state = State::replay(&log);
    let head = at("10:59");
    let mut window = Window::read("2026-11-11T07:00:00Z", &jiff::tz::TimeZone::UTC).unwrap();
    let mut heard: Vec<String> = Vec::new();
    let mut pages = 0;
    loop {
        pages += 1;
        assert!(pages <= 4, "paging does not end: {heard:?}");
        let since = Since::Asked(window);
        let (asked, me) = asked_since(&since, "laptop");
        let moved = moved_since(&state, &log, asked, &me, "2026-11-11".parse().unwrap());
        heard.extend(
            moved
                .tasks
                .iter()
                .map(|one| one["title"].as_str().unwrap().to_string()),
        );
        if !moved.cut() {
            break;
        }
        window = Window::read(&window.next(head, moved.page), &jiff::tz::TimeZone::UTC).unwrap();
    }

    let want: Vec<String> = (0..30).map(|n| format!("chore {n}")).collect();
    assert_eq!(heard, want);
    assert_eq!(pages, 2);
}

#[test]
fn a_day_in_santiago_with_no_midnight_starts_at_its_real_first_moment() {
    let zone = jiff::tz::TimeZone::get("America/Santiago").unwrap();
    let skipped: Vec<jiff::civil::Date> = (1..=30)
        .map(|day| jiff::civil::date(2026, 9, day))
        .filter(|day| {
            let window = Window::read(&day.to_string(), &zone).unwrap();
            let first = window
                .from
                .checked_add(jiff::SignedDuration::from_nanos(1))
                .unwrap();
            first.to_zoned_datetime(zone.clone()).hour() != 0
        })
        .collect();
    assert_eq!(skipped.len(), 1, "{skipped:?}");
    let day = skipped[0];

    let window = Window::read(&day.to_string(), &zone).unwrap();

    let first = window
        .from
        .checked_add(jiff::SignedDuration::from_nanos(1))
        .unwrap();
    let local = first.to_zoned_datetime(zone.clone());
    assert_eq!((local.hour(), local.minute()), (1, 0), "{local}");
    assert_eq!(local.date(), day);
    let next = window
        .to
        .unwrap()
        .checked_add(jiff::SignedDuration::from_nanos(1))
        .unwrap();
    assert_eq!(
        next.to_zoned_datetime(zone.clone()).date(),
        day.tomorrow().unwrap()
    );
    assert_eq!(next.to_zoned_datetime(zone.clone()).hour(), 0);
    assert_eq!(window.day, Some(day));
    assert_eq!(
        next.duration_since(first).as_secs(),
        23 * 3600,
        "a day of 23 hours"
    );
}

#[test]
fn an_instant_a_cursor_and_garbage_are_read_as_what_they_are() {
    let zone = jiff::tz::TimeZone::UTC;
    let from: jiff::Timestamp = "2026-11-11T11:00:00Z".parse().unwrap();

    let plain = Window::read("2026-11-11T11:00:00Z", &zone).unwrap();
    assert_eq!(
        (plain.from, plain.to, plain.skip, plain.day),
        (from, None, 0, None)
    );
    let head = at("12:00");
    let once = Window::read(&plain.next(head, 25), &zone).unwrap();
    assert_eq!((once.from, once.to, once.skip), (from, Some(head), 25));
    let twice = Window::read(&once.next(head, 5), &zone).unwrap();
    assert_eq!((twice.from, twice.to, twice.skip), (from, Some(head), 30));

    for bad in [
        "",
        "el martes",
        "2026-13-40",
        "x/y+1",
        "2026-11-11T11:00:00Z/2026-11-11T12:00:00Z",
    ] {
        assert!(Window::read(bad, &zone).is_none(), "{bad:?}");
    }
}

#[test]
fn a_line_counts_what_was_done_and_says_a_word_once() {
    let phone = DeviceId("phone".into());
    let id = Ulid::generate();
    let (one, two, done) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let mut log = vec![Event::new(
        phone.clone(),
        at("09:00"),
        Op::TaskAdd {
            id,
            d: TaskAdd::new("renew the passport", "a0"),
        },
    )];
    for (n, step) in [one, two].into_iter().enumerate() {
        log.push(Event::new(
            phone.clone(),
            at(&format!("09:1{n}")),
            Op::StepAdd {
                id,
                d: tisty_core::event::StepAdd {
                    step,
                    text: format!("step {n}"),
                    order: format!("a{n}"),
                },
            },
        ));
    }
    let since_here = "2026-11-11T09:30:00Z";
    for (n, step) in [one, two].into_iter().enumerate() {
        log.push(Event::new(
            phone.clone(),
            at(&format!("10:0{n}")),
            Op::StepDone {
                id,
                d: tisty_core::event::StepRef { step },
            },
        ));
    }
    log.push(noted("phone", None, "10:30", id));
    let mut said = Event::new(
        phone,
        at("10:40"),
        Op::TaskResolve {
            id,
            d: tisty_core::event::Resolve::new(done),
        },
    );
    said.via = Some("codex".into());
    log.push(said);
    for (seq, event) in log.iter_mut().enumerate() {
        event.seq = seq as u64;
    }
    let state = State::replay(&log);
    let window = Window::read(since_here, &jiff::tz::TimeZone::UTC).unwrap();
    let since = Since::Asked(window);
    let (asked, me) = asked_since(&since, "laptop");

    let moved = moved_since(&state, &log, asked, &me, "2026-11-11".parse().unwrap());

    assert_eq!(moved.tasks[0]["moved"], "2 steps ticked, 1 note, said done");
    assert_eq!(
        moved.tasks[0]["by"],
        serde_json::json!(["the person"]),
        "{:?}",
        moved.tasks[0]
    );
    assert_eq!(moved.page, 1);
    assert!(
        moved.lines[0].starts_with("- task \"renew the passport\" ["),
        "{}",
        moved.lines[0]
    );
    assert!(
        moved.lines[0].contains("— 2 steps ticked, 1 note, said done; "),
        "{}",
        moved.lines[0]
    );
}

#[test]
fn a_deleted_newest_task_leaves_nothing_to_pick_up_and_older_ones_are_only_named() {
    // The client is kept once per process, so the test reads which one it is rather than assume.
    super::super::jsonrpc::speaking_as("claude-code");
    let me = speaking_through();
    let other = match me.as_deref() {
        Some("codex") => "cursor",
        _ => "codex",
    };
    let ids = [Ulid::generate(), Ulid::generate(), Ulid::generate()];
    let mut log = vec![
        joined("laptop", tisty_core::event::DeviceKind::Machine),
        joined("agent_a", tisty_core::event::DeviceKind::Agent),
        filed("laptop", "08:30", ids[0], false),
        filed("laptop", "08:31", ids[1], false),
        filed("laptop", "08:32", ids[2], false),
        noted("agent_a", Some(other), "10:00", ids[0]),
        noted("agent_a", me.as_deref(), "11:00", ids[1]),
        noted("agent_a", me.as_deref(), "12:00", ids[2]),
    ];
    log.push(Event::new(
        DeviceId("laptop".into()),
        at("13:00"),
        Op::TaskDelete { id: ids[2] },
    ));
    let (state, log) = newest_first(log);
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::new(dir.path().join("data"), dir.path().join("config"));
    let mine = || log.iter().filter(|one| one.device.0 == "agent_a");

    let three = left_off(&paths, &state, mine(), LEFT_NAMED);
    let one = left_off(&paths, &state, mine(), 1);

    assert!(
        three.task.is_none(),
        "no older task stands in for a deleted one"
    );
    assert_eq!(
        three.open.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        vec![ids[1]],
        "the oldest note came through another client, so only this client's task is named"
    );
    assert!(one.task.is_none());
    assert!(
        one.open.is_empty(),
        "asked for one, it stops at the deleted task"
    );
}

#[test]
fn a_cursor_whose_instants_carry_offsets_is_read_whole() {
    let window = Window::read(
        "2026-12-10T00:00:00-03:00/2026-12-11T00:00:00+01:00+25",
        &jiff::tz::TimeZone::UTC,
    )
    .unwrap();

    assert_eq!(window.skip, 25);
    assert_eq!(window.to, Some("2026-12-10T23:00:00Z".parse().unwrap()));
}

fn moved_after(drop: bool, records: Vec<tisty_core::event::RecordAdd>) -> Moved {
    let phone = DeviceId("phone".into());
    let id = Ulid::generate();
    let mut log = vec![Event::new(
        phone.clone(),
        at("09:00"),
        Op::TaskAdd {
            id,
            d: TaskAdd::new("renew the passport", "a0"),
        },
    )];
    for (n, record) in records.into_iter().enumerate() {
        log.push(Event::new(
            phone.clone(),
            at(&format!("10:0{n}")),
            Op::TaskRecord { id, d: record },
        ));
    }
    let resolve = tisty_core::event::Resolve::new(Ulid::generate()).dropping(drop);
    log.push(Event::new(
        phone,
        at("10:40"),
        Op::TaskResolve { id, d: resolve },
    ));
    for (seq, event) in log.iter_mut().enumerate() {
        event.seq = seq as u64;
    }
    let state = State::replay(&log);
    let window = Window::read("2026-11-11T09:30:00Z", &jiff::tz::TimeZone::UTC).unwrap();
    let since = Since::Asked(window);
    let (asked, me) = asked_since(&since, "laptop");
    moved_since(&state, &log, asked, &me, "2026-11-11".parse().unwrap())
}

fn record_of(
    kind: RecordKind,
    stage: RecordStage,
    url: Option<&str>,
) -> tisty_core::event::RecordAdd {
    tisty_core::event::RecordAdd {
        url: url.map(Into::into),
        ..tisty_core::event::RecordAdd::new(Ulid::generate(), kind, "work", stage)
    }
}

#[test]
fn a_task_said_done_with_a_branch_and_an_open_pull_request_resumes_as_not_published() {
    let moved = moved_after(
        false,
        vec![
            record_of(RecordKind::Pr, RecordStage::Open, None),
            record_of(
                RecordKind::Pr,
                RecordStage::Open,
                Some("https://github.com/o/r/pull/1"),
            ),
        ],
    );

    assert!(
        moved.tasks[0]["moved"]
            .as_str()
            .unwrap()
            .ends_with("; said done, not published: 1 branch(es) with no PR, 1 open PR(s)"),
        "{:?}",
        moved.tasks[0]
    );
    assert_eq!(
        moved.tasks[0]["not_published"],
        serde_json::json!({ "prs": 1, "issues": 0, "branches": 1 })
    );
    assert!(
        moved.lines[0].contains("said done, not published: 1 branch(es) with no PR, 1 open PR(s)"),
        "{}",
        moved.lines[0]
    );
}

#[test]
fn a_task_said_done_with_every_record_closed_or_said_not_doing_resumes_without_it() {
    let merged = moved_after(
        false,
        vec![record_of(
            RecordKind::Pr,
            RecordStage::Merged,
            Some("https://github.com/o/r/pull/1"),
        )],
    );
    let dropped = moved_after(
        true,
        vec![record_of(RecordKind::Pr, RecordStage::Open, None)],
    );

    for moved in [merged, dropped] {
        assert!(
            !moved.tasks[0]["moved"]
                .as_str()
                .unwrap()
                .contains("not published"),
            "{:?}",
            moved.tasks[0]
        );
        assert!(moved.tasks[0].get("not_published").is_none());
        assert!(
            !moved.lines[0].contains("not published"),
            "{}",
            moved.lines[0]
        );
    }
}

#[test]
fn a_seen_mark_kept_before_pages_were_heard_still_reads_with_nothing_heard() {
    // Which file a mark lives in follows a process-wide setting other tests move, so the shapes
    // are read as the file reader reads them.
    let old =
        r#"{"seen":{"dev_a":["2026-11-11T10:00:00Z",3]},"at":"2026-11-11T10:05:00Z","whole":true}"#;
    let read: Looked = serde_json::from_str(old).expect("the old shape still reads");

    assert_eq!(read.seen["dev_a"], (at_of("2026-11-11T10:00:00Z"), 3));
    assert!(read.heard.is_empty() && read.was_heard.is_empty());

    let bare = r#"{"dev_a":["2026-11-11T10:00:00Z",3]}"#;
    assert!(serde_json::from_str::<Looked>(bare).is_err());
    let seen: Seen = serde_json::from_str(bare).expect("the first shape reads as a bare seen");
    assert_eq!(seen["dev_a"].1, 3);
}

fn at_of(instant: &str) -> jiff::Timestamp {
    instant.parse().unwrap()
}

// Two tasks, each with one step, then one write (a batch) that takes the step off `from`;
// `to_other` says whether the same write also adds a step to `other`. Heard from another device.
fn moved_by_taking_a_step_off(drop: bool, to_other: bool) -> String {
    let phone = DeviceId("phone".into());
    let (from, other) = (Ulid::generate(), Ulid::generate());
    let (step, fresh, tx) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let mut log = Vec::new();
    for (n, id) in [from, other].into_iter().enumerate() {
        log.push(Event::new(
            phone.clone(),
            at(&format!("09:0{n}")),
            Op::TaskAdd {
                id,
                d: TaskAdd::new("a task", "a0"),
            },
        ));
    }
    log.push(Event::new(
        phone.clone(),
        at("09:10"),
        Op::StepAdd {
            id: from,
            d: tisty_core::event::StepAdd {
                step,
                text: "a step".into(),
                order: "a0".into(),
            },
        },
    ));
    let off = match drop {
        true => Op::StepDrop {
            id: from,
            d: tisty_core::event::StepDrop::new(step, "not needed"),
        },
        false => Op::StepRemove {
            id: from,
            d: tisty_core::event::StepRef { step },
        },
    };
    let mut taken = Event::new(phone.clone(), at("10:00"), off);
    taken.batch = Some(tx);
    log.push(taken);
    if to_other {
        let mut added = Event::new(
            phone,
            at("10:00"),
            Op::StepAdd {
                id: other,
                d: tisty_core::event::StepAdd {
                    step: fresh,
                    text: "a step".into(),
                    order: "a0".into(),
                },
            },
        );
        added.batch = Some(tx);
        log.push(added);
    }
    for (seq, event) in log.iter_mut().enumerate() {
        event.seq = seq as u64;
    }
    let state = State::replay(&log);
    let window = Window::read("2026-11-11T09:30:00Z", &jiff::tz::TimeZone::UTC).unwrap();
    let since = Since::Asked(window);
    let (asked, me) = asked_since(&since, "laptop");
    let moved = moved_since(&state, &log, asked, &me, "2026-11-11".parse().unwrap());
    let said = moved
        .tasks
        .iter()
        .find(|one| one["id"] == from.to_string())
        .unwrap_or_else(|| panic!("{:?}", moved.tasks));
    said["moved"].as_str().unwrap().to_string()
}

#[test]
fn a_step_taken_off_in_the_write_that_adds_steps_to_another_task_was_handed_on() {
    assert_eq!(moved_by_taking_a_step_off(false, true), "1 step handed on");
}

#[test]
fn a_step_taken_off_alone_is_said_taken_off_not_dropped() {
    assert_eq!(moved_by_taking_a_step_off(false, false), "1 step taken off");
}

#[test]
fn a_step_dropped_is_still_said_dropped_even_beside_added_steps() {
    assert_eq!(moved_by_taking_a_step_off(true, true), "1 step dropped");
    assert_eq!(moved_by_taking_a_step_off(true, false), "1 step dropped");
}
