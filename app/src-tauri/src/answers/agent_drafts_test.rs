use super::*;
use tisty_core::agents::{Ledger, Seen};
use tisty_core::event::{DeviceKind, DraftFile, DraftHook, DraftMade};

use crate::answers::agents_sync::tests::{Room, room};
use crate::answers::agents_sync::{bodies, gated};

fn consenting(room: &Room) {
    let mut ledger = Ledger::fresh(&here());
    ledger.consent(true);
    ledger.turn_all(true);
    ledger.keep(room.session.paths.data()).unwrap();
}

fn opened() -> Room {
    let mut room = room();
    room.bring(&[]);
    consenting(&room);
    room
}

fn me(room: &Room) -> DeviceId {
    room.session.store.device().clone()
}

fn agent_hosted_by(room: &mut Room, host: &DeviceId) -> DeviceId {
    let agent = DeviceId(tisty_core::config::new_device_id());
    tisty_core::Store::open(room.session.paths.store(), agent.clone())
        .unwrap()
        .append_batch(vec![
            Op::DeviceJoin {
                d: agent.clone(),
                k: Some(DeviceKind::Agent),
                p: None,
            },
            Op::DeviceHost {
                d: agent.clone(),
                of: host.clone(),
                p: None,
            },
        ])
        .unwrap();
    room.session.reload().unwrap();
    agent
}

fn said_by(room: &mut Room, agent: &DeviceId, made: &DraftMade) -> (String, String) {
    let id = DraftId::generate();
    tisty_core::Store::open(room.session.paths.store(), agent.clone())
        .unwrap()
        .append(Op::AgentDraft {
            id,
            d: Draft {
                made: Some(made.clone()),
                settles: None,
                taken: false,
            },
        })
        .unwrap();
    room.session.reload().unwrap();
    (id.to_string(), agents::draft_print(made))
}

fn proposed(room: &mut Room, made: &DraftMade) -> (String, String) {
    let host = me(room);
    let agent = agent_hosted_by(room, &host);
    said_by(room, &agent, made)
}

fn file(path: &str, text: &str) -> DraftFile {
    DraftFile {
        path: path.into(),
        text: text.into(),
    }
}

fn rule(room: &Room, assistant: &str, text: &str) -> DraftMade {
    DraftMade {
        kind: "rule".into(),
        name: "style".into(),
        whom: "here".into(),
        assistant: Some(assistant.into()),
        computer: me(room),
        files: vec![file("style", text)],
        hook: None,
    }
}

fn hook(room: &Room) -> DraftMade {
    DraftMade {
        kind: "hook".into(),
        name: "guard.sh".into(),
        whom: "here".into(),
        assistant: None,
        computer: me(room),
        files: vec![file("guard.sh", "#!/bin/sh\necho checked\n")],
        hook: Some(DraftHook {
            event: "before-tool".into(),
            tools: "shell".into(),
            timeout: 30,
            agents: vec!["claude".into()],
        }),
    }
}

fn whom(assistant: &str) -> Whom {
    Whom {
        here: true,
        assistant: Some(assistant.into()),
    }
}

fn homes(room: &Room) -> Option<&Homes> {
    Some(&room.homes)
}

fn approving(room: &mut Room, id: &str, print: &str, whom: &Whom) -> Answer<tisty_core::docs::Doc> {
    let homes = room.homes.clone();
    approve(&mut room.session, Some(&homes), id, print, whom)
}

fn ledger(room: &Room) -> Ledger {
    Ledger::open(room.session.paths.data(), &here())
}

fn nothing_made(room: &Room, before: usize) {
    assert_eq!(room.session.state.docs.len(), before);
}

fn claude_rule_path(room: &Room) -> std::path::PathBuf {
    room.home.join(".claude/rules/style.md")
}

#[test]
fn approving_a_rule_for_claude_here_makes_one_agreed_document_in_this_computers_claude_folder() {
    let mut room = opened();
    let before = room.session.state.docs.len();
    let made = rule(&room, "claude", "Spanish.\n");
    let (id, print) = proposed(&mut room, &made);

    let doc = approving(&mut room, &id, &print, &whom("claude")).unwrap();

    assert_eq!(room.session.state.docs.len(), before + 1);
    let kept = room
        .session
        .state
        .docs
        .values()
        .find(|one| one.file == doc.id)
        .unwrap();
    let folder = &room.session.state.folders[&kept.folder.unwrap()];
    assert_eq!(folder.name, "Claude");
    let computer = &room.session.state.folders[&folder.parent.unwrap()];
    assert_eq!(computer.computer, Some(me(&room)));
    assert_eq!(kept.made_by, Some(me(&room)));
    assert_eq!(kept.by, None);
    let body = bodies(&room.session)
        .into_iter()
        .find(|(file, _)| *file == doc.id)
        .unwrap()
        .1;
    assert!(kept.print.is_some());
    assert!(body.contains("on-"), "{body}");
    assert!(room.session.state.drafts.is_empty());
}

#[test]
fn an_approved_rule_waits_for_apply_here_and_only_then_is_written_byte_for_byte() {
    let mut room = opened();
    let made = rule(&room, "claude", "Spanish.\n");
    let (id, print) = proposed(&mut room, &made);
    let doc = approving(&mut room, &id, &print, &whom("claude")).unwrap();

    let mut waiting = ledger(&room);
    assert!(waiting.waits(&doc.id));
    round_now(&room.session, &room.homes, &mut waiting);
    assert!(!claude_rule_path(&room).exists());

    waiting.take(&doc.id, true);
    waiting.keep(room.session.paths.data()).unwrap();
    round_now(&room.session, &room.homes, &mut waiting);
    assert_eq!(
        std::fs::read_to_string(claude_rule_path(&room)).unwrap(),
        "Spanish.\n"
    );
}

#[test]
fn approving_a_hook_never_registers_it_and_the_gate_sees_it_waiting() {
    let mut room = opened();
    let made = hook(&room);
    let (id, print) = proposed(&mut room, &made);
    let doc = approving(
        &mut room,
        &id,
        &print,
        &Whom {
            here: true,
            assistant: None,
        },
    )
    .unwrap();

    let mut after = ledger(&room);
    assert!(after.hook_yes(&doc.id).is_none());
    round_now(&room.session, &room.homes, &mut after);
    assert!(after.hook_yes(&doc.id).is_none());
    let gate = gated(&room.session, &after);
    assert_eq!(gate.seen(&doc.id), Some(Seen::HookWaiting));
}

#[test]
fn approving_with_a_stale_print_or_a_whom_off_the_list_creates_nothing_and_keeps_the_draft() {
    let mut room = opened();
    let before = room.session.state.docs.len();
    let made = rule(&room, "claude", "Spanish.\n");
    let (id, print) = proposed(&mut room, &made);

    let stale = approving(&mut room, &id, "another-print", &whom("claude")).unwrap_err();
    assert_eq!(stale.code, "agentDraftChanged");
    for off in [
        whom("codex"),
        Whom {
            here: false,
            assistant: Some("claude".into()),
        },
        Whom {
            here: true,
            assistant: None,
        },
    ] {
        let said = approving(&mut room, &id, &print, &off).unwrap_err();
        assert_eq!(said.code, "agentDraftWhomUnfit", "{off:?}");
    }
    nothing_made(&room, before);
    assert_eq!(room.session.state.drafts.len(), 1);
}

#[test]
fn approving_without_this_computers_yes_is_refused_and_creates_nothing() {
    let mut room = opened();
    let before = room.session.state.docs.len();
    let made = rule(&room, "claude", "Spanish.\n");
    let (id, print) = proposed(&mut room, &made);
    Ledger::fresh("another-computer")
        .keep(room.session.paths.data())
        .unwrap();

    let said = approving(&mut room, &id, &print, &whom("claude")).unwrap_err();

    assert_eq!(said.code, "agentDraftNoYes");
    nothing_made(&room, before);
    assert_eq!(room.session.state.drafts.len(), 1);
}

#[test]
fn approving_a_name_a_document_already_takes_is_refused_and_creates_nothing() {
    let mut room = opened();
    let me = me(&room);
    let taken = format!("on-{}", me.0);
    let body = agents::doc_of("claude", agents::Kind::Rule, "rules/style.md", b"Mine.\n").unwrap();
    let marked = body.replacen(
        "claude/rule/rules/style.md",
        &format!("[claude/rule/rules/style.md, {taken}]"),
        1,
    );
    assert_ne!(marked, body);
    let root = root_of(&room.session.state).unwrap();
    let held = tisty_core::docs::create(&room.session.paths.docs(), &me, &marked).unwrap();
    room.session
        .commit(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                file: held.id.clone(),
                folder: Some(root),
                order: "a".into(),
                said: Some(tisty_core::event::Said::of(&marked).agreed()),
                ..Default::default()
            },
        })
        .unwrap();
    let before = room.session.state.docs.len();
    let made = rule(&room, "claude", "Spanish.\n");
    let (id, print) = proposed(&mut room, &made);

    let said = approving(&mut room, &id, &print, &whom("claude")).unwrap_err();

    assert_eq!(said.code, "agentDraftTaken");
    nothing_made(&room, before);
    assert_eq!(room.session.state.drafts.len(), 1);
}

#[test]
fn approving_over_a_file_tisty_never_wrote_is_refused_and_the_file_stays() {
    let mut room = opened();
    let before = room.session.state.docs.len();
    std::fs::create_dir_all(room.home.join(".claude/rules")).unwrap();
    std::fs::write(claude_rule_path(&room), "mine, by hand\n").unwrap();
    let made = rule(&room, "claude", "Spanish.\n");
    let (id, print) = proposed(&mut room, &made);

    let said = approving(&mut room, &id, &print, &whom("claude")).unwrap_err();

    assert_eq!(said.code, "agentDraftForeign");
    nothing_made(&room, before);
    assert_eq!(
        std::fs::read_to_string(claude_rule_path(&room)).unwrap(),
        "mine, by hand\n"
    );
}

#[test]
fn discarding_removes_the_draft_and_creates_nothing_and_a_stale_print_discards_nothing() {
    let mut room = opened();
    let before = room.session.state.docs.len();
    let made = rule(&room, "claude", "Spanish.\n");
    let (id, print) = proposed(&mut room, &made);

    assert!(waiting(&room.session, &id, "stale").is_err());
    assert_eq!(room.session.state.drafts.len(), 1);

    let (draft, _) = waiting(&room.session, &id, &print).unwrap();
    settle(&mut room.session, draft, &print, false).unwrap();
    room.session.reload().unwrap();

    assert!(room.session.state.drafts.is_empty());
    nothing_made(&room, before);
    assert!(!claude_rule_path(&room).exists());
}

#[test]
fn a_draft_for_another_computer_or_by_an_assistant_hosted_elsewhere_is_neither_listed_nor_approvable()
 {
    let mut room = opened();
    let before = room.session.state.docs.len();
    let host = me(&room);
    let near = agent_hosted_by(&mut room, &host);
    let far_host = DeviceId(tisty_core::config::new_device_id());
    let far = agent_hosted_by(&mut room, &far_host);

    let mut elsewhere = rule(&room, "claude", "Spanish.\n");
    elsewhere.computer = far_host.clone();
    let (for_other, print_other) = said_by(&mut room, &near, &elsewhere);
    let own = rule(&room, "claude", "Own.\n");
    let (by_far, print_far) = said_by(&mut room, &far, &own);
    assert_eq!(room.session.state.drafts.len(), 2);

    assert!(drafts_of(&room.session, homes(&room)).is_empty());
    for (id, print) in [(for_other, print_other), (by_far, print_far)] {
        let said = approving(&mut room, &id, &print, &whom("claude")).unwrap_err();
        assert_eq!(said.code, "agentDraftChanged");
    }
    nothing_made(&room, before);
}

#[test]
fn a_draft_from_this_computers_assistant_is_listed_with_its_whoms_and_the_suggested_one() {
    let mut room = opened();
    let made = rule(&room, "claude", "Spanish.\n");
    let (id, print) = proposed(&mut room, &made);

    let listed = drafts_of(&room.session, homes(&room));

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, id);
    assert_eq!(listed[0].print, print);
    assert!(listed[0].fits);
    let suggested: Vec<_> = listed[0].whoms.iter().filter(|one| one.suggested).collect();
    assert_eq!(suggested.len(), 1);
    assert_eq!(suggested[0].assistant.as_deref(), Some("claude"));
    assert!(suggested[0].blocked.is_none());
    assert!(suggested[0].files[0].text.contains("Spanish."));
}

#[test]
fn a_gemini_memory_lands_after_apply_here_and_adds_its_line_to_gemini_md() {
    let mut room = crate::answers::agents_sync::tests::gemini_only_room();
    consenting(&room);
    let made = DraftMade {
        kind: "memory".into(),
        name: agents::MEMORY.into(),
        whom: "here".into(),
        assistant: Some("gemini".into()),
        computer: me(&room),
        files: vec![file(agents::MEMORY, "The build needs Node 22.\n")],
        hook: None,
    };
    let (id, print) = proposed(&mut room, &made);

    let doc = approving(&mut room, &id, &print, &whom("gemini")).unwrap();

    let mut waiting = ledger(&room);
    assert!(waiting.waits(&doc.id));
    round_now(&room.session, &room.homes, &mut waiting);
    assert!(!room.home.join(".gemini/tisty-memory.md").exists());

    waiting.take(&doc.id, true);
    waiting.keep(room.session.paths.data()).unwrap();
    round_now(&room.session, &room.homes, &mut waiting);
    assert_eq!(
        std::fs::read_to_string(room.home.join(".gemini/tisty-memory.md")).unwrap(),
        "The build needs Node 22.\n"
    );
    let main = std::fs::read_to_string(room.home.join(".gemini/GEMINI.md")).unwrap();
    assert!(main.contains("@tisty-memory.md"), "{main}");
}

fn hook_made(room: &mut Room) -> (String, String) {
    let made = hook(room);
    let (id, print) = proposed(room, &made);
    let doc = approving(
        room,
        &id,
        &print,
        &Whom {
            here: true,
            assistant: None,
        },
    )
    .unwrap();
    let body = bodies(&room.session)
        .into_iter()
        .find(|(file, _)| *file == doc.id)
        .unwrap()
        .1;
    (doc.id, body)
}

fn proposing_body(room: &mut Room, file: &str, body: &str) -> String {
    let id = room
        .session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .unwrap()
        .id;
    let base = tisty_core::docs::read(&room.session.paths.docs(), file).unwrap();
    room.session
        .commit(Op::DocProposal {
            id,
            d: tisty_core::event::Proposal {
                body: Some(body.to_string()),
                base: Some(tisty_core::docs::print_of_text(&base)),
                settles: None,
                taken: false,
            },
        })
        .unwrap();
    base
}

fn card_proposal(room: &Room, file: &str) -> serde_json::Value {
    let card = crate::answers::agent_docs::card_of(&room.session, Some(&room.homes), &here(), file)
        .unwrap()
        .unwrap();
    serde_json::to_value(card).unwrap()["proposal"].clone()
}

#[test]
fn a_proposal_that_changes_when_a_hook_runs_says_before_and_after_and_one_on_the_script_alone_says_null()
 {
    let mut room = opened();
    let (file, body) = hook_made(&mut room);
    let script_only = body.replace("echo checked", "echo checked twice");
    assert_ne!(script_only, body);
    proposing_body(&mut room, &file, &script_only);
    assert!(card_proposal(&room, &file)["retimed"].is_null());

    let retimed = body.replace("hook-timeout: 30", "hook-timeout: 45");
    assert_ne!(retimed, body);
    proposing_body(&mut room, &file, &retimed);
    let shown = card_proposal(&room, &file);
    let pair = shown["retimed"]
        .as_array()
        .expect("a trigger change is told");
    assert!(
        pair[0].as_str().unwrap().contains("hook-timeout: 30"),
        "{pair:?}"
    );
    assert!(
        pair[1].as_str().unwrap().contains("hook-timeout: 45"),
        "{pair:?}"
    );
}

#[test]
fn approving_a_proposal_that_retimes_a_hook_leaves_it_unregistered_and_waiting_here() {
    use crate::answers::agent_proposals::approve as take;
    let mut room = opened();
    let (file, body) = hook_made(&mut room);
    let retimed = body.replace("hook-timeout: 30", "hook-timeout: 45");
    let base = proposing_body(&mut room, &file, &retimed);
    let over = tisty_core::docs::print_of_text(&base);
    let print = card_proposal(&room, &file)["print"]
        .as_str()
        .unwrap()
        .to_string();

    take(&mut room.session, &file, &print, &over).unwrap();
    room.session.reload().unwrap();

    let kept = tisty_core::docs::read(&room.session.paths.docs(), &file).unwrap();
    assert!(kept.contains("hook-timeout: 45"), "{kept}");
    let mut after = ledger(&room);
    assert!(after.hook_yes(&file).is_none());
    round_now(&room.session, &room.homes, &mut after);
    assert!(after.hook_yes(&file).is_none());
    assert_eq!(
        gated(&room.session, &after).seen(&file),
        Some(Seen::HookWaiting)
    );
}
