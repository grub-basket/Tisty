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
        let mut tisty = Command::new(env!("CARGO_BIN_EXE_tisty"));
        tisty.arg("mcp").env_remove("LC_ALL");
        self.connected(tisty)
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

fn states(talk: &mut Connection, task: &str, state: &str) -> Value {
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": state }),
    )
}

fn refused_state(talk: &mut Connection, task: &str, state: &str) -> String {
    talk.refused(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": state }),
    )
}

#[test]
fn a_second_connection_cannot_write_the_state_of_a_task_another_one_leads_until_it_reads_it() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mut second = served.session();
    second.call("workspace_read", json!({ "task": task }));
    let refused = refused_state(&mut second, &task, "Second wrote this.");
    assert!(
        refused.contains("another session on this computer leads"),
        "{refused}"
    );
    assert!(served.page(&task).contains("First wrote this."));
    assert!(!served.page(&task).contains("Second wrote this."));

    let refused = second.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign" }),
    );
    assert!(
        refused.contains("another session on this computer leads"),
        "{refused}"
    );

    second.call("workspace_read", json!({ "task": task }));
    let ticked = second.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign" }),
    );
    assert_eq!(shown(&ticked)["ticked"], 1, "{ticked}");
    states(&mut second, &task, "Second wrote this.");
    assert!(served.page(&task).contains("Second wrote this."));

    let refused = refused_state(&mut first, &task, "First again.");
    assert!(
        refused.contains("another session on this computer leads"),
        "{refused}"
    );
    assert!(served.page(&task).contains("Second wrote this."));
}

#[test]
fn a_connection_may_write_the_state_once_the_lead_connection_has_closed() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    drop(first);

    let mut third = served.session();
    states(&mut third, &task, "Third wrote this.");

    assert!(served.page(&task).contains("Third wrote this."));
}

#[test]
fn two_connections_started_by_the_same_process_are_one_session() {
    let served = Served::new();
    let mut first = served.connect();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mut second = served.connect();
    states(&mut second, &task, "Second wrote this.");

    assert!(served.page(&task).contains("Second wrote this."));
}

#[test]
fn rewriting_the_state_on_the_page_of_a_task_another_session_leads_is_put_back() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mut second = served.session();
    let refused = second.refused(
        "doc_edit",
        json!({ "doc": served.page_name(&task), "mode": "patch",
            "old": "First wrote this.", "content": "Second wrote this." }),
    );

    assert!(
        refused.contains("another session on this computer leads"),
        "{refused}"
    );
    assert!(served.page(&task).contains("First wrote this."));
    assert!(!served.page(&task).contains("Second wrote this."));
}

fn told(said: &Value) -> String {
    said["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

const LED_BY_ANOTHER: &str = "was led by another session on this computer";

fn ticks(talk: &mut Connection, task: &str, step: &str) -> Value {
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": step }),
    )
}

#[test]
fn a_tick_after_the_lead_closed_goes_through_and_says_so_once() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    drop(first);

    let mut third = served.session();
    let ticked = ticks(&mut third, &task, "Sign");
    assert!(told(&ticked).contains(LED_BY_ANOTHER), "{ticked}");
    assert!(told(&ticked).contains("has since closed"), "{ticked}");
    assert!(shown(&ticked)["lead_taken"].is_string(), "{ticked}");

    let again = ticks(&mut third, &task, "Upload");
    assert!(!told(&again).contains(LED_BY_ANOTHER), "{again}");
    assert!(shown(&again).get("lead_taken").is_none(), "{again}");
}

#[test]
fn a_tick_after_stopping_once_and_reading_goes_through_and_says_so() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mut second = served.session();
    refused_state(&mut second, &task, "Second wrote this.");
    second.call("workspace_read", json!({ "task": task }));
    let ticked = ticks(&mut second, &task, "Sign");
    assert!(told(&ticked).contains(LED_BY_ANOTHER), "{ticked}");
    assert!(told(&ticked).contains("is still open"), "{ticked}");
    let again = ticks(&mut second, &task, "Upload");
    assert!(!told(&again).contains(LED_BY_ANOTHER), "{again}");
}

#[test]
fn a_tick_with_state_asks_the_lead_twice_but_says_it_once() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    drop(first);

    let mut third = served.session();
    let ticked = third.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign", "state": "Third wrote this." }),
    );
    assert_eq!(told(&ticked).matches(LED_BY_ANOTHER).count(), 1, "{ticked}");
    assert!(served.page(&task).contains("Third wrote this."));
}

#[test]
fn a_refused_call_does_not_use_up_the_saying_of_a_taken_lead() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    drop(first);

    let mut third = served.session();
    third.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "No such step at all" }),
    );
    let ticked = ticks(&mut third, &task, "Sign");
    assert!(told(&ticked).contains(LED_BY_ANOTHER), "{ticked}");
}

#[test]
fn taking_the_lead_from_a_session_still_open_says_so_and_is_noted() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mut second = served.session();
    let took = second.call("task_update", json!({ "task": task, "lead": true }));
    assert!(
        told(&took).contains("this session leads it now, taken from another session"),
        "{took}"
    );
    assert!(told(&took).contains("is still open"), "{took}");
    let journal: Vec<String> = served.person().state().tasks[&person::task(&task)]
        .log
        .iter()
        .map(|one| one.body.clone())
        .collect();
    assert!(
        journal
            .iter()
            .any(|one| one == "This session took the lead from another session still open."),
        "{journal:?}"
    );
}

#[test]
fn leading_a_task_the_person_owns_is_refused_and_writes_nothing_but_letting_go_passes() {
    let served = Served::new();
    let mut talk = served.session();
    let task = served.person().id_of("algo mio").to_string();
    let ops = served.person().ops().len();

    let refused = talk.refused(
        "task_update",
        json!({ "task": task, "date": "2031-03-04", "lead": true }),
    );
    assert!(refused.contains("is the person's"), "{refused}");
    assert_eq!(served.person().ops().len(), ops);
    assert!(
        served.person().state().tasks[&person::task(&task)]
            .date
            .is_none()
    );

    let left = talk.answer("task_update", json!({ "task": task, "lead": false }));
    assert!(!told(&left).contains("is the person's"), "{left}");
}

#[test]
fn the_task_index_says_who_leads_it() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mine = first.call("workspace_read", json!({ "task": task }));
    assert_eq!(shown(&mine)["lead"], "this session", "{mine}");
    assert!(told(&mine).contains("Led by this session."), "{mine}");

    let mut second = served.session();
    let theirs = second.call("workspace_read", json!({ "task": task }));
    let lead = shown(&theirs)["lead"].as_str().unwrap_or_default();
    assert!(
        lead.starts_with("another session on this computer"),
        "{theirs}"
    );
    assert!(told(&theirs).contains("Led by another session"), "{theirs}");
}

// Rewrites when the lead last wrote its state, as if it had been that many minutes ago.
fn aged(served: &Served, task: &str, minutes: i64) {
    let file = served.home.path().join("cache").join("leads").join(task);
    let said = std::fs::read_to_string(&file).unwrap();
    let mut words: Vec<String> = said.split_whitespace().map(str::to_string).collect();
    let back = jiff::SignedDuration::from_secs(minutes * 60);
    let at = jiff::Timestamp::now().checked_sub(back).unwrap();
    words[1] = at.as_nanosecond().to_string();
    std::fs::write(&file, words.join(" ")).unwrap();
}

#[test]
fn a_lead_that_wrote_two_hours_ago_with_its_session_open_is_not_named_and_its_state_is_taken() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    aged(&served, &task, 120);

    let mut second = served.session();
    let index = second.call("workspace_read", json!({ "task": task }));
    assert!(
        shown(&index).get("lead").is_none_or(Value::is_null),
        "{index}"
    );
    assert!(!told(&index).contains("Led by"), "{index}");

    let written = states(&mut second, &task, "Second wrote this.");
    assert!(told(&written).contains(LED_BY_ANOTHER), "{written}");
    assert!(told(&written).contains("2 hours ago"), "{written}");
    assert!(shown(&written)["lead_taken"].is_string(), "{written}");
    assert!(served.page(&task).contains("Second wrote this."));
}

#[test]
fn a_lead_from_five_minutes_ago_with_its_session_open_refuses_once_and_names_task_update() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    aged(&served, &task, 5);

    let mut second = served.session();
    let index = second.call("workspace_read", json!({ "task": task }));
    assert!(told(&index).contains("Leave notes with `step`"), "{index}");
    assert!(
        told(&index).contains("`task_update` (`lead: true`)"),
        "{index}"
    );
    assert!(
        shown(&index)["lead"]
            .as_str()
            .unwrap_or_default()
            .starts_with("another session on this computer"),
        "{index}"
    );

    let refused = refused_state(&mut second, &task, "Second wrote this.");
    assert!(refused.contains("task_update"), "{refused}");
    assert!(refused.contains("lead: true"), "{refused}");
    assert!(!served.page(&task).contains("Second wrote this."));
}

#[test]
fn letting_go_without_leading_names_the_fresh_leader_or_says_no_session_leads_it() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    aged(&served, &task, 5);

    let mut second = served.session();
    let fresh = second.call("task_update", json!({ "task": task, "lead": false }));
    assert!(
        told(&fresh).contains("this session was not leading it; another session on this computer"),
        "{fresh}"
    );
    assert!(told(&fresh).contains(" does"), "{fresh}");

    aged(&served, &task, 120);
    let idle = second.call("task_update", json!({ "task": task, "lead": false }));
    assert!(
        told(&idle).contains("this session was not leading it, and no session leads it now"),
        "{idle}"
    );

    let mut third = served.session();
    let never = proposes(&mut third);
    let none = third.call("task_update", json!({ "task": never, "lead": false }));
    assert!(
        told(&none).contains("this session was not leading it, and no session leads it now"),
        "{none}"
    );
}

#[test]
fn taking_the_lead_over_an_idle_lead_does_not_say_it_was_taken_from_anyone() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    aged(&served, &task, 120);

    let mut second = served.session();
    let took = second.call("task_update", json!({ "task": task, "lead": true }));
    assert!(told(&took).contains("this session leads it now"), "{took}");
    assert!(!told(&took).contains("taken from"), "{took}");
}
