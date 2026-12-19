use serde_json::json;

use super::*;
use crate::Op;
use crate::event::DeviceKind;

const AFTER: i64 = 1_801_440_000_000 + 60_000;
const BEFORE: i64 = 1_801_440_000_000 - 60_000;

fn ev(ms: i64, device: &str, op: Op) -> Event {
    Event::new(
        DeviceId(device.into()),
        jiff::Timestamp::from_millisecond(ms).unwrap(),
        op,
    )
}

fn said(kind: &str, d: serde_json::Value) -> Op {
    Op::DocPolicy(Declared {
        kind: kind.into(),
        d: Word::from(d),
    })
}

fn with_an_agent() -> State {
    let mut state = State::default();
    state.apply(&ev(
        1,
        "dev_agent",
        Op::DeviceJoin {
            d: DeviceId("dev_agent".into()),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    ));
    state
}

#[test]
fn a_log_that_never_spoke_of_the_diary_keeps_it_shut_and_every_class_on_its_floor() {
    let state = State::replay(&[]);
    assert!(!state.diary_open);
    assert_eq!(of(&state, DIARY), floor(DIARY));
    assert_eq!(of(&state, IDEAS), floor(IDEAS));
    assert_eq!(of(&state, DOC), floor(DOC));
    assert_eq!(of(&state, "someone/else"), floor(DOC));
    assert_eq!(floor(DIARY).agents, Agents::Closed);
    assert_eq!(floor(IDEAS).share, Share::Never);
    assert!(
        floor(IDEAS).indices.review,
        "a marked sheet still waits in the review"
    );
    assert!(
        !floor(IDEAS).indices.forgotten,
        "the sheet is never counted as forgotten"
    );
    assert_eq!(floor(DIARY).indices, Indices::NONE);
    assert_eq!(floor(DOC).agents, Agents::Open);
}

#[test]
fn the_diary_opened_by_the_1_48_op_reads_open_through_the_policy() {
    let state = State::replay(&[ev(5, "dev_here", Op::DiaryAgents { open: true })]);
    assert!(state.diary_open);
    assert_eq!(of(&state, DIARY).agents, Agents::Open);
    assert!(
        !state.policies.told_by_doc_policy,
        "the old op alone raises nothing"
    );
}

#[test]
fn the_last_of_the_two_ops_sets_the_diary_s_door_in_log_order() {
    let state = State::replay(&[
        ev(AFTER, "dev_here", Op::DiaryAgents { open: true }),
        ev(
            AFTER + 1,
            "dev_here",
            said(DIARY, json!({ "agents": "closed" })),
        ),
    ]);
    assert!(!state.diary_open);

    let state = State::replay(&[
        ev(AFTER, "dev_here", said(DIARY, json!({ "agents": "open" }))),
        ev(AFTER + 1, "dev_here", Op::DiaryAgents { open: false }),
    ]);
    assert!(!state.diary_open);
    assert_eq!(of(&state, DIARY).agents, Agents::Closed);

    let state = State::replay(&[
        ev(AFTER, "dev_here", Op::DiaryAgents { open: false }),
        ev(
            AFTER + 1,
            "dev_here",
            said(DIARY, json!({ "agents": "ask" })),
        ),
    ]);
    assert!(!state.diary_open, "asking is not open");
    assert_eq!(of(&state, DIARY).agents, Agents::Ask);
}

#[test]
fn a_word_before_the_cut_or_from_an_assistant_decides_nothing() {
    let mut state = with_an_agent();
    state.apply(&ev(
        BEFORE,
        "dev_here",
        said(DIARY, json!({ "agents": "open" })),
    ));
    state.apply(&ev(
        AFTER,
        "dev_agent",
        said(DIARY, json!({ "agents": "open" })),
    ));
    state.apply(&ev(AFTER, "dev_agent", Op::DiaryAgents { open: true }));
    state.apply(&ev(
        AFTER,
        "dev_agent",
        said(DOC, json!({ "share": "never" })),
    ));
    assert!(!state.diary_open);
    assert_eq!(of(&state, DIARY), floor(DIARY));
    assert_eq!(of(&state, DOC), floor(DOC));
    assert!(!state.policies.told_by_doc_policy);
}

#[test]
fn each_axis_keeps_what_it_was_until_a_word_names_it() {
    let state = State::replay(&[
        ev(AFTER, "dev_here", said(DOC, json!({ "share": "never" }))),
        ev(AFTER + 1, "dev_here", said(DOC, json!({ "notes": false }))),
        ev(
            AFTER + 2,
            "dev_here",
            said(" doc ", json!({ "plugins": "own" })),
        ),
        ev(
            AFTER + 3,
            "dev_here",
            said("", json!({ "agents": "closed" })),
        ),
    ]);
    let doc = of(&state, DOC);
    assert_eq!(doc.share, Share::Never);
    assert!(!doc.notes);
    assert_eq!(doc.plugins, Plugins::Own);
    assert_eq!(doc.agents, Agents::Open, "a word with no class names none");
    assert_eq!(doc.indices, Indices::ALL);
    assert!(state.policies.told_by_doc_policy);
}

#[test]
fn a_word_said_in_a_way_this_build_does_not_know_reads_as_the_most_closed() {
    let word = Policy::from(json!({
        "agents": "wide open",
        "share": 1,
        "plugins": ["visible"],
        "indices": ["brain", "telepathy"],
        "notes": "yes",
        "colour": "red",
    }));
    assert_eq!(
        word,
        Policy {
            agents: Some(Agents::Closed),
            share: Some(Share::Never),
            plugins: Some(Plugins::Hidden),
            indices: Some(Indices::NONE),
            notes: Some(false),
        }
    );
    assert_eq!(Policy::from(json!("anything")), Policy::default());
    assert_eq!(Policy::from(json!({ "agents": null })), Policy::default());
    assert_eq!(
        Policy::from(json!({ "indices": ["brain", "alike"] })).indices,
        Some(Indices {
            brain: true,
            alike: true,
            review: false,
            forgotten: false,
        })
    );
}

#[test]
fn a_doc_policy_line_of_any_shape_is_read_and_written_as_optional() {
    for line in [
        r#"{"v":20,"ts":"2027-02-01T00:01:00Z","by":"dev_here","op":"doc.policy","kind":"diary","d":{"agents":"ask"}}"#,
        r#"{"v":20,"ts":"2027-02-01T00:01:00Z","by":"dev_here","op":"doc.policy","kind":"diary","d":[1,2,3]}"#,
        r#"{"v":20,"ts":"2027-02-01T00:01:00Z","by":"dev_here","op":"doc.policy","kind":"diary"}"#,
    ] {
        let read: Event = serde_json::from_str(line).unwrap();
        assert!(matches!(read.op, Op::DocPolicy { .. }), "{line}");
    }
    let op = said(DIARY, json!({ "agents": "ask" }));
    assert!(op.is_optional(), "a build that does not know it skips it");
    assert!(crate::event::KNOWN_OPS.contains(&"doc.policy"));
    let written = serde_json::to_value(ev(AFTER, "dev_here", op)).unwrap();
    assert_eq!(written["op"], "doc.policy");
    assert_eq!(written["kind"], "diary");
    assert_eq!(written["d"], json!({ "agents": "ask" }));
}

#[test]
fn a_first_doc_policy_waits_for_the_machines_behind_and_none_after() {
    let here = DeviceId("dev_here".into());
    let mut state = State::default();
    for (device, runs) in [
        ("dev_here", "1.60.0"),
        ("dev_old", "1.60.0"),
        ("dev_new", POLICY_SINCE),
    ] {
        state.devices.insert(DeviceId(device.into()));
        state.runs.insert(DeviceId(device.into()), runs.into());
    }
    assert_eq!(held_by(&state, &here), vec![DeviceId("dev_old".into())]);
    state.apply(&ev(
        AFTER,
        "dev_here",
        said(IDEAS, json!({ "share": "never" })),
    ));
    assert!(
        held_by(&state, &here).is_empty(),
        "the store's floor stops it now"
    );
}

#[test]
fn undo_and_the_plugins_layers_leave_a_doc_policy_alone() {
    let op = said(DIARY, json!({ "agents": "open" }));
    assert_eq!(op.layer(), None);
    assert!(crate::undo::inverse(&ev(AFTER, "dev_here", op), &State::default()).is_none());
}
