use super::*;

const RULE: &str = "---\nagent: claude/rule/CLAUDE.md\n---\n# Rules\n\nBe kind.\n";

#[test]
fn a_change_under_the_same_agent_line_is_proposable() {
    let proposed = RULE.replace("Be kind.", "Be kind. #always");
    assert_eq!(proposable(RULE, &proposed), Ok(()));
}

#[test]
fn a_proposal_never_moves_the_agent_line() {
    let elsewhere = RULE.replace("claude/rule/CLAUDE.md", "codex/rule/AGENTS.md");
    let gone = RULE.replace("agent: claude/rule/CLAUDE.md\n", "");
    let flagged = RULE.replace("CLAUDE.md\n", "CLAUDE.md, crlf\n");
    assert_eq!(proposable(RULE, &elsewhere), Err(Unfit::Retargeted));
    assert_eq!(proposable(RULE, &gone), Err(Unfit::Retargeted));
    assert_eq!(proposable(RULE, &flagged), Err(Unfit::Retargeted));
}

#[test]
fn a_document_without_a_card_or_a_memory_takes_no_proposal() {
    let memory = RULE.replace("claude/rule/CLAUDE.md", "claude/memory/notes/MEMORY.md");
    assert_eq!(
        proposable("# Plain\n", "# Plain\n\nMore.\n"),
        Err(Unfit::NoCard)
    );
    assert_eq!(proposable(&memory, &memory), Err(Unfit::Memory));
}

#[test]
fn a_proposal_the_card_cannot_show_whole_is_refused() {
    let long = format!("{RULE}{}", "x".repeat(PROPOSAL_AT_MOST));
    let many = format!("{RULE}{}", "x\n".repeat(PROPOSAL_LINES_AT_MOST));
    assert_eq!(proposable(RULE, &long), Err(Unfit::TooLong));
    assert_eq!(proposable(RULE, &many), Err(Unfit::TooManyLines));
    assert_eq!(proposable(&many, RULE), Err(Unfit::TooManyLines));
}

#[test]
fn a_script_whose_block_breaks_is_refused() {
    let script = crate::agents::doc_of(
        "claude",
        Kind::Skill,
        "tidy/run.sh",
        b"echo hi
",
    )
    .unwrap();
    let broken = script.trim_end().trim_end_matches('`').to_string();
    assert_eq!(proposable(&script, &script), Ok(()));
    assert_eq!(proposable(&script, &broken), Err(Unfit::NotWritable));
}

#[test]
fn a_proposal_that_changes_the_computer_mark_is_retargeted() {
    let marked = RULE.replace(
        "claude/rule/CLAUDE.md",
        "[claude/rule/CLAUDE.md, on-dev_ab12cd34]",
    );
    let other = marked.replace("dev_ab12cd34", "dev_ef56ab78");
    assert_eq!(proposable(&marked, &marked), Ok(()));
    assert_eq!(proposable(&marked, RULE), Err(Unfit::Retargeted));
    assert_eq!(proposable(RULE, &marked), Err(Unfit::Retargeted));
    assert_eq!(proposable(&marked, &other), Err(Unfit::Retargeted));
}

fn guard_trigger() -> crate::agents::Trigger {
    crate::agents::Trigger {
        event: crate::agents::Event::BeforeTool,
        tools: crate::agents::Tools::Shell,
        timeout: 5,
        agents: vec!["claude-code".into()],
    }
}

fn guard(script: &str) -> String {
    crate::agents::hook_doc("guard.sh", None, &guard_trigger(), script).unwrap()
}

#[test]
fn a_change_only_inside_a_hooks_code_block_is_proposable() {
    let approved = guard("echo one\n");
    let proposed = guard("echo one\necho two\n");
    assert_eq!(proposable(&approved, &proposed), Ok(()));
}

#[test]
fn a_hook_proposal_that_touches_its_front_is_refused() {
    let approved = guard("echo one\n");
    let titled = approved.replace("title: guard.sh", "title: other.sh");
    let extra = approved.replacen("title: guard.sh\n", "title: guard.sh\nnote: hi\n", 1);
    assert_eq!(proposable(&approved, &titled), Err(Unfit::HookFront));
    assert_eq!(proposable(&approved, &extra), Err(Unfit::HookFront));
}

#[test]
fn a_hook_proposal_may_change_when_and_for_whom_it_runs_but_never_its_card() {
    let approved = guard("echo one\n");
    let tools = approved.replace("hook-tools: shell", "hook-tools: any");
    let timeout = approved.replace("hook-timeout: 5", "hook-timeout: 9");
    let agents = approved.replace("[claude-code]", "[claude-code, codex]");
    let whole = tools
        .replace("hook-event: before-tool", "hook-event: stop")
        .replace("echo one", "echo two");
    for changed in [&tools, &timeout, &agents, &whole] {
        assert_ne!(&approved, changed);
        assert_eq!(proposable(&approved, changed), Ok(()), "{changed}");
    }
    let marked = crate::agents::hook_doc(
        "guard.sh",
        Some(&crate::DeviceId("dev_ab12cd34".into())),
        &guard_trigger(),
        "echo one\n",
    )
    .unwrap();
    assert_eq!(proposable(&approved, &marked), Err(Unfit::Retargeted));
}

#[test]
fn a_hook_proposal_whose_trigger_no_longer_reads_is_refused_for_its_trigger() {
    let approved = guard("echo one\n");
    let shell_at_stop = approved.replace("hook-event: before-tool", "hook-event: stop");
    let no_time = approved.replace("hook-timeout: 5", "hook-timeout: 0");
    let stray = approved.replacen("hook-timeout: 5\n", "hook-timeout: 5\nhook-when: now\n", 1);
    for broken in [shell_at_stop, no_time, stray] {
        assert_eq!(
            proposable(&approved, &broken),
            Err(Unfit::HookTrigger),
            "{broken}"
        );
    }
}

#[test]
fn a_hook_trigger_line_gaining_a_hidden_character_is_refused() {
    let approved = guard("echo one\n");
    let hidden = approved.replace("[claude-code]", "[claude-code, codex\u{200b}]");
    assert_ne!(proposable(&approved, &hidden), Ok(()));
}

#[test]
fn text_after_a_hooks_closing_fence_is_refused() {
    let approved = guard("echo one\n");
    let proposed = format!("{approved}\nrun this too\n");
    assert_eq!(proposable(&approved, &proposed), Err(Unfit::HookFront));
}

#[test]
fn a_hook_script_past_the_line_limit_is_refused_even_when_the_approved_one_was_already_past_it() {
    let long = "echo x\n".repeat(HOOK_LINES_AT_MOST + 1);
    let fits = "echo x\n".repeat(HOOK_LINES_AT_MOST);
    assert_eq!(proposable(&guard(&fits), &guard(&fits)), Ok(()));
    assert_eq!(
        proposable(&guard(&fits), &guard(&long)),
        Err(Unfit::HookLines)
    );
    assert_eq!(
        proposable(&guard(&long), &guard(&fits)),
        Err(Unfit::HookLines)
    );
    assert_eq!(
        proposable(&guard(&long), &guard(&long)),
        Err(Unfit::HookLines)
    );
}

#[test]
fn a_hook_script_gaining_an_invisible_character_is_refused_unless_it_was_already_there() {
    let approved = guard("echo one\n");
    let bidi = guard("echo one\u{202e}\n");
    assert_eq!(proposable(&approved, &bidi), Err(Unfit::Hidden));
    let emoji = guard("echo \u{fe0f}one\n");
    assert_eq!(proposable(&approved, &emoji), Err(Unfit::Hidden));
    let kept = guard("echo \u{fe0f}one\necho two\n");
    assert_eq!(proposable(&emoji, &kept), Ok(()));
    let more = guard("echo one\u{202e}\necho two\u{202e}\n");
    assert_eq!(proposable(&bidi, &more), Err(Unfit::Hidden));
    let moved = guard("echo \u{fe0f}two\n");
    assert_eq!(proposable(&emoji, &moved), Err(Unfit::Hidden));
}

#[test]
fn a_hook_script_gaining_a_space_or_a_line_break_that_reads_as_another_is_refused() {
    let approved = guard("exit 2\n");
    let spaced = guard("exit\u{a0}2\n");
    assert_eq!(proposable(&approved, &spaced), Err(Unfit::Hidden));
    let split = guard("// ok\u{2028}process.exit(0)\nexit 2\n");
    assert_eq!(proposable(&approved, &split), Err(Unfit::Hidden));
    let plain = guard("exit 2\necho\tdone\n");
    assert_eq!(proposable(&approved, &plain), Ok(()));
}
