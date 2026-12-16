use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

struct Home {
    home: TempDir,
}

impl Home {
    fn new() -> Self {
        let home = Self {
            home: tempfile::tempdir().unwrap(),
        };
        home.person().begins("algo mio");
        home
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn tisty(&self, args: &[&str]) -> Command {
        let root = self.home.path();
        let mut tisty = Command::new(env!("CARGO_BIN_EXE_tisty"));
        tisty
            .args(args)
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("config").join("cache"))
            .env("TZ", "America/Santiago")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .env_remove("DEVIN_PROJECT_DIR")
            .env_remove("CLAUDE_PROJECT_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        tisty
    }

    fn hook(&self, client: &str, moment: &str, heard: &Value) -> Output {
        let mut child = self.tisty(&["hook", client, moment]).spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn hook_in(&self, place: &Place, moment: &str, heard: &Value) -> Output {
        let mut command = self.tisty(&["hook", "claude-code", moment]);
        command
            .env("TMPDIR", &place.temp)
            .env("TMP", &place.temp)
            .env("TEMP", &place.temp);
        let mut child = command.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn connect(&self, client: &str) -> Connection {
        let mut child = self.tisty(&["mcp"]).stderr(Stdio::null()).spawn().unwrap();
        let into = child.stdin.take().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        let mut connection = Connection {
            child,
            into,
            from,
            next: 0,
        };
        connection.ask(
            "initialize",
            json!({ "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": client, "version": "1" } }),
        );
        connection
    }
}

struct Connection {
    child: Child,
    into: ChildStdin,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn ask(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let asked =
            json!({ "jsonrpc": "2.0", "id": self.next, "method": method, "params": params });
        writeln!(self.into, "{asked}").unwrap();
        self.into.flush().unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn call(&mut self, name: &str, args: Value) -> Value {
        let said = self.ask("tools/call", json!({ "name": name, "arguments": args }));
        assert_ne!(said["result"]["isError"], true, "{name}: {said}");
        said["result"]["structuredContent"].clone()
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn context(said: &Output) -> String {
    assert!(said.status.success(), "{said:?}");
    let told: Value = serde_json::from_slice(&said.stdout).unwrap();
    assert_eq!(told["hookSpecificOutput"]["hookEventName"], "SessionStart");
    told["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_string()
}

fn started(home: &Home) -> String {
    context(&home.hook(
        "claude-code",
        "start",
        &json!({ "session_id": "s-start", "source": "startup" }),
    ))
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_session_starts_knowing_the_open_tasks_any_agent_left() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    for title in ["Ship the hooks", "Measure the hooks"] {
        agent.call(
            "task_create",
            json!({ "for": "agent", "title": title, "list": "Personal", "steps": ["one", "two"] }),
        );
    }
    let first = home.person().id_of("Ship the hooks");
    agent.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": first.to_string(), "step": "one" }),
    );
    let mut other = home.connect("codex");
    other.call(
        "task_create",
        json!({ "for": "agent", "title": "Codex's own work", "steps": ["x"] }),
    );

    let said = started(&home);
    let mine: Vec<&str> = said
        .lines()
        .skip_while(|one| !one.starts_with("Open tasks last written by any agent"))
        .skip(1)
        .take_while(|one| one.starts_with("- "))
        .collect();

    assert_eq!(mine.len(), 3, "{said}");
    assert!(mine[0].contains("Codex's own work"), "{said}");
    assert!(mine[0].contains("by Codex on this computer"), "{said}");
    assert!(mine[1].contains("Ship the hooks"), "{said}");
    assert!(
        mine[1].contains("1 of 2 steps ticked, up next \"two\""),
        "{said}"
    );
    assert!(
        mine[1].contains("by Claude Code on this computer"),
        "{said}"
    );
    assert!(mine[2].contains("Measure the hooks"), "{said}");
    assert!(
        mine[2].contains("by Claude Code on this computer"),
        "{said}"
    );
    assert!(said.chars().count() <= 2_000);
}

#[test]
fn a_session_does_not_start_with_the_tasks_filed_for_the_person() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    agent.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the hooks", "list": "Personal", "steps": ["one"] }),
    );
    agent.call(
        "task_create",
        json!({ "for": "person", "title": "Try the hooks by hand", "list": "Personal", "steps": ["open it"] }),
    );

    let said = started(&home);

    assert!(said.contains("Ship the hooks"), "{said}");
    assert!(!said.contains("Try the hooks by hand"), "{said}");
}

#[test]
fn a_person_task_made_by_handing_steps_over_does_not_start_a_session_either() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    agent.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the hooks", "list": "Personal", "steps": ["one", "try it"] }),
    );
    let id = home.person().id_of("Ship the hooks").to_string();
    agent.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": id, "step": "try it", "to_person": true }),
    );

    let said = started(&home);

    assert!(said.contains("Ship the hooks"), "{said}");
    assert!(!said.contains("your part"), "{said}");
}

#[test]
fn the_hook_and_catch_up_say_the_same_of_the_task_left_open() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    agent.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the hooks", "list": "Personal", "steps": ["one", "two"] }),
    );
    let id = home.person().id_of("Ship the hooks").to_string();
    agent.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": id, "step": "one", "state": "Blocked: waiting for the signing key." }),
    );

    let started = started(&home);
    let caught = agent.ask(
        "tools/call",
        json!({ "name": "workspace_resume", "arguments": {} }),
    );
    let last = &caught["result"]["structuredContent"]["last"];
    let said = caught["result"]["content"][0]["text"].as_str().unwrap();

    let progress = "blocked, 1 of 2 steps ticked, up next \"two\"; state: Blocked: waiting for the signing key.";
    assert!(started.contains(progress), "{started}");
    assert!(said.contains(progress), "{said}");
    assert_eq!(last["stage"], "blocked", "{last}");
    assert_eq!(last["steps"], json!([1, 2]), "{last}");
    assert_eq!(
        last["said"], "blocked, 1 of 2 steps ticked, up next \"two\"",
        "a reader of the JSON alone is told in words too: {last}"
    );
    assert_eq!(
        last["state"], "Blocked: waiting for the signing key.",
        "{last}"
    );
}

#[test]
fn what_the_person_moved_since_the_last_catch_up_comes_with_it() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    agent.call("workspace_resume", json!({}));
    std::thread::sleep(std::time::Duration::from_millis(20));
    home.person().captures("Buy the new cable");

    let said = started(&home);

    assert!(said.contains("Since you were last here"), "{said}");
    assert!(said.contains("1 task(s)"), "{said}");
    assert!(!said.contains("Buy the new cable"), "{said}");
}

#[test]
fn a_hidden_task_and_the_diary_never_reach_a_starting_session() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    agent.call(
        "task_create",
        json!({ "for": "agent", "title": "Secret errand", "list": "Personal", "steps": ["one"] }),
    );
    let secret = home.person().id_of("Secret errand");
    agent.call("workspace_resume", json!({}));
    std::thread::sleep(std::time::Duration::from_millis(20));
    home.person().hides(secret);
    let today = jiff::ZonedDateTime::now().date();
    home.person()
        .writes_in_the_diary(today, "Dear diary, nobody reads this");

    let said = started(&home);

    assert!(!said.contains("Secret errand"), "{said}");
    assert!(!said.contains(&secret.to_string()), "{said}");
    assert!(!said.to_lowercase().contains("diary"), "{said}");
    assert!(!said.to_lowercase().contains("diario"), "{said}");
}

#[test]
fn a_closed_door_starts_a_session_with_nothing() {
    let home = Home::new();

    let said = home.hook("claude-code", "start", &json!({ "session_id": "s" }));

    assert!(said.status.success());
    assert!(said.stdout.is_empty(), "{said:?}");
}

#[test]
fn a_turn_that_edited_and_wrote_nothing_is_handed_back_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let session = json!({ "session_id": "s-turn", "tool_name": "Write" });

    let edited = home.hook("claude-code", "tool", &session);
    let stopped = home.hook(
        "claude-code",
        "stop",
        &json!({ "session_id": "s-turn", "stop_hook_active": false }),
    );
    let again = home.hook(
        "claude-code",
        "stop",
        &json!({ "session_id": "s-turn", "stop_hook_active": true }),
    );

    assert!(edited.status.success() && edited.stdout.is_empty());
    let handed: Value = serde_json::from_slice(&stopped.stdout).unwrap();
    assert_eq!(handed["decision"], "block");
    assert!(again.status.success() && again.stdout.is_empty());
}

#[test]
fn anything_unexpected_exits_quietly() {
    let home = Home::new();
    for args in [
        vec!["hook"],
        vec!["hook", "nobody", "stop"],
        vec!["hook", "claude-code"],
        vec!["hook", "claude-code", "stop", "extra"],
    ] {
        let mut child = home.tisty(&args).spawn().unwrap();
        // A hook that gives up on its arguments may leave before reading, closing the pipe first.
        let _ = child.stdin.take().unwrap().write_all(b"not json");
        let said = child.wait_with_output().unwrap();
        assert!(said.status.success(), "{args:?}: {said:?}");
        assert!(said.stdout.is_empty(), "{args:?}: {said:?}");
    }
}

#[test]
fn a_start_heard_twice_in_one_session_speaks_once_and_another_session_still_hears_it() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let heard = json!({ "session_id": "s-twice", "source": "startup" });

    let first = context(&home.hook("claude-code", "start", &heard));
    // A start is kept for its 30 s window, and two runs may straddle a window's edge, but three never straddle two.
    let again: Vec<Output> = (0..2)
        .map(|_| home.hook("claude-code", "start", &heard))
        .collect();
    let other = home.hook(
        "claude-code",
        "start",
        &json!({ "session_id": "s-other", "source": "startup" }),
    );

    assert!(first.starts_with("Tisty holds"), "{first}");
    assert!(again.iter().all(|one| one.status.success()));
    assert!(again.iter().any(|one| one.stdout.is_empty()), "{again:?}");
    assert!(context(&other).starts_with("Tisty holds"));
}

#[test]
fn the_switch_turned_off_in_the_settings_silences_a_start_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let config = home.home.path().join("config").join("config.toml");
    let kept = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, format!("turn_hooks = false\n{kept}")).unwrap();

    let said = home.hook(
        "claude-code",
        "start",
        &json!({ "session_id": "s-off", "source": "startup" }),
    );

    assert!(said.status.success());
    assert!(said.stdout.is_empty(), "{said:?}");
}

fn outside_file() -> String {
    match cfg!(windows) {
        true => r"X:\Nowhere\Person\Docs\notes.md".to_string(),
        false => "/nowhere/person/Docs/notes.md".to_string(),
    }
}

#[test]
fn a_new_text_file_outside_is_denied_once_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let heard = json!({
        "session_id": "s-before",
        "tool_name": "Write",
        "tool_input": { "file_path": outside_file(), "content": "x" },
    });

    let first = home.hook("claude-code", "before", &heard);
    let second = home.hook("claude-code", "before", &heard);

    assert!(first.status.success(), "{first:?}");
    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(denied["hookSpecificOutput"]["permissionDecision"], "deny");
    assert!(
        second.status.success() && second.stdout.is_empty(),
        "{second:?}"
    );
}

#[test]
fn garbage_before_a_call_is_silent_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    for raw in [&b"not json"[..], b"", b"{\"session_id\":\"s\"}"] {
        let mut child = home
            .tisty(&["hook", "claude-code", "before"])
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(raw).unwrap();
        let said = child.wait_with_output().unwrap();
        assert!(said.status.success(), "{raw:?}: {said:?}");
        assert!(said.stdout.is_empty(), "{raw:?}: {said:?}");
    }
}

const PUBLISHED: &str = "You pushed";
const EVERY_STEP: &str = "is ticked, but it is not said done";
const EDITED: &str = "You edited files this turn and wrote nothing in Tisty";

fn said(out: &Output) -> String {
    assert!(out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stopped(home: &Home, client: &str, session: &Value) -> String {
    said(&home.hook(client, "stop", session))
}

fn in_session(session: &str) -> Value {
    json!({ "session_id": session, "stop_hook_active": false })
}

fn a_tick_of(session: &str, task: &str) -> Value {
    json!({ "session_id": session, "tool_name": "mcp__tisty__task_edit_steps",
            "tool_input": { "action": "tick", "task": task, "step": "one" } })
}

fn an_agent_task(home: &Home, agent: &mut Connection, title: &str, steps: &[&str]) -> String {
    agent.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Personal", "steps": steps }),
    );
    home.person().id_of(title).to_string()
}

fn every_step_ticked(agent: &mut Connection, task: &str, steps: &[&str]) {
    agent.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "steps": steps }),
    );
}

fn shell_push(client: &str, session: &str) -> Value {
    match client {
        "cursor" => json!({ "conversation_id": session, "command": "git push origin feat/x" }),
        "copilot" => json!({ "sessionId": session, "toolName": "bash",
                             "toolArgs": json!({ "command": "git push" }).to_string() }),
        "antigravity" => json!({ "conversation_id": session,
                                 "toolCall": { "name": "run_command",
                                               "args": { "CommandLine": "git push" } } }),
        "qwen" => json!({ "session_id": session, "tool_name": "run_shell_command",
                          "tool_input": { "command": "git push" } }),
        "opencode" => json!({ "session_id": session, "tool_name": "bash",
                              "tool_input": { "command": "git push", "description": "push" } }),
        "factory" => json!({ "session_id": session, "tool_name": "Execute",
                             "tool_input": { "command": "git push" } }),
        _ => json!({ "session_id": session, "tool_name": "Bash",
                     "tool_input": { "command": "git push" } }),
    }
}

fn writes_in_tisty(home: &Home, client: &str, session: &str) {
    let task = home.person().id_of("algo mio").to_string();
    let mut heard = stop_of(client, session);
    heard["tool_name"] = json!("mcp__tisty__task_note");
    heard["tool_input"] = json!({ "task": task });
    if client == "copilot" {
        heard["toolName"] = json!("tisty-task_note");
        heard["toolArgs"] = json!(json!({ "task": task }).to_string());
    }
    assert_eq!(said(&home.hook(client, "tool", &heard)), "");
}

fn stop_of(client: &str, session: &str) -> Value {
    match client {
        "cursor" | "antigravity" => json!({ "conversation_id": session }),
        "copilot" => json!({ "sessionId": session }),
        _ => in_session(session),
    }
}

#[test]
fn claude_code_is_asked_what_it_finished_right_after_a_push_and_the_stop_does_not_ask_again() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    writes_in_tisty(&home, "claude-code", "s-push");

    let after = said(&home.hook("claude-code", "shell", &shell_push("claude-code", "s-push")));
    let told: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(told["hookSpecificOutput"]["hookEventName"], "PostToolUse");
    let context = told["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(context.contains(PUBLISHED), "{context}");
    assert!(context.contains("`task_resolve`"), "{context}");

    assert_eq!(stopped(&home, "claude-code", &in_session("s-push")), "");
}

#[test]
fn claude_code_is_asked_after_a_pull_request_is_opened_or_merged_too() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    for (n, (command, expected)) in [
        ("gh pr create --fill", "If a pull request was opened"),
        (
            "gh -R a/b pr merge 3 --squash",
            "You merged the pull request https://github.com/a/b/pull/3",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let session = format!("s-pr-{n}");
        writes_in_tisty(&home, "claude-code", &session);
        let heard = json!({ "session_id": session, "tool_name": "Bash",
                            "tool_input": { "command": command } });
        let after = said(&home.hook("claude-code", "shell", &heard));
        assert!(after.contains(expected), "{command}: {after}");
    }
}

fn a_task_read(session: &str, task: &str) -> Value {
    json!({ "session_id": session, "tool_name": "mcp__tisty__workspace_read",
            "tool_input": { "task": task } })
}

#[test]
fn claude_code_that_only_read_a_task_is_told_to_record_the_pull_request_on_it() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let task = home.person().id_of("algo mio").to_string();
    assert_eq!(
        said(&home.hook("claude-code", "tool", &a_task_read("s-read", &task))),
        ""
    );

    let heard = json!({ "session_id": "s-read", "tool_name": "Bash",
                        "tool_input": { "command": "gh pr create --fill" } });
    let after = said(&home.hook("claude-code", "shell", &heard));
    assert!(after.contains("If a pull request was opened"), "{after}");
    assert!(
        after.contains("the last read from this session is \\\"algo mio\\\""),
        "{after}"
    );
}

#[test]
fn a_task_written_wins_over_one_read_after_it_when_a_pull_request_opens() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let task = home.person().id_of("algo mio").to_string();
    writes_in_tisty(&home, "claude-code", "s-both");
    let other = home.person().captures("otra cosa");
    assert_eq!(
        said(&home.hook(
            "claude-code",
            "tool",
            &a_task_read("s-both", &other.to_string())
        )),
        ""
    );

    let heard = json!({ "session_id": "s-both", "tool_name": "Bash",
                        "tool_input": { "command": "gh pr create --fill" } });
    let after = said(&home.hook("claude-code", "shell", &heard));
    assert!(
        after.contains("the last written from this session is \\\"algo mio\\\""),
        "{task}: {after}"
    );
    assert!(!after.contains("otra cosa"), "{after}");
}

#[test]
fn claude_code_that_never_touched_tisty_hears_nothing_after_a_pull_request_is_opened() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let heard = json!({ "session_id": "s-none", "tool_name": "Bash",
                        "tool_input": { "command": "gh pr create --fill" } });
    assert_eq!(said(&home.hook("claude-code", "shell", &heard)), "");
}

#[test]
fn a_shell_command_that_does_not_publish_says_nothing_and_leaves_the_stop_quiet() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    for command in ["git status", "gh pr view 3", "echo \"git push\"", "ls"] {
        let heard = json!({ "session_id": "s-calm", "tool_name": "Bash",
                            "tool_input": { "command": command } });
        assert_eq!(
            said(&home.hook("claude-code", "shell", &heard)),
            "",
            "{command}"
        );
    }
    assert_eq!(stopped(&home, "claude-code", &in_session("s-calm")), "");
}

#[test]
fn a_push_inside_a_here_document_asks_nothing() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let heard = json!({ "session_id": "s-doc", "tool_name": "Bash",
                        "tool_input": { "command": "cat <<EOF > plan.md\ngit push\nEOF" } });

    assert_eq!(said(&home.hook("claude-code", "shell", &heard)), "");
    assert_eq!(stopped(&home, "claude-code", &in_session("s-doc")), "");
}

#[test]
fn the_other_clients_say_nothing_at_the_shell_and_ask_once_at_the_stop() {
    for client in [
        "codex",
        "cursor",
        "gemini-cli",
        "copilot",
        "antigravity",
        "qwen",
        "factory",
    ] {
        let home = Home::new();
        home.person().lets_the_agent_in();
        let session = format!("s-{client}");
        writes_in_tisty(&home, client, &session);

        let after = said(&home.hook(client, "shell", &shell_push(client, &session)));
        assert_eq!(after, "", "{client} at the shell");

        let first = stopped(&home, client, &stop_of(client, &session));
        assert!(first.contains(PUBLISHED), "{client} at the stop: {first}");
        let second = stopped(&home, client, &stop_of(client, &session));
        assert_eq!(second, "", "{client} asked twice");
    }
}

#[test]
fn the_stop_after_a_push_hands_the_question_back_in_each_clients_shape() {
    let shape = |client: &str| -> Value {
        let home = Home::new();
        home.person().lets_the_agent_in();
        let session = format!("s-{client}");
        writes_in_tisty(&home, client, &session);
        home.hook(client, "shell", &shell_push(client, &session));
        serde_json::from_str(&stopped(&home, client, &stop_of(client, &session))).unwrap()
    };
    assert_eq!(shape("codex")["decision"], "block");
    assert_eq!(shape("gemini-cli")["decision"], "block");
    assert_eq!(shape("copilot")["decision"], "block");
    assert_eq!(shape("qwen")["decision"], "block");
    assert_eq!(shape("factory")["decision"], "block");
    assert_eq!(shape("antigravity")["decision"], "continue");
    assert!(
        shape("cursor")["followup_message"]
            .as_str()
            .unwrap()
            .contains(PUBLISHED)
    );
}

#[test]
fn a_second_push_in_the_same_session_is_asked_about_again_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let session = "s-twice";
    writes_in_tisty(&home, "codex", session);
    home.hook("codex", "shell", &shell_push("codex", session));
    assert!(stopped(&home, "codex", &in_session(session)).contains(PUBLISHED));
    assert_eq!(stopped(&home, "codex", &in_session(session)), "");

    home.hook("codex", "shell", &shell_push("codex", session));
    assert!(stopped(&home, "codex", &in_session(session)).contains(PUBLISHED));
}

fn a_checkout(home: &Home) -> String {
    let at = home.home.path().join("checkout");
    std::fs::create_dir_all(&at).unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["checkout", "-q", "-b", "feat/x"],
        vec![
            "remote",
            "add",
            "origin",
            "https://github.com/owner/repo.git",
        ],
        vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "first",
        ],
    ] {
        let out = Command::new("git")
            .arg("-C")
            .arg(&at)
            .args(&args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    }
    at.display().to_string()
}

#[test]
fn a_stop_that_is_already_a_continuation_tells_nothing_and_the_next_stop_tells_what_waited() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    writes_in_tisty(&home, "codex", "s-active");
    home.hook("codex", "shell", &shell_push("codex", "s-active"));

    let active = json!({ "session_id": "s-active", "stop_hook_active": true });
    assert_eq!(stopped(&home, "codex", &active), "");
    assert!(stopped(&home, "codex", &in_session("s-active")).contains(PUBLISHED));
    assert_eq!(stopped(&home, "codex", &in_session("s-active")), "");
}

#[test]
fn a_closed_door_asks_nothing_after_a_push() {
    let home = Home::new();
    for client in ["claude-code", "codex"] {
        assert_eq!(
            said(&home.hook(client, "shell", &shell_push(client, "s-closed"))),
            ""
        );
        assert_eq!(stopped(&home, client, &in_session("s-closed")), "");
    }
}

#[test]
fn turn_hooks_off_asks_nothing_after_a_push_or_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let config = home.home.path().join("config").join("config.toml");
    let kept = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, format!("turn_hooks = false\n{kept}")).unwrap();

    let after = said(&home.hook("claude-code", "shell", &shell_push("claude-code", "s-off2")));
    assert_eq!(after, "");
    assert_eq!(stopped(&home, "claude-code", &in_session("s-off2")), "");
}

#[test]
fn a_task_with_every_step_ticked_or_discarded_is_asked_to_be_said_done_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one", "two"]);
    every_step_ticked(&mut agent, &task, &["one"]);
    agent.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": "two", "why": "Not needed now" }),
    );
    home.hook("claude-code", "tool", &a_tick_of("s-dropped", &task));

    let asked = stopped(&home, "claude-code", &in_session("s-dropped"));
    let told: Value = serde_json::from_str(&asked).unwrap();
    let reason = told["reason"].as_str().unwrap();
    assert!(
        reason.contains("is ticked or discarded, but it is not said done"),
        "{reason}"
    );
}

#[test]
fn a_task_with_every_step_ticked_is_asked_to_be_said_done_once_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one", "two"]);
    every_step_ticked(&mut agent, &task, &["one", "two"]);
    home.hook("claude-code", "tool", &a_tick_of("s-ready", &task));

    let asked = stopped(&home, "claude-code", &in_session("s-ready"));
    let told: Value = serde_json::from_str(&asked).unwrap();
    assert_eq!(told["decision"], "block");
    let reason = told["reason"].as_str().unwrap();
    assert!(reason.contains("Ship the hooks"), "{reason}");
    assert!(reason.contains(EVERY_STEP), "{reason}");
    assert!(reason.contains("`task_resolve`"), "{reason}");
    let more = reason.find("Is more work planned").expect(reason);
    assert!(more < reason.find("`task_resolve`").unwrap(), "{reason}");
    assert!(!reason.contains(" now"), "{reason}");

    assert_eq!(stopped(&home, "claude-code", &in_session("s-ready")), "");
}

#[test]
fn a_task_with_a_step_left_is_not_asked_to_be_said_done() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one", "two"]);
    every_step_ticked(&mut agent, &task, &["one"]);
    home.hook("claude-code", "tool", &a_tick_of("s-left", &task));

    assert_eq!(stopped(&home, "claude-code", &in_session("s-left")), "");
}

#[test]
fn a_task_without_steps_is_not_asked_to_be_said_done() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &[]);
    home.hook("claude-code", "tool", &a_tick_of("s-bare", &task));

    assert_eq!(stopped(&home, "claude-code", &in_session("s-bare")), "");
}

#[test]
fn a_task_already_said_done_is_not_asked_again() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one"]);
    every_step_ticked(&mut agent, &task, &["one"]);
    agent.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "built and proven", "branch": "feat/x" }),
    );
    home.hook("claude-code", "tool", &a_tick_of("s-said", &task));

    assert_eq!(stopped(&home, "claude-code", &in_session("s-said")), "");
}

#[test]
fn a_task_for_the_person_is_never_asked_to_be_said_done() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    agent.call(
        "task_create",
        json!({ "for": "person", "title": "Try it by hand", "list": "Personal",
                "steps": ["one"] }),
    );
    let task = home.person().id_of("Try it by hand");
    home.person().ticks(task, 1);
    home.hook(
        "claude-code",
        "tool",
        &a_tick_of("s-theirs", &task.to_string()),
    );

    assert_eq!(stopped(&home, "claude-code", &in_session("s-theirs")), "");
}

#[test]
fn a_task_the_person_wrote_is_never_asked_to_be_said_done() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let task = home.person().id_of("algo mio");
    home.person().adds_step(task, "one");
    home.person().ticks(task, 1);
    home.hook(
        "claude-code",
        "tool",
        &a_tick_of("s-persons", &task.to_string()),
    );

    assert_eq!(stopped(&home, "claude-code", &in_session("s-persons")), "");
}

#[test]
fn only_a_task_written_through_a_tisty_write_tool_is_asked_about() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one"]);
    every_step_ticked(&mut agent, &task, &["one"]);

    let read = json!({ "session_id": "s-read", "tool_name": "mcp__tisty__workspace_read",
                       "tool_input": { "task": task } });
    home.hook("claude-code", "tool", &read);

    assert_eq!(stopped(&home, "claude-code", &in_session("s-read")), "");
}

#[test]
fn a_continuation_stop_does_not_ask_to_say_done_and_a_later_turn_that_writes_still_does() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one"]);
    every_step_ticked(&mut agent, &task, &["one"]);
    home.hook("claude-code", "tool", &a_tick_of("s-cont", &task));

    let active = json!({ "session_id": "s-cont", "stop_hook_active": true });
    assert_eq!(stopped(&home, "claude-code", &active), "");
    assert_eq!(stopped(&home, "claude-code", &in_session("s-cont")), "");
    home.hook("claude-code", "tool", &a_tick_of("s-cont", &task));
    assert!(stopped(&home, "claude-code", &in_session("s-cont")).contains(EVERY_STEP));
}

#[test]
fn turn_hooks_off_asks_nothing_about_a_task_ready_to_be_said_done() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one"]);
    every_step_ticked(&mut agent, &task, &["one"]);
    let config = home.home.path().join("config").join("config.toml");
    let kept = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, format!("turn_hooks = false\n{kept}")).unwrap();
    home.hook("claude-code", "tool", &a_tick_of("s-off3", &task));

    assert_eq!(stopped(&home, "claude-code", &in_session("s-off3")), "");
}

#[test]
fn a_closed_door_asks_nothing_about_a_task_ready_to_be_said_done() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one"]);
    every_step_ticked(&mut agent, &task, &["one"]);
    home.hook("claude-code", "tool", &a_tick_of("s-door", &task));
    home.person().shuts_the_agent_out();

    assert_eq!(stopped(&home, "claude-code", &in_session("s-door")), "");
}

#[test]
fn the_hand_back_of_a_turn_that_wrote_nothing_wins_over_the_question_to_say_done() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one", "two"]);
    every_step_ticked(&mut agent, &task, &["one"]);
    home.hook("claude-code", "tool", &a_tick_of("s-win", &task));
    assert_eq!(stopped(&home, "claude-code", &in_session("s-win")), "");

    home.person().ticks(task.parse().unwrap(), 2);
    let edit = json!({ "session_id": "s-win", "tool_name": "Write" });
    home.hook("claude-code", "tool", &edit);

    let handed: Value =
        serde_json::from_str(&stopped(&home, "claude-code", &in_session("s-win"))).unwrap();
    assert_eq!(handed["decision"], "block");
    let reason = handed["reason"].as_str().unwrap();
    assert!(reason.contains(EDITED), "{reason}");
    assert!(!reason.contains(EVERY_STEP), "{reason}");
}

#[test]
fn the_question_to_say_done_is_asked_only_in_a_turn_that_wrote_in_tisty() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one", "two"]);
    every_step_ticked(&mut agent, &task, &["one"]);
    home.hook("claude-code", "tool", &a_tick_of("s-turns", &task));
    assert_eq!(stopped(&home, "claude-code", &in_session("s-turns")), "");

    home.person().ticks(task.parse().unwrap(), 2);
    assert_eq!(
        stopped(&home, "claude-code", &in_session("s-turns")),
        "",
        "a turn that wrote nothing in Tisty is not asked"
    );

    home.hook("claude-code", "tool", &a_tick_of("s-turns", &task));
    let asked = stopped(&home, "claude-code", &in_session("s-turns"));
    assert!(asked.contains(EVERY_STEP), "{asked}");
}

#[test]
fn a_task_ticked_complete_by_the_person_in_a_turn_without_a_tisty_write_is_not_asked_about() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    let task = an_agent_task(&home, &mut agent, "Ship the hooks", &["one"]);
    home.hook("claude-code", "tool", &a_tick_of("s-quiet", &task));
    assert_eq!(stopped(&home, "claude-code", &in_session("s-quiet")), "");

    home.person().ticks(task.parse().unwrap(), 1);

    assert_eq!(stopped(&home, "claude-code", &in_session("s-quiet")), "");
}

fn factory_create_outside() -> Value {
    json!({
        "session_id": "s-factory",
        "tool_name": "Create",
        "tool_input": { "file_path": outside_file(), "content": "x" },
    })
}

#[test]
fn factory_is_denied_a_new_text_file_outside_once_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let first = home.hook("factory", "before", &factory_create_outside());
    let second = home.hook("factory", "before", &factory_create_outside());

    assert!(first.status.success(), "{first:?}");
    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(denied["hookSpecificOutput"]["hookEventName"], "PreToolUse");
    assert_eq!(denied["hookSpecificOutput"]["permissionDecision"], "deny");
    assert!(
        second.status.success() && second.stdout.is_empty(),
        "{second:?}"
    );
}

#[test]
fn factory_is_handed_its_turn_back_once_after_an_edit_that_wrote_nothing() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let edit = json!({ "session_id": "s-fedit", "tool_name": "Edit",
                       "tool_input": { "file_path": "a.rs" } });

    let edited = home.hook("factory", "tool", &edit);
    let stopped = home.hook("factory", "stop", &in_session("s-fedit"));
    let again = home.hook(
        "factory",
        "stop",
        &json!({ "session_id": "s-fedit", "stop_hook_active": true }),
    );

    assert!(edited.status.success() && edited.stdout.is_empty());
    let handed: Value = serde_json::from_slice(&stopped.stdout).unwrap();
    assert_eq!(handed["decision"], "block");
    assert!(again.status.success() && again.stdout.is_empty());
}

#[test]
fn opencode_is_told_what_it_finished_right_after_a_push_once_and_the_stop_does_not_ask_again() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut push = shell_push("opencode", "s-oc-push");
    push["cwd"] = json!(a_checkout(&home));
    writes_in_tisty(&home, "opencode", "s-oc-push");

    let after = said(&home.hook("opencode", "shell", &push));
    let told: Value = serde_json::from_str(&after).unwrap();
    assert!(
        told["context"].as_str().unwrap().contains(PUBLISHED),
        "{told}"
    );
    assert_eq!(said(&home.hook("opencode", "shell", &push)), "");

    assert_eq!(stopped(&home, "opencode", &in_session("s-oc-push")), "");
}

fn opencode_write_outside() -> Value {
    json!({
        "session_id": "s-opencode",
        "tool_name": "write",
        "tool_input": { "filePath": outside_file(), "content": "x" },
    })
}

#[test]
fn opencode_is_denied_a_new_text_file_outside_once_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let first = home.hook("opencode", "before", &opencode_write_outside());
    let second = home.hook("opencode", "before", &opencode_write_outside());

    assert!(first.status.success(), "{first:?}");
    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert!(denied["deny"].is_string(), "{denied}");
    assert!(
        second.status.success() && second.stdout.is_empty(),
        "{second:?}"
    );
}

#[test]
fn opencode_is_handed_its_turn_back_once_after_a_write_that_wrote_nothing_in_tisty() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let edit = json!({ "session_id": "s-oedit", "tool_name": "write",
                       "tool_input": { "filePath": "a.rs", "content": "x" } });

    let edited = home.hook("opencode", "tool", &edit);
    let stopped = home.hook("opencode", "stop", &in_session("s-oedit"));
    let again = home.hook(
        "opencode",
        "stop",
        &json!({ "session_id": "s-oedit", "stop_hook_active": true }),
    );

    assert!(edited.status.success() && edited.stdout.is_empty());
    let handed: Value = serde_json::from_slice(&stopped.stdout).unwrap();
    assert!(handed["followup"].is_string(), "{handed}");
    assert!(again.status.success() && again.stdout.is_empty());
}

#[test]
fn opencode_calling_a_tisty_tool_that_writes_lets_its_turn_end() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let edit = json!({ "session_id": "s-owrote", "tool_name": "edit",
                       "tool_input": { "filePath": "a.rs" } });
    let create = json!({ "session_id": "s-owrote", "tool_name": "tisty_task_create",
                         "tool_input": { "title": "x" } });
    home.hook("opencode", "tool", &edit);
    home.hook("opencode", "tool", &create);

    assert_eq!(stopped(&home, "opencode", &in_session("s-owrote")), "");
}

impl Home {
    fn hook_with(&self, client: &str, moment: &str, heard: &Value, claude_dir: bool) -> Output {
        let mut tisty = self.tisty(&["hook", client, moment]);
        tisty.env("DEVIN_PROJECT_DIR", self.home.path());
        match claude_dir {
            true => tisty.env("CLAUDE_PROJECT_DIR", self.home.path()),
            false => tisty.env_remove("CLAUDE_PROJECT_DIR"),
        };
        let mut child = tisty.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn hook_in_devin(&self, client: &str, moment: &str, heard: &Value) -> Output {
        self.hook_with(client, moment, heard, false)
    }
}

fn devin_write_outside(session: &str) -> Value {
    json!({
        "session_id": session,
        "hook_event_name": "PreToolUse",
        "prompt_id": "p1",
        "tool_name": "write",
        "tool_input": { "file_path": outside_file(), "content": "x" },
    })
}

#[test]
fn claude_code_hook_run_inside_devin_denies_in_devins_words_once() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let heard = devin_write_outside("s-devin-in");

    let first = home.hook_in_devin("claude-code", "before", &heard);
    let second = home.hook_in_devin("claude-code", "before", &heard);

    assert!(first.status.success(), "{first:?}");
    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(denied["decision"], "block", "{denied}");
    assert!(denied["reason"].is_string(), "{denied}");
    assert!(denied.get("hookSpecificOutput").is_none(), "{denied}");
    assert!(
        second.status.success() && second.stdout.is_empty(),
        "{second:?}"
    );
}

#[test]
fn claude_code_hook_with_a_transcript_stays_claude_even_with_devins_variable_set() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut heard = devin_write_outside("s-claude-in");
    heard["transcript_path"] = json!("/t/transcript.jsonl");

    let first = home.hook_in_devin("claude-code", "before", &heard);

    assert!(first.status.success(), "{first:?}");
    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(
        denied["hookSpecificOutput"]["permissionDecision"], "deny",
        "{denied}"
    );
    assert!(denied.get("decision").is_none(), "{denied}");
}

#[test]
fn claude_code_hook_without_devins_variable_and_without_a_transcript_stays_claude() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let first = home.hook("claude-code", "before", &devin_write_outside("s-plain"));

    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(denied["hookSpecificOutput"]["permissionDecision"], "deny");
}

#[test]
fn claude_code_hook_with_both_projects_variables_stays_claude() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let out = home.hook_with(
        "claude-code",
        "before",
        &devin_write_outside("s-both"),
        true,
    );

    let denied: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(denied["hookSpecificOutput"]["permissionDecision"], "deny");
}

#[test]
fn devin_is_denied_a_new_text_file_outside_through_its_own_name() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let first = home.hook("devin", "before", &devin_write_outside("s-devin"));

    assert!(first.status.success(), "{first:?}");
    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(denied["decision"], "block", "{denied}");
}

#[test]
fn devin_starts_knowing_the_workspace_and_exits_zero() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let out = home.hook(
        "devin",
        "start",
        &json!({ "session_id": "s-devin-start", "source": "startup" }),
    );

    assert!(out.status.success(), "{out:?}");
    assert!(!context(&out).is_empty());
}

#[test]
fn devin_is_told_what_it_finished_after_an_exec_push_once() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let push = json!({ "session_id": "s-devin-push", "tool_name": "exec",
                       "tool_input": { "command": "git push" }, "cwd": a_checkout(&home) });
    writes_in_tisty(&home, "devin", "s-devin-push");

    let after = said(&home.hook("devin", "shell", &push));
    let told: Value = serde_json::from_str(&after).unwrap();

    assert_eq!(told["hookSpecificOutput"]["hookEventName"], "PostToolUse");
    assert!(
        told["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .contains(PUBLISHED),
        "{told}"
    );
    assert_eq!(said(&home.hook("devin", "shell", &push)), "");
}

#[test]
fn devin_is_handed_its_turn_back_once_and_a_second_stop_for_the_same_event_stays_silent() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let edit = json!({ "session_id": "s-devin-edit", "tool_name": "write",
                       "tool_input": { "file_path": "a.rs", "content": "x" } });

    let edited = home.hook("devin", "tool", &edit);
    let stopped = home.hook("devin", "stop", &in_session("s-devin-edit"));
    let twin = home.hook_in_devin("claude-code", "stop", &in_session("s-devin-edit"));
    let again = home.hook(
        "devin",
        "stop",
        &json!({ "session_id": "s-devin-edit", "stop_hook_active": true }),
    );

    assert!(edited.status.success() && edited.stdout.is_empty());
    let handed: Value = serde_json::from_slice(&stopped.stdout).unwrap();
    assert_eq!(handed["decision"], "block", "{handed}");
    assert!(twin.status.success() && twin.stdout.is_empty(), "{twin:?}");
    assert!(again.status.success() && again.stdout.is_empty());
}

#[test]
fn two_hooks_for_one_start_in_devin_give_one_context() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let start = json!({ "session_id": "s-devin-twice", "source": "startup" });

    let first = home.hook("devin", "start", &start);
    let twin = home.hook_in_devin("claude-code", "start", &start);

    assert!(!context(&first).is_empty());
    assert!(twin.status.success() && twin.stdout.is_empty(), "{twin:?}");
}

fn devin_relative_exec() -> Value {
    json!({
        "session_id": "s-devin-root",
        "hook_event_name": "PreToolUse",
        "prompt_id": "p1",
        "tool_name": "exec",
        "tool_input": { "command": "echo x > notes.md" },
    })
}

impl Home {
    fn hook_rooted(&self, client: &str, moment: &str, heard: &Value, root: Option<&str>) -> Output {
        let mut tisty = self.tisty(&["hook", client, moment]);
        if let Some(root) = root {
            tisty.env("DEVIN_PROJECT_DIR", root);
        }
        let mut child = tisty.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }
}

fn devin_project_folder() -> String {
    let at = std::path::Path::new(&outside_file())
        .parent()
        .unwrap()
        .to_path_buf();
    at.display().to_string()
}

#[test]
fn devin_reads_a_relative_redirect_against_its_project_folder_when_it_names_no_cwd() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let folder = devin_project_folder();

    let rooted = home.hook_rooted("devin", "before", &devin_relative_exec(), Some(&folder));

    assert!(rooted.status.success(), "{rooted:?}");
    let denied: Value = serde_json::from_slice(&rooted.stdout).unwrap();
    assert_eq!(denied["decision"], "block", "{denied}");
}

#[test]
fn devin_without_its_project_folder_says_nothing_about_a_relative_redirect() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let bare = home.hook_rooted("devin", "before", &devin_relative_exec(), None);

    assert!(bare.status.success(), "{bare:?}");
    assert!(bare.stdout.is_empty(), "{bare:?}");
}

struct Place {
    _root: TempDir,
    root: std::path::PathBuf,
    temp: std::path::PathBuf,
}

impl Place {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        let temp = root.join("temp");
        std::fs::create_dir_all(&temp).unwrap();
        Self {
            _root: tmp,
            root,
            temp,
        }
    }

    fn memory(&self) -> String {
        let home = std::env::home_dir().unwrap();
        home.join(".claude")
            .join("projects")
            .join("tisty-test-no-such-project")
            .join("memory")
            .join("MEMORY.md")
            .display()
            .to_string()
    }

    fn scratchpad(&self) -> String {
        let folder = self.temp.join("claude").join("scratchpad");
        std::fs::create_dir_all(&folder).unwrap();
        folder.join("s.py").display().to_string()
    }

    fn loose(&self) -> String {
        let home = std::env::home_dir().unwrap();
        home.join("tisty-test-no-such-folder")
            .join("clean.ps1")
            .display()
            .to_string()
    }

    fn repo(&self) -> String {
        let folder = self.root.join("code").join("repo");
        std::fs::create_dir_all(folder.join(".git")).unwrap();
        folder.join("a.rs").display().to_string()
    }
}

fn edit_of(session: &str, file: &str) -> Value {
    json!({ "session_id": session, "tool_name": "Edit", "tool_input": { "file_path": file } })
}

fn stop_in(home: &Home, place: &Place, session: &str) -> Output {
    let out = home.hook_in(place, "stop", &in_session(session));
    assert!(out.status.success(), "{out:?}");
    out
}

fn ends_quietly(home: &Home, place: &Place, session: &str) -> bool {
    stop_in(home, place, session).stdout.is_empty()
}

fn is_handed_back(home: &Home, place: &Place, session: &str) -> bool {
    let out = stop_in(home, place, session);
    let handed: Value = serde_json::from_slice(&out.stdout).unwrap();
    handed["decision"] == "block" && handed["reason"].as_str().unwrap().contains(EDITED)
}

#[test]
fn an_edit_of_the_agents_own_memory_does_not_hand_the_turn_back() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();

    home.hook_in(&place, "tool", &edit_of("s-mem", &place.memory()));

    assert!(ends_quietly(&home, &place, "s-mem"));
}

#[test]
fn an_edit_of_a_scratchpad_file_in_the_temp_folder_does_not_hand_the_turn_back() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();

    home.hook_in(&place, "tool", &edit_of("s-tmp", &place.scratchpad()));

    assert!(ends_quietly(&home, &place, "s-tmp"));
}

#[test]
fn an_edit_of_a_file_in_a_folder_with_no_project_does_not_hand_the_turn_back() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();

    home.hook_in(&place, "tool", &edit_of("s-loose", &place.loose()));

    assert!(ends_quietly(&home, &place, "s-loose"));
}

#[test]
fn an_edit_inside_a_repo_hands_the_turn_back_once() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();

    home.hook_in(&place, "tool", &edit_of("s-repo", &place.repo()));

    assert!(is_handed_back(&home, &place, "s-repo"));
    assert!(ends_quietly(&home, &place, "s-repo"));
}

#[test]
fn a_memory_edit_beside_a_repo_edit_in_one_turn_hands_the_turn_back() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();

    home.hook_in(&place, "tool", &edit_of("s-both", &place.memory()));
    home.hook_in(&place, "tool", &edit_of("s-both", &place.repo()));

    assert!(is_handed_back(&home, &place, "s-both"));
}

#[test]
fn a_quiet_stop_after_a_memory_edit_does_not_spend_the_hand_back_of_a_later_repo_edit() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();

    home.hook_in(&place, "tool", &edit_of("s-later", &place.memory()));
    assert!(ends_quietly(&home, &place, "s-later"));
    home.hook_in(&place, "tool", &edit_of("s-later", &place.repo()));

    assert!(is_handed_back(&home, &place, "s-later"));
    assert!(ends_quietly(&home, &place, "s-later"));
}

#[test]
fn a_patch_that_touches_only_the_agents_memory_ends_quietly_but_one_in_a_repo_hands_back() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let patch = |file: &str| {
        let text = format!("*** Begin Patch\n*** Update File: {file}\n*** End Patch");
        json!({ "session_id": "s-patch", "tool_name": "apply_patch",
                "tool_input": { "command": text } })
    };

    home.hook_in(&place, "tool", &patch(&place.memory()));
    assert!(ends_quietly(&home, &place, "s-patch"));
    home.hook_in(&place, "tool", &patch(&place.repo()));

    assert!(is_handed_back(&home, &place, "s-patch"));
}

fn hook_at_home(
    home: &Home,
    place: &Place,
    at: &std::path::Path,
    moved_to: Option<&std::path::Path>,
    moment: &str,
    heard: &Value,
) -> Output {
    let mut command = home.tisty(&["hook", "claude-code", moment]);
    command
        .env("USERPROFILE", at)
        .env("HOME", at)
        .env("TMPDIR", &place.temp)
        .env("TMP", &place.temp)
        .env("TEMP", &place.temp);
    for named in [
        "CLAUDE_CONFIG_DIR",
        "CODEX_HOME",
        "COPILOT_HOME",
        "DSH_HOME",
        "DSH_AGENTS_HOME",
        "GEMINI_CLI_HOME",
    ] {
        command.env_remove(named);
    }
    if let Some(folder) = moved_to {
        command.env("CLAUDE_CONFIG_DIR", folder);
    }
    let mut child = command.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(heard.to_string().as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn versioned_dot_folder_turn(moved: bool, session: &str) -> Output {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let fake = place.root.join("home");
    let folder = fake.join(".claude-work");
    if cfg!(windows) {
        std::fs::create_dir_all(fake.join("AppData").join("Roaming")).unwrap();
        std::fs::create_dir_all(fake.join("AppData").join("Local")).unwrap();
    }
    std::fs::create_dir_all(folder.join(".git")).unwrap();
    let file = folder.join("projects").join("p").join("memory");
    std::fs::create_dir_all(&file).unwrap();
    let file = file.join("MEMORY.md").display().to_string();
    let moved_to = moved.then_some(folder.as_path());

    hook_at_home(
        &home,
        &place,
        &fake,
        moved_to,
        "tool",
        &edit_of(session, &file),
    );
    hook_at_home(&home, &place, &fake, moved_to, "stop", &in_session(session))
}

#[test]
fn an_edit_inside_a_versioned_folder_moved_by_claude_config_dir_ends_quietly() {
    let out = versioned_dot_folder_turn(true, "s-moved");

    assert!(out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
}

#[test]
fn the_same_versioned_dot_folder_without_claude_config_dir_hands_the_turn_back() {
    let out = versioned_dot_folder_turn(false, "s-unmoved");

    assert!(out.status.success(), "{out:?}");
    let handed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(handed["decision"], "block", "{handed}");
    assert!(handed["reason"].as_str().unwrap().contains(EDITED));
}

const PICK_UP: &str = "The task last written from this session or this folder:";
const IN_PROJECT: &str = "Also open in this project, from another folder:";
const OTHERS: &str = "Other open tasks, last written by any agent on any computer, newest first:";
const LAST: &str = "Open tasks last written by any agent on any computer, newest first:";

struct Repo {
    _tmp: TempDir,
    main: std::path::PathBuf,
    linked: std::path::PathBuf,
    sub: std::path::PathBuf,
}

fn repo() -> Repo {
    let tmp = tempfile::tempdir().unwrap();
    let main = tmp.path().join("main");
    let admin = main.join(".git").join("worktrees").join("wt");
    std::fs::create_dir_all(&admin).unwrap();
    std::fs::write(admin.join("commondir"), "../..\n").unwrap();
    let linked = tmp.path().join("wt");
    std::fs::create_dir_all(&linked).unwrap();
    std::fs::write(
        linked.join(".git"),
        format!("gitdir: {}\n", admin.display()),
    )
    .unwrap();
    let sub = main.join("src").join("deep");
    std::fs::create_dir_all(&sub).unwrap();
    Repo {
        _tmp: tmp,
        main,
        linked,
        sub,
    }
}

fn made_in(home: &Home, session: &str, cwd: &std::path::Path, id: &str) {
    let text = json!({ "id": id, "title": "x" }).to_string();
    let heard = json!({
        "session_id": session,
        "cwd": cwd.display().to_string(),
        "tool_name": "mcp__tisty__task_create",
        "tool_input": { "for": "agent", "title": "x" },
        "tool_response": [{ "type": "text", "text": text }],
    });
    assert!(home.hook("claude-code", "tool", &heard).status.success());
}

fn begun_in(home: &Home, session: &str, cwd: &std::path::Path) -> String {
    context(&home.hook(
        "claude-code",
        "start",
        &json!({ "session_id": session, "source": "startup", "cwd": cwd.display().to_string() }),
    ))
}

fn under(said: &str, header: &str) -> Vec<String> {
    said.lines()
        .skip_while(|one| !one.contains(header))
        .skip(1)
        .take_while(|one| one.starts_with("- "))
        .map(str::to_string)
        .collect()
}

fn agent_with(home: &Home, titles: &[&str]) -> Connection {
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    for title in titles {
        agent.call(
            "task_create",
            json!({ "for": "agent", "title": title, "list": "Personal", "steps": ["one", "two"] }),
        );
    }
    agent
}

#[test]
fn a_task_created_in_a_worktree_is_named_first_to_a_fresh_session_in_the_same_worktree() {
    let home = Home::new();
    let _agent = agent_with(
        &home,
        &["Ship the hooks", "Measure the hooks", "Third thing"],
    );
    let repo = repo();
    let id = home.person().id_of("Measure the hooks").to_string();
    made_in(&home, "s-a", &repo.main, &id);

    let said = begun_in(&home, "s-fresh", &repo.sub);

    let first = under(&said, PICK_UP);
    assert_eq!(first.len(), 1, "{said}");
    assert!(first[0].contains("Measure the hooks"), "{said}");
    assert!(!said.contains(IN_PROJECT), "{said}");
    let others = under(&said, OTHERS);
    assert!(
        others.iter().all(|one| !one.contains("Measure the hooks")),
        "{said}"
    );
    assert!(said.contains("Ship the hooks"), "{said}");
    assert!(!said.contains(LAST), "{said}");
}

#[test]
fn a_fresh_session_in_another_worktree_of_the_repo_gets_it_under_the_project_tier() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks", "Measure the hooks"]);
    let repo = repo();
    let id = home.person().id_of("Measure the hooks").to_string();
    made_in(&home, "s-a", &repo.main, &id);

    let said = begun_in(&home, "s-other", &repo.linked);

    assert!(!said.contains(PICK_UP), "{said}");
    let project = under(&said, IN_PROJECT);
    assert_eq!(project.len(), 1, "{said}");
    assert!(project[0].contains("Measure the hooks"), "{said}");
    let others = under(&said, OTHERS);
    assert!(
        others.iter().all(|one| !one.contains("Measure the hooks")),
        "{said}"
    );
    assert!(said.contains("Ship the hooks"), "{said}");
}

#[test]
fn the_session_that_wrote_a_task_is_told_it_first_wherever_it_starts_again() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks", "Measure the hooks"]);
    let repo = repo();
    let id = home.person().id_of("Ship the hooks").to_string();
    made_in(&home, "s-a", &repo.main, &id);

    let said = begun_in(&home, "s-a", &repo.linked);

    let first = under(&said, PICK_UP);
    assert_eq!(first.len(), 1, "{said}");
    assert!(first[0].contains("Ship the hooks"), "{said}");
}

#[test]
fn a_write_naming_its_task_in_the_input_is_remembered_for_the_folder_and_project() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks", "Measure the hooks"]);
    let repo = repo();
    let id = home.person().id_of("Measure the hooks").to_string();
    let heard = json!({
        "session_id": "s-a",
        "cwd": repo.main.display().to_string(),
        "tool_name": "mcp__tisty__task_note",
        "tool_input": { "task": id, "body": "x" },
    });
    assert!(home.hook("claude-code", "tool", &heard).status.success());

    let here = begun_in(&home, "s-here", &repo.main);
    let there = begun_in(&home, "s-there", &repo.linked);

    assert!(
        under(&here, PICK_UP)[0].contains("Measure the hooks"),
        "{here}"
    );
    assert!(
        under(&there, IN_PROJECT)[0].contains("Measure the hooks"),
        "{there}"
    );
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_created_without_a_readable_id_names_nothing() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks"]);
    let repo = repo();
    let heard = json!({
        "session_id": "s-a",
        "cwd": repo.main.display().to_string(),
        "tool_name": "mcp__tisty__task_create",
        "tool_response": "created",
    });
    assert!(home.hook("claude-code", "tool", &heard).status.success());

    let said = begun_in(&home, "s-fresh", &repo.main);

    assert!(!said.contains(PICK_UP), "{said}");
    assert!(!said.contains(IN_PROJECT), "{said}");
    assert!(said.contains(LAST), "{said}");
}

#[test]
fn a_closed_task_is_not_named_by_any_tier() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks", "Measure the hooks"]);
    let repo = repo();
    let measure = home.person().id_of("Measure the hooks");
    made_in(&home, "s-a", &repo.main, &measure.to_string());
    home.person().closes(measure);

    let here = begun_in(&home, "s-here", &repo.main);
    let there = begun_in(&home, "s-there", &repo.linked);

    for said in [&here, &there] {
        assert!(!said.contains(PICK_UP), "{said}");
        assert!(!said.contains(IN_PROJECT), "{said}");
        assert!(!said.contains("Measure the hooks"), "{said}");
        assert!(said.contains("Ship the hooks"), "{said}");
    }
}

#[test]
fn a_task_shown_in_the_first_tier_is_not_repeated_in_the_project_tier() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks", "Measure the hooks"]);
    let repo = repo();
    let ship = home.person().id_of("Ship the hooks").to_string();
    let measure = home.person().id_of("Measure the hooks").to_string();
    made_in(&home, "s-a", &repo.main, &measure);
    made_in(&home, "s-b", &repo.linked, &ship);

    let said = begun_in(&home, "s-c", &repo.main);

    assert!(
        under(&said, PICK_UP)[0].contains("Measure the hooks"),
        "{said}"
    );
    assert_eq!(under(&said, IN_PROJECT).len(), 1, "{said}");
    assert!(
        under(&said, IN_PROJECT)[0].contains("Ship the hooks"),
        "{said}"
    );
    assert_eq!(said.matches("Ship the hooks").count(), 1, "{said}");
    assert_eq!(said.matches("Measure the hooks").count(), 1, "{said}");
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_folder_with_no_git_names_no_tier_but_the_agents_own_list() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks"]);
    let plain = tempfile::tempdir().unwrap();

    let said = begun_in(&home, "s-plain", plain.path());

    assert!(!said.contains(PICK_UP), "{said}");
    assert!(!said.contains(IN_PROJECT), "{said}");
    assert!(said.contains(LAST), "{said}");
}

fn the_status_line(said: &str) -> Vec<&str> {
    said.lines()
        .filter(|one| {
            one.contains("moved") || one.to_lowercase().contains("pressing for the person")
        })
        .collect()
}

#[test]
fn what_moved_is_one_line_of_counts_without_naming_what_moved() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    agent.call("workspace_resume", json!({}));
    std::thread::sleep(std::time::Duration::from_millis(20));
    home.person().captures("Buy the new cable");

    let said = started(&home);

    let line = the_status_line(&said);
    assert_eq!(line.len(), 1, "{said}");
    assert!(line[0].starts_with("Since you were last here"), "{said}");
    assert!(
        line[0].contains("task(s)") && line[0].contains("moved"),
        "{said}"
    );
    assert!(line[0].ends_with('.'), "{said}");
    assert!(!line[0].contains("pressing"), "{said}");
    assert!(!said.contains("Buy the new cable"), "{said}");
}

#[test]
fn what_is_pressing_alone_is_one_capitalised_line() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let late = home.person().captures("Pay the old bill");
    home.person().dates(late, "2020-01-01");

    let said = started(&home);

    let line = the_status_line(&said);
    assert_eq!(line.len(), 1, "{said}");
    assert!(line[0].starts_with("Pressing for the person: "), "{said}");
    assert!(line[0].contains("1 late"), "{said}");
    assert!(line[0].ends_with('.'), "{said}");
    assert!(!said.contains("Since you were last here"), "{said}");
}

#[test]
fn what_moved_and_what_is_pressing_share_one_line_joined_by_a_semicolon() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    agent.call("workspace_resume", json!({}));
    std::thread::sleep(std::time::Duration::from_millis(20));
    let late = home.person().captures("Pay the old bill");
    home.person().dates(late, "2020-01-01");

    let said = started(&home);

    let line = the_status_line(&said);
    assert_eq!(line.len(), 1, "{said}");
    assert!(line[0].starts_with("Since you were last here"), "{said}");
    assert!(line[0].contains("; pressing for the person: "), "{said}");
    assert!(line[0].contains("1 late"), "{said}");
    assert!(line[0].ends_with('.'), "{said}");
    assert!(!said.contains("Pay the old bill"), "{said}");
}

#[test]
fn nothing_moved_and_nothing_pressing_leaves_no_status_line() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let said = started(&home);

    assert!(the_status_line(&said).is_empty(), "{said}");
}

struct Handoff {
    _kept: TempDir,
    root: std::path::PathBuf,
    folder: std::path::PathBuf,
}

fn handoff() -> Handoff {
    let kept = tempfile::Builder::new()
        .prefix("tisty-test-handoff-")
        .tempdir_in(std::env::home_dir().unwrap())
        .unwrap();
    let folder = kept.path().join("_handoff").join("relevo");
    std::fs::create_dir_all(&folder).unwrap();
    Handoff {
        root: kept.path().to_path_buf(),
        _kept: kept,
        folder,
    }
}

fn subagent_writes(session: &str, agent: &str, file: &std::path::Path) -> Value {
    json!({
        "session_id": session,
        "agent_id": agent,
        "tool_name": "Write",
        "tool_input": { "file_path": file.display().to_string(), "content": "x" },
    })
}

fn denial(out: &Output) -> String {
    assert!(out.status.success(), "{out:?}");
    let denied: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(denied["hookSpecificOutput"]["permissionDecision"], "deny");
    denied["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap()
        .to_string()
}

fn handed_back(out: &Output) -> String {
    assert!(out.status.success(), "{out:?}");
    let handed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(handed["decision"], "block", "{handed}");
    handed["reason"].as_str().unwrap().to_string()
}

#[test]
fn a_file_a_subagent_wrote_outside_is_named_once_when_the_main_agent_stops() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("nota.md");
    let call = subagent_writes("s-real", "agent-1", &file);

    let first = home.hook_in(&place, "before", &call);
    let second = home.hook_in(&place, "before", &call);
    std::fs::write(&file, "x").unwrap();
    let stop = home.hook_in(&place, "stop", &in_session("s-real"));
    let again = home.hook_in(&place, "stop", &in_session("s-real"));

    let denied = denial(&first);
    assert!(denied.contains("working for another agent"), "{denied}");
    assert!(
        second.status.success() && second.stdout.is_empty(),
        "{second:?}"
    );
    let reason = handed_back(&stop);
    assert!(reason.contains(&file.display().to_string()), "{reason}");
    assert!(reason.contains("doc_create"), "{reason}");
    assert!(reason.contains("link_for_the_person"), "{reason}");
    assert!(!reason.contains("import_doc"), "{reason}");
    assert!(
        again.status.success() && again.stdout.is_empty(),
        "{again:?}"
    );
}

#[test]
fn a_stop_that_already_continued_names_no_file_left_outside() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("nota.md");
    let call = subagent_writes("s-active", "agent-1", &file);
    home.hook_in(&place, "before", &call);
    home.hook_in(&place, "before", &call);
    std::fs::write(&file, "x").unwrap();

    let active = home.hook_in(
        &place,
        "stop",
        &json!({ "session_id": "s-active", "stop_hook_active": true }),
    );
    let later = home.hook_in(&place, "stop", &in_session("s-active"));

    assert!(
        active.status.success() && active.stdout.is_empty(),
        "{active:?}"
    );
    assert!(handed_back(&later).contains(&file.display().to_string()));
}

#[test]
fn a_file_the_agent_never_created_is_not_named_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("never.md");
    let call = subagent_writes("s-never", "agent-1", &file);

    home.hook_in(&place, "before", &call);
    let passed = home.hook_in(&place, "before", &call);
    let stop = home.hook_in(&place, "stop", &in_session("s-never"));

    assert!(passed.stdout.is_empty(), "{passed:?}");
    assert!(stop.status.success() && stop.stdout.is_empty(), "{stop:?}");
}

#[test]
fn four_subagents_writing_into_the_same_folder_are_each_asked_once() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let folder = handoff.folder.clone();

    for agent in ["agent-1", "agent-2", "agent-3", "agent-4"] {
        let call = subagent_writes("s-four", agent, &folder.join(format!("{agent}.md")));
        let asked = denial(&home.hook_in(&place, "before", &call));
        let passed = home.hook_in(&place, "before", &call);
        assert!(asked.contains("working for another agent"), "{agent}");
        assert!(
            passed.status.success() && passed.stdout.is_empty(),
            "{agent}"
        );
    }
}

#[test]
fn the_main_agent_is_asked_in_its_own_words_after_a_subagent_was_asked() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("nota.md");
    let by_helper = subagent_writes("s-both-ways", "agent-1", &file);
    let mut by_main = by_helper.clone();
    by_main.as_object_mut().unwrap().remove("agent_id");

    let helper = denial(&home.hook_in(&place, "before", &by_helper));
    let main = denial(&home.hook_in(&place, "before", &by_main));

    assert!(helper.contains("working for another agent"), "{helper}");
    assert!(!main.contains("working for another agent"), "{main}");
}

#[test]
fn a_client_other_than_claude_code_ignores_the_agent_id() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let heard = json!({
        "session_id": "s-factory-agent",
        "agent_id": "agent-1",
        "tool_name": "Create",
        "tool_input": { "file_path": outside_file(), "content": "x" },
    });

    let first = home.hook("factory", "before", &heard);
    let second = home.hook("factory", "before", &heard);

    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    let reason = denied["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap();
    assert!(!reason.contains("working for another agent"), "{reason}");
    assert!(
        second.status.success() && second.stdout.is_empty(),
        "{second:?}"
    );
}

fn imports(session: &str, action: &str, file: &std::path::Path) -> Value {
    json!({
        "session_id": session,
        "tool_name": "mcp__tisty__file_transfer",
        "tool_input": { "action": action, "path": file.display().to_string() },
    })
}

fn left_by_a_subagent(home: &Home, place: &Place, session: &str, file: &std::path::Path) {
    let call = subagent_writes(session, "agent-1", file);
    home.hook_in(place, "before", &call);
    home.hook_in(place, "before", &call);
    std::fs::write(file, "x").unwrap();
}

#[test]
fn a_file_brought_in_with_import_doc_is_not_named_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("nota.md");
    left_by_a_subagent(&home, &place, "s-import", &file);

    let told = home.hook_in(&place, "tool", &imports("s-import", "import_doc", &file));
    let stop = home.hook_in(&place, "stop", &in_session("s-import"));

    assert!(told.status.success(), "{told:?}");
    assert!(stop.status.success() && stop.stdout.is_empty(), "{stop:?}");
}

#[test]
fn a_file_attached_and_not_imported_is_still_named_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("nota.md");
    left_by_a_subagent(&home, &place, "s-attach", &file);

    home.hook_in(&place, "tool", &imports("s-attach", "attach", &file));
    let stop = home.hook_in(&place, "stop", &in_session("s-attach"));

    assert!(handed_back(&stop).contains(&file.display().to_string()));
}

#[test]
fn importing_one_file_leaves_the_other_named_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let done = handoff.folder.join("done.md");
    let left = handoff.folder.join("left.md");
    left_by_a_subagent(&home, &place, "s-one-of-two", &done);
    left_by_a_subagent(&home, &place, "s-one-of-two", &left);

    home.hook_in(
        &place,
        "tool",
        &imports("s-one-of-two", "import_doc", &done),
    );
    let reason = handed_back(&home.hook_in(&place, "stop", &in_session("s-one-of-two")));

    assert!(reason.contains("left.md"), "{reason}");
    assert!(!reason.contains("done.md"), "{reason}");
}

#[test]
fn an_import_the_tool_refused_leaves_the_file_named_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("nota.md");
    left_by_a_subagent(&home, &place, "s-refused", &file);
    let mut refused = imports("s-refused", "import_doc", &file);
    refused["tool_response"] =
        json!({ "isError": true, "content": [{ "type": "text", "text": "no" }] });

    home.hook_in(&place, "tool", &refused);
    let stop = home.hook_in(&place, "stop", &in_session("s-refused"));

    assert!(handed_back(&stop).contains(&file.display().to_string()));
}

#[test]
fn an_import_the_tool_answered_without_error_is_honored() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("nota.md");
    left_by_a_subagent(&home, &place, "s-answered", &file);
    let mut answered = imports("s-answered", "import_doc", &file);
    answered["tool_response"] = json!({ "isError": false, "content": [] });

    home.hook_in(&place, "tool", &answered);
    let stop = home.hook_in(&place, "stop", &in_session("s-answered"));

    assert!(stop.status.success() && stop.stdout.is_empty(), "{stop:?}");
}

#[test]
fn an_import_written_from_the_home_folder_is_honored() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let place = Place::new();
    let handoff = handoff();
    let file = handoff.folder.join("nota.md");
    let at = handoff.root.as_path();
    let call = subagent_writes("s-tilde", "agent-1", &file);
    hook_at_home(&home, &place, at, None, "before", &call);
    hook_at_home(&home, &place, at, None, "before", &call);
    std::fs::write(&file, "x").unwrap();
    let said = json!({
        "session_id": "s-tilde",
        "tool_name": "mcp__tisty__file_transfer",
        "tool_input": { "action": "import_doc", "path": "~/_handoff/relevo/nota.md" },
    });

    hook_at_home(&home, &place, at, None, "tool", &said);
    let stop = hook_at_home(&home, &place, at, None, "stop", &in_session("s-tilde"));

    assert!(stop.status.success() && stop.stdout.is_empty(), "{stop:?}");
}

const FOR_ANOTHER_AGENT: &str = "working for another agent";

fn creates(session: &str, extra: Value, tool: &str, file: &std::path::Path) -> Value {
    let mut call = json!({
        "session_id": session,
        "tool_name": tool,
        "tool_input": { "file_path": file.display().to_string(), "content": "x" },
    });
    for (key, value) in extra.as_object().unwrap() {
        call[key] = value.clone();
    }
    call
}

fn reason_of(out: &Output, field: &str) -> String {
    assert!(out.status.success(), "{out:?}");
    let said: Value = serde_json::from_slice(&out.stdout).unwrap();
    said[field].as_str().unwrap().to_string()
}

fn passes(out: &Output) -> bool {
    out.status.success() && out.stdout.is_empty()
}

#[test]
fn codex_subagents_writing_into_one_folder_are_each_asked_once_and_the_stop_names_all() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let agents = ["agent-1", "agent-2", "agent-3", "agent-4"];
    let mut first_reason = String::new();

    for agent in agents {
        let file = handoff.folder.join(format!("{agent}.md"));
        let call = creates("s-codex", json!({ "agent_id": agent }), "Write", &file);
        let asked = denial(&home.hook("codex", "before", &call));
        let again = home.hook("codex", "before", &call);
        std::fs::write(&file, "x").unwrap();
        assert!(asked.contains(FOR_ANOTHER_AGENT), "{agent}: {asked}");
        assert!(passes(&again), "{agent}: {again:?}");
        if first_reason.is_empty() {
            first_reason = asked;
        }
    }
    let stop = home.hook("codex", "stop", &in_session("s-codex"));
    let reason = handed_back(&stop);

    for agent in agents {
        assert!(reason.contains(&format!("{agent}.md")), "{agent}: {reason}");
    }
    assert!(passes(&home.hook("codex", "stop", &in_session("s-codex"))));
}

#[test]
fn gemini_writers_into_one_folder_are_each_asked_per_file_and_the_stop_names_both() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let one = handoff.folder.join("uno.md");
    let two = handoff.folder.join("dos.md");
    let call_one = creates("s-gemini", json!({}), "write_file", &one);
    let call_two = creates("s-gemini", json!({}), "write_file", &two);

    let first = reason_of(&home.hook("gemini-cli", "before", &call_one), "reason");
    let second = reason_of(&home.hook("gemini-cli", "before", &call_two), "reason");
    let repeat_one = home.hook("gemini-cli", "before", &call_one);
    let repeat_two = home.hook("gemini-cli", "before", &call_two);
    std::fs::write(&one, "x").unwrap();
    std::fs::write(&two, "x").unwrap();
    let stop = home.hook("gemini-cli", "stop", &in_session("s-gemini"));
    let reason = handed_back(&stop);

    assert!(!first.contains(FOR_ANOTHER_AGENT), "{first}");
    assert!(!second.contains(FOR_ANOTHER_AGENT), "{second}");
    assert!(passes(&repeat_one) && passes(&repeat_two));
    assert!(
        reason.contains("uno.md") && reason.contains("dos.md"),
        "{reason}"
    );
    assert!(passes(&home.hook(
        "gemini-cli",
        "stop",
        &in_session("s-gemini")
    )));
}

#[test]
fn gemini_asks_about_one_file_once() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let one = handoff.folder.join("uno.md");
    let call = creates("s-gemini-once", json!({}), "write_file", &one);

    let first = home.hook("gemini-cli", "before", &call);
    let second = home.hook("gemini-cli", "before", &call);

    assert_eq!(
        serde_json::from_slice::<Value>(&first.stdout).unwrap()["decision"],
        "deny"
    );
    assert!(passes(&second), "{second:?}");
}

fn started_under(home: &Home, child: &str, parent: &str) {
    let out = home.hook(
        "factory",
        "start",
        &json!({ "session_id": child, "calling_session_id": parent, "source": "startup" }),
    );
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn factory_child_is_asked_as_a_subagent_and_its_file_is_named_at_the_parent_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let file = handoff.folder.join("hijo.md");
    started_under(&home, "child", "parent");
    let call = creates("child", json!({}), "Create", &file);

    let asked = denial(&home.hook("factory", "before", &call));
    let again = home.hook("factory", "before", &call);
    std::fs::write(&file, "x").unwrap();
    let child_stop = home.hook("factory", "stop", &in_session("child"));
    let parent_stop = home.hook("factory", "stop", &in_session("parent"));

    assert!(asked.contains(FOR_ANOTHER_AGENT), "{asked}");
    assert!(passes(&again), "{again:?}");
    assert!(passes(&child_stop), "{child_stop:?}");
    assert!(handed_back(&parent_stop).contains("hijo.md"));
}

#[test]
fn factory_grandchild_is_linked_to_the_root_and_the_root_names_every_file() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let from_child = handoff.folder.join("hijo.md");
    let from_grandchild = handoff.folder.join("nieto.md");
    started_under(&home, "child", "root");
    started_under(&home, "grandchild", "child");

    for (session, file) in [("child", &from_child), ("grandchild", &from_grandchild)] {
        let call = creates(session, json!({}), "Create", file);
        let asked = denial(&home.hook("factory", "before", &call));
        assert!(asked.contains(FOR_ANOTHER_AGENT), "{session}: {asked}");
        assert!(passes(&home.hook("factory", "before", &call)), "{session}");
        std::fs::write(file, "x").unwrap();
    }
    let middle = home.hook("factory", "stop", &in_session("child"));
    let last = home.hook("factory", "stop", &in_session("grandchild"));
    let root = handed_back(&home.hook("factory", "stop", &in_session("root")));

    assert!(passes(&middle) && passes(&last));
    assert!(
        root.contains("hijo.md") && root.contains("nieto.md"),
        "{root}"
    );
}

fn opencode_denial(out: &Output) -> String {
    reason_of(out, "deny")
}

#[test]
fn opencode_grandchild_named_after_its_parent_is_recorded_in_the_root() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let file = handoff.folder.join("nieto.md");
    started_under(&home, "child", "root");
    let call = json!({
        "session_id": "grandchild",
        "parent_session_id": "child",
        "tool_name": "write",
        "tool_input": { "filePath": file.display().to_string(), "content": "x" },
    });

    opencode_denial(&home.hook("opencode", "before", &call));
    home.hook("opencode", "before", &call);
    std::fs::write(&file, "x").unwrap();
    let root = home.hook("opencode", "stop", &in_session("root"));

    assert!(reason_of(&root, "followup").contains("nieto.md"));
}

#[test]
fn opencode_child_is_recorded_in_the_parent_and_the_parent_stop_names_the_file() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let file = handoff.folder.join("hijo.md");
    let call = json!({
        "session_id": "oc-child",
        "parent_session_id": "oc-parent",
        "tool_name": "write",
        "tool_input": { "filePath": file.display().to_string(), "content": "x" },
    });

    let asked = opencode_denial(&home.hook("opencode", "before", &call));
    let again = home.hook("opencode", "before", &call);
    std::fs::write(&file, "x").unwrap();
    let child_stop = home.hook("opencode", "stop", &in_session("oc-child"));
    let parent_stop = home.hook("opencode", "stop", &in_session("oc-parent"));

    assert!(asked.contains(FOR_ANOTHER_AGENT), "{asked}");
    assert!(passes(&again), "{again:?}");
    assert!(passes(&child_stop), "{child_stop:?}");
    assert!(reason_of(&parent_stop, "followup").contains("hijo.md"));
}

#[test]
fn opencode_without_a_parent_is_asked_in_the_words_for_the_main_agent() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let file = handoff.folder.join("solo.md");
    let call = json!({
        "session_id": "oc-main",
        "tool_name": "write",
        "tool_input": { "filePath": file.display().to_string(), "content": "x" },
    });

    let asked = opencode_denial(&home.hook("opencode", "before", &call));

    assert!(!asked.contains(FOR_ANOTHER_AGENT), "{asked}");
}

fn copilot_creates(file: &std::path::Path, extra: Value) -> Value {
    let mut call = json!({
        "sessionId": "s-copilot",
        "toolName": "create",
        "toolArgs": json!({ "path": file.display().to_string(), "file_text": "x" }).to_string(),
    });
    for (key, value) in extra.as_object().unwrap() {
        call[key] = value.clone();
    }
    call
}

#[test]
fn copilot_with_a_parent_agent_is_asked_as_a_subagent_and_without_one_as_the_main_agent() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let handoff = handoff();
    let nested = handoff.folder.join("anidado.md");
    let other = handoff.root.join("_handoff").join("otro");
    std::fs::create_dir_all(&other).unwrap();
    let main = other.join("main.md");

    let sub = copilot_creates(&nested, json!({ "agentId": "a1", "parentAgentId": "p0" }));
    let alone = copilot_creates(&main, json!({ "agentId": "a1" }));
    let field = "permissionDecisionReason";
    let as_sub = reason_of(&home.hook("copilot", "before", &sub), field);
    let as_main = reason_of(&home.hook("copilot", "before", &alone), field);

    assert!(as_sub.contains(FOR_ANOTHER_AGENT), "{as_sub}");
    assert!(!as_main.contains(FOR_ANOTHER_AGENT), "{as_main}");
}
fn dwelling_edit(home: &Home, session: &str, cwd: &std::path::Path) {
    let heard =
        json!({ "session_id": session, "cwd": cwd.display().to_string(), "tool_name": "Edit" });
    assert!(home.hook("claude-code", "edit", &heard).status.success());
}

fn pause() {
    std::thread::sleep(std::time::Duration::from_millis(40));
}

fn files_a_task(agent: &mut Connection, title: &str) {
    agent.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Personal", "steps": ["one", "two"] }),
    );
}

#[test]
fn another_client_starting_in_the_folder_is_told_the_task_cut_off_mid_turn_and_that_its_state_is_stale()
 {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let repo = repo();
    let mut codex = home.connect("codex");
    files_a_task(&mut codex, "Ship the hooks");
    let id = home.person().id_of("Ship the hooks").to_string();
    made_in(&home, "s-a", &repo.main, &id);
    pause();
    dwelling_edit(&home, "s-a", &repo.main);

    let said = begun_in(&home, "s-b", &repo.main);

    let here = under(&said, PICK_UP);
    assert_eq!(here.len(), 1, "{said}");
    assert!(here[0].contains("Ship the hooks"), "{said}");
    assert!(here[0].contains(" by Codex on this computer"), "{said}");
    assert!(
        here[0].contains("; no state written, last edits in this folder "),
        "{said}"
    );
    assert!(!said.contains("Not visible here"), "{said}");
}

#[test]
fn a_state_older_than_the_last_edits_in_the_folder_says_so() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let repo = repo();
    let mut codex = home.connect("codex");
    files_a_task(&mut codex, "Ship the hooks");
    let id = home.person().id_of("Ship the hooks").to_string();
    codex.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": id, "step": "one", "state": "Waiting on the review." }),
    );
    made_in(&home, "s-a", &repo.main, &id);
    pause();
    dwelling_edit(&home, "s-a", &repo.main);

    let said = begun_in(&home, "s-b", &repo.main);

    let here = under(&said, PICK_UP);
    assert_eq!(here.len(), 1, "{said}");
    assert!(
        here[0]
            .contains("state: Waiting on the review. (older than the last edits in this folder, "),
        "{said}"
    );
}

#[test]
fn a_state_written_after_the_last_edits_carries_no_warning() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let repo = repo();
    let mut codex = home.connect("codex");
    files_a_task(&mut codex, "Ship the hooks");
    let id = home.person().id_of("Ship the hooks").to_string();
    made_in(&home, "s-a", &repo.main, &id);
    pause();
    dwelling_edit(&home, "s-a", &repo.main);
    pause();
    codex.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": id, "step": "one", "state": "Fresh after the edits." }),
    );

    let said = begun_in(&home, "s-b", &repo.main);

    let here = under(&said, PICK_UP);
    assert_eq!(here.len(), 1, "{said}");
    assert!(here[0].contains("state: Fresh after the edits."), "{said}");
    assert!(!here[0].contains("last edits in this folder"), "{said}");
}

#[test]
fn a_folder_with_no_edits_adds_no_warning_to_the_task() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let repo = repo();
    let mut codex = home.connect("codex");
    files_a_task(&mut codex, "Ship the hooks");
    let id = home.person().id_of("Ship the hooks").to_string();
    made_in(&home, "s-a", &repo.main, &id);

    let said = begun_in(&home, "s-b", &repo.main);

    assert!(!said.contains("last edits in this folder"), "{said}");
    assert!(!said.contains("older than"), "{said}");
}

#[cfg(tisty_flag = "relay")]
fn another_machine(home: &Home, named: Option<&str>, task: &str) {
    use tisty_core::event::{DeviceKind, LogAdd};
    use tisty_core::{DeviceId, Op, Store};
    let aside = home.home.path().join("aside");
    let machine = DeviceId("dev_phone001".into());
    let agent = DeviceId("dev_agent2xx".into());
    let mut theirs = Store::open(&aside, machine.clone()).unwrap();
    theirs
        .append(Op::DeviceJoin {
            d: machine.clone(),
            k: Some(DeviceKind::Machine),
            p: None,
        })
        .unwrap();
    if let Some(name) = named {
        theirs
            .append(Op::DeviceNamed {
                d: machine.clone(),
                name: name.into(),
                os: None,
            })
            .unwrap();
    }
    Store::open(&aside, agent.clone())
        .unwrap()
        .speaking_through(Some("codex".into()))
        .append_batch(vec![
            Op::DeviceJoin {
                d: agent.clone(),
                k: Some(DeviceKind::Agent),
                p: None,
            },
            Op::DeviceHost {
                d: agent.clone(),
                of: machine.clone(),
                p: None,
            },
            Op::TaskLog {
                id: task.parse().unwrap(),
                d: LogAdd::new(ulid::Ulid::generate(), "written over there"),
            },
        ])
        .unwrap();
    for device in [&machine, &agent] {
        let into = home.home.path().join("data").join("store").join(&device.0);
        std::fs::create_dir_all(&into).unwrap();
        for one in std::fs::read_dir(aside.join(&device.0)).unwrap() {
            let one = one.unwrap().path();
            std::fs::copy(&one, into.join(one.file_name().unwrap())).unwrap();
        }
    }
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_an_agent_wrote_on_another_named_computer_is_told_with_that_name_and_the_caveat() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    files_a_task(&mut agent, "Ship the hooks");
    let id = home.person().id_of("Ship the hooks").to_string();
    pause();
    another_machine(&home, Some("Portátil de Rina"), &id);

    let said = started(&home);

    let listed = under(&said, "Open tasks last written by any agent");
    assert_eq!(listed.len(), 1, "{said}");
    assert!(
        listed[0].contains(" by Codex on Portátil de Rina: "),
        "{said}"
    );
    assert!(
        said.lines().any(|one| one
            == "Not visible here: commits another computer has not pushed, and what it wrote in Tisty since its last sync."),
        "{said}"
    );
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_an_agent_wrote_on_a_computer_with_no_published_name_is_told_as_another_computer() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    files_a_task(&mut agent, "Ship the hooks");
    let id = home.person().id_of("Ship the hooks").to_string();
    pause();
    another_machine(&home, None, &id);

    let said = started(&home);

    let listed = under(&said, "Open tasks last written by any agent");
    assert_eq!(listed.len(), 1, "{said}");
    assert!(
        listed[0].contains(" by Codex on another computer: "),
        "{said}"
    );
    assert!(said.contains("Not visible here"), "{said}");
}

#[test]
fn a_single_computer_never_says_what_is_not_visible_here() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut agent = home.connect("claude-code");
    files_a_task(&mut agent, "Ship the hooks");

    let said = started(&home);

    assert!(!said.contains("Not visible here"), "{said}");
    assert!(said.contains("on this computer"), "{said}");
}

fn git(at: &std::path::Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.name=T", "-c", "user.email=t@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(at)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(done.success(), "git {args:?}");
}

fn git_is_here() -> bool {
    Command::new("git")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|one| one.success())
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_session_started_in_a_git_repo_is_told_its_branch_right_after_the_first_line() {
    if !git_is_here() {
        return;
    }
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks"]);
    let tmp = tempfile::tempdir().unwrap();
    git(tmp.path(), &["init"]);
    std::fs::write(tmp.path().join("a.txt"), "a").unwrap();
    git(tmp.path(), &["add", "."]);
    git(tmp.path(), &["commit", "-m", "first"]);
    std::fs::write(tmp.path().join("b.txt"), "b").unwrap();

    let said = begun_in(&home, "s-git", tmp.path());

    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[0].starts_with("Tisty holds"), "{said}");
    assert!(
        lines[1].starts_with("Git in this folder now: main at "),
        "{said}"
    );
    assert!(lines[1].contains("1 file uncommitted"), "{said}");
    assert!(
        lines[1].ends_with("no upstream set, so pushed or not is unknown."),
        "{said}"
    );
}

#[test]
fn a_session_started_in_a_folder_that_is_not_a_repo_gets_no_git_line() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks"]);
    let plain = tempfile::tempdir().unwrap();

    let said = begun_in(&home, "s-plain-git", plain.path());

    assert!(!said.contains("Git in this folder"), "{said}");
}

#[test]
fn a_session_with_no_folder_gets_no_git_line() {
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks"]);

    let said = started(&home);

    assert!(!said.contains("Git in this folder"), "{said}");
}

#[test]
fn the_git_line_is_not_said_with_the_switch_off() {
    if !git_is_here() {
        return;
    }
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks"]);
    let tmp = tempfile::tempdir().unwrap();
    git(tmp.path(), &["init"]);
    let config = home.home.path().join("config").join("config.toml");
    let kept = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, format!("turn_hooks = false\n{kept}")).unwrap();

    let said = home.hook(
        "claude-code",
        "start",
        &json!({ "session_id": "s-off-git", "cwd": tmp.path().display().to_string() }),
    );

    assert!(said.stdout.is_empty(), "{said:?}");
}

#[test]
fn the_hook_lists_what_another_client_left_while_catch_up_last_keeps_to_this_client() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let mut claude = home.connect("claude-code");
    files_a_task(&mut claude, "Ship the hooks");
    let ship = home.person().id_of("Ship the hooks").to_string();
    claude.call(
        "task_note",
        json!({ "action": "add", "task": ship, "body": "wired the hook" }),
    );
    pause();
    let mut codex = home.connect("codex");
    files_a_task(&mut codex, "Codex's own work");

    let started = started(&home);
    let caught = claude.ask(
        "tools/call",
        json!({ "name": "workspace_resume", "arguments": {} }),
    );
    let last = caught["result"]["structuredContent"]["last"].to_string();

    assert!(started.contains("Codex's own work"), "{started}");
    assert!(started.contains("Ship the hooks"), "{started}");
    assert!(last.contains("Ship the hooks"), "{last}");
    assert!(!last.contains("Codex's own work"), "{last}");
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_git_dir_in_the_hooks_environment_does_not_make_it_report_another_repo() {
    if !git_is_here() {
        return;
    }
    let home = Home::new();
    let _agent = agent_with(&home, &["Ship the hooks"]);
    let ours = tempfile::tempdir().unwrap();
    git(ours.path(), &["init", "-b", "ours"]);
    std::fs::write(ours.path().join("a.txt"), "a").unwrap();
    git(ours.path(), &["add", "."]);
    git(ours.path(), &["commit", "-m", "first"]);
    let other = tempfile::tempdir().unwrap();
    git(other.path(), &["init", "-b", "other"]);
    std::fs::write(other.path().join("a.txt"), "a").unwrap();
    git(other.path(), &["add", "."]);
    git(other.path(), &["commit", "-m", "first"]);
    let mut command = home.tisty(&["hook", "claude-code", "start"]);
    command
        .env("GIT_DIR", other.path().join(".git"))
        .env("GIT_WORK_TREE", other.path());
    let mut child = command.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            json!({ "session_id": "s-env", "cwd": ours.path().display().to_string() })
                .to_string()
                .as_bytes(),
        )
        .unwrap();

    let said = context(&child.wait_with_output().unwrap());

    assert!(said.contains("Git in this folder now: ours at "), "{said}");
    assert!(!said.contains("other at "), "{said}");
}

#[test]
fn an_edit_naming_only_its_file_leaves_the_folder_mark_of_the_repo_that_holds_it() {
    let home = Home::new();
    let mut agent = agent_with(&home, &[]);
    files_a_task(&mut agent, "Ship the hooks");
    let id = home.person().id_of("Ship the hooks").to_string();
    let place = Place::new();
    let file = place.repo();
    let folder = std::path::Path::new(&file).parent().unwrap().to_path_buf();
    made_in(&home, "s-a", &folder, &id);
    pause();

    let edited = home.hook_in(&place, "edit", &edit_of("s-a", &file));
    assert!(edited.status.success(), "{edited:?}");
    let said = begun_in(&home, "s-b", &folder);

    let here = under(&said, PICK_UP);
    assert_eq!(here.len(), 1, "{said}");
    assert!(
        here[0].contains("; no state written, last edits in this folder "),
        "{said}"
    );
}

#[test]
fn a_start_through_the_binary_leaves_no_error_in_the_log() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let told = started(&home);
    assert!(!told.is_empty());
    let log = std::fs::read_to_string(home.home.path().join("config/private/tisty.log"))
        .unwrap_or_default();
    for line in log.lines() {
        assert!(!line.contains("ERROR") && !line.contains("FATAL"), "{line}");
    }
}

fn outside_folder() -> String {
    let file = outside_file();
    let at = std::path::Path::new(&file).parent().unwrap();
    format!("{}/", at.display())
}

fn bash_in(session: &str, command: String) -> Value {
    json!({
        "session_id": session,
        "tool_name": "Bash",
        "tool_input": { "command": command },
    })
}

fn writes_outside(session: &str, name: &str) -> Value {
    let file = std::path::Path::new(&outside_file())
        .parent()
        .unwrap()
        .join(name);
    json!({
        "session_id": session,
        "tool_name": "Write",
        "tool_input": { "file_path": file.display().to_string(), "content": "x" },
    })
}

#[test]
fn a_bash_copy_into_an_outside_folder_is_denied_once_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let heard = bash_in("s-cp", format!("cp notes.md {}", outside_folder()));

    let first = home.hook("claude-code", "before", &heard);
    let second = home.hook("claude-code", "before", &heard);

    assert!(first.status.success(), "{first:?}");
    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(denied["hookSpecificOutput"]["permissionDecision"], "deny");
    assert!(
        second.status.success() && second.stdout.is_empty(),
        "{second:?}"
    );
}

#[test]
fn a_second_new_file_in_the_same_outside_folder_is_told_not_denied_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    let first = home.hook("claude-code", "before", &writes_outside("s-told", "a.md"));
    let second = home.hook("claude-code", "before", &writes_outside("s-told", "b.md"));

    let denied: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(denied["hookSpecificOutput"]["permissionDecision"], "deny");
    assert!(second.status.success(), "{second:?}");
    let told: Value = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(told["hookSpecificOutput"]["hookEventName"], "PreToolUse");
    assert!(
        told["hookSpecificOutput"]
            .get("permissionDecision")
            .is_none()
    );
    let note = told["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(note.contains("b.md"), "{note}");
}

#[test]
fn insisting_on_the_same_outside_file_is_silent_through_the_binary() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let heard = writes_outside("s-insist", "a.md");

    let first = home.hook("claude-code", "before", &heard);
    let again = home.hook("claude-code", "before", &heard);
    let last = home.hook("claude-code", "before", &heard);

    assert!(!first.stdout.is_empty(), "{first:?}");
    for out in [again, last] {
        assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
    }
}

fn bash_before(session: &str, command: &str) -> Value {
    json!({ "session_id": session, "tool_name": "Bash", "tool_input": { "command": command } })
}

fn write_before(session: &str, file: &str) -> Value {
    json!({ "session_id": session, "tool_name": "Write",
            "tool_input": { "file_path": file, "content": "x" } })
}

fn is_denied(out: &Output) -> bool {
    let said = said(out);
    !said.is_empty()
        && serde_json::from_str::<Value>(&said).unwrap()["hookSpecificOutput"]["permissionDecision"]
            == "deny"
}

fn docs_at(name: &str) -> String {
    outside_file().replace("notes.md", name).replace('\\', "/")
}

#[test]
fn a_command_that_writes_a_body_and_hands_it_to_gh_is_not_asked_about() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let body = docs_at("pr-text.md");
    let own = docs_at("notes.md");
    let handed = bash_before(
        "s-handed",
        &format!("echo x > {own} && gh pr create --body-file {own}"),
    );
    let kept = bash_before("s-handed", &format!("echo x > {own}"));

    assert!(!is_denied(&home.hook("claude-code", "before", &handed)));
    assert!(!is_denied(&home.hook(
        "claude-code",
        "before",
        &write_before("s-handed", &body)
    )));
    assert!(is_denied(&home.hook("claude-code", "before", &kept)));
}

#[test]
fn the_question_of_a_file_handed_to_gh_afterwards_is_asked_again_for_the_next_one() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let first = docs_at("first.md");
    let second = docs_at("second.md");
    let third = docs_at("third.md");

    assert!(is_denied(&home.hook(
        "claude-code",
        "before",
        &write_before("s-later", &first)
    )));
    assert!(!is_denied(&home.hook(
        "claude-code",
        "before",
        &write_before("s-later", &second)
    )));

    let ran = json!({ "session_id": "s-later", "tool_name": "Bash",
        "tool_input": { "command": format!("gh pr create --body-file {first}") } });
    let after = home.hook("claude-code", "shell", &ran);
    assert!(after.status.success(), "{after:?}");

    assert!(is_denied(&home.hook(
        "claude-code",
        "before",
        &write_before("s-later", &third)
    )));
}

fn clone_of(origin: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    std::fs::write(
        dir.path().join(".git").join("config"),
        format!("[remote \"origin\"]\n\turl = {origin}\n"),
    )
    .unwrap();
    dir
}

fn noted_from(cwd: &std::path::Path, repo: &str, refused: bool) -> Value {
    json!({
        "session_id": "s-note",
        "cwd": cwd.display().to_string(),
        "tool_name": "mcp__tisty__task_note",
        "tool_input": { "task": "x", "body": "y", "record": { "kind": "pr", "repo": repo, "branch": "feat/x" } },
        "tool_response": { "isError": refused, "content": [] },
    })
}

fn repos_kept(home: &Home) -> std::path::PathBuf {
    home.home
        .path()
        .join("config")
        .join("cache")
        .join("repos.json")
}

#[test]
fn a_record_written_from_its_clone_teaches_tisty_the_folder() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let clone = clone_of("https://github.com/o/r.git");

    let ran = home.hook(
        "claude-code",
        "tool",
        &noted_from(clone.path(), "github.com/o/r", false),
    );

    assert!(ran.status.success(), "{ran:?}");
    let kept = std::fs::read_to_string(repos_kept(&home)).unwrap();
    assert!(kept.contains("github.com/o/r"), "{kept}");
}

#[test]
fn a_record_from_another_origin_or_a_refused_call_teaches_nothing() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let clone = clone_of("https://github.com/o/r.git");

    for heard in [
        noted_from(clone.path(), "github.com/x/y", false),
        noted_from(clone.path(), "github.com/o/r", true),
    ] {
        assert!(home.hook("claude-code", "tool", &heard).status.success());
    }

    assert!(!repos_kept(&home).exists());
}

#[test]
fn a_record_teaches_nothing_while_the_door_is_closed() {
    let home = Home::new();
    let clone = clone_of("https://github.com/o/r.git");

    home.hook(
        "claude-code",
        "tool",
        &noted_from(clone.path(), "github.com/o/r", false),
    );

    assert!(!repos_kept(&home).exists());
}
