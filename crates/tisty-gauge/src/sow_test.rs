use tisty_core::model::{AGENT_TAG, Status};

use super::*;

fn small() -> Sowing {
    Sowing {
        open: 20,
        closed: 10,
        docs: 12,
        big_doc_bytes: 8 * 1024,
        seed: 1,
    }
}

fn today() -> Date {
    jiff::civil::date(2026, 6, 15)
}

fn sown_in(room: &tempfile::TempDir) -> (Sown, State) {
    let sown = sow(room.path(), &small(), today()).unwrap();
    let state = tisty_core::cache::project(&sown.paths.store(), sown.paths.cache()).unwrap();
    (sown, state)
}

#[test]
fn a_small_sowing_leaves_at_least_the_open_tasks_asked_for() {
    let room = tempfile::tempdir().unwrap();
    let (_, state) = sown_in(&room);
    let open = state
        .tasks
        .values()
        .filter(|task| task.status == Status::Open)
        .count();
    assert!(open >= 20, "only {open} open");
}

#[test]
fn every_listed_open_task_is_open() {
    let room = tempfile::tempdir().unwrap();
    let (sown, state) = sown_in(&room);
    assert!(!sown.person_open.is_empty());
    assert!(!sown.agent_open.is_empty());
    for id in sown.person_open.iter().chain(&sown.agent_open) {
        assert_eq!(state.tasks[id].status, Status::Open);
    }
}

#[test]
fn the_agent_tasks_carry_the_agent_tag() {
    let room = tempfile::tempdir().unwrap();
    let (sown, state) = sown_in(&room);
    for id in &sown.agent_open {
        assert!(
            state.tasks[id]
                .tags
                .iter()
                .any(|tag| tag.as_str() == AGENT_TAG),
            "{id} lacks the agent tag"
        );
    }
}

#[test]
fn some_open_task_has_ticked_and_unticked_steps() {
    let room = tempfile::tempdir().unwrap();
    let (_, state) = sown_in(&room);
    assert!(state.tasks.values().any(|task| {
        task.status == Status::Open
            && task.steps.iter().any(|step| step.done)
            && task.steps.iter().any(|step| !step.done)
    }));
}

#[test]
fn some_task_is_part_of_another() {
    let room = tempfile::tempdir().unwrap();
    let wider = Sowing {
        open: 60,
        ..small()
    };
    let sown = sow(room.path(), &wider, today()).unwrap();
    let state = tisty_core::cache::project(&sown.paths.store(), sown.paths.cache()).unwrap();
    assert!(state.tasks.values().any(|task| task.part_of.is_some()));
}

#[test]
fn some_document_names_a_closed_task_it_goes_with() {
    let room = tempfile::tempdir().unwrap();
    let (_, state) = sown_in(&room);
    assert!(state.docs.values().any(|kept| {
        kept.with_task
            .and_then(|id| state.tasks.get(&id))
            .is_some_and(|task| task.status != Status::Open)
    }));
}

#[test]
fn the_documents_carry_tags() {
    let room = tempfile::tempdir().unwrap();
    let (_, state) = sown_in(&room);
    assert!(state.docs.len() >= 12);
    assert!(state.docs.values().any(|kept| !kept.tags.is_empty()));
}

#[test]
fn the_big_and_the_small_document_are_files_under_the_documents_folder() {
    let room = tempfile::tempdir().unwrap();
    let (sown, _) = sown_in(&room);
    let root = sown.paths.docs();
    let big = tisty_core::docs::read(&root, &sown.big_doc).unwrap();
    let little = tisty_core::docs::read(&root, &sown.small_doc).unwrap();
    assert!(big.len() > little.len());
    assert!(big.len() >= 8 * 1024);
}
