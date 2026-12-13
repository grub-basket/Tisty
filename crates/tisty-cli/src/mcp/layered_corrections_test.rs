use super::*;
use tisty_core::event::{Restage, StepText};

impl Tale {
    fn reword(&mut self, step: Ulid, text: &str) {
        self.push(Op::StepText {
            id: self.id,
            d: StepText {
                step,
                text: text.into(),
            },
        });
    }

    fn unticked(&mut self, step: Ulid) {
        self.push(Op::StepUndone {
            id: self.id,
            d: StepRef { step },
        });
    }

    fn restage(&mut self, record: Ulid, stage: RecordStage) {
        self.push(Op::RecordStage {
            id: self.id,
            d: Restage {
                record,
                stage,
                why: None,
                branch: None,
                commit: None,
            },
        });
    }
}

fn corrected() -> Tale {
    let mut tale = Tale::new();
    let reworded = tale.step("Write it");
    tale.reword(reworded, "Write it well");
    let reopened = tale.step("Test it");
    tale.done(reopened);
    tale.unticked(reopened);
    let skipped = tale.step("Skip it");
    tale.set_aside(skipped, "Out of scope");
    let note = tale.key_note("First thought", None);
    tale.replacing(note, "Better thought");
    let pr = tale.pr("Export", RecordStage::Open);
    tale.restage(pr, RecordStage::Failed);
    tale.restage(pr, RecordStage::Fixed);
    tale
}

#[test]
fn a_task_with_nothing_set_right_has_no_corrected_line_and_no_key() {
    let mut tale = Tale::new();
    let step = tale.step("Write it");
    tale.done(step);
    tale.note("Going fine", Some(step));
    let pr = tale.pr("Export", RecordStage::Open);
    tale.restage(pr, RecordStage::Merged);
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(!told.contains("Corrected:"), "{told}");
    assert!(whole.get("corrections").is_none(), "{whole}");
    assert!(whole.get("corrections_unread").is_none(), "{whole}");
    // Whose hand "you" is follows a process-wide setting other tests move: the count is what holds.
    let by = whole["by"].as_object().unwrap();
    assert_eq!(by.len(), 1, "{whole}");
    assert_eq!(by.values().next().unwrap(), 6, "{whole}");
    assert!(told.contains("Written by: "), "{told}");
    assert!(told.contains(" 6."), "{told}");
}

#[test]
fn the_index_counts_what_was_reworded_reopened_discarded_replaced_and_failed() {
    let room = corrected().room();

    let (told, whole) = room.index();

    assert_eq!(
        whole["corrections"],
        json!({
            "reworded": 1,
            "reopened": 1,
            "discarded": 1,
            "records_turned": 1,
            "notes_replaced": 1,
        }),
        "{whole}"
    );
    assert!(
        told.contains(
            "Corrected: 1 step(s) reworded, 1 step(s) reopened, 1 step(s) discarded, \
             1 record(s) failed, discarded or reopened, 1 note(s) replaced. \
             `workspace_read` with `view: \"trail\"` and `only: \"corrections\"` lists those on its trail; \
             `notes` 0 brings the replaced notes, each saying so."
        ),
        "{told}"
    );
    // A failed record that was then fixed counts once: the move to fixed is the work going on.
    assert!(whole.get("parts_corrections").is_none(), "{whole}");
}

#[test]
fn a_correction_line_comes_after_the_steps_and_text_alone_carries_it() {
    let room = corrected().room();

    let (told, _) = room.index();

    let steps = told.find("Write it well").unwrap();
    let said = told.find("Corrected:").unwrap();
    assert!(steps < said, "{told}");
}

#[test]
fn a_step_line_says_it_was_reworded_or_reopened_or_both() {
    let mut tale = Tale::new();
    let reworded = tale.step("Write it");
    tale.reword(reworded, "Write it well");
    let reopened = tale.step("Test it");
    tale.done(reopened);
    tale.unticked(reopened);
    let both = tale.step("Ship it");
    tale.done(both);
    tale.unticked(both);
    tale.reword(both, "Ship it now");
    let plain = tale.step("Plain one");
    tale.done(plain);
    let room = tale.room();

    let (told, whole) = room.index();

    assert_eq!(
        line(&whole, "Write it well")["corrected"],
        json!(["reworded"])
    );
    assert_eq!(line(&whole, "Test it")["corrected"], json!(["reopened"]));
    assert_eq!(
        line(&whole, "Ship it now")["corrected"],
        json!(["reopened", "reworded"])
    );
    assert!(line(&whole, "Plain one").get("corrected").is_none());
    assert!(told.contains("(reworded)"), "{told}");
    assert!(told.contains("(reopened)"), "{told}");
    assert!(told.contains("(reopened, reworded)"), "{told}");
}

#[test]
fn asking_for_the_corrections_alone_gives_them_and_nothing_else_of_the_index() {
    let room = corrected().room();

    let (told, whole) = room
        .try_read(
            json!({ "fields": ["corrections"] }),
            &["corrections".to_string()],
            Wanted::Index,
        )
        .ok()
        .unwrap();

    assert!(told.contains("Corrected:"), "{told}");
    assert_eq!(whole["corrections"]["reworded"], 1, "{whole}");
}

#[test]
fn a_task_that_owns_its_page_counts_the_earlier_versions_of_it() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let room = tale.room();
    let kept = tisty_core::task_docs::of(&room.state, room.id)
        .unwrap()
        .file
        .clone();
    let writer = tisty_core::history::Writer::unanswered(room.paths.data());
    writer
        .replaces(&kept, b"one", "two", tisty_core::history::Step::Back)
        .unwrap();
    writer
        .replaces(&kept, b"two", "three", tisty_core::history::Step::Back)
        .unwrap();
    let earlier = tisty_core::history::versions(room.paths.data(), &kept).len();
    assert!(earlier > 0);

    let (told, whole) = room.index();

    assert_eq!(whole["corrections"]["page_versions"], earlier, "{whole}");
    assert!(told.contains("page version(s)"), "{told}");
    assert!(!told.contains("earlier version(s)"), "{told}");
}

#[test]
fn a_log_that_cannot_be_read_says_so_and_counts_nothing() {
    let room = corrected().room();
    let segments = tisty_core::store::segments_in(&room.paths.store().join("dev_me")).unwrap();
    for one in &segments {
        std::fs::write(one, b"\xff\xfe not a log").unwrap();
    }

    let (told, whole) = room.index();

    assert_eq!(whole["corrections_unread"], true, "{whole}");
    assert!(told.contains("could not be read"), "{told}");
    assert!(!told.contains("Corrected:"), "{told}");
}

fn small_part(tale: &mut Tale, title: &str) -> TaskId {
    let id = TaskId::generate();
    let whole = tale.id;
    let order = format!("a{:05}", tale.log.len());
    tale.push(Op::TaskAdd {
        id,
        d: TaskAdd {
            part_of: Some(whole),
            ..TaskAdd::new(title, order)
        },
    });
    id
}

fn on_part(tale: &mut Tale, part: TaskId, then: impl FnOnce(&mut Tale)) {
    let whole = std::mem::replace(&mut tale.id, part);
    then(tale);
    tale.id = whole;
}

fn mother_of_parts() -> (Room, [TaskId; 3]) {
    let mut tale = Tale::new();
    tale.step("Own step");
    let (one, two, quiet) = (
        small_part(&mut tale, "Corrected twice"),
        small_part(&mut tale, "Corrected once"),
        small_part(&mut tale, "Never corrected"),
    );
    on_part(&mut tale, one, |tale| {
        let step = tale.step("Write it");
        tale.reword(step, "Write it well");
        tale.done(step);
        tale.unticked(step);
    });
    on_part(&mut tale, two, |tale| {
        let step = tale.step("Plan it");
        tale.set_aside(step, "Not needed");
    });
    on_part(&mut tale, quiet, |tale| {
        let step = tale.step("Do it");
        tale.done(step);
    });
    (tale.room(), [one, two, quiet])
}

#[test]
fn a_mother_counts_what_its_parts_set_right_and_each_part_line_counts_its_own() {
    let (room, [one, two, quiet]) = mother_of_parts();

    let (told, whole) = room.index();

    let by_id = |id: TaskId| {
        whole["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|part| part["id"] == id.to_string())
            .unwrap_or_else(|| panic!("no part {id} in {whole}"))
    };
    assert_eq!(by_id(one)["corrections"], 2, "{whole}");
    assert_eq!(by_id(two)["corrections"], 1, "{whole}");
    assert!(by_id(quiet).get("corrections").is_none(), "{whole}");
    assert_eq!(whole["parts_corrections"], 3, "{whole}");
    assert!(
        told.contains(
            "Its parts: 3 correction(s) over 2 part(s); each part's line counts its own."
        ),
        "{told}"
    );
    assert!(told.contains("2 correction(s)"), "{told}");
    assert!(told.contains("1 correction(s)"), "{told}");
    // The mother itself set nothing right: no Corrected line, only the parts' total.
    assert!(!told.contains("Corrected:"), "{told}");
    assert!(whole.get("corrections").is_none(), "{whole}");
}

#[test]
fn a_mother_whose_parts_never_set_anything_right_has_no_parts_corrections() {
    let mut tale = Tale::new();
    let part = small_part(&mut tale, "Calm");
    on_part(&mut tale, part, |tale| {
        let step = tale.step("Do it");
        tale.done(step);
    });
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(!told.contains("Its parts:"), "{told}");
    assert!(whole.get("parts_corrections").is_none(), "{whole}");
    assert!(whole["parts"][0].get("corrections").is_none(), "{whole}");
}

fn part_in(whole: &Value, id: TaskId) -> &Value {
    whole["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["id"] == id.to_string())
        .unwrap_or_else(|| panic!("no part {id} in {whole}"))
}

#[test]
fn a_part_line_counts_each_class_apart_and_a_replaced_note_is_no_correction() {
    let mut tale = Tale::new();
    let part = small_part(&mut tale, "Mixed");
    on_part(&mut tale, part, |tale| {
        let step = tale.step("Write it");
        tale.reword(step, "Write it well");
        let note = tale.key_note("First thought", None);
        tale.replacing(note, "Better thought");
    });
    let room = tale.room();

    let (told, whole) = room.index();

    let line = part_in(&whole, part);
    assert_eq!(line["corrections"], 1, "{whole}");
    assert_eq!(line["notes_replaced"], 1, "{whole}");
    assert!(line.get("page_versions").is_none(), "{whole}");
    assert!(
        told.contains("1 correction(s), 1 note(s) replaced"),
        "{told}"
    );
}

#[test]
fn a_mothers_parts_line_says_each_class_and_its_json_keeps_them_apart() {
    let mut tale = Tale::new();
    let (one, two) = (small_part(&mut tale, "One"), small_part(&mut tale, "Two"));
    on_part(&mut tale, one, |tale| {
        for text in ["Write it", "Test it"] {
            let step = tale.step(text);
            tale.reword(step, &format!("{text} well"));
        }
        let note = tale.key_note("First thought", None);
        tale.replacing(note, "Better thought");
    });
    on_part(&mut tale, two, |tale| {
        let note = tale.key_note("Another", None);
        tale.replacing(note, "Another, better");
    });
    let room = tale.room();

    let (told, whole) = room.index();

    assert!(
        told.contains(
            "Its parts: 2 correction(s), 2 note(s) replaced over 2 part(s); each part's line \
             counts its own."
        ),
        "{told}"
    );
    assert_eq!(whole["parts_corrections"], 2, "{whole}");
    assert_eq!(whole["parts_notes_replaced"], 2, "{whole}");
    assert!(whole.get("parts_page_versions").is_none(), "{whole}");
    assert!(!told.contains("page version(s)"), "{told}");
}

#[test]
fn a_part_that_owns_its_page_counts_its_page_versions_beside_its_corrections() {
    let mut tale = Tale::new();
    let part = small_part(&mut tale, "Paged");
    on_part(&mut tale, part, |tale| {
        tale.words(&page_of(tale.id, ""));
        let step = tale.step("Write it");
        tale.reword(step, "Write it well");
    });
    let room = tale.room();
    let kept = tisty_core::task_docs::of(&room.state, part)
        .unwrap()
        .file
        .clone();
    let writer = tisty_core::history::Writer::unanswered(room.paths.data());
    writer
        .replaces(&kept, b"one", "two", tisty_core::history::Step::Back)
        .unwrap();
    let earlier = tisty_core::history::kept_earlier(room.paths.data(), &kept).len();
    assert!(earlier > 0);

    let (told, whole) = room.index();

    let line = part_in(&whole, part);
    assert_eq!(line["corrections"], 1, "{whole}");
    assert_eq!(line["page_versions"], earlier, "{whole}");
    assert_eq!(whole["parts_corrections"], 1, "{whole}");
    assert_eq!(whole["parts_page_versions"], earlier, "{whole}");
    assert!(
        told.contains(&format!(
            "Its parts: 1 correction(s), {earlier} page version(s) over 1 part(s)"
        )),
        "{told}"
    );
}

#[test]
fn a_page_with_only_the_step_back_announces_no_versions() {
    let mut tale = Tale::new();
    tale.words(&page_of(tale.id, ""));
    let room = tale.room();
    let kept = tisty_core::task_docs::of(&room.state, room.id)
        .unwrap()
        .file
        .clone();
    let docs = room.paths.docs();
    let body = std::fs::read_to_string(tisty_core::docs::resolve(&docs, &kept).unwrap()).unwrap();
    // Written again by the history's own hand, so the next rewrite finds who wrote it last.
    std::fs::remove_file(tisty_core::docs::resolve(&docs, &kept).unwrap()).unwrap();
    let at = |seconds: i64| jiff::Timestamp::from_second(1_800_000_000 + seconds).unwrap();
    let first = tisty_core::history::Writer::at(room.paths.data(), None, at(0));
    tisty_core::docs::create_named_by(&docs, &first, &kept, &body).unwrap();
    // One rewrite right after: the cut keeps nothing, only the step back stays.
    let by = tisty_core::history::Writer::at(room.paths.data(), None, at(60));
    let now = tisty_core::docs::print_of_text(&body);
    tisty_core::docs::rewrite(&docs, &by, &kept, &format!("{body}\nmore\n"), &now).unwrap();
    assert_eq!(
        tisty_core::history::versions(room.paths.data(), &kept).len(),
        1
    );
    assert!(tisty_core::history::kept_earlier(room.paths.data(), &kept).is_empty());

    let (told, whole) = room.index();

    assert!(!told.contains("page version(s)"), "{told}");
    assert!(whole.get("corrections").is_none(), "{whole}");
}

fn ticked_and_discarded(ticked: usize, discarded: usize) -> (Room, TaskId) {
    let mut tale = Tale::new();
    let part = small_part(&mut tale, "Pruned");
    on_part(&mut tale, part, |tale| {
        for n in 0..ticked {
            let step = tale.step(&format!("Do {n}"));
            tale.done(step);
        }
        for n in 0..discarded {
            let step = tale.step(&format!("Drop {n}"));
            tale.set_aside(step, "Out of scope");
        }
    });
    (tale.room(), part)
}

#[test]
fn a_part_line_says_how_many_steps_were_discarded_beside_its_count() {
    let (room, part) = ticked_and_discarded(2, 5);

    let (told, whole) = room.index();

    assert!(told.contains("2 of 2 steps, 5 discarded"), "{told}");
    assert_eq!(part_in(&whole, part)["discarded"], 5, "{whole}");
}

#[test]
fn a_part_line_with_nothing_discarded_is_as_it_was() {
    let (room, part) = ticked_and_discarded(2, 0);

    let (told, whole) = room.index();

    assert!(told.contains("2 of 2 steps"), "{told}");
    assert!(!told.contains("discarded"), "{told}");
    assert!(part_in(&whole, part).get("discarded").is_none(), "{whole}");
}

#[test]
fn a_part_whose_every_step_was_discarded_says_so() {
    let (room, part) = ticked_and_discarded(0, 3);

    let (told, whole) = room.index();

    assert!(told.contains("0 of 0 steps, 3 discarded"), "{told}");
    assert_eq!(part_in(&whole, part)["discarded"], 3, "{whole}");
}
