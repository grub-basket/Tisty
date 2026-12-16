use super::*;
use crate::event::{DeviceKind, DocAdd, FolderAdd, Said};
use crate::model::FolderId;
use crate::{Op, State};
use ulid::Ulid;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

fn ev(device: &str, ms: i64, op: Op) -> Event {
    Event::new(
        DeviceId(device.into()),
        jiff::Timestamp::from_millisecond(ms).unwrap(),
        op,
    )
}

fn at(ms: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_millisecond(ms).unwrap()
}

fn added(file: &str, folder: Option<FolderId>, page_of: Option<DocId>) -> (DocId, Op) {
    let id = Ulid::generate();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: None,
        file: file.into(),
        order: "a0".into(),
        folder,
        page_of,
        task_of: None,
        edited: None,
    };
    (id, Op::DocAdd { id, d })
}

fn folder(name: &str) -> (FolderId, Op) {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: name.into(),
        order: "a0".into(),
        parent: None,
        icon: None,
        color: None,
        computer: None,
    };
    (id, Op::FolderAdd { id, d })
}

fn trash(id: DocId) -> Op {
    Op::DocTrash { id, with: None }
}

fn merged(mut events: Vec<Event>) -> State {
    events.sort_by_key(|one| one.timestamp);
    State::replay(&events)
}

#[test]
fn trashing_a_document_moves_it_and_its_pages_out_of_the_live_rows_and_keeps_the_file() {
    let (book, add_book) = added("dev_a-1", None, None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let state = State::replay(&[
        ev("dev_a", 1, add_book),
        ev("dev_a", 2, add_page),
        ev("dev_a", 3, trash(book)),
    ]);

    assert!(state.docs.is_empty());
    assert_eq!(state.trash.len(), 2);
    assert_eq!(state.trash[&book].with, None);
    assert_eq!(state.trash[&page].with, Some(book));
    assert_eq!(state.trash[&book].at, at(3));
    assert_eq!(state.trash[&book].by, DeviceId("dev_a".into()));
    assert!(state.shed.is_empty());
    assert!(!state.is_erased(book));
    assert!(holds_file(&state, "dev_a-1"));
    assert!(holds_file(&state, "dev_a-2"));
    assert!(!holds_file(&state, "dev_a-3"));
}

#[test]
fn only_the_top_of_a_trashed_family_is_picked_for_the_list() {
    let (book, add_book) = added("dev_a-1", None, None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let (loose, add_loose) = added("dev_a-3", None, None);
    let state = State::replay(&[
        ev("dev_a", 1, add_book),
        ev("dev_a", 2, add_page),
        ev("dev_a", 3, add_loose),
        ev("dev_a", 4, trash(book)),
        ev("dev_a", 5, trash(loose)),
    ]);

    let ids: Vec<DocId> = picked(&state, at(0))
        .iter()
        .map(|row| row.kept.id)
        .collect();

    assert_eq!(ids, vec![loose, book]);
    assert_eq!(
        along(&state, book)
            .iter()
            .map(|row| row.kept.id)
            .collect::<Vec<_>>(),
        vec![page]
    );
    assert!(along(&state, loose).is_empty());
    assert_eq!(files(&state).count(), 3);
}

#[test]
fn trashing_something_unknown_or_already_trashed_changes_nothing() {
    let (doc, add) = added("dev_a-1", None, None);
    let once = State::replay(&[ev("dev_a", 1, add.clone()), ev("dev_a", 2, trash(doc))]);
    let twice = State::replay(&[
        ev("dev_a", 1, add),
        ev("dev_a", 2, trash(doc)),
        ev("dev_b", 3, trash(doc)),
        ev("dev_b", 4, trash(Ulid::generate())),
    ]);

    assert_eq!(once.trash, twice.trash);
    assert_eq!(twice.trash[&doc].at, at(2));
}

#[test]
fn restoring_puts_the_document_and_its_pages_back_where_they_were() {
    let (home, add_home) = folder("home");
    let (book, add_book) = added("dev_a-1", Some(home), None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let state = State::replay(&[
        ev("dev_a", 1, add_home),
        ev("dev_a", 2, add_book),
        ev("dev_a", 3, add_page),
        ev("dev_a", 4, trash(book)),
        ev("dev_a", 5, Op::DocRestore { id: book }),
    ]);

    assert!(state.trash.is_empty());
    assert_eq!(state.docs[&book].folder, Some(home));
    assert_eq!(state.docs[&page].page_of, Some(book));
}

#[test]
fn restoring_after_the_folder_was_deleted_leaves_the_document_loose() {
    let (home, add_home) = folder("home");
    let (doc, add) = added("dev_a-1", Some(home), None);
    let state = State::replay(&[
        ev("dev_a", 1, add_home),
        ev("dev_a", 2, add),
        ev("dev_a", 3, trash(doc)),
        ev("dev_a", 4, Op::FolderDelete { id: home }),
        ev("dev_a", 5, Op::DocRestore { id: doc }),
    ]);

    assert!(!state.folders.contains_key(&home));
    assert_eq!(state.docs[&doc].folder, None);
}

#[test]
fn restoring_a_page_whose_parent_is_gone_makes_it_a_document_of_its_own() {
    let (book, add_book) = added("dev_a-1", None, None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let state = State::replay(&[
        ev("dev_a", 1, add_book),
        ev("dev_a", 2, add_page),
        ev("dev_a", 3, trash(book)),
        ev("dev_a", 4, Op::DocRestore { id: page }),
    ]);

    assert_eq!(state.docs[&page].page_of, None);
    assert!(state.trash.contains_key(&book));
}

#[test]
fn restoring_something_not_in_the_trash_changes_nothing() {
    let (doc, add) = added("dev_a-1", None, None);
    let state = State::replay(&[
        ev("dev_a", 1, add),
        ev("dev_a", 2, Op::DocRestore { id: doc }),
        ev(
            "dev_a",
            3,
            Op::DocRestore {
                id: Ulid::generate(),
            },
        ),
    ]);

    assert!(state.docs.contains_key(&doc));
    assert!(state.trash.is_empty());
}

#[test]
fn a_purge_naming_the_throw_sheds_the_files_and_erases_the_ids() {
    let (book, add_book) = added("dev_a-1", None, None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let state = State::replay(&[
        ev("dev_a", 1, add_book),
        ev("dev_a", 2, add_page),
        ev("dev_a", 3, trash(book)),
        ev(
            "dev_a",
            4,
            Op::DocPurge {
                id: book,
                thrown: at(3),
            },
        ),
    ]);

    assert!(state.trash.is_empty());
    assert!(state.docs.is_empty());
    assert!(state.shed.contains("dev_a-1"));
    assert!(state.shed.contains("dev_a-2"));
    assert!(state.is_erased(book));
    assert!(state.is_erased(page));
}

#[test]
fn a_purge_naming_another_throw_is_ignored() {
    let (doc, add) = added("dev_a-1", None, None);
    let state = State::replay(&[
        ev("dev_a", 1, add),
        ev("dev_a", 3, trash(doc)),
        ev(
            "dev_b",
            4,
            Op::DocPurge {
                id: doc,
                thrown: at(2),
            },
        ),
    ]);

    assert!(state.trash.contains_key(&doc));
    assert!(state.shed.is_empty());
    assert!(!state.is_erased(doc));
}

#[test]
fn a_purge_of_an_older_throw_does_not_take_a_document_thrown_again() {
    let (doc, add) = added("dev_a-1", None, None);
    let state = merged(vec![
        ev("dev_a", 1, add),
        ev("dev_a", 2, trash(doc)),
        ev("dev_a", 3, Op::DocRestore { id: doc }),
        ev("dev_a", 4, trash(doc)),
        ev(
            "dev_b",
            5,
            Op::DocPurge {
                id: doc,
                thrown: at(2),
            },
        ),
    ]);

    assert!(state.trash.contains_key(&doc));
    assert_eq!(state.trash[&doc].at, at(4));
    assert!(!state.is_erased(doc));
}

#[test]
fn a_restore_on_one_machine_beats_a_purge_on_another_that_comes_after_it() {
    let (doc, add) = added("dev_a-1", None, None);
    let thrown = 1_000;
    let restored = thrown + 29 * DAY_MS;
    let purged = thrown + 30 * DAY_MS;
    let state = merged(vec![
        ev("dev_a", 1, add),
        ev("dev_a", thrown, trash(doc)),
        ev(
            "dev_b",
            purged,
            Op::DocPurge {
                id: doc,
                thrown: at(thrown),
            },
        ),
        ev("dev_a", restored, Op::DocRestore { id: doc }),
    ]);

    assert!(state.docs.contains_key(&doc));
    assert!(state.trash.is_empty());
    assert!(state.shed.is_empty());
    assert!(!state.is_erased(doc));
}

#[test]
fn a_purge_with_nothing_after_it_takes_the_document_for_good() {
    let (doc, add) = added("dev_a-1", None, None);
    let thrown = 1_000;
    let state = merged(vec![
        ev("dev_a", 1, add),
        ev("dev_a", thrown, trash(doc)),
        ev(
            "dev_b",
            thrown + 30 * DAY_MS,
            Op::DocPurge {
                id: doc,
                thrown: at(thrown),
            },
        ),
        ev("dev_a", thrown + 31 * DAY_MS, Op::DocRestore { id: doc }),
    ]);

    assert!(state.docs.is_empty());
    assert!(state.trash.is_empty());
    assert!(state.is_erased(doc));
    assert!(state.shed.contains("dev_a-1"));
}

#[test]
fn nothing_is_due_before_thirty_days_and_everything_is_after_with_the_clock_advanced() {
    let (doc, add) = added("dev_a-1", None, None);
    let (page, add_page) = added("dev_a-2", None, Some(doc));
    let thrown = 5_000;
    let state = State::replay(&[
        ev("dev_a", 1, add),
        ev("dev_a", 2, add_page),
        ev("dev_a", thrown, trash(doc)),
    ]);

    assert!(due(&state, at(thrown + 29 * DAY_MS), &DeviceId("dev_a".into())).is_empty());
    assert!(
        due(
            &state,
            at(thrown + 30 * DAY_MS - 1),
            &DeviceId("dev_a".into())
        )
        .is_empty()
    );
    let gone = due(&state, at(thrown + 30 * DAY_MS), &DeviceId("dev_a".into()));
    assert_eq!(gone.len(), 1);
    assert_eq!(
        gone[0],
        Op::DocPurge {
            id: doc,
            thrown: at(thrown)
        }
    );
    assert_eq!(
        due(&state, at(thrown + 31 * DAY_MS), &DeviceId("dev_a".into())),
        gone
    );

    let mut forever = state.clone();
    for op in gone {
        forever.apply(&ev("dev_a", thrown + 31 * DAY_MS, op));
    }
    assert!(forever.trash.is_empty());
    assert!(forever.is_erased(doc));
    assert!(forever.is_erased(page));
}

#[test]
fn the_days_a_throw_is_kept_run_from_the_throw_itself() {
    let (doc, add) = added("dev_a-1", None, None);
    let state = State::replay(&[ev("dev_a", 1, add), ev("dev_a", 7, trash(doc))]);

    assert_eq!(state.trash[&doc].until(), at(7 + KEPT_FOR_DAYS * DAY_MS));
    assert_eq!(KEPT_FOR_DAYS, 30);
}

#[test]
fn a_word_about_a_trashed_document_still_lands_on_its_row() {
    let (doc, add) = added("dev_a-1", None, None);
    let state = State::replay(&[
        ev("dev_a", 1, add),
        ev("dev_a", 2, trash(doc)),
        ev(
            "dev_a",
            3,
            Op::DocSaid {
                id: doc,
                d: Said {
                    title: "Renamed".into(),
                    ..Said::default()
                },
            },
        ),
    ]);

    assert!(state.docs.is_empty());
    assert_eq!(state.trash[&doc].kept.title.as_deref(), Some("Renamed"));
    assert_eq!(state.trash[&doc].at, at(2));
}

#[test]
fn a_word_that_left_before_the_throw_reached_here_is_kept_through_a_restore() {
    let (doc, add) = added("dev_a-1", None, None);
    let state = merged(vec![
        ev("dev_a", 1, add),
        ev("dev_a", 2, trash(doc)),
        ev(
            "dev_b",
            3,
            Op::DocSaid {
                id: doc,
                d: Said {
                    title: "Late".into(),
                    ..Said::default()
                },
            },
        ),
        ev("dev_a", 4, Op::DocRestore { id: doc }),
    ]);

    assert_eq!(state.docs[&doc].title.as_deref(), Some("Late"));
}

#[test]
fn deleting_a_trashed_document_purges_it() {
    let (book, add_book) = added("dev_a-1", None, None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let state = State::replay(&[
        ev("dev_a", 1, add_book),
        ev("dev_a", 2, add_page),
        ev("dev_a", 3, trash(book)),
        ev("dev_a", 4, Op::DocDelete { id: book }),
    ]);

    assert!(state.trash.is_empty());
    assert!(state.shed.contains("dev_a-1"));
    assert!(state.shed.contains("dev_a-2"));
    assert!(state.is_erased(book));
    assert!(state.is_erased(page));
}

#[test]
fn adding_a_trashed_id_again_does_not_bring_it_back_live() {
    let (doc, add) = added("dev_a-1", None, None);
    let state = State::replay(&[
        ev("dev_a", 1, add.clone()),
        ev("dev_a", 2, trash(doc)),
        ev("dev_b", 3, add),
    ]);

    assert!(state.docs.is_empty());
    assert!(state.trash.contains_key(&doc));
}

#[test]
fn restoring_a_kin_language_brings_back_the_ones_thrown_with_it() {
    let (home, add_home) = added("dev_a-1", None, None);
    let (kin, add_kin) = added("dev_a-2", None, None);
    let state = State::replay(&[
        ev("dev_a", 1, add_home),
        ev("dev_a", 2, add_kin),
        ev(
            "dev_a",
            3,
            Op::DocTrash {
                id: kin,
                with: Some(home),
            },
        ),
        ev("dev_a", 4, trash(home)),
    ]);

    assert_eq!(state.trash[&kin].with, Some(home));
    assert_eq!(
        picked(&state, at(0))
            .iter()
            .map(|row| row.kept.id)
            .collect::<Vec<_>>(),
        vec![home]
    );

    let mut restored = state.clone();
    restored.apply(&ev("dev_a", 5, Op::DocRestore { id: home }));
    assert!(restored.docs.contains_key(&home));
    assert!(restored.docs.contains_key(&kin));
    assert!(restored.trash.is_empty());
}

#[test]
fn purging_a_document_takes_the_kin_thrown_with_it() {
    let (home, add_home) = added("dev_a-1", None, None);
    let (kin, add_kin) = added("dev_a-2", None, None);
    let state = State::replay(&[
        ev("dev_a", 1, add_home),
        ev("dev_a", 2, add_kin),
        ev(
            "dev_a",
            3,
            Op::DocTrash {
                id: kin,
                with: Some(home),
            },
        ),
        ev("dev_a", 4, trash(home)),
        ev(
            "dev_a",
            5,
            Op::DocPurge {
                id: home,
                thrown: at(4),
            },
        ),
    ]);

    assert!(state.trash.is_empty());
    assert!(state.is_erased(kin));
    assert!(state.shed.contains("dev_a-2"));
}

#[test]
fn a_throw_made_on_one_machine_is_in_the_replayed_state_of_another() {
    let (doc, add) = added("dev_a-1", None, None);
    let from_a = vec![ev("dev_a", 1, add), ev("dev_a", 2, trash(doc))];
    let mut on_b = State::default();
    for event in &from_a {
        on_b.apply(event);
    }
    let on_a = State::replay(&from_a);

    assert_eq!(on_b.trash, on_a.trash);
    assert_eq!(on_b.trash[&doc].by, DeviceId("dev_a".into()));
    assert!(on_b.docs.is_empty());
}

#[test]
fn the_three_trash_ops_are_optional_and_serialize_under_their_names() {
    let id = Ulid::generate();
    let ops = [
        (trash(id), "doc.trash"),
        (Op::DocRestore { id }, "doc.restore"),
        (Op::DocPurge { id, thrown: at(9) }, "doc.purge"),
    ];

    for (op, name) in ops {
        assert!(op.is_optional(), "{name}");
        assert!(crate::event::KNOWN_OPS.contains(&name), "{name}");
        let json = serde_json::to_value(&op).unwrap();
        assert_eq!(json["op"], name);
        let back: Op = serde_json::from_value(json).unwrap();
        assert_eq!(back, op);
    }
}

#[test]
fn a_trash_row_round_trips_through_json_without_an_empty_with() {
    let (doc, add) = added("dev_a-1", None, None);
    let state = State::replay(&[ev("dev_a", 1, add), ev("dev_a", 2, trash(doc))]);

    let text = serde_json::to_string(&state.trash).unwrap();
    let back: std::collections::BTreeMap<DocId, Trashed> = serde_json::from_str(&text).unwrap();

    assert_eq!(back, state.trash);
    assert!(!text.contains("\"with\""));
}

#[test]
fn the_cache_keeps_the_trash_across_a_store_and_a_load() {
    let (book, add_book) = added("dev_a-1", None, None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let state = State::replay(&[
        ev("dev_a", 1, add_book),
        ev("dev_a", 2, add_page),
        ev("dev_a", 3, trash(book)),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let mut cache = crate::cache::Cache::open(dir.path())
        .unwrap()
        .expect("a cache opens");

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(back.trash, state.trash);
    assert_eq!(back.trash[&page].with, Some(book));
    assert!(back.docs.is_empty());
}

#[test]
fn undoing_a_throw_restores_it_and_undoing_a_restore_throws_it_again() {
    let (doc, add) = added("dev_a-1", None, None);
    let before = State::replay(&[ev("dev_a", 1, add), ev("dev_a", 2, trash(doc))]);

    let restore = ev("dev_a", 3, Op::DocRestore { id: doc });
    let thrown = ev("dev_a", 2, trash(doc));
    let empty = State::replay(&[ev("dev_a", 1, added("dev_a-1", None, None).1)]);

    assert_eq!(
        crate::undo::inverse(&restore, &before),
        Some(vec![Op::DocTrash {
            id: doc,
            with: None
        }])
    );
    assert_eq!(
        crate::undo::inverse(&thrown, &empty),
        Some(vec![Op::DocRestore {
            id: thrown.entity_id().unwrap()
        }])
    );
}

#[test]
fn an_assistant_cannot_throw_a_document_into_the_trash() {
    let (book, add_book) = added("dev_a-1", None, None);
    let state = State::replay(&[
        ev(
            "agent_x",
            1,
            Op::DeviceJoin {
                d: DeviceId("agent_x".into()),
                k: Some(crate::event::DeviceKind::Agent),
                p: None,
            },
        ),
        ev("dev_a", 2, add_book),
        ev("agent_x", 3, trash(book)),
    ]);

    assert!(state.docs.contains_key(&book));
    assert!(state.trash.is_empty());
}

fn joined(who: &str, kind: DeviceKind, ms: i64) -> Event {
    ev(
        who,
        ms,
        Op::DeviceJoin {
            d: DeviceId(who.into()),
            k: Some(kind),
            p: None,
        },
    )
}

fn me() -> DeviceId {
    DeviceId("dev_a".into())
}

#[test]
fn a_purge_waits_until_every_other_machine_has_been_heard_past_the_deadline() {
    let (doc, add) = added("dev_a-1", None, None);
    let thrown = 5_000;
    let deadline = thrown + 30 * DAY_MS;
    let mut log = vec![
        joined("dev_a", DeviceKind::Machine, 1),
        joined("dev_b", DeviceKind::Machine, 2),
        ev("dev_a", 3, add),
        ev("dev_a", thrown, trash(doc)),
    ];
    let quiet = merged(log.clone());

    assert!(due(&quiet, at(deadline + DAY_MS), &me()).is_empty());

    let (_, other) = added("dev_b-1", None, None);
    log.push(ev("dev_b", deadline + 5_000, other));
    let heard = merged(log);

    assert_eq!(due(&heard, at(deadline + DAY_MS), &me()).len(), 1);
}

#[test]
fn a_restore_stamped_before_the_deadline_that_arrives_late_keeps_the_document_alive() {
    let (doc, add) = added("dev_a-1", None, None);
    let thrown = 5_000;
    let mut log = vec![
        joined("dev_a", DeviceKind::Machine, 1),
        joined("dev_b", DeviceKind::Machine, 2),
        ev("dev_a", 3, add),
        ev("dev_a", thrown, trash(doc)),
    ];
    let before = merged(log.clone());
    assert!(due(&before, at(thrown + 31 * DAY_MS), &me()).is_empty());

    log.push(ev(
        "dev_b",
        thrown + 29 * DAY_MS,
        Op::DocRestore { id: doc },
    ));
    let after = merged(log);

    assert!(due(&after, at(thrown + 31 * DAY_MS), &me()).is_empty());
    assert!(after.docs.contains_key(&doc));
    assert!(after.trash.is_empty());
}

#[test]
fn a_restore_stamped_at_or_after_the_deadline_does_nothing() {
    let (doc, add) = added("dev_a-1", None, None);
    let thrown = 5_000;
    for late in [thrown + 30 * DAY_MS, thrown + 30 * DAY_MS + 1_000] {
        let state = merged(vec![
            ev("dev_a", 1, add.clone()),
            ev("dev_a", thrown, trash(doc)),
            ev("dev_b", late, Op::DocRestore { id: doc }),
        ]);

        assert!(state.docs.is_empty(), "{late}");
        assert!(state.trash.contains_key(&doc), "{late}");
    }
}

#[test]
fn a_removed_machine_and_an_assistant_do_not_hold_a_purge() {
    let (doc, add) = added("dev_a-1", None, None);
    let thrown = 5_000;
    let state = merged(vec![
        joined("dev_a", DeviceKind::Machine, 1),
        joined("dev_b", DeviceKind::Machine, 2),
        joined("dev_c", DeviceKind::Agent, 3),
        ev("dev_a", 4, add),
        ev("dev_a", thrown, trash(doc)),
        ev(
            "dev_a",
            thrown + 1,
            Op::DeviceRemove {
                d: DeviceId("dev_b".into()),
            },
        ),
    ]);
    let mut assisting = state.clone();
    assisting.assistants.insert(DeviceId("dev_c".into()));
    assisting.agents.insert(DeviceId("dev_c".into()));

    assert_eq!(due(&assisting, at(thrown + 31 * DAY_MS), &me()).len(), 1);
}

#[test]
fn a_page_restored_before_its_document_hangs_again_when_the_document_returns() {
    let (home, add_home) = folder("home");
    let (book, add_book) = added("dev_a-1", Some(home), None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let mut state = merged(vec![
        ev("dev_a", 1, add_home),
        ev("dev_a", 2, add_book),
        ev("dev_a", 3, add_page),
        ev("dev_a", 4, trash(book)),
    ]);

    state.apply(&ev("dev_a", 5, Op::DocRestore { id: page }));

    assert_eq!(state.docs[&page].page_of, None);
    assert_eq!(state.unhung[&page], (book, Some(home)));

    state.apply(&ev("dev_a", 6, Op::DocRestore { id: book }));

    assert_eq!(state.docs[&page].page_of, Some(book));
    assert_eq!(state.docs[&page].folder, Some(home));
    assert!(state.unhung.is_empty());
}

#[test]
fn a_page_moved_to_another_folder_in_between_does_not_hang_again() {
    let (home, add_home) = folder("home");
    let (elsewhere, add_elsewhere) = folder("elsewhere");
    let (book, add_book) = added("dev_a-1", Some(home), None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let mut state = merged(vec![
        ev("dev_a", 1, add_home),
        ev("dev_a", 2, add_elsewhere),
        ev("dev_a", 3, add_book),
        ev("dev_a", 4, add_page),
        ev("dev_a", 5, trash(book)),
    ]);
    state.apply(&ev("dev_a", 6, Op::DocRestore { id: page }));
    state.docs.get_mut(&page).unwrap().folder = Some(elsewhere);

    state.apply(&ev("dev_a", 7, Op::DocRestore { id: book }));

    assert_eq!(state.docs[&page].page_of, None);
    assert_eq!(state.docs[&page].folder, Some(elsewhere));
}

#[test]
fn purging_the_document_drops_the_page_that_waited_to_hang_again() {
    let (book, add_book) = added("dev_a-1", None, None);
    let (page, add_page) = added("dev_a-2", None, Some(book));
    let mut state = merged(vec![
        ev("dev_a", 1, add_book),
        ev("dev_a", 2, add_page),
        ev("dev_a", 3, trash(book)),
    ]);
    state.apply(&ev("dev_a", 4, Op::DocRestore { id: page }));
    assert!(state.unhung.contains_key(&page));

    state.apply(&ev(
        "dev_a",
        5,
        Op::DocPurge {
            id: book,
            thrown: at(3),
        },
    ));

    assert!(state.unhung.is_empty());
}
