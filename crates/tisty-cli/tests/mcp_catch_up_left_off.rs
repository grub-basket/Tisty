use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::event::{Event, LogAdd, TaskAdd};
use tisty_core::{Config, DeviceId, Op, Paths, Store};
use ulid::Ulid;

mod person;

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

    fn paths(&self) -> Paths {
        Paths::new(
            self.home.path().join("data"),
            self.home.path().join("config"),
        )
    }

    fn agent_writes(&self, client: &str, when: &str, op: Op) {
        let paths = self.paths();
        let agent = Config::load_or_init(&paths).unwrap().agent_id.unwrap();
        let mut store = Store::open(paths.store(), agent.clone())
            .unwrap()
            .signing_with(tisty_core::signing::mine(&paths, &agent));
        let mut one = Event::new(DeviceId(agent.0.clone()), when.parse().unwrap(), op);
        one.via = Some(client.to_string());
        store.append_event(&one).unwrap();
    }

    fn catch_up_as(&self, client: &str) -> Value {
        self.catch_up_with(client, json!({}))
    }

    fn catch_up_with(&self, client: &str, arguments: Value) -> Value {
        let greeting = json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                        "clientInfo": { "name": client, "version": "1" } },
        });
        let asking = json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": "workspace_resume", "arguments": arguments },
        });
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
            writeln!(pipe, "{greeting}").unwrap();
            writeln!(pipe, "{asking}").unwrap();
        }
        let out = child.wait_with_output().unwrap();
        let answers: Vec<Value> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect(line))
            .collect();
        let said = answers[1]["result"].clone();
        assert_ne!(said["isError"], true, "{said}");
        let cursor = said["structuredContent"]["cursor"]
            .as_str()
            .unwrap()
            .to_string();
        serde_json::from_str(&said.to_string().replace(&cursor, "[cursor]")).unwrap()
    }
}

fn adds(id: u128, title: &str) -> Op {
    Op::TaskAdd {
        id: Ulid(id),
        d: TaskAdd::new(title, "a0"),
    }
}

fn notes(id: u128, note: u128) -> Op {
    Op::TaskLog {
        id: Ulid(id),
        d: LogAdd::new(Ulid(note), "a note"),
    }
}

fn two_clients_on_two_tasks() -> Served {
    let served = Served::new();
    served.agent_writes(
        "claude-code",
        "2026-11-11T10:00:00Z",
        adds(1, "Ship the export"),
    );
    served.agent_writes("codex", "2026-11-11T10:30:00Z", adds(2, "Fix the sync lag"));
    served.agent_writes("claude-code", "2026-11-11T11:00:00Z", notes(1, 101));
    served.agent_writes("codex", "2026-11-11T11:30:00Z", notes(2, 102));
    served
}

#[test]
fn catching_up_as_claude_code_picks_up_its_own_task_and_hears_codex_by_name() {
    let served = two_clients_on_two_tasks();

    insta::assert_json_snapshot!(served.catch_up_as("claude-code"));
}

#[test]
fn catching_up_as_codex_picks_up_its_own_task_and_hears_nothing_new_from_claude_code() {
    let served = two_clients_on_two_tasks();

    insta::assert_json_snapshot!(served.catch_up_as("codex"));
}

#[test]
fn a_client_that_worked_on_several_tasks_hears_the_newest_and_the_others_by_name() {
    let served = Served::new();
    served.agent_writes(
        "claude-code",
        "2026-11-11T10:00:00Z",
        adds(1, "Ship the export"),
    );
    served.agent_writes(
        "claude-code",
        "2026-11-11T10:10:00Z",
        adds(2, "Fix the sync lag"),
    );
    served.agent_writes(
        "claude-code",
        "2026-11-11T10:20:00Z",
        adds(3, "Trim the logs"),
    );
    served.agent_writes("claude-code", "2026-11-11T11:00:00Z", notes(1, 101));
    served.agent_writes("claude-code", "2026-11-11T12:00:00Z", notes(2, 102));
    served.agent_writes("claude-code", "2026-11-11T11:30:00Z", notes(3, 103));

    let said = served.catch_up_as("claude-code");
    let kept = &said["structuredContent"];
    let text = said["content"][0]["text"].as_str().unwrap();

    assert_eq!(kept["last"]["title"], "Fix the sync lag", "{kept}");
    let others: Vec<&Value> = kept["others"]
        .as_array()
        .expect("the others")
        .iter()
        .collect();
    assert_eq!(
        others
            .iter()
            .map(|one| one["title"].clone())
            .collect::<Vec<_>>(),
        vec![json!("Trim the logs"), json!("Ship the export")],
        "newest first, without the last: {kept}"
    );
    assert!(
        others
            .iter()
            .all(|one| one["id"].is_string() && one["at"].is_string()),
        "{kept}"
    );
    assert!(
        text.contains("Other open task(s) an agent worked on here:"),
        "{text}"
    );
    assert!(
        text.contains("Trim the logs") && text.contains("Ship the export"),
        "{text}"
    );
    assert!(
        text.contains("If the person named a task, `workspace_read` it by its title."),
        "{text}"
    );
}

#[test]
fn asking_with_since_names_every_client_on_its_line_this_one_too_as_another_session() {
    let served = two_clients_on_two_tasks();

    let back = served.catch_up_with("claude-code", json!({ "since": "2026-11-11T09:00:00Z" }));
    let said = back["content"][0]["text"].as_str().unwrap();
    let lines: Vec<&str> = said.lines().filter(|one| one.starts_with("- ")).collect();

    assert_eq!(lines.len(), 2, "{said}");
    assert!(lines[0].contains("\"Ship the export\""), "{said}");
    assert!(
        lines[0].ends_with("by Claude Code (another session)"),
        "{said}"
    );
    assert!(lines[1].contains("\"Fix the sync lag\""), "{said}");
    assert!(lines[1].ends_with("by Codex"), "{said}");
    assert!(said.contains("moved since then, yours included"), "{said}");
    assert!(
        !said.contains("moved since then, by"),
        "the lines name who moved each, so the head names nobody: {said}"
    );
}
