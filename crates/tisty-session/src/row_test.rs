use std::collections::BTreeSet;

use tisty_core::event::{Body, LogAdd, LogEdit, Mark, RecordAdd, StepAdd, TaskAdd};
use tisty_core::model::{RecordKind, RecordStage, TaskId};
use tisty_core::{Op, Paths};
use ulid::Ulid;

use super::*;
use crate::{Desk, Ledger};

fn desk_in(room: &tempfile::TempDir) -> Ledger {
    Ledger::open(Paths::new(
        room.path().join("data"),
        room.path().join("config"),
    ))
    .unwrap()
}

fn written(room: &tempfile::TempDir) -> (Ledger, TaskId, Ulid) {
    let mut desk = desk_in(room);
    let id = Ulid::generate();
    let note = Ulid::generate();
    let mut add = TaskAdd::new("move house", "a0");
    add.tags = vec!["home".parse().unwrap()];
    desk.commit_all(vec![
        Op::TaskAdd { id, d: add },
        Op::TaskDescribe {
            id,
            d: Body {
                body: Some("every room, box by box".to_string()),
            },
        },
        Op::TaskLog {
            id,
            d: LogAdd::new(note, "the van is booked"),
        },
        Op::StepAdd {
            id,
            d: StepAdd {
                step: Ulid::generate(),
                text: "pack the books".to_string(),
                order: "a0".to_string(),
            },
        },
        Op::TaskRecord {
            id,
            d: RecordAdd::new(
                Ulid::generate(),
                RecordKind::Pr,
                "the van",
                RecordStage::Open,
            ),
        },
        Op::TaskMark {
            id,
            d: Mark::new(note, true),
        },
    ])
    .unwrap();
    (desk, id, note)
}

fn keys(value: serde_json::Value) -> BTreeSet<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

#[test]
fn a_row_leaves_out_what_only_the_task_view_reads_and_keeps_the_rest() {
    let room = tempfile::tempdir().unwrap();
    let (desk, id, _) = written(&room);
    let task = &desk.state().tasks[&id];
    assert!(task.description.is_some() && !task.log.is_empty());
    assert!(!task.records.is_empty() && !task.marks.is_empty());

    let row = Row::of(task);

    let mut wanted = keys(serde_json::to_value(task).unwrap());
    for body in ["description", "log", "marks"] {
        assert!(wanted.remove(body), "{body} was never sent to leave out");
    }
    wanted.insert("print".to_string());
    assert_eq!(keys(serde_json::to_value(&row).unwrap()), wanted);
    assert_eq!(row.steps, task.steps);
    assert_eq!(row.records, task.records);
    assert_eq!(row.volume, task.volume);
}

#[test]
fn a_row_keeps_the_note_it_quotes_and_lets_a_merged_record_go() {
    let room = tempfile::tempdir().unwrap();
    let (desk, id, note) = written(&room);
    let mut task = desk.state().tasks[&id].clone();
    task.resolved = Some(
        serde_json::from_value(serde_json::json!({
            "at": "2026-03-02T09:00:00Z",
            "by": "dev_agent",
            "entry": note.to_string(),
        }))
        .unwrap(),
    );
    task.log.push(task.log[0].clone());
    task.log[1].id = Ulid::generate();
    task.records[0].stage = RecordStage::Merged;

    let row = Row::of(&task);

    assert_eq!(row.log.len(), 1);
    assert_eq!(row.log[0].id, note);
    assert!(row.records.is_empty());
}

#[test]
fn the_print_stays_while_the_task_does() {
    let room = tempfile::tempdir().unwrap();
    let (desk, id, _) = written(&room);
    let task = &desk.state().tasks[&id];

    assert_eq!(Row::of(task).print, Row::of(&task.clone()).print);
    assert_eq!(Row::of(task).print, print_of(task));
}

#[test]
fn a_reworded_note_moves_the_print_though_the_row_reads_the_same() {
    let room = tempfile::tempdir().unwrap();
    let (mut desk, id, note) = written(&room);
    let before = Row::of(&desk.state().tasks[&id]);

    desk.commit_all(vec![Op::TaskLogEdit {
        id,
        d: LogEdit {
            entry: note,
            body: "the van is booked for Friday".to_string(),
        },
    }])
    .unwrap();
    let after = Row::of(&desk.state().tasks[&id]);

    assert_eq!(after.clone().into_task(), before.clone().into_task());
    assert_ne!(after.print, before.print);
}

#[test]
fn a_new_title_moves_the_print() {
    let room = tempfile::tempdir().unwrap();
    let (desk, id, _) = written(&room);
    let task = desk.state().tasks[&id].clone();
    let mut renamed = task.clone();
    renamed.title = "move flat".to_string();

    assert_ne!(print_of(&renamed), print_of(&task));
}
