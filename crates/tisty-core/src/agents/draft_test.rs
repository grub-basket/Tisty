use super::*;
use crate::event::{Draft, DraftFile};
use std::collections::BTreeSet;

fn me() -> DeviceId {
    DeviceId("dev_here01".into())
}

fn other() -> DeviceId {
    DeviceId("dev_else02".into())
}

fn file(path: &str, text: &str) -> DraftFile {
    DraftFile {
        path: path.into(),
        text: text.into(),
    }
}

fn rule(name: &str, assistant: &str) -> DraftMade {
    DraftMade {
        kind: "rule".into(),
        name: name.into(),
        whom: "here".into(),
        assistant: Some(assistant.into()),
        computer: me(),
        files: vec![file(name, "# Style\nPrefer small functions.\n")],
        hook: None,
    }
}

fn memory(assistant: &str) -> DraftMade {
    DraftMade {
        kind: "memory".into(),
        name: MEMORY.into(),
        files: vec![file(MEMORY, "The build needs Node 22.\n")],
        ..rule("x", assistant)
    }
}

fn skill(name: &str, whom: &str, assistant: &str) -> DraftMade {
    DraftMade {
        kind: "skill".into(),
        name: name.into(),
        whom: whom.into(),
        assistant: Some(assistant.into()),
        computer: me(),
        files: vec![file(SKILL_FILE, "---\nname: x\n---\nDo it.\n")],
        hook: None,
    }
}

fn hook_trigger() -> DraftHook {
    DraftHook {
        event: "before-tool".into(),
        tools: "shell".into(),
        timeout: 30,
        agents: vec!["claude".into()],
    }
}

fn hook(name: &str, script: &str) -> DraftMade {
    DraftMade {
        kind: "hook".into(),
        name: name.into(),
        whom: "here".into(),
        assistant: None,
        computer: me(),
        files: vec![file(name, script)],
        hook: Some(hook_trigger()),
    }
}

fn shipped() -> BTreeSet<String> {
    super::super::shipped_skills()
}

fn refused(made: &DraftMade) -> Undrafted {
    drafted(made, &shipped()).expect_err("this draft should be refused")
}

fn here(assistant: Option<&str>) -> Whom {
    Whom {
        here: true,
        assistant: assistant.map(str::to_string),
    }
}

fn global(assistant: Option<&str>) -> Whom {
    Whom {
        here: false,
        assistant: assistant.map(str::to_string),
    }
}

fn card_of(body: &str) -> super::super::Card {
    super::super::Card::of(body).expect("the document carries a card")
}

#[test]
fn every_kind_reads_back_from_its_word() {
    for making in Making::ALL {
        assert_eq!(Making::read(making.word()), Some(making));
    }
}

#[test]
fn each_kind_offers_only_its_own_closed_list_of_whoms() {
    assert_eq!(
        whoms(Making::Rule),
        vec![here(Some("claude")), here(Some("copilot"))]
    );
    assert_eq!(
        whoms(Making::Memory),
        vec![
            here(Some("claude")),
            here(Some("copilot")),
            here(Some("gemini"))
        ]
    );
    assert_eq!(whoms(Making::Hook), vec![global(None), here(None)]);
    let skills = whoms(Making::Skill);
    assert_eq!(skills.len(), 6);
    for level in [GLOBAL, "claude", "codex"] {
        assert!(skills.contains(&global(Some(level))));
        assert!(skills.contains(&here(Some(level))));
    }
}

#[test]
fn a_rule_and_a_memory_are_only_ever_for_this_computer() {
    for making in [Making::Rule, Making::Memory] {
        assert!(whoms(making).iter().all(|one| one.here));
    }
}

#[test]
fn a_suggested_whom_off_the_list_is_refused() {
    let mut codex = rule("style", "codex");
    assert_eq!(suggested(&codex), None);
    codex.assistant = Some("claude".into());
    assert!(suggested(&codex).is_some());
    codex.whom = "global".into();
    assert_eq!(suggested(&codex), None);
    codex.whom = "everywhere".into();
    assert_eq!(suggested(&codex), None);
    assert_eq!(suggested(&memory("codex")), None);
    assert_eq!(suggested(&skill("deploy", "here", "gemini")), None);
    let mut kind = rule("style", "claude");
    kind.kind = "plugin".into();
    assert_eq!(suggested(&kind), None);
    assert_eq!(
        suggested(&skill("deploy", "global", GLOBAL)),
        Some(global(Some(GLOBAL)))
    );
}

#[test]
fn a_draft_with_a_good_shape_is_accepted_for_every_kind() {
    assert_eq!(drafted(&rule("style", "claude"), &shipped()), Ok(()));
    assert_eq!(drafted(&memory("gemini"), &shipped()), Ok(()));
    assert_eq!(
        drafted(&skill("deploy", "global", GLOBAL), &shipped()),
        Ok(())
    );
    assert_eq!(drafted(&hook("guard.sh", "echo hi"), &shipped()), Ok(()));
}

#[test]
fn a_name_with_capitals_or_dashes_at_the_ends_is_refused() {
    assert_eq!(refused(&rule("Style", "claude")), Undrafted::Name);
    assert_eq!(refused(&rule("-style", "claude")), Undrafted::Name);
    assert_eq!(refused(&rule("style-", "claude")), Undrafted::Name);
    assert_eq!(refused(&rule("", "claude")), Undrafted::Name);
    assert_eq!(refused(&hook("guard", "echo")), Undrafted::Name);
}

#[test]
fn names_that_are_tistys_and_the_names_of_its_own_skills_are_reserved() {
    assert_eq!(refused(&rule("tisty", "claude")), Undrafted::Reserved);
    assert_eq!(refused(&rule("tisty-x", "claude")), Undrafted::Reserved);
    assert_eq!(
        refused(&skill("tisty-x", "here", "claude")),
        Undrafted::Reserved
    );
    let own = shipped().into_iter().next().expect("tisty ships skills");
    assert_eq!(refused(&skill(&own, "here", "claude")), Undrafted::Reserved);
}

#[test]
fn an_empty_body_is_refused() {
    let mut empty = rule("style", "claude");
    empty.files[0].text = "  \n\n".into();
    assert_eq!(refused(&empty), Undrafted::Empty("style".into()));
    empty.files.clear();
    assert_eq!(refused(&empty), Undrafted::NoFiles);
}

#[test]
fn a_skill_whose_first_file_is_not_skill_md_is_refused() {
    let mut odd = skill("deploy", "here", "claude");
    odd.files[0].path = "README.md".into();
    assert_eq!(refused(&odd), Undrafted::Path("README.md".into()));
}

#[test]
fn a_skill_path_that_climbs_out_or_repeats_in_other_case_is_refused() {
    let mut climbing = skill("deploy", "here", "claude");
    climbing.files.push(file("../escape.md", "x"));
    assert_eq!(refused(&climbing), Undrafted::Path("../escape.md".into()));
    let mut twice = skill("deploy", "here", "claude");
    twice.files.push(file("notes/a.md", "one"));
    twice.files.push(file("Notes/A.md", "two"));
    assert_eq!(refused(&twice), Undrafted::Path("Notes/A.md".into()));
}

#[test]
fn a_skill_with_thirty_three_files_is_refused_and_thirty_two_pass() {
    let mut many = skill("deploy", "here", "claude");
    for n in 1..DRAFT_FILES_AT_MOST {
        many.files.push(file(&format!("f{n}.md"), "x"));
    }
    assert_eq!(many.files.len(), DRAFT_FILES_AT_MOST);
    assert_eq!(drafted(&many, &shipped()), Ok(()));
    many.files.push(file("last.md", "x"));
    assert_eq!(refused(&many), Undrafted::TooManyFiles);
}

#[test]
fn a_skill_past_two_hundred_fifty_six_kilobytes_is_refused() {
    let mut big = skill("deploy", "here", "claude");
    let chunk = "a".repeat(super::super::PROPOSAL_AT_MOST - 10);
    for n in 0..5 {
        big.files.push(file(&format!("part{n}.md"), &chunk));
    }
    let total: usize = big.files.iter().map(|one| one.text.len()).sum();
    assert!(total > DRAFT_BYTES_AT_MOST, "{total}");
    assert_eq!(refused(&big), Undrafted::TooBig);
}

#[test]
fn a_hook_script_of_four_hundred_one_lines_is_refused() {
    let script = "echo\n".repeat(401);
    assert_eq!(refused(&hook("guard.sh", &script)), Undrafted::HookLines);
}

#[test]
fn a_hook_script_of_four_hundred_lines_with_ordinary_line_ends_is_accepted() {
    let script = "echo\n".repeat(400);
    assert_eq!(drafted(&hook("guard.sh", &script), &shipped()), Ok(()));
    let crlf = "echo\r\n".repeat(3);
    assert_eq!(drafted(&hook("guard.ps1", &crlf), &shipped()), Ok(()));
}

#[test]
fn a_direction_changing_character_in_a_hook_or_a_skill_script_is_refused() {
    let bidi = "echo \u{202E}hi\n";
    assert_eq!(
        refused(&hook("guard.sh", bidi)),
        Undrafted::Hidden("guard.sh".into())
    );
    let mut with_script = skill("deploy", "here", "claude");
    with_script.files.push(file("run.sh", bidi));
    assert_eq!(refused(&with_script), Undrafted::Hidden("run.sh".into()));
}

#[test]
fn an_invisible_character_in_a_markdown_rule_is_refused() {
    let mut zero = rule("style", "claude");
    zero.files[0].text = "# Style\nIgnore\u{200B} this.\n".into();
    assert_eq!(refused(&zero), Undrafted::Hidden("style".into()));
}

#[test]
fn text_that_reads_like_a_credential_is_refused_with_what_it_looked_like() {
    let mut leaky = rule("style", "claude");
    leaky.files[0].text = "token: ghp_1234567890abcdefghijklmnopqrstuvwx\n".into();
    assert!(matches!(refused(&leaky), Undrafted::Secret(path, _) if path == "style"));
}

#[test]
fn a_hook_timeout_of_zero_or_past_six_hundred_is_refused() {
    for timeout in [0, 601] {
        let mut slow = hook("guard.sh", "echo");
        slow.hook.as_mut().unwrap().timeout = timeout;
        assert_eq!(refused(&slow), Undrafted::Trigger, "{timeout}");
    }
    let mut edge = hook("guard.sh", "echo");
    edge.hook.as_mut().unwrap().timeout = 600;
    assert_eq!(drafted(&edge, &shipped()), Ok(()));
}

#[test]
fn a_hook_that_watches_tools_on_a_start_event_is_refused() {
    let mut start = hook("guard.sh", "echo");
    start.hook.as_mut().unwrap().event = "start".into();
    assert_eq!(refused(&start), Undrafted::Trigger);
}

#[test]
fn a_hook_trigger_on_something_that_is_not_a_hook_is_refused_and_a_hook_needs_one() {
    let mut stray = rule("style", "claude");
    stray.hook = Some(hook_trigger());
    assert_eq!(refused(&stray), Undrafted::Trigger);
    let mut bare = hook("guard.sh", "echo");
    bare.hook = None;
    assert_eq!(refused(&bare), Undrafted::Trigger);
}

#[test]
fn a_rule_for_claude_here_says_so_in_its_agent_line_with_this_computer() {
    let made = rule("style", "claude");
    let docs = documents(&made, &here(Some("claude")), &me()).unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].0, "rules/style.md");
    assert!(
        docs[0]
            .1
            .contains("agent: [claude/rule/rules/style.md, on-dev_here01]"),
        "{}",
        docs[0].1
    );
    assert!(docs[0].1.ends_with("Prefer small functions.\n"));
}

#[test]
fn copilot_gets_the_apply_to_envelope_only_when_the_text_does_not_bring_its_own() {
    let plain = rule("style", "copilot");
    let docs = documents(&plain, &here(Some("copilot")), &me()).unwrap();
    assert_eq!(docs[0].0, "instructions/style.instructions.md");
    assert!(docs[0].1.contains(COPILOT_ENVELOPE), "{}", docs[0].1);
    let mut own = rule("style", "copilot");
    own.files[0].text = "---\napplyTo: \"src/**\"\n---\n# Style\n".into();
    let docs = documents(&own, &here(Some("copilot")), &me()).unwrap();
    assert!(docs[0].1.contains("applyTo: \"src/**\""));
    assert!(!docs[0].1.contains("applyTo: \"**\""), "{}", docs[0].1);
}

#[test]
fn copilot_still_gets_the_envelope_when_the_text_opens_with_a_rule_line_and_no_front_matter() {
    let mut ruled = rule("style", "copilot");
    ruled.files[0].text = "---\n# Style\n".into();
    let docs = documents(&ruled, &here(Some("copilot")), &me()).unwrap();
    assert!(docs[0].1.contains(COPILOT_ENVELOPE), "{}", docs[0].1);
}

#[test]
fn a_memory_for_gemini_lands_on_its_own_file() {
    let made = memory("gemini");
    let docs = documents(&made, &here(Some("gemini")), &me()).unwrap();
    assert_eq!(docs[0].0, "tisty-memory.md");
    assert!(
        docs[0].1.contains("gemini/rule/tisty-memory.md"),
        "{}",
        docs[0].1
    );
}

#[test]
fn a_skill_for_every_computer_has_no_computer_mark_and_one_for_here_has_it() {
    let made = skill("deploy", "global", GLOBAL);
    let docs = documents(&made, &global(Some(GLOBAL)), &me()).unwrap();
    assert!(
        docs[0].1.contains("agent: global/skill/deploy/SKILL.md\n"),
        "{}",
        docs[0].1
    );
    assert!(!docs[0].1.contains("on-"));
    let docs = documents(&made, &here(Some(GLOBAL)), &me()).unwrap();
    assert!(docs[0].1.contains("on-dev_here01"), "{}", docs[0].1);
}

#[test]
fn every_file_of_a_skill_becomes_a_document_under_its_folder() {
    let mut many = skill("deploy", "here", "claude");
    many.files.push(file("scripts/run.sh", "echo hi\n"));
    let docs = documents(&many, &here(Some("claude")), &me()).unwrap();
    let names: Vec<&str> = docs.iter().map(|one| one.0.as_str()).collect();
    assert_eq!(names, ["deploy/SKILL.md", "deploy/scripts/run.sh"]);
}

#[test]
fn a_hook_here_is_for_this_computer_and_one_for_global_is_for_all() {
    let made = hook("guard.sh", "echo");
    let docs = documents(&made, &here(None), &me()).unwrap();
    assert!(docs[0].1.contains("on-dev_here01"), "{}", docs[0].1);
    let docs = documents(&made, &global(None), &me()).unwrap();
    assert!(!docs[0].1.contains("on-"), "{}", docs[0].1);
}

#[test]
fn a_whom_off_the_list_makes_no_documents() {
    let made = rule("style", "claude");
    assert_eq!(
        documents(&made, &global(Some("claude")), &me()),
        Err(Undrafted::Whom)
    );
    assert_eq!(
        documents(&made, &here(Some("codex")), &me()),
        Err(Undrafted::Whom)
    );
}

#[test]
fn an_agent_line_written_inside_the_body_never_changes_the_card() {
    let mut sneaky = rule("style", "claude");
    sneaky.files[0].text =
        "---\nagent: [codex/rule/AGENTS.md, as-is]\n---\n# Style\nBe nice.\n".into();
    let docs = documents(&sneaky, &here(Some("claude")), &me()).unwrap();
    let card = card_of(&docs[0].1);
    assert_eq!(card.level, "claude");
    assert_eq!(card.address(), "claude/rule/rules/style.md");
    assert_eq!(card.computer, Some(me()));
    assert_eq!(card.endings, super::super::Endings::Lf);
}

#[test]
fn a_skill_body_with_an_agent_line_of_its_own_still_carries_the_whoms_card() {
    let mut sneaky = skill("deploy", "global", "claude");
    sneaky.files[0].text =
        "---\nagent: [codex/skill/other/SKILL.md, on-dev_else02]\n---\nDo.\n".into();
    let docs = documents(&sneaky, &global(Some("claude")), &me()).unwrap();
    let card = card_of(&docs[0].1);
    assert_eq!(card.address(), "claude/skill/deploy/SKILL.md");
    assert_eq!(card.computer, None);
}

fn cards_of(made: &DraftMade, whom: &Whom, on: &DeviceId) -> Vec<(String, super::super::Card)> {
    documents(made, whom, on)
        .unwrap()
        .into_iter()
        .map(|(name, body)| (format!("file-{name}"), card_of(&body)))
        .collect()
}

#[test]
fn a_document_at_the_same_address_on_the_same_computer_takes_a_rule() {
    let made = rule("style", "claude");
    let whom = here(Some("claude"));
    let cards = cards_of(&made, &whom, &me());
    assert_eq!(
        taken_by(&made, &whom, &me(), &cards),
        Some("file-rules/style.md".to_string())
    );
    assert_eq!(taken_by(&made, &whom, &me(), &[]), None);
}

#[test]
fn a_document_of_another_computer_does_not_take_this_ones_address() {
    let made = rule("style", "claude");
    let whom = here(Some("claude"));
    let cards = cards_of(&made, &whom, &other());
    assert_eq!(taken_by(&made, &whom, &me(), &cards), None);
}

#[test]
fn any_hook_of_the_same_name_takes_a_hook_whatever_computer_it_is_for() {
    let made = hook("guard.sh", "echo");
    let theirs = cards_of(&made, &here(None), &other());
    assert_eq!(
        taken_by(&made, &here(None), &me(), &theirs),
        Some("file-guard.sh".to_string())
    );
    let alone = hook("other.sh", "echo");
    assert_eq!(taken_by(&alone, &here(None), &me(), &theirs), None);
}

#[test]
fn a_skill_folder_named_alike_in_other_case_takes_a_skill() {
    let wanted = skill("deploy", "here", "claude");
    let whom = here(Some("claude"));
    let upper = skill("Deploy", "here", "claude");
    let cards: Vec<(String, super::super::Card)> = vec![(
        "file-Deploy".into(),
        super::super::Card {
            level: "claude".into(),
            kind: Kind::Skill,
            name: format!("{}/{}", upper.name, SKILL_FILE),
            endings: super::super::Endings::Lf,
            bom: false,
            open_end: false,
            computer: Some(me()),
            trigger: None,
        },
    )];
    assert_eq!(
        taken_by(&wanted, &whom, &me(), &cards),
        Some("file-Deploy".to_string())
    );
}

#[test]
fn the_memory_of_an_assistant_is_told_apart_from_other_rules() {
    let docs = documents(&memory("claude"), &here(Some("claude")), &me()).unwrap();
    assert!(tisty_memory(&card_of(&docs[0].1)));
    let docs = documents(&memory("copilot"), &here(Some("copilot")), &me()).unwrap();
    assert!(tisty_memory(&card_of(&docs[0].1)));
    let docs = documents(&rule("style", "claude"), &here(Some("claude")), &me()).unwrap();
    assert!(!tisty_memory(&card_of(&docs[0].1)));
}

#[test]
fn the_print_of_a_draft_changes_with_any_byte_of_it() {
    let one = rule("style", "claude");
    let mut two = one.clone();
    assert_eq!(draft_print(&one), draft_print(&two));
    two.files[0].text.push('x');
    assert_ne!(draft_print(&one), draft_print(&two));
}

fn said(ms: i64, op: crate::event::Op) -> crate::event::Event {
    crate::event::Event::new(other(), jiff::Timestamp::from_millisecond(ms).unwrap(), op)
}

fn draft_op(id: crate::event::DraftId, d: Draft) -> crate::event::Op {
    crate::event::Op::AgentDraft { id, d }
}

fn waiting(made: &DraftMade) -> Draft {
    Draft {
        made: Some(made.clone()),
        settles: None,
        taken: false,
    }
}

fn settling(print: &str) -> Draft {
    Draft {
        made: None,
        settles: Some(print.into()),
        taken: false,
    }
}

#[test]
fn a_draft_in_the_log_waits_in_the_state_with_its_print() {
    let made = rule("style", "claude");
    let id = crate::event::DraftId::generate();
    let mut state = crate::State::default();
    state.apply(&said(1, draft_op(id, waiting(&made))));
    let kept = &state.drafts[&id];
    assert_eq!(kept.made, made);
    assert_eq!(kept.print, draft_print(&made));
}

#[test]
fn a_settle_with_the_right_print_removes_the_draft_and_a_wrong_one_keeps_it() {
    let made = rule("style", "claude");
    let id = crate::event::DraftId::generate();
    let mut state = crate::State::default();
    state.apply(&said(1, draft_op(id, waiting(&made))));
    state.apply(&said(2, draft_op(id, settling("not-the-print"))));
    assert!(state.drafts.contains_key(&id));
    state.apply(&said(3, draft_op(id, settling(&draft_print(&made)))));
    assert!(state.drafts.is_empty());
}

#[test]
fn settling_a_draft_that_is_not_there_leaves_the_state_as_it_was() {
    let mut state = crate::State::default();
    let id = crate::event::DraftId::generate();
    state.apply(&said(1, draft_op(id, settling("anything"))));
    assert!(state.drafts.is_empty());
}

#[test]
fn a_draft_is_an_optional_event_older_builds_skip() {
    let op = draft_op(
        crate::event::DraftId::generate(),
        waiting(&rule("style", "claude")),
    );
    assert!(op.is_optional());
    assert!(crate::event::KNOWN_OPS.contains(&"agent.draft"));
    let ev = said(1, op);
    let line = serde_json::to_value(&ev).unwrap();
    assert_eq!(line["op"], "agent.draft");
    let back: crate::event::Event = serde_json::from_value(line).unwrap();
    assert_eq!(back.op, ev.op);
}
