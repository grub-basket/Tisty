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

fn proposed(talk: &mut Connection, title: &str) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Personal", "steps": ["one", "two"] }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

#[test]
fn the_trail_of_a_task_tells_its_chapters() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.adds_step(id, "Write it");
    person.adds_step(id, "Send it");
    person.ticks(id, 1);
    let mut talk = served.connect();

    let said = talk.call(
        "workspace_read",
        json!({ "task": id.to_string(), "view": "trail" }),
    );

    let trail = shown(&said)["trail"].as_array().unwrap();
    let chapters: Vec<&str> = trail
        .iter()
        .map(|one| one["chapter"].as_str().unwrap())
        .collect();
    assert_eq!(chapters, ["born", "planned", "planned", "ticked"], "{said}");
    assert_eq!(trail[1]["text"], "Write it");
    assert!(shown(&said).get("trail_earlier").is_none());
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("Its trail, latest 4"), "{told}");
}

#[test]
fn a_trail_asked_for_a_document_is_refused() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();

    let said = talk.refused("workspace_read", json!({ "doc": doc, "view": "trail" }));

    assert!(said.contains("task"), "{said}");
}

#[test]
fn a_ref_on_a_task_not_kept_in_layers_is_refused_and_the_task_reads_as_before() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    served.person().kept_before_layers();
    let said = talk.refused("workspace_read", json!({ "task": task, "ref": "s-abc123" }));

    assert!(said.contains("kept in layers"), "{said}");
    served.person().kept_before_layers();
    let plain = talk.call("workspace_read", json!({ "task": task }));
    assert_eq!(
        shown(&plain)["steps"].as_array().unwrap().len(),
        2,
        "{plain}"
    );
    assert!(shown(&plain).get("steps_left").is_none());
}

#[test]
fn a_step_is_ticked_by_its_ref_and_by_its_words_alike() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let steps = served.person().state().tasks[&id].steps.clone();
    let written = steps[0].id.to_string().to_ascii_lowercase();
    let by_ref = format!("s-{}", &written[20..]);

    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": by_ref.to_ascii_uppercase() }),
    );
    let state = served.person().state();
    assert!(
        state.tasks[&id].steps[0].done,
        "the first step was not ticked"
    );
    assert!(!state.tasks[&id].steps[1].done);

    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "two" }),
    );
    assert!(served.person().state().tasks[&id].steps[1].done);
}

#[test]
fn a_step_named_by_a_ref_nobody_goes_by_is_not_ticked() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);

    talk.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "s-zzzzzz" }),
    );

    assert!(
        served.person().state().tasks[&id]
            .steps
            .iter()
            .all(|one| !one.done)
    );
}

#[test]
fn a_trail_masks_a_local_path_and_says_so() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.notes(
        id,
        "See C:\\Users\\someone\\Documents\\x.pdf and /home/someone/y.pdf",
    );
    let mut talk = served.connect();

    let said = talk.call(
        "workspace_read",
        json!({ "task": id.to_string(), "view": "trail" }),
    );

    let whole = shown(&said).to_string();
    assert!(!whole.contains("someone"), "{whole}");
    assert!(whole.contains("[path]"), "{whole}");
    assert!(shown(&said)["unpathed"].is_string(), "{whole}");
    assert!(
        !said["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("someone")
    );
}

#[test]
fn a_long_note_reads_clipped_in_the_trail_and_says_so() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.notes(id, &"long ".repeat(100));
    let mut talk = served.connect();

    let said = talk.call(
        "workspace_read",
        json!({ "task": id.to_string(), "view": "trail" }),
    );

    let page = shown(&said)["trail"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["cut"] == true)
        .unwrap_or_else(|| panic!("no page was cut: {said}"));
    let body = page
        .as_object()
        .unwrap()
        .values()
        .filter_map(Value::as_str)
        .max_by_key(|one| one.chars().count())
        .unwrap();
    assert!(body.chars().count() <= 301, "{}", body.chars().count());
    assert!(body.ends_with('…'), "{body}");
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("(cut)"), "{told}");
}

#[test]
fn full_on_a_task_not_kept_in_layers_is_refused_naming_full() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    served.person().kept_before_layers();
    let said = talk.refused("workspace_read", json!({ "task": task, "full": true }));

    assert!(said.contains("`full`"), "{said}");
    assert!(said.contains("kept in layers"), "{said}");
}

#[test]
fn a_trail_refuses_the_keys_of_a_tasks_own_read_naming_the_key() {
    let served = Served::new();
    let id = served.person().id_of("algo mio").to_string();
    let mut talk = served.connect();

    for (key, held) in [
        ("ref", json!("s-abc123")),
        ("full", json!(true)),
        ("fields", json!(["title"])),
        ("notes", json!(3)),
    ] {
        let said = talk.refused(
            "workspace_read",
            json!({ "task": id, "view": "trail", key: held }),
        );
        assert!(said.contains(&format!("`{key}`")), "{said}");
    }
}

#[test]
fn a_hidden_task_has_no_trail_to_read() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.hides(id);
    let mut talk = served.connect();

    let said = talk.refused(
        "workspace_read",
        json!({ "task": id.to_string(), "view": "trail" }),
    );

    assert!(
        said.contains(&format!("no task here has the id {id}")),
        "{said}"
    );
    assert!(
        said.contains("Look it up again with `workspace_search`."),
        "{said}"
    );
}

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const URL: &str = "https://github.com/Owner/Repo/pull/12";

fn step_ref(served: &Served, task: &str, place: usize) -> String {
    let id = person::task(task);
    let written = served.person().state().tasks[&id].steps[place]
        .id
        .to_string()
        .to_ascii_lowercase();
    format!("s-{}", &written[20..])
}

fn record_args(task: &str, body: &str, record: Value) -> Value {
    json!({ "action": "add", "task": task, "body": body, "record": record })
}

fn files_a_pr(talk: &mut Connection, task: &str) -> String {
    let said = talk.call(
        "task_note",
        record_args(
            task,
            "Export the data\nCI is green",
            json!({ "kind": "pr", "stage": "open", "url": URL, "branch": "feat/export", "commit": SHA }),
        ),
    );
    shown(&said)["record"].as_str().unwrap().to_string()
}

fn records_of(served: &Served, task: &str) -> Vec<tisty_core::model::Record> {
    served.person().state().tasks[&person::task(task)]
        .records
        .clone()
}

#[test]
fn discarding_without_why_is_refused_with_what_it_needs() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two" }),
    );

    assert!(said.contains("`discard` needs `why`"), "{said}");
    assert!(
        served.person().state().tasks[&person::task(&task)].steps[1]
            .dropped
            .is_none()
    );
}

#[test]
fn a_why_with_control_characters_is_refused_and_nothing_is_discarded() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two", "why": "gone\u{1b}[2J" }),
    );

    assert!(said.contains("carries control characters"), "{said}");
    assert!(
        served.person().state().tasks[&person::task(&task)].steps[1]
            .dropped
            .is_none()
    );
}

#[test]
fn a_why_with_a_newline_or_a_tab_is_still_accepted() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two", "why": "Folded\n\tinto the first" }),
    );

    let steps = served.person().state().tasks[&person::task(&task)]
        .steps
        .clone();
    assert_eq!(
        steps[1].dropped.as_ref().unwrap().why,
        "Folded\n\tinto the first"
    );
}

#[test]
fn a_step_discarded_keeps_its_why_and_stays_in_the_steps() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two", "why": "Folded into the first" }),
    );

    let steps = served.person().state().tasks[&person::task(&task)]
        .steps
        .clone();
    assert_eq!(steps.len(), 2);
    assert_eq!(
        steps[1].dropped.as_ref().unwrap().why,
        "Folded into the first"
    );
    assert!(steps[0].dropped.is_none());
}

#[test]
fn a_ticked_step_is_not_discarded() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "one" }),
    );

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "one", "why": "No" }),
    );

    assert!(
        said.contains("is ticked done; untick it before discarding it."),
        "{said}"
    );
}

#[test]
fn a_record_named_by_its_ref_is_discarded_with_the_steps_call() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = files_a_pr(&mut talk, &task);

    talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "steps": [record], "why": "Superseded" }),
    );

    let records = records_of(&served, &task);
    assert_eq!(records[0].stage, tisty_core::model::RecordStage::Discarded);
    assert_eq!(records[0].why.as_deref(), Some("Superseded"));
}

#[test]
fn discarding_a_step_names_the_open_record_on_it_that_was_not_named() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Export the data", "step": "one",
            "record": { "kind": "pr", "stage": "open", "url": URL },
        }),
    );
    let record = records_of(&served, &task)[0].id;
    assert!(records_of(&served, &task)[0].step.is_some());

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "one", "why": "Not needed" }),
    );

    let open = shown(&said)["still_open"].as_array().unwrap();
    assert_eq!(open.len(), 1, "{said}");
    assert!(open[0].as_str().unwrap().starts_with("pr-"), "{said}");
    let state = served.person().state();
    let task_now = &state.tasks[&person::task(&task)];
    assert!(task_now.record(record).unwrap().stage.open());
}

#[test]
fn a_step_discarded_comes_back_with_undiscard_and_a_record_is_not_brought_back() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let record = files_a_pr(&mut talk, &task);
    talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two", "why": "No" }),
    );

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "undiscard", "task": task, "step": record }),
    );
    assert!(said.contains("is a record"), "{said}");
    assert!(
        served.person().state().tasks[&id].steps[1]
            .dropped
            .is_some()
    );

    talk.call(
        "task_edit_steps",
        json!({ "action": "undiscard", "task": task, "step": "two" }),
    );
    assert!(
        served.person().state().tasks[&id].steps[1]
            .dropped
            .is_none()
    );
}

#[test]
fn a_step_and_a_record_are_marked_important_and_unmarked() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let record = files_a_pr(&mut talk, &task);
    let step = served.person().state().tasks[&id].steps[0].id;
    let held = records_of(&served, &task)[0].id;

    talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": ["one", record] }),
    );
    let state = served.person().state();
    assert!(state.tasks[&id].important(step).is_some());
    assert!(state.tasks[&id].important(held).is_some());

    talk.call(
        "task_edit_steps",
        json!({ "action": "unimportant", "task": task, "steps": ["one", record] }),
    );
    assert!(served.person().state().tasks[&id].marks.is_empty());
}

#[test]
fn marking_an_unknown_ref_important_is_refused() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "step": "s-zzzzzz" }),
    );

    assert!(
        said.contains("is not a step, a record or a note of this task"),
        "{said}"
    );
}

#[test]
fn a_notes_id_opens_the_note_on_a_read_and_is_a_ref_for_nothing_but_a_mark() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    served
        .person()
        .notes(id, &format!("{}END", "n".repeat(3_000)));
    let note = served.person().state().tasks[&id].log[0].id.to_string();

    let read = talk.call("workspace_read", json!({ "task": task, "ref": note }));
    assert!(told(&read).contains("END"), "{read}");
    assert_eq!(shown(&read)["note"], note, "{read}");

    for action in ["discard", "undiscard"] {
        let said = talk.refused(
            "task_edit_steps",
            json!({ "action": action, "task": task, "steps": [note], "why": "no" }),
        );
        assert!(!said.is_empty());
    }
    assert!(served.person().state().tasks[&id].marks.is_empty());
}

fn marked_notes(served: &Served, task: &str) -> Vec<tisty_core::model::LogEntry> {
    let state = served.person().state();
    let one = &state.tasks[&person::task(task)];
    one.log
        .iter()
        .filter(|note| one.important(note.id).is_some())
        .cloned()
        .collect()
}

#[test]
fn a_note_added_important_is_written_and_marked_in_one_go_and_the_reply_says_so() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);

    let said = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Decided: keep the cache\nIt is cheap", "important": true }),
    );

    assert_eq!(shown(&said)["important"], true, "{said}");
    assert!(told(&said).contains("Marked important:"), "{said}");
    let kept = marked_notes(&served, &task);
    assert_eq!(kept.len(), 1);
    assert_eq!(
        kept[0].id.to_string(),
        shown(&said)["note"].as_str().unwrap()
    );
    let state = served.person().state();
    assert!(state.tasks[&id].important(kept[0].id).is_some());

    let read = talk.call("workspace_read", json!({ "task": task }));
    assert_eq!(shown(&read)["important"][0]["note"], kept[0].id.to_string());
    assert_eq!(
        shown(&read)["important"][0]["text"],
        "Decided: keep the cache"
    );
    assert!(told(&read).contains("Marked important:"), "{read}");
}

#[test]
fn a_note_added_plain_or_with_important_false_is_not_marked() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let plain = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "plain" }),
    );
    let off = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "off", "important": false }),
    );

    for said in [&plain, &off] {
        assert!(shown(said).get("important").is_none(), "{said}");
        assert!(!told(said).contains("Marked important"), "{said}");
    }
    assert!(marked_notes(&served, &task).is_empty());
}

#[test]
fn important_does_not_go_with_a_reword_nor_with_a_record() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    served.person().notes(id, "first take");
    let note = served.person().state().tasks[&id].log[0].id.to_string();

    let said = talk.refused(
        "task_note",
        json!({ "action": "reword", "task": task, "note": note, "body": "second take", "important": true }),
    );
    assert!(
        said.contains("`important` goes with `action: \"add\"`"),
        "{said}"
    );
    assert!(said.contains("task_edit_steps"), "{said}");

    let said = talk.refused(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Export the data", "important": true,
            "record": { "kind": "pr", "stage": "open", "url": URL, "branch": "feat/export", "commit": SHA },
        }),
    );
    assert!(said.contains("`important` goes on a plain note"), "{said}");
    assert!(said.contains("Nothing was written."), "{said}");

    let state = served.person().state();
    assert_eq!(state.tasks[&id].log.len(), 1);
    assert!(state.tasks[&id].records.is_empty());
    assert!(state.tasks[&id].marks.is_empty());
}

#[test]
fn a_note_kept_is_marked_by_its_whole_id_and_unmarked_the_same_way() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    served.person().notes(id, "Blocked: waiting on the review");
    let note = served.person().state().tasks[&id].log[0].id.to_string();

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": [note] }),
    );
    assert!(told(&said).contains(&format!("note {note}")), "{said}");
    assert_eq!(marked_notes(&served, &task).len(), 1);

    let again = talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": [note] }),
    );
    assert!(told(&again).contains("Nothing new marked"), "{again}");
    assert_eq!(marked_notes(&served, &task).len(), 1);

    let read = talk.call("workspace_read", json!({ "task": task }));
    assert_eq!(shown(&read)["important"][0]["note"], note, "{read}");

    let off = talk.call(
        "task_edit_steps",
        json!({ "action": "unimportant", "task": task, "steps": [note.to_lowercase()] }),
    );
    assert!(told(&off).contains(&format!("note {note}")), "{off}");
    assert!(marked_notes(&served, &task).is_empty());
}

#[test]
fn marking_a_step_a_record_and_a_note_together_names_each_by_its_own_name() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let record = files_a_pr(&mut talk, &task);
    served.person().notes(id, "Decided: go");
    let note = served.person().state().tasks[&id].log[0].id.to_string();

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": ["one", record, note] }),
    );

    let text = told(&said);
    assert!(text.contains(&format!("note {note}")), "{text}");
    assert!(text.contains(&record), "{text}");
    assert_eq!(served.person().state().tasks[&id].marks.len(), 3);
}

#[test]
fn why_with_any_action_but_discard_is_refused() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "one", "why": "Because" }),
    );

    assert!(said.contains("`why`"), "{said}");
    assert!(
        served.person().state().tasks[&person::task(&task)]
            .steps
            .iter()
            .all(|one| !one.done)
    );
}

#[test]
fn a_note_is_on_a_step_named_by_its_ref_and_by_its_words() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let by_ref = step_ref(&served, &task, 0);

    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "first word", "step": by_ref }),
    );
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "second word", "step": "two" }),
    );

    let state = served.person().state();
    let log = &state.tasks[&id].log;
    let first = state.tasks[&id].steps[0].id;
    let second = state.tasks[&id].steps[1].id;
    let on = |body: &str| log.iter().find(|one| one.body == body).unwrap().step;
    assert_eq!(on("first word"), Some(first));
    assert_eq!(on("second word"), Some(second));
}

#[test]
fn a_pull_request_is_filed_with_its_repo_titled_by_the_first_line() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Export the data\nCI is green",
            json!({ "kind": "pr", "stage": "open", "url": URL, "branch": "feat/export", "commit": SHA }),
        ),
    );

    assert!(shown(&said)["record"].as_str().unwrap().starts_with("pr-"));
    assert_eq!(shown(&said)["repo"], "github.com/owner/repo");
    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].title, "Export the data");
    assert_eq!(records[0].why.as_deref(), Some("CI is green"));
    assert_eq!(records[0].repo.as_deref(), Some("github.com/owner/repo"));
    assert_eq!(records[0].branch.as_deref(), Some("feat/export"));
    assert_eq!(records[0].commit.as_deref(), Some(SHA));
}

#[test]
fn the_same_link_and_the_ref_move_the_record_and_keep_its_title() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = files_a_pr(&mut talk, &task);

    talk.call(
        "task_note",
        record_args(
            &task,
            "Something else entirely",
            json!({ "stage": "failed", "url": URL }),
        ),
    );
    let one = &records_of(&served, &task)[0];
    assert_eq!(one.stage, tisty_core::model::RecordStage::Failed);
    assert_eq!(one.title, "Export the data");
    assert_eq!(one.why.as_deref(), Some("Something else entirely"));

    talk.call(
        "task_note",
        record_args(&task, "Landed", json!({ "stage": "merged", "ref": record })),
    );
    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].stage, tisty_core::model::RecordStage::Merged);
    assert_eq!(records[0].title, "Export the data");
}

#[test]
fn two_agent_connections_filing_the_same_link_meet_in_one_record() {
    let served = Served::new();
    let mut first = served.connect();
    let mut second = served.connect();
    let task = proposed(&mut first, "Plan the week");

    for talk in [&mut first, &mut second] {
        talk.call(
            "task_note",
            record_args(
                &task,
                "Export the data",
                json!({ "kind": "pr", "stage": "open", "url": URL }),
            ),
        );
    }

    assert_eq!(records_of(&served, &task).len(), 1);
}

#[test]
fn a_record_that_does_not_fit_is_refused_and_nothing_is_written() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let cases = [
        (json!({ "stage": "open", "url": URL }), "needs `kind`"),
        (
            json!({ "kind": "pr", "stage": "solved", "url": URL }),
            "A pull request takes `open`, `failed`, `fixed`, `merged` or `discarded`.",
        ),
        (
            json!({ "kind": "issue", "stage": "merged" }),
            "An issue or a pending item takes `open`, `solved` or `discarded`.",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "url": URL, "commit": "abc1234" }),
            "is not a whole commit",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "url": "C:\\Users\\someone\\repo" }),
            "is not a web link",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "url": "https://me:ghp_secret@github.com/o/r/pull/5" }),
            "a name, a password or a key",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "url": "https://github.com/o/r/pull/5/\u{1b}[31m" }),
            "is not a web link",
        ),
        (
            json!({ "kind": "issue", "stage": "open", "url": "https://github.com/o/r/issues/3", "branch": "feat/x" }),
            "belong to a pull request",
        ),
        (
            json!({ "kind": "issue", "stage": "open", "repo": "github.com/o/r" }),
            "belong to a pull request",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "repo": "/home/someone/repo", "branch": "feat/x" }),
            "is not a repo",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "url": URL, "name": "Mine" }),
            "`name` is not something `record` takes",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "url": URL, "name": "Mine" }),
            "Without `title`, its title is the body's first line.",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "url": URL, "title": "Two\nlines" }),
            "`title` names the record in one line of at most 200 characters",
        ),
        (
            json!({ "kind": "pr", "stage": "open", "url": URL, "title": "t".repeat(201) }),
            "`title` names the record in one line of at most 200 characters",
        ),
    ];
    for (record, said) in cases {
        let refused = talk.refused("task_note", record_args(&task, "A title", record));
        assert!(refused.contains(said), "{said}: {refused}");
    }
    assert!(records_of(&served, &task).is_empty());
}

#[test]
fn a_pull_request_with_only_a_branch_gains_its_link_by_ref_and_keeps_its_title() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Export the data\nPaused: waits for PR 7",
            json!({
                "kind": "pr", "stage": "open", "repo": "https://github.com/Owner/Repo.git",
                "branch": "feat/export", "commit": SHA,
            }),
        ),
    );
    let record = shown(&said)["record"].as_str().unwrap().to_string();
    let one = &records_of(&served, &task)[0];
    assert_eq!(one.url, None);
    assert_eq!(one.repo.as_deref(), Some("github.com/owner/repo"));
    assert_eq!(one.branch.as_deref(), Some("feat/export"));
    assert_eq!(one.commit.as_deref(), Some(SHA));

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Opened",
            json!({ "stage": "open", "ref": record, "url": URL }),
        ),
    );

    assert!(
        said["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("It was a branch with no pull request; it is the pull request"),
        "{said}"
    );
    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].title, "Export the data");
    assert_eq!(records[0].url.as_deref(), Some(URL));
    assert_eq!(records[0].repo.as_deref(), Some("github.com/owner/repo"));
    assert_eq!(records[0].branch.as_deref(), Some("feat/export"));
}

#[test]
fn a_pull_request_with_only_a_branch_gains_its_link_by_the_same_branch() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        record_args(
            &task,
            "Export the data",
            json!({ "kind": "pr", "stage": "open", "repo": "github.com/owner/repo", "branch": "feat/export" }),
        ),
    );
    let before = records_of(&served, &task)[0].id;

    talk.call(
        "task_note",
        record_args(
            &task,
            "Opened",
            json!({ "kind": "pr", "stage": "open", "url": URL, "branch": "feat/export" }),
        ),
    );

    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].id, before);
    assert_eq!(records[0].title, "Export the data");
    assert_eq!(records[0].url.as_deref(), Some(URL));
    assert_eq!(records[0].repo.as_deref(), Some("github.com/owner/repo"));
}

fn closed_with_an_open_pr(served: &Served) -> (String, String) {
    let mut talk = served.connect();
    let id = served.person().id_of("algo mio");
    let task = id.to_string();
    let record = files_a_pr(&mut talk, &task);
    served.person().closes(id);
    (task, record)
}

#[test]
fn a_task_the_person_closed_hears_its_open_pull_request_merged_and_stays_closed() {
    let served = Served::new();
    let (task, record) = closed_with_an_open_pr(&served);
    let id = person::task(&task);
    let entries = served.person().state().tasks[&id].log.len();
    let mut talk = served.connect();

    talk.call(
        "task_note",
        record_args(&task, "Landed", json!({ "stage": "merged", "ref": record })),
    );

    let state = served.person().state();
    assert_eq!(
        state.tasks[&id].records[0].stage,
        tisty_core::model::RecordStage::Merged
    );
    assert!(!state.tasks[&id].is_open());
    assert_eq!(state.tasks[&id].log.len(), entries);
}

#[test]
fn a_closed_task_refuses_everything_but_an_open_record_ending() {
    let served = Served::new();
    let (task, record) = closed_with_an_open_pr(&served);
    let id = person::task(&task);
    let mut talk = served.connect();

    let cases = [
        record_args(
            &task,
            "New",
            json!({ "kind": "pr", "stage": "open", "url": "https://github.com/o/r/pull/99" }),
        ),
        record_args(&task, "Back", json!({ "stage": "open", "ref": record })),
        record_args(
            &task,
            "Branch",
            json!({ "stage": "merged", "ref": record, "branch": "feat/other" }),
        ),
        record_args(
            &task,
            "Repo",
            json!({ "stage": "merged", "ref": record, "repo": "github.com/o/r" }),
        ),
        record_args(
            &task,
            "Named",
            json!({ "stage": "merged", "ref": record, "title": "Another name" }),
        ),
        json!({ "action": "add", "task": task, "body": "On a step", "step": "one",
            "record": { "stage": "merged", "ref": record } }),
        json!({ "action": "add", "task": task, "body": "A plain note" }),
    ];
    for args in cases {
        talk.refused("task_note", args);
    }
    talk.refused(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "one", "why": "No" }),
    );

    let state = served.person().state();
    assert_eq!(
        state.tasks[&id].records[0].stage,
        tisty_core::model::RecordStage::Open
    );
    assert_eq!(state.tasks[&id].records.len(), 1);
}

#[test]
fn a_closed_task_takes_a_record_ending_that_repeats_its_own_title() {
    let served = Served::new();
    let (task, _record) = closed_with_an_open_pr(&served);
    let id = person::task(&task);
    let mut talk = served.connect();

    talk.call(
        "task_note",
        record_args(
            &task,
            "Landed",
            json!({ "url": URL, "stage": "merged", "title": "Export the data" }),
        ),
    );

    let state = served.person().state();
    assert_eq!(
        state.tasks[&id].records[0].stage,
        tisty_core::model::RecordStage::Merged
    );
    assert_eq!(state.tasks[&id].records[0].title, "Export the data");
    assert!(!state.tasks[&id].is_open());
}

#[test]
fn a_hidden_closed_task_does_not_hear_its_pull_request_end() {
    let served = Served::new();
    let (task, record) = closed_with_an_open_pr(&served);
    let id = person::task(&task);
    served.person().hides(id);
    let mut talk = served.connect();

    talk.refused(
        "task_note",
        record_args(&task, "Landed", json!({ "stage": "merged", "ref": record })),
    );

    assert_eq!(
        served.person().state().tasks[&id].records[0].stage,
        tisty_core::model::RecordStage::Open
    );
}

#[test]
fn ticking_a_discarded_step_says_so_and_it_is_no_longer_discarded() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two", "why": "No" }),
    );

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "two" }),
    );

    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(
        told.contains(
            "\"two\" was discarded; ticking it says it was done after all, and it is no longer discarded."
        ),
        "{told}"
    );
    let step = &served.person().state().tasks[&person::task(&task)].steps[1];
    assert!(step.done);
    assert!(step.dropped.is_none());
}

#[test]
fn a_step_with_a_note_is_not_removed_and_the_refusal_says_to_discard_it() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "It times out", "step": "two" }),
    );

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "remove", "task": task, "step": "two" }),
    );

    assert!(
        said.contains(
            "\"two\" has notes, records or a page, so it is not removed: discard it with `why` and it stays in sight."
        ),
        "{said}"
    );
    assert_eq!(
        served.person().state().tasks[&person::task(&task)]
            .steps
            .len(),
        2
    );
}

#[test]
fn a_discarded_step_survives_an_edit_of_the_task_page() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let data = served.home.path().join("data");
    let events = tisty_core::store::read_all(data.join("store")).unwrap();
    let state = tisty_core::State::replay(&events);
    let op = tisty_core::task_docs::made(
        &data.join("docs"),
        &tisty_core::history::Writer::now(&data, None),
        &state,
        id,
        id,
        "",
        None,
    )
    .unwrap();
    let tisty_core::Op::DocAdd { d, .. } = &op else {
        panic!("a task's document is added");
    };
    let file = d.file.clone();
    tisty_core::docs::write(
        &data.join("docs"),
        &file,
        &format!("{}\nThe plain words.\n", tisty_core::task_docs::seed(id)),
    )
    .unwrap();
    let device = events.last().unwrap().device.clone();
    tisty_core::Store::open(data.join("store"), device)
        .unwrap()
        .append(op)
        .unwrap();
    talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two", "why": "Not needed" }),
    );

    talk.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": file, "old": "plain", "content": "changed" }),
    );

    let step = &served.person().state().tasks[&id].steps[1];
    assert_eq!(step.dropped.as_ref().unwrap().why, "Not needed");
}

#[test]
fn two_agent_connections_noting_the_same_branch_with_no_link_meet_in_one_record() {
    let served = Served::new();
    let mut first = served.connect();
    let mut second = served.connect();
    let task = proposed(&mut first, "Plan the week");

    for talk in [&mut first, &mut second] {
        talk.call(
            "task_note",
            record_args(
                &task,
                "Export the data\nPaused: waits for PR 7",
                json!({
                    "kind": "pr", "stage": "open", "repo": "github.com/owner/repo",
                    "branch": "feat/export", "commit": SHA,
                }),
            ),
        );
    }

    assert_eq!(records_of(&served, &task).len(), 1);
}

#[test]
fn a_resend_with_another_link_or_another_kind_is_refused_and_the_record_stays() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = files_a_pr(&mut talk, &task);

    let said = talk.refused(
        "task_note",
        record_args(
            &task,
            "Moved",
            json!({ "stage": "open", "ref": record, "url": "https://github.com/owner/repo/pull/99" }),
        ),
    );
    assert!(said.contains("keeps its link"), "{said}");

    let said = talk.refused(
        "task_note",
        record_args(
            &task,
            "Solved",
            json!({ "kind": "issue", "stage": "solved", "ref": record }),
        ),
    );
    assert!(said.contains("`kind` only files a new record"), "{said}");

    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].url.as_deref(), Some(URL));
    assert_eq!(records[0].kind, tisty_core::model::RecordKind::Pr);
}

#[test]
fn a_title_that_opens_with_a_number_keeps_its_hash_and_a_heading_loses_its_marks() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    for body in ["#123 fix the parser", "## Fix the export"] {
        talk.call(
            "task_note",
            record_args(&task, body, json!({ "kind": "pending", "stage": "open" })),
        );
    }

    let titles: Vec<String> = records_of(&served, &task)
        .into_iter()
        .map(|one| one.title)
        .collect();
    assert!(
        titles.contains(&"#123 fix the parser".to_string()),
        "{titles:?}"
    );
    assert!(titles.contains(&"Fix the export".to_string()), "{titles:?}");
}

#[test]
fn a_new_branch_with_the_name_of_a_merged_one_is_filed_as_a_record_of_its_own() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let paused = json!({
        "kind": "pr", "stage": "open", "repo": "github.com/owner/repo",
        "branch": "feat/export", "commit": SHA,
    });

    let said = talk.call(
        "task_note",
        record_args(&task, "Export the data", paused.clone()),
    );
    let record = shown(&said)["record"].as_str().unwrap().to_string();
    talk.call(
        "task_note",
        record_args(&task, "Merged", json!({ "stage": "merged", "ref": record })),
    );
    talk.call(
        "task_note",
        record_args(&task, "Export again\nPaused", paused),
    );

    let records = records_of(&served, &task);
    assert_eq!(records.len(), 2, "{records:?}");
    assert!(
        records.iter().any(|one| one.title == "Export the data"
            && one.stage == tisty_core::model::RecordStage::Merged)
    );
}

#[test]
fn the_same_pull_request_written_another_way_moves_its_record() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = files_a_pr(&mut talk, &task);

    talk.call(
        "task_note",
        record_args(
            &task,
            "Merged",
            json!({ "stage": "merged", "ref": record, "url": format!("{URL}/files?w=1") }),
        ),
    );

    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].stage, tisty_core::model::RecordStage::Merged);
    assert_eq!(records[0].url.as_deref(), Some(URL));
}

fn told(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap()
}

fn trail_of(talk: &mut Connection, task: &str, more: Value) -> Value {
    let mut args = json!({ "task": task, "view": "trail" });
    args.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    talk.call("workspace_read", args)
}

#[test]
fn a_trail_line_is_a_sentence_with_refs_and_no_event_name_or_ulid() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let step = step_ref(&served, &task, 0);
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "one" }),
    );
    let record = files_a_pr(&mut talk, &task);

    let said = trail_of(&mut talk, &task, json!({}));

    let text = told(&said);
    assert!(text.contains("ticked \"one\""), "{text}");
    assert!(text.contains(&format!("{step} ")), "{text}");
    assert!(
        text.contains(&format!(
            "{record} recorded the pull request \"Export the data\""
        )),
        "{text}"
    );
    for event in ["ticked\"", "\"chapter\"", "{\""] {
        assert!(!text.contains(event), "{text}");
    }
    let id = person::task(&task);
    let state = served.person().state();
    let ulid = state.tasks[&id].steps[0].id.to_string();
    assert!(!text.contains(&ulid), "{text}");
    assert!(!shown(&said).to_string().contains(&ulid), "{said}");
    let pages = shown(&said)["trail"].as_array().unwrap();
    let ticked = pages.iter().find(|one| one["chapter"] == "ticked").unwrap();
    assert_eq!(ticked["step"], step);
    let recorded = pages
        .iter()
        .find(|one| one["chapter"] == "recorded")
        .unwrap();
    assert_eq!(recorded["record"], record);
    assert!(recorded["record"].as_str().unwrap().starts_with("pr-"));
}

#[test]
fn a_trail_names_the_agent_and_never_an_assistant() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = trail_of(&mut talk, &task, json!({}));

    let text = told(&said);
    assert!(!text.contains("an assistant"), "{text}");
    assert!(!shown(&said).to_string().contains("an assistant"));
    assert!(shown(&said)["trail"][0].get("via").is_none(), "{said}");
}

#[test]
fn a_note_with_new_lines_reads_on_one_line_in_the_trail() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.notes(id, "first line\n\nsecond   line\nthird");
    let mut talk = served.connect();

    let said = trail_of(&mut talk, &id.to_string(), json!({}));

    let line = told(&said)
        .lines()
        .find(|one| one.contains("first line"))
        .unwrap();
    assert!(
        line.contains("noted: first line second line third"),
        "{line}"
    );
}

#[test]
fn a_cursor_skips_the_latest_changes_and_pages_back_through_the_trail() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    for n in 1..=50 {
        person.notes(id, &format!("note {n:02}"));
    }
    let mut talk = served.connect();
    let task = id.to_string();

    let first = trail_of(&mut talk, &task, json!({}));
    assert_eq!(shown(&first)["trail"].as_array().unwrap().len(), 40);
    assert_eq!(shown(&first)["trail_earlier"], 11);
    assert_eq!(shown(&first)["trail_cursor"], 40);
    assert!(shown(&first).get("trail_later").is_none());
    assert!(
        told(&first).contains("`view: \"trail\"` with `cursor: 40`"),
        "{}",
        told(&first)
    );
    assert!(told(&first).contains("note 50"));
    assert!(!told(&first).contains("note 10"));

    let second = trail_of(&mut talk, &task, json!({ "cursor": 40 }));
    assert_eq!(shown(&second)["trail"].as_array().unwrap().len(), 11);
    assert!(shown(&second).get("trail_earlier").is_none());
    assert!(shown(&second).get("trail_cursor").is_none());
    assert_eq!(shown(&second)["trail_later"], 40);
    assert!(
        told(&second).contains("11 before the latest 40"),
        "{}",
        told(&second)
    );
    assert!(told(&second).contains("note 10"));
    assert!(told(&second).contains("created as"));
    assert!(!told(&second).contains("note 11"));

    let past = trail_of(&mut talk, &task, json!({ "cursor": 500 }));
    assert!(shown(&past).get("trail").is_none(), "{past}");
    assert_eq!(shown(&past)["trail_later"], 51);
    assert!(
        told(&past).contains("holds 51 change(s), none before those"),
        "{}",
        told(&past)
    );
}

#[test]
fn a_trail_never_shows_the_key_a_stored_link_carries_before_its_host() {
    use tisty_core::event::{Op, RecordAdd};
    use tisty_core::model::{RecordKind, RecordStage};

    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let record = ulid::Ulid::generate();
    let keyed = "https://me:ghp_secret@github.com/o/r/pull/1";
    let mut first = RecordAdd::new(record, RecordKind::Pr, "Export", RecordStage::Open);
    first.url = Some(keyed.into());
    served.person().does(Op::TaskRecord { id, d: first });
    let mut next = RecordAdd::new(record, RecordKind::Pr, "Export", RecordStage::Open);
    next.url = Some("https://github.com/o/r/pull/2".into());
    served.person().does(Op::TaskRecord { id, d: next });
    let mut back = RecordAdd::new(record, RecordKind::Pr, "Export", RecordStage::Open);
    back.url = Some(keyed.into());
    served.person().does(Op::TaskRecord { id, d: back });

    let said = trail_of(&mut talk, &task, json!({}));

    let whole = format!("{}{}", told(&said), shown(&said));
    assert!(!whole.contains("ghp_secret"), "{whole}");
    assert!(!whole.contains("me:"), "{whole}");
    assert!(
        told(&said).contains("https://github.com/o/r/pull/1"),
        "{whole}"
    );
    let pages = shown(&said)["trail"].as_array().unwrap();
    assert!(
        pages
            .iter()
            .any(|one| one["url"] == "https://github.com/o/r/pull/1"),
        "{whole}"
    );
    let changed = pages
        .iter()
        .flat_map(|one| one["changes"].as_array().into_iter().flatten())
        .filter(|one| one["field"] == "url")
        .collect::<Vec<_>>();
    assert_eq!(changed.len(), 2, "{whole}");
    assert_eq!(changed[0]["from"], "https://github.com/o/r/pull/1");
    assert_eq!(changed[1]["to"], "https://github.com/o/r/pull/1");
}

#[test]
fn a_cursor_on_a_task_without_its_trail_view_is_refused_naming_it() {
    let served = Served::new();
    let id = served.person().id_of("algo mio").to_string();
    let doc = served.person().writes_doc(
        "# Recetas

arroz
",
    );
    let mut talk = served.connect();

    let said = talk.refused("workspace_read", json!({ "task": id, "cursor": 40 }));

    assert!(said.contains("`view: \"trail\"`"), "{said}");
    assert!(said.contains("Nothing was read"), "{said}");
    let paged = talk.call("workspace_read", json!({ "doc": doc, "cursor": 0 }));
    assert!(told(&paged).contains("arroz"), "{paged}");
}

#[test]
fn a_cursor_that_is_not_a_whole_number_is_refused_naming_it() {
    let served = Served::new();
    let id = served.person().id_of("algo mio").to_string();
    let mut talk = served.connect();

    for bad in [json!("3"), json!(-1), json!(1.5), json!(true)] {
        let said = talk.refused(
            "workspace_read",
            json!({ "task": id, "view": "trail", "cursor": bad }),
        );
        assert!(said.contains("`cursor`"), "{bad}: {said}");
        assert!(said.contains("whole number"), "{bad}: {said}");
    }
}

#[test]
fn discarding_without_why_says_it_is_for_a_step_or_a_record() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two" }),
    );

    assert!(
        said.contains("this step or record will not go on"),
        "{said}"
    );
}

#[test]
fn a_record_title_cut_at_two_hundred_characters_says_so_and_a_short_one_does_not() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let long = "t".repeat(230);

    let cut = talk.call(
        "task_note",
        record_args(
            &task,
            &long,
            json!({ "kind": "pr", "stage": "open", "url": URL }),
        ),
    );
    let whole = talk.call(
        "task_note",
        record_args(
            &task,
            "A short title",
            json!({ "kind": "pr", "stage": "open", "url": "https://github.com/Owner/Repo/pull/13" }),
        ),
    );

    assert!(
        told(&cut).contains(
            "Its first line ran past 200 characters, so the title is cut there; `title` names it."
        ),
        "{}",
        told(&cut)
    );
    assert!(!told(&whole).contains("title is cut"), "{}", told(&whole));
    let records = records_of(&served, &task);
    assert_eq!(records[0].title.chars().count(), 200);
}

#[test]
fn a_title_of_exactly_two_hundred_characters_is_not_cut() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            &"t".repeat(200),
            json!({ "kind": "pr", "stage": "open", "url": URL }),
        ),
    );

    assert!(!told(&said).contains("title is cut"), "{}", told(&said));
}

#[test]
fn a_pull_request_filed_with_a_title_is_named_by_it_and_the_whole_body_is_its_why() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    talk.call(
        "task_note",
        record_args(
            &task,
            "First line of the body\nSecond line",
            json!({ "kind": "pr", "stage": "open", "url": URL, "title": "Export the data" }),
        ),
    );

    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].title, "Export the data");
    assert_eq!(
        records[0].why.as_deref(),
        Some("First line of the body\nSecond line")
    );
}

#[test]
fn a_title_of_exactly_two_hundred_characters_names_a_record_whole() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let long = "t".repeat(200);

    talk.call(
        "task_note",
        record_args(
            &task,
            "Why it matters",
            json!({ "kind": "pr", "stage": "open", "url": URL, "title": long }),
        ),
    );

    assert_eq!(records_of(&served, &task)[0].title, long);
}

#[test]
fn a_record_sent_again_with_another_title_is_renamed_by_link_and_by_ref_and_keeps_the_rest() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let filed = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data\nCI is green", "step": "two",
            "record": { "kind": "pr", "stage": "open", "url": URL, "branch": "feat/export", "commit": SHA } }),
    );
    let before = records_of(&served, &task)[0].clone();
    assert!(before.step.is_some());
    let record = shown(&filed)["record"].as_str().unwrap().to_string();

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Reworded why",
            json!({ "stage": "open", "url": URL, "title": "Export, renamed" }),
        ),
    );

    assert!(
        told(&said).contains("Its title is now \"Export, renamed\"."),
        "{}",
        told(&said)
    );
    let one = records_of(&served, &task);
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].id, before.id);
    assert_eq!(one[0].title, "Export, renamed");
    assert_eq!(one[0].step, before.step);
    assert_eq!(one[0].url.as_deref(), Some(URL));
    assert_eq!(one[0].repo, before.repo);
    assert_eq!(one[0].branch.as_deref(), Some("feat/export"));
    assert_eq!(one[0].commit.as_deref(), Some(SHA));

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Landed",
            json!({ "stage": "merged", "ref": record, "title": "Export, final" }),
        ),
    );

    assert!(
        told(&said).contains("Its title is now \"Export, final\"."),
        "{}",
        told(&said)
    );
    let one = records_of(&served, &task);
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].title, "Export, final");
    assert_eq!(one[0].stage, tisty_core::model::RecordStage::Merged);
    assert_eq!(one[0].step, before.step);
    assert_eq!(one[0].branch.as_deref(), Some("feat/export"));
    assert_eq!(one[0].commit.as_deref(), Some(SHA));
}

#[test]
fn a_record_sent_again_with_its_own_title_is_not_said_to_be_renamed() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    files_a_pr(&mut talk, &task);

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Landed",
            json!({ "stage": "merged", "url": URL, "title": "Export the data" }),
        ),
    );

    assert!(!told(&said).contains("Its title is now"), "{}", told(&said));
    assert_eq!(records_of(&served, &task)[0].title, "Export the data");
}

#[test]
fn a_record_sent_again_without_a_title_keeps_it_when_merged_failed_or_pushed() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = files_a_pr(&mut talk, &task);
    let newer = "fedcba9876543210fedcba9876543210fedcba98";

    talk.call(
        "task_note",
        record_args(
            &task,
            "Tests broke\nIn the second suite\nAnd the third",
            json!({ "stage": "failed", "ref": record }),
        ),
    );
    let one = &records_of(&served, &task)[0];
    assert_eq!(one.title, "Export the data");
    assert_eq!(
        one.why.as_deref(),
        Some("Tests broke\nIn the second suite\nAnd the third")
    );

    talk.call(
        "task_note",
        record_args(
            &task,
            "Fixed it",
            json!({ "stage": "open", "url": URL, "commit": newer }),
        ),
    );
    let one = &records_of(&served, &task)[0];
    assert_eq!(one.title, "Export the data");
    assert_eq!(one.commit.as_deref(), Some(newer));
    assert_eq!(one.branch.as_deref(), Some("feat/export"));

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Merged.",
            json!({ "stage": "merged", "ref": record }),
        ),
    );
    assert!(!told(&said).contains("Its title is now"), "{}", told(&said));
    let one = &records_of(&served, &task)[0];
    assert_eq!(one.title, "Export the data");
    assert_eq!(one.why.as_deref(), Some("Merged."));
    assert_eq!(one.stage, tisty_core::model::RecordStage::Merged);
}

fn plain_task(talk: &mut Connection, title: &str) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Personal" }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

#[test]
fn a_record_whose_link_carries_a_secret_parameter_is_refused_without_echoing_it() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let why = talk.refused(
        "task_note",
        record_args(
            &task,
            "Export",
            json!({ "kind": "pr", "stage": "open", "url": "https://github.com/o/r/pull/5?tab=files&access_token=SECRET" }),
        ),
    );

    assert!(!why.contains("SECRET"), "{why}");
    assert!(
        why.contains("https://github.com/o/r/pull/5?tab=files"),
        "{why}"
    );
    assert!(records_of(&served, &task).is_empty());
}

#[test]
fn saying_done_with_a_pull_request_that_carries_a_secret_is_refused_without_echoing_it() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = plain_task(&mut talk, "Ship the export");

    for pr in [
        "github.com/o/r/pull/5?access_token=SECRET",
        "ghp_SECRET@github.com/o/r/pull/5",
        "https://github.com/o/r/pull/5?sig=SECRET",
    ] {
        let why = talk.refused(
            "task_resolve",
            json!({ "outcome": "done", "task": task, "body": "Shipped", "pr": pr }),
        );
        assert!(!why.contains("SECRET"), "{why}");
        assert!(why.contains("github.com/o/r/pull/5"), "{why}");
    }
    assert!(
        served.person().state().tasks[&person::task(&task)]
            .resolved
            .is_none()
    );
}

#[test]
fn saying_done_with_a_branch_that_holds_an_at_sign_is_still_accepted() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = plain_task(&mut talk, "Ship the export");

    talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Shipped", "branch": "fix@v2" }),
    );

    let resolved = served.person().state().tasks[&person::task(&task)]
        .resolved
        .clone()
        .unwrap();
    assert_eq!(resolved.branch.as_deref(), Some("fix@v2"));
}

#[test]
fn a_record_and_a_resolve_written_with_secrets_before_they_were_refused_read_without_them() {
    use tisty_core::event::{Op, RecordAdd, Resolve};
    use tisty_core::model::{RecordKind, RecordStage};

    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let mut record = RecordAdd::new(
        ulid::Ulid::generate(),
        RecordKind::Pr,
        "Export",
        RecordStage::Open,
    );
    record.url = Some("https://github.com/o/r/pull/1?access_token=SECRET".into());
    served.person().does(Op::TaskRecord { id, d: record });
    let mut said = Resolve::new(ulid::Ulid::generate());
    said.pr = Some("https://me:SECRET@github.com/o/r/pull/1?token=SECRET".into());
    served.person().does(Op::TaskResolve { id, d: said });

    let state = served.person().state();
    let held = &state.tasks[&id];
    assert_eq!(
        held.records[0].url.as_deref(),
        Some("https://github.com/o/r/pull/1")
    );
    assert_eq!(
        held.resolved.as_ref().unwrap().pr.as_deref(),
        Some("https://github.com/o/r/pull/1")
    );
    let said = trail_of(&mut talk, &task, json!({}));
    let whole = format!("{}{}", told(&said), shown(&said));
    assert!(!whole.contains("SECRET"), "{whole}");
}

fn crowded(talk: &mut Connection, title: &str) -> String {
    let steps: Vec<String> = (1..=30).map(|n| format!("step number {n}")).collect();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Personal", "steps": steps }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

#[test]
fn an_index_print_holds_while_a_step_is_read_and_moves_when_a_step_it_never_shows_gains_a_page() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = crowded(&mut talk, "Plan the week");

    let first = talk.call("workspace_read", json!({ "task": task }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();
    let again = talk.call("workspace_read", json!({ "task": task, "print": print }));
    assert_eq!(shown(&again)["unchanged"], true, "{again}");

    let last = step_ref(&served, &task, 29);
    let step = talk.call("workspace_read", json!({ "task": task, "ref": last }));
    let file = shown(&step)["page"]["file"].as_str().unwrap().to_string();
    let after_read = talk.call("workspace_read", json!({ "task": task, "print": print }));
    assert_eq!(shown(&after_read)["unchanged"], true, "{after_read}");

    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": file, "content": "Words on the far step.\n" }),
    );

    let moved = talk.call("workspace_read", json!({ "task": task, "print": print }));
    assert_ne!(shown(&moved)["unchanged"], true, "{moved}");
}

#[test]
fn a_step_page_is_born_on_its_first_write_by_the_name_its_read_gave() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let one = step_ref(&served, &task, 0);

    let step = talk.call("workspace_read", json!({ "task": task, "ref": one }));
    let page = &shown(&step)["page"];
    assert_eq!(page["made"], false, "{step}");
    let file = page["file"].as_str().unwrap().to_string();
    assert!(told(&step).contains("no page yet"), "{}", told(&step));
    assert!(
        served
            .person()
            .state()
            .step_page(id, served.person().state().tasks[&id].steps[0].id)
            .is_none()
    );

    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": file, "content": "Ask about the dose.\n" }),
    );

    let state = served.person().state();
    let made = state
        .step_page(id, state.tasks[&id].steps[0].id)
        .expect("the page exists");
    assert_eq!(made.file, file);
    let read = talk.call("workspace_read", json!({ "task": task, "ref": one }));
    let body = shown(&read)["page"]["body"].as_str().unwrap();
    assert!(body.contains("Ask about the dose."), "{read}");
    assert!(shown(&read)["page"].get("made").is_none(), "{read}");

    let trail = trail_of(&mut talk, &task, json!({}));
    let written = shown(&trail)["trail"].to_string().matches("page").count();
    let log = served.person().ops();
    let paged = log
        .iter()
        .filter(|op| matches!(op, tisty_core::Op::TaskPaged { id: of, .. } if *of == id))
        .count();
    assert_eq!(paged, 1, "{written} {trail}");
}

#[test]
fn a_wrong_step_page_name_is_refused_naming_the_right_one_and_a_closed_task_is_refused() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let one = step_ref(&served, &task, 0);
    let two = step_ref(&served, &task, 1);
    let first = talk.call("workspace_read", json!({ "task": task, "ref": one }));
    let right = shown(&first)["page"]["file"].as_str().unwrap().to_string();
    let second = talk.call("workspace_read", json!({ "task": task, "ref": two }));
    let other = shown(&second)["page"]["file"].as_str().unwrap().to_string();

    let swapped = right.replace(&right[right.len() - 6..], "zzzzzz");
    let why = talk.refused(
        "doc_edit",
        json!({ "mode": "append", "doc": swapped, "content": "x\n" }),
    );
    assert!(!why.is_empty());
    assert!(
        served
            .person()
            .state()
            .step_page(id, served.person().state().tasks[&id].steps[0].id)
            .is_none()
    );
    assert_ne!(right, other);

    served.person().closes(id);
    let closed = talk.refused(
        "doc_edit",
        json!({ "mode": "append", "doc": right, "content": "x\n" }),
    );
    assert!(!closed.is_empty());
    assert!(
        served
            .person()
            .state()
            .step_page(id, served.person().state().tasks[&id].steps[0].id)
            .is_none()
    );
}

fn dropped_with_an_open_pr(served: &Served) -> (String, String) {
    let mut talk = served.connect();
    let id = served.person().id_of("algo mio");
    let task = id.to_string();
    let record = files_a_pr(&mut talk, &task);
    served.person().drops(id);
    (task, record)
}

#[test]
fn a_task_the_person_dropped_hears_its_open_pull_request_end_and_nothing_else() {
    let served = Served::new();
    let (task, record) = dropped_with_an_open_pr(&served);
    let id = person::task(&task);
    let entries = served.person().state().tasks[&id].log.len();
    let mut talk = served.connect();

    talk.refused(
        "task_note",
        json!({ "action": "add", "task": task, "body": "A plain note" }),
    );
    talk.call(
        "task_note",
        record_args(&task, "Landed", json!({ "stage": "merged", "ref": record })),
    );

    let state = served.person().state();
    assert_eq!(
        state.tasks[&id].records[0].stage,
        tisty_core::model::RecordStage::Merged
    );
    assert_eq!(state.tasks[&id].log.len(), entries);
}

#[test]
fn a_hidden_task_refuses_its_open_pull_request_ending() {
    let served = Served::new();
    let (task, record) = closed_with_an_open_pr(&served);
    served.person().hides(person::task(&task));
    let mut talk = served.connect();

    talk.refused(
        "task_note",
        record_args(&task, "Landed", json!({ "stage": "merged", "ref": record })),
    );

    assert_eq!(
        records_of(&served, &task)[0].stage,
        tisty_core::model::RecordStage::Open
    );
}

fn page_named(talk: &mut Connection, task: &str, step: &str) -> String {
    let read = talk.call("workspace_read", json!({ "task": task, "ref": step }));
    shown(&read)["page"]["file"].as_str().unwrap().to_string()
}

fn pages_of(served: &Served) -> usize {
    served
        .person()
        .state()
        .docs
        .values()
        .filter(|one| one.step_of.is_some())
        .count()
}

#[test]
fn an_unborn_step_page_written_any_way_but_append_is_refused_and_nothing_is_made() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let file = page_named(&mut talk, &task, &one);

    for args in [
        json!({ "mode": "patch", "doc": file, "old": "Book", "content": "Cancel" }),
        json!({ "mode": "rewrite", "doc": file, "content": "# Whole\n" }),
    ] {
        let why = talk.refused("doc_edit", args);
        assert!(why.contains("is not made yet"), "{why}");
    }

    assert_eq!(pages_of(&served), 0);
    assert!(
        !served
            .person()
            .state()
            .docs
            .values()
            .any(|one| one.file == file)
    );
}

#[test]
fn a_hidden_task_refuses_the_birth_of_a_step_page() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let file = page_named(&mut talk, &task, &one);
    served.person().hides(person::task(&task));

    talk.refused(
        "doc_edit",
        json!({ "mode": "append", "doc": file, "content": "x\n" }),
    );

    assert_eq!(pages_of(&served), 0);
}

#[test]
fn a_task_whose_words_are_locked_refuses_the_birth_of_another_step_page() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let two = step_ref(&served, &task, 1);
    let first = page_named(&mut talk, &task, &one);
    let second = page_named(&mut talk, &task, &two);
    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": first, "content": "x\n" }),
    );
    let id = person::task(&task);
    let words = tisty_core::task_docs::of(&served.person().state(), id)
        .unwrap()
        .file
        .clone();
    served.person().locks_doc(&words);

    let why = talk.refused(
        "doc_edit",
        json!({ "mode": "append", "doc": second, "content": "y\n" }),
    );

    assert!(why.contains("locked"), "{why}");
    assert_eq!(pages_of(&served), 1);
}

fn mother_with_part(served: &Served, talk: &mut Connection) -> (String, String) {
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the export", "list": "Personal", "steps": ["plan"],
                "parts": [{ "title": "Export part", "steps": ["write", "test"] }] }),
    );
    let part = served.person().id_of("Export part").to_string();
    (shown(&made)["id"].as_str().unwrap().to_string(), part)
}

#[test]
fn a_mothers_index_lists_a_parts_pull_request_under_that_part() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    files_a_pr(&mut talk, &part);

    let said = talk.call("workspace_read", json!({ "task": mother }));

    let line = &shown(&said)["parts"][0];
    assert_eq!(line["title"], "Export part", "{said}");
    let pr = &line["prs"][0];
    assert!(pr["ref"].as_str().unwrap().starts_with("pr-"), "{said}");
    assert_eq!(pr["stage"], "open", "{said}");
    assert_eq!(pr["url"], URL, "{said}");
    assert!(line.get("prs_left").is_none(), "{said}");
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("PR pr-"), "{told}");
    assert!(told.contains(URL), "{told}");
}

#[test]
fn a_parts_pull_request_ref_read_on_its_mother_names_the_part_that_holds_it() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    files_a_pr(&mut talk, &part);
    let said = talk.call("workspace_read", json!({ "task": mother }));
    let pr = shown(&said)["parts"][0]["prs"][0]["ref"]
        .as_str()
        .unwrap()
        .to_string();

    let told = talk.refused("workspace_read", json!({ "task": mother, "ref": pr }));

    assert!(told.contains("is on its part"), "{told}");
    assert!(told.contains("Export part"), "{told}");
    let opened = talk.call("workspace_read", json!({ "task": part, "ref": pr }));
    assert_ne!(opened["isError"], true, "{opened}");
}

#[test]
fn the_layered_index_says_in_its_structured_answer_how_to_read_deeper() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call("workspace_read", json!({ "task": task }));

    let foot = shown(&said)["said"].as_str().unwrap();
    for word in ["`ref`", "`view: \"trail\"`", "`full: true`"] {
        assert!(foot.contains(word), "{foot}");
    }
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains(foot), "{told}");
}

#[test]
fn fields_records_reads_as_prs_and_issues_and_says_so() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    files_a_pr(&mut talk, &task);
    talk.call(
        "task_note",
        record_args(
            &task,
            "Bug report",
            json!({ "kind": "issue", "stage": "open", "url": "https://github.com/o/r/issues/3" }),
        ),
    );

    let said = talk.call(
        "workspace_read",
        json!({ "task": task, "fields": ["records"] }),
    );

    assert!(shown(&said).get("prs").is_some(), "{said}");
    assert!(shown(&said).get("issues").is_some(), "{said}");
    let read_as = shown(&said)["read_as"].to_string();
    assert!(
        read_as.contains("`fields: \\\"records\\\"` as \\\"prs\\\", \\\"issues\\\""),
        "{read_as}"
    );
}

#[test]
fn fields_weights_reads_as_the_foot_and_its_weights() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "workspace_read",
        json!({ "task": task, "fields": ["weights"] }),
    );

    assert!(shown(&said)["said"].is_string(), "{said}");
    assert!(shown(&said).get("weights").is_some(), "{said}");
}

#[test]
fn the_index_foot_comes_with_fields_only_when_said_is_asked() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let only = talk.call(
        "workspace_read",
        json!({ "task": task, "fields": ["description"] }),
    );
    assert!(shown(&only).get("said").is_none(), "{only}");
    assert!(shown(&only).get("weights").is_none(), "{only}");
    assert!(!told(&only).contains("This index holds"), "{}", told(&only));

    let with = talk.call(
        "workspace_read",
        json!({ "task": task, "fields": ["description", "said"] }),
    );
    assert!(shown(&with)["said"].is_string(), "{with}");
    assert!(shown(&with).get("weights").is_some(), "{with}");
    assert!(told(&with).contains("This index holds"), "{}", told(&with));

    let whole = talk.call("workspace_read", json!({ "task": task }));
    assert!(shown(&whole)["said"].is_string(), "{whole}");
    assert!(
        told(&whole).contains("This index holds"),
        "{}",
        told(&whole)
    );
}

#[test]
fn an_invalid_field_is_refused_naming_the_words_a_reader_reaches_for() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.refused(
        "workspace_read",
        json!({ "task": task, "fields": ["recordz"] }),
    );

    let head: String = said.chars().take(160).collect();
    for word in ["journal", "document", "prs", "issues"] {
        assert!(head.contains(word), "{head}");
    }
}

#[test]
fn important_on_a_record_with_no_step_says_what_is_up_next_stays_as_it_was() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = files_a_pr(&mut talk, &task);

    let said = talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": [record] }),
    );

    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("sits on no step"), "{told}");
    assert!(told.contains("what is up next stays as it was"), "{told}");
    assert!(!told.contains("comes first in what is up next"), "{told}");
}

#[test]
fn a_record_filed_with_no_step_and_no_title_says_it_sits_on_no_step_and_how_it_is_titled() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Merged.\nCI is green",
            json!({ "kind": "pr", "stage": "open", "url": URL, "branch": "feat/export", "commit": SHA }),
        ),
    );

    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("sits on no step"), "{told}");
    assert!(told.contains("title is the body's first line"), "{told}");

    let step = step_ref(&served, &task, 0);
    let mut args = record_args(
        &task,
        "Second\nmore",
        json!({ "kind": "pr", "stage": "open", "title": "Named",
                "url": "https://github.com/Owner/Repo/pull/13" }),
    );
    args["step"] = json!(step);
    let said = talk.call("task_note", args);
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(!told.contains("sits on no step"), "{told}");
    assert!(!told.contains("first line"), "{told}");
}

#[test]
fn a_part_with_only_a_note_on_a_step_reads_as_under_way_in_project_mode() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    let step = step_ref(&served, &part, 0);
    talk.call(
        "task_note",
        json!({ "action": "add", "task": part, "body": "Started on it", "step": step }),
    );

    let said = talk.call("workspace_search", json!({ "part_of": mother }));

    assert_eq!(shown(&said)["stages"]["under_way"], 1, "{said}");
    assert_eq!(shown(&said)["parts"][0]["stage"], "under_way", "{said}");
}

#[test]
fn resolving_with_a_pr_recorded_nowhere_adds_a_hint_and_one_recorded_on_the_mother_does_not() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Other part", "part_of": mother, "steps": ["x"] }),
    );
    let other = shown(&made)["id"].as_str().unwrap().to_string();
    for step in ["write", "test"] {
        talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": part, "steps": [step] }),
        );
    }
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": other, "steps": ["x"] }),
    );

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": part, "body": "Done and proven", "pr": URL }),
    );
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("is not among its records"), "{told}");

    files_a_pr(&mut talk, &mother);
    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": other, "body": "Done and proven", "pr": URL }),
    );
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(!told.contains("is not among its records"), "{told}");
}

#[test]
fn catch_up_names_how_to_read_the_layered_task_it_left_off_on() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "steps": ["one"] }),
    );

    let said = talk.call("workspace_resume", json!({}));

    let read = shown(&said)["last"]["read"].as_str().unwrap();
    assert!(read.contains("without `full`"), "{said}");
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains(read), "{told}");
}

fn files_pr_number(talk: &mut Connection, task: &str, number: u32) {
    talk.call(
        "task_note",
        record_args(
            task,
            &format!("Export work number {number}\nreviewed"),
            json!({ "kind": "pr", "stage": "open",
                    "url": format!("https://github.com/Owner/Repo/pull/{number}") }),
        ),
    );
}

#[test]
fn the_part_pull_requests_of_a_mother_share_one_allowance_and_count_the_rest() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the export", "list": "Personal",
                "parts": [
                    { "title": "Part one", "steps": ["a"] },
                    { "title": "Part two", "steps": ["a"] },
                    { "title": "Part three", "steps": ["a"] }
                ] }),
    );
    let mother = shown(&made)["id"].as_str().unwrap().to_string();
    for (at, title) in ["Part one", "Part two", "Part three"].iter().enumerate() {
        let part = served.person().id_of(title).to_string();
        for n in 0..4 {
            files_pr_number(&mut talk, &part, (at * 10 + n + 1) as u32);
        }
    }

    let said = talk.call("workspace_read", json!({ "task": mother }));

    let parts = shown(&said)["parts"].as_array().unwrap();
    let listed: usize = parts
        .iter()
        .map(|one| one["prs"].as_array().map_or(0, Vec::len))
        .sum();
    let left: u64 = parts
        .iter()
        .map(|one| one["prs_left"].as_u64().unwrap_or(0))
        .sum();
    assert_eq!(listed, 8, "{said}");
    assert_eq!(left, 4, "{said}");
}

#[test]
fn a_mother_full_of_long_records_and_part_pull_requests_keeps_its_index_within_eight_thousand() {
    let served = Served::new();
    let mut talk = served.connect();
    let parts: Vec<Value> = (1..=8)
        .map(|n| json!({ "title": format!("Part {n}"), "steps": ["a"] }))
        .collect();
    let steps: Vec<String> = (1..=25)
        .map(|n| format!("{n} {}", "s".repeat(90)))
        .collect();
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the export", "list": "Personal",
                "steps": steps, "parts": parts }),
    );
    let mother = shown(&made)["id"].as_str().unwrap().to_string();
    let long = "t".repeat(190);
    for n in 1..=25u32 {
        talk.call(
            "task_note",
            record_args(
                &mother,
                &format!("{n} {long}\nwhy"),
                json!({ "kind": "pr", "stage": "open",
                        "url": format!("https://github.com/Owner/Repo/pull/{n}") }),
            ),
        );
    }
    for at in 1..=8u32 {
        let part = served.person().id_of(&format!("Part {at}")).to_string();
        for n in 0..5u32 {
            talk.call(
                "task_note",
                record_args(
                    &part,
                    &format!("{at}{n} {long}\nwhy"),
                    json!({ "kind": "pr", "stage": "failed",
                            "url": format!("https://github.com/Owner/Repo/pull/{}", 100 + at * 10 + n) }),
                ),
            );
        }
    }

    let said = talk.call("workspace_read", json!({ "task": mother }));

    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(
        told.chars().count() <= 8_000,
        "{} chars",
        told.chars().count()
    );
    let listed: usize = shown(&said)["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["prs"].as_array().map_or(0, Vec::len))
        .sum();
    assert!(listed < 8, "{listed} part PRs on a narrowed index");
}

#[test]
fn resolving_with_a_pr_written_as_owner_repo_number_that_is_recorded_adds_no_hint() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    files_pr_number(&mut talk, &mother, 20);
    for step in ["write", "test"] {
        talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": part, "steps": [step] }),
        );
    }

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": part, "body": "Done and proven",
                "pr": "Owner/Repo#20" }),
    );

    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(!told.contains("is not among its records"), "{told}");
}

#[test]
fn resolving_with_a_pr_of_another_repo_and_the_same_number_adds_the_hint() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    files_pr_number(&mut talk, &mother, 20);
    for step in ["write", "test"] {
        talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": part, "steps": [step] }),
        );
    }

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": part, "body": "Done and proven",
                "pr": "https://github.com/other/repo/pull/20" }),
    );

    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("is not among its records"), "{told}");
}

// A step that has been through a lot: a note, a pull request failed and fixed, marked, ticked.
fn worked_on(talk: &mut Connection, task: &str, step: &str) -> String {
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "a private note", "step": step }),
    );
    let mut args = record_args(
        task,
        "Export the data\nwhy",
        json!({ "kind": "pr", "stage": "open", "url": URL }),
    );
    args["step"] = json!(step);
    let record = talk.call("task_note", args)["structuredContent"]["record"]
        .as_str()
        .unwrap()
        .to_string();
    for stage in ["failed", "fixed"] {
        talk.call(
            "task_note",
            record_args(task, "restaged", json!({ "stage": stage, "ref": record })),
        );
    }
    talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": [step] }),
    );
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": step }),
    );
    record
}

fn chapters_of(said: &Value) -> Vec<&str> {
    shown(said)["trail"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["chapter"].as_str().unwrap())
        .collect()
}

fn trail_text(said: &Value) -> &str {
    let text = told(said);
    &text[text.find("Its trail").expect("a trail in the read")..]
}

#[test]
fn a_step_read_by_its_ref_ends_with_who_did_what_to_it_without_its_notes() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let record = worked_on(&mut talk, &task, &one);

    let said = talk.call("workspace_read", json!({ "task": task, "ref": one }));

    assert_eq!(
        chapters_of(&said),
        [
            "planned", "wrote", "recorded", "restaged", "restaged", "marked", "ticked"
        ],
        "{said}"
    );
    let trail = shown(&said)["trail"].as_array().unwrap();
    for entry in trail {
        assert!(entry.get("step").is_none(), "{entry}");
        assert_eq!(entry["by"], "you", "{entry}");
        assert!(entry["at"].as_str().is_some(), "{entry}");
    }
    // The first note moved the step to doing: it stays for that, without its words.
    assert_eq!(trail[1]["stage"], "doing");
    assert!(trail[1].get("body").is_none(), "{}", trail[1]);
    assert_eq!(trail[2]["record"], record);
    assert_eq!(trail[3]["changes"][0]["from"], "open");
    assert_eq!(trail[3]["changes"][0]["to"], "failed");
    assert_eq!(trail[4]["changes"][0]["from"], "failed");
    assert_eq!(trail[4]["changes"][0]["to"], "fixed");
    assert_eq!(trail[5]["on"], true);
    assert!(shown(&said).get("trail_earlier").is_none(), "{said}");
    assert!(shown(&said).get("trail_cursor").is_none(), "{said}");

    let text = trail_text(&said);
    assert!(text.starts_with("Its trail, latest 7:"), "{text}");
    assert!(text.contains("(stage open → failed"), "{text}");
    assert!(text.contains("(stage failed → fixed)"), "{text}");
    assert!(text.contains("marked important \"one\""), "{text}");
    assert!(text.contains("ticked \"one\""), "{text}");
    assert!(text.contains(&format!("{record} recorded")), "{text}");
    // The step is the page's own, so no line names it, and its notes are read above.
    assert!(!text.contains(&format!("{one} ")), "{text}");
    assert!(!text.contains("noted:"), "{text}");
    assert!(text.contains("left a note (now doing)"), "{text}");
    assert!(!text.contains("a private note"), "{text}");
    assert!(told(&said).contains("a private note"), "{said}");
}

#[test]
fn a_step_discarded_reads_its_why_on_its_own_trail() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let two = step_ref(&served, &task, 1);
    talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two", "why": "Folded into one" }),
    );

    let said = talk.call("workspace_read", json!({ "task": task, "ref": two }));

    assert_eq!(chapters_of(&said), ["planned", "stepdropped"], "{said}");
    assert_eq!(shown(&said)["trail"][1]["why"], "Folded into one");
    assert!(
        trail_text(&said).contains("discarded \"two\": Folded into one"),
        "{said}"
    );
}

#[test]
fn a_step_the_agent_said_done_reads_who_said_it() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = talk.call(
        "task_create",
        json!({ "for": "person", "title": "Try it by hand", "list": "Personal",
                "steps": ["open the app"] }),
    );
    let task = shown(&made)["id"].as_str().unwrap().to_string();
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "open the app" }),
    );
    let step = step_ref(&served, &task, 0);

    let said = talk.call("workspace_read", json!({ "task": task, "ref": step }));

    assert_eq!(chapters_of(&said), ["planned", "said"], "{said}");
    assert!(
        trail_text(&said).contains("said done \"open the app\""),
        "{said}"
    );
}

#[test]
fn a_steps_trail_never_holds_another_steps_entries_or_the_tasks_own() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let two = step_ref(&served, &task, 1);
    worked_on(&mut talk, &task, &one);
    talk.call(
        "task_update",
        json!({ "task": task, "title": "Plan the whole month" }),
    );
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "a task level note" }),
    );

    let said = talk.call("workspace_read", json!({ "task": task, "ref": two }));

    assert_eq!(chapters_of(&said), ["planned"], "{said}");
    let text = trail_text(&said);
    assert!(text.contains("step added \"two\""), "{text}");
    for leaked in ["renamed", "Plan the whole month", "one", "pr-"] {
        assert!(!text.contains(leaked), "{leaked}: {text}");
    }
    let held = shown(&said)["trail"].to_string();
    assert!(
        !held.contains("renamed") && !held.contains("restaged"),
        "{held}"
    );
    // And the other way: step one's trail never holds step two's or the task's.
    let first = talk.call("workspace_read", json!({ "task": task, "ref": one }));
    let held = shown(&first)["trail"].to_string();
    assert!(!held.contains("\"two\""), "{held}");
    assert!(!held.contains("retitled"), "{held}");
}

#[test]
fn a_step_with_many_entries_shows_the_latest_within_its_budget_and_counts_the_rest() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let mut args = record_args(
        &task,
        "Export the data",
        json!({ "kind": "pr", "stage": "open", "url": URL }),
    );
    args["step"] = json!(one);
    let record = talk.call("task_note", args)["structuredContent"]["record"]
        .as_str()
        .unwrap()
        .to_string();
    for turn in 0..30 {
        let stage = if turn % 2 == 0 { "failed" } else { "fixed" };
        talk.call(
            "task_note",
            record_args(&task, "again", json!({ "stage": stage, "ref": record })),
        );
    }

    let said = talk.call("workspace_read", json!({ "task": task, "ref": one }));

    let trail = shown(&said)["trail"].as_array().unwrap();
    assert!(!trail.is_empty() && trail.len() <= 15, "{}", trail.len());
    let size: usize = trail
        .iter()
        .map(|one| one.to_string().chars().count())
        .sum();
    assert!(size <= 2_000, "{size}");
    let earlier = shown(&said)["trail_earlier"].as_u64().unwrap() as usize;
    // planned + recorded + 30 restages, notes aside.
    assert_eq!(earlier + trail.len(), 32, "{said}");
    assert!(shown(&said).get("trail_cursor").is_none(), "{said}");
    // The latest ones: the newest entry is the last restage, the oldest kept is a restage too.
    assert_eq!(trail.last().unwrap()["changes"][0]["to"], "fixed");
    let text = trail_text(&said);
    assert!(
        text.contains(&format!("({earlier} earlier left out:")),
        "{text}"
    );
    assert!(
        text.contains("`view: \"trail\"` with this `ref` brings them, its notes too"),
        "{text}"
    );
    assert!(
        text.starts_with(&format!("Its trail, latest {}", trail.len())),
        "{text}"
    );
}

#[test]
fn a_step_with_one_huge_entry_still_shows_that_entry() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let mut args = record_args(
        &task,
        &format!("{}\nwhy", "T".repeat(190)),
        json!({ "kind": "pr", "stage": "open", "url": URL }),
    );
    args["step"] = json!(one);
    talk.call("task_note", args);

    let said = talk.call("workspace_read", json!({ "task": task, "ref": one }));

    assert!(
        !shown(&said)["trail"].as_array().unwrap().is_empty(),
        "{said}"
    );
}

#[test]
fn a_record_read_by_its_ref_carries_no_trail_of_its_own() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let record = worked_on(&mut talk, &task, &one);

    let said = talk.call("workspace_read", json!({ "task": task, "ref": record }));

    assert!(shown(&said).get("trail").is_none(), "{said}");
    assert!(!told(&said).contains("Its trail"), "{said}");
}

#[test]
fn the_trail_view_with_a_step_ref_holds_only_that_step_notes_too_and_pages_back() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let two = step_ref(&served, &task, 1);
    for n in 1..=45 {
        talk.call(
            "task_note",
            json!({ "action": "add", "task": task, "body": format!("note {n:02}"), "step": one }),
        );
    }
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "on two", "step": two }),
    );
    talk.call(
        "task_update",
        json!({ "task": task, "title": "Plan the whole month" }),
    );

    let first = trail_of(&mut talk, &task, json!({ "ref": one }));

    assert_eq!(shown(&first)["ref"], one, "{first}");
    assert_eq!(shown(&first)["text"], "one");
    assert_eq!(shown(&first)["title"], "Plan the whole month");
    let trail = shown(&first)["trail"].as_array().unwrap();
    assert_eq!(trail.len(), 40, "{first}");
    assert_eq!(shown(&first)["trail_earlier"], 6, "{first}");
    assert_eq!(shown(&first)["trail_cursor"], 40, "{first}");
    assert_eq!(trail.last().unwrap()["body"], "note 45");
    let held = shown(&first)["trail"].to_string();
    assert!(
        !held.contains("on two") && !held.contains("retitled"),
        "{held}"
    );
    assert!(
        told(&first).starts_with("On \"Plan the whole month\""),
        "{first}"
    );
    assert!(told(&first).contains(&format!("{one} \"one\"")), "{first}");
    assert!(
        told(&first).contains("with this `ref` and `cursor: 40`"),
        "{first}"
    );

    let back = trail_of(&mut talk, &task, json!({ "ref": one, "cursor": 40 }));
    let before = shown(&back)["trail"].as_array().unwrap();
    assert_eq!(before.len(), 6, "{back}");
    assert_eq!(before[0]["chapter"], "planned");
    assert_eq!(shown(&back)["trail_later"], 40, "{back}");
    assert!(shown(&back).get("trail_earlier").is_none(), "{back}");
}

#[test]
fn the_trail_view_with_a_step_ref_keeps_its_notes_the_page_leaves_out() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    worked_on(&mut talk, &task, &one);

    let said = trail_of(&mut talk, &task, json!({ "ref": one }));

    assert!(chapters_of(&said).contains(&"wrote"), "{said}");
    assert!(told(&said).contains("noted: a private note"), "{said}");
}

#[test]
fn the_trail_view_refuses_a_record_ref_naming_its_step_and_an_unknown_ref() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let record = worked_on(&mut talk, &task, &one);

    let why = talk.refused(
        "workspace_read",
        json!({ "task": task, "view": "trail", "ref": record }),
    );
    assert!(why.contains("is a record"), "{why}");
    assert!(why.contains("its step's trail"), "{why}");

    let why = talk.refused(
        "workspace_read",
        json!({ "task": task, "view": "trail", "ref": "s-zzzzzz" }),
    );
    assert!(why.contains("no step of"), "{why}");
    assert!(why.contains("s-zzzzzz"), "{why}");
}

#[test]
fn the_trail_view_still_refuses_full_fields_and_notes_with_a_step_ref() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);

    for (key, value) in [
        ("full", json!(true)),
        ("fields", json!(["title"])),
        ("notes", json!(5)),
    ] {
        let why = talk.refused(
            "workspace_read",
            json!({ "task": task, "view": "trail", "ref": one, key: value }),
        );
        assert!(why.contains(key), "{key}: {why}");
    }
}

#[test]
fn a_full_read_has_the_whole_trail_and_no_trail_on_its_step_pages() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    worked_on(&mut talk, &task, &one);

    let said = talk.call("workspace_read", json!({ "task": task, "full": true }));

    assert!(
        shown(&said)["trail"].as_array().unwrap().len() > 6,
        "{said}"
    );
    let pages = shown(&said)["pages"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for page in &pages {
        assert!(page.get("trail").is_none(), "{page}");
    }
    assert_eq!(told(&said).matches("Its trail").count(), 1, "{said}");
}

#[test]
fn the_index_foot_says_a_step_comes_with_its_own_history() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call("workspace_read", json!({ "task": task }));

    assert!(
        told(&said)
            .contains("`ref` opens a step, record or note, and `view: \"trail\"` the history"),
        "{said}"
    );
}

#[test]
fn the_trail_view_with_a_parts_step_ref_on_its_mother_names_the_part() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    let on_part = step_ref(&served, &part, 0);

    let said = talk.refused(
        "workspace_read",
        json!({ "task": mother, "view": "trail", "ref": on_part }),
    );

    assert!(said.contains("is on its part"), "{said}");
    let opened = talk.call(
        "workspace_read",
        json!({ "task": part, "view": "trail", "ref": on_part }),
    );
    assert!(
        opened.get("isError").is_none_or(|one| one != true),
        "{opened}"
    );
}

#[test]
fn a_long_why_on_a_restaged_record_is_clipped_in_its_steps_trail() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let one = step_ref(&served, &task, 0);
    let mut args = record_args(
        task.as_str(),
        "Export",
        json!({ "kind": "pr", "stage": "open", "url": URL }),
    );
    args["step"] = json!(one);
    talk.call("task_note", args);
    let long = "why ".repeat(400);
    talk.call(
        "task_note",
        record_args(&task, &long, json!({ "stage": "failed", "url": URL })),
    );

    let said = talk.call("workspace_read", json!({ "task": task, "ref": one }));

    let trail = shown(&said)["trail"].as_array().unwrap();
    let restaged = trail
        .iter()
        .find(|one| one["chapter"] == "restaged")
        .expect("the restage on the step's trail");
    let longest = restaged["changes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|one| ["from", "to"].map(|side| one[side].as_str().unwrap_or("").chars().count()))
        .max()
        .unwrap();
    assert!(longest <= 301, "{restaged}");
    assert_eq!(restaged["cut"], true, "{restaged}");
}

fn files_a_branch(talk: &mut Connection, task: &str, branch: &str, commit: &str) -> Value {
    talk.call(
        "task_note",
        record_args(
            task,
            "Export the data",
            json!({ "kind": "pr", "stage": "open", "repo": "github.com/owner/repo", "branch": branch, "commit": commit }),
        ),
    )
}

#[test]
fn a_branch_filed_without_a_link_is_never_called_a_pull_request() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let step = step_ref(&served, &task, 0);

    let said = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data", "step": step,
                "record": { "kind": "pr", "stage": "open", "repo": "github.com/owner/repo",
                            "branch": "feat/export", "commit": SHA } }),
    );

    let text = told(&said);
    assert!(
        text.contains("Filed the branch `feat/export`, \"Export the data\""),
        "{text}"
    );
    assert!(text.contains("with no pull request yet"), "{text}");
    assert!(text.contains("when the pull request opens"), "{text}");
    assert!(!text.contains("Filed the pull request"), "{text}");
    assert_eq!(shown(&said)["published"], "branch", "{said}");

    let index = talk.call("workspace_read", json!({ "task": task }));
    let text = told(&index);
    assert!(text.contains("[branch, no PR] Export the data"), "{text}");
    assert!(text.contains("branch `feat/export`"), "{text}");
    assert!(
        text.contains("Pull requests: branches with no pull request yet, 1 open of 1:"),
        "{text}"
    );
    assert!(!text.contains("open PR(s)"), "{text}");
    assert!(text.contains("1 branch(es) with no PR"), "{text}");
    let steps = shown(&index)["steps"].as_array().unwrap();
    let one = steps.iter().find(|one| one["ref"] == step).unwrap();
    assert_eq!(one["branches"], 1, "{index}");
    assert!(one.get("prs").is_none(), "{index}");
    assert_eq!(shown(&index)["prs"][0]["published"], "branch", "{index}");

    let nameless = talk.call(
        "task_note",
        record_args(
            &task,
            "Another one",
            json!({ "kind": "pr", "stage": "open", "repo": "github.com/owner/repo" }),
        ),
    );
    assert!(
        told(&nameless).contains("Filed the branch \"Another one\""),
        "{nameless}"
    );
}

#[test]
fn the_index_counts_branches_apart_from_open_pull_requests() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    files_a_pr(&mut talk, &task);
    let before = talk.call("workspace_read", json!({ "task": task }));
    assert!(
        told(&before).contains("Pull requests, 1 open of 1:"),
        "{}",
        told(&before)
    );
    assert!(!told(&before).contains("branches with no pull request yet"));

    files_a_branch(&mut talk, &task, "feat/other", SHA);
    let index = talk.call("workspace_read", json!({ "task": task }));
    let text = told(&index);
    assert!(
        text.contains(
            "Pull requests, 1 open of 1; branches with no pull request yet, 1 open of 1:"
        ),
        "{text}"
    );
    assert!(
        text.contains("[open] Export the data — https://github.com/Owner/Repo/pull/12"),
        "{text}"
    );
    assert!(
        text.contains("[branch, no PR] Export the data — branch `feat/other`"),
        "{text}"
    );
    let prs = shown(&index)["prs"].as_array().unwrap();
    assert_eq!(
        prs.iter()
            .filter(|one| one["published"] == "branch")
            .count(),
        1,
        "{index}"
    );
}

#[test]
fn a_branch_takes_its_link_and_reads_as_a_pull_request_after() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let filed = files_a_branch(&mut talk, &task, "feat/export", SHA);
    let record = shown(&filed)["record"].as_str().unwrap().to_string();

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Opened",
            json!({ "kind": "pr", "stage": "open", "url": URL, "branch": "feat/export", "ref": record }),
        ),
    );

    let text = told(&said);
    assert!(
        text.contains(&format!(
            "It was a branch with no pull request; it is the pull request {URL} now."
        )),
        "{text}"
    );
    assert!(shown(&said).get("published").is_none(), "{said}");
    assert_eq!(records_of(&served, &task).len(), 1);

    let index = talk.call("workspace_read", json!({ "task": task }));
    let text = told(&index);
    assert!(
        text.contains(&format!("[open] Export the data — {URL}")),
        "{text}"
    );
    assert!(text.contains("Pull requests, 1 open of 1:"), "{text}");
    assert!(!text.contains("no PR"), "{text}");
    assert!(
        shown(&index)["prs"][0].get("published").is_none(),
        "{index}"
    );
}

#[test]
fn a_resent_commit_says_which_commit_it_replaced() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let filed = files_a_branch(&mut talk, &task, "feat/export", SHA);
    let record = shown(&filed)["record"].as_str().unwrap().to_string();
    let newer = "fedcba9876543210fedcba9876543210fedcba98";

    let same = talk.call(
        "task_note",
        record_args(
            &task,
            "Again",
            json!({ "stage": "open", "ref": record, "commit": SHA }),
        ),
    );
    assert!(!told(&same).contains("in place of"), "{}", told(&same));
    assert!(!told(&same).contains("Its commit is"), "{}", told(&same));

    let said = talk.call(
        "task_note",
        record_args(
            &task,
            "Again",
            json!({ "stage": "open", "ref": record, "commit": newer }),
        ),
    );
    assert!(
        told(&said).contains(&format!(
            "Its commit is now `{newer}`, in place of `{SHA}`."
        )),
        "{}",
        told(&said)
    );
    assert_eq!(records_of(&served, &task)[0].commit.as_deref(), Some(newer));
}

#[test]
fn a_pending_item_with_a_branch_is_refused_and_taught_the_branch_record() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    for kind in ["pending", "issue"] {
        let refused = talk.refused(
            "task_note",
            record_args(
                &task,
                "A title",
                json!({ "kind": kind, "stage": "open", "branch": "feat/x" }),
            ),
        );
        assert!(refused.contains("`kind: \"pr\"`"), "{refused}");
        assert!(
            refused.contains("`repo`, `branch` and `commit` and no `url`"),
            "{refused}"
        );
        assert!(
            refused.contains("it reads as a branch until its `url` comes"),
            "{refused}"
        );
    }
    assert!(records_of(&served, &task).is_empty());
}

#[test]
fn a_mothers_index_tells_a_parts_branch_as_a_branch() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    files_a_branch(&mut talk, &part, "feat/export", SHA);

    let said = talk.call("workspace_read", json!({ "task": mother }));

    let pr = &shown(&said)["parts"][0]["prs"][0];
    assert_eq!(pr["published"], "branch", "{said}");
    let text = told(&said);
    assert!(text.contains("branch pr-"), "{text}");
    assert!(text.contains("[branch, no PR]"), "{text}");
    assert!(!text.contains("PR pr-"), "{text}");
}

fn sets_things_right(talk: &mut Connection, task: &str) {
    talk.call(
        "task_edit_steps",
        json!({ "action": "reword", "task": task, "step": "one", "text": "one, better" }),
    );
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "two" }),
    );
    talk.call(
        "task_edit_steps",
        json!({ "action": "untick", "task": task, "step": "two" }),
    );
    let record = files_a_pr(talk, task);
    for stage in ["failed", "fixed"] {
        talk.call(
            "task_note",
            record_args(task, "Moved", json!({ "stage": stage, "ref": record })),
        );
    }
}

#[test]
fn the_index_says_what_was_set_right_and_the_trail_lists_only_that() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    sets_things_right(&mut talk, &task);

    let said = talk.call("workspace_read", json!({ "task": task }));

    let text = told(&said);
    assert!(
        text.contains(
            "Corrected: 1 step(s) reworded, 1 step(s) reopened, \
             1 record(s) failed, discarded or reopened. \
             `workspace_read` with `view: \"trail\"` and `only: \"corrections\"` lists those on its trail."
        ),
        "{text}"
    );
    assert_eq!(
        shown(&said)["corrections"],
        json!({ "reworded": 1, "reopened": 1, "records_turned": 1 }),
        "{said}"
    );
    assert!(text.contains("Written by: you "), "{text}");
    assert!(shown(&said)["by"]["you"].as_u64().unwrap() >= 6, "{said}");
    assert!(text.contains("(reworded)"), "{text}");
    assert!(text.contains("(reopened)"), "{text}");

    let only = trail_of(&mut talk, &task, json!({ "only": "corrections" }));

    assert_eq!(shown(&only)["only"], "corrections", "{only}");
    let chapters: Vec<&str> = shown(&only)["trail"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["chapter"].as_str().unwrap())
        .collect();
    assert_eq!(chapters.len(), 3, "{chapters:?}");
    for plain in ["born", "planned", "ticked", "recorded"] {
        assert!(!chapters.contains(&plain), "{chapters:?}");
    }
    assert!(
        told(&only).contains("its corrections only"),
        "{}",
        told(&only)
    );

    let by_ref = step_ref(&served, &task, 1);
    let step = trail_of(
        &mut talk,
        &task,
        json!({ "only": "corrections", "ref": by_ref }),
    );
    let on_step = shown(&step)["trail"].as_array().unwrap();
    assert_eq!(on_step.len(), 1, "{step}");
    assert_eq!(on_step[0]["chapter"], "unticked", "{step}");
}

#[test]
fn a_task_with_nothing_set_right_has_no_corrected_line_and_its_trail_says_so() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "one" }),
    );

    let said = talk.call("workspace_read", json!({ "task": task }));
    assert!(!told(&said).contains("Corrected:"), "{}", told(&said));
    assert!(shown(&said).get("corrections").is_none(), "{said}");

    let only = trail_of(&mut talk, &task, json!({ "only": "corrections" }));
    assert!(
        told(&only).contains("No corrections on its trail"),
        "{}",
        told(&only)
    );
    assert_eq!(shown(&only)["corrections"], 0, "{only}");
    assert_eq!(shown(&only)["only"], "corrections", "{only}");
}

#[test]
fn only_takes_corrections_and_only_with_a_trail() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let other = talk.refused(
        "workspace_read",
        json!({ "task": task, "view": "trail", "only": "x" }),
    );
    assert!(other.contains("\"corrections\" alone"), "{other}");

    // Without `view`, `only` can mean nothing but the trail, and is read so.
    let bare = talk.call(
        "workspace_read",
        json!({ "task": task, "only": "corrections" }),
    );
    let read_as = shown(&bare)["read_as"].as_array().unwrap();
    assert!(
        read_as
            .iter()
            .any(|one| one == "`only` with `view: \"trail\"`"),
        "{bare}"
    );
    assert_eq!(shown(&bare)["only"], "corrections", "{bare}");
    assert_eq!(shown(&bare)["corrections"], 0, "{bare}");

    // Beside another view it still says where it belongs.
    let carded = talk.refused(
        "workspace_read",
        json!({ "task": task, "view": "card", "only": "corrections" }),
    );
    assert!(carded.contains("`only` filters a task's trail"), "{carded}");
}

#[test]
fn the_written_by_line_tells_the_person_apart_from_the_agent() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    served
        .person()
        .adds_step(person::task(&task), "Added by hand");

    let said = talk.call("workspace_read", json!({ "task": task }));

    let by = shown(&said)["by"].as_object().unwrap();
    assert_eq!(by["the person"], 1, "{said}");
    assert!(by["you"].as_u64().unwrap() >= 1, "{said}");
    assert!(told(&said).contains("the person 1"), "{}", told(&said));
}

#[test]
fn a_mother_counts_its_parts_corrections_and_each_part_line_its_own() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "reword", "task": part, "step": "write", "text": "write it down" }),
    );

    let said = talk.call("workspace_read", json!({ "task": mother }));

    assert_eq!(shown(&said)["parts"][0]["corrections"], 1, "{said}");
    assert_eq!(shown(&said)["parts_corrections"], 1, "{said}");
    let text = told(&said);
    assert!(text.contains("1 correction(s)"), "{text}");
    assert!(
        text.contains("Its parts: 1 correction(s) over 1 part(s)"),
        "{text}"
    );
    assert!(!text.contains("Corrected:"), "{text}");
}

#[test]
fn a_mother_says_who_wrote_on_it_apart_from_who_wrote_on_its_parts() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "reword", "task": part, "step": "write", "text": "write it down" }),
    );
    served
        .person()
        .notes(person::task(&part), "the office opens at nine");

    let said = talk.call("workspace_read", json!({ "task": mother }));

    let text = told(&said);
    let line = text
        .lines()
        .find(|one| one.starts_with("Written by:"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(line.starts_with("Written by: you "), "{line}");
    assert!(line.contains("; its parts: "), "{line}");
    assert!(
        line.split("; its parts: ")
            .nth(1)
            .unwrap()
            .contains("the person 1"),
        "{line}"
    );
    let own = shown(&said)["by"].as_object().expect("its own writers");
    assert!(own.contains_key("you"), "{said}");
    assert!(
        !own.contains_key("the person"),
        "what the person wrote on a part is not the mother's: {said}"
    );
    let parts = shown(&said)["parts_by"]
        .as_object()
        .expect("its parts' writers");
    assert_eq!(parts["the person"], 1, "{said}");
    assert!(parts.contains_key("you"), "{said}");
}

fn replaces_its_first_note(talk: &mut Connection, task: &str) {
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "First thought" }),
    );
    let read = talk.call("workspace_read", json!({ "task": task, "notes": 0 }));
    let first = shown(&read)["journal"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Better thought", "replaces": first }),
    );
}

#[test]
fn a_parts_correction_count_is_what_its_own_trail_lists_and_a_replaced_note_stays_apart() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "reword", "task": part, "step": "write", "text": "write it down" }),
    );
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": part, "step": "test" }),
    );
    talk.call(
        "task_edit_steps",
        json!({ "action": "untick", "task": part, "step": "test" }),
    );
    replaces_its_first_note(&mut talk, &part);

    let said = talk.call("workspace_read", json!({ "task": mother }));

    let line = &shown(&said)["parts"][0];
    let counted = line["corrections"].as_u64().unwrap() as usize;
    assert_eq!(counted, 2, "{said}");
    assert_eq!(line["notes_replaced"], 1, "{said}");
    let trail = trail_of(&mut talk, &part, json!({ "only": "corrections" }));
    let listed = shown(&trail)["trail"].as_array().unwrap().len()
        + shown(&trail)["trail_earlier"].as_u64().unwrap_or(0) as usize;
    assert_eq!(counted, listed, "{trail}");
    let text = told(&said);
    assert!(
        text.contains("2 correction(s), 1 note(s) replaced"),
        "{text}"
    );
    assert!(
        text.contains("Its parts: 2 correction(s), 1 note(s) replaced over 1 part(s)"),
        "{text}"
    );
    assert_eq!(shown(&said)["parts_corrections"], 2, "{said}");
    assert_eq!(shown(&said)["parts_notes_replaced"], 1, "{said}");
}

#[test]
fn a_page_with_only_the_step_back_announces_no_versions() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_edit_steps",
        json!({ "action": "reword", "task": task, "step": "one", "text": "one, better" }),
    );

    let said = talk.call("workspace_read", json!({ "task": task }));
    let versions = talk.call("workspace_read", json!({ "doc": task, "view": "versions" }));

    assert_eq!(shown(&versions)["kept_here"], 0, "{versions}");
    assert!(!told(&said).contains("page version(s)"), "{}", told(&said));
    assert!(
        shown(&said)["corrections"].get("page_versions").is_none(),
        "{said}"
    );
}

#[test]
fn an_empty_corrections_read_of_a_mother_names_the_parts_that_hold_some() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "reword", "task": part, "step": "write", "text": "write it down" }),
    );

    let only = trail_of(&mut talk, &mother, json!({ "only": "corrections" }));

    let text = told(&only);
    assert!(text.contains("No corrections on its trail"), "{text}");
    assert!(
        text.contains("Its parts hold 1 correction(s) on their own trails: part "),
        "{text}"
    );
    assert!(text.contains("\"Export part\" 1."), "{text}");
    assert_eq!(shown(&only)["corrections"], 0, "{only}");
    assert_eq!(shown(&only)["parts_corrections"], 1, "{only}");
    assert_eq!(shown(&only)["parts_corrected"][0]["title"], "Export part");
    assert_eq!(shown(&only)["parts_corrected"][0]["corrections"], 1);
    assert!(shown(&only).get("parts_corrected_left").is_none(), "{only}");
}

#[test]
fn past_five_parts_the_empty_corrections_read_counts_the_rest() {
    let served = Served::new();
    let mut talk = served.connect();
    let parts: Vec<Value> = (1..=7)
        .map(|n| json!({ "title": format!("Part number {n}"), "steps": ["write"] }))
        .collect();
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the export", "list": "Personal",
                "steps": ["plan"], "parts": parts }),
    );
    let mother = shown(&made)["id"].as_str().unwrap().to_string();
    for n in 1..=7 {
        let part = served
            .person()
            .id_of(&format!("Part number {n}"))
            .to_string();
        talk.call(
            "task_edit_steps",
            json!({ "action": "reword", "task": part, "step": "write", "text": "write it down" }),
        );
    }

    let only = trail_of(&mut talk, &mother, json!({ "only": "corrections" }));

    let text = told(&only);
    assert!(
        text.contains("Its parts hold 7 correction(s) on their own trails: "),
        "{text}"
    );
    assert!(text.contains(" and 2 more part(s)."), "{text}");
    assert_eq!(shown(&only)["parts_corrections"], 7, "{only}");
    assert_eq!(shown(&only)["parts_corrected"].as_array().unwrap().len(), 5);
    assert_eq!(shown(&only)["parts_corrected_left"], 2, "{only}");
}

#[test]
fn a_part_line_says_its_discarded_steps_beside_its_count() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the export", "list": "Personal", "steps": ["plan"],
                "parts": [{ "title": "Pruned part",
                            "steps": ["a1", "a2", "d1", "d2", "d3", "d4", "d5"] }] }),
    );
    let mother = shown(&made)["id"].as_str().unwrap().to_string();
    let part = served.person().id_of("Pruned part").to_string();
    for step in ["a1", "a2"] {
        talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": part, "step": step }),
        );
    }
    let before = talk.call("workspace_read", json!({ "task": mother }));
    assert!(!told(&before).contains("discarded"), "{}", told(&before));
    assert!(
        shown(&before)["parts"][0].get("discarded").is_none(),
        "{before}"
    );
    for step in ["d1", "d2", "d3", "d4", "d5"] {
        talk.call(
            "task_edit_steps",
            json!({ "action": "discard", "task": part, "step": step, "why": "Out of scope" }),
        );
    }

    let said = talk.call("workspace_read", json!({ "task": mother }));

    assert!(
        told(&said).contains("2 of 2 steps, 5 discarded"),
        "{}",
        told(&said)
    );
    assert_eq!(shown(&said)["parts"][0]["discarded"], 5, "{said}");
}

fn ticks_all(talk: &mut Connection, task: &str, steps: [&str; 2]) {
    for step in steps {
        talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": task, "step": step }),
        );
    }
}

fn says_done_and_takes_it_back(talk: &mut Connection, task: &str) {
    for outcome in ["done", "withdraw"] {
        talk.call(
            "task_resolve",
            json!({ "outcome": outcome, "task": task, "body": "checked it" }),
        );
    }
}

fn notes_of(said: &Value) -> Vec<String> {
    told(said)
        .lines()
        .filter_map(|one| one.split("noted: ").nth(1))
        .map(str::to_string)
        .collect()
}

#[test]
fn a_limit_takes_that_many_of_the_latest_and_a_cursor_pages_back_without_overlap() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    for n in 1..=14 {
        person.notes(id, &format!("note {n:02}"));
    }
    let mut talk = served.connect();
    let task = id.to_string();

    let first = trail_of(&mut talk, &task, json!({ "limit": 6 }));
    assert_eq!(
        shown(&first)["trail"].as_array().unwrap().len(),
        6,
        "{first}"
    );
    assert_eq!(shown(&first)["trail_earlier"], 9, "{first}");
    assert_eq!(shown(&first)["trail_cursor"], 6, "{first}");
    let latest = notes_of(&first);
    assert_eq!(latest.len(), 6, "{latest:?}");
    assert!(latest[0].starts_with("note 09"), "{latest:?}");
    assert!(latest[5].starts_with("note 14"), "{latest:?}");

    let second = trail_of(&mut talk, &task, json!({ "limit": 6, "cursor": 6 }));
    assert_eq!(
        shown(&second)["trail"].as_array().unwrap().len(),
        6,
        "{second}"
    );
    assert_eq!(shown(&second)["trail_later"], 6, "{second}");
    assert_eq!(shown(&second)["trail_earlier"], 3, "{second}");
    assert_eq!(shown(&second)["trail_cursor"], 12, "{second}");
    let before = notes_of(&second);
    assert_eq!(before.len(), 6, "{before:?}");
    assert!(before[0].starts_with("note 03"), "{before:?}");
    assert!(before[5].starts_with("note 08"), "{before:?}");
    for one in &before {
        assert!(!latest.contains(one), "{one}");
    }
}

#[test]
fn a_trail_tells_the_word_that_it_is_done_and_the_word_taken_back() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    ticks_all(&mut talk, &task, ["one", "two"]);
    talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "checked it" }),
    );

    let said = trail_of(&mut talk, &task, json!({}));

    let text = told(&said);
    assert!(text.contains("said it done"), "{text}");
    let pages = shown(&said)["trail"].as_array().unwrap();
    let word = pages
        .iter()
        .find(|one| one["chapter"] == "saiddone")
        .unwrap_or_else(|| panic!("{said}"));
    assert_eq!(word["by"], "you", "{said}");

    talk.call(
        "task_resolve",
        json!({ "outcome": "withdraw", "task": task, "body": "not yet" }),
    );

    let said = trail_of(&mut talk, &task, json!({}));
    let text = told(&said);
    assert!(
        text.contains("took back the word that it was done"),
        "{text}"
    );
    let pages = shown(&said)["trail"].as_array().unwrap();
    assert!(
        pages.iter().any(|one| one["chapter"] == "withdrew"),
        "{said}"
    );
}

#[test]
fn only_corrections_lists_the_word_taken_back_and_a_part_counts_it_as_listed() {
    let served = Served::new();
    let mut talk = served.connect();
    let (mother, part) = mother_with_part(&served, &mut talk);
    ticks_all(&mut talk, &part, ["write", "test"]);
    says_done_and_takes_it_back(&mut talk, &part);

    let only = trail_of(&mut talk, &part, json!({ "only": "corrections" }));

    let text = told(&only);
    assert!(
        text.contains("took back the word that it was done"),
        "{text}"
    );
    assert!(!text.contains("said it done"), "{text}");
    let pages = shown(&only)["trail"].as_array().unwrap();
    assert_eq!(pages.len(), 1, "{only}");
    assert_eq!(pages[0]["chapter"], "withdrew", "{only}");
    let listed = pages.len() + shown(&only)["trail_earlier"].as_u64().unwrap_or(0) as usize;
    let said = talk.call("workspace_read", json!({ "task": mother }));
    let counted = shown(&said)["parts"][0]["corrections"].as_u64().unwrap() as usize;
    assert_eq!(counted, listed, "{said}");
    let line = told(&said);
    assert!(line.contains("1 correction(s)"), "{line}");
}

#[test]
fn a_limit_is_cut_to_forty_and_a_zero_limit_reads_one() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    for n in 1..=50 {
        person.notes(id, &format!("note {n:02}"));
    }
    let mut talk = served.connect();
    let task = id.to_string();

    let many = trail_of(&mut talk, &task, json!({ "limit": 500 }));
    assert_eq!(
        shown(&many)["trail"].as_array().unwrap().len(),
        40,
        "{many}"
    );
    assert_eq!(shown(&many)["trail_earlier"], 11, "{many}");
    assert_eq!(shown(&many)["trail_cursor"], 40, "{many}");

    let none = trail_of(&mut talk, &task, json!({ "limit": 0 }));
    assert_eq!(shown(&none)["trail"].as_array().unwrap().len(), 1, "{none}");
    assert_eq!(shown(&none)["trail_earlier"], 50, "{none}");
    assert_eq!(shown(&none)["trail_cursor"], 1, "{none}");
    assert!(told(&none).contains("note 50"), "{}", told(&none));
}

#[test]
fn a_limit_also_holds_for_the_corrections_only_and_for_the_trail_of_a_step() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    sets_things_right(&mut talk, &task);

    let all = trail_of(&mut talk, &task, json!({ "only": "corrections" }));
    assert_eq!(shown(&all)["trail"].as_array().unwrap().len(), 3, "{all}");
    let latest = shown(&all)["trail"][2]["chapter"].clone();

    let some = trail_of(
        &mut talk,
        &task,
        json!({ "only": "corrections", "limit": 2 }),
    );
    assert_eq!(shown(&some)["only"], "corrections", "{some}");
    let kept = shown(&some)["trail"].as_array().unwrap();
    assert_eq!(kept.len(), 2, "{some}");
    assert_eq!(kept[1]["chapter"], latest, "{some}");
    assert_eq!(shown(&some)["trail_earlier"], 1, "{some}");
    assert_eq!(shown(&some)["trail_cursor"], 2, "{some}");

    let older = trail_of(
        &mut talk,
        &task,
        json!({ "only": "corrections", "limit": 2, "cursor": 2 }),
    );
    let rest = shown(&older)["trail"].as_array().unwrap();
    assert_eq!(rest.len(), 1, "{older}");
    assert_eq!(rest[0], shown(&all)["trail"][0], "{older}");
    assert!(shown(&older).get("trail_earlier").is_none(), "{older}");

    let step = proposed(&mut talk, "Another plan");
    let two = step_ref(&served, &step, 0);
    worked_on(&mut talk, &step, &two);

    let whole = trail_of(&mut talk, &step, json!({ "ref": two }));
    assert_eq!(chapters_of(&whole).len(), 10, "{whole}");

    let part = trail_of(&mut talk, &step, json!({ "ref": two, "limit": 3 }));
    assert_eq!(chapters_of(&part), ["wrote", "marked", "ticked"], "{part}");
    assert_eq!(shown(&part)["trail_earlier"], 7, "{part}");
    assert_eq!(shown(&part)["trail_cursor"], 3, "{part}");
}

#[test]
fn a_plain_note_on_a_todo_step_says_it_now_reads_as_begun() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Started it", "step": "one" }),
    );

    assert!(
        told(&said).contains("It is on the step \"one\", which now reads as begun."),
        "{said}"
    );
    assert_eq!(shown(&said)["step_begun"], true, "{said}");
    let read = talk.call("workspace_read", json!({ "task": task }));
    assert!(told(&read).contains("[doing] one"), "{read}");
}

#[test]
fn an_important_note_on_a_todo_step_leaves_it_not_begun() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Decided: wait for the API",
            "step": "one", "important": true,
        }),
    );

    assert!(
        told(&said).contains(
            "It is on the step \"one\", which stays not begun: an important note does not start it."
        ),
        "{said}"
    );
    assert!(shown(&said).get("step_begun").is_none(), "{said}");
    let read = talk.call("workspace_read", json!({ "task": task }));
    assert!(told(&read).contains("[todo] one"), "{read}");
}

#[test]
fn a_note_on_a_step_already_under_way_says_neither() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Started it", "step": "one" }),
    );

    for important in [false, true] {
        let said = talk.call(
            "task_note",
            json!({
                "action": "add", "task": task, "body": "More on it", "step": "one",
                "important": important,
            }),
        );
        let text = told(&said);
        assert!(text.contains("It is on the step \"one\"."), "{said}");
        assert!(!text.contains("begun"), "{said}");
        assert!(shown(&said).get("step_begun").is_none(), "{said}");
    }
}

const PULL: &str = "https://github.com/acme/widgets/pull/7";

#[test]
fn a_record_filed_on_a_todo_step_says_the_step_now_reads_as_begun() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Opened the PR", "step": "one",
            "record": { "kind": "pr", "stage": "open", "url": PULL, "title": "Export the data" },
        }),
    );

    assert!(
        told(&said).contains("The step \"one\" now reads as begun."),
        "{said}"
    );
    assert_eq!(shown(&said)["step_begun"], true, "{said}");
    let read = talk.call("workspace_read", json!({ "task": task }));
    assert!(told(&read).contains("[doing] one"), "{read}");
}

#[test]
fn a_second_record_on_a_step_already_under_way_does_not_say_it_begun() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Opened the PR", "step": "one",
            "record": { "kind": "pr", "stage": "open", "url": PULL, "title": "Export the data" },
        }),
    );

    let said = talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Filed the issue", "step": "one",
            "record": {
                "kind": "issue", "stage": "open",
                "url": "https://github.com/acme/widgets/issues/9", "title": "Slow export",
            },
        }),
    );

    assert!(!told(&said).contains("begun"), "{said}");
    assert!(shown(&said).get("step_begun").is_none(), "{said}");
}

#[test]
fn a_record_filed_with_no_step_does_not_say_a_step_begun() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Opened the PR",
            "record": { "kind": "pr", "stage": "open", "url": PULL, "title": "Export the data" },
        }),
    );

    assert!(!told(&said).contains("begun"), "{said}");
    assert!(shown(&said).get("step_begun").is_none(), "{said}");
    let read = talk.call("workspace_read", json!({ "task": task }));
    assert!(told(&read).contains("[todo] one"), "{read}");
}

#[test]
fn a_record_sent_again_with_a_todo_step_says_that_step_now_reads_as_begun() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Opened the PR",
            "record": { "kind": "pr", "stage": "open", "url": PULL, "title": "Export the data" },
        }),
    );

    let said = talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "CI failed", "step": "two",
            "record": { "stage": "failed", "url": PULL },
        }),
    );

    assert!(
        told(&said).contains("The step \"two\" now reads as begun."),
        "{said}"
    );
    assert_eq!(shown(&said)["step_begun"], true, "{said}");
    let read = talk.call("workspace_read", json!({ "task": task }));
    assert!(told(&read).contains("[doing] two"), "{read}");
}

#[test]
fn a_note_opening_with_a_label_is_suggested_for_the_mark_and_never_marked() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "DECISIÓN: usar X" }),
    );

    assert_eq!(shown(&said)["label"], "DECISIÓN", "{said}");
    assert!(told(&said).contains("«DECISIÓN»"), "{said}");
    assert!(told(&said).contains("task_edit_steps"), "{said}");
    assert!(shown(&said).get("important").is_none(), "{said}");
    assert!(marked_notes(&served, &task).is_empty());
    let read = talk.call("workspace_read", json!({ "task": task }));
    assert!(!told(&read).contains("Marked important"), "{read}");
    assert!(shown(&read).get("important").is_none(), "{read}");
}

#[test]
fn a_common_note_or_one_marked_on_the_spot_carries_no_label_suggestion() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let plain = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "una nota común" }),
    );
    let marked = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "DECISIÓN: usar Y", "important": true }),
    );

    assert!(shown(&plain).get("label").is_none(), "{plain}");
    assert!(!told(&plain).contains("task_edit_steps"), "{plain}");
    assert!(shown(&marked).get("label").is_none(), "{marked}");
    assert!(!told(&marked).contains("task_edit_steps"), "{marked}");
}
