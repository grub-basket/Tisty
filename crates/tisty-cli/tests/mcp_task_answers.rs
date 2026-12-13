use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

#[allow(dead_code)]
const A_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
];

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
            into,
            from,
            next: 0,
        }
    }
}

struct Connection {
    child: Child,
    into: ChildStdin,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn call(&mut self, name: &str, args: Value) -> Value {
        self.next += 1;
        let asked = json!({
            "jsonrpc": "2.0", "id": self.next, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        });
        writeln!(self.into, "{asked}").unwrap();
        self.into.flush().unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        let said: Value = serde_json::from_str(&line).unwrap();
        assert_ne!(said["result"]["isError"], true, "{name}: {said}");
        said["result"].clone()
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn shown(said: &Value) -> &Value {
    &said["structuredContent"]
}

fn text(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap_or_default()
}

fn day(offset: i64) -> String {
    let today = jiff::ZonedDateTime::now().date();
    today
        .checked_add(jiff::Span::new().days(offset))
        .unwrap()
        .to_string()
}

fn agent_task(talk: &mut Connection, extra: Value) -> Value {
    let mut args = json!({ "for": "agent", "title": "Pay it", "list": "Work" });
    for (k, v) in extra.as_object().unwrap() {
        args[k] = v.clone();
    }
    talk.call("task_create", args)
}

#[test]
fn renaming_a_task_says_the_title_it_had() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = agent_task(&mut talk, json!({}));
    let id = shown(&made)["id"].as_str().unwrap();

    let said = talk.call(
        "task_update",
        json!({ "task": id, "title": "Pay it twice" }),
    );

    assert_eq!(shown(&said)["was"]["title"], json!("Pay it"), "{said}");
}

#[test]
fn describing_a_task_says_the_description_it_replaced_and_its_size() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = agent_task(&mut talk, json!({ "description": "First words." }));
    let id = shown(&made)["id"].as_str().unwrap();

    let said = talk.call(
        "task_update",
        json!({ "task": id, "description": "Second." }),
    );

    assert_eq!(
        shown(&said)["was"]["description"],
        json!("First words."),
        "{said}"
    );
    assert!(
        text(&said).contains(", replacing 12 chars"),
        "{}",
        text(&said)
    );
}

#[test]
fn describing_a_task_that_had_none_says_null() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = agent_task(&mut talk, json!({}));
    let id = shown(&made)["id"].as_str().unwrap();

    let said = talk.call("task_update", json!({ "task": id, "description": "New." }));

    assert!(shown(&said)["was"]["description"].is_null(), "{said}");
    assert!(shown(&said)["was"].get("description").is_some(), "{said}");
    assert!(!text(&said).contains("replacing"), "{}", text(&said));
}

#[test]
fn a_long_description_comes_back_cut_with_its_size() {
    let served = Served::new();
    let mut talk = served.connect();
    let long = "x".repeat(4_500);
    let made = agent_task(&mut talk, json!({ "description": long }));
    let id = shown(&made)["id"].as_str().unwrap();

    let said = talk.call(
        "task_update",
        json!({ "task": id, "description": "Short." }),
    );

    let was = &shown(&said)["was"];
    assert_eq!(
        was["description"].as_str().unwrap().chars().count(),
        4_000,
        "{said}"
    );
    assert_eq!(was["description_chars"], json!(4_500), "{said}");
    assert!(
        text(&said).contains(", replacing 4500 chars"),
        "{}",
        text(&said)
    );
}

#[test]
fn a_description_of_exactly_the_limit_comes_whole() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = agent_task(&mut talk, json!({ "description": "y".repeat(4_000) }));
    let id = shown(&made)["id"].as_str().unwrap();

    let said = talk.call(
        "task_update",
        json!({ "task": id, "description": "Short." }),
    );

    let was = &shown(&said)["was"];
    assert_eq!(
        was["description"].as_str().unwrap().chars().count(),
        4_000,
        "{said}"
    );
    assert!(was.get("description_chars").is_none(), "{said}");
}

#[test]
fn renaming_and_describing_in_one_call_keeps_both_was() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = agent_task(&mut talk, json!({ "description": "Old text." }));
    let id = shown(&made)["id"].as_str().unwrap();

    let said = talk.call(
        "task_update",
        json!({ "task": id, "title": "Pay it twice", "description": "New text." }),
    );

    let was = &shown(&said)["was"];
    assert_eq!(was["title"], json!("Pay it"), "{said}");
    assert_eq!(was["description"], json!("Old text."), "{said}");
}

#[test]
fn a_deadline_already_gone_is_kept_and_said_overdue_on_create() {
    let served = Served::new();
    let mut talk = served.connect();
    let past = day(-30);

    let said = agent_task(&mut talk, json!({ "deadline": past }));

    assert_eq!(shown(&said)["overdue"], json!(true), "{said}");
    assert!(
        text(&said).contains(&format!(
            "Its deadline, {past}, has already gone, so it reads as overdue."
        )),
        "{}",
        text(&said)
    );
    let id = shown(&said)["id"].as_str().unwrap();
    let read = talk.call("workspace_read", json!({ "task": id }));
    assert!(read.to_string().contains(&past), "{read}");
}

#[test]
fn a_deadline_of_today_or_later_says_nothing_on_create() {
    let served = Served::new();
    let mut talk = served.connect();
    for due in [day(0), day(30)] {
        let said = agent_task(
            &mut talk,
            json!({ "deadline": due, "title": format!("Pay {due}") }),
        );
        assert!(shown(&said).get("overdue").is_none(), "{said}");
        assert!(!text(&said).contains("overdue"), "{}", text(&said));
    }
}

#[test]
fn a_part_past_its_deadline_is_said_overdue_and_the_others_are_not() {
    let served = Served::new();
    let mut talk = served.connect();
    let (past, future) = (day(-30), day(30));

    let said = agent_task(
        &mut talk,
        json!({ "parts": [
            { "title": "Late part", "deadline": past },
            { "title": "Fine part", "deadline": future },
        ] }),
    );

    let parts = shown(&said)["parts"].as_array().unwrap();
    let late = parts
        .iter()
        .find(|one| one["title"] == "Late part")
        .unwrap();
    let fine = parts
        .iter()
        .find(|one| one["title"] == "Fine part")
        .unwrap();
    assert_eq!(late["overdue"], json!(true), "{said}");
    assert!(fine.get("overdue").is_none(), "{said}");
    assert!(shown(&said).get("overdue").is_none(), "{said}");
    let said_text = text(&said);
    assert!(
        said_text.contains("Past its deadline already, so read as overdue: \"Late part\"."),
        "{said_text}"
    );
    assert!(!said_text.contains("\"Fine part\"."), "{said_text}");
}

#[test]
fn a_batch_line_names_the_task_past_its_deadline() {
    let served = Served::new();
    let mut talk = served.connect();

    let said = talk.call(
        "task_create",
        json!({ "tasks": [
            { "for": "agent", "title": "Late one", "list": "Work", "deadline": day(-3) },
            { "for": "agent", "title": "On time", "list": "Work", "deadline": day(10) },
        ] }),
    );

    let said_text = text(&said);
    assert!(
        said_text.contains("\"Late one\"")
            && said_text.contains(", past its deadline already, so read as overdue"),
        "{said_text}"
    );
    assert_eq!(
        said_text.matches("past its deadline already").count(),
        1,
        "{said_text}"
    );
    let tasks = shown(&said)["tasks"].as_array().unwrap();
    let late = tasks.iter().find(|one| one["title"] == "Late one").unwrap();
    let fine = tasks.iter().find(|one| one["title"] == "On time").unwrap();
    assert_eq!(late["overdue"], json!(true), "{said}");
    assert!(fine.get("overdue").is_none(), "{said}");
}

#[test]
fn moving_a_deadline_into_the_past_says_overdue_and_a_future_one_does_not() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = agent_task(&mut talk, json!({}));
    let id = shown(&made)["id"].as_str().unwrap();
    let past = day(-10);

    let said = talk.call("task_update", json!({ "task": id, "deadline": past }));
    assert_eq!(shown(&said)["overdue"], json!(true), "{said}");
    assert!(
        text(&said).contains(&format!(
            "Its deadline, {past}, has already gone, so it reads as overdue."
        )),
        "{}",
        text(&said)
    );

    let said = talk.call("task_update", json!({ "task": id, "deadline": day(20) }));
    assert!(shown(&said).get("overdue").is_none(), "{said}");
    assert!(!text(&said).contains("overdue"), "{}", text(&said));
}

#[test]
fn moving_only_the_date_of_a_task_with_a_past_deadline_says_nothing() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = agent_task(&mut talk, json!({ "deadline": day(-10) }));
    let id = shown(&made)["id"].as_str().unwrap();

    let said = talk.call("task_update", json!({ "task": id, "date": day(-20) }));

    assert!(shown(&said).get("overdue").is_none(), "{said}");
    assert!(!text(&said).contains("overdue"), "{}", text(&said));
}

#[test]
fn the_text_names_every_tag_with_agent_first() {
    let served = Served::new();
    let mut talk = served.connect();

    let said = agent_task(&mut talk, json!({ "tags": ["release", "agent"] }));
    assert!(
        text(&said).contains("tagged #agent, #release"),
        "{}",
        text(&said)
    );

    let said = agent_task(&mut talk, json!({ "title": "Plain" }));
    assert!(text(&said).contains("tagged #agent."), "{}", text(&said));
}

#[test]
fn a_task_for_the_person_names_its_tags_too() {
    let served = Served::new();
    let mut talk = served.connect();

    let said = talk.call(
        "task_create",
        json!({ "for": "person", "title": "Sign it", "list": "Work", "tags": ["release"] }),
    );

    let said_text = text(&said);
    assert!(
        said_text.contains("for the person, tagged ") && said_text.contains("#release"),
        "{said_text}"
    );
}
