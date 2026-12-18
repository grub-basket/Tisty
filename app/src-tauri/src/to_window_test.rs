use super::*;
use serde_json::{Value, json};
use std::path::Path;

fn payload(word: &ToWindow) -> Value {
    serde_json::to_value(word).unwrap()
}

fn unit_words() -> Vec<(ToWindow, &'static str)> {
    vec![
        (ToWindow::Calendar, "calendar"),
        (ToWindow::Closing, "closing"),
        (ToWindow::DiagramLeaving, "diagramLeaving"),
        (ToWindow::Help, "help"),
        (ToWindow::Keeping, "keeping"),
        (ToWindow::PastePlainly, "paste-plainly"),
        (ToWindow::Whole, "whole"),
        (ToWindow::Jotted, "jotted"),
        (ToWindow::LinkQuestion, "linkquestion"),
        (ToWindow::Parting, "parting"),
        (ToWindow::Rung, "rung"),
        (ToWindow::Brain, "brain"),
        (ToWindow::ShowTask, "showtask"),
        (ToWindow::Told, "told"),
        (ToWindow::Unstuck, "unstuck"),
        (ToWindow::ViewEdit, "view-edit"),
        (ToWindow::Withdrawn, "withdrawn"),
    ]
}

#[test]
fn a_word_with_no_payload_is_sent_as_null_under_its_old_name() {
    for (word, name) in unit_words() {
        assert_eq!(word.name(), name);
        assert_eq!(payload(&word), Value::Null, "{name}");
    }
}

#[test]
fn a_word_with_an_empty_option_is_sent_as_null() {
    for (word, name) in [
        (ToWindow::Brought(None), "brought"),
        (ToWindow::Sealing(None), "sealing"),
        (ToWindow::Sow(None), "sow"),
        (ToWindow::Stirred(None), "stirred"),
    ] {
        assert_eq!(word.name(), name);
        assert_eq!(payload(&word), Value::Null, "{name}");
    }
}

#[test]
fn a_word_with_a_text_is_sent_as_that_text() {
    for (word, name, text) in [
        (ToWindow::Carried("log"), "carried", "log"),
        (ToWindow::Chime("tick"), "chime", "tick"),
        (ToWindow::Relayed("on"), "relayed", "on"),
        (ToWindow::ShowDoc("a.md".into()), "showdoc", "a.md"),
        (ToWindow::Sow(Some("do".into())), "sow", "do"),
    ] {
        assert_eq!(word.name(), name);
        assert_eq!(payload(&word), json!(text), "{name}");
    }
}

#[test]
fn a_save_is_sent_as_the_kinds_it_wrote_and_nothing_of_what_it_wrote() {
    let word = ToWindow::Saved(vec!["tasks", "docs"]);
    assert_eq!(word.name(), "saved");
    assert_eq!(payload(&word), json!(["tasks", "docs"]));
}

#[test]
fn the_door_is_sent_as_an_object_of_door_and_again() {
    let word = ToWindow::Door {
        door: "main".into(),
        again: true,
    };
    assert_eq!(word.name(), "door");
    assert_eq!(payload(&word), json!({"door": "main", "again": true}));
}

#[test]
fn the_ending_is_sent_as_its_number() {
    let word = ToWindow::Ending(7);
    assert_eq!(word.name(), "ending");
    assert_eq!(payload(&word), json!(7));
}

#[test]
fn a_stuck_round_is_sent_as_its_code_and_name() {
    let stuck = tisty_session::round::Stuck {
        code: "busy",
        name: Some("x".into()),
    };
    let word = ToWindow::Brought(Some(stuck));
    assert_eq!(word.name(), "brought");
    assert_eq!(payload(&word), json!({"code": "busy", "name": "x"}));
}

#[test]
fn a_sealing_is_sent_as_the_told_it_holds() {
    let told = Told {
        on: true,
        step: "scan",
        done: 1,
        left: 2,
        refused: 3,
        stopped: false,
        why: None,
        waiting: None,
    };
    let inner = serde_json::to_value(&told).unwrap();
    let word = ToWindow::Sealing(Some(told));
    assert_eq!(word.name(), "sealing");
    assert_eq!(payload(&word), inner);
    assert_eq!(inner["on"], json!(true));
}

#[test]
fn a_stirred_is_sent_as_the_stirred_it_holds() {
    let stirred = Stirred::of("a.md", "was", "body");
    let inner = serde_json::to_value(&stirred).unwrap();
    let word = ToWindow::Stirred(Some(stirred));
    assert_eq!(word.name(), "stirred");
    assert_eq!(payload(&word), inner);
    assert!(inner.get("file").is_some());
}

fn told_keys_in_the_window() -> Vec<String> {
    let ts = include_str!("../../src/api/events.ts");
    let body = ts
        .split("export interface Told {")
        .nth(1)
        .and_then(|rest| rest.split("\n}").next())
        .expect("interface Told in api/events.ts");
    body.lines()
        .filter_map(|line| line.trim().split(':').next().map(str::trim))
        .filter(|key| !key.is_empty())
        .map(|key| key.trim_matches('"').to_string())
        .collect()
}

#[test]
fn the_names_here_are_the_keys_of_told_in_the_window() {
    let mut here: Vec<String> = unit_words()
        .iter()
        .map(|(word, _)| word.name().to_string())
        .collect();
    let others = [
        ToWindow::Brought(None),
        ToWindow::Carried(""),
        ToWindow::Chime(""),
        ToWindow::Door {
            door: String::new(),
            again: false,
        },
        ToWindow::Ending(0),
        ToWindow::Relayed(""),
        ToWindow::Saved(Vec::new()),
        ToWindow::Sealing(None),
        ToWindow::ShowDoc(String::new()),
        ToWindow::Sow(None),
        ToWindow::Stirred(None),
    ];
    here.extend(others.iter().map(|word| word.name().to_string()));
    here.extend(
        [
            "bringing", "carrying", "freeing", "moving", "updating", "wiping",
        ]
        .map(String::from),
    );
    here.sort();
    let mut there = told_keys_in_the_window();
    there.sort();
    assert_eq!(here, there);
    assert_eq!(here.len(), 34);
}

fn sources(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn no_file_but_to_window_emits_to_the_window_itself() {
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let breaking: Vec<_> = files
        .iter()
        .filter(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name != "to_window.rs" && !name.ends_with("_test.rs")
        })
        .filter(|path| {
            let code = std::fs::read_to_string(path).unwrap();
            [".emit(", ".emit_to(", ".emit_str", ".emit_filter"]
                .iter()
                .any(|call| code.contains(call))
        })
        .collect();
    assert!(breaking.is_empty(), "{breaking:?}");
}
