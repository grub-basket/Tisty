use serde_json::{Value, json};

use super::*;

fn leaving(heard: Value, tool: Option<&str>) -> Leaving {
    Call::read(heard.to_string().as_bytes()).leaving(tool)
}

fn file(path: &str) -> Leaving {
    Leaving::File(path.to_string())
}

fn command(said: &str) -> Leaving {
    Leaving::Command(said.to_string())
}

#[test]
fn a_file_is_read_from_the_field_each_client_names_it_in() {
    for tool in ["Write", "Create", "write_file", "create"] {
        for (field, expected) in [
            ("file_path", "a/one.md"),
            ("filePath", "a/two.md"),
            ("path", "a/three.md"),
            ("target_file", "a/four.md"),
        ] {
            let heard = json!({ "tool_input": { field: expected, "content": "x" } });
            assert_eq!(leaving(heard, Some(tool)), file(expected), "{tool} {field}");
        }
    }
}

#[test]
fn a_file_with_no_readable_name_leaves_nothing() {
    for input in [
        json!({ "tool_input": { "content": "x" } }),
        json!({ "tool_input": { "file_path": 4 } }),
        json!({ "tool_input": { "file_path": null } }),
        json!({}),
    ] {
        assert_eq!(leaving(input.clone(), Some("Write")), Leaving::Nothing);
    }
}

#[test]
fn a_shell_tool_leaves_the_command_it_was_given() {
    for tool in [
        "Bash",
        "PowerShell",
        "Shell",
        "Execute",
        "run_shell_command",
        "bash",
        "powershell",
        "shell",
    ] {
        let heard = json!({ "tool_input": { "command": "echo x > a.md" } });
        assert_eq!(
            leaving(heard, Some(tool)),
            command("echo x > a.md"),
            "{tool}"
        );
    }
}

#[test]
fn a_command_with_no_tool_named_is_the_one_cursor_hands_over() {
    let heard = json!({ "command": "echo x > a.md", "cwd": "/w" });
    assert_eq!(leaving(heard, None), command("echo x > a.md"));
    assert_eq!(leaving(json!({}), None), Leaving::Nothing);
}

#[test]
fn a_command_at_the_top_is_ignored_when_a_tool_is_named() {
    let heard = json!({ "command": "echo x > a.md" });
    assert_eq!(leaving(heard.clone(), Some("Bash")), Leaving::Nothing);
    assert_eq!(leaving(heard, Some("Write")), Leaving::Nothing);
}

#[test]
fn a_card_asks_only_when_the_agent_started_it_on_its_own() {
    let start = |initiation: Value| json!({ "tool_input": { "initiation": initiation } });
    let tool = Some("mcp__ccd_session__start_session");
    assert_eq!(leaving(start(json!("own_initiative")), tool), Leaving::Card);
    for initiation in [json!("user_asked"), json!("offer"), json!(3), Value::Null] {
        assert_eq!(leaving(start(initiation), tool), Leaving::Nothing);
    }
    assert_eq!(leaving(json!({ "tool_input": {} }), tool), Leaving::Nothing);
    assert_eq!(leaving(json!({}), tool), Leaving::Nothing);
}

#[test]
fn any_other_tool_leaves_nothing() {
    let heard = json!({ "tool_input": {
        "file_path": "a.md", "command": "echo x > a.md", "initiation": "own_initiative"
    } });
    for tool in [
        "Edit",
        "TaskCreate",
        "CronCreate",
        "Task",
        "Read",
        "MultiEdit",
    ] {
        assert_eq!(
            leaving(heard.clone(), Some(tool)),
            Leaving::Nothing,
            "{tool}"
        );
    }
}

#[test]
fn copilot_hands_its_arguments_as_text_or_as_an_object() {
    let as_text = json!({ "toolArgs": json!({ "path": "a/c.md", "command": "ls" }).to_string() });
    let as_object = json!({ "toolArgs": { "path": "a/c.md", "command": "ls" } });
    for heard in [as_text, as_object] {
        assert_eq!(leaving(heard.clone(), Some("create")), file("a/c.md"));
        for tool in ["Bash", "bash", "powershell", "shell"] {
            assert_eq!(leaving(heard.clone(), Some(tool)), command("ls"), "{tool}");
        }
    }
}

#[test]
fn arguments_of_a_wrong_shape_leave_nothing_and_never_panic() {
    for heard in [
        json!({ "tool_input": 4 }),
        json!({ "tool_input": null }),
        json!({ "tool_input": "not json" }),
        json!({ "tool_input": [1, 2] }),
        json!({ "toolArgs": "not json" }),
        json!({ "toolArgs": 7 }),
        json!({ "toolArgs": "[1]" }),
    ] {
        for tool in ["Write", "Bash", "create", "mcp__ccd_session__start_session"] {
            assert_eq!(leaving(heard.clone(), Some(tool)), Leaving::Nothing);
        }
        assert_eq!(leaving(heard.clone(), None), Leaving::Nothing);
        assert_eq!(Call::read(heard.to_string().as_bytes()).cwd(), "");
    }
}

#[test]
fn an_unreadable_payload_leaves_nothing_and_never_panics() {
    for raw in [
        &b""[..],
        b"not json",
        b"[1, 2]",
        b"null",
        b"{",
        b"\xff\xfe\x00",
    ] {
        let call = Call::read(raw);
        assert_eq!(call.leaving(Some("Write")), Leaving::Nothing);
        assert_eq!(call.leaving(Some("Bash")), Leaving::Nothing);
        assert_eq!(call.leaving(None), Leaving::Nothing);
        assert_eq!(call.cwd(), "");
    }
}

#[test]
fn the_folder_it_runs_in_is_the_tools_then_the_clients_then_none() {
    for (heard, expected) in [
        (
            json!({ "tool_input": { "working_directory": "/tool" }, "cwd": "/client" }),
            "/tool",
        ),
        (json!({ "tool_input": {}, "cwd": "/client" }), "/client"),
        (json!({ "cwd": "/client" }), "/client"),
        (
            json!({ "toolArgs": { "working_directory": "/tool" } }),
            "/tool",
        ),
        (json!({ "tool_input": {}, "cwd": 4 }), ""),
        (json!({}), ""),
        (
            json!({ "tool_input": { "dir_path": "/elsewhere" }, "cwd": "/repo" }),
            "/elsewhere",
        ),
        (
            json!({ "tool_input": { "dir_path": "C:\\Users\\a\\Desktop" }, "cwd": "C:\\repo" }),
            "C:\\Users\\a\\Desktop",
        ),
        (
            json!({ "tool_input": { "dir_path": "sub" }, "cwd": "/repo" }),
            "/repo/sub",
        ),
        (
            json!({ "tool_input": { "dir_path": "sub" }, "cwd": "C:\\repo" }),
            "C:\\repo\\sub",
        ),
        (
            json!({ "tool_input": { "dir_path": "." }, "cwd": "/repo" }),
            "/repo",
        ),
        (json!({ "tool_input": { "dir_path": "sub" } }), ""),
        (
            json!({ "tool_input": { "working_directory": "/tool", "dir_path": "/other" }, "cwd": "/client" }),
            "/tool",
        ),
    ] {
        assert_eq!(
            Call::read(heard.to_string().as_bytes()).cwd(),
            expected,
            "{heard}"
        );
    }
}

fn cwd_of(heard: Value) -> String {
    Call::read(heard.to_string().as_bytes()).cwd().to_string()
}

#[test]
fn qwens_directory_is_the_working_folder_of_its_shell_relative_to_the_session_or_absolute() {
    let absolute = if cfg!(windows) { "C:\\other" } else { "/other" };
    assert_eq!(
        cwd_of(json!({ "tool_name": "run_shell_command",
                       "tool_input": { "command": "ls", "directory": "sub" }, "cwd": "/repo" })),
        "/repo/sub"
    );
    assert_eq!(
        cwd_of(json!({ "tool_input": { "directory": absolute }, "cwd": "/repo" })),
        absolute
    );
    assert_eq!(
        cwd_of(json!({ "tool_input": { "directory": "." }, "cwd": "/repo" })),
        "/repo"
    );
    assert_eq!(cwd_of(json!({ "tool_input": { "directory": "sub" } })), "");
}

#[test]
fn a_shell_that_names_both_dir_path_and_directory_keeps_its_command_and_takes_dir_path() {
    let heard = r#"{ "tool_name": "run_shell_command", "tool_input": { "command": "git push", "dir_path": "/a", "directory": "/b" }, "cwd": "/repo" }"#;

    let call = Call::read(heard.as_bytes());

    assert_eq!(call.cwd(), "/a");
    assert_eq!(call.command(), Some("git push"));
    assert_eq!(call.leaving(Some("run_shell_command")), command("git push"));
}

#[test]
fn a_factory_execute_leaves_its_command_and_takes_the_session_cwd() {
    let heard = json!({
        "tool_name": "Execute",
        "tool_input": { "command": "git push", "riskLevel": "low" },
        "cwd": "/work/app",
    });
    assert_eq!(cwd_of(heard.clone()), "/work/app");
    assert_eq!(leaving(heard, Some("Execute")), command("git push"));
}

#[test]
fn a_factory_create_leaves_its_file_path() {
    let heard = json!({ "tool_input": { "file_path": "/w/notes.md", "content": "x" } });

    assert_eq!(leaving(heard, Some("Create")), file("/w/notes.md"));
}

fn patch(said: &str) -> Value {
    json!({ "tool_input": { "command": said } })
}

#[test]
fn a_patch_that_adds_a_file_leaves_the_first_one_it_names() {
    let said = "*** Begin Patch\n*** Update File: src/old.rs\n@@\n-a\n+b\n*** Add File: docs/new.md\n+hi\n*** Add File: docs/other.md\n+yo\n*** End Patch";

    assert_eq!(
        leaving(patch(said), Some("apply_patch")),
        file("docs/new.md")
    );
}

#[test]
fn a_patch_that_only_updates_files_leaves_nothing() {
    for said in [
        "*** Begin Patch\n*** Update File: src/old.rs\n@@\n-a\n+b\n*** End Patch",
        "*** Begin Patch\n*** Delete File: src/old.rs\n*** End Patch",
        "",
        "*** Add File:   \n+x",
    ] {
        assert_eq!(
            leaving(patch(said), Some("apply_patch")),
            Leaving::Nothing,
            "{said}"
        );
    }
    assert_eq!(
        leaving(
            json!({ "tool_input": { "command": 4 } }),
            Some("apply_patch")
        ),
        Leaving::Nothing
    );
    assert_eq!(leaving(json!({}), Some("apply_patch")), Leaving::Nothing);
}

#[test]
fn a_path_in_a_patch_is_read_without_the_space_around_it() {
    let said = "*** Add File:  notes/a b.md  \r\n+x";

    assert_eq!(
        leaving(patch(said), Some("apply_patch")),
        file("notes/a b.md")
    );
}

#[test]
fn antigravity_writes_a_file_through_the_name_it_gives_the_target() {
    let heard = json!({ "toolCall": {
        "name": "write_to_file",
        "args": { "TargetFile": "/w/notes.md", "CodeContent": "x" },
    } });

    assert_eq!(leaving(heard, Some("write_to_file")), file("/w/notes.md"));
}

#[test]
fn antigravity_runs_a_command_with_the_folder_it_names() {
    let heard = json!({ "toolCall": {
        "name": "run_command",
        "args": { "CommandLine": "echo x > a.md", "Cwd": "/w/app" },
    } });

    assert_eq!(
        leaving(heard.clone(), Some("run_command")),
        command("echo x > a.md")
    );
    assert_eq!(Call::read(heard.to_string().as_bytes()).cwd(), "/w/app");
}

#[test]
fn the_arguments_at_the_top_win_over_those_inside_a_tool_call() {
    let heard = json!({
        "tool_input": { "file_path": "top.md" },
        "toolCall": { "args": { "TargetFile": "inner.md" } },
    });

    assert_eq!(leaving(heard, Some("write_to_file")), file("top.md"));
}

#[test]
fn antigravitys_other_tools_leave_nothing_and_calls_of_a_wrong_shape_never_panic() {
    let args = json!({ "TargetFile": "a.md", "CommandLine": "ls" });
    for tool in ["replace_file_content", "view_file"] {
        let heard = json!({ "toolCall": { "name": tool, "args": args } });
        assert_eq!(leaving(heard, Some(tool)), Leaving::Nothing, "{tool}");
    }
    for heard in [
        json!({ "toolCall": 4 }),
        json!({ "toolCall": null }),
        json!({ "toolCall": { "args": 4 } }),
        json!({ "toolCall": { "args": "not json" } }),
    ] {
        assert_eq!(
            leaving(heard.clone(), Some("write_to_file")),
            Leaving::Nothing
        );
        assert_eq!(Call::read(heard.to_string().as_bytes()).cwd(), "");
    }
}

#[test]
fn a_patch_handed_over_under_input_or_patch_still_names_the_file_it_adds() {
    for key in ["input", "patch"] {
        let raw = format!(
            r#"{{"tool_name":"apply_patch","tool_input":{{"{key}":"*** Begin Patch\n*** Add File: notes.md\n+hi\n*** End Patch"}}}}"#
        );
        let call = Call::read(raw.as_bytes());
        assert_eq!(
            call.leaving(Some("apply_patch")),
            Leaving::File("notes.md".into()),
            "{key}"
        );
    }
}

fn read(heard: Value) -> Call {
    Call::read(heard.to_string().as_bytes())
}

#[test]
fn the_task_is_read_from_the_arguments_of_the_call() {
    let id = "01J00000000000000000000001";
    for heard in [
        json!({ "tool_input": { "task": id, "step": "a" } }),
        json!({ "toolArgs": { "task": id } }),
        json!({ "toolArgs": json!({ "task": id }).to_string() }),
        json!({ "toolCall": { "args": { "task": id } } }),
    ] {
        assert_eq!(read(heard.clone()).task(), Some(id), "{heard}");
    }
}

#[test]
fn no_task_is_read_when_the_call_names_none_or_not_text() {
    for heard in [
        json!({}),
        json!({ "tool_input": { "step": "a" } }),
        json!({ "tool_input": { "task": 4 } }),
        json!({ "tool_input": { "task": null } }),
        json!({ "toolArgs": "not json" }),
    ] {
        assert_eq!(read(heard.clone()).task(), None, "{heard}");
    }
}

#[test]
fn the_command_is_read_from_the_arguments_of_the_call() {
    for heard in [
        json!({ "tool_input": { "command": "git push" } }),
        json!({ "toolArgs": { "command": "git push" } }),
        json!({ "toolArgs": json!({ "command": "git push" }).to_string() }),
        json!({ "toolCall": { "args": { "CommandLine": "git push" } } }),
    ] {
        assert_eq!(read(heard.clone()).command(), Some("git push"), "{heard}");
    }
}

#[test]
fn cursor_hands_the_command_over_at_the_top_level() {
    let call = read(json!({ "command": "gh pr create", "cwd": "/repo" }));
    assert_eq!(call.command(), Some("gh pr create"));
}

#[test]
fn a_command_inside_the_arguments_wins_over_the_one_at_the_top() {
    let call = read(json!({
        "command": "ls",
        "tool_input": { "command": "git push" }
    }));
    assert_eq!(call.command(), Some("git push"));
}

#[test]
fn no_command_is_read_when_there_is_none_or_it_is_not_text() {
    for heard in [
        json!({}),
        json!({ "tool_input": { "command": 5 } }),
        json!({ "tool_input": { "file_path": "a.md" } }),
        json!({ "command": 5 }),
    ] {
        assert_eq!(read(heard.clone()).command(), None, "{heard}");
    }
}

#[test]
fn opencodes_write_leaves_its_file_path() {
    let heard = json!({ "tool_input": { "filePath": "/w/notes.md", "content": "x" } });

    assert_eq!(leaving(heard, Some("write")), file("/w/notes.md"));
}

#[test]
fn opencodes_edit_leaves_nothing_because_it_creates_no_file() {
    let heard =
        json!({ "tool_input": { "filePath": "/w/a.rs", "oldString": "a", "newString": "b" } });

    assert_eq!(leaving(heard, Some("edit")), Leaving::Nothing);
}

#[test]
fn opencodes_workdir_is_the_working_folder_of_its_shell_relative_to_the_session_or_absolute() {
    let absolute = if cfg!(windows) { "C:\\other" } else { "/other" };
    assert_eq!(
        cwd_of(json!({ "tool_input": { "command": "ls", "workdir": "sub" }, "cwd": "/repo" })),
        "/repo/sub"
    );
    assert_eq!(
        cwd_of(json!({ "tool_input": { "workdir": absolute }, "cwd": "/repo" })),
        absolute
    );
    assert_eq!(
        cwd_of(json!({ "tool_input": { "workdir": "." }, "cwd": "/repo" })),
        "/repo"
    );
    assert_eq!(
        cwd_of(json!({ "tool_input": { "command": "ls" }, "cwd": "/repo" })),
        "/repo"
    );
}

#[test]
fn opencodes_bash_leaves_its_command() {
    let heard = json!({
        "tool_input": { "command": "git push", "workdir": "sub", "description": "push" },
        "cwd": "/repo",
    });

    assert_eq!(leaving(heard, Some("bash")), command("git push"));
}

#[test]
fn opencodes_apply_patch_that_adds_a_file_leaves_it() {
    let heard = json!({ "tool_input": {
        "patchText": "*** Begin Patch\n*** Add File: hello.txt\n+hi\n*** End Patch"
    } });

    assert_eq!(leaving(heard, Some("apply_patch")), file("hello.txt"));
}

#[test]
fn opencodes_apply_patch_that_only_updates_leaves_nothing() {
    let heard = json!({ "tool_input": {
        "patchText": "*** Begin Patch\n*** Update File: a.txt\n@@\n-a\n+b\n*** End Patch"
    } });

    assert_eq!(leaving(heard, Some("apply_patch")), Leaving::Nothing);
}

#[test]
fn devins_exec_leaves_its_command() {
    let heard = json!({ "tool_input": { "command": "git push" }, "cwd": "/repo" });

    assert_eq!(leaving(heard, Some("exec")), command("git push"));
}

#[test]
fn devins_write_leaves_its_file_whichever_field_names_it() {
    for field in ["file_path", "path"] {
        let heard = json!({ "tool_input": { field: "/w/notes.md", "content": "x" } });

        assert_eq!(
            leaving(heard, Some("write")),
            file("/w/notes.md"),
            "{field}"
        );
    }
}

#[test]
fn devins_exec_without_a_command_leaves_nothing() {
    assert_eq!(
        leaving(json!({ "tool_input": {} }), Some("exec")),
        Leaving::Nothing
    );
}

fn edited(heard: Value) -> Vec<String> {
    Call::read(heard.to_string().as_bytes())
        .edited()
        .into_iter()
        .map(str::to_string)
        .collect()
}

#[test]
fn an_edit_names_its_file_in_the_field_each_client_uses() {
    for field in [
        "file_path",
        "filePath",
        "path",
        "TargetFile",
        "target_file",
        "notebook_path",
    ] {
        let heard = json!({ "tool_input": { field: "/w/a.rs", "content": "x" } });

        assert_eq!(edited(heard), vec!["/w/a.rs"], "{field}");
    }
}

#[test]
fn an_edit_in_the_shape_cursor_hands_over_names_its_file_at_the_top() {
    let heard = json!({ "file_path": "/w/a.rs", "edits": [] });

    assert_eq!(edited(heard), vec!["/w/a.rs"]);
}

#[test]
fn a_patch_names_every_file_it_touches() {
    let patch = "*** Begin Patch\n*** Update File: /w/one.rs\n@@\n-a\n+b\n*** Add File: /w/two.rs\n+x\n*** Delete File: /w/three.rs\n*** Move to: /w/four.rs\n*** End Patch";
    for field in ["command", "input", "patch", "patchText"] {
        let heard = json!({ "tool_input": { field: patch } });

        assert_eq!(
            edited(heard),
            vec!["/w/one.rs", "/w/two.rs", "/w/three.rs", "/w/four.rs"],
            "{field}"
        );
    }
}

#[test]
fn a_patch_with_an_update_and_an_add_names_both() {
    let patch = "*** Begin Patch\n*** Update File: a/one.rs\n@@\n-a\n+b\n*** Add File: b/two.rs\n+x\n*** End Patch";
    let heard = json!({ "tool_input": { "command": patch } });

    assert_eq!(edited(heard), vec!["a/one.rs", "b/two.rs"]);
}

#[test]
fn an_edit_that_names_no_file_names_nothing() {
    for heard in [
        json!({}),
        json!({ "tool_input": {} }),
        json!({ "tool_input": { "content": "x" } }),
        json!({ "tool_input": { "file_path": 4 } }),
        json!({ "tool_input": { "file_path": "  " } }),
        json!({ "tool_input": { "command": "ls\n*** Begin Patch\n*** End Patch" } }),
    ] {
        assert!(edited(heard.clone()).is_empty(), "{heard}");
    }
}

fn made(heard: Value) -> Option<String> {
    created(heard.to_string().as_bytes())
}

#[test]
fn a_task_created_is_found_in_a_claude_code_array_of_text_parts() {
    let inner = json!({ "id": "01TASK", "title": "x" }).to_string();
    let heard = json!({ "tool_response": [{ "type": "text", "text": inner }] });

    assert_eq!(made(heard), Some("01TASK".to_string()));
}

#[test]
fn a_task_created_is_found_in_a_plain_object_and_in_every_response_field() {
    for field in [
        "tool_response",
        "tool_output",
        "toolResult",
        "tool_result",
        "response",
        "result",
    ] {
        let heard = json!({ field: { "id": "01PLAIN" } });
        assert_eq!(made(heard), Some("01PLAIN".to_string()), "{field}");
    }
}

#[test]
fn a_task_created_is_found_in_structured_content_content_and_a_json_string() {
    let structured = json!({ "tool_response": { "structuredContent": { "id": "01S" } } });
    assert_eq!(made(structured), Some("01S".to_string()));

    let content =
        json!({ "tool_response": { "content": [{ "type": "text", "text": "{\"id\":\"01C\"}" }] } });
    assert_eq!(made(content), Some("01C".to_string()));

    let string = json!({ "tool_response": "{\"id\":\"01J\"}" });
    assert_eq!(made(string), Some("01J".to_string()));

    let result = json!({ "tool_response": { "result": { "id": "01R" } } });
    assert_eq!(made(result), Some("01R".to_string()));
}

#[test]
fn the_first_object_with_an_id_wins() {
    let heard = json!({ "tool_response": [{ "id": "01A" }, { "id": "01B" }] });

    assert_eq!(made(heard), Some("01A".to_string()));
}

#[test]
fn a_task_created_is_not_found_without_a_readable_id() {
    for heard in [
        json!({}),
        json!({ "tool_input": { "id": "01IN" } }),
        json!({ "tool_response": null }),
        json!({ "tool_response": "plain words" }),
        json!({ "tool_response": { "id": 4 } }),
        json!({ "tool_response": [{ "type": "text", "text": "no json here" }] }),
    ] {
        assert_eq!(made(heard.clone()), None, "{heard}");
    }
    assert_eq!(created(b"not json"), None);
}

#[test]
fn an_id_nested_deeper_than_four_levels_is_not_followed() {
    let deep = json!({ "tool_response": { "content": { "content": { "content": { "content": { "content": { "id": "01D" } } } } } } });
    assert_eq!(made(deep), None);
    let near =
        json!({ "tool_response": { "content": { "content": { "content": { "id": "01N" } } } } });
    assert_eq!(made(near), Some("01N".to_string()));
}

#[test]
fn an_import_names_its_path_and_nothing_else_does() {
    let at = |action: Option<&str>| {
        let mut input = json!({ "path": "a/one.md" });
        if let Some(action) = action {
            input["action"] = json!(action);
        }
        Call::read(json!({ "tool_input": input }).to_string().as_bytes())
    };

    assert_eq!(at(Some("import_doc")).imported(), Some("a/one.md"));
    assert_eq!(at(Some("attach")).imported(), None);
    assert_eq!(at(Some("export_doc")).imported(), None);
    assert_eq!(at(None).imported(), None);
    let without = json!({ "tool_input": { "action": "import_doc" } });
    assert_eq!(Call::read(without.to_string().as_bytes()).imported(), None);
}

#[test]
fn only_an_answer_that_says_it_is_an_error_is_a_refusal() {
    let refused = |heard: Value| refused(heard.to_string().as_bytes());

    for key in [
        "tool_response",
        "tool_output",
        "toolResult",
        "tool_result",
        "response",
        "result",
    ] {
        assert!(refused(json!({ key: { "isError": true } })), "{key}");
        assert!(!refused(json!({ key: { "isError": false } })), "{key}");
    }
    assert!(!refused(json!({ "tool_response": {} })));
    assert!(!refused(json!({ "tool_response": [{ "isError": true }] })));
    assert!(!refused(json!({ "tool_response": "isError" })));
    assert!(!refused(json!({ "tool_response": { "isError": "true" } })));
    assert!(!refused(json!({})));
    assert!(!super::refused(b"not json"));
    assert!(!super::refused(b""));
}

fn answered_with(heard: Value) -> Answer {
    answer(heard.to_string().as_bytes())
}

#[test]
fn an_answer_is_read_from_the_first_key_a_client_names_it_under() {
    for key in [
        "tool_response",
        "tool_output",
        "toolResult",
        "tool_result",
        "response",
        "result",
    ] {
        let said = answered_with(json!({ key: { "stdout": "hi" } }));

        assert_eq!(
            said,
            Answer {
                failed: false,
                out: Some("hi".into())
            },
            "{key}"
        );
    }
}

#[test]
fn only_the_stdout_of_the_answer_is_kept() {
    let said = answered_with(json!({
        "tool_response": { "stdout": "https://github.com/o/r/pull/1", "stderr": "https://github.com/o/r/pull/2" }
    }));

    assert_eq!(said.out.as_deref(), Some("https://github.com/o/r/pull/1"));
    let plain = answered_with(json!({ "tool_response": "https://github.com/o/r/pull/1" }));
    assert_eq!(plain, Answer::default());
    let stderr = answered_with(json!({ "tool_response": { "stderr": "x" } }));
    assert_eq!(stderr.out, None);
}

#[test]
fn an_answer_that_says_it_failed_is_failed() {
    for said in [
        json!({ "isError": true }),
        json!({ "interrupted": true }),
        json!({ "exit_code": 1 }),
        json!({ "exitCode": 2 }),
        json!({ "exit": -1 }),
        json!({ "resultType": "failure" }),
        json!({ "resultType": "denied" }),
        json!({ "resultType": "rejected" }),
        json!({ "error": "boom" }),
        json!({ "error": { "code": 1 } }),
    ] {
        assert!(
            answered_with(json!({ "tool_response": said.clone() })).failed,
            "{said}"
        );
    }
}

#[test]
fn an_answer_that_went_well_is_not_failed() {
    for said in [
        json!({ "stdout": "x" }),
        json!({ "isError": false, "interrupted": false }),
        json!({ "exit_code": 0 }),
        json!({ "resultType": "success" }),
        json!({ "error": "" }),
        json!({ "error": "  " }),
        json!({ "error": null }),
        json!({ "error": false }),
    ] {
        assert!(
            !answered_with(json!({ "tool_response": said.clone() })).failed,
            "{said}"
        );
    }
}

#[test]
fn no_answer_or_bytes_that_are_not_json_read_as_nothing() {
    assert_eq!(
        answered_with(json!({ "tool_name": "Bash" })),
        Answer::default()
    );
    assert_eq!(answer(b"not json"), Answer::default());
    assert_eq!(answer(b""), Answer::default());
}

#[test]
fn antigravity_writes_a_file_through_the_new_write_file_and_its_path() {
    let heard = json!({ "toolCall": {
        "name": "write_file",
        "args": { "Path": "/w/notes.md", "Content": "x" },
    } });

    assert_eq!(leaving(heard, Some("write_file")), file("/w/notes.md"));
}

#[test]
fn antigravity_edits_a_file_through_edit_file_and_its_path() {
    let heard = json!({ "toolCall": {
        "name": "edit_file",
        "args": { "Path": "/w/notes.md", "Target": "a", "Replacement": "b" },
    } });

    assert_eq!(read(heard.clone()).edited(), vec!["/w/notes.md"]);
}

#[test]
fn antigravity_still_writes_a_file_through_the_old_name_of_the_target() {
    let heard = json!({ "toolCall": {
        "name": "write_to_file",
        "args": { "TargetFile": "/w/old.md", "CodeContent": "x" },
    } });

    assert_eq!(leaving(heard, Some("write_to_file")), file("/w/old.md"));
}

#[test]
fn antigravity_runs_a_command_through_run_command_as_before() {
    let heard = json!({ "toolCall": {
        "name": "run_command",
        "args": { "CommandLine": "echo x > a.md" },
    } });

    assert_eq!(
        leaving(heard, Some("run_command")),
        command("echo x > a.md")
    );
}

#[test]
fn the_task_of_a_call_mcp_tool_is_read_from_its_arguments_as_an_object_or_as_text() {
    let mcp = |arguments: Value| {
        json!({
            "cwd": "/w/app",
            "toolCall": { "name": "call_mcp_tool", "args": {
                "ServerName": "tisty",
                "ToolName": "task_note",
                "Arguments": arguments,
            } },
        })
    };
    for arguments in [
        json!({ "task": "X", "note": "n" }),
        json!(json!({ "task": "X", "note": "n" }).to_string()),
    ] {
        let call = read(mcp(arguments.clone()));

        assert_eq!(call.task(), Some("X"), "{arguments}");
        assert_eq!(call.cwd(), "/w/app", "{arguments}");
    }
}

#[test]
fn the_arguments_of_a_call_mcp_tool_hold_its_own_file_and_command() {
    let heard = json!({ "toolCall": { "name": "call_mcp_tool", "args": {
        "ServerName": "tisty",
        "ToolName": "file_transfer",
        "Arguments": { "path": "/w/in.md", "command": "x" },
    } } });

    assert_eq!(leaving(heard, Some("write_file")), file("/w/in.md"));
}

#[test]
fn a_call_mcp_tool_with_arguments_of_a_wrong_shape_reads_no_task_and_never_panics() {
    for arguments in [
        json!("not json"),
        json!(4),
        json!(null),
        json!([]),
        json!({ "task": 4 }),
        json!({}),
    ] {
        let heard = json!({ "toolCall": { "name": "call_mcp_tool", "args": {
            "ServerName": "tisty", "ToolName": "task_note", "Arguments": arguments,
        } } });

        assert_eq!(read(heard.clone()).task(), None, "{heard}");
    }
    for heard in [
        json!({ "toolCall": { "name": "call_mcp_tool" } }),
        json!({ "toolCall": { "name": "call_mcp_tool", "args": "not json" } }),
        json!({ "toolCall": { "name": "call_mcp_tool", "args": 4 } }),
    ] {
        assert_eq!(read(heard.clone()).task(), None, "{heard}");
    }
}

#[test]
fn the_old_mcp_names_of_antigravity_still_read_the_task_from_their_plain_arguments() {
    let heard = json!({ "toolCall": { "name": "mcp_tisty_task_note", "args": { "task": "X" } } });

    assert_eq!(read(heard).task(), Some("X"));
}

fn noted(record: Value) -> Call {
    read(json!({ "tool_name": "mcp__tisty__task_note", "tool_input": { "record": record } }))
}

#[test]
fn a_records_repo_is_read_from_its_url_before_its_own_repo() {
    let call = noted(json!({
        "kind": "pr", "url": "https://github.com/o/r/pull/9", "repo": "github.com/x/y",
    }));
    assert_eq!(call.record_repo().as_deref(), Some("github.com/o/r"));
}

#[test]
fn a_records_repo_is_read_from_the_repo_it_names_normalized() {
    let plain = noted(json!({ "kind": "pr", "repo": "github.com/o/r", "branch": "b" }));
    assert_eq!(plain.record_repo().as_deref(), Some("github.com/o/r"));
    let written = noted(json!({ "kind": "pr", "repo": "https://GitHub.com/O/R.git" }));
    assert_eq!(written.record_repo().as_deref(), Some("github.com/o/r"));
}

#[test]
fn a_record_sent_as_json_text_is_read_too() {
    let text = json!({ "kind": "pr", "repo": "github.com/o/r" }).to_string();
    assert_eq!(
        noted(Value::String(text)).record_repo().as_deref(),
        Some("github.com/o/r")
    );
}

#[test]
fn a_record_naming_no_valid_repo_names_none() {
    assert_eq!(
        noted(json!({ "kind": "pr", "branch": "b" })).record_repo(),
        None
    );
    assert_eq!(noted(json!({ "repo": "not a repo" })).record_repo(), None);
    assert_eq!(
        noted(json!({ "url": "https://example.com/x" })).record_repo(),
        None
    );
    assert_eq!(noted(json!({ "repo": 7 })).record_repo(), None);
    assert_eq!(noted(Value::String("not json".into())).record_repo(), None);
    assert_eq!(noted(json!(["pr"])).record_repo(), None);
    let none = read(json!({ "tool_name": "mcp__tisty__task_note", "tool_input": {} }));
    assert_eq!(none.record_repo(), None);
}

#[test]
fn a_call_names_where_it_landed_by_a_branch_or_a_pr() {
    for heard in [
        json!({ "tool_input": { "branch": "feat/x" } }),
        json!({ "tool_input": { "pr": "https://github.com/a/b/pull/1" } }),
        json!({ "toolArgs": { "branch": "feat/x" } }),
        json!({ "toolArgs": json!({ "pr": "#4" }).to_string() }),
        json!({ "toolArgs": json!({ "branch": "feat/x" }).to_string() }),
    ] {
        assert!(read(heard.clone()).names_where_it_landed(), "{heard}");
    }
}

#[test]
fn a_call_names_no_landing_when_branch_and_pr_are_absent_blank_or_not_text() {
    for heard in [
        json!({}),
        json!({ "tool_input": { "task": "a" } }),
        json!({ "tool_input": { "branch": "" } }),
        json!({ "tool_input": { "branch": "  ", "pr": " " } }),
        json!({ "tool_input": { "branch": null, "pr": 4 } }),
        json!({ "toolArgs": json!({ "branch": " " }).to_string() }),
    ] {
        assert!(!read(heard.clone()).names_where_it_landed(), "{heard}");
    }
}
