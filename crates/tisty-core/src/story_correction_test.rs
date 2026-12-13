use super::*;
use crate::event::{LogAdd, StepAdd, StepRef, TaskAdd};
use crate::model::StepStage;
use ulid::Ulid;

fn event(seconds: i64, op: Op) -> Event {
    let at = Timestamp::from_second(crate::door::ANY_TASK_FROM.as_second() + seconds).unwrap();
    Event::new(DeviceId("dev_here".into()), at, op)
}

fn page(chapter: Chapter) -> Page {
    Page {
        n: 1,
        at: crate::door::ANY_TASK_FROM,
        by: DeviceId("dev_here".into()),
        undoing: false,
        via: None,
        step: None,
        stage: None,
        record: None,
        until: None,
        chapter,
    }
}

fn staged(from: RecordStage, to: RecordStage) -> Chapter {
    Chapter::Restaged {
        kind: RecordKind::Pr,
        title: "Fix".into(),
        stage: to,
        changes: vec![RecordChange::Stage { from, to }],
    }
}

fn text(text: &str) -> String {
    text.to_string()
}

#[test]
fn each_chapter_that_sets_something_right_says_which() {
    for (chapter, wanted) in [
        (
            Chapter::Reworded {
                from: text("a"),
                to: text("b"),
            },
            Correction::Reworded,
        ),
        (Chapter::Unticked { text: text("a") }, Correction::Reopened),
        (Chapter::Unsaid { text: text("a") }, Correction::Reopened),
        (
            Chapter::StepDropped {
                text: text("a"),
                why: text("no"),
            },
            Correction::Discarded,
        ),
        (
            Chapter::StepUndropped { text: text("a") },
            Correction::Undiscarded,
        ),
        (Chapter::Unplanned { text: text("a") }, Correction::Removed),
        (
            Chapter::Rewrote { body: text("a") },
            Correction::NoteReworded,
        ),
        (
            staged(RecordStage::Open, RecordStage::Failed),
            Correction::RecordTurned,
        ),
        (
            staged(RecordStage::Open, RecordStage::Discarded),
            Correction::RecordTurned,
        ),
        (
            staged(RecordStage::Merged, RecordStage::Open),
            Correction::RecordTurned,
        ),
        (
            staged(RecordStage::Discarded, RecordStage::Open),
            Correction::RecordTurned,
        ),
        (
            Chapter::Unrecorded {
                kind: RecordKind::Pr,
                title: text("Fix"),
            },
            Correction::Unrecorded,
        ),
        (
            Chapter::Retitled {
                from: text("a"),
                to: text("b"),
            },
            Correction::Retitled,
        ),
        (Chapter::Reopened, Correction::TaskReopened),
    ] {
        assert_eq!(
            correction(&page(chapter.clone())),
            Some(wanted),
            "{chapter:?}"
        );
    }
}

#[test]
fn the_work_going_on_is_no_correction() {
    for chapter in [
        Chapter::Planned { text: text("a") },
        Chapter::Ticked { text: text("a") },
        Chapter::Said { text: text("a") },
        Chapter::Wrote { body: text("a") },
        Chapter::Recorded {
            kind: RecordKind::Pr,
            title: text("Fix"),
            stage: RecordStage::Open,
            url: None,
            why: None,
            branch: None,
            commit: None,
        },
        staged(RecordStage::Open, RecordStage::Merged),
        staged(RecordStage::Failed, RecordStage::Fixed),
        staged(RecordStage::Open, RecordStage::Solved),
        Chapter::Restaged {
            kind: RecordKind::Pr,
            title: text("Fix"),
            stage: RecordStage::Open,
            changes: vec![RecordChange::Title {
                from: text("a"),
                to: text("b"),
            }],
        },
        Chapter::Closed,
        Chapter::Dropped,
        Chapter::SectionWritten {
            section: text("Notes"),
        },
    ] {
        assert_eq!(correction(&page(chapter.clone())), None, "{chapter:?}");
    }
}

#[test]
fn an_entry_that_undid_another_counts_whatever_it_was() {
    let mut undone = page(Chapter::Closed);
    undone.undoing = true;
    assert_eq!(correction(&undone), Some(Correction::Undone));

    let mut ticked = page(Chapter::Ticked { text: text("a") });
    ticked.step = Some(Ulid::generate());
    ticked.stage = Some(StepStage::Done);
    ticked.undoing = true;
    assert_eq!(correction(&ticked), Some(Correction::Undone));
}

#[test]
fn a_story_read_from_the_log_counts_what_was_set_right_and_not_the_rest() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let mut taken_back = event(40, Op::TaskReopen { id });
    taken_back.undo = true;
    let log = vec![
        event(
            0,
            Op::TaskAdd {
                id,
                d: TaskAdd::new("ship it", "a0"),
            },
        ),
        event(
            1,
            Op::StepAdd {
                id,
                d: StepAdd {
                    step,
                    text: "write it".into(),
                    order: "a1".into(),
                },
            },
        ),
        event(
            2,
            Op::StepDone {
                id,
                d: StepRef { step },
            },
        ),
        event(
            3,
            Op::StepUndone {
                id,
                d: StepRef { step },
            },
        ),
        event(
            4,
            Op::StepDone {
                id,
                d: StepRef { step },
            },
        ),
        event(
            5,
            Op::StepText {
                id,
                d: crate::event::StepText {
                    step,
                    text: "write it well".into(),
                },
            },
        ),
        event(
            6,
            Op::TaskLog {
                id,
                d: LogAdd::new(Ulid::generate(), "going fine"),
            },
        ),
        event(10, Op::TaskDone { id, filled: false }),
        taken_back,
    ];

    let kinds: Vec<Correction> = story(&log, id)
        .pages
        .iter()
        .filter_map(correction)
        .collect();

    assert_eq!(
        kinds,
        [
            Correction::Reopened,
            Correction::Reworded,
            Correction::Undone
        ]
    );
}

#[test]
fn every_correction_has_its_own_words_and_key() {
    let all = [
        Correction::Reworded,
        Correction::Reopened,
        Correction::Discarded,
        Correction::Undiscarded,
        Correction::Removed,
        Correction::NoteReworded,
        Correction::RecordTurned,
        Correction::Unrecorded,
        Correction::Retitled,
        Correction::TaskReopened,
        Correction::Undone,
    ];
    let keys: std::collections::HashSet<_> = all.iter().map(|one| one.key()).collect();
    let said: std::collections::HashSet<_> = all.iter().map(|one| one.said()).collect();
    assert_eq!(keys.len(), all.len());
    assert_eq!(said.len(), all.len());
}
