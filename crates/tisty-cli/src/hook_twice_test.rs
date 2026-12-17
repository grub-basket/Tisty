use serde_json::{Value, json};

use super::world::{World, text_of};
use super::*;

const SECOND: i128 = 1_000_000_000;
const LET_IN: &str = "agent_id = \"dev_agent01\"\n";
const CLIENTS: [Client; 10] = [
    Client::ClaudeCode,
    Client::Cursor,
    Client::GeminiCli,
    Client::Copilot,
    Client::Codex,
    Client::Antigravity,
    Client::Qwen,
    Client::Factory,
    Client::OpenCode,
    Client::Devin,
];

struct Home {
    _tmp: tempfile::TempDir,
    paths: Paths,
}

fn home(settings: &str) -> Home {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.config_file().parent().unwrap()).unwrap();
    std::fs::write(paths.config_file(), settings).unwrap();
    Home { _tmp: tmp, paths }
}

fn registered() -> Home {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    tisty_core::agent::register(&paths).unwrap();
    Home { _tmp: tmp, paths }
}

fn run(home: &Home, client: Client, moment: &str, heard: &Value, at: i128) -> Option<String> {
    answered(
        &home.paths,
        client,
        moment,
        heard.to_string().as_bytes(),
        at,
    )
}

fn outside() -> std::path::PathBuf {
    match cfg!(windows) {
        true => std::path::PathBuf::from(r"X:\Nowhere\Person"),
        false => std::path::PathBuf::from("/nowhere/person"),
    }
    .join("Docs")
    .join("notes.md")
}

fn writes(tool: &str, field: &str) -> Value {
    json!({
        "session_id": "s1",
        "tool_name": tool,
        "tool_input": { field: outside().display().to_string(), "content": "x" },
    })
}

fn runs_a_command(tool: &str) -> Value {
    json!({
        "session_id": "s1",
        "tool_name": tool,
        "tool_input": { "command": format!("echo x > \"{}\"", outside().display()) },
        "cwd": outside().parent().unwrap().display().to_string(),
    })
}

fn patches() -> Value {
    let patch = format!(
        "*** Begin Patch\n*** Add File: {}\n+hi\n*** End Patch",
        outside().display()
    );
    json!({
        "session_id": "s1",
        "tool_name": "apply_patch",
        "tool_input": { "command": patch },
    })
}

fn antigravity_writes() -> Value {
    json!({
        "conversationId": "s1",
        "toolCall": {
            "name": "write_to_file",
            "args": {
                "TargetFile": outside().display().to_string(),
                "CodeContent": "x",
            },
        },
    })
}

#[test]
fn a_start_run_twice_for_one_session_speaks_once_for_every_client() {
    for client in CLIENTS {
        let home = registered();
        let start = json!({ "session_id": "s1", "source": "startup" });

        let first = run(&home, client, "start", &start, 5 * SECOND);
        let again = run(&home, client, "start", &start, 5 * SECOND);
        let soon = run(&home, client, "start", &start, 20 * SECOND);

        assert!(first.is_some(), "{client:?} first");
        assert_eq!(again, None, "{client:?} same instant");
        assert_eq!(soon, None, "{client:?} inside the half minute");
    }
}

#[test]
fn a_start_in_the_same_session_a_half_minute_later_speaks_again() {
    let home = registered();
    let start = json!({ "session_id": "s1", "source": "startup" });

    let first = run(&home, Client::ClaudeCode, "start", &start, 5 * SECOND);
    let later = run(&home, Client::ClaudeCode, "start", &start, 40 * SECOND);

    assert!(first.is_some());
    assert!(later.is_some());
}

#[test]
fn two_starts_of_one_session_on_either_side_of_a_window_s_edge_speak_once() {
    let home = registered();
    let start = json!({ "session_id": "s1", "source": "startup" });

    let first = run(&home, Client::Devin, "start", &start, 29 * SECOND);
    let twin = run(&home, Client::ClaudeCode, "start", &start, 31 * SECOND);
    let later = run(&home, Client::Devin, "start", &start, 60 * SECOND);

    assert!(first.is_some());
    assert_eq!(twin, None);
    assert!(later.is_some(), "a silent twin keeps no later start quiet");
}

#[test]
fn two_sessionless_starts_on_either_side_of_a_window_s_edge_speak_once() {
    let home = registered();
    let start = sessionless("/work/a");

    let first = run(&home, Client::ClaudeCode, "start", &start, 29 * SECOND);
    let twin = run(&home, Client::ClaudeCode, "start", &start, 31 * SECOND);

    assert!(first.is_some());
    assert_eq!(twin, None);
}

fn sessionless(cwd: &str) -> Value {
    json!({ "source": "startup", "cwd": cwd })
}

#[test]
fn a_start_without_a_session_from_the_same_client_and_folder_speaks_once_in_a_window() {
    let home = registered();
    let start = sessionless("/work/a");

    let first = run(&home, Client::ClaudeCode, "start", &start, 5 * SECOND);
    let again = run(&home, Client::ClaudeCode, "start", &start, 5 * SECOND);
    let soon = run(&home, Client::ClaudeCode, "start", &start, 20 * SECOND);

    assert!(first.is_some());
    assert_eq!(again, None);
    assert_eq!(soon, None);
}

#[test]
fn a_start_without_a_session_speaks_again_for_another_folder_client_or_window() {
    let home = registered();
    let start = sessionless("/work/a");
    assert!(run(&home, Client::ClaudeCode, "start", &start, 5 * SECOND).is_some());

    let other_folder = sessionless("/work/b");
    assert!(
        run(
            &home,
            Client::ClaudeCode,
            "start",
            &other_folder,
            5 * SECOND
        )
        .is_some()
    );
    assert_eq!(
        run(
            &home,
            Client::ClaudeCode,
            "start",
            &other_folder,
            6 * SECOND
        ),
        None
    );

    assert!(run(&home, Client::GeminiCli, "start", &start, 5 * SECOND).is_some());
    assert_eq!(
        run(&home, Client::GeminiCli, "start", &start, 6 * SECOND),
        None
    );

    assert!(run(&home, Client::ClaudeCode, "start", &start, 40 * SECOND).is_some());
}

#[test]
fn a_start_with_neither_session_nor_folder_still_speaks_once_per_client_and_window() {
    let home = registered();
    let start = json!({ "source": "startup" });

    assert!(run(&home, Client::ClaudeCode, "start", &start, 5 * SECOND).is_some());
    assert_eq!(
        run(&home, Client::ClaudeCode, "start", &start, 6 * SECOND),
        None
    );
    assert!(run(&home, Client::Cursor, "start", &start, 6 * SECOND).is_some());
}

#[test]
fn a_sweep_ages_out_the_window_of_a_start_without_a_session_and_a_later_one_speaks() {
    let home = registered();
    let start = sessionless("/work/a");
    assert!(run(&home, Client::ClaudeCode, "start", &start, 5 * SECOND).is_some());
    let old = home.paths.cache().join("turns").join("unsessioned-0");
    assert!(old.is_dir());

    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(8 * 24 * 60 * 60);
    marks::sweep(home.paths.cache(), later);

    assert!(!old.exists());
    assert!(run(&home, Client::ClaudeCode, "start", &start, 40 * SECOND).is_some());
    assert!(
        home.paths
            .cache()
            .join("turns")
            .join("unsessioned-1")
            .is_dir()
    );
}

#[test]
fn a_start_with_a_session_ignores_the_folder_and_the_client_in_its_key() {
    let home = registered();
    let in_a = json!({ "session_id": "s1", "source": "startup", "cwd": "/work/a" });
    let in_b = json!({ "session_id": "s1", "source": "startup", "cwd": "/work/b" });

    assert!(run(&home, Client::ClaudeCode, "start", &in_a, 5 * SECOND).is_some());
    assert_eq!(
        run(&home, Client::ClaudeCode, "start", &in_b, 6 * SECOND),
        None
    );
    assert!(run(&home, Client::ClaudeCode, "start", &in_a, 40 * SECOND).is_some());
}

#[test]
fn a_start_twice_with_a_closed_door_says_nothing_either_time() {
    let home = home("");
    let start = json!({ "session_id": "s1" });

    assert_eq!(
        run(&home, Client::ClaudeCode, "start", &start, SECOND),
        None
    );
    assert_eq!(
        run(&home, Client::ClaudeCode, "start", &start, SECOND),
        None
    );
}

fn asks_before() -> Vec<(Client, Value)> {
    vec![
        (Client::ClaudeCode, writes("Write", "file_path")),
        (Client::ClaudeCode, runs_a_command("Bash")),
        (Client::Cursor, writes("Write", "file_path")),
        (Client::GeminiCli, writes("write_file", "file_path")),
        (Client::Copilot, writes("create", "file_path")),
        (Client::Codex, patches()),
        (Client::Antigravity, antigravity_writes()),
        (Client::Qwen, writes("write_file", "file_path")),
        (Client::Qwen, runs_a_command("run_shell_command")),
        (Client::Factory, writes("Create", "file_path")),
        (Client::Factory, runs_a_command("Execute")),
        (Client::OpenCode, writes("write", "filePath")),
        (Client::OpenCode, runs_a_command("bash")),
        (Client::Devin, writes("write", "file_path")),
        (Client::Devin, runs_a_command("exec")),
    ]
}

#[test]
fn a_before_run_twice_for_one_call_asks_once_for_every_client_that_asks() {
    for (client, heard) in asks_before() {
        let home = home(LET_IN);

        let first = run(&home, client, "before", &heard, SECOND);
        let again = run(&home, client, "before", &heard, SECOND);
        let later = run(&home, client, "before", &heard, 2 * SECOND);

        assert!(first.is_some(), "{client:?} {heard}");
        assert_eq!(again, None, "{client:?} same instant");
        assert_eq!(later, None, "{client:?} a moment later");
    }
}

#[test]
fn a_before_run_twice_inside_cursor_by_claude_codes_entry_says_nothing_and_claims_nothing() {
    let home = home(LET_IN);
    let mut inside = writes("Write", "file_path");
    inside["cursor_version"] = json!("3.2");

    assert_eq!(
        run(&home, Client::ClaudeCode, "before", &inside, SECOND),
        None
    );
    assert_eq!(
        run(&home, Client::ClaudeCode, "before", &inside, SECOND),
        None
    );
    assert_eq!(Session::of(home.paths.cache(), "s1").marks().asked, None);
}

fn pushes(tool: &str) -> Value {
    json!({
        "session_id": "s1",
        "tool_name": tool,
        "tool_input": { "command": "git push" },
    })
}

#[test]
fn a_shell_run_twice_after_a_push_says_it_once_for_every_client_that_is_told_at_once() {
    for client in [Client::ClaudeCode, Client::Devin, Client::OpenCode] {
        let world = World::new();
        let task = world.task("Ship the export");
        world.writes_on(client, "s1", &task, 0);
        let heard = world.shell(client, "s1", "git push", None);

        let first = world.run(client, "shell", &heard, SECOND);
        let again = world.run(client, "shell", &heard, SECOND);
        let later = world.run(client, "shell", &heard, 2 * SECOND);

        assert!(first.is_some(), "{client:?}");
        assert_eq!(again, None, "{client:?} same instant");
        assert_eq!(later, None, "{client:?} a moment later");
    }
}

#[test]
fn a_shell_run_by_a_client_that_cannot_be_told_after_a_command_says_nothing_either_time() {
    for client in [
        Client::Cursor,
        Client::GeminiCli,
        Client::Copilot,
        Client::Codex,
        Client::Antigravity,
        Client::Qwen,
        Client::Factory,
    ] {
        let home = home(LET_IN);
        let heard = pushes("Bash");

        assert_eq!(
            run(&home, client, "shell", &heard, SECOND),
            None,
            "{client:?}"
        );
        assert_eq!(
            run(&home, client, "shell", &heard, SECOND),
            None,
            "{client:?}"
        );
    }
}

#[test]
fn a_shell_after_a_push_in_the_next_turn_says_it_again_once() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "s1", &task, 0);
    let heard = world.shell(Client::ClaudeCode, "s1", "git push", None);

    assert!(
        world
            .run(Client::ClaudeCode, "shell", &heard, SECOND)
            .is_some()
    );
    assert_eq!(
        world.run(Client::ClaudeCode, "shell", &heard, 2 * SECOND),
        None
    );
    assert_eq!(world.stop(Client::ClaudeCode, "s1", 20 * SECOND), None);

    assert!(
        world
            .run(Client::ClaudeCode, "shell", &heard, 40 * SECOND)
            .is_some()
    );
    assert_eq!(
        world.run(Client::ClaudeCode, "shell", &heard, 41 * SECOND),
        None
    );
}

#[test]
fn a_stop_run_twice_after_an_edit_hands_the_turn_back_once_for_every_client() {
    for client in CLIENTS {
        let home = home(LET_IN);
        let heard = json!({ "session_id": "s1", "stop_hook_active": false });
        let edit = json!({ "session_id": "s1" });
        assert_eq!(run(&home, client, "edit", &edit, SECOND), None);

        let first = run(&home, client, "stop", &heard, 20 * SECOND);
        let again = run(&home, client, "stop", &heard, 20 * SECOND);
        let soon = run(&home, client, "stop", &heard, 25 * SECOND);

        assert!(first.is_some(), "{client:?} first");
        assert_eq!(again, None, "{client:?} same instant");
        assert_eq!(soon, None, "{client:?} seconds later");
    }
}

#[test]
fn a_stop_run_twice_with_nothing_edited_says_nothing_either_time() {
    for client in CLIENTS {
        let home = home(LET_IN);
        let heard = json!({ "session_id": "s1", "stop_hook_active": false });

        assert_eq!(
            run(&home, client, "stop", &heard, 20 * SECOND),
            None,
            "{client:?}"
        );
        assert_eq!(
            run(&home, client, "stop", &heard, 20 * SECOND),
            None,
            "{client:?}"
        );
    }
}

#[test]
fn a_stop_run_twice_after_a_push_says_it_once_and_never_hands_the_turn_back() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::Cursor, "s1", &task, 0);
    let published = world.shell(Client::Cursor, "s1", "git push", None);
    assert_eq!(world.run(Client::Cursor, "shell", &published, SECOND), None);

    let first = world.stop(Client::Cursor, "s1", 20 * SECOND);
    let again = world.stop(Client::Cursor, "s1", 20 * SECOND);

    assert!(first.is_some_and(|said| said.contains("You pushed")));
    assert_eq!(again, None);
}

fn borrowed_stop() -> Value {
    json!({ "session_id": "s1", "stop_hook_active": false, "cursor_version": "3.2" })
}

#[test]
fn a_stop_by_claude_codes_entry_inside_cursor_leaves_the_push_for_cursors_own_stop() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::Cursor, "s1", &task, 0);
    let published = world.shell(Client::Cursor, "s1", "git push", None);
    assert_eq!(world.run(Client::Cursor, "shell", &published, SECOND), None);

    let borrowed = world.run(Client::ClaudeCode, "stop", &borrowed_stop(), 20 * SECOND);
    let own = world.stop(Client::Cursor, "s1", 20 * SECOND);

    assert_eq!(borrowed, None);
    assert!(own.is_some_and(|said| said.contains("You pushed")));
}

#[test]
fn a_stop_by_claude_codes_entry_inside_cursor_leaves_the_turn_for_cursors_own_stop() {
    let home = home(LET_IN);
    let edit = json!({ "session_id": "s1" });
    let own = json!({ "session_id": "s1", "stop_hook_active": false });
    assert_eq!(run(&home, Client::Cursor, "edit", &edit, SECOND), None);

    let borrowed = run(
        &home,
        Client::ClaudeCode,
        "stop",
        &borrowed_stop(),
        20 * SECOND,
    );
    let handed = run(&home, Client::Cursor, "stop", &own, 20 * SECOND);

    assert_eq!(borrowed, None);
    assert!(handed.is_some());
}

#[test]
fn claude_codes_stop_inside_cursor_alone_says_nothing_and_leaves_the_turn_untouched() {
    let home = home(LET_IN);
    let mut edit = json!({ "session_id": "s1" });
    edit["cursor_version"] = json!("3.2");
    assert_eq!(run(&home, Client::ClaudeCode, "edit", &edit, SECOND), None);
    let before = marks_of(&home);

    let said = run(
        &home,
        Client::ClaudeCode,
        "stop",
        &borrowed_stop(),
        20 * SECOND,
    );

    assert_eq!(said, None);
    let after = marks_of(&home);
    assert_eq!(after.handed, before.handed);
    assert_eq!(after.ended, before.ended);
    let own = json!({ "session_id": "s1", "stop_hook_active": false });
    assert!(run(&home, Client::Cursor, "stop", &own, 21 * SECOND).is_some());
}

#[test]
fn claude_codes_stop_inside_cursor_after_cursors_own_says_nothing_and_marks_nothing() {
    let home = home(LET_IN);
    let edit = json!({ "session_id": "s1" });
    let own = json!({ "session_id": "s1", "stop_hook_active": false });
    assert_eq!(run(&home, Client::Cursor, "edit", &edit, SECOND), None);
    assert!(run(&home, Client::Cursor, "stop", &own, 20 * SECOND).is_some());
    let before = marks_of(&home);

    let said = run(
        &home,
        Client::ClaudeCode,
        "stop",
        &borrowed_stop(),
        20 * SECOND,
    );

    assert_eq!(said, None);
    let after = marks_of(&home);
    assert_eq!(after.handed, before.handed);
    assert_eq!(after.ended, before.ended);
}

#[test]
fn claude_codes_stop_inside_cursor_with_the_door_shut_does_not_end_the_turn() {
    let home = home("");

    let said = run(
        &home,
        Client::ClaudeCode,
        "stop",
        &borrowed_stop(),
        20 * SECOND,
    );

    assert_eq!(said, None);
    assert_eq!(marks_of(&home).ended, None);
}

#[test]
fn the_same_push_queued_twice_by_two_hooks_is_said_once_at_the_stop() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::Cursor, "s1", &task, 0);
    let published = world.shell(Client::Cursor, "s1", "git push", None);
    assert_eq!(world.run(Client::Cursor, "shell", &published, SECOND), None);
    assert_eq!(world.run(Client::Cursor, "shell", &published, SECOND), None);

    let said = text_of(world.stop(Client::Cursor, "s1", 20 * SECOND));

    assert_eq!(said.matches("You pushed").count(), 1, "{said}");
    assert_eq!(said.matches("Then leave").count(), 1, "{said}");
}

#[test]
fn the_same_edit_and_stop_in_another_session_are_not_silenced_by_the_first() {
    let home = home(LET_IN);
    for session in ["s1", "s2"] {
        let edit = json!({ "session_id": session });
        let stop = json!({ "session_id": session, "stop_hook_active": false });
        run(&home, Client::ClaudeCode, "edit", &edit, SECOND);

        assert!(
            run(&home, Client::ClaudeCode, "stop", &stop, 20 * SECOND).is_some(),
            "{session}"
        );
    }
}

fn marks_of(home: &Home) -> marks::Marks {
    Session::of(home.paths.cache(), "s1").marks()
}

#[test]
fn a_push_in_a_session_that_never_wrote_says_nothing_for_every_client() {
    for client in CLIENTS {
        let world = World::new();
        world.task("Ship the export");
        let push = world.shell(client, "s1", "git push", None);

        let shelled = world.run(client, "shell", &push, SECOND);
        let stopped = world.stop(client, "s1", 20 * SECOND);

        assert_eq!(shelled, None, "{client:?} at the shell");
        assert_eq!(stopped, None, "{client:?} at the stop");
    }
}

#[test]
fn a_session_that_writes_after_a_silent_push_is_told_at_its_next_push() {
    let claude = World::new();
    let task = claude.task("Ship the export");
    let push = claude.shell(Client::ClaudeCode, "s1", "git push", None);
    assert_eq!(claude.run(Client::ClaudeCode, "shell", &push, SECOND), None);
    claude.writes_on(Client::ClaudeCode, "s1", &task, 2 * SECOND);
    let told = text_of(claude.run(Client::ClaudeCode, "shell", &push, 3 * SECOND));
    assert!(told.contains("You pushed"), "{told}");

    for client in [Client::Codex, Client::GeminiCli] {
        let world = World::new();
        let task = world.task("Ship the export");
        let push = world.shell(client, "s1", "git push", None);
        assert_eq!(world.run(client, "shell", &push, SECOND), None);
        world.writes_on(client, "s1", &task, 2 * SECOND);
        assert_eq!(world.run(client, "shell", &push, 3 * SECOND), None);

        let told = text_of(world.stop(client, "s1", 20 * SECOND));

        assert_eq!(told.matches("You pushed").count(), 1, "{client:?}: {told}");
    }
}

#[test]
fn a_call_to_a_tool_of_tisty_leaves_the_called_mark_in_every_client_by_the_name_it_sends() {
    let named = |client: Client| match client {
        Client::ClaudeCode | Client::Codex | Client::Qwen | Client::Devin => {
            json!({ "session_id": "s1", "tool_name": "mcp__tisty__workspace_read" })
        }
        Client::Cursor => json!({ "session_id": "s1", "tool_name": "MCP:workspace_read" }),
        Client::GeminiCli | Client::Antigravity => {
            json!({ "session_id": "s1", "tool_name": "mcp_tisty_workspace_read" })
        }
        Client::Copilot => json!({ "session_id": "s1", "toolName": "tisty-workspace_read" }),
        Client::Factory => json!({ "session_id": "s1", "tool_name": "tisty___workspace_read" }),
        Client::OpenCode => json!({ "session_id": "s1", "tool_name": "tisty_workspace_read" }),
    };
    for client in CLIENTS {
        let home = home(LET_IN);
        let other = json!({ "session_id": "s1", "tool_name": "mcp__sereno__workspace_read" });

        assert_eq!(run(&home, client, "tool", &other, SECOND), None);
        assert_eq!(marks_of(&home).called, None, "{client:?} another server");

        assert_eq!(run(&home, client, "tool", &named(client), 2 * SECOND), None);
        assert_eq!(marks_of(&home).called, Some(2 * SECOND), "{client:?}");
    }
}
