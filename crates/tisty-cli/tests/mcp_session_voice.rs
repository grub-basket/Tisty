use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

const CLIENT: &str = "claude-code";

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        person::Person::at(served.home.path()).lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    /// One `tisty mcp` process, so one session: what it writes it reads back as "you".
    fn session(&self, client: &str, calls: &[(&str, Value)]) -> Vec<Value> {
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
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut pipe = child.stdin.take().unwrap();
            let greeting = json!({
                "jsonrpc": "2.0", "id": 0, "method": "initialize",
                "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                            "clientInfo": { "name": client, "version": "1" } },
            });
            writeln!(pipe, "{greeting}").unwrap();
            for (n, (name, args)) in calls.iter().enumerate() {
                let asking = json!({
                    "jsonrpc": "2.0", "id": n + 1, "method": "tools/call",
                    "params": { "name": name, "arguments": args },
                });
                writeln!(pipe, "{asking}").unwrap();
            }
        }
        let out = child.wait_with_output().unwrap();
        let answers: Vec<Value> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect(line))
            .collect();
        assert_eq!(answers.len(), calls.len() + 1, "{answers:?}");
        answers[1..]
            .iter()
            .map(|one| {
                let said = one["result"].clone();
                assert_ne!(said["isError"], true, "{said}");
                said
            })
            .collect()
    }

    fn call(&self, name: &str, args: Value) -> Value {
        self.session(CLIENT, &[(name, args)]).remove(0)
    }

    /// A look within a minute of the last one is read as a retry and says the same again; this
    /// puts the last one far enough back for the next to be a look of its own.
    fn lets_a_while_pass(&self) {
        let at = self
            .home
            .path()
            .join("config")
            .join("private")
            .join("looked")
            .join(format!("{CLIENT}.json"));
        let mut mark: Value = serde_json::from_slice(&std::fs::read(&at).unwrap()).unwrap();
        mark["at"] = json!("2026-01-01T00:00:00Z");
        std::fs::write(&at, mark.to_string()).unwrap();
    }

    fn resume(&self) -> Value {
        self.call("workspace_resume", json!({}))
    }
}

fn text(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap()
}

fn kept(said: &Value) -> &Value {
    &said["structuredContent"]
}

fn titles(said: &Value) -> Vec<String> {
    kept(said)["tasks"]
        .as_array()
        .map(|all| {
            all.iter()
                .map(|one| one["title"].as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn made(said: &Value) -> String {
    kept(said)["id"].as_str().unwrap().to_string()
}

fn creates(title: &str) -> (&'static str, Value) {
    ("task_create", json!({ "for": "agent", "title": title }))
}

#[test]
fn in_one_session_a_note_reads_unsigned_and_across_two_calls_it_reads_as_another_session() {
    let served = Served::new();
    let id = served.person().captures("renew the passport").to_string();

    let one = served.session(
        CLIENT,
        &[
            (
                "task_note",
                json!({ "action": "add", "task": &id, "body": "the photo is ready" }),
            ),
            ("workspace_read", json!({ "task": &id })),
        ],
    );
    let journal = kept(&one[1])["journal"].as_array().unwrap();
    let last = journal.last().unwrap();
    assert_eq!(last["body"], "the photo is ready", "{journal:?}");
    assert!(
        last["by"].is_null(),
        "what this session wrote is not signed back to it: {last}"
    );
    assert!(
        !text(&one[1]).contains("another session"),
        "{}",
        text(&one[1])
    );

    let later = served.call("workspace_read", json!({ "task": &id }));
    let last = kept(&later)["journal"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(last["by"], "Claude Code (another session)", "{last}");
}

#[test]
fn what_another_session_of_the_same_client_wrote_is_listed() {
    let served = Served::new();
    served.resume();
    let (name, args) = creates("renew the passport");
    served.call(name, args);

    let next = served.resume();

    assert_eq!(titles(&next), vec!["renew the passport"], "{next}");
    assert!(
        text(&next).contains("by Claude Code (another session)"),
        "{}",
        text(&next)
    );
}

#[test]
fn what_a_session_wrote_itself_is_left_out_of_what_moved() {
    let served = Served::new();
    served.resume();

    let own = served.session(
        CLIENT,
        &[
            creates("cambiar el porton"),
            ("workspace_resume", json!({})),
        ],
    );

    assert!(
        kept(&own[1])["tasks"].is_null(),
        "this session's own write is left out: {}",
        own[1]
    );
    assert!(
        !text(&own[1]).contains("- task \"cambiar el porton\""),
        "{}",
        text(&own[1])
    );
}

#[test]
fn the_mark_is_kept_per_client_and_a_write_after_the_look_is_heard_by_the_next_session() {
    let served = Served::new();
    served.session(CLIENT, &[creates("first"), ("workspace_resume", json!({}))]);

    let b = served.resume();
    assert!(
        !titles(&b).contains(&"first".to_string()),
        "a write before the other session's look is already heard: {b}"
    );

    served.session(
        CLIENT,
        &[("workspace_resume", json!({})), creates("second")],
    );
    let b = served.resume();
    assert_eq!(titles(&b), vec!["second"], "{b}");
    assert!(
        text(&b).contains("Claude Code (another session)"),
        "{}",
        text(&b)
    );
}

#[test]
fn asking_with_since_says_the_writes_of_this_client_are_included() {
    let served = Served::new();
    let cursor = kept(&served.resume())["cursor"]
        .as_str()
        .unwrap()
        .to_string();
    served.person().captures("cambiar el porton");

    let again = served.call("workspace_resume", json!({ "since": &cursor }));

    assert!(
        text(&again).contains("moved since then, yours included."),
        "{}",
        text(&again)
    );
    assert!(
        text(&again).contains("; last moved "),
        "each line says when it last moved: {}",
        text(&again)
    );
}

const CHORES: [&str; 8] = [
    "chore alpha",
    "chore bravo",
    "chore charlie",
    "chore delta",
    "chore echo",
    "chore foxtrot",
    "chore golf",
    "chore hotel",
];

fn total(said: &Value) -> u64 {
    let head = text(said);
    let after = head.split(" task(s) and ").next().unwrap();
    after
        .rsplit(|one: char| !one.is_ascii_digit())
        .next()
        .unwrap()
        .parse()
        .unwrap_or_else(|_| panic!("{head}"))
}

#[test]
fn a_page_that_was_cut_is_not_heard_again_and_the_next_look_brings_the_rest() {
    let served = Served::new();
    served.resume();
    for one in CHORES {
        served.person().captures(one);
    }

    let first = served.resume();
    let rest_first = titles(&first);
    assert_eq!(rest_first.len(), 5, "{first}");
    assert_eq!(total(&first), 8, "{}", text(&first));
    assert!(
        text(&first).contains("the next `workspace_resume` without `since` brings the rest"),
        "{}",
        text(&first)
    );
    assert!(!text(&first).contains("plus what an earlier page left unread"));

    let second = served.resume();
    let rest = titles(&second);
    assert_eq!(rest.len(), 3, "{second}");
    assert!(
        rest.iter().all(|one| !rest_first.contains(one)),
        "nothing repeats: {rest_first:?} then {rest:?}"
    );
    assert_eq!(total(&second), 3, "its total dropped: {}", text(&second));
    assert!(
        text(&second).contains("plus what an earlier page left unread"),
        "{}",
        text(&second)
    );

    served.lets_a_while_pass();
    let third = served.resume();
    assert!(titles(&third).is_empty(), "{third}");
    assert!(
        !text(&third).contains("plus what an earlier page left unread"),
        "{}",
        text(&third)
    );
}

#[test]
fn what_an_agent_said_done_and_the_person_has_not_closed_is_counted_only_when_there_is_some() {
    let served = Served::new();
    let none = served.resume();
    assert!(kept(&none).get("said_done_waiting").is_none(), "{none}");
    assert!(
        !text(&none).contains("said done or not doing wait for the person"),
        "{}",
        text(&none)
    );

    for title in ["renew the passport", "pay the water bill"] {
        let task = made(&served.call("task_create", creates(title).1));
        served.call(
            "task_resolve",
            json!({ "outcome": "done", "task": task, "body": "it is done" }),
        );
    }
    served.call("task_create", creates("still open").1);

    let two = served.resume();

    assert_eq!(kept(&two)["said_done_waiting"], 2, "{two}");
    assert!(
        text(&two).contains("2 task(s) said done or not doing wait for the person"),
        "{}",
        text(&two)
    );
}

#[test]
fn an_event_stamped_in_the_future_does_not_freeze_the_cursor() {
    use tisty_core::event::{Event, TaskAdd};
    use tisty_core::{Config, DeviceId, Op, Paths, Store};
    let served = Served::new();
    let paths = Paths::new(
        served.home.path().join("data"),
        served.home.path().join("config"),
    );
    let agent = Config::load_or_init(&paths).unwrap().agent_id.unwrap();
    let mut store = Store::open(paths.store(), agent.clone())
        .unwrap()
        .signing_with(tisty_core::signing::mine(&paths, &agent));
    let mut one = Event::new(
        DeviceId(agent.0.clone()),
        "2031-01-01T00:00:00Z".parse().unwrap(),
        Op::TaskAdd {
            id: ulid::Ulid(7),
            d: TaskAdd::new("from the future", "a0"),
        },
    );
    one.via = Some("codex".into());
    store.append_event(&one).unwrap();

    let first = served.resume();
    let cursor = kept(&first)["cursor"].as_str().unwrap().to_string();
    let stamped: jiff::Timestamp = cursor.parse().unwrap();
    assert!(stamped <= jiff::Timestamp::now(), "{cursor}");

    served.person().captures("written after");
    let next = served.call("workspace_resume", json!({ "since": &cursor }));

    assert!(
        titles(&next).contains(&"written after".to_string()),
        "{next}"
    );
}
