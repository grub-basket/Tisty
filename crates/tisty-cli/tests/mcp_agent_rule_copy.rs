use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

const CODEX: &str =
    "---\nagent: codex/rule/AGENTS.md\ntitle: codex · AGENTS.md\n---\n# Codex\nTests first.\n";
const PASTED: &str = "Answer in Spanish.\n\nNever delete without asking.";

struct Served {
    home: TempDir,
    rule: String,
}

impl Served {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let person = person::Person::at(home.path());
        person.begins("algo mio");
        person.lets_the_agent_in();
        let (root, _) = person.keeps_agents();
        let codex = person.makes_folder("Codex", Some(root), None);
        let rule = person.writes_doc_in(CODEX, codex);
        Self { home, rule }
    }

    fn asked(&self, method: &str, params: Value) -> Value {
        let root = self.home.path();
        let asked =
            json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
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

    fn call(&self, name: &str, args: Value) -> Value {
        self.asked("tools/call", json!({ "name": name, "arguments": args }))
    }

    fn body(&self) -> String {
        std::fs::read_to_string(
            self.home
                .path()
                .join("data")
                .join("docs")
                .join(format!("{}.md", self.rule)),
        )
        .unwrap()
    }

    fn proposal(&self) -> Option<String> {
        let state = person::Person::at(self.home.path()).state();
        let kept = state.docs.values().find(|one| one.file == self.rule)?;
        state.proposals.get(&kept.id).map(|one| one.body.clone())
    }
}

#[test]
fn no_tool_of_the_mcp_copies_or_adds_a_rule_to_the_rule_of_an_agent() {
    let served = Served::new();
    let listed = served.asked("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert!(!tools.is_empty());
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        let schema = tool["inputSchema"]["properties"].as_object().unwrap();
        assert!(!name.contains("copy") && !name.contains("rule"), "{name}");
        for key in schema.keys() {
            // `doc_create` takes `agent` to propose something new, never to copy into a rule.
            let drafts = name == "doc_create" && key == "agent";
            assert!(
                drafts || !["copy", "copy_to", "to_agent", "agent", "into"].contains(&key.as_str()),
                "{name} takes `{key}`"
            );
        }
        if name == "doc_create" {
            let drafted = schema["agent"]["properties"].as_object().unwrap();
            for key in drafted.keys() {
                assert!(
                    !["copy", "copy_to", "to_agent", "into", "file", "doc"].contains(&key.as_str()),
                    "doc_create's agent takes `{key}`"
                );
            }
        }
    }
    let drafted = served.call(
        "doc_create",
        json!({ "body": PASTED, "agent": { "kind": "rule", "name": "style", "for": "here", "assistant": "codex" } }),
    );
    assert!(
        drafted.get("error").is_some() || drafted["result"]["isError"] == true,
        "{drafted}"
    );
    let said = served.call(
        "agent_rule_copy",
        json!({ "file": served.rule, "to": "codex" }),
    );
    assert!(
        said.get("error").is_some() || said["result"]["isError"] == true,
        "{said}"
    );
    assert_eq!(served.body(), CODEX);
    assert!(served.proposal().is_none());
}

#[test]
fn pasted_rule_text_sent_to_the_rule_of_codex_waits_as_a_proposal_and_the_approved_body_stays() {
    let probe = Served::new();
    let print = tisty_core::docs::print_of_text(&probe.body());
    let rule = probe.rule.clone();
    let cases = |rule: &str| -> Vec<Value> {
        vec![
            json!({ "doc": rule, "mode": "append", "content": PASTED }),
            json!({ "doc": rule, "mode": "patch", "old": "Tests first.", "content": format!("Tests first.

{PASTED}") }),
            json!({ "doc": rule, "mode": "rewrite", "print": print, "content": format!("{CODEX}
{PASTED}
") }),
        ]
    };
    for args in cases(&rule) {
        let served = Served::new();
        let args = match args["doc"] == json!(rule) {
            true => {
                let mut one = args.clone();
                one["doc"] = json!(served.rule);
                one
            }
            false => args,
        };
        let said = served.call("doc_edit", args.clone());
        assert_ne!(said["result"]["isError"], true, "{args}: {said}");
        assert_eq!(
            said["result"]["structuredContent"]["proposed"], true,
            "{said}"
        );
        assert_eq!(served.body(), CODEX, "{args} wrote the rule of Codex");
        let proposal = served.proposal().unwrap();
        assert!(
            proposal.contains("Never delete without asking."),
            "{proposal}"
        );
    }
}

#[test]
fn pasted_rule_text_placed_under_a_heading_of_the_rule_of_codex_is_refused_and_changes_nothing() {
    let served = Served::new();
    let said = served.call(
        "doc_edit",
        json!({ "doc": served.rule, "mode": "append", "content": PASTED, "under": "# Codex" }),
    );
    assert_eq!(said["result"]["isError"], true, "{said}");
    let text = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("only the person changes"), "{text}");
    assert_eq!(served.body(), CODEX);
    assert!(served.proposal().is_none());
}

#[test]
fn a_pasted_rule_with_its_own_agent_line_leaves_the_approved_text_as_it_is() {
    let served = Served::new();
    let said = served.call(
        "doc_edit",
        json!({ "doc": served.rule, "mode": "append", "content": "---
agent: global/rule/style.md
---
Be brief." }),
    );
    assert_eq!(served.body(), CODEX);
    let waiting = served.proposal();
    assert!(
        said["result"]["isError"] == true || waiting.is_some_and(|body| body.starts_with(CODEX)),
        "{said}"
    );
}
