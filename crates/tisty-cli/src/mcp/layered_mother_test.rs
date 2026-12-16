use super::*;
use tisty_core::event::{DeviceKind, Resolve};
use tisty_core::model::{Cadence, Repeat, Unit};

impl Tale {
    fn agent(&mut self) {
        self.push_as(
            "dev_agent",
            Op::DeviceJoin {
                d: DeviceId("dev_agent".into()),
                k: Some(DeviceKind::Agent),
                p: None,
            },
        );
    }

    fn filed_by_agent() -> Self {
        let mut tale = Self::new();
        tale.log[0].device = DeviceId("dev_agent".into());
        let join = Event::new(
            DeviceId("dev_agent".into()),
            jiff::Timestamp::from_second(AFTER_ANY_TASK - 1).unwrap(),
            Op::DeviceJoin {
                d: DeviceId("dev_agent".into()),
                k: Some(DeviceKind::Agent),
                p: None,
            },
        );
        tale.log.insert(0, join);
        tale
    }

    fn on<R>(&mut self, id: TaskId, then: impl FnOnce(&mut Self) -> R) -> R {
        let whole = std::mem::replace(&mut self.id, id);
        let back = then(self);
        self.id = whole;
        back
    }

    fn part(&mut self, title: &str, by: &str) -> TaskId {
        let id = TaskId::generate();
        let whole = self.id;
        let order = format!("a{:05}", self.log.len());
        self.push_as(
            by,
            Op::TaskAdd {
                id,
                d: TaskAdd {
                    part_of: Some(whole),
                    ..TaskAdd::new(title, order)
                },
            },
        );
        id
    }

    fn closed_with(&mut self, body: &str, resolve: Option<Resolve>) {
        let entry = Ulid::generate();
        let id = self.id;
        self.push(Op::TaskLog {
            id,
            d: LogAdd::new(entry, body),
        });
        if let Some(said) = resolve {
            self.push(Op::TaskResolve {
                id,
                d: Resolve { entry, ..said },
            });
        }
        self.push(Op::TaskDone { id, filled: false });
    }

    fn failed_pr_on(&mut self, step: Option<Ulid>) {
        self.record_as(RecordAdd {
            step,
            url: Some("https://github.com/acme/widgets/pull/7".into()),
            repo: Some("acme/widgets".into()),
            ..RecordAdd::new(
                Ulid::generate(),
                RecordKind::Pr,
                "Broken",
                RecordStage::Failed,
            )
        });
    }
}

fn ids_of(whole: &Value, key: &str, field: &str) -> Vec<String> {
    whole[key]
        .as_array()
        .unwrap_or_else(|| panic!("no {key} in {whole}"))
        .iter()
        .map(|one| one[field].as_str().unwrap_or_default().to_string())
        .collect()
}

fn closed_mother(layered: bool) -> Room {
    let mut tale = Tale::new();
    let done = tale.step("Ticked");
    tale.done(done);
    tale.step("Left over");
    let thrown = tale.step("Thrown");
    tale.set_aside(thrown, "Plan changed");
    tale.closed_with("Shipped the lot.", Some(Resolve::new(Ulid::generate())));
    tale.built(layered)
}

#[test]
fn an_archived_task_never_kept_in_layers_reads_as_a_closed_mother_the_same_as_one_that_is() {
    let (plain, layered) = (closed_mother(false).index(), closed_mother(true).index());

    for told in [&plain, &layered] {
        let whole = &told.1;
        assert_eq!(whole["finished"]["steps"], "1/2", "{whole}");
        assert_eq!(whole["finished"]["unticked"][0]["text"], "Left over");
        assert!(whole.get("steps").is_none(), "{whole}");
        assert!(told.0.contains("Work finished"), "{}", told.0);
    }
    let strip = |mut whole: Value| {
        whole["finished"]["delivered"]["id"] = Value::Null;
        for key in ["unticked", "discarded"] {
            whole["finished"][key][0]["ref"] = Value::Null;
        }
        whole["finished"].take()
    };
    assert_eq!(strip(plain.1), strip(layered.1));
}

#[test]
fn a_task_closed_with_no_word_resolved_says_no_delivery() {
    let mut tale = Tale::new();
    tale.step("One");
    tale.closed_with("   ", None);
    let (told, whole) = tale.built(false).index();

    assert!(whole["finished"].get("delivered").is_none(), "{whole}");
    assert!(whole["finished"]["closed"].is_string(), "{whole}");
    assert!(!told.contains("Delivered"), "{told}");
}

#[test]
fn a_closed_task_tells_its_delivery_its_pull_request_and_its_branch() {
    let mut tale = Tale::new();
    tale.step("One");
    tale.closed_with(
        "Everything shipped.",
        Some(
            Resolve::new(Ulid::generate())
                .landing(Some("feat/x".into()), Some("https://x/pull/9".into())),
        ),
    );
    let (told, whole) = tale.built(true).index();

    assert_eq!(whole["finished"]["pr"], "https://x/pull/9", "{whole}");
    assert_eq!(whole["finished"]["branch"], "feat/x");
    assert!(whole["finished"]["delivered"]["at"].is_string(), "{whole}");
    assert!(told.contains("feat/x"), "{told}");
}

#[test]
fn the_steps_left_unticked_at_close_read_so_and_are_never_called_discarded() {
    let (told, whole) = closed_mother(true).index();

    assert!(told.contains("unticked at close: "), "{told}");
    let unticked = ids_of(&whole["finished"], "unticked", "text");
    assert_eq!(unticked, vec!["Left over"]);
    let discarded = ids_of(&whole["finished"], "discarded", "text");
    assert_eq!(discarded, vec!["Thrown"]);
    assert_eq!(whole["finished"]["discarded"][0]["why"], "Plan changed");
}

#[test]
fn a_closed_mother_lists_its_steps_when_the_fields_name_them() {
    let room = closed_mother(true);

    let (_, whole) = room
        .try_read(json!({}), &["steps".to_string()], Wanted::Index)
        .ok()
        .unwrap();
    assert_eq!(whole["steps"].as_array().unwrap().len(), 3, "{whole}");
    let (_, full) = room.read(Wanted::Full);
    assert_eq!(full["steps"].as_array().unwrap().len(), 3, "{full}");
}

#[test]
fn a_closed_mother_gives_no_closing_state_and_no_state_fallback() {
    let mut tale = Tale::new();
    tale.step("One");
    tale.closed_with("Shipped.", None);
    let (told, whole) = tale.built(true).index();

    assert!(whole["state"].get("closing").is_none(), "{whole}");
    assert!(!told.contains("No state is written yet"), "{told}");
}

#[test]
fn a_dropped_mother_with_a_reason_still_gets_the_short_card_and_no_index() {
    let mut tale = Tale::new();
    tale.step("One");
    let id = tale.id;
    tale.push(Op::TaskDrop { id });
    let room = tale.built(true);

    let (_, whole) = room.index();
    assert!(
        whole.get("finished").is_some() || whole.get("steps").is_none(),
        "{whole}"
    );
}

#[test]
fn an_archived_task_with_thirty_merged_pull_requests_cuts_the_list_and_full_lists_all() {
    let mut tale = Tale::new();
    tale.step("One");
    for n in 0..30 {
        tale.record_as(RecordAdd {
            url: Some(format!("https://github.com/acme/widgets/pull/{n}")),
            ..RecordAdd::new(
                Ulid::generate(),
                RecordKind::Pr,
                format!("PR {n}"),
                RecordStage::Merged,
            )
        });
    }
    tale.closed_with("Done.", None);
    let room = tale.built(true);

    let (_, whole) = room.index();
    assert_eq!(whole["prs"].as_array().unwrap().len(), 10, "{whole}");
    assert_eq!(whole["prs_closed"], 20, "{whole}");
    let (_, full) = room.read(Wanted::Full);
    assert_eq!(full["prs"].as_array().unwrap().len(), 30);
}

fn with_parts() -> (Tale, Vec<TaskId>) {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    let todo = tale.part("Todo part", "dev_agent");
    let doing = tale.part("Doing part", "dev_agent");
    tale.on(doing, |t| {
        t.step("one");
    });
    let said = tale.part("Said part", "dev_agent");
    let done = tale.part("Done part", "dev_agent");
    let alert = tale.part("Alert part", "dev_agent");
    (tale, vec![todo, doing, said, done, alert])
}

fn prepared() -> (Room, Vec<TaskId>) {
    let (mut tale, ids) = with_parts();
    let (doing, said, done, alert) = (ids[1], ids[2], ids[3], ids[4]);
    tale.on(doing, |t| {
        t.note("under way", None);
    });
    tale.on(said, |t| {
        let entry = Ulid::generate();
        let id = t.id;
        t.push_as(
            "dev_agent",
            Op::TaskLog {
                id,
                d: LogAdd::new(entry, "done, I say"),
            },
        );
        t.push_as(
            "dev_agent",
            Op::TaskResolve {
                id,
                d: Resolve::new(entry).as_word(true),
            },
        );
    });
    tale.on(done, |t| {
        let id = t.id;
        t.push(Op::TaskDone { id, filled: false });
    });
    tale.on(alert, |t| {
        let step = t.step("fix it");
        t.failed_pr_on(Some(step));
    });
    (tale.room(), ids)
}

#[test]
fn parts_read_with_their_stage_and_come_alerting_first_then_doing_said_todo_and_done() {
    let (room, ids) = prepared();

    let (told, whole) = room.index();

    let order = ids_of(&whole, "parts", "id");
    let want: Vec<String> = [4, 1, 2, 0].iter().map(|at| ids[*at].to_string()).collect();
    assert_eq!(order, want, "{whole}");
    let stages = ids_of(&whole, "parts", "stage");
    assert_eq!(stages, vec!["doing", "doing", "said", "todo"]);
    assert_eq!(whole["parts_left"]["done"], 1, "{whole}");
    assert_eq!(whole["parts"][0]["failed"], 1);
    assert_eq!(whole["parts"][2]["waiting"], "said done");
    assert_eq!(whole["parts"][0]["for"], "agent");
    assert!(told.contains("Parts, 1 of 5 done"), "{told}");
    assert!(told.contains("0 of 1 steps"), "{told}");
}

#[test]
fn the_bracket_of_a_part_says_which_word_it_waits_on_and_the_stage_stays_said() {
    let (mut tale, ids) = with_parts();
    for (part, drop) in [(ids[1], true), (ids[2], false)] {
        tale.on(part, |t| {
            let (entry, id) = (Ulid::generate(), t.id);
            t.push_as(
                "dev_agent",
                Op::TaskLog {
                    id,
                    d: LogAdd::new(entry, "my word"),
                },
            );
            t.push_as(
                "dev_agent",
                Op::TaskResolve {
                    id,
                    d: Resolve::new(entry).as_word(!drop).dropping(drop),
                },
            );
        });
    }
    let (told, whole) = tale.room().index();

    let stage_of = |id: TaskId| {
        whole["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["id"] == id.to_string())
            .unwrap()["stage"]
            .clone()
    };
    assert_eq!(stage_of(ids[1]), "said", "{whole}");
    assert_eq!(stage_of(ids[2]), "said", "{whole}");
    assert!(
        told.contains(&format!("- part {} [said not doing] Doing part", ids[1])),
        "{told}"
    );
    assert!(
        told.contains(&format!("- part {} [said done] Said part", ids[2])),
        "{told}"
    );
    assert!(
        told.contains(&format!("- part {} [todo] Todo part", ids[0])),
        "{told}"
    );
}

#[test]
fn a_part_with_a_failed_pull_request_counts_it_as_still_open() {
    let (_, told) = {
        let (room, _) = prepared();
        let (told, whole) = room.index();
        (whole, told)
    };

    assert!(told.contains("1 failed PR(s), still open"), "{told}");
}

#[test]
fn a_hidden_part_has_no_line_no_count_and_no_alert() {
    let (mut tale, ids) = with_parts();
    tale.on(ids[4], |t| {
        let step = t.step("fix it");
        t.failed_pr_on(Some(step));
        let id = t.id;
        t.push(Op::TaskHide { id });
    });
    let (told, whole) = tale.room().index();

    let listed = ids_of(&whole, "parts", "id");
    assert_eq!(listed.len(), 4, "{whole}");
    assert!(!listed.contains(&ids[4].to_string()));
    assert!(told.contains("of 4 done"), "{told}");
    assert!(!told.contains("Alert part"), "{told}");
}

#[test]
fn the_same_pull_request_noted_on_the_whole_and_on_a_part_shows_once_and_the_part_counts_it() {
    let (mut tale, ids) = with_parts();
    tale.failed_pr_on(None);
    tale.on(ids[0], |t| t.failed_pr_on(None));
    let (_, whole) = tale.room().index();

    assert_eq!(titles(&whole, "prs"), vec!["Broken"], "{whole}");
    let part = whole["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == ids[0].to_string())
        .unwrap();
    assert_eq!(part["failed"], 1, "{whole}");
}

#[test]
fn up_next_names_a_part_with_a_failed_pull_request_before_an_own_step_to_do() {
    let (room, ids) = prepared();

    let (told, whole) = room.index();

    assert_eq!(whole["up_next"]["part"], ids[4].to_string(), "{whole}");
    assert_eq!(whole["up_next"]["why"], "failed pr");
    assert_eq!(whole["up_next"]["text"], "Alert part");
    assert!(told.contains("Up next: part "), "{told}");
}

#[test]
fn at_the_same_level_the_own_step_is_up_next_before_a_part() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    tale.part("Todo part", "dev_agent");
    let (_, whole) = tale.room().index();

    assert_eq!(whole["up_next"]["text"], "Own step", "{whole}");
    assert!(whole["up_next"]["ref"].is_string());
}

#[test]
fn a_part_of_the_persons_or_a_hidden_one_is_never_up_next() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    let hers = tale.part("Hers", "dev_me");
    tale.on(hers, |t| {
        let step = t.step("one");
        t.failed_pr_on(Some(step));
    });
    let hidden = tale.part("Hidden", "dev_agent");
    tale.on(hidden, |t| {
        let step = t.step("one");
        t.failed_pr_on(Some(step));
        let id = t.id;
        t.push(Op::TaskHide { id });
    });
    let (_, whole) = tale.room().index();

    assert_eq!(whole["up_next"]["text"], "Own step", "{whole}");
    assert_eq!(whole["parts"][0]["for"], "person", "{whole}");
}

#[test]
fn up_next_of_a_mother_names_the_step_of_its_part() {
    let (room, ids) = prepared();

    let (told, whole) = room.index();

    let step = &whole["up_next"]["step"];
    assert_eq!(step["text"], "fix it", "{whole}");
    assert!(step["ref"].is_string(), "{whole}");
    let ref_ = step["ref"].as_str().unwrap();
    assert!(
        told.contains(&format!(
            "Up next: part {} \"Alert part\" → step {ref_} \"fix it\" (failed pr #7 \"Broken\")",
            ids[4]
        )),
        "{told}"
    );
}

fn issue_on_no_step(tale: &mut Tale, url: Option<&str>) {
    tale.record_as(RecordAdd {
        url: url.map(str::to_string),
        ..RecordAdd::new(
            Ulid::generate(),
            RecordKind::Issue,
            "Flaky",
            RecordStage::Open,
        )
    });
}

#[test]
fn up_next_of_an_alert_part_names_its_loose_open_issue_by_number_or_by_ref() {
    let (mut tale, ids) = with_parts();
    tale.on(ids[4], |t| {
        t.step("fix it");
        issue_on_no_step(t, Some("https://github.com/o/r/issues/12"));
    });
    let (told, whole) = tale.room().index();

    assert!(
        told.contains("(open issue #12 \"Flaky\", on no step of it)"),
        "{told}"
    );
    assert_eq!(whole["up_next"]["why"], "open issue", "{whole}");
    assert_eq!(whole["up_next"]["raised_by"]["number"], 12, "{whole}");
    assert_eq!(whole["up_next"]["raised_by"]["title"], "Flaky", "{whole}");

    let (mut tale, ids) = with_parts();
    tale.on(ids[4], |t| {
        t.step("fix it");
        issue_on_no_step(t, None);
    });
    let (told, whole) = tale.room().index();
    let held = &whole["up_next"]["raised_by"];
    let at = held["ref"].as_str().unwrap_or_else(|| panic!("{whole}"));
    assert!(held["number"].is_null(), "{whole}");
    assert!(
        told.contains(&format!("(open issue {at} \"Flaky\", on no step of it)")),
        "{told}"
    );
}

#[test]
fn last_worked_follows_up_next_only_when_a_doing_part_moved_after_the_alert() {
    let (mut tale, ids) = with_parts();
    let (doing, alert) = (ids[1], ids[4]);
    tale.on(alert, |t| {
        let step = t.step("fix it");
        t.failed_pr_on(Some(step));
    });
    tale.on(doing, |t| {
        let step = t.step("under way");
        t.record_as(RecordAdd {
            step: Some(step),
            ..RecordAdd::new(
                Ulid::generate(),
                RecordKind::Pending,
                "Waiting",
                RecordStage::Open,
            )
        });
        t.note("moved after the alert", None);
    });
    let (told, whole) = tale.room().index();

    assert_eq!(whole["up_next"]["part"], alert.to_string(), "{whole}");
    assert_eq!(whole["last_worked"]["part"], doing.to_string(), "{whole}");
    assert_eq!(whole["last_worked"]["text"], "Doing part", "{whole}");
    assert!(whole["last_worked"]["at"].is_string(), "{whole}");
    assert!(told.contains("\nLast worked: part "), "{told}");
    assert!(told.contains("(moved 20"), "{told}");

    let (told, whole) = prepared().0.index();
    assert!(whole.get("last_worked").is_none(), "{whole}");
    assert!(!told.contains("Last worked"), "{told}");
}

fn ticked_part(tale: &mut Tale, title: &str) -> TaskId {
    let part = tale.part(title, "dev_agent");
    tale.on(part, |t| {
        let one = t.step("one");
        t.done(one);
    });
    part
}

#[test]
fn a_part_with_every_step_ticked_waits_behind_the_own_step_and_is_listed_ready_to_say_done() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    let part = ticked_part(&mut tale, "Ticked part");
    let (told, whole) = tale.room().index();

    assert_eq!(whole["up_next"]["text"], "Own step", "{whole}");
    assert!(
        told.contains(&format!(
            "Ready to say done, every step ticked: part {part} \"Ticked part\""
        )),
        "{told}"
    );
    assert_eq!(whole["ready_to_say_done"][0]["part"], part.to_string());
    assert_eq!(whole["ready_to_say_done"][0]["title"], "Ticked part");
    assert!(whole.get("ready_to_say_done_left").is_none(), "{whole}");
    assert!(told.contains("1 of 1 steps, not said done"), "{told}");
    assert_eq!(whole["parts"][0]["say_done"], true, "{whole}");
    assert!(
        told.contains("Parts: 0 of 1 closed, 1 ready to say done."),
        "{told}"
    );
    assert_eq!(whole["parts_count"]["closed"], 0);
    assert_eq!(whole["parts_count"]["of"], 1);
    assert_eq!(whole["parts_count"]["say_done"], 1);
    assert!(whole["parts_count"].get("said_done").is_none());
}

#[test]
fn with_nothing_else_left_a_part_to_say_done_is_up_next_and_says_how_to_close_it() {
    let mut tale = Tale::new();
    tale.agent();
    let own = tale.step("Own step");
    tale.done(own);
    let part = ticked_part(&mut tale, "Ticked part");
    let (told, whole) = tale.room().index();

    assert_eq!(whole["up_next"]["part"], part.to_string(), "{whole}");
    assert_eq!(whole["up_next"]["why"], "say_done");
    assert!(whole["up_next"].get("step").is_none(), "{whole}");
    assert!(
        told.contains(
            "(say_done): every step of it is ticked and nothing is left on it; add a round \
             still planned as steps, or, once the whole task is done, say it done with `task_resolve`"
        ),
        "{told}"
    );
    assert!(!told.contains("Ready to say done"), "{told}");
    assert!(whole.get("ready_to_say_done").is_none(), "{whole}");
}

#[test]
fn the_parts_ready_to_say_done_are_named_up_to_five_and_the_rest_counted() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    for at in 0..7 {
        ticked_part(&mut tale, &format!("Ticked {at}"));
    }
    let (told, whole) = tale.room().index();

    assert_eq!(
        whole["ready_to_say_done"].as_array().unwrap().len(),
        5,
        "{whole}"
    );
    assert_eq!(whole["ready_to_say_done_left"], 2, "{whole}");
    assert!(told.contains(" and 2 more; `task_resolve` each"), "{told}");
    assert!(told.contains("7 ready to say done"), "{told}");
}

#[test]
fn the_parts_line_counts_the_closed_and_the_said_done_ones() {
    let (room, _) = prepared();
    let (told, whole) = room.index();

    assert!(
        told.contains("Parts: 1 of 5 closed, 1 said done."),
        "{told}"
    );
    assert_eq!(whole["parts_count"]["closed"], 1, "{whole}");
    assert_eq!(whole["parts_count"]["of"], 5);
    assert_eq!(whole["parts_count"]["said_done"], 1);
    assert!(whole["parts_count"].get("say_done").is_none());
}

#[test]
fn a_task_with_no_parts_has_no_parts_line_and_no_ready_line() {
    let mut tale = Tale::new();
    tale.step("Own step");
    let (told, whole) = tale.room().index();

    assert!(!told.contains("Parts:"), "{told}");
    assert!(!told.contains("Ready to say done"), "{told}");
    assert!(whole.get("parts_count").is_none(), "{whole}");
}

#[test]
fn with_many_steps_parts_and_pull_requests_the_index_fits_and_keeps_what_alerts() {
    let mut tale = Tale::new();
    tale.agent();
    for n in 0..25 {
        tale.step(&format!("{:w<90}", format!("Step {n:02} ")));
    }
    let mut alerting = Vec::new();
    for n in 0..10 {
        let part = tale.part(&format!("{:p<60}", format!("Part {n} ")), "dev_agent");
        if n % 4 == 0 {
            tale.on(part, |t| {
                let step = t.step("fix");
                t.failed_pr_on(Some(step));
            });
            alerting.push(part.to_string());
        }
    }
    for n in 0..20 {
        tale.record_as(RecordAdd {
            url: Some(format!("https://github.com/acme/widgets/pull/{n}")),
            ..RecordAdd::new(
                Ulid::generate(),
                RecordKind::Pr,
                format!("{:r<70}", format!("PR {n} ")),
                RecordStage::Open,
            )
        });
    }
    let told = tale.room().index();

    let (text, json) = size(&told);
    assert!(text <= 8_000 && json <= 8_000, "{text} and {json}");
    let listed = ids_of(&told.1, "parts", "id");
    for id in &alerting {
        assert!(listed.contains(id), "{}", told.1);
    }
    assert_eq!(told.1["up_next"]["part"], listed[0], "{}", told.1);
    let counted: u64 = told.1["parts_left"]
        .as_object()
        .map(|left| left.values().filter_map(Value::as_u64).sum())
        .unwrap_or(0);
    assert_eq!(listed.len() as u64 + counted, 10, "{}", told.1);
}

#[test]
fn with_only_parts_and_long_titles_the_index_still_fits() {
    let mut tale = Tale::new();
    tale.agent();
    for n in 0..30 {
        tale.part(&format!("{:p<300}", format!("Part {n:02} ")), "dev_agent");
    }
    let told = tale.room().index();

    let (text, json) = size(&told);
    assert!(text <= 8_000 && json <= 8_000, "{text} and {json}");
    let listed = ids_of(&told.1, "parts", "id");
    let counted: u64 = told.1["parts_left"]
        .as_object()
        .map(|left| left.values().filter_map(Value::as_u64).sum())
        .unwrap_or(0);
    assert_eq!(listed.len() as u64 + counted, 30, "{}", told.1);
}

#[test]
fn naming_parts_in_the_fields_lists_the_closed_ones_too() {
    let (room, ids) = prepared();

    let (_, whole) = room
        .try_read(json!({}), &["parts".to_string()], Wanted::Index)
        .ok()
        .unwrap();

    assert!(
        ids_of(&whole, "parts", "id").contains(&ids[3].to_string()),
        "{whole}"
    );
    assert!(whole.get("parts_left").is_none(), "{whole}");
}

fn routine() -> Tale {
    let mut tale = Tale::new();
    if let Op::TaskAdd { d, .. } = &mut tale.log[0].op {
        d.repeat = Some(Repeat::done(Cadence {
            every: 1,
            unit: Unit::Day,
        }));
    }
    tale
}

fn next_turn(tale: &mut Tale) {
    let (before, id) = (tale.id, TaskId::from_parts(6, tale.log.len() as u128));
    tale.push(Op::TaskDone {
        id: before,
        filled: false,
    });
    tale.id = id;
    tale.push(Op::TaskAdd {
        id,
        d: TaskAdd {
            after: Some(before),
            ..TaskAdd::new("Ship it", "a0")
        },
    });
    tale.log.last_mut().unwrap().version = LAYERED_FROM;
}

#[test]
fn a_routine_turn_tells_where_it_stands_and_what_the_turn_before_left_open() {
    let mut tale = routine();
    tale.step("One");
    tale.pr("Left behind", RecordStage::Open);
    next_turn(&mut tale);
    tale.step("Again");
    let (told, whole) = tale.room().index();

    assert_eq!(
        (whole["turns"]["at"].as_u64(), whole["turns"]["of"].as_u64()),
        (Some(2), Some(2)),
        "{whole}"
    );
    assert_eq!(whole["turns"]["previous"]["status"], "done", "{whole}");
    assert_eq!(whole["turns"]["previous"]["open_prs"], 1);
    assert!(told.contains("Turn 2 of 2 of this routine"), "{told}");
}

#[test]
fn a_routine_turn_that_wrote_no_state_reads_the_one_of_an_earlier_turn_and_says_so() {
    let mut tale = routine();
    tale.step("One");
    let page = tisty_core::task_state::stated(
        &page_of(tale.id, "Everything ships."),
        "Waiting on legal.",
        "en",
    );
    tale.words(&page);
    let id = tale.id;
    tale.push(Op::TaskPaged {
        id,
        d: Paged {
            section: "State".into(),
            change: PageChange::Written,
        },
    });
    next_turn(&mut tale);
    tale.step("Again");
    let (told, whole) = tale.room().index();

    assert_eq!(whole["state"]["earlier_turn"], true, "{whole}");
    assert!(told.contains("from an earlier turn"), "{told}");
}

#[test]
fn a_closed_routine_turn_shows_no_state() {
    let mut tale = routine();
    tale.step("One");
    let page = tisty_core::task_state::stated(
        &page_of(tale.id, "Everything ships."),
        "Waiting on legal.",
        "en",
    );
    tale.words(&page);
    let id = tale.id;
    tale.push(Op::TaskPaged {
        id,
        d: Paged {
            section: "State".into(),
            change: PageChange::Written,
        },
    });
    tale.closed_with("Done.", None);
    let (_, whole) = tale.room().index();

    assert!(whole["state"].get("body").is_none(), "{whole}");
}

#[test]
fn a_step_an_agent_ticked_reads_as_ticked_by_an_agent() {
    let mut tale = Tale::filed_by_agent();
    let step = tale.step("Agent work");
    tale.push_as(
        "dev_agent",
        Op::StepDone {
            id: tale.id,
            d: StepRef { step },
        },
    );
    let own = tale.step("Mine");
    tale.push_as(
        "dev_agent",
        Op::StepDone {
            id: tale.id,
            d: StepRef { step: own },
        },
    );
    tale.push(Op::StepUndone {
        id: tale.id,
        d: StepRef { step: own },
    });
    tale.push(Op::StepDone {
        id: tale.id,
        d: StepRef { step: own },
    });
    let (told, whole) = tale.room().index();

    assert_eq!(line(&whole, "Agent work")["by_agent"], true, "{whole}");
    assert!(line(&whole, "Mine").get("by_agent").is_none(), "{whole}");
    assert!(told.contains("(ticked by an agent)"), "{told}");
}

#[test]
fn a_delivery_asked_for_without_the_journal_comes_with_its_words() {
    let room = closed_mother(true);
    let (told, whole) = room
        .try_read(json!({}), &["state".to_string()], Wanted::Index)
        .ok()
        .unwrap();

    assert_eq!(
        whole["finished"]["delivered"]["body"], "Shipped the lot.",
        "{whole}"
    );
    assert!(!told.contains("among the notes below"), "{told}");
}

#[test]
fn the_worst_closed_mother_stays_within_eight_thousand_characters() {
    let mut tale = Tale::new();
    tale.describe(&"d".repeat(3_000));
    for at in 0..12 {
        tale.step(&format!("Left {at} {}", "l".repeat(80)));
        let thrown = tale.step(&format!("Thrown {at} {}", "t".repeat(80)));
        tale.set_aside(thrown, &"why ".repeat(500));
    }
    tale.closed_with(
        &"shipped ".repeat(400),
        Some(Resolve::new(Ulid::generate())),
    );
    let (told, whole) = tale.built(true).index();

    assert!(told.chars().count() <= 8_000, "{}", told.chars().count());
    assert!(whole.to_string().chars().count() <= 8_000, "{whole}");
    assert_eq!(whole["finished"]["unticked_left"], 2, "{whole}");
    assert_eq!(whole["finished"]["discarded_left"], 2, "{whole}");
}

fn page_body(whole: &Value) -> &str {
    whole["page"]["body"].as_str().unwrap_or_default()
}

#[test]
fn a_step_page_on_a_routines_second_turn_reads_by_its_ref_and_in_full() {
    let mut tale = routine();
    let first = tale.id;
    tale.words(&page_of(first, ""));
    tale.step("Once");
    next_turn(&mut tale);
    let again = tale.step("Again");
    tale.page_under(
        first,
        again,
        "# Again

What the second turn found.
",
    );
    let room = tale.room();

    let (_, read) = room.reference(again);
    let (_, full) = room.read(Wanted::Full);

    assert!(
        page_body(&read).contains("What the second turn found."),
        "{read}"
    );
    let pages = full["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 1, "{full}");
    assert!(page_body(&pages[0]).contains("What the second turn found."));
}

#[test]
fn a_whole_holding_parts_still_reads_its_own_step_page_by_its_ref() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let own = tale.step("Plan it");
    tale.page(
        own,
        "# Plan it

The plan.
",
    );
    tale.part("Docs", "dev_me");
    let room = tale.room();

    let (_, read) = room.reference(own);

    assert!(page_body(&read).contains("The plan."), "{read}");
}

#[test]
fn a_part_reads_its_own_step_page_by_its_ref() {
    let mut tale = Tale::new();
    let part = tale.part("Docs", "dev_me");
    tale.log.last_mut().unwrap().version = LAYERED_FROM;
    tale.id = part;
    tale.words(&page_of(part, ""));
    let step = tale.step("Write the page");
    tale.page(
        step,
        "# Write the page

What the part wrote.
",
    );
    let room = tale.room();

    let (_, read) = room.reference(step);
    let (_, full) = room.read(Wanted::Full);

    assert!(page_body(&read).contains("What the part wrote."), "{read}");
    assert_eq!(full["pages"].as_array().map(Vec::len), Some(1), "{full}");
}

#[test]
fn the_id_of_a_note_of_a_part_read_on_the_mother_is_refused_naming_the_part() {
    let mut tale = Tale::new();
    tale.agent();
    let part = tale.part("A part", "dev_agent");
    let note = Ulid::generate();
    tale.on(part, |t| {
        let id = t.id;
        t.push(Op::TaskLog {
            id,
            d: LogAdd::new(note, "on the part"),
        });
    });
    let room = tale.room();

    let said = room.refused(Wanted::Ref(&note.to_string()));

    assert!(said.contains("on its part \"A part\""), "{said}");
    assert!(said.contains(&part.to_string()), "{said}");
}

// A part keeps its state on a page of its own; written after its steps it reads as current.
fn state_on(tale: &mut Tale, part: TaskId, state: &str) {
    tale.on(part, |t| {
        let page = tisty_core::task_state::stated(&page_of(t.id, "Ships."), state, "en");
        t.words(&page);
        let id = t.id;
        t.push(Op::TaskPaged {
            id,
            d: Paged {
                section: "State".into(),
                change: PageChange::Written,
            },
        });
    });
}

fn part_with_state(tale: &mut Tale, title: &str, state: &str, next: &str) -> TaskId {
    let part = tale.part(title, "dev_agent");
    tale.on(part, |t| {
        t.step(next);
    });
    state_on(tale, part, state);
    part
}

#[test]
fn an_open_part_line_says_its_state_and_its_own_step_up_next() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    let part = part_with_state(
        &mut tale,
        "Wired part",
        "Waiting on the schema review.\nSecond line stays out.",
        "Wire the schema",
    );
    let (told, whole) = tale.room().index();

    let one = &whole["parts"][0];
    assert_eq!(one["id"], part.to_string());
    assert_eq!(one["state"], "Waiting on the schema review.", "{whole}");
    assert!(one.get("state_old").is_none(), "{whole}");
    assert_eq!(one["next"]["text"], "Wire the schema", "{whole}");
    let step = one["next"]["ref"].as_str().unwrap();
    assert!(step.starts_with("s-"), "{whole}");
    assert!(
        told.contains("state: «Waiting on the schema review.»"),
        "{told}"
    );
    assert!(!told.contains("Second line"), "{told}");
    assert!(
        told.contains(&format!("next: {step} \"Wire the schema\"")),
        "{told}"
    );
    assert!(!told.contains("(old)"), "{told}");
}

#[test]
fn a_part_line_counts_its_key_notes_and_they_never_make_it_alert() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    let part = tale.part("Noted part", "dev_agent");
    tale.on(part, |t| {
        t.step("one");
        t.key_note("Decided: split it", None);
        t.key_note("Blocked: no key", None);
        t.note("plain", None);
    });
    let quiet = tale.part("Quiet part", "dev_agent");
    let (told, whole) = tale.room().index();

    let line = &whole["parts"][0];
    assert_eq!(line["id"], part.to_string(), "{whole}");
    assert_eq!(line["key"], 2, "{whole}");
    assert!(line.get("important").is_none(), "{whole}");
    assert!(line.get("failed").is_none(), "{whole}");
    assert!(told.contains("2 key note(s)"), "{told}");
    let other = &whole["parts"][1];
    assert_eq!(other["id"], quiet.to_string(), "{whole}");
    assert!(other.get("key").is_none(), "{whole}");
    assert!(!told.contains("1 key note"), "{told}");
}

#[test]
fn a_marked_note_of_a_mother_older_than_its_state_and_fifteen_notes_is_still_listed() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    let key = tale.key_note("Decided: one door only", None);
    for n in 0..15 {
        tale.note(&format!("noise {n}"), None);
    }
    let id = tale.id;
    state_on(&mut tale, id, "Waiting on the review.");
    let (told, whole) = tale.room().index();

    assert_eq!(whole["important"][0]["note"], key.to_string(), "{whole}");
    assert!(told.contains("Marked important:"), "{told}");
    assert!(told.contains("Decided: one door only"), "{told}");
}

#[test]
fn a_part_state_older_than_what_moved_since_reads_old() {
    let mut tale = Tale::new();
    tale.agent();
    let part = part_with_state(&mut tale, "Stale part", "Was waiting.", "First");
    tale.on(part, |t| {
        t.step("Added after the state");
    });
    let (told, whole) = tale.room().index();

    assert_eq!(whole["parts"][0]["state_old"], true, "{whole}");
    assert!(told.contains("state (old): «Was waiting.»"), "{told}");
}

#[test]
fn a_long_part_state_is_clipped_and_a_part_without_state_says_none() {
    let mut tale = Tale::new();
    tale.agent();
    let long = format!("{}TAIL", "w".repeat(300));
    part_with_state(&mut tale, "Wordy part", &long, "Do it");
    let bare = tale.part("Bare part", "dev_agent");
    tale.on(bare, |t| {
        t.step("Just a step");
    });
    let (told, whole) = tale.room().index();

    let parts = whole["parts"].as_array().unwrap();
    let wordy = parts
        .iter()
        .find(|one| one["title"] == "Wordy part")
        .unwrap();
    let state = wordy["state"].as_str().unwrap();
    assert!(state.chars().count() <= 121, "{}", state.chars().count());
    assert!(!state.contains("TAIL"), "{state}");
    let bare = parts
        .iter()
        .find(|one| one["title"] == "Bare part")
        .unwrap();
    assert!(
        bare.get("state").is_none() && bare.get("state_old").is_none(),
        "{bare}"
    );
    assert_eq!(bare["next"]["text"], "Just a step");
    assert!(!told.contains("TAIL"), "{told}");
}

#[test]
fn a_closed_part_gets_no_state_and_no_next() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    let part = part_with_state(&mut tale, "Shut part", "All shipped.", "Left step");
    tale.on(part, |t| {
        let id = t.id;
        t.push(Op::TaskDone { id, filled: false });
    });
    let room = tale.room();
    let (told, whole) = room.index();
    assert!(!told.contains("All shipped."), "{told}");
    assert!(!whole.to_string().contains("All shipped."), "{whole}");
    assert!(!told.contains("Left step"), "{told}");
    let (_, named) = room
        .try_read(json!({}), &["parts".to_string()], Wanted::Index)
        .ok()
        .unwrap();
    let shut = &named["parts"][0];
    assert_eq!(shut["title"], "Shut part", "{named}");
    assert!(
        shut.get("state").is_none() && shut.get("next").is_none(),
        "{named}"
    );
}

#[test]
fn many_parts_with_long_states_keep_the_index_within_budget_and_old_survives() {
    let mut tale = Tale::new();
    tale.agent();
    tale.describe(&"d".repeat(3_000));
    for n in 0..10 {
        tale.pr(&format!("{:p<90}", format!("PR {n} ")), RecordStage::Open);
    }
    tale.step("Own step");
    for n in 0..25 {
        let state = format!("{n:02} {}", "s".repeat(300));
        let part = part_with_state(
            &mut tale,
            &format!("{:t<60}", format!("Part {n:02} ")),
            &state,
            &format!("{:x<90}", format!("Step {n:02} ")),
        );
        if n % 2 == 0 {
            tale.on(part, |t| {
                t.step("Moved after");
            });
        }
    }
    let (told, whole) = tale.room().index();

    let (text, json) = size(&(told.clone(), whole.clone()));
    assert!(text <= 8_000, "the text is {text} characters");
    assert!(json <= 8_000, "the JSON is {json} characters");
    // Over budget the parts' next steps and state text went; each old state still says so.
    assert!(!told.contains("; next: s-"), "{told}");
    let old = told.matches("state (old)").count();
    assert!(old >= 10, "{old} old states in {told}");
    assert!(!told.contains("state: «"), "{told}");
    assert_eq!(whole["parts"][0]["state_old"], true, "{whole}");
    assert!(whole["parts"][0].get("next").is_none(), "{whole}");
}

#[test]
fn an_index_over_budget_narrows_the_part_line_next_then_state_then_its_text_before_open_parts() {
    let start = Shown {
        closed_records: 10,
        linked: 50,
        open_steps: 30,
        open_records: 30,
        open_parts: 30,
        ..EVERYTHING
    };
    let mut steps = Vec::new();
    let mut shown = start;
    while let Some(next) = narrower(shown) {
        steps.push(next);
        shown = next;
    }
    let at = |wanted: fn(&Shown) -> bool| steps.iter().position(wanted).unwrap();
    let linked = at(|one| one.linked == LINKED_AT_LEAST);
    let next = at(|one| !one.part_next);
    let narrow = at(|one| one.part_state_up_to == PART_STATE_NARROW);
    let text = at(|one| one.part_state_up_to == 0);
    let parts = at(|one| one.open_parts < 30);
    assert!(linked < next && next < narrow && narrow < text && text < parts);
    assert_eq!(steps[next].part_state_up_to, PART_STATE_UP_TO);
}

#[test]
fn a_delivery_cut_in_the_index_names_its_id_and_ref_brings_it_whole() {
    let mut tale = Tale::new();
    tale.step("One");
    let long = format!("{}END-OF-DELIVERY", "shipped ".repeat(400));
    tale.closed_with(&long, Some(Resolve::new(Ulid::generate())));
    let room = tale.built(true);

    let (told, whole) = room
        .try_read(json!({}), &["state".to_string()], Wanted::Index)
        .ok()
        .unwrap();

    let id = whole["finished"]["delivered"]["id"].as_str().unwrap();
    assert!(
        told.contains(&format!("(cut; `ref` \"{id}\" brings it whole)")),
        "{told}"
    );
    let (said, one) = room.read(Wanted::Ref(id));
    assert!(said.contains("END-OF-DELIVERY"), "{said}");
    assert_eq!(one["note"], id);
}

impl Tale {
    fn says_done(&mut self) {
        let (id, entry) = (self.id, Ulid::generate());
        self.push_as(
            "dev_agent",
            Op::TaskLog {
                id,
                d: LogAdd::new(entry, "done, I say"),
            },
        );
        self.push_as(
            "dev_agent",
            Op::TaskResolve {
                id,
                d: Resolve::new(entry).as_word(true),
            },
        );
    }
}

#[test]
fn a_part_said_done_with_a_branch_reads_so_from_its_mother() {
    let mut tale = Tale::new();
    tale.agent();
    let part = tale.part("Export part", "dev_agent");
    tale.on(part, |t| {
        t.branch("feat/export", RecordStage::Open);
        t.pr("Export it", RecordStage::Open);
        t.record(RecordKind::Issue, "Cut it", RecordStage::Open);
        t.says_done();
    });

    let (told, whole) = tale.room().index();

    assert!(
        told.contains(
            "said done, not published: 1 branch(es) with no PR, 1 open PR(s); 1 open issue(s); waiting on the person"
        ),
        "{told}"
    );
    assert!(!told.contains("said done, waiting on the person"), "{told}");
    assert!(told.contains("waiting on the person"), "{told}");
    assert_eq!(
        whole["parts"][0]["not_published"],
        json!({ "prs": 1, "issues": 0, "branches": 1 }),
        "{whole}"
    );
    assert_eq!(whole["parts"][0]["issues"], 1, "{whole}");
    assert_eq!(whole["parts"][0]["waiting"], "said done");
}

#[test]
fn a_part_said_done_with_only_an_issue_or_merged_records_has_no_not_published() {
    let mut tale = Tale::new();
    tale.agent();
    let part = tale.part("Export part", "dev_agent");
    tale.on(part, |t| {
        t.pr("Export it", RecordStage::Merged);
        t.record(RecordKind::Issue, "Cut it", RecordStage::Open);
        t.says_done();
    });

    let (told, whole) = tale.room().index();

    assert!(!told.contains("not published"), "{told}");
    assert!(told.contains("said done, waiting on the person"), "{told}");
    assert!(whole["parts"][0].get("not_published").is_none(), "{whole}");
}

#[test]
fn a_part_not_said_done_with_a_branch_has_no_not_published() {
    let mut tale = Tale::new();
    tale.agent();
    let part = tale.part("Export part", "dev_agent");
    tale.on(part, |t| {
        t.branch("feat/export", RecordStage::Open);
    });

    let (told, whole) = tale.room().index();

    assert!(!told.contains("not published"), "{told}");
    assert!(whole["parts"][0].get("not_published").is_none(), "{whole}");
}

#[test]
fn a_part_said_done_but_not_published_is_listed_when_the_rest_are_left_out() {
    let mut tale = Tale::new();
    tale.agent();
    for n in 0..40 {
        tale.part(&format!("{:p<60}", format!("Part {n} ")), "dev_agent");
    }
    let last = tale.part("Last part", "dev_agent");
    tale.on(last, |t| {
        t.branch("feat/last", RecordStage::Open);
        t.says_done();
    });

    let (told, whole) = tale.room().index();

    assert!(whole.get("parts_left").is_some(), "{whole}");
    let listed = ids_of(&whole, "parts", "id");
    assert!(listed.contains(&last.to_string()), "{whole}");
    assert!(
        told.contains("said done, not published: 1 branch(es) with no PR"),
        "{told}"
    );
}

#[test]
fn up_next_says_ticked_beside_an_own_step_a_failed_pull_request_raised_again() {
    let mut tale = Tale::new();
    let step = tale.step("Wire it");
    tale.done(step);
    tale.failed_pr_on(Some(step));
    let (told, whole) = tale.room().index();

    assert_eq!(whole["up_next"]["text"], "Wire it", "{whole}");
    assert_eq!(whole["up_next"]["why"], "failed pr", "{whole}");
    assert_eq!(whole["up_next"]["ticked"], true, "{whole}");
    assert!(told.contains("\"Wire it\" (ticked)"), "{told}");
}

#[test]
fn up_next_says_ticked_beside_the_step_of_a_part_a_failed_pull_request_raised_again() {
    let mut tale = Tale::new();
    tale.agent();
    tale.step("Own step");
    let part = tale.part("Alert part", "dev_agent");
    tale.on(part, |t| {
        let one = t.step("fix it");
        t.done(one);
        t.failed_pr_on(Some(one));
    });
    let (told, whole) = tale.room().index();

    assert_eq!(whole["up_next"]["part"], part.to_string(), "{whole}");
    assert_eq!(whole["up_next"]["why"], "failed pr", "{whole}");
    assert_eq!(whole["up_next"]["step"]["text"], "fix it", "{whole}");
    assert_eq!(whole["up_next"]["step"]["ticked"], true, "{whole}");
    assert!(whole["up_next"].get("ticked").is_none(), "{whole}");
    assert!(told.contains("\"fix it\" (ticked)"), "{told}");
    // The part's own line says it too, so its next step never reads as one left to tick.
    assert!(told.contains("next: "), "{told}");
    assert_eq!(whole["parts"][0]["next"]["ticked"], true, "{whole}");
    assert_eq!(told.matches("\"fix it\" (ticked)").count(), 2, "{told}");
}

#[test]
fn an_unticked_step_up_next_never_says_ticked() {
    let mut tale = Tale::new();
    let step = tale.step("Wire it");
    tale.failed_pr_on(Some(step));
    let (told, whole) = tale.room().index();

    assert!(whole["up_next"].get("ticked").is_none(), "{whole}");
    assert!(!told.contains("(ticked)"), "{told}");
}

fn mother_with_keys(marked: usize) -> (Room, Vec<(TaskId, Ulid)>) {
    let mut tale = Tale::new();
    tale.agent();
    let parts: Vec<TaskId> = (1..=3)
        .map(|n| tale.part(&format!("Part {n}"), "dev_agent"))
        .collect();
    let mut keys = Vec::new();
    for at in 0..marked {
        let part = parts[at % 3];
        let note = tale.on(part, |t| t.key_note(&format!("Decided {at}"), None));
        keys.push((part, note));
    }
    (tale.room(), keys)
}

#[test]
fn a_mother_lists_the_key_notes_of_its_parts_newest_first_with_part_and_note() {
    let (room, keys) = mother_with_keys(2);

    let (told, whole) = room.index();

    let listed = whole["parts_key_notes"].as_array().unwrap();
    assert_eq!(listed.len(), 2, "{whole}");
    assert_eq!(listed[0]["note"], keys[1].1.to_string(), "{whole}");
    assert_eq!(listed[0]["part"], keys[1].0.to_string(), "{whole}");
    assert_eq!(listed[1]["note"], keys[0].1.to_string(), "{whole}");
    assert!(whole.get("parts_key_notes_left").is_none(), "{whole}");
    assert!(told.contains("Key notes of its parts:"), "{told}");
    let (newer, older) = (
        told.find(&format!("note {} «Decided 1»", keys[1].1)),
        told.find(&format!("note {} «Decided 0»", keys[0].1)),
    );
    assert!(newer.unwrap() < older.unwrap(), "{told}");
    assert!(
        told.contains(&format!("- part {} · note {}", keys[1].0, keys[1].1)),
        "{told}"
    );
}

#[test]
fn twelve_key_notes_of_the_parts_list_ten_and_count_two() {
    let (room, _) = mother_with_keys(12);

    let (told, whole) = room.index();

    assert_eq!(whole["parts_key_notes"].as_array().unwrap().len(), 10);
    assert_eq!(whole["parts_key_notes_left"], 2, "{whole}");
    assert!(
        told.contains("2 key note(s) of its parts not listed"),
        "{told}"
    );
}

#[test]
fn a_replaced_key_note_of_a_part_is_named_by_the_note_replacing_it() {
    let mut tale = Tale::new();
    tale.agent();
    let part = tale.part("Part", "dev_agent");
    let (old, newer) = tale.on(part, |t| {
        let old = t.key_note("Blocked on the schema", None);
        (old, t.replacing(old, "Unblocked: schema landed"))
    });
    let room = tale.room();

    let (told, whole) = room.index();

    let listed = &whole["parts_key_notes"][0];
    assert_eq!(listed["note"], newer.to_string(), "{whole}");
    assert_eq!(listed["replaced"], old.to_string(), "{whole}");
    assert_eq!(listed["text"], "Unblocked: schema landed");
    assert!(told.contains("Unblocked: schema landed"), "{told}");
    assert!(!told.contains("Blocked on the schema"), "{told}");
}
