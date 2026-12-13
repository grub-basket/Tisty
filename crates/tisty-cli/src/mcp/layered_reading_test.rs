use super::*;
use tisty_core::event::{
    Body, DeviceId, DocAdd, Event, LAYERED_FROM, LogAdd, Mark, Op, PageChange, Paged, RecordAdd,
    StepAdd, StepDrop, StepRef, TaskAdd,
};
use tisty_core::model::TaskId;
use ulid::Ulid;

// After the date a task may be written on by anyone, as the core's own tests stamp theirs.
const AFTER_ANY_TASK: i64 = 1_794_441_600;

struct Tale {
    log: Vec<Event>,
    id: TaskId,
    files: Vec<(String, String)>,
    words: Option<(Ulid, u32)>,
}

impl Tale {
    fn new() -> Self {
        let mut tale = Self {
            log: Vec::new(),
            id: TaskId::from_parts(5, 5),
            files: Vec::new(),
            words: None,
        };
        let id = tale.id;
        tale.push(Op::TaskAdd {
            id,
            d: TaskAdd::new("Ship it", "a0"),
        });
        tale
    }

    fn push(&mut self, op: Op) {
        self.push_as("dev_me", op);
    }

    fn push_as(&mut self, device: &str, op: Op) {
        let at = AFTER_ANY_TASK + self.log.len() as i64;
        self.log.push(Event::new(
            DeviceId(device.into()),
            jiff::Timestamp::from_second(at).unwrap(),
            op,
        ));
    }

    fn step(&mut self, text: &str) -> Ulid {
        let step = Ulid::generate();
        let order = format!("a{:05}", self.log.len());
        self.push(Op::StepAdd {
            id: self.id,
            d: StepAdd {
                step,
                text: text.into(),
                order,
            },
        });
        step
    }

    fn done(&mut self, step: Ulid) {
        self.push(Op::StepDone {
            id: self.id,
            d: StepRef { step },
        });
    }

    fn said(&mut self, step: Ulid) {
        self.push(Op::StepSaid {
            id: self.id,
            d: StepRef { step },
        });
    }

    fn set_aside(&mut self, step: Ulid, why: &str) {
        self.push(Op::StepDrop {
            id: self.id,
            d: StepDrop::new(step, why),
        });
    }

    fn mark(&mut self, target: Ulid) {
        self.push(Op::TaskMark {
            id: self.id,
            d: Mark::new(target, true),
        });
    }

    fn note(&mut self, body: &str, step: Option<Ulid>) {
        self.push(Op::TaskLog {
            id: self.id,
            d: LogAdd::new(Ulid::generate(), body).on_step(step),
        });
    }

    /// A note written and marked important at once, as `task_note` with `important` does.
    fn key_note(&mut self, body: &str, step: Option<Ulid>) -> Ulid {
        let note = Ulid::generate();
        self.push(Op::TaskLog {
            id: self.id,
            d: LogAdd::new(note, body).on_step(step),
        });
        self.mark(note);
        note
    }

    fn replacing(&mut self, old: Ulid, body: &str) -> Ulid {
        let newer = Ulid::generate();
        self.push(Op::TaskLog {
            id: self.id,
            d: LogAdd {
                replaces: Some(old),
                ..LogAdd::new(newer, body)
            },
        });
        newer
    }

    fn describe(&mut self, body: &str) {
        self.push(Op::TaskDescribe {
            id: self.id,
            d: Body {
                body: Some(body.into()),
            },
        });
    }

    fn record(&mut self, kind: RecordKind, title: &str, stage: RecordStage) -> Ulid {
        let record = Ulid::generate();
        self.record_as(RecordAdd::new(record, kind, title, stage));
        record
    }

    fn record_as(&mut self, d: RecordAdd) {
        self.push(Op::TaskRecord { id: self.id, d });
    }

    fn pr(&mut self, title: &str, stage: RecordStage) -> Ulid {
        let record = Ulid::generate();
        self.record_as(RecordAdd {
            url: Some(format!("https://github.com/o/r/pull/{}", self.log.len())),
            ..RecordAdd::new(record, RecordKind::Pr, title, stage)
        });
        record
    }

    /// A pull request record with no link yet: a branch.
    fn branch(&mut self, title: &str, stage: RecordStage) -> Ulid {
        self.record(RecordKind::Pr, title, stage)
    }

    fn words(&mut self, body: &str) {
        let (id, file) = (
            tisty_core::task_docs::id_at(self.id, 1),
            tisty_core::task_docs::file_at(self.id, 1),
        );
        self.files.push((file.clone(), body.into()));
        self.words = Some((id, 1));
        self.push(Op::DocAdd {
            id,
            d: DocAdd {
                file,
                order: "a0".into(),
                task_of: Some(self.id),
                ..DocAdd::default()
            },
        });
    }

    fn page(&mut self, step: Ulid, body: &str) {
        self.page_under(self.id, step, body);
    }

    fn page_under(&mut self, owner: TaskId, step: Ulid, body: &str) {
        let (under, turn) = self.words.expect("the task's words come before its pages");
        let file = tisty_core::step_pages::step_file_at(owner, 1, step, turn);
        self.files.push((file.clone(), body.into()));
        self.push(Op::DocAdd {
            id: tisty_core::step_pages::step_id_at(under, step, turn),
            d: DocAdd {
                file,
                order: "a0".into(),
                page_of: Some(under),
                step_of: Some(step),
                ..DocAdd::default()
            },
        });
        self.push(Op::TaskPaged {
            id: self.id,
            d: Paged {
                section: tisty_core::paged::step_section(step),
                change: PageChange::Added,
            },
        });
    }

    fn room(self) -> Room {
        self.built(true)
    }

    fn built(mut self, layered: bool) -> Room {
        if layered {
            if let Some(first) = self
                .log
                .iter_mut()
                .find(|one| matches!(one.op, Op::TaskAdd { .. }))
            {
                first.version = LAYERED_FROM;
            }
        } else {
            for one in &mut self.log {
                one.version = one.version.min(LAYERED_FROM - 1);
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"), dir.path().join("config"));
        for (file, body) in &self.files {
            tisty_core::docs::create_named(&paths.docs(), file, body).unwrap();
        }
        let mut store = Store::open(paths.store(), DeviceId("dev_me".into())).unwrap();
        // The trail and the corrections read the log from the store, so it holds the tale too.
        for one in &self.log {
            store.append_event(one).unwrap();
        }
        let state = State::replay(&self.log);
        assert_eq!(state.tasks[&self.id].layered, layered);
        Room {
            _dir: dir,
            paths,
            store,
            state,
            id: self.id,
        }
    }
}

struct Room {
    _dir: tempfile::TempDir,
    paths: Paths,
    store: Store,
    state: State,
    id: TaskId,
}

impl Room {
    fn task(&self) -> &Task {
        &self.state.tasks[&self.id]
    }

    fn try_read(
        &self,
        args: Value,
        asked: &[String],
        wanted: Wanted,
    ) -> Result<(String, Value), Refused> {
        let reading = Reading {
            paths: &self.paths,
            state: &self.state,
            store: &self.store,
            task: self.task(),
            brief: super::super::looking::brief(
                self.task(),
                &self.state,
                jiff::civil::date(2026, 12, 7),
            ),
            asked,
            log: Default::default(),
            story: Default::default(),
        };
        read(&reading, &args, wanted)
    }

    fn read(&self, wanted: Wanted) -> (String, Value) {
        self.try_read(json!({}), &[], wanted).ok().unwrap()
    }

    fn index(&self) -> (String, Value) {
        self.read(Wanted::Index)
    }

    fn reference(&self, step: Ulid) -> (String, Value) {
        let said = Refs::of(self.task()).of_id(step);
        self.read(Wanted::Ref(&said))
    }

    fn refused(&self, wanted: Wanted) -> String {
        match self.try_read(json!({}), &[], wanted) {
            Err(Refused::Tool(said)) => said,
            Err(_) => panic!("refused another way"),
            Ok(_) => panic!("it was not refused"),
        }
    }
}

fn line<'a>(whole: &'a Value, text: &str) -> &'a Value {
    whole["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["text"] == text)
        .unwrap_or_else(|| panic!("no step {text:?} in {whole}"))
}

fn titles(whole: &Value, key: &str) -> Vec<String> {
    whole[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["title"].as_str().unwrap().to_string())
        .collect()
}

fn size(told: &(String, Value)) -> (usize, usize) {
    (told.0.chars().count(), told.1.to_string().chars().count())
}

fn page_of(tale_id: TaskId, extra: &str) -> String {
    format!(
        "---\ntask: {tale_id}\n---\n\n## Description\n\n## Done when\n\n<!-- How you will know. -->\n\n{extra}\n\n## Steps\n\n## Notes\n"
    )
}

#[test]
fn each_step_reads_in_its_stage_and_a_discarded_one_carries_its_why() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    let doing = tale.step("Build it");
    tale.note("Started", Some(doing));
    let ticked = tale.step("Test it");
    tale.done(ticked);
    let said = tale.step("Ask them");
    tale.said(said);
    let skipped = tale.step("Skip it");
    tale.set_aside(skipped, "Out of scope");
    let room = tale.room();

    let (told, whole) = room.index();

    for (text, stage) in [
        ("Plan it", "todo"),
        ("Build it", "doing"),
        ("Test it", "done"),
        ("Ask them", "said"),
        ("Skip it", "discarded"),
    ] {
        assert_eq!(line(&whole, text)["stage"], stage, "{text}");
    }
    assert_eq!(line(&whole, "Skip it")["why"], "Out of scope");
    assert!(line(&whole, "Plan it").get("why").is_none());
    assert!(whole.get("steps_left").is_none(), "{whole}");
    assert!(
        told.contains("[discarded] Skip it — discarded: Out of scope"),
        "{told}"
    );
    assert_eq!(whole["title"], "Ship it");
}

#[test]
fn a_step_tells_its_notes_pages_and_open_records_apart() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let step = tale.step("Build it");
    tale.note("One", Some(step));
    tale.note("Two", Some(step));
    tale.page(step, "# Build it\n");
    let open = RecordAdd {
        step: Some(step),
        url: Some("https://github.com/o/r/pull/1".into()),
        ..RecordAdd::new(Ulid::generate(), RecordKind::Pr, "Build", RecordStage::Open)
    };
    tale.record_as(open);
    let merged = RecordAdd {
        step: Some(step),
        url: Some("https://github.com/o/r/pull/2".into()),
        ..RecordAdd::new(Ulid::generate(), RecordKind::Pr, "Old", RecordStage::Merged)
    };
    tale.record_as(merged);
    let room = tale.room();

    let (_, whole) = room.index();

    let one = line(&whole, "Build it");
    assert_eq!(one["notes"], 2);
    assert_eq!(one["page"], true);
    assert_eq!(one["prs"], 1);
}

#[test]
fn pull_requests_read_failed_first_then_open_fixed_and_the_closed_last() {
    let mut tale = Tale::new();
    tale.pr("Merged one", RecordStage::Merged);
    tale.pr("Open one", RecordStage::Open);
    tale.pr("Dropped one", RecordStage::Discarded);
    tale.pr("Failed one", RecordStage::Failed);
    tale.pr("Fixed one", RecordStage::Fixed);
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(
        titles(&whole, "prs"),
        [
            "Failed one",
            "Open one",
            "Fixed one",
            "Merged one",
            "Dropped one"
        ]
    );
    assert_eq!(whole["prs"][0]["stage"], "failed");
    assert_eq!(whole["prs"][4]["stage"], "discarded");
    assert!(told.contains("Pull requests, 3 open of 5"), "{told}");
    assert!(whole.get("prs_closed").is_none());
}

#[test]
fn a_pull_request_moved_open_failed_fixed_reads_as_failed_before_and_still_open() {
    let mut tale = Tale::new();
    let pr = tale.pr("Export", RecordStage::Open);
    for stage in [RecordStage::Failed, RecordStage::Fixed] {
        tale.push(Op::RecordStage {
            id: tale.id,
            d: tisty_core::event::Restage {
                record: pr,
                stage,
                why: None,
                branch: None,
                commit: None,
            },
        });
    }
    tale.branch("Side", RecordStage::Fixed);

    let (told, whole) = tale.room().index();

    assert!(
        told.contains("[fixed (failed before, open)] Export"),
        "{told}"
    );
    assert!(told.contains("[fixed, branch, no PR] Side"), "{told}");
    let export = whole["prs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["title"] == "Export")
        .unwrap();
    assert_eq!(export["stage"], "fixed", "{whole}");
}

#[test]
fn the_index_tells_a_record_without_a_link_as_a_branch_never_as_an_open_pull_request() {
    let mut tale = Tale::new();
    let step = tale.step("Build it");
    let branch = RecordAdd {
        step: Some(step),
        branch: Some("feat/export".into()),
        ..RecordAdd::new(
            Ulid::generate(),
            RecordKind::Pr,
            "Export",
            RecordStage::Open,
        )
    };
    tale.record_as(branch);
    tale.branch("Broken", RecordStage::Failed);
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(told.contains("[branch, no PR] Export"), "{told}");
    assert!(told.contains("branch `feat/export`"), "{told}");
    assert!(told.contains("[failed, branch, no PR] Broken"), "{told}");
    assert!(
        told.contains("Pull requests: branches with no pull request yet, 2 open of 2:"),
        "{told}"
    );
    assert!(!told.contains("[open]"), "{told}");
    assert!(!told.contains("open PR(s)"), "{told}");
    assert!(told.contains("1 branch(es) with no PR"), "{told}");
    assert_eq!(whole["prs"][0]["published"], "branch", "{whole}");
    assert_eq!(whole["branches_open"], 2, "{whole}");
    let one = line(&whole, "Build it");
    assert_eq!(one["branches"], 1, "{whole}");
    assert!(one.get("prs").is_none(), "{whole}");
}

#[test]
fn the_index_counts_branches_apart_from_open_pull_requests() {
    let mut tale = Tale::new();
    tale.pr("Linked", RecordStage::Open);
    tale.branch("Not yet", RecordStage::Open);
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(
        told.contains(
            "Pull requests, 1 open of 1; branches with no pull request yet, 1 open of 1:"
        ),
        "{told}"
    );
    assert!(told.contains("[open] Linked"), "{told}");
    assert!(told.contains("[branch, no PR] Not yet"), "{told}");
    let linked = whole["prs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["title"] == "Linked")
        .unwrap();
    assert!(linked.get("published").is_none(), "{whole}");
}

#[test]
fn a_pending_item_reads_among_the_issues_and_says_what_it_is() {
    let mut tale = Tale::new();
    tale.record(RecordKind::Issue, "A bug", RecordStage::Open);
    tale.record(RecordKind::Pending, "Call Ana", RecordStage::Open);
    tale.pr("A PR", RecordStage::Open);
    let room = tale.room();

    let (_, whole) = room.index();

    let issues = whole["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 2, "{whole}");
    let find = |title: &str| issues.iter().find(|one| one["title"] == title).unwrap();
    assert_eq!(find("Call Ana")["kind"], "pending");
    assert!(find("A bug").get("kind").is_none());
    assert_eq!(titles(&whole, "prs"), ["A PR"]);
}

#[test]
fn what_is_marked_important_is_listed_and_flagged_on_its_line() {
    let mut tale = Tale::new();
    let step = tale.step("Careful one");
    tale.step("Plain one");
    let pr = tale.pr("Key PR", RecordStage::Open);
    tale.mark(step);
    tale.mark(pr);
    let room = tale.room();

    let (told, whole) = room.index();

    let marked = whole["important"].as_array().unwrap();
    assert_eq!(marked.len(), 2, "{whole}");
    let texts: Vec<&str> = marked
        .iter()
        .map(|one| one["text"].as_str().unwrap())
        .collect();
    assert!(
        texts.contains(&"Careful one") && texts.contains(&"Key PR"),
        "{texts:?}"
    );
    assert_eq!(line(&whole, "Careful one")["important"], true);
    assert!(line(&whole, "Plain one").get("important").is_none());
    assert_eq!(whole["prs"][0]["important"], true);
    assert!(told.contains("Marked important:"), "{told}");
}

#[test]
fn a_marked_note_is_listed_by_its_id_and_first_line_with_when_and_who() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    let note = tale.key_note("\n Decided: keep the cache\nbecause it is cheap", None);
    tale.note("a plain one", None);
    let room = tale.room();

    let (told, whole) = room.index();

    let listed = whole["important"].as_array().unwrap();
    assert_eq!(listed.len(), 1, "{whole}");
    assert_eq!(listed[0]["note"], note.to_string(), "{whole}");
    assert_eq!(listed[0]["text"], "Decided: keep the cache", "{whole}");
    assert!(listed[0]["at"].is_string(), "{whole}");
    assert!(listed[0].get("replaced").is_none(), "{whole}");
    assert!(listed[0].get("ref").is_none(), "{whole}");
    assert!(told.contains("Marked important:"), "{told}");
    assert!(
        told.contains(&format!("- note {note} «Decided: keep the cache» (")),
        "{told}"
    );
    let marked = told.split("Marked important:").nth(1).unwrap();
    let marked = marked
        .split("(`ref` with a note's id opens it whole.)")
        .next();
    assert!(!marked.unwrap().contains("because it is cheap"), "{told}");
    assert!(
        told.contains("(`ref` with a note's id opens it whole.)"),
        "{told}"
    );
}

#[test]
fn a_marked_note_first_line_is_cut_at_two_hundred_characters() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    tale.key_note(&"w".repeat(500), None);
    let room = tale.room();

    let (_, whole) = room.index();

    let text = whole["important"][0]["text"].as_str().unwrap();
    assert!(
        text.chars().count() <= 205,
        "{} chars",
        text.chars().count()
    );
    assert!(text.starts_with(&"w".repeat(190)), "{text}");
}

#[test]
fn with_no_marked_note_the_index_offers_no_ref_hint() {
    let mut tale = Tale::new();
    let step = tale.step("Plan it");
    tale.mark(step);
    tale.note("plain", None);
    let room = tale.room();

    let (told, _) = room.index();

    assert!(told.contains("Marked important:"), "{told}");
    assert!(!told.contains("opens it whole"), "{told}");
}

#[test]
fn a_marked_note_replaced_since_is_listed_by_the_note_that_replaced_it() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    let old = tale.key_note("Blocked on the schema", None);
    let newer = tale.replacing(old, "Unblocked: schema landed\nrest");
    let room = tale.room();

    let (told, whole) = room.index();

    let listed = whole["important"].as_array().unwrap();
    assert_eq!(listed.len(), 1, "{whole}");
    assert_eq!(listed[0]["note"], newer.to_string(), "{whole}");
    assert_eq!(listed[0]["text"], "Unblocked: schema landed", "{whole}");
    assert_eq!(listed[0]["replaced"], old.to_string(), "{whole}");
    assert!(
        told.contains(&format!("- note {newer} «Unblocked: schema landed» (")),
        "{told}"
    );
    assert!(
        told.contains(&format!("replaced; it marked note {old}")),
        "{told}"
    );
    assert!(!told.contains("Blocked on the schema"), "{told}");
}

#[test]
fn a_marked_note_older_than_fifteen_later_notes_still_shows_in_the_index() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    let key = tale.key_note("Decided: ship on friday", None);
    for n in 0..15 {
        tale.note(&format!("noise {n}"), None);
    }
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(whole["important"][0]["note"], key.to_string(), "{whole}");
    assert!(told.contains("Decided: ship on friday"), "{told}");
    let listed = told
        .split("Marked important:")
        .nth(1)
        .expect("a marked list");
    assert!(listed.contains(&format!("note {key}")), "{told}");
}

#[test]
fn a_step_line_counts_the_marked_notes_on_it_as_key() {
    let mut tale = Tale::new();
    let step = tale.step("Build it");
    tale.step("Plain one");
    tale.key_note("Decided: split it", Some(step));
    tale.key_note("Blocked: no key", Some(step));
    tale.note("just a note", Some(step));
    let room = tale.room();

    let (told, whole) = room.index();

    let one = line(&whole, "Build it");
    assert_eq!(one["notes"], 3, "{whole}");
    assert_eq!(one["key"], 2, "{whole}");
    assert!(line(&whole, "Plain one").get("key").is_none(), "{whole}");
    assert!(told.contains("2 key"), "{told}");
}

#[test]
fn a_marked_note_never_moves_up_next_nor_makes_a_step_important() {
    let mut tale = Tale::new();
    tale.step("One");
    tale.step("Two");
    tale.key_note("Decided", None);
    let room = tale.room();

    let (_, whole) = room.index();

    assert_eq!(whole["up_next"]["text"], "One", "{whole}");
    assert_eq!(whole["up_next"]["why"], "todo", "{whole}");
    assert!(line(&whole, "One").get("important").is_none(), "{whole}");
    assert!(line(&whole, "Two").get("important").is_none(), "{whole}");
}

#[test]
fn the_journal_holds_the_notes_of_the_task_and_never_those_on_a_step() {
    let mut tale = Tale::new();
    let step = tale.step("Build it");
    tale.note("On the step", Some(step));
    tale.note("On the task", None);
    let room = tale.room();

    let (told, whole) = room.index();

    let journal = whole["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 1, "{whole}");
    assert_eq!(journal[0]["body"], "On the task");
    assert!(!told.contains("On the step"), "{told}");
}

#[test]
fn a_long_description_is_cut_and_the_field_brings_it_whole() {
    let mut tale = Tale::new();
    tale.describe(&"d".repeat(1_500));
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(whole["description_cut"], true);
    assert!(whole["description"].as_str().unwrap().chars().count() <= 1_001);
    assert!(told.contains("fields: [\"description\"]"), "{told}");

    let asked = ["description".to_string()];
    let (_, whole) = room
        .try_read(json!({}), &asked, Wanted::Index)
        .ok()
        .unwrap();

    assert_eq!(
        whole["description"].as_str().unwrap().chars().count(),
        1_500
    );
    assert!(whole.get("description_cut").is_none());
}

#[test]
fn a_short_description_is_told_as_it_is() {
    let mut tale = Tale::new();
    tale.describe("Ship the export.");
    let room = tale.room();

    let (_, whole) = room.index();

    assert_eq!(whole["description"], "Ship the export.");
    assert!(whole.get("description_cut").is_none());
}

#[test]
fn what_the_page_says_it_is_ready_when_is_told_and_its_hint_is_not() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, "All the tests pass."));
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(whole["done_when"], "All the tests pass.");
    assert!(told.contains("Ready when:\nAll the tests pass."), "{told}");
    assert_eq!(
        whole["document"]["file"],
        tisty_core::task_docs::file_at(room.id, 1)
    );
    assert!(whole["document"]["print"].is_string(), "{whole}");
}

#[test]
fn a_page_with_nothing_under_ready_when_tells_none() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let room = tale.room();

    let (_, whole) = room.index();

    assert!(whole.get("done_when").is_none(), "{whole}");
}

#[test]
fn a_task_without_a_page_tells_no_document() {
    let room = Tale::new().room();

    let (_, whole) = room.index();

    assert!(whole.get("document").is_none());
    assert!(whole.get("steps").is_none());
}

#[test]
fn the_worst_index_stays_within_eight_thousand_characters_and_never_cuts_the_state() {
    // A served index always knows its client, so the writers are named as an assistant, not as
    // you; set here, the count no longer hangs on which test named the client first.
    super::super::jsonrpc::speaking_as("claude-code");
    let mut tale = Tale::new();
    tale.describe(&"d".repeat(5_000));
    let state = format!("{}END-OF-STATE", "s".repeat(2_980));
    let base = tisty_core::task_state::stated(&page_of(tale.id, "Everything ships."), &state, "en");
    tale.words(&base);
    for n in 0..200 {
        let text = format!("{:w<100}", format!("Step {n:03} "));
        let step = tale.step(&text);
        match n % 10 {
            0..=2 => tale.done(step),
            3..=4 => tale.set_aside(step, "Not needed any more, the plan moved on"),
            _ => {}
        }
    }
    for n in 0..20 {
        let stage = match n {
            0..=7 => RecordStage::Merged,
            8..=13 => RecordStage::Open,
            14..=16 => RecordStage::Failed,
            _ => RecordStage::Fixed,
        };
        tale.record_as(RecordAdd {
            url: Some(format!("https://github.com/acme/widgets/pull/{n}")),
            why: Some("Waits on a review of the schema".into()),
            ..RecordAdd::new(
                Ulid::generate(),
                RecordKind::Pr,
                format!("{:p<70}", format!("PR {n} ")),
                stage,
            )
        });
    }
    let room = tale.room();

    let told = room.index();

    let (text, json) = size(&told);
    assert!(text <= 8_000, "the text is {text} characters");
    assert!(json <= 8_000, "the JSON is {json} characters");
    let whole = &told.1;
    let open = whole["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| matches!(one["stage"].as_str(), Some("todo" | "doing")))
        .count();
    assert!((1..=25).contains(&open), "{open} open steps listed");
    assert!(whole["steps_left"].is_object(), "{whole}");
    assert!(whole["steps_left"]["open"].as_u64().unwrap() > 0);
    let body = whole["state"]["body"].as_str().unwrap();
    assert!(body.contains("END-OF-STATE"), "the state was cut");
    assert!(whole["state"].get("cut").is_none());
}

#[test]
fn an_index_that_fits_lists_every_step_and_cuts_nothing() {
    let mut tale = Tale::new();
    for n in 0..30 {
        let step = tale.step(&format!("Step {n}"));
        if n % 3 == 0 {
            tale.done(step);
        }
    }
    let room = tale.room();

    let (_, whole) = room.index();

    assert_eq!(whole["steps"].as_array().unwrap().len(), 30);
    assert!(whole.get("steps_left").is_none());
}

#[test]
fn more_than_twenty_five_open_steps_list_the_first_twenty_five_and_count_the_rest() {
    let mut tale = Tale::new();
    for n in 0..40 {
        tale.step(&format!("Step {n:02}"));
    }
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(whole["steps"].as_array().unwrap().len(), 25);
    assert_eq!(whole["steps"][0]["text"], "Step 00");
    assert_eq!(whole["steps_left"]["open"], 15);
    assert!(told.contains("15 open not listed here"), "{told}");
}

#[test]
fn a_step_with_a_page_under_twelve_thousand_characters_reads_whole() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let step = tale.step("Build it");
    let body = "x".repeat(11_900);
    tale.page(step, &body);
    let room = tale.room();

    let held = room.state.step_page(room.id, step).expect("no kept page");
    let read = tisty_core::docs::read(&room.paths.docs(), &held.file);
    assert!(read.is_ok(), "{:?} {}", read.err(), held.file);
    let (told, whole) = room.reference(step);

    assert_eq!(whole["page"]["body"].as_str().unwrap().trim_end(), body);
    assert!(whole["page"].get("whole").is_none());
    assert_eq!(whole["text"], "Build it");
    assert_eq!(whole["id"], room.id.to_string());
    assert!(told.starts_with("On "), "{told}");
}

#[test]
fn a_step_with_a_longer_page_reads_its_outline_and_not_its_body() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let step = tale.step("Build it");
    let body = format!(
        "# Build it\n\n## First\n\n{}\n\n## Second\n\nend\n",
        "x".repeat(12_100)
    );
    tale.page(step, &body);
    let room = tale.room();

    let (told, whole) = room.reference(step);

    assert_eq!(whole["page"]["whole"], false);
    assert!(whole["page"].get("body").is_none());
    assert!(
        whole["page"]["outline"]
            .as_array()
            .is_some_and(|all| !all.is_empty())
    );
    assert!(told.contains("sections rather than the whole"), "{told}");
}

#[test]
fn a_todo_step_without_a_page_still_answers_with_its_line() {
    let mut tale = Tale::new();
    let step = tale.step("Plan it");
    let room = tale.room();

    let (told, whole) = room.reference(step);

    assert_eq!(whole["text"], "Plan it");
    assert_eq!(whole["stage"], "todo");
    assert_eq!(whole["page"]["made"], false);
    assert!(whole["page"]["file"].is_string());
    assert!(whole.get("records").is_none());
    assert!(told.contains("Plan it"), "{told}");
}

#[test]
fn a_step_answers_with_its_records_and_its_own_notes_only() {
    let mut tale = Tale::new();
    let step = tale.step("Build it");
    tale.step("Other");
    tale.note("On the step", Some(step));
    tale.note("On the task", None);
    tale.record_as(RecordAdd {
        step: Some(step),
        url: Some("https://github.com/acme/widgets/pull/9".into()),
        ..RecordAdd::new(
            Ulid::generate(),
            RecordKind::Pr,
            "Build it",
            RecordStage::Open,
        )
    });
    let room = tale.room();

    let (told, whole) = room.reference(step);

    assert_eq!(whole["stage"], "doing");
    assert_eq!(whole["records"].as_array().unwrap().len(), 1);
    assert_eq!(whole["records"][0]["kind"], "pr");
    let journal = whole["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 1, "{whole}");
    assert_eq!(journal[0]["body"], "On the step");
    assert!(!told.contains("On the task"), "{told}");
}

#[test]
fn a_discarded_step_read_alone_says_why_and_when() {
    let mut tale = Tale::new();
    let step = tale.step("Skip it");
    tale.set_aside(step, "Out of scope");
    let room = tale.room();

    let (_, whole) = room.reference(step);

    assert_eq!(whole["stage"], "discarded");
    assert_eq!(whole["why"], "Out of scope");
    assert!(whole["discarded"].is_string(), "{whole}");
}

#[test]
fn a_record_read_alone_tells_all_it_holds() {
    let mut tale = Tale::new();
    let step = tale.step("Build it");
    let record = Ulid::generate();
    tale.record_as(RecordAdd {
        step: Some(step),
        url: Some("https://github.com/acme/widgets/pull/9".into()),
        why: Some("Needs the schema".into()),
        repo: Some("acme/widgets".into()),
        branch: Some("feat/export".into()),
        commit: Some("abc1234".into()),
        ..RecordAdd::new(
            record,
            RecordKind::Pr,
            "Build the export",
            RecordStage::Failed,
        )
    });
    let room = tale.room();
    let refs = Refs::of(room.task());

    let (told, whole) = room.read(Wanted::Ref(&refs.of_id(record)));

    for (key, said) in [
        ("kind", "pr"),
        ("title", "Build the export"),
        ("stage", "failed"),
        ("why", "Needs the schema"),
        ("url", "https://github.com/acme/widgets/pull/9"),
        ("repo", "acme/widgets"),
        ("branch", "feat/export"),
        ("commit", "abc1234"),
    ] {
        assert_eq!(whole[key], said, "{key}: {whole}");
    }
    assert_eq!(whole["step"], refs.of_id(step));
    assert!(whole["at"].is_string(), "{whole}");
    assert!(told.contains("commit abc1234"), "{told}");
}

#[test]
fn a_ref_nobody_goes_by_is_refused_and_the_index_is_pointed_to() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    let room = tale.room();

    let said = room.refused(Wanted::Ref("s-zzzzzz"));

    assert!(said.contains("\"s-zzzzzz\""), "{said}");
    assert!(said.contains("its index lists each"), "{said}");
}

#[test]
fn a_ref_is_read_in_any_case() {
    let mut tale = Tale::new();
    let step = tale.step("Plan it");
    let room = tale.room();
    let said = Refs::of(room.task()).of_id(step).to_ascii_uppercase();

    let (_, whole) = room.read(Wanted::Ref(&said));

    assert_eq!(whole["text"], "Plan it");
}

#[test]
fn a_full_read_lists_every_step_and_brings_the_page_of_each_kept_one() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let mut first = None;
    for n in 0..40 {
        let step = tale.step(&format!("Step {n:02}"));
        first.get_or_insert(step);
        if n % 4 == 0 {
            tale.done(step);
        }
    }
    let kept = first.unwrap();
    tale.page(kept, "# Step 00\n\nThe whole story.\n");
    let room = tale.room();

    let (told, whole) = room.read(Wanted::Full);

    assert_eq!(whole["steps"].as_array().unwrap().len(), 40);
    assert!(whole.get("steps_left").is_none());
    let pages = whole["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0]["text"], "Step 00");
    assert!(
        pages[0]["page"]["body"]
            .as_str()
            .unwrap()
            .contains("The whole story.")
    );
    assert!(whole.get("pages_left").is_none());
    assert!(told.contains("— Step "), "{told}");
}

#[test]
fn a_full_read_holds_twelve_thousand_characters_of_pages_and_names_the_rest_as_objects() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let mut kept = Vec::new();
    for n in 0..6 {
        let step = tale.step(&format!("Step {n}"));
        tale.page(step, &"y".repeat(5_900));
        kept.push(step);
    }
    let room = tale.room();
    let refs = Refs::of(room.task());

    let told = room.read(Wanted::Full);
    let (told, whole) = &told;

    let shown = whole["pages"].as_array().unwrap();
    let pages = shown.len();
    let left = whole["pages_left"].as_array().unwrap();
    assert!((1..6).contains(&pages), "{pages} pages");
    assert_eq!(pages + left.len(), 6);
    // The up-next page comes first; the rest keep the plan's order.
    assert_eq!(shown[0]["ref"], whole["up_next"]["ref"]);
    let named: Vec<String> = shown
        .iter()
        .filter_map(|one| one["ref"].as_str().map(str::to_string))
        .collect();
    let rest: Vec<String> = kept
        .iter()
        .map(|step| refs.of_id(*step))
        .filter(|one| !named.contains(one))
        .collect();
    assert_eq!(left[0]["ref"], rest[0]);
    assert!(left[0]["chars"].as_u64().unwrap() > 5_900);
    assert_eq!(left[0]["notes"], 0);
    assert!(
        told.contains("step page(s) past the 12000 characters"),
        "{told}"
    );
    assert!(size(&(told.clone(), whole.clone())).0 <= 12_000);
    assert!(size(&(told.clone(), whole.clone())).1 <= 12_000);
}

#[test]
fn a_full_read_keeps_the_steps_the_index_would_have_cut() {
    let mut tale = Tale::new();
    for n in 0..200 {
        let step = tale.step(&format!("{:w<100}", format!("Step {n:03} ")));
        if n % 2 == 0 {
            tale.done(step);
        }
    }
    let room = tale.room();

    let (_, index) = room.index();
    let (_, full) = room
        .try_read(json!({ "chars": 40000 }), &[], Wanted::Full)
        .ok()
        .unwrap();

    assert!(index["steps"].as_array().unwrap().len() < 200);
    assert_eq!(full["steps"].as_array().unwrap().len(), 200);
}

impl Tale {
    fn unplan(&mut self, step: Ulid) {
        self.push(Op::StepRemove {
            id: self.id,
            d: StepRef { step },
        });
    }
}

#[test]
fn a_note_and_a_record_of_a_step_taken_off_read_as_the_tasks() {
    let mut tale = Tale::new();
    let step = tale.step("Gone soon");
    tale.step("Stays");
    tale.note("A note kept", Some(step));
    tale.record_as(RecordAdd {
        step: Some(step),
        ..RecordAdd::new(
            Ulid::generate(),
            RecordKind::Pr,
            "A PR kept",
            RecordStage::Open,
        )
    });
    tale.unplan(step);
    let room = tale.room();

    let (told, whole) = room.index();

    let journal = whole["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 1, "{whole}");
    assert_eq!(journal[0]["body"], "A note kept");
    assert!(whole["prs"][0].get("step").is_none(), "{whole}");
    assert!(!told.contains("(step "), "{told}");
}

#[test]
fn a_long_ready_when_is_cut_and_the_field_brings_it_whole() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, &"z".repeat(1_500)));
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(whole["done_when_cut"], true);
    assert!(whole["done_when"].as_str().unwrap().chars().count() <= 1_001);
    assert!(told.contains("fields: [\"description\"]"), "{told}");

    let asked = ["description".to_string()];
    let (_, whole) = room
        .try_read(json!({}), &asked, Wanted::Index)
        .ok()
        .unwrap();

    assert_eq!(whole["done_when"].as_str().unwrap().chars().count(), 1_500);
    assert!(whole.get("done_when_cut").is_none());
}

#[test]
fn more_than_twenty_five_open_pull_requests_list_twenty_five_and_count_the_rest() {
    let mut tale = Tale::new();
    for n in 0..30 {
        tale.pr(&format!("PR {n:02}"), RecordStage::Open);
    }
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(whole["prs"].as_array().unwrap().len(), 25);
    assert_eq!(whole["prs_open_left"], 5);
    assert!(told.contains("5 more open not listed"), "{told}");
}

#[test]
fn many_open_records_and_a_long_state_still_fit_the_index() {
    let mut tale = Tale::new();
    let state = format!("{}END-OF-STATE", "s".repeat(2_980));
    let base = tisty_core::task_state::stated(&page_of(tale.id, "Done."), &state, "en");
    tale.words(&base);
    for n in 0..60 {
        let title = format!("{:p<90}", format!("Record {n} "));
        tale.record_as(RecordAdd {
            url: Some(format!("https://github.com/acme/widgets/pull/{n}")),
            ..RecordAdd::new(
                Ulid::generate(),
                RecordKind::Pr,
                title.clone(),
                RecordStage::Open,
            )
        });
        tale.record(RecordKind::Issue, &title, RecordStage::Open);
    }
    let room = tale.room();

    let told = room.index();

    let (text, json) = size(&told);
    assert!(text <= 8_000, "the text is {text} characters");
    assert!(json <= 8_000, "the JSON is {json} characters");
    assert!(
        told.1["state"]["body"]
            .as_str()
            .unwrap()
            .contains("END-OF-STATE")
    );
    assert!(told.1["prs_open_left"].as_u64().unwrap() > 0);
}

#[test]
fn more_than_twenty_five_marks_list_twenty_five_and_count_the_rest() {
    let mut tale = Tale::new();
    for n in 0..30 {
        let step = tale.step(&format!("Step {n:02}"));
        tale.mark(step);
    }
    let room = tale.room();

    let (_, whole) = room.index();

    assert_eq!(whole["important"].as_array().unwrap().len(), 25);
    assert_eq!(whole["important_left"], 5);
}

#[test]
fn the_marks_listed_are_the_newest_and_the_rest_are_counted() {
    let mut tale = Tale::new();
    for n in 0..30 {
        let step = tale.step(&format!("Step {n:02}"));
        tale.mark(step);
    }
    let room = tale.room();

    let (_, whole) = room.index();

    let marked = whole["important"].as_array().unwrap();
    assert_eq!(marked.len(), 25, "{whole}");
    assert_eq!(marked[0]["text"], "Step 29", "{whole}");
    assert_eq!(marked[24]["text"], "Step 05", "{whole}");
    assert_eq!(whole["important_left"], 5);
}

#[test]
fn a_full_read_stays_near_forty_thousand_characters_in_text() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    for n in 0..8 {
        let step = tale.step(&format!("Step {n}"));
        tale.page(step, &"y".repeat(11_900));
    }
    let room = tale.room();

    let (told, whole) = room.read(Wanted::Full);

    let text = told.chars().count();
    assert!(text <= 41_000, "the text is {text} characters");
    assert!(!whole["pages_left"].as_array().unwrap().is_empty());
}

#[test]
fn a_why_holding_a_local_path_reads_masked() {
    let mut tale = Tale::new();
    let step = tale.step("Skip it");
    tale.set_aside(
        step,
        "Moved to C:\\Users\\someone\\Documents\\x.pdf instead",
    );
    tale.record_as(RecordAdd {
        why: Some("Kept at /home/someone/x.pdf for now".into()),
        ..RecordAdd::new(Ulid::generate(), RecordKind::Pr, "A PR", RecordStage::Open)
    });
    let room = tale.room();

    let (told, whole) = room.index();

    for said in [told, whole.to_string()] {
        assert!(!said.contains("someone"), "{said}");
    }
    assert!(
        line(&whole, "Skip it")["why"]
            .as_str()
            .unwrap()
            .contains("[path]")
    );
}

fn printed_index(told: &(String, Value)) -> String {
    tisty_core::attach::printed(
        format!(
            "{}
{}",
            told.0, told.1
        )
        .as_bytes(),
    )
}

#[test]
fn the_index_names_what_is_up_next_before_the_state() {
    let mut tale = Tale::new();
    tale.step("One");
    tale.step("Two");
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(whole["up_next"]["text"], "One", "{whole}");
    assert_eq!(whole["up_next"]["why"], "todo");
    assert!(whole["up_next"]["ref"].is_string());
    let said = told.find("Up next: ").expect(&told);
    assert!(told.contains("\"One\" (todo)"), "{told}");
    assert!(
        told.find("State").is_none_or(|state| said < state),
        "{told}"
    );
    assert!(
        told.find("Steps").is_none_or(|steps| said < steps),
        "{told}"
    );
}

#[test]
fn a_marked_step_past_the_listed_ones_is_still_up_next_within_the_limit() {
    let mut tale = Tale::new();
    let mut late = None;
    for n in 0..30 {
        let step = tale.step(&format!("Step {n:02}"));
        if n == 27 {
            late = Some(step);
        }
    }
    tale.mark(late.unwrap());
    let room = tale.room();

    let told = room.index();

    assert_eq!(told.1["up_next"]["text"], "Step 27", "{}", told.1);
    assert_eq!(told.1["up_next"]["why"], "important");
    assert!(told.0.contains("Up next: "), "{}", told.0);
    assert!(told.1["steps"].as_array().unwrap().len() <= 25);
    let (text, whole) = size(&told);
    assert!(text + whole <= 8_000, "{text} + {whole}");
}

#[test]
fn up_next_can_be_asked_for_alone() {
    let mut tale = Tale::new();
    tale.step("One");
    let room = tale.room();

    let (told, whole) = room
        .try_read(json!({}), &["up_next".to_string()], Wanted::Index)
        .ok()
        .unwrap();

    assert_eq!(whole["up_next"]["text"], "One", "{whole}");
    assert!(whole.get("steps").is_none(), "{whole}");
    assert!(told.contains("Up next: "), "{told}");
}

#[test]
fn marking_a_step_moves_up_next_and_changes_the_print() {
    let build = |marking: bool| {
        let mut tale = Tale::new();
        tale.step("One");
        let two = tale.step("Two");
        if marking {
            tale.mark(two);
        }
        tale.room().index()
    };

    let (plain, marked) = (build(false), build(true));

    assert_eq!(plain.1["up_next"]["text"], "One");
    assert_eq!(marked.1["up_next"]["text"], "Two");
    assert_ne!(printed_index(&plain), printed_index(&marked));
}

#[test]
fn a_closed_layered_task_has_no_up_next() {
    let mut tale = Tale::new();
    tale.step("One");
    let id = tale.id;
    tale.push(Op::TaskDone { id, filled: false });
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(whole.get("up_next").is_none(), "{whole}");
    assert!(!told.contains("Up next:"), "{told}");
}

#[path = "layered_mother_test.rs"]
mod mother;

#[path = "layered_corrections_test.rs"]
mod corrections;

fn linking(tale: &mut Tale, repo: &str, from: u64, to: u64) {
    let body: Vec<String> = (from..=to)
        .map(|n| format!("https://github.com/{repo}/pull/{n}"))
        .collect();
    tale.describe(&body.join(" "));
}

#[test]
fn a_pull_request_only_linked_in_a_note_reads_apart_with_its_repo_and_number() {
    let mut tale = Tale::new();
    tale.describe("Done in [the export](https://github.com/acme/widgets/pull/7), see issue https://github.com/acme/widgets/issues/2");
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(
        told.contains("Pull requests, 1 linked in its notes with no stage recorded:"),
        "{told}"
    );
    assert!(
        told.contains("- github.com/acme/widgets#7 — https://github.com/acme/widgets/pull/7"),
        "{told}"
    );
    assert!(told.contains("`task_note` with `record`"), "{told}");
    let linked = whole["prs_linked"].as_array().unwrap();
    assert_eq!(linked.len(), 1);
    assert_eq!(linked[0]["number"], 7);
    assert_eq!(linked[0]["repo"], "github.com/acme/widgets");
    assert_eq!(linked[0]["label"], "the export");
    assert!(whole.get("prs_linked_left").is_none());
    assert!(whole.get("prs").is_none(), "{whole}");
}

#[test]
fn linked_pull_requests_read_under_the_recorded_ones_with_their_own_heading() {
    let mut tale = Tale::new();
    tale.record_as(RecordAdd {
        url: Some("https://github.com/acme/widgets/pull/7".into()),
        ..RecordAdd::new(
            Ulid::generate(),
            RecordKind::Pr,
            "Recorded one",
            RecordStage::Open,
        )
    });
    tale.describe("https://github.com/acme/widgets/pull/7 https://github.com/acme/widgets/pull/9");
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(
        told.contains("Linked in its notes, 1 with no stage recorded:"),
        "{told}"
    );
    assert!(!told.contains("Pull requests, 1 linked"), "{told}");
    assert_eq!(titles(&whole, "prs"), ["Recorded one"]);
    let linked = whole["prs_linked"].as_array().unwrap();
    assert_eq!(linked.len(), 1);
    assert_eq!(linked[0]["number"], 9);
}

#[test]
fn a_recorded_pull_request_with_the_same_link_hides_the_linked_one() {
    let mut tale = Tale::new();
    tale.record_as(RecordAdd {
        url: Some("https://github.com/acme/widgets/pull/7".into()),
        ..RecordAdd::new(
            Ulid::generate(),
            RecordKind::Pr,
            "Seven",
            RecordStage::Merged,
        )
    });
    tale.describe("https://github.com/Acme/Widgets/pull/7");
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(whole.get("prs_linked").is_none(), "{whole}");
    assert!(!told.contains("linked in its notes"), "{told}");
    assert!(!told.contains("Linked in its notes"), "{told}");
}

#[test]
fn more_than_ten_linked_pull_requests_list_ten_and_count_the_rest() {
    let mut tale = Tale::new();
    linking(&mut tale, "acme/widgets", 1, 13);
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(whole["prs_linked"].as_array().unwrap().len(), 10);
    assert_eq!(whole["prs_linked_left"], 3);
    assert!(told.contains("13 linked in its notes"), "{told}");
    assert!(told.contains("(3 more linked not listed;"), "{told}");
}

#[test]
fn a_full_read_lists_every_linked_pull_request() {
    let mut tale = Tale::new();
    linking(&mut tale, "acme/widgets", 1, 13);
    let room = tale.room();

    let (told, whole) = room.read(Wanted::Full);

    assert_eq!(whole["prs_linked"].as_array().unwrap().len(), 13);
    assert!(whole.get("prs_linked_left").is_none());
    assert!(!told.contains("more linked not listed"), "{told}");
}

#[test]
fn an_index_over_budget_narrows_the_linked_pull_requests_to_three() {
    let mut tale = Tale::new();
    linking(&mut tale, "acme/widgets", 1, 10);
    for n in 0..30 {
        let title = format!("{:p<190}", format!("Record {n} "));
        tale.record(RecordKind::Pr, &title, RecordStage::Open);
        tale.record(RecordKind::Issue, &title, RecordStage::Open);
    }
    let room = tale.room();

    let told = room.index();

    let (text, json) = size(&told);
    assert!(text <= 8_000, "the text is {text} characters");
    assert!(json <= 8_000, "the JSON is {json} characters");
    assert_eq!(told.1["prs_linked"].as_array().unwrap().len(), 3);
    assert_eq!(told.1["prs_linked_left"], 7);
}

#[test]
fn the_index_foot_points_to_ref_and_trail_and_warns_that_full_is_larger() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    for n in 0..6 {
        let step = tale.step(&format!("Step {n}"));
        tale.page(
            step,
            &format!("# Step {n}\n\n{}\n", "A long page. ".repeat(200)),
        );
    }
    let room = tale.room();

    let index = room.index();
    let full = room.read(Wanted::Full);

    let said = index.1["said"].as_str().expect("the foot is said");
    assert!(index.0.ends_with(said), "{}", index.0);
    assert!(said.contains("`ref`") && said.contains("view: \"trail\""));
    assert!(
        said.contains("`full: true` adds each step's page and the trail"),
        "{said}"
    );
    assert!(size(&index).0 < size(&full).0);
}

fn note_ids(room: &Room) -> Vec<Ulid> {
    room.task().log.iter().map(|one| one.id).collect()
}

fn long_note_room() -> (Room, Ulid, String) {
    let mut tale = Tale::new();
    let long = format!("{}END-OF-NOTE", "n".repeat(3_500));
    tale.note(&long, None);
    for n in 0..9 {
        tale.note(&format!("later {n}"), None);
    }
    let room = tale.room();
    let first = note_ids(&room)[0];
    (room, first, long)
}

#[test]
fn a_ref_with_a_notes_id_brings_that_note_whole_and_in_any_case() {
    let (room, first, long) = long_note_room();

    let cut = room.index();
    assert!(!cut.0.contains("END-OF-NOTE"), "{}", cut.0);

    for said in [first.to_string(), first.to_string().to_lowercase()] {
        let (told, whole) = room.read(Wanted::Ref(&said));
        assert!(told.contains(&format!("note {first} (")), "{told}");
        assert!(told.ends_with(&long), "{told}");
        assert_eq!(whole["body"], long, "{whole}");
        assert_eq!(whole["note"], first.to_string());
        assert!(whole["at"].is_string(), "{whole}");
        assert!(!told.contains("later 0"), "{told}");
    }
}

#[test]
fn a_note_of_a_step_says_on_step_and_a_replaced_one_says_replaced_since() {
    let mut tale = Tale::new();
    let step = tale.step("Plan it");
    tale.note("about the step", Some(step));
    let (old, newer, id) = (Ulid::generate(), Ulid::generate(), tale.id);
    tale.push(Op::TaskLog {
        id,
        d: LogAdd::new(old, "first take"),
    });
    tale.push(Op::TaskLog {
        id,
        d: LogAdd {
            replaces: Some(old),
            ..LogAdd::new(newer, "second take")
        },
    });
    let room = tale.room();
    let refs = Refs::of(room.task());
    let ids = note_ids(&room);

    let (told, whole) = room.read(Wanted::Ref(&ids[0].to_string()));
    assert!(
        told.contains(&format!("on step {}", refs.of_id(step))),
        "{told}"
    );
    assert_eq!(whole["step"], refs.of_id(step));

    let (told, whole) = room.read(Wanted::Ref(&old.to_string()));
    assert!(told.contains("replaced since"), "{told}");
    assert_eq!(whole["replaced"], true, "{whole}");
    let (told, whole) = room.read(Wanted::Ref(&newer.to_string()));
    assert!(told.contains(&format!("replaces note {old}")), "{told}");
    assert_eq!(whole["replaces"], old.to_string());
}

#[test]
fn an_unknown_ref_says_step_record_or_note() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    let room = tale.room();

    let said = room.refused(Wanted::Ref("01ARZ3NDEKTSV4RRFFQ69G5FAV"));

    assert!(said.contains("no step, record or note of"), "{said}");
}

#[test]
fn a_note_id_is_no_ref_for_a_mark() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    tale.note("a note", None);
    let room = tale.room();
    let note = note_ids(&room)[0].to_string();

    assert!(Refs::of(room.task()).find(room.task(), &note).is_none());
}

fn notes_args(extra: Value) -> Value {
    let mut args = json!({ "notes": 0 });
    if let (Some(args), Some(extra)) = (args.as_object_mut(), extra.as_object()) {
        args.extend(extra.clone());
    }
    args
}

fn journal_of(whole: &Value) -> Vec<Value> {
    whole["journal"].as_array().cloned().unwrap_or_default()
}

fn bodies(whole: &Value) -> Vec<String> {
    journal_of(whole)
        .iter()
        .map(|one| one["body"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn notes_zero_under_the_limit_brings_every_note_whole_the_step_ones_labelled() {
    let mut tale = Tale::new();
    let step = tale.step("Build it");
    let old = tale.key_note("old line\nand more of the old one", None);
    tale.note("on the task", None);
    tale.note("on the step", Some(step));
    tale.replacing(old, "the newer words");
    let room = tale.room();
    let refs = Refs::of(room.task());

    let (told, whole) = room
        .try_read(json!({ "notes": 0 }), &[], Wanted::Index)
        .ok()
        .unwrap();

    let journal = journal_of(&whole);
    assert_eq!(journal.len(), 4, "{whole}");
    assert!(whole.get("journal_outline").is_none());
    let on_step = journal
        .iter()
        .find(|one| one["body"] == "on the step")
        .unwrap();
    assert_eq!(on_step["step"], refs.of_id(step));
    assert!(told.contains("on step "), "{told}");
    let replaced = journal.iter().find(|one| one["replaced"] == true).unwrap();
    assert_eq!(replaced["body"], "old line");
    assert!(told.contains("the newer words"));
    assert!(!told.contains("and more of the old one"), "{told}");
}

#[test]
fn notes_zero_over_the_limit_gives_an_outline_with_the_weight_the_index_tells() {
    let mut tale = Tale::new();
    for n in 0..6 {
        tale.note(&format!("note {n}\n{}", "z".repeat(3_000)), None);
    }
    let room = tale.room();

    let (_, index) = room.index();
    let (told, whole) = room
        .try_read(json!({ "notes": 0 }), &[], Wanted::Index)
        .ok()
        .unwrap();

    assert!(whole.get("journal").is_none(), "{whole}");
    let outline = whole["journal_outline"].as_array().unwrap();
    assert_eq!(outline.len(), 6);
    assert_eq!(outline[0]["line"], "note 0");
    assert!(outline[0]["chars"].as_u64().unwrap() > 3_000);
    assert_eq!(whole["journal_notes"], 6);
    assert_eq!(whole["journal_chars"], index["weights"]["notes_chars"]);
    assert!(whole.get("outline_left").is_none());
    assert!(!told.contains(&"z".repeat(100)));
}

#[test]
fn notes_zero_with_chars_walks_every_note_once_from_the_oldest() {
    let build = |extra: bool| {
        let mut tale = Tale::new();
        for n in 0..6 {
            tale.note(&format!("n{n} {}", "q".repeat(3_000)), None);
        }
        if extra {
            tale.note(&format!("n6 {}", "q".repeat(3_000)), None);
        }
        tale.room()
    };
    let walk = |room: &Room| {
        let mut seen: Vec<String> = Vec::new();
        let mut cursor = None;
        let mut parts = Vec::new();
        loop {
            let args = match cursor {
                None => notes_args(json!({ "chars": 7000 })),
                Some(at) => notes_args(json!({ "chars": 7000, "cursor": at })),
            };
            let (_, whole) = room.try_read(args, &[], Wanted::Index).ok().unwrap();
            let got = bodies(&whole);
            assert!(!got.is_empty(), "{whole}");
            seen.extend(got.iter().map(|one| one[..2].to_string()));
            parts.push((whole["journal_from"].as_u64().unwrap(), got.len()));
            match whole.get("next") {
                Some(next) => cursor = Some(next.as_u64().unwrap()),
                None => break,
            }
            assert!(parts.len() < 20, "no end to the parts");
        }
        (seen, parts)
    };

    let (seen, parts) = walk(&build(false));
    assert_eq!(seen, ["n0", "n1", "n2", "n3", "n4", "n5"]);
    assert_eq!(parts[0].0, 0);
    assert!(parts.len() >= 3, "{parts:?}");

    // A note added since changes no earlier position: the same parts come, then the new one.
    let (more, again) = walk(&build(true));
    assert_eq!(more, ["n0", "n1", "n2", "n3", "n4", "n5", "n6"]);
    assert_eq!(&again[..parts.len() - 1], &parts[..parts.len() - 1]);
}

fn heavy_room() -> (Room, Vec<Ulid>) {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    for n in 0..10 {
        tale.note(&format!("task note {n} {}", "t".repeat(3_500)), None);
    }
    let mut steps = Vec::new();
    for n in 0..8 {
        let step = tale.step(&format!("Step {n}"));
        tale.page(step, &format!("# Step {n}\n\n{}\n", "p".repeat(3_000)));
        tale.note(&format!("on {n} {}", "s".repeat(500)), Some(step));
        tale.note(&format!("again on {n}"), Some(step));
        steps.push(step);
    }
    tale.done(steps[0]);
    (tale.room(), steps)
}

#[test]
fn a_full_read_with_long_notes_stays_within_twelve_thousand_and_the_up_next_page_comes_first() {
    let (room, _) = heavy_room();

    let told = room.read(Wanted::Full);

    let (text, json) = size(&told);
    assert!(text <= 12_000, "text {text}");
    assert!(json <= 12_000, "json {json}");
    let pages = told.1["pages"].as_array().expect("some pages came");
    assert!(!pages.is_empty());
    assert_eq!(pages[0]["ref"], told.1["up_next"]["ref"], "{}", told.1);
    let left = told.1["pages_left"]
        .as_array()
        .expect("some pages are left");
    for one in left {
        assert!(one["ref"].is_string(), "{one}");
        assert!(one["chars"].as_u64().unwrap() > 0);
        assert!(one["notes"].is_u64());
    }
    assert_eq!(pages.len() + left.len(), 8);
}

#[test]
fn a_full_read_with_chars_holds_more_pages_and_is_held_to_forty_thousand() {
    let (room, _) = heavy_room();
    let pages = |args: Value| {
        let told = room.try_read(args, &[], Wanted::Full).ok().unwrap();
        (told.1["pages"].as_array().map_or(0, Vec::len), size(&told))
    };

    let (plain, _) = pages(json!({}));
    let (wide, (text, json)) = pages(json!({ "chars": 40000 }));
    let (past, _) = pages(json!({ "chars": 90000 }));

    assert!(wide > plain, "{wide} vs {plain}");
    assert!(text <= 40_000 && json <= 40_000, "{text} {json}");
    assert_eq!(past, wide);
}

#[test]
fn the_index_says_the_notes_weight_and_its_weights_match() {
    let mut tale = Tale::new();
    let step = tale.step("Build it");
    for _ in 0..3 {
        tale.note(&"a".repeat(100), None);
    }
    for _ in 0..2 {
        tale.note(&"b".repeat(50), Some(step));
    }
    let room = tale.room();

    let (_, index) = room.index();

    assert_eq!(
        index["weights"],
        json!({ "notes": 3, "on_steps": 2, "notes_chars": 400 })
    );
    let said = index["said"].as_str().unwrap();
    assert!(said.contains("400 characters"), "{said}");
    assert!(said.contains("3 on the task and 2 on its steps"), "{said}");
}

#[test]
fn the_document_field_brings_a_short_page_whole_and_a_long_one_as_an_outline() {
    let read = |extra: &str| {
        let mut tale = Tale::new();
        tale.words(&page_of(tale.id, extra));
        tale.room()
            .try_read(
                json!({ "fields": ["document"] }),
                &["document".to_string()],
                Wanted::Index,
            )
            .ok()
            .unwrap()
            .1
    };

    let short = read("A short page.");
    assert!(
        short["document"]["body"]
            .as_str()
            .unwrap()
            .contains("A short page.")
    );

    let long = read(&format!("## Big\n\n{}", "w".repeat(13_000)));
    assert!(long["document"].get("body").is_none(), "{long}");
    assert_eq!(long["document"]["whole"], false);
    assert!(long["document"]["outline"].is_array());
}

impl Tale {
    fn pr_on(&mut self, step: Ulid, number: u64, stage: RecordStage) {
        self.record_as(RecordAdd {
            step: Some(step),
            url: Some(format!("https://github.com/o/r/pull/{number}")),
            ..RecordAdd::new(Ulid::generate(), RecordKind::Pr, "A PR", stage)
        });
    }
}

#[test]
fn an_open_step_whose_only_pr_merged_says_so() {
    let mut tale = Tale::new();
    let step = tale.step("Ship it now");
    tale.pr_on(step, 1, RecordStage::Merged);
    let (told, whole) = tale.room().index();

    assert!(told.contains("(its PR merged)"), "{told}");
    assert_eq!(line(&whole, "Ship it now")["prs_closed"], "merged");
}

#[test]
fn an_open_step_whose_only_pr_was_discarded_says_so() {
    let mut tale = Tale::new();
    let step = tale.step("Ship it now");
    tale.pr_on(step, 1, RecordStage::Discarded);
    let (told, whole) = tale.room().index();

    assert!(told.contains("(its PR discarded)"), "{told}");
    assert_eq!(line(&whole, "Ship it now")["prs_closed"], "discarded");
}

#[test]
fn an_open_step_with_a_merged_and_a_discarded_pr_says_closed() {
    let mut tale = Tale::new();
    let step = tale.step("Ship it now");
    tale.pr_on(step, 1, RecordStage::Merged);
    tale.pr_on(step, 2, RecordStage::Discarded);
    let (told, whole) = tale.room().index();

    assert!(told.contains("(its PRs merged or discarded)"), "{told}");
    assert_eq!(line(&whole, "Ship it now")["prs_closed"], "closed");
}

#[test]
fn an_open_step_with_an_open_pr_among_its_merged_ones_says_nothing() {
    let mut tale = Tale::new();
    let step = tale.step("Ship it now");
    tale.pr_on(step, 1, RecordStage::Open);
    tale.pr_on(step, 2, RecordStage::Merged);
    let (told, whole) = tale.room().index();

    assert!(!told.contains("its PR"), "{told}");
    assert!(line(&whole, "Ship it now").get("prs_closed").is_none());
}

#[test]
fn a_ticked_step_with_a_merged_pr_says_nothing() {
    let mut tale = Tale::new();
    let step = tale.step("Ship it now");
    tale.pr_on(step, 1, RecordStage::Merged);
    tale.done(step);
    let (told, whole) = tale.room().index();

    assert!(!told.contains("its PR"), "{told}");
    assert!(line(&whole, "Ship it now").get("prs_closed").is_none());
}

#[test]
fn a_branch_with_no_pr_adds_no_closed_mark() {
    let mut tale = Tale::new();
    let step = tale.step("Ship it now");
    tale.record_as(RecordAdd {
        step: Some(step),
        branch: Some("feat/x".into()),
        ..RecordAdd::new(Ulid::generate(), RecordKind::Pr, "X", RecordStage::Merged)
    });
    let (told, whole) = tale.room().index();

    assert!(!told.contains("its PR"), "{told}");
    assert!(line(&whole, "Ship it now").get("prs_closed").is_none());
}

#[test]
fn an_open_step_naming_a_pr_no_record_holds_asks_to_file_it() {
    let mut tale = Tale::new();
    tale.step("Mergear PR #430");
    let (told, whole) = tale.room().index();

    assert!(
        told.contains(
            "(names PR #430 with no record: file it with `task_note` `record` on this step)"
        ),
        "{told}"
    );
    assert_eq!(
        line(&whole, "Mergear PR #430")["unrecorded_prs"],
        json!([430])
    );
}

#[test]
fn a_pr_record_anywhere_in_the_task_clears_the_names_mark() {
    let mut tale = Tale::new();
    tale.step("Mergear PR #430");
    let other = tale.step("Another one");
    tale.pr_on(other, 430, RecordStage::Open);
    let (told, whole) = tale.room().index();

    assert!(!told.contains("with no record"), "{told}");
    assert!(
        line(&whole, "Mergear PR #430")
            .get("unrecorded_prs")
            .is_none()
    );
}

#[test]
fn a_bare_number_or_a_ticked_step_never_gets_the_names_mark() {
    let mut tale = Tale::new();
    tale.step("Revisar #123");
    let done = tale.step("Mergear PR #430 ya");
    tale.done(done);
    let (told, whole) = tale.room().index();

    assert!(!told.contains("with no record"), "{told}");
    assert!(line(&whole, "Revisar #123").get("unrecorded_prs").is_none());
}

fn notes_page(tale: &Tale, notes: &str) -> String {
    page_of(tale.id, "").replace(
        "## Notes\n",
        &format!("## Notes\n\n## Notas del asistente\n\n{notes}\n"),
    )
}

#[test]
fn the_document_block_counts_what_the_page_weighs_holds_and_marks() {
    let mut tale = Tale::new();
    tale.step("Plan it");
    let page = notes_page(
        &tale,
        "**2026-12-12 00:40** · Claude\n\nA **key** line.\n\nOJO: the lock\n\n**2026-12-12 02:00** · Codex\n\nDone.",
    );
    let chars = page.chars().count();
    tale.words(&page);
    let room = tale.room();

    let (told, whole) = room.index();

    let document = &whole["document"];
    assert_eq!(document["chars"], chars, "{document}");
    assert_eq!(document["entries"], json!({ "Claude": 1, "Codex": 1 }));
    assert_eq!(document["marks"], 1, "{document}");
    assert_eq!(document["labels"], 1, "{document}");
    assert!(told.contains("Its page is "), "{told}");
    assert!(told.contains(&format!("{chars} characters")), "{told}");
    assert!(told.contains("`view: \"marks\"`"), "{told}");
    assert!(told.contains("brings it whole"), "{told}");
}

#[test]
fn a_page_past_twelve_thousand_names_its_outline_and_a_plain_one_no_marks() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, &"w ".repeat(7_000)));
    let room = tale.room();
    let (told, _) = room.index();
    assert!(told.contains("its outline, past 12000"), "{told}");

    let mut plain = Tale::new();
    plain.words(&page_of(plain.id, ""));
    let (told, whole) = plain.room().index();
    assert!(whole["document"].get("marks").is_none());
    assert!(!told.contains("`view: \"marks\"`"), "{told}");
}
