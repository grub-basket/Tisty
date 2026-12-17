use super::Session;
use tisty_core::{Op, Paths};

struct Desk {
    paths: Paths,
    _tmp: tempfile::TempDir,
}

fn desk() -> Desk {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    Desk { _tmp: tmp, paths }
}

fn a_page_under(session: &mut Session, up: Option<tisty_core::model::DocId>) -> String {
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, "# A note")
            .unwrap();
    session
        .commit(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: made.id.clone(),
                order: tisty_core::order::first(),
                folder: None,
                page_of: up,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    made.id
}

fn ledgered(desk: &Desk, files: &[&str]) {
    let mut said = tisty_core::docs::Carried::read(desk.paths.data());
    for file in files {
        said.keep(file, "a print");
    }
    said.save(desk.paths.data()).unwrap();
}

fn there(desk: &Desk, file: &str) -> bool {
    tisty_core::docs::resolve(&desk.paths.docs(), file).is_ok_and(|at| at.exists())
}

fn named(session: &Session, file: &str) -> tisty_core::model::DocId {
    session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .unwrap()
        .id
}

#[test]
fn deleting_a_document_keeps_its_pages_on_the_disk_and_in_the_trash() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let parent = a_page_under(&mut session, None);
    let up = named(&session, &parent);
    let page = a_page_under(&mut session, Some(up));
    ledgered(&desk, &[&parent, &page]);

    session.drop_doc(&up.to_string()).unwrap();

    assert!(session.state.docs.is_empty(), "neither is named any more");
    assert_eq!(session.state.trash.len(), 2);
    assert!(session.state.shed.is_empty());
    for file in [&parent, &page] {
        assert!(there(&desk, file), "{file} left the disk");
    }
    assert!(
        tisty_core::docs::Carried::read(desk.paths.data())
            .of(&parent)
            .is_some()
    );
}

#[test]
fn purging_a_document_takes_its_pages_off_the_disk_and_out_of_the_log() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let parent = a_page_under(&mut session, None);
    let up = named(&session, &parent);
    let page = a_page_under(&mut session, Some(up));
    ledgered(&desk, &[&parent, &page]);
    session.drop_doc(&up.to_string()).unwrap();

    session.purge_doc(&up.to_string()).unwrap();

    assert!(session.state.docs.is_empty());
    assert!(session.state.trash.is_empty());
    for file in [&parent, &page] {
        assert!(!there(&desk, file), "{file} stayed on the disk");
    }
    assert!(
        tisty_core::docs::Carried::read(desk.paths.data())
            .of(&parent)
            .is_none()
    );
}

#[test]
fn a_page_the_archive_holds_through_its_document_is_not_deleted() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let parent = a_page_under(&mut session, None);
    let up = named(&session, &parent);
    let page = a_page_under(&mut session, Some(up));
    let leaf = named(&session, &page);
    session.commit(Op::DocArchive { id: leaf }).unwrap();
    session.commit(Op::DocArchive { id: up }).unwrap();
    ledgered(&desk, &[&parent, &page]);

    assert!(
        session.drop_doc(&leaf.to_string()).is_err(),
        "deleting has no undo, and the archive keeps what it holds"
    );
    assert!(there(&desk, &page), "and the file is still on the disk");
}

#[test]
fn a_file_that_will_not_go_when_purged_leaves_the_rest_purged_and_is_swept_at_the_next_opening() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let parent = a_page_under(&mut session, None);
    let up = named(&session, &parent);
    let page = a_page_under(&mut session, Some(up));

    ledgered(&desk, &[&parent, &page]);

    let at = tisty_core::docs::resolve(&desk.paths.docs(), &parent).unwrap();
    std::fs::remove_file(&at).unwrap();
    std::fs::create_dir(&at).unwrap();

    session.drop_doc(&up.to_string()).unwrap();
    session
        .purge_doc(&up.to_string())
        .expect("the log is the truth, so a file left behind is not a refusal");
    assert!(session.state.docs.is_empty(), "both are gone from the log");
    assert!(session.state.trash.is_empty());
    assert!(
        !there(&desk, &page),
        "the run carried on past the one that would not go"
    );
    assert!(
        session.state.shed.contains(&parent),
        "the one that stayed is still swept for"
    );
    let said = tisty_core::docs::Carried::read(desk.paths.data());
    assert!(
        said.of(&parent).is_none() && said.of(&page).is_none(),
        "and the ledger forgets both either way"
    );

    std::fs::remove_dir(&at).unwrap();
    std::fs::write(&at, b"# A note").unwrap();
    drop(session);
    let session = Session::at(desk.paths.clone()).unwrap();
    assert!(
        !there(&desk, &parent),
        "the shed is taken out when the window opens"
    );
    drop(session);
}

#[test]
fn a_name_that_is_not_a_document_deletes_nothing() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);

    assert!(session.drop_doc(&file).is_err(), "a file name is not an id");
    assert!(session.drop_doc("nonsense").is_err());
    assert!(there(&desk, &file));
    assert_eq!(session.state.docs.len(), 1);
}

#[test]
fn a_stray_file_is_taken_in_and_then_cannot_be_taken_in_twice() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, "# Minuta")
            .unwrap();

    assert_eq!(
        tisty_core::docs::strayed(&desk.paths.docs(), &[]).len(),
        1,
        "nothing names it yet"
    );
    let took = session.take_in(&made.id).unwrap();
    assert_eq!(took.title, "Minuta");
    assert!(session.state.docs.values().any(|one| one.file == made.id));
    assert!(session.take_in(&made.id).is_err(), "not twice");
}

#[test]
fn a_file_the_log_still_names_is_not_let_go_of() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);

    assert!(
        session.let_go_of(&file).is_err(),
        "the log names it, so it stays"
    );
    assert!(there(&desk, &file));
}

#[test]
fn a_stray_file_nobody_names_is_let_go_of() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, "# Suelto")
            .unwrap();

    session.let_go_of(&made.id).unwrap();
    assert!(!there(&desk, &made.id));
    assert!(session.state.docs.is_empty(), "and no event was written");
}

#[test]
fn a_file_the_log_already_shed_is_not_taken_in() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    session.drop_doc(&id.to_string()).unwrap();
    session.purge_doc(&id.to_string()).unwrap();

    std::fs::write(
        tisty_core::docs::resolve(&desk.paths.docs(), &file).unwrap(),
        b"# Vuelve",
    )
    .unwrap();
    assert!(
        session.take_in(&file).is_err(),
        "the next sweep would only take it again"
    );
    assert!(session.state.docs.is_empty());
}

#[test]
fn a_file_waiting_in_the_trash_is_neither_taken_in_nor_let_go_of() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    session.drop_doc(&id.to_string()).unwrap();

    assert_eq!(session.take_in(&file).unwrap_err().code, "inTrash");
    assert_eq!(session.let_go_of(&file).unwrap_err().code, "stillKept");
    assert!(there(&desk, &file));
    assert!(session.state.docs.is_empty());
    assert_eq!(session.state.trash.len(), 1);
}

#[test]
fn a_document_the_person_deletes_keeps_its_history_until_it_is_purged() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    tisty_core::docs::write_by(&session.paths.docs(), &session.writer(), &file, "# Another")
        .unwrap();
    assert_eq!(
        tisty_core::history::versions(desk.paths.data(), &file).len(),
        1
    );

    session.drop_doc(&id.to_string()).unwrap();

    assert!(there(&desk, &file));
    assert_eq!(
        tisty_core::history::versions(desk.paths.data(), &file).len(),
        1
    );

    session.purge_doc(&id.to_string()).unwrap();

    assert!(!there(&desk, &file));
    assert!(tisty_core::history::versions(desk.paths.data(), &file).is_empty());
    assert!(
        !desk
            .paths
            .data()
            .join(tisty_core::history::FOLDER)
            .join(&file)
            .exists()
    );
}

#[test]
fn a_step_page_file_found_on_disk_is_taken_in_under_its_words_with_its_own_id() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let task = ulid::Ulid::generate();
    let step = ulid::Ulid::generate();
    session
        .commit(Op::TaskAdd {
            id: task,
            d: tisty_core::event::TaskAdd::new("Rina's booster", "a0"),
        })
        .unwrap();
    session
        .commit(Op::StepAdd {
            id: task,
            d: tisty_core::event::StepAdd {
                step,
                text: "Book the vet".into(),
                order: "a".into(),
            },
        })
        .unwrap();
    let file = tisty_core::step_pages::step_file_at(task, 1, step, 1);
    tisty_core::docs::write(&desk.paths.docs(), &file, "# Book the vet\n").unwrap();

    session.take_in(&file).unwrap();

    let page = tisty_core::step_pages::step_owned(&file).unwrap();
    let kept = &session.state.docs[&page.id];
    assert_eq!(kept.file, file);
    assert_eq!(kept.step_of, Some(step));
    assert_eq!(kept.page_of, Some(page.under));
    assert_eq!(session.state.of_a_task(kept), Some(task));
    assert_eq!(session.state.papers().count(), 0);
}

#[test]
fn a_second_turn_step_page_found_on_disk_is_taken_in_under_the_first_turn_s_words_without_a_twin() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let first = ulid::Ulid::generate();
    let second = ulid::Ulid::generate();
    let step = ulid::Ulid::generate();
    session
        .commit(Op::TaskAdd {
            id: first,
            d: tisty_core::event::TaskAdd::new("Water the plants", "a0"),
        })
        .unwrap();
    session
        .commit(Op::TaskDone {
            id: first,
            filled: false,
        })
        .unwrap();
    let mut next = tisty_core::event::TaskAdd::new("Water the plants", "a1");
    next.after = Some(first);
    session
        .commit(Op::TaskAdd {
            id: second,
            d: next,
        })
        .unwrap();
    session
        .commit(Op::StepAdd {
            id: second,
            d: tisty_core::event::StepAdd {
                step,
                text: "Water".into(),
                order: "a".into(),
            },
        })
        .unwrap();
    let file = tisty_core::step_pages::step_file_at(first, 1, step, 1);
    tisty_core::docs::write(
        &desk.paths.docs(),
        &file,
        "# Water
",
    )
    .unwrap();

    session.take_in(&file).unwrap();

    let page = tisty_core::step_pages::step_owned(&file).unwrap();
    assert_eq!(page.step(&session.state), Some(step));
    let kept = &session.state.docs[&page.id];
    assert_eq!(kept.file, file);
    assert_eq!(kept.step_of, Some(step));
    assert_eq!(kept.page_of, Some(page.under));
    assert_eq!(session.state.of_a_task(kept), Some(first));
    assert_eq!(
        session
            .state
            .docs
            .values()
            .filter(|one| one.step_of == Some(step))
            .count(),
        1
    );
    assert_eq!(session.state.papers().count(), 0);
}

fn copied_in(source: &std::path::Path, root: &std::path::Path) -> tisty_core::attach::Kept {
    use tisty_core::attach::keep;
    keep(source, root, tisty_core::attach::COPIED_IN_DOC).unwrap()
}

fn later(days: i64) -> jiff::Timestamp {
    jiff::Timestamp::now()
        .checked_add(jiff::SignedDuration::from_hours(24 * days))
        .unwrap()
}

#[test]
fn restoring_a_deleted_document_brings_it_and_its_pages_back() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let parent = a_page_under(&mut session, None);
    let up = named(&session, &parent);
    let page = a_page_under(&mut session, Some(up));
    let leaf = named(&session, &page);
    session.drop_doc(&up.to_string()).unwrap();

    session.restore_doc(&up.to_string()).unwrap();

    assert!(session.state.trash.is_empty());
    assert_eq!(session.state.docs.len(), 2);
    assert_eq!(session.state.docs[&leaf].page_of, Some(up));
    assert!(there(&desk, &parent) && there(&desk, &page));
}

#[test]
fn restoring_or_purging_what_is_not_in_the_trash_is_refused() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);

    assert_eq!(
        session.restore_doc(&id.to_string()).unwrap_err().code,
        "notInTrash"
    );
    assert_eq!(
        session.purge_doc(&id.to_string()).unwrap_err().code,
        "notInTrash"
    );
    assert_eq!(
        session.restore_doc("nonsense").unwrap_err().code,
        "noSuchDoc"
    );
    assert_eq!(session.purge_doc("nonsense").unwrap_err().code, "noSuchDoc");
    assert!(there(&desk, &file));
    assert_eq!(session.state.docs.len(), 1);
}

#[test]
fn purging_a_document_takes_its_carried_print_and_its_draft_too() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    ledgered(&desk, &[&file]);
    let draft = desk.paths.drafts().join(format!("doc-{file}.json"));
    crate::answers::drafting::kept_in(
        &desk.paths.drafts(),
        &crate::answers::drafting::KeptDraft {
            key: file.clone(),
            words: "# Typed".into(),
            base: "# A note".into(),
            at: 1,
            sent: Vec::new(),
        },
    )
    .unwrap();
    assert!(draft.exists());

    session.drop_doc(&id.to_string()).unwrap();
    assert!(draft.exists(), "a restore would want the typing back");

    session.purge_doc(&id.to_string()).unwrap();

    assert!(!draft.exists());
    assert!(
        tisty_core::docs::Carried::read(desk.paths.data())
            .of(&file)
            .is_none()
    );
    assert!(!there(&desk, &file));
    assert!(session.state.shed.contains(&file));
    assert!(session.state.is_erased(id));
}

#[test]
fn emptying_the_trash_purges_every_row_and_counts_the_documents() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let first = a_page_under(&mut session, None);
    let second = a_page_under(&mut session, None);
    let kept = a_page_under(&mut session, None);
    let up = named(&session, &first);
    let page = a_page_under(&mut session, Some(up));
    for file in [&first, &second] {
        let id = named(&session, file);
        session.drop_doc(&id.to_string()).unwrap();
    }

    assert_eq!(session.state.trash.len(), 3);
    assert_eq!(session.empty_trash().unwrap(), 2);

    assert!(session.state.trash.is_empty());
    for file in [&first, &second, &page] {
        assert!(!there(&desk, file), "{file} stayed on the disk");
    }
    assert!(there(&desk, &kept));
    assert_eq!(session.state.docs.len(), 1);
    assert_eq!(session.empty_trash().unwrap(), 0);
}

#[test]
fn what_waited_thirty_days_is_purged_and_what_waited_twenty_nine_is_not() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    session.drop_doc(&id.to_string()).unwrap();

    session.purge_due(later(29));

    assert!(session.state.trash.contains_key(&id));
    assert!(there(&desk, &file));

    session.purge_due(later(31));

    assert!(session.state.trash.is_empty());
    assert!(!there(&desk, &file));
    assert!(session.state.shed.contains(&file));
}

#[test]
fn a_document_restored_before_the_thirty_days_is_not_purged_after_them() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    session.drop_doc(&id.to_string()).unwrap();
    session.restore_doc(&id.to_string()).unwrap();

    session.purge_due(later(60));

    assert!(session.state.docs.contains_key(&id));
    assert!(there(&desk, &file));
}

#[test]
fn a_file_in_the_trash_cannot_be_written() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    assert!(crate::answers::papers::writable(&session.state, &file).is_ok());

    session.drop_doc(&id.to_string()).unwrap();

    assert_eq!(
        crate::answers::papers::writable(&session.state, &file)
            .unwrap_err()
            .code,
        "inTrash"
    );
    session.restore_doc(&id.to_string()).unwrap();
    assert!(crate::answers::papers::writable(&session.state, &file).is_ok());
}

#[test]
fn an_attachment_only_a_trashed_document_names_survives_the_sweep_and_the_restore() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    let source = desk.paths.data().join("foto.png");
    std::fs::write(&source, b"picture").unwrap();
    let kept = copied_in(&source, desk.paths.data());
    tisty_core::docs::write(
        &desk.paths.docs(),
        &file,
        &format!("# A note\n\n![foto]({})\n", kept.at),
    )
    .unwrap();
    let held =
        || tisty_core::attach::resolve(&kept.at, desk.paths.data()).is_ok_and(|at| at.is_file());
    assert!(held());

    session.drop_doc(&id.to_string()).unwrap();
    session.tidy_up(true);

    assert!(held(), "the sweep took what the trash still points at");
    assert_eq!(
        session
            .retire(
                std::slice::from_ref(&kept.at),
                tisty_core::attach::Retired::Unused
            )
            .unwrap_err()
            .code,
        "stillReferenced"
    );
    assert!(
        session
            .adrift(&session.pointed_at().unwrap())
            .items
            .is_empty()
    );

    session.restore_doc(&id.to_string()).unwrap();
    session.tidy_up(true);

    assert!(held());
}

#[test]
fn a_thrown_document_waits_while_another_machine_has_not_been_heard_past_the_deadline() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    tisty_core::docs::write_by(&session.paths.docs(), &session.writer(), &file, "# Another")
        .unwrap();
    session.drop_doc(&id.to_string()).unwrap();
    let other = tisty_core::DeviceId("dev_other".into());
    std::sync::Arc::make_mut(&mut session.state)
        .devices
        .insert(other.clone());
    std::sync::Arc::make_mut(&mut session.state)
        .heard
        .insert(other, 0);

    session.purge_due(later(31));

    assert!(session.state.trash.contains_key(&id));
    assert!(there(&desk, &file));
    assert_eq!(
        tisty_core::history::versions(desk.paths.data(), &file).len(),
        1
    );
}

#[test]
fn a_thrown_document_goes_once_every_other_machine_has_been_heard_past_the_deadline() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    session.drop_doc(&id.to_string()).unwrap();
    let other = tisty_core::DeviceId("dev_other".into());
    std::sync::Arc::make_mut(&mut session.state)
        .devices
        .insert(other.clone());
    std::sync::Arc::make_mut(&mut session.state)
        .heard
        .insert(other, later(32).as_second());

    session.purge_due(later(31));

    assert!(session.state.trash.is_empty());
    assert!(!there(&desk, &file));
}

#[test]
fn a_document_cannot_be_restored_past_its_thirty_days() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let file = a_page_under(&mut session, None);
    let id = named(&session, &file);
    session.drop_doc(&id.to_string()).unwrap();
    std::sync::Arc::make_mut(&mut session.state)
        .trash
        .get_mut(&id)
        .unwrap()
        .at = later(-40);

    let refused = session.restore_doc(&id.to_string());

    assert_eq!(refused.unwrap_err().code, "notInTrash");
    assert!(session.state.trash.contains_key(&id));
    assert!(there(&desk, &file));
}
