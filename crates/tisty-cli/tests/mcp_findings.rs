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

    fn session(&self) -> Connection {
        self.connected(apart())
    }

    fn connected(&self, mut command: Command) -> Connection {
        let root = self.home.path();
        let mut child = command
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

    fn page_name(&self, task: &str) -> String {
        let state = self.person().state();
        tisty_core::task_docs::of(&state, person::task(task))
            .expect("the task has a page")
            .file
            .clone()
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
}

#[cfg(windows)]
fn apart() -> Command {
    use std::os::windows::process::CommandExt;
    let mut shell = Command::new("cmd");
    shell.raw_arg(format!(
        "/d /s /c \"\"{}\" mcp\"",
        env!("CARGO_BIN_EXE_tisty")
    ));
    shell
}

#[cfg(not(windows))]
fn apart() -> Command {
    let mut shell = Command::new("/bin/sh");
    shell.args(["-c", "\"$0\" mcp; :", env!("CARGO_BIN_EXE_tisty")]);
    shell
}

struct Connection {
    child: Child,
    into: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn line(&mut self, method: &str, params: Value) -> String {
        self.next += 1;
        let asked = json!({
            "jsonrpc": "2.0", "id": self.next, "method": method, "params": params,
        });
        let into = self.into.as_mut().unwrap();
        writeln!(into, "{asked}").unwrap();
        into.flush().unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        line
    }

    fn answer_line(&mut self, name: &str, args: Value) -> String {
        self.line("tools/call", json!({ "name": name, "arguments": args }))
    }

    fn answer(&mut self, name: &str, args: Value) -> Value {
        let line = self.answer_line(name, args);
        serde_json::from_str::<Value>(&line).unwrap()["result"].clone()
    }

    fn tools(&mut self) -> Vec<Value> {
        let line = self.line("tools/list", json!({}));
        serde_json::from_str::<Value>(&line).unwrap()["result"]["tools"]
            .as_array()
            .unwrap()
            .clone()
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

fn everything(said: &Value) -> String {
    said.to_string()
}

fn filed(talk: &mut Connection, title: &str) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Work" }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

fn filed_from(talk: &mut Connection, title: &str, source: &str) -> Value {
    talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Work", "source": source }),
    )
}

fn refs_in(said: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (at, _) in said.match_indices("s-") {
        let tail: String = said[at..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        if tail.len() >= 8 && !found.contains(&tail) {
            found.push(tail);
        }
    }
    found
}

fn with_repeated_steps(talk: &mut Connection) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Say it twice", "list": "Work",
            "steps": ["dup", "dup", "Dup", "other"] }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

fn ticked_steps(served: &Served, task: &str) -> usize {
    served.person().state().tasks[&person::task(task)]
        .steps
        .iter()
        .filter(|one| one.done)
        .count()
}

const BIG: usize = 100_000;

#[test]
fn a_source_written_with_another_case_slash_or_anchor_is_the_same_source() {
    let served = Served::new();
    let mut talk = served.session();
    let first = filed_from(&mut talk, "Fix five", "https://Example.com/issues/5");
    let id = shown(&first)["id"].as_str().unwrap().to_string();

    for variant in [
        "https://example.com/issues/5/",
        "https://example.com/issues/5#top",
        "https://example.com/issues/5/#x",
    ] {
        let again = filed_from(&mut talk, "Fix five again", variant);
        assert_eq!(shown(&again)["proposed"], false, "{variant}: {again}");
        assert_eq!(shown(&again)["id"], id.as_str(), "{variant}: {again}");
    }
}

#[test]
fn a_source_with_another_query_is_another_source() {
    let served = Served::new();
    let mut talk = served.session();
    let first = filed_from(&mut talk, "Fix five", "https://Example.com/issues/5");
    let id = shown(&first)["id"].as_str().unwrap().to_string();

    let other = filed_from(
        &mut talk,
        "Fix five with a query",
        "https://example.com/issues/5?x=1",
    );

    assert_eq!(shown(&other)["proposed"], true, "{other}");
    assert_ne!(shown(&other)["id"], id.as_str(), "{other}");
}

#[test]
fn a_source_that_is_not_a_link_keeps_its_anchors_apart() {
    let served = Served::new();
    let mut talk = served.session();
    let first = filed_from(&mut talk, "Heading one", "notes.md#Heading");
    let second = filed_from(&mut talk, "Heading two", "notes.md#Other");

    assert_eq!(shown(&first)["proposed"], true, "{first}");
    assert_eq!(shown(&second)["proposed"], true, "{second}");
    assert_ne!(shown(&first)["id"], shown(&second)["id"]);
}

#[test]
fn a_link_whose_anchor_is_a_route_keeps_each_route_apart() {
    let served = Served::new();
    let mut talk = served.session();
    let first = filed_from(
        &mut talk,
        "Mail one",
        "https://mail.google.com/mail/u/0/#inbox/AAA",
    );
    let second = filed_from(
        &mut talk,
        "Mail two",
        "https://mail.google.com/mail/u/0/#inbox/BBB",
    );
    let third = filed_from(
        &mut talk,
        "Route six",
        "https://app.example.com/#!/issues/6",
    );

    assert_eq!(shown(&first)["proposed"], true, "{first}");
    assert_eq!(shown(&second)["proposed"], true, "{second}");
    assert_eq!(shown(&third)["proposed"], true, "{third}");
    assert_ne!(shown(&first)["id"], shown(&second)["id"]);
}

#[test]
fn searching_by_a_variant_of_a_source_finds_the_task_filed_from_it() {
    let served = Served::new();
    let mut talk = served.session();
    filed_from(&mut talk, "Fix five", "https://Example.com/issues/5");

    let found = talk.call(
        "workspace_search",
        json!({ "source": "https://example.com/issues/5/#x" }),
    );

    assert!(everything(&found).contains("Fix five"), "{found}");
    assert!(
        !everything(&found).contains("Nothing here came from that source"),
        "{found}"
    );
}

#[test]
fn from_source_with_a_trailing_slash_finds_the_task_filed_with_an_anchor() {
    let served = Served::new();
    let mut talk = served.session();
    filed_from(&mut talk, "Fix five", "https://Example.com/issues/5#top");

    let found = talk.call(
        "workspace_search",
        json!({ "from_source": "https://example.com/issues/5/" }),
    );

    assert!(everything(&found).contains("Fix five"), "{found}");
}

fn answers_small(name: &str, args: fn(&str, &str) -> Value) {
    let served = Served::new();
    let mut talk = served.session();
    let task = filed(&mut talk, "Small one");
    let big = "q".repeat(BIG);
    let line = talk.answer_line(name, args(&task, &big));
    assert!(
        line.len() < 20_000,
        "answered {} bytes: {}",
        line.len(),
        &line[..300]
    );
}

#[test]
fn a_read_with_a_ref_of_a_hundred_thousand_characters_never_echoes_it_whole() {
    answers_small(
        "workspace_read",
        |task, big| json!({ "task": task, "ref": big }),
    );
}

#[test]
fn a_read_of_a_task_of_a_hundred_thousand_characters_never_echoes_it_whole() {
    answers_small("workspace_read", |_, big| json!({ "task": big }));
}

#[test]
fn a_read_of_a_doc_of_a_hundred_thousand_characters_never_echoes_it_whole() {
    answers_small("workspace_read", |_, big| json!({ "doc": big }));
}

#[test]
fn a_guide_topic_of_a_hundred_thousand_characters_never_echoes_it_whole() {
    answers_small(
        "workspace_help",
        |_, big| json!({ "kind": "rules", "topic": big }),
    );
}

#[test]
fn a_search_query_of_a_hundred_thousand_characters_never_echoes_it_whole() {
    answers_small("workspace_search", |_, big| json!({ "query": big }));
}

fn dummy_for(name: &str, schema: &Value, task: &str) -> Option<Value> {
    if name == "task" || name == "to" || name == "part_of" {
        return Some(json!(task));
    }
    if let Some(first) = schema["enum"].as_array().and_then(|all| all.first()) {
        return Some(first.clone());
    }
    match schema["type"].as_str() {
        Some("string") => Some(json!("x")),
        Some("integer") => Some(json!(1)),
        Some("boolean") => Some(json!(false)),
        _ => None,
    }
}

#[test]
fn no_tool_answers_large_when_any_of_its_text_parameters_is_a_hundred_thousand_characters() {
    let served = Served::new();
    let mut talk = served.session();
    let tools = talk.tools();
    let big = "z".repeat(BIG);
    let mut large = Vec::new();

    for tool in &tools {
        let name = tool["name"].as_str().unwrap().to_string();
        let properties = tool["inputSchema"]["properties"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        let required: Vec<String> = tool["inputSchema"]["required"]
            .as_array()
            .map(|all| {
                all.iter()
                    .filter_map(|one| one.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        for (param, schema) in &properties {
            let is_text = schema["type"] == "string" && schema.get("enum").is_none();
            if !is_text {
                continue;
            }
            let task = filed(&mut talk, "Subject of the loop");
            let mut args = serde_json::Map::new();
            for (other, shape) in &properties {
                if other == param || !(required.contains(other) || other == "task") {
                    continue;
                }
                if let Some(value) = dummy_for(other, shape, &task) {
                    args.insert(other.clone(), value);
                }
            }
            args.insert(param.clone(), json!(big));
            let line = talk.answer_line(&name, Value::Object(args));
            if line.len() >= 20_000 {
                large.push(format!("{name}.{param}: {} bytes", line.len()));
            }
        }
    }

    assert!(large.is_empty(), "answered large: {large:#?}");
}

#[test]
fn a_task_the_person_closed_after_an_agent_said_it_done_is_told_closed_not_waiting() {
    let served = Served::new();
    let mut first = served.session();
    let task = filed(&mut first, "Ship the thing");
    first.call(
        "task_resolve",
        json!({ "task": task, "outcome": "done", "body": "Shipped and checked." }),
    );
    served.person().closes(person::task(&task));
    drop(first);

    let mut second = served.session();
    let said = second.call("workspace_resume", json!({}));
    let all = everything(&said);

    assert!(!all.contains("waits for the person"), "{all}");
    assert!(all.contains("it is closed"), "{all}");
}

#[test]
fn the_reason_an_agent_gave_for_a_dropped_task_is_never_told_as_the_person_s() {
    let served = Served::new();
    let mut first = served.session();
    let task = filed(&mut first, "Replace the vendor");
    first.call(
        "task_resolve",
        json!({ "task": task, "outcome": "not_doing", "body": "vendor gone" }),
    );
    served.person().drops(person::task(&task));

    let mut second = served.session();
    let refused = second.refused(
        "task_note",
        json!({ "task": task, "action": "add", "body": "More." }),
    );
    let read = second.call("workspace_read", json!({ "task": task }));

    assert!(
        refused.contains("they took the reason an agent gave: vendor gone"),
        "{refused}"
    );
    assert!(!refused.contains("their reason"), "{refused}");
    assert!(!everything(&read).contains("their reason"), "{read}");
    assert!(everything(&read).contains("reason_by"), "{read}");
}

#[test]
fn ticking_a_repeated_step_text_walks_down_its_open_copies() {
    let served = Served::new();
    let mut talk = served.session();
    let task = with_repeated_steps(&mut talk);

    for expected in [1, 2, 3] {
        let ticked = talk.call(
            "task_edit_steps",
            json!({ "action": "tick", "task": task, "step": "dup" }),
        );
        assert_eq!(shown(&ticked)["ticked"], 1, "{ticked}");
        assert_eq!(ticked_steps(&served, &task), expected);
    }
}

#[test]
fn a_repeated_step_text_is_refused_on_a_step_note() {
    let served = Served::new();
    let mut talk = served.session();
    let task = with_repeated_steps(&mut talk);

    let refused = talk.refused(
        "task_note",
        json!({ "task": task, "action": "add", "body": "About it.", "step": "dup" }),
    );

    assert!(
        refused.contains("Name the one you mean by its `ref`"),
        "{refused}"
    );
    assert_eq!(refs_in(&refused).len(), 3, "{refused}");
}

#[test]
fn a_repeated_step_text_is_refused_when_marking_important() {
    let served = Served::new();
    let mut talk = served.session();
    let task = with_repeated_steps(&mut talk);

    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": ["dup"] }),
    );

    assert!(
        refused.contains("Name the one you mean by its `ref`"),
        "{refused}"
    );
    assert_eq!(refs_in(&refused).len(), 3, "{refused}");
}

#[test]
fn a_repeated_step_is_ticked_by_a_ref_the_refusal_to_mark_it_named() {
    let served = Served::new();
    let mut talk = served.session();
    let task = with_repeated_steps(&mut talk);
    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": ["dup"] }),
    );
    let refs = refs_in(&refused);

    let ticked = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": refs[1] }),
    );

    assert_eq!(shown(&ticked)["ticked"], 1, "{ticked}");
    assert_eq!(ticked_steps(&served, &task), 1);
}

#[test]
fn a_note_and_an_important_mark_by_text_take_the_one_open_copy() {
    let served = Served::new();
    let mut talk = served.session();
    let task = with_repeated_steps(&mut talk);
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "dup" }),
    );
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "dup" }),
    );

    let noted = talk.call(
        "task_note",
        json!({ "task": task, "action": "add", "body": "About it.", "step": "dup" }),
    );
    let marked = talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": ["dup"] }),
    );

    assert_ne!(noted["isError"], true, "{noted}");
    assert_ne!(marked["isError"], true, "{marked}");
}

#[test]
fn a_repeated_step_is_ticked_by_a_ref_read_from_the_task() {
    let served = Served::new();
    let mut talk = served.session();
    let task = with_repeated_steps(&mut talk);
    let read = talk.call("workspace_read", json!({ "task": task }));
    let refs = refs_in(&everything(&read));
    assert!(refs.len() >= 4, "{read}");

    let ticked = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": refs[0] }),
    );

    assert_eq!(shown(&ticked)["ticked"], 1, "{ticked}");
}

#[test]
fn marking_an_already_ticked_step_important_does_not_claim_it_comes_first() {
    let served = Served::new();
    let mut talk = served.session();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Marks", "list": "Work", "steps": ["one", "two"] }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "one" }),
    );

    let marked = talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": ["one"] }),
    );

    assert!(
        !everything(&marked).contains("comes first in what is up next"),
        "{marked}"
    );
}

#[test]
fn marking_an_open_step_that_becomes_the_next_one_says_it_comes_first() {
    let served = Served::new();
    let mut talk = served.session();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Marks", "list": "Work", "steps": ["one", "two"] }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();

    let marked = talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": task, "steps": ["two"] }),
    );

    assert!(
        everything(&marked).contains("comes first in what is up next"),
        "{marked}"
    );
}

fn with_a_note(served: &Served, talk: &mut Connection, body: &str) -> String {
    let task = filed(talk, "Journal");
    let _ = served;
    talk.call(
        "task_note",
        json!({ "task": task, "action": "add", "body": body }),
    );
    task
}

fn longest_run_of(said: &Value, letter: char) -> usize {
    let all = everything(said);
    let (mut best, mut run) = (0, 0);
    for c in all.chars() {
        run = if c == letter { run + 1 } else { 0 };
        best = best.max(run);
    }
    best
}

#[test]
fn a_note_of_three_thousand_five_hundred_characters_is_clipped_in_the_index_and_whole_otherwise() {
    let served = Served::new();
    let mut talk = served.session();
    let task = with_a_note(&served, &mut talk, &"n".repeat(3_500));

    let index = talk.call("workspace_read", json!({ "task": task }));
    assert!(
        longest_run_of(&index, 'n') <= 1_000,
        "{}",
        longest_run_of(&index, 'n')
    );
    assert!(
        everything(&index).contains("`ref` with a note's id brings that one whole"),
        "{index}"
    );

    for args in [
        json!({ "task": task, "notes": 5 }),
        json!({ "task": task, "notes": 0 }),
    ] {
        let read = talk.call("workspace_read", args.clone());
        assert!(
            longest_run_of(&read, 'n') >= 3_500,
            "{args}: {}",
            longest_run_of(&read, 'n')
        );
    }
}

#[test]
fn a_note_the_person_wrote_past_four_thousand_is_cut_there_and_notes_zero_brings_it_whole() {
    let served = Served::new();
    let mut talk = served.session();
    let task = filed(&mut talk, "Journal");
    served
        .person()
        .notes(person::task(&task), &"p".repeat(5_000));

    let args = json!({ "task": task, "notes": 5 });
    let cut = talk.call("workspace_read", args.clone());
    let run = longest_run_of(&cut, 'p');
    assert!((3_900..=4_000).contains(&run), "{args}: {run}");
    assert!(everything(&cut).contains('…'), "{cut}");

    let whole = talk.call("workspace_read", json!({ "task": task, "notes": 0 }));
    assert!(longest_run_of(&whole, 'p') >= 5_000);
}

fn sidecar(served: &Served) -> std::path::PathBuf {
    let dir = served.home.path().join("data").join("state-left");
    std::fs::read_dir(&dir)
        .unwrap()
        .next()
        .expect("a state was left aside")
        .unwrap()
        .path()
}

fn two_writers(served: &Served) -> (Connection, Connection, String) {
    let mut first = served.session();
    let said = first.call(
        "task_create",
        json!({ "for": "agent", "title": "Two writers", "list": "Work", "steps": ["a", "b"] }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    first.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Zero." }),
    );
    first.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "One." }),
    );
    let side = sidecar(served);
    let kept = std::fs::read_to_string(&side).unwrap();
    let signature = kept
        .lines()
        .find(|line| line.contains("assistant"))
        .unwrap();
    std::fs::write(
        &side,
        format!(
            "
{signature}
"
        ),
    )
    .unwrap();
    let mut second = served.session();
    second.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "a" }),
    );
    second.call("workspace_read", json!({ "task": task }));
    second.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "a" }),
    );
    second.call("workspace_read", json!({ "task": task }));
    (first, second, task)
}

#[test]
fn a_state_another_session_wrote_and_this_one_has_not_carried_is_refused_without_naming_the_person()
{
    let served = Served::new();
    let (_first, mut second, task) = two_writers(&served);

    let refused = second.refused(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Two." }),
    );

    assert!(
        refused.contains("holds lines the person or another session wrote"),
        "{refused}"
    );
    assert!(
        refused.contains("Read it again with `workspace_read` first"),
        "{refused}"
    );
    assert!(!refused.contains("likely the person's"), "{refused}");
    assert!(
        !refused.contains("another session wrote the state"),
        "{refused}"
    );
}

#[test]
fn a_line_the_person_added_to_the_state_is_refused_with_the_same_words() {
    let served = Served::new();
    let mut talk = served.session();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Mine too", "list": "Work", "steps": ["a"] }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "One." }),
    );
    let file = served.page_name(&task);
    let page = served.page(&task).replace(
        "One.
",
        "One.
Person's own line.
",
    );
    served
        .person()
        .rewrites_its_page(person::task(&task), &file, &page);

    let refused = talk.refused(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Two." }),
    );

    assert!(
        refused.contains("holds lines the person or another session wrote"),
        "{refused}"
    );
    assert!(
        refused.contains("Read it again with `workspace_read` first"),
        "{refused}"
    );
    assert!(!refused.contains("likely the person's"), "{refused}");
    assert!(refused.contains("Person's own line."), "{refused}");
}

#[test]
fn a_second_session_that_has_not_read_the_task_is_refused_a_tick_and_a_done_until_it_reads() {
    let served = Served::new();
    let mut first = served.session();
    let said = first.call(
        "task_create",
        json!({ "for": "agent", "title": "Led", "list": "Work", "steps": ["a", "b"] }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    first.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "One." }),
    );

    let mut second = served.session();
    let ticked = second.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "a" }),
    );
    let done = second.refused(
        "task_resolve",
        json!({ "task": task, "outcome": "done", "body": "All fine." }),
    );
    assert!(
        ticked.contains("another session on this computer leads"),
        "{ticked}"
    );
    assert!(
        done.contains("another session on this computer leads"),
        "{done}"
    );

    second.call("workspace_read", json!({ "task": task }));
    let ticked = second.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "a" }),
    );
    assert_eq!(shown(&ticked)["ticked"], 1, "{ticked}");
}

#[test]
fn taking_the_box_off_a_step_with_notes_puts_it_back_and_one_without_notes_goes() {
    let served = Served::new();
    let mut talk = served.session();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Boxes", "list": "Work", "steps": ["kept one", "plain one"] }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Started." }),
    );
    talk.call(
        "task_note",
        json!({ "task": task, "action": "add", "body": "Matters.", "step": "kept one" }),
    );
    let file = served.page_name(&task);

    let kept = talk.call(
        "doc_edit",
        json!({ "doc": file, "mode": "patch", "old": "- [ ] kept one\n", "content": "" }),
    );
    assert!(
        everything(&kept).contains("was put back on the page"),
        "{kept}"
    );
    assert!(
        served.page(&task).contains("- [ ] kept one"),
        "{}",
        served.page(&task)
    );

    talk.call(
        "doc_edit",
        json!({ "doc": file, "mode": "patch", "old": "- [ ] plain one\n", "content": "" }),
    );
    let steps: Vec<String> = served.person().state().tasks[&person::task(&task)]
        .steps
        .iter()
        .map(|one| one.text.clone())
        .collect();
    assert_eq!(steps, vec!["kept one".to_string()]);
}

#[test]
fn ticking_the_last_step_of_a_mother_with_an_open_part_says_the_part_is_up_next() {
    let served = Served::new();
    let mut talk = served.session();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Mother", "list": "Work", "steps": ["only"],
            "parts": [{ "title": "The open part" }] }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();

    let ticked = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "only" }),
    );

    assert_eq!(shown(&ticked)["up_next"], "The open part", "{ticked}");
}

fn said_text(said: &Value) -> String {
    said["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn ticking_a_step_of_a_mother_whose_part_is_marked_important_names_the_step_of_the_part_up_next() {
    let served = Served::new();
    let mut talk = served.session();
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Mother", "list": "Work", "steps": ["first", "second"],
            "parts": [{ "title": "The open part", "steps": ["one of part", "two of part"] }] }),
    );
    let task = shown(&made)["id"].as_str().unwrap().to_string();
    let part = served.person().id_of("The open part").to_string();
    talk.call(
        "task_edit_steps",
        json!({ "action": "important", "task": part, "steps": ["two of part"] }),
    );

    let ticked = talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "first" }),
    );

    assert!(
        said_text(&ticked).contains(
            "1 still unticked; up next: the part \"The open part\", its step \"two of part\"."
        ),
        "{ticked}"
    );
}

#[test]
fn the_versions_of_a_doc_written_once_mention_restore_whenever_restore_works() {
    let served = Served::new();
    served.person().makes_folder("Notes", None, None);
    let mut talk = served.session();
    let made = talk.call(
        "doc_create",
        json!({ "body": "Restorable\n\nFirst words.", "folder": "Notes" }),
    );
    let doc = shown(&made)["id"]
        .as_str()
        .or(shown(&made)["doc"].as_str())
        .unwrap_or_else(|| panic!("{made}"))
        .to_string();
    talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "append", "content": "Second words." }),
    );

    let versions = talk.call("workspace_read", json!({ "doc": doc, "view": "versions" }));
    let restored = talk.answer("doc_edit", json!({ "doc": doc, "mode": "restore" }));

    if restored["isError"] != true {
        assert!(everything(&versions).contains("restore"), "{versions}");
        assert!(
            !everything(&versions).contains("Nothing of what"),
            "{versions}"
        );
    }
}
