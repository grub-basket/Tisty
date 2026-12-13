use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        served.person().begins("algo mio");
        served.person().lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn connect(&self) -> Connection {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .arg("mcp")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let into = child.stdin.take().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        Connection {
            child,
            into: Some(into),
            from,
            next: 0,
        }
    }

    fn page(&self, task: &str) -> String {
        let state = self.person().state();
        let id = person::task(task);
        let kept = tisty_core::task_docs::of(&state, id).expect("the task has a page");
        let root = self.home.path().join("data");
        tisty_core::docs::read(
            &tisty_core::Paths::new(root, self.home.path().join("config")).docs(),
            &kept.file,
        )
        .unwrap()
    }

    fn file(&self, task: &str) -> String {
        let state = self.person().state();
        tisty_core::task_docs::of(&state, person::task(task))
            .unwrap()
            .file
            .clone()
    }
}

struct Connection {
    child: Child,
    into: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn answer(&mut self, name: &str, args: Value) -> Value {
        self.next += 1;
        let asked = json!({
            "jsonrpc": "2.0", "id": self.next, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        });
        let into = self.into.as_mut().unwrap();
        writeln!(into, "{asked}").unwrap();
        into.flush().unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()["result"].clone()
    }

    fn call(&mut self, name: &str, args: Value) -> Value {
        let said = self.answer(name, args);
        assert_ne!(said["isError"], true, "{name}: {said}");
        said
    }

    fn refused(&mut self, name: &str, args: Value) -> String {
        let said = self.answer(name, args);
        assert_eq!(said["isError"], true, "{name} should be refused: {said}");
        said["content"][0]["text"].as_str().unwrap().to_string()
    }
}

// Ending at the close of its input, it writes what coverage counted; a killed process never does.
impl Drop for Connection {
    fn drop(&mut self) {
        drop(self.into.take());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while matches!(self.child.try_wait(), Ok(None)) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn shown(said: &Value) -> &Value {
    &said["structuredContent"]
}

fn proposes(talk: &mut Connection) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Move payments to v2",
            "steps": ["Sign", "Upload", "Resume a cut upload"],
            "list": "Work",
        }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

const STATE: &str = "Signing works; upload is next.\n- **Decided:** v2 signatures only, the old ones are dropped.\n- **Ruled out:** retrying old signatures.";

#[test]
fn one_tick_marks_the_step_and_leaves_the_state_on_the_page() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Tried the old signatures first." }),
    );

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign", "state": STATE }),
    );

    assert_eq!(shown(&said)["ticked"], 1);
    assert_eq!(shown(&said)["stated"], true);
    let text = said["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("Left its state on its page, under «State»."),
        "{text}"
    );
    let page = served.page(&task);
    let state = tisty_core::task_state::said(&page).unwrap();
    assert!(state.contains("v2 signatures only"), "{page}");
    assert!(
        state.starts_with("**"),
        "the state is signed and dated: {state}"
    );
    assert!(
        !page.contains("Tried the old signatures first."),
        "the page made for it links nothing of the journal in: {page}"
    );
    let held = served.person().state();
    let after = &held.tasks[&person::task(&task)];
    assert!(after.steps[0].done);
    assert!(
        after.stated_at.is_some(),
        "the trail says when the state was written"
    );
    assert!(!tisty_core::task_state::since(&held, after).unwrap().old());
}

#[test]
fn a_state_alone_ticks_nothing_and_replaces_the_last_whole() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "First take." }),
    );

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Second take." }),
    );

    assert_eq!(shown(&said)["stated"], true);
    assert_eq!(shown(&said)["left"], 3);
    assert_eq!(shown(&said)["up_next"], "Sign");
    let page = served.page(&task);
    assert!(!page.contains("First take."), "{page}");
    assert_eq!(page.matches("## State").count(), 1, "{page}");
    assert!(
        served.person().state().tasks[&person::task(&task)]
            .steps
            .iter()
            .all(|step| !step.done)
    );
}

#[test]
fn read_brings_the_state_and_only_the_notes_after_it() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    for n in 0..4 {
        talk.call(
            "task_note",
            json!({ "action": "add", "task": task, "body": format!("try {n}") }),
        );
    }
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign", "state": STATE }),
    );
    served.person().notes(
        task.parse().unwrap(),
        "Blocked: the bank's sandbox is down.",
    );

    let said = talk.call("workspace_read", json!({ "task": task }));

    let kept = shown(&said);
    let journal = kept["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 1, "{kept}");
    assert_eq!(journal[0]["body"], "Blocked: the bank's sandbox is down.");
    assert_eq!(kept["earlier"], 4);
    assert!(kept["state"]["written"].is_string(), "{kept}");
    if person::dual::layered(&said) {
        assert!(
            kept["state"]["body"]
                .as_str()
                .unwrap()
                .contains("v2 signatures only"),
            "a page opened apart brings its state whole beside it: {kept}"
        );
    } else {
        assert!(
            kept["state"].get("body").is_none(),
            "a page that comes whole already holds it: {kept}"
        );
    }
    assert_eq!(kept["state"]["old"], "older than 1 later note(s)");
    let text = said["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("4 note(s) from before its state"), "{text}");

    let log = talk.call("workspace_read", json!({ "task": task, "notes": 0 }));
    assert_eq!(shown(&log)["journal"].as_array().unwrap().len(), 5);
}

#[test]
fn a_long_page_brings_its_state_whole_beside_its_sections() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    let analysis = "The retries stopped once the queue kept its own clock. ".repeat(90);
    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": task, "content": analysis }),
    );
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": STATE }),
    );

    let said = talk.call("workspace_read", json!({ "task": task }));

    let kept = shown(&said);
    if person::dual::layered(&said) {
        assert!(kept["document"]["file"].is_string(), "{kept}");
        assert!(kept["document"]["body"].is_null(), "{kept}");
    } else {
        assert_eq!(kept["document"]["whole"], false, "{kept}");
    }
    let body = kept["state"]["body"].as_str().unwrap();
    assert!(body.contains("v2 signatures only"), "{body}");
}

#[test]
fn a_state_grows_old_when_steps_move_after_it_and_is_fresh_again_with_the_next() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": STATE }),
    );

    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign" }),
    );
    let said = talk.call("workspace_read", json!({ "task": task }));
    assert_eq!(
        shown(&said)["state"]["old"],
        "older than the last change to its steps"
    );

    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Upload", "state": STATE }),
    );
    let again = talk.call("workspace_read", json!({ "task": task }));
    assert!(shown(&again)["state"].get("old").is_none(), "{again}");
}

#[test]
fn the_person_writing_the_state_makes_it_fresh_and_keeps_their_lines() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign", "state": STATE }),
    );
    served.person().ticks(person::task(&task), 1);
    let file = served.file(&task);
    let page = served.page(&task);
    let theirs = page.replace(
        "- **Ruled out:** retrying old signatures.",
        "- **Ruled out:** retrying old signatures.\nAsk Rina before the upload.",
    );
    served
        .person()
        .writes_on_its_page(person::task(&task), &file, &theirs);

    let said = talk.call("workspace_read", json!({ "task": task }));
    assert!(shown(&said)["state"].get("old").is_none(), "{said}");

    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "All uploaded." }),
    );
    assert!(
        refused.contains("«Ask Rina before the upload.»"),
        "{refused}"
    );
    assert!(
        refused.contains("nothing was ticked or written"),
        "{refused}"
    );
    assert!(served.page(&task).contains("Ask Rina before the upload."));

    let carried = "All uploaded.\nAsk Rina before the upload.";
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": carried }),
    );
    assert!(served.page(&task).contains("All uploaded."));
}

#[test]
fn a_state_that_cannot_be_kept_ticks_nothing() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);

    let long = "x".repeat(3_001);
    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign", "state": long }),
    );
    assert!(refused.contains("at most 3000 characters"), "{refused}");
    assert!(!served.person().state().tasks[&person::task(&task)].steps[0].done);

    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Short." }),
    );
    served.person().locks_doc(&served.file(&task));
    let locked = talk.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign", "state": "Again." }),
    );
    assert!(locked.contains("locked"), "{locked}");
    assert!(!served.person().state().tasks[&person::task(&task)].steps[0].done);
}

#[test]
fn a_routine_keeps_no_state() {
    let served = Served::new();
    let id = served.person().captures("Water the plants");
    served.person().adds_step(id, "Water");
    served.person().repeats(id, "every week");
    let mut talk = served.connect();

    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "set_state", "task": id.to_string(), "state": "Done." }),
    );

    assert!(refused.contains("routine"), "{refused}");
}

#[test]
fn a_task_said_done_takes_no_state() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "steps": ["Sign", "Upload", "Resume a cut upload"] }),
    );
    talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "All three work on v2." }),
    );

    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Done." }),
    );

    assert!(refused.contains("already been said done"), "{refused}");
}

#[test]
fn without_a_written_state_read_builds_one_and_pins_the_closing_note() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign" }),
    );

    let said = talk.call("workspace_read", json!({ "task": task }));
    let built = &shown(&said)["state"];
    assert_eq!(built["built"], true);
    assert_eq!(built["done"], 1);
    assert_eq!(built["of"], 3);

    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "steps": ["Upload", "Resume a cut upload"] }),
    );
    talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "All three work on v2, run 4471." }),
    );
    for n in 0..12 {
        talk.call(
            "task_note",
            json!({ "action": "add", "task": task, "body": format!("later {n}: {}", "x".repeat(400)) }),
        );
    }
    let closed = talk.call("workspace_read", json!({ "task": task }));
    let closing = &shown(&closed)["state"]["closing"];
    assert!(
        closing["body"].as_str().unwrap().contains("run 4471"),
        "{closed}"
    );
}

#[test]
fn a_note_replaces_an_agents_earlier_one_which_stays_marked_in_the_history() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Decided: CSV for the bank." }),
    );
    let read = talk.call("workspace_read", json!({ "task": task }));
    let old = shown(&read)["journal"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let said = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Decided: XLSX, the bank changed its importer.", "replaces": old }),
    );

    assert_eq!(shown(&said)["replaces"], old);
    let text = said["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("read as replaced"), "{text}");
    let now = talk.call("workspace_read", json!({ "task": task }));
    let journal = shown(&now)["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 1, "{now}");
    assert_eq!(journal[0]["replaces"], old);
    let log = talk.call("workspace_read", json!({ "task": task, "notes": 0 }));
    let all = shown(&log)["journal"].as_array().unwrap();
    assert_eq!(all[0]["replaced"], true, "{log}");
    let held = served.person().state();
    assert_eq!(held.tasks[&person::task(&task)].replaced().len(), 1);

    let twice = talk.refused(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Decided: JSON.", "replaces": old }),
    );
    assert!(twice.contains("replaced already"), "{twice}");
}

#[test]
fn a_note_never_replaces_the_persons_or_one_it_cannot_find() {
    let served = Served::new();
    let id = served.person().captures("Renew the passport");
    served.person().notes(id, "Book it for March.");
    let mut talk = served.connect();
    let read = talk.call("workspace_read", json!({ "task": id.to_string() }));
    let theirs = shown(&read)["journal"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let refused = talk.refused(
        "task_note",
        json!({ "action": "add", "task": id.to_string(), "body": "April is better.", "replaces": theirs }),
    );
    assert!(refused.contains("the person's"), "{refused}");

    let unknown = talk.refused(
        "task_note",
        json!({ "action": "add", "task": id.to_string(), "body": "April.", "replaces": "01J00000000000000000000000" }),
    );
    assert!(unknown.contains("no note of"), "{unknown}");
    assert_eq!(served.person().state().tasks[&id].journal().count(), 1);
}

#[test]
fn a_state_answers_the_question_about_the_open_task() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    for name in ["Notes", "Drafts"] {
        talk.call(
            "doc_organize",
            json!({ "action": "create_folder", "name": name }),
        );
    }
    let asked = talk.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Receipts" }),
    );
    let said = shown(&asked)["ask"]["said"].as_str().unwrap();
    assert!(said.contains("`state`"), "{said}");

    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": STATE }),
    );

    for name in ["Letters", "Bills"] {
        assert!(
            shown(&talk.call(
                "doc_organize",
                json!({ "action": "create_folder", "name": name })
            ))
            .get("ask")
            .is_none()
        );
    }
}

#[test]
fn an_empty_list_of_steps_beside_a_state_still_leaves_the_state() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "steps": [], "state": STATE }),
    );

    assert_eq!(shown(&said)["stated"], true);
    assert!(served.page(&task).contains("v2 signatures only"));
}

#[test]
fn a_state_the_agent_mended_by_its_page_is_still_its_own() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": STATE }),
    );
    let file = served.file(&task);
    talk.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": file, "old": "upload is next.", "content": "upload is next, then resuming." }),
    );

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Everything uploaded." }),
    );

    assert_eq!(shown(&said)["stated"], true);
    assert!(!served.page(&task).contains("then resuming"));
}

#[test]
fn a_line_of_the_persons_is_carried_whole_not_found_inside_another() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": STATE }),
    );
    let file = served.file(&task);
    let theirs = served
        .page(&task)
        .replace("retrying old signatures.", "retrying old signatures.\nOK");
    served
        .person()
        .writes_on_its_page(person::task(&task), &file, &theirs);

    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "OK so far: signed." }),
    );

    assert!(refused.contains("«OK»"), "{refused}");
}

#[test]
fn a_state_written_long_by_other_means_comes_cut() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Short." }),
    );
    let file = served.file(&task);
    let long = served
        .page(&task)
        .replace("Short.", &"The queue kept its own clock. ".repeat(200));
    served
        .person()
        .writes_on_its_page(person::task(&task), &file, &long);

    let said = talk.call("workspace_read", json!({ "task": task }));

    let state = &shown(&said)["state"];
    assert_eq!(state["cut"], true, "{state}");
    assert!(state["body"].as_str().unwrap().chars().count() <= 3_201);
}

#[test]
fn on_the_persons_task_the_step_waits_for_them_and_the_state_is_kept_with_its_clock() {
    let served = Served::new();
    let id = served.person().captures("Renew the passport");
    served.person().adds_step(id, "Book the appointment");
    served.person().adds_step(id, "Pay the fee");
    let task = id.to_string();
    let mut talk = served.connect();
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "The office opens at nine." }),
    );

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Book the appointment", "state": "Booked for Monday; the fee is left." }),
    );

    assert_eq!(shown(&said)["said"], 1, "{said}");
    assert_eq!(shown(&said)["stated"], true, "{said}");
    let held = served.person().state();
    let after = &held.tasks[&id];
    assert!(
        after.steps[0].said && !after.steps[0].done,
        "the step waits for the person"
    );
    assert!(
        after.stated_at.is_some(),
        "the door let the trail of its state in"
    );
    let read = talk.call("workspace_read", json!({ "task": task }));
    let kept = shown(&read);
    assert!(kept["state"]["written"].is_string(), "{kept}");
    assert!(kept["state"].get("old").is_none(), "{kept}");
    assert!(
        kept.get("journal").is_none(),
        "only notes after the state come: {kept}"
    );
    assert_eq!(kept["earlier"], 1, "{kept}");
}

fn set_aside(served: &Served, task: &str, place: usize) {
    let id = person::task(task);
    let step = served.person().state().tasks[&id].steps[place].id;
    served.person().does(tisty_core::Op::StepDrop {
        id,
        d: tisty_core::event::StepDrop::new(step, "not needed"),
    });
}

#[test]
fn ticking_a_step_that_was_set_aside_brings_it_back_and_counts_what_is_left() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    set_aside(&served, &task, 0);
    set_aside(&served, &task, 1);

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign" }),
    );

    assert_eq!(shown(&said)["ticked"], 1);
    assert_eq!(shown(&said)["left"], 1, "{said}");
    assert_eq!(shown(&said)["up_next"], "Resume a cut upload");
    let held = served.person().state();
    let after = &held.tasks[&person::task(&task)];
    assert!(after.steps[0].done);
    assert!(after.steps[0].dropped.is_none());
    assert!(after.steps[1].dropped.is_some());
}

#[test]
fn taking_a_step_off_counts_only_the_steps_still_to_do() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign" }),
    );
    set_aside(&served, &task, 1);

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": task, "step": "Resume a cut upload" }),
    );

    let text = said["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("0 left"), "{text}");
    assert_eq!(shown(&said)["left"], 0);
}

fn note_on(served: &Served, task: &str, place: usize, body: &str) {
    let id = person::task(task);
    let step = served.person().state().tasks[&id].steps[place].id;
    served.person().does(tisty_core::Op::TaskLog {
        id,
        d: tisty_core::event::LogAdd::new(ulid::Ulid::generate(), body).on_step(Some(step)),
    });
}

fn record_on(
    served: &Served,
    task: &str,
    place: Option<usize>,
    kind: tisty_core::model::RecordKind,
    title: &str,
    stage: tisty_core::model::RecordStage,
) {
    let id = person::task(task);
    let step = place.map(|at| served.person().state().tasks[&id].steps[at].id);
    // A pull request has its link; one without it is a branch (`a_branch_on`).
    let url = (kind == tisty_core::model::RecordKind::Pr)
        .then(|| format!("https://github.com/o/r/pull/{}", title.len()));
    served.person().does(tisty_core::Op::TaskRecord {
        id,
        d: tisty_core::event::RecordAdd {
            step,
            url,
            ..tisty_core::event::RecordAdd::new(ulid::Ulid::generate(), kind, title, stage)
        },
    });
}

fn another_task(talk: &mut Connection) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Receiving task", "steps": ["First"], "list": "Work" }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

fn texted(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap()
}

#[test]
fn handing_a_step_with_a_note_to_a_task_leaves_the_note_on_the_first_task() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    let other = another_task(&mut talk);
    note_on(&served, &task, 1, "upload times out at 30s");

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": task, "step": "Upload", "to": other }),
    );

    let text = texted(&said);
    assert!(
        text.contains(
            "Its notes and records stay on \"Move payments to v2\", no longer on a step."
        ),
        "{text}"
    );
    let held = served.person().state();
    let from = &held.tasks[&person::task(&task)];
    assert_eq!(
        from.steps
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>(),
        ["Sign", "Resume a cut upload"]
    );
    let note = from
        .journal()
        .find(|e| e.body.contains("times out"))
        .unwrap();
    assert!(from.step(note.step.unwrap()).is_none());
    let there = &held.tasks[&person::task(&other)];
    assert!(there.steps.iter().any(|s| s.text == "Upload"));
}

#[test]
fn handing_steps_with_notes_and_records_names_how_many_stay() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    let other = another_task(&mut talk);
    note_on(&served, &task, 0, "signed with the test key");
    record_on(
        &served,
        &task,
        Some(1),
        tisty_core::model::RecordKind::Pr,
        "Upload fix",
        tisty_core::model::RecordStage::Open,
    );

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": task, "steps": ["Sign", "Upload", "Resume a cut upload"], "to": other }),
    );

    let text = texted(&said);
    assert!(
        text.contains("The notes and records of 2 of them stay on \"Move payments to v2\", no longer on a step."),
        "{text}"
    );
    let held = served.person().state();
    assert_eq!(held.tasks[&person::task(&task)].records.len(), 1);
}

#[test]
fn handing_a_step_with_a_note_to_the_person_leaves_the_note_on_the_task() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    note_on(&served, &task, 1, "needs a real device");

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": task, "step": "Upload", "to_person": true }),
    );

    let text = texted(&said);
    assert!(
        text.contains(
            "Its notes and records stay on \"Move payments to v2\", no longer on a step."
        ),
        "{text}"
    );
    let held = served.person().state();
    let from = &held.tasks[&person::task(&task)];
    assert!(from.journal().any(|e| e.body.contains("real device")));
    assert!(from.steps.iter().all(|s| s.text != "Upload"));
}

#[test]
fn handing_a_plain_step_says_nothing_about_notes_staying() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    let other = another_task(&mut talk);

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": task, "step": "Upload", "to": other }),
    );

    assert!(!texted(&said).contains("stay on"), "{said}");
}

#[test]
fn a_step_set_aside_is_still_refused_to_a_task_and_to_the_person() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    let other = another_task(&mut talk);
    set_aside(&served, &task, 1);

    for args in [
        json!({ "action": "remove", "task": task, "step": "Upload", "to": other }),
        json!({ "action": "remove", "task": task, "step": "Upload", "to_person": true }),
    ] {
        let refused = talk.refused("task_edit_steps", args);
        assert!(refused.contains("nothing was taken off"), "{refused}");
    }
    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "remove", "task": task, "step": "Upload" }),
    );
    assert!(
        refused.contains("is discarded, with why, so it is not removed: it stays in sight."),
        "{refused}"
    );
    let held = served.person().state();
    assert_eq!(held.tasks[&person::task(&task)].steps.len(), 3);
}

#[test]
fn taking_off_a_step_with_a_note_is_still_refused_without_a_hand_over() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    note_on(&served, &task, 1, "upload times out at 30s");

    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "remove", "task": task, "step": "Upload" }),
    );

    assert!(
        refused
            .contains("has notes, records or a page, so it is not removed: discard it with `why`"),
        "{refused}"
    );
    let held = served.person().state();
    assert_eq!(held.tasks[&person::task(&task)].steps.len(), 3);
}

#[test]
fn saying_done_with_steps_unticked_names_the_records_still_open() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Fix the upload",
        RecordStage::Failed,
    );
    record_on(
        &served,
        &task,
        None,
        RecordKind::Issue,
        "Cut uploads",
        RecordStage::Open,
    );
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Old try",
        RecordStage::Merged,
    );

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );

    assert!(
        refused.contains(
            "Still open on it: pull request \"Fix the upload\" (failed), issue \"Cut uploads\" (open)."
        ),
        "{refused}"
    );
    assert!(!refused.contains("Old try"), "{refused}");
}

#[test]
fn saying_done_names_the_records_still_open_up_to_five() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Many fronts", "steps": ["Only"], "list": "Work" }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Only" }),
    );
    for n in 0..7 {
        record_on(
            &served,
            &task,
            None,
            RecordKind::Pr,
            &format!("PR {n}"),
            RecordStage::Open,
        );
    }

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );

    let text = texted(&said);
    assert!(
        text.starts_with("Said done, not published: PR \"PR 0\" (open, pr-"),
        "{text}"
    );
    assert!(text.contains("PR \"PR 4\" (open, pr-"), "{text}");
    assert!(text.contains(", and 2 more. "), "{text}");
    assert!(!text.contains("PR 5"), "{text}");
}

#[test]
fn saying_done_names_a_record_with_no_link_as_a_branch() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    let id = person::task(&task);
    served.person().does(tisty_core::Op::TaskRecord {
        id,
        d: tisty_core::event::RecordAdd::new(
            ulid::Ulid::generate(),
            RecordKind::Pr,
            "Fix the upload",
            RecordStage::Open,
        ),
    });

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );

    assert!(
        refused.contains("Still open on it: branch \"Fix the upload\" (open)."),
        "{refused}"
    );
    assert!(
        !refused.contains("pull request \"Fix the upload\""),
        "{refused}"
    );
}

#[test]
fn saying_done_with_records_open_says_not_published_first_and_not_the_closed_ones() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    for step in ["Sign", "Upload", "Resume a cut upload"] {
        talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": task, "step": step }),
        );
    }
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Fix the upload",
        RecordStage::Open,
    );
    record_on(
        &served,
        &task,
        None,
        RecordKind::Issue,
        "Cut uploads",
        RecordStage::Open,
    );

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );

    let text = texted(&said);
    assert!(
        text.starts_with("Said done, not published: PR \"Fix the upload\" (open, pr-"),
        "{text}"
    );
    assert!(
        text.contains("issue \"Cut uploads\" (open, issue-"),
        "{text}"
    );
    assert!(
        text.contains("stays open until the person decides; do not wait for merging"),
        "{text}"
    );
    assert!(!text.contains("Still open on it"), "{text}");
}

#[test]
fn saying_done_with_every_record_closed_names_none_and_not_doing_never_does() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    let other = {
        let said = talk.call(
            "task_create",
            json!({ "for": "agent", "title": "Left alone", "steps": ["Only"], "list": "Work" }),
        );
        shown(&said)["id"].as_str().unwrap().to_string()
    };
    for step in ["Sign", "Upload", "Resume a cut upload"] {
        talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": task, "step": step }),
        );
    }
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Fix the upload",
        RecordStage::Merged,
    );
    record_on(
        &served,
        &task,
        None,
        RecordKind::Issue,
        "Cut uploads",
        RecordStage::Discarded,
    );
    record_on(
        &served,
        &other,
        None,
        RecordKind::Pr,
        "Still going",
        RecordStage::Open,
    );

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );
    assert!(!texted(&said).contains("Still open"), "{said}");

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "not_doing", "task": other, "body": "Not worth it." }),
    );
    assert!(!texted(&said).contains("Still open"), "{said}");
}

#[test]
fn a_step_set_aside_is_counted_as_discarded_in_the_read_and_in_the_words() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    set_aside(&served, &task, 2);

    let read = talk.call("workspace_read", json!({ "task": task }));

    assert_eq!(shown(&read)["state"]["discarded"], 1, "{read}");
    assert!(shown(&read)["state"].get("dropped").is_none(), "{read}");
    let text = texted(&read);
    assert!(text.contains(", 1 discarded"), "{text}");
    assert!(!text.contains("dropped"), "{text}");
}

fn finished(talk: &mut Connection) -> String {
    let task = proposes(talk);
    for step in ["Sign", "Upload", "Resume a cut upload"] {
        talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": task, "step": step }),
        );
    }
    task
}

fn branch_on(served: &Served, task: &str, title: &str) {
    served.person().does(tisty_core::Op::TaskRecord {
        id: person::task(task),
        d: tisty_core::event::RecordAdd::new(
            ulid::Ulid::generate(),
            tisty_core::model::RecordKind::Pr,
            title,
            tisty_core::model::RecordStage::Open,
        ),
    });
}

fn resolved_mark(served: &Served, task: &str) -> bool {
    served.person().state().tasks[&person::task(task)]
        .resolved
        .is_some()
}

fn done(talk: &mut Connection, task: &str) -> Value {
    talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    )
}

#[test]
fn done_is_refused_while_a_pull_request_failed_and_says_the_way_out() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Fix the upload",
        RecordStage::Failed,
    );

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );

    assert!(
        refused.contains("still has the failed PR \"Fix the upload\" (pr-"),
        "{refused}"
    );
    assert!(refused.contains("`stage: \"fixed\"`"), "{refused}");
    assert!(refused.ends_with("Nothing was said."), "{refused}");
    assert!(!resolved_mark(&served, &task));

    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Passing now.",
                "record": { "kind": "pr", "stage": "fixed", "url": "https://github.com/o/r/pull/14" } }),
    );
    let said = done(&mut talk, &task);
    assert!(
        texted(&said).starts_with("Said done, not published: PR \"Fix the upload\" (fixed, pr-"),
        "{said}"
    );
    assert!(resolved_mark(&served, &task));
}

#[test]
fn done_is_refused_while_a_failed_branch_with_no_link_is_open() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    served.person().does(tisty_core::Op::TaskRecord {
        id: person::task(&task),
        d: tisty_core::event::RecordAdd::new(
            ulid::Ulid::generate(),
            RecordKind::Pr,
            "Try it",
            RecordStage::Failed,
        ),
    });

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );

    assert!(
        refused.contains("still has the failed PR record \"Try it\" with no link or branch (pr-"),
        "{refused}"
    );
    assert!(!resolved_mark(&served, &task));
}

#[test]
fn done_is_refused_while_a_pending_item_is_open() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pending,
        "Wait for the key",
        RecordStage::Open,
    );

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );

    assert!(
        refused.contains("still has the pending item \"Wait for the key\" (pending-"),
        "{refused}"
    );
    assert!(refused.ends_with("Nothing was said."), "{refused}");
    assert!(!resolved_mark(&served, &task));
    let held = served.person().state();
    assert_eq!(held.tasks[&person::task(&task)].log.len(), 0);
}

#[test]
fn done_with_an_open_pull_request_is_said_first_and_names_it() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Move payments",
        RecordStage::Open,
    );

    let said = done(&mut talk, &task);

    let text = texted(&said);
    assert!(
        text.starts_with("Said done, not published: PR \"Move payments\" (open, pr-"),
        "{text}"
    );
    assert!(
        text.contains(
            "\"Move payments to v2\" stays open until the person decides; do not wait for merging: record each `merged` or `solved` when it lands."
        ),
        "{text}"
    );
    assert_eq!(shown(&said)["left_open"], json!({ "prs": 1, "issues": 0 }));
    assert!(resolved_mark(&served, &task));
}

#[test]
fn done_with_a_branch_without_a_pull_request_reads_as_not_published() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    branch_on(&served, &task, "feat/payments");
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Move payments",
        RecordStage::Open,
    );
    record_on(
        &served,
        &task,
        None,
        RecordKind::Issue,
        "Cut uploads",
        RecordStage::Open,
    );

    let said = done(&mut talk, &task);

    let text = texted(&said);
    assert!(
        text.starts_with(
            "Said done, not published: PR record \"feat/payments\" with no link or branch (pr-"
        ),
        "{text}"
    );
    assert!(text.contains("PR \"Move payments\" (open, pr-"), "{text}");
    assert!(
        text.contains("issue \"Cut uploads\" (open, issue-"),
        "{text}"
    );
    assert_eq!(
        shown(&said)["left_open"],
        json!({ "prs": 1, "issues": 1, "branches": 1 }),
        "{said}"
    );
}

#[test]
fn the_qualifier_goes_once_the_record_is_merged() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Move payments",
        RecordStage::Merged,
    );

    let said = done(&mut talk, &task);

    let text = texted(&said);
    assert!(
        text.starts_with("Said done: \"Move payments to v2\"."),
        "{text}"
    );
    assert!(
        text.contains("It stays open until the person decides."),
        "{text}"
    );
    assert!(!text.contains("not published"), "{text}");
    assert!(shown(&said).get("left_open").is_none(), "{said}");
}

#[test]
fn not_doing_is_never_held_by_records() {
    use tisty_core::model::{RecordKind, RecordStage};
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pr,
        "Fix the upload",
        RecordStage::Failed,
    );
    record_on(
        &served,
        &task,
        None,
        RecordKind::Pending,
        "Wait for the key",
        RecordStage::Open,
    );
    branch_on(&served, &task, "feat/payments");

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "not_doing", "task": task, "body": "Not worth it." }),
    );

    let text = texted(&said);
    assert!(text.starts_with("Said it will not be done:"), "{text}");
    assert!(!text.contains("not published"), "{text}");
    assert!(shown(&said).get("left_open").is_none(), "{said}");
    assert!(resolved_mark(&served, &task));
}

#[test]
fn a_state_opening_with_its_own_heading_leaves_one_state_heading_and_a_prose_first_line() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);

    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "### State\n**Done:** signing works." }),
    );

    let page = served.page(&task);
    assert!(!page.contains("#### State"), "{page}");
    assert!(!page.contains("### State"), "{page}");
    assert_eq!(page.matches("State").count(), 1, "{page}");
    let state = tisty_core::task_state::said(&page).unwrap();
    assert!(state.contains("**Done:** signing works."), "{state}");
    let root = served.home.path().join("data");
    let paths = tisty_core::Paths::new(root, served.home.path().join("config"));
    let held = served.person().state();
    let line = tisty_core::task_state::first_line(&paths, &held, &held.tasks[&person::task(&task)]);
    assert_eq!(line.as_deref(), Some("**Done:** signing works."));
}

#[test]
fn the_first_append_on_a_task_without_a_page_answers_its_page_and_print() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);

    let said = talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": task, "content": "Opened the page." }),
    );

    let file = served.file(&task);
    assert_eq!(shown(&said)["doc"], file.as_str(), "{said}");
    let read = talk.call("workspace_read", json!({ "doc": file }));
    assert_eq!(
        shown(&said)["print"].as_str().unwrap(),
        shown(&read)["print"].as_str().unwrap(),
        "{said}"
    );
}

#[test]
fn an_append_on_a_task_answers_its_page_and_a_print_a_positional_patch_accepts() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposes(&mut talk);

    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": task, "content": "Opened the page." }),
    );
    let said = talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": task, "content": "Tried the old signatures first." }),
    );

    let file = served.file(&task);
    assert_eq!(shown(&said)["doc"], file.as_str(), "{said}");
    let read = talk.call("workspace_read", json!({ "doc": file }));
    let print = shown(&said)["print"].as_str().unwrap();
    assert_eq!(print, shown(&read)["print"].as_str().unwrap(), "{said}");
    let body = shown(&read)["body"].as_str().unwrap();
    let line = body
        .lines()
        .position(|one| one.contains("Tried the old signatures first."))
        .unwrap()
        + 1;

    talk.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": file, "from": line, "to": line, "print": print,
            "content": "Tried the old signatures first, then the new ones." }),
    );

    let page = served.page(&task);
    assert!(page.contains("then the new ones."), "{page}");
}
