use super::*;
use std::time::{Duration, Instant};

pub(super) fn session() -> (tempfile::TempDir, Session) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let session = Session::at(paths).unwrap();
    (tmp, session)
}

pub(super) fn filed(session: &mut Session, body: &str) -> String {
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, body).unwrap();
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
                order: made.id.clone(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    made.id
}

#[test]
fn keeping_both_again_finds_the_copy_it_already_made_instead_of_another() {
    let (_tmp, mut session) = session();
    filed(&mut session, "# Idea\n\nlo mio\n");
    let copy = filed(&mut session, "# Idea (otra versión)\n\nlo suyo\n");
    let beside = (None, None, "a0".to_string());

    assert_eq!(
        twin_of(
            &session,
            Some(&beside),
            "# Idea (otra versión)\n\nlo suyo\n"
        ),
        Some(copy)
    );
    assert_eq!(
        twin_of(
            &session,
            Some(&beside),
            "# Idea (otra versión)\n\nalgo nuevo\n"
        ),
        None,
        "a different arrival was taken for one already kept"
    );
}

#[test]
fn a_copy_written_with_its_closing_line_is_still_the_same_arrival() {
    let (_tmp, mut session) = session();
    let copy = filed(&mut session, "# Idea (otra versión)\n\nlo suyo");
    let beside = (None, None, "a0".to_string());

    assert_eq!(
        twin_of(&session, Some(&beside), "# Idea (otra versión)\n\nlo suyo"),
        Some(copy)
    );
}

#[test]
fn a_settled_body_is_written_down_so_the_other_machine_has_a_history_that_answers_for_it() {
    let (_tmp, mut session) = session();
    let id = filed(&mut session, "# Idea\n\nlo viejo\n");
    session.retell(&id, "# Idea\n\nlo nuevo\n", None);
    let at = tisty_core::docs::resolve(&session.paths.docs(), &id).unwrap();
    std::fs::write(&at, "# Idea\n\nlo viejo\n").unwrap();

    told_as_settled(&mut session, &id);

    let kept = session
        .state
        .docs
        .values()
        .find(|one| one.file == id)
        .unwrap();
    assert_eq!(
        kept.print,
        tisty_core::event::Said::of("# Idea\n\nlo viejo\n").print
    );
}

#[test]
fn a_file_from_outside_tells_what_the_disk_knows_and_no_author() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("notas.md");
    std::fs::write(&at, "# Notas\n").unwrap();

    let told = super::outside_facts(&at).unwrap();

    assert_eq!(told.bytes, 8);
    assert!(told.wrote.is_some_and(|when| when > 0));
    assert_eq!(told.pages, 0);
    assert_eq!(told.author, None);
}

#[test]
fn a_file_from_outside_that_went_away_is_said_missing_by_its_path() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("gone.md");

    let refused = super::outside_facts(&at).map(|_| ()).unwrap_err();

    assert_eq!(refused.code, "noSuchDoc");
    assert_eq!(
        refused.name.as_deref(),
        Some(at.display().to_string().as_str())
    );
}

#[test]
fn a_document_that_is_there_and_will_not_read_is_never_said_to_be_gone() {
    let (_tmp, mut session) = session();
    let id = filed(&mut session, "# Idea\n");
    let at = tisty_core::docs::resolve(&session.paths.docs(), &id).unwrap();
    std::fs::write(&at, b"# Idea \xff\xfe\n").unwrap();
    let session = Mutex::new(session);

    let refused = read_minded(&session, id.clone()).unwrap_err();

    assert_eq!(refused.code, "cannotRead");
    assert_eq!(refused.name.as_deref(), Some(id.as_str()));
    std::fs::remove_file(&at).unwrap();
    assert_eq!(read_minded(&session, id).unwrap_err().code, "noSuchDoc");
}

fn arrived(session: &mut Session, by: &str, guest: bool) -> tisty_core::model::Kept {
    let made = tisty_core::docs::create(
        &session.paths.docs(),
        &session.config.device_id,
        "# De Ana\n",
    )
    .unwrap();
    session
        .commit(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                step_of: None,
                wrote: None,
                guest,
                sown: false,
                made: None,
                by: Some(by.into()),
                said: None,
                file: made.id.clone(),
                order: made.id.clone(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    session
        .state
        .docs
        .values()
        .find(|one| one.file == made.id)
        .unwrap()
        .clone()
}

#[test]
fn on_paper_my_documents_carry_my_name_and_a_guests_keeps_theirs() {
    let (_tmp, mut session) = session();
    let mine = filed(&mut session, "# Mío\n");
    for alias in ["ana", "mario"] {
        session
            .commit(Op::Signed {
                d: tisty_core::event::Signature {
                    alias: Some(alias.into()),
                    name: Some("Mario Hidalgo".into()),
                    ..Default::default()
                },
            })
            .unwrap();
    }
    let unsigned = session
        .state
        .docs
        .values()
        .find(|one| one.file == mine)
        .unwrap()
        .clone();
    let theirs = arrived(&mut session, "ana", true);
    let old_hand = arrived(&mut session, "ana", false);

    assert_eq!(
        signed_on_paper(&session.state, &unsigned).as_deref(),
        Some("Mario Hidalgo")
    );
    assert_eq!(
        signed_on_paper(&session.state, &theirs).as_deref(),
        Some("ana")
    );
    assert_eq!(
        signed_on_paper(&session.state, &old_hand).as_deref(),
        Some("Mario Hidalgo")
    );
    assert_eq!(edited_on_paper(&session.state, &theirs, "mario"), "mario");
    assert_eq!(
        edited_on_paper(&session.state, &old_hand, "mario"),
        "Mario Hidalgo"
    );
}

#[test]
fn on_paper_an_unsigned_guest_document_names_nobody() {
    let (_tmp, mut session) = session();
    session
        .commit(Op::Signed {
            d: tisty_core::event::Signature {
                alias: Some("mario".into()),
                name: Some("Mario Hidalgo".into()),
                ..Default::default()
            },
        })
        .unwrap();
    let mut theirs = arrived(&mut session, "ana", true);
    theirs.by = None;

    assert_eq!(signed_on_paper(&session.state, &theirs), None);
}

#[test]
fn editors_a_parcel_carried_show_only_the_ones_signed_for_their_folio_document() {
    let root = tisty_share_proto::seed::Seed::from_bytes(&[7; 32]).root();
    let key = tisty_share_proto::identity::ShareKey::from_bytes(&[3; 32]);
    let certificate = root.certify(&key.public(), "2026-11-10T12:00:00Z".parse().unwrap());
    let sign = |folio: &str, name: &str| {
        tisty_envelope::editors::signed(&key, &certificate, folio, false, name).unwrap()
    };
    let mut forged = sign("folio-1", "beto");
    forged.name = "otro".into();
    let edited = tisty_core::event::Edited {
        folio: "folio-1".into(),
        root: root.person().shown(),
        by: Some("ana".into()),
        editors: serde_json::to_value([sign("folio-1", "beto"), sign("folio-2", "carla"), forged])
            .unwrap(),
    };

    let facts = edited_facts(&edited, None).expect("a good entry was dropped");
    let said = serde_json::to_value(&facts).unwrap();

    assert_eq!(said["by"]["name"], "ana");
    let names: Vec<&str> = said["editors"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["name"].as_str())
        .collect();
    assert_eq!(names, vec!["beto"]);
}

#[test]
fn a_parcel_whose_entries_all_fail_names_nobody() {
    let edited = tisty_core::event::Edited {
        folio: "folio-1".into(),
        root: "R".into(),
        by: None,
        editors: serde_json::json!([]),
    };

    assert!(edited_facts(&edited, None).is_none());
}

#[cfg(windows)]
#[test]
fn a_document_another_program_holds_open_is_refused_in_words_not_as_an_os_error() {
    for os_error in [5, 32, 33] {
        let held = tisty_core::Error::Io(std::io::Error::from_raw_os_error(os_error));

        assert_eq!(unwritten(held).code, "documentHeldOpen");
    }
}

#[test]
fn a_document_whose_stored_title_is_blank_is_listed_with_none() {
    let (_tmp, mut session) = session();
    let file = filed(&mut session, "# Real\n");
    let id = *session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .map(|one| &one.id)
        .unwrap();
    for blank in [" ", "\u{3164}"] {
        session
            .commit(Op::DocSaid {
                id,
                d: tisty_core::event::Said {
                    title: blank.into(),
                    ..tisty_core::event::Said::of("# Real\n")
                },
            })
            .unwrap();
        let listed = gathered(&session);
        assert_eq!(
            listed
                .iter()
                .find(|one| one.id == id.to_string())
                .unwrap()
                .title,
            ""
        );
    }
}

fn saving(session: &Mutex<Session>, id: &str, body: &str) -> Answer<Kept> {
    saved(session, id.to_string(), body.to_string(), None, None, None)
}

#[test]
fn a_save_waiting_for_the_lock_leaves_the_session_free() {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let root = session.paths.docs();
    let session = Mutex::new(session);
    let theirs = tisty_core::docs::hold(&root).unwrap();

    let (waited, outcome) = std::thread::scope(|scope| {
        let waiting = scope.spawn(|| saving(&session, &page, "# Page\n\nedited\n"));
        std::thread::sleep(Duration::from_millis(150));

        let start = Instant::now();
        drop(held(&session));
        let waited = start.elapsed();

        drop(theirs);
        (waited, waiting.join().unwrap())
    });

    assert!(
        waited < Duration::from_millis(100),
        "the session was kept {waited:?} by a save waiting for the lock"
    );
    assert!(outcome.is_ok());
    assert_eq!(
        tisty_core::docs::read(&root, &page).unwrap(),
        "# Page\n\nedited\n"
    );
}

#[test]
fn a_save_that_cannot_get_the_lock_in_time_says_the_document_is_being_written() {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let root = session.paths.docs();
    let session = Mutex::new(session);
    let _theirs = tisty_core::docs::hold(&root).unwrap();

    let start = Instant::now();
    let refused = saving(&session, &page, "# Page\n\nedited\n");

    assert_eq!(refused.err().map(|e| e.code), Some("documentBeingWritten"));
    assert!(start.elapsed() < tisty_core::docs::LOCK_WAIT + Duration::from_millis(1_000));
    drop(held(&session));
}

#[test]
fn a_command_holding_the_session_that_asks_for_the_lock_is_not_kept_by_a_save_waiting_for_the_session()
 {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let other = filed(&mut session, "# Other\n\nstart\n");
    let root = session.paths.docs();
    let session = Mutex::new(session);

    let theirs = tisty_core::docs::hold(&root).unwrap();
    let (by_hand, outcome) = std::thread::scope(|scope| {
        let saving = scope.spawn(|| saving(&session, &page, "# Page\n\nedited\n"));
        std::thread::sleep(Duration::from_millis(150));

        let mut now = held(&session);
        drop(theirs);
        std::thread::sleep(Duration::from_millis(150));

        let start = Instant::now();
        let by_hand = written_by_hand(
            &mut now,
            other.clone(),
            "# Other\n\nby hand\n".into(),
            None,
            None,
        );
        let took = start.elapsed();
        drop(now);
        ((by_hand, took), saving.join().unwrap())
    });

    assert!(by_hand.0.is_ok(), "{:?}", by_hand.0.err().map(|e| e.code));
    assert!(
        by_hand.1 < Duration::from_millis(500),
        "the command waited {:?} for a lock the save was holding",
        by_hand.1
    );
    assert!(outcome.is_ok());
    assert_eq!(
        tisty_core::docs::read(&root, &other).unwrap(),
        "# Other\n\nby hand\n"
    );
    assert_eq!(
        tisty_core::docs::read(&root, &page).unwrap(),
        "# Page\n\nedited\n"
    );
}

fn filed_under(
    session: &mut Session,
    body: &str,
    book: Option<ulid::Ulid>,
) -> (ulid::Ulid, String) {
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, body).unwrap();
    let id = ulid::Ulid::generate();
    session
        .commit(Op::DocAdd {
            id,
            d: tisty_core::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: made.id.clone(),
                order: made.id.clone(),
                folder: None,
                page_of: book,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    (id, made.id)
}

#[test]
fn a_save_that_changes_a_page_s_heading_relabels_its_book_without_meeting_its_own_lock() {
    let (_tmp, mut session) = session();
    let (book_id, book) = filed_under(&mut session, "# Book\n\nintro\n", None);
    let (_, page) = filed_under(&mut session, "# Old name\n\ntext\n", Some(book_id));
    let root = session.paths.docs();
    tisty_core::docs::write(
        &root,
        &book,
        &format!("# Book\n\nintro\n\n![Old name](tisty:doc/{page})\n"),
    )
    .unwrap();
    let session = Mutex::new(session);

    let start = Instant::now();
    let kept = saving(&session, &page, "# New name\n\ntext\n").unwrap();

    assert_eq!(kept.title, "New name");
    assert!(start.elapsed() < Duration::from_millis(1_500));
    let book_now = tisty_core::docs::read(&root, &book).unwrap();
    assert!(
        book_now.contains(&format!("![New name](tisty:doc/{page})")),
        "{book_now}"
    );
    assert!(!book_now.contains("Old name"), "{book_now}");
}

fn quick_enough() -> Duration {
    tisty_core::docs::LOCK_WAIT / 4
}

fn in_hand(session: &Session) -> tisty_core::docs::Alone {
    tisty_core::docs::hold(&session.paths.docs()).unwrap()
}

fn through<T>(
    session: &Mutex<Session>,
    work: impl FnOnce(&mut Session, tisty_core::docs::Alone) -> Answer<T>,
) -> Answer<T> {
    let (mut now, alone) = held_alone(session)?;
    work(&mut now, alone)
}

fn with_another_holding<T: Send>(
    session: &Mutex<Session>,
    command: impl FnOnce(&Mutex<Session>) -> T + Send,
) -> (T, Duration) {
    let root = held(session).paths.docs();
    let (told, hears) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let theirs = tisty_core::docs::hold(&root).unwrap();
            told.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(300));
            drop(theirs);
        });
        hears.recv().unwrap();
        let running = scope.spawn(|| command(session));
        std::thread::sleep(Duration::from_millis(100));
        let start = Instant::now();
        drop(held(session));
        let waited = start.elapsed();
        (running.join().unwrap(), waited)
    })
}

fn an_entry_is_quick_alone_and_frees_the_session_while_another_holds<R: Send>(
    prepare: impl Fn(&mut Session) -> Vec<String>,
    command: impl Fn(&Mutex<Session>, &[String]) -> Answer<R> + Sync,
    effect: impl Fn(&Session, &[String]),
) {
    let (_tmp, mut alone) = session();
    let ids = prepare(&mut alone);
    let session = Mutex::new(alone);
    let start = Instant::now();
    let done = command(&session, &ids);
    let took = start.elapsed();
    assert!(done.is_ok(), "{:?}", done.err().map(|e| e.code));
    assert!(
        took < quick_enough(),
        "the entry took {took:?} with nobody holding the lock"
    );
    effect(&held(&session), &ids);

    let (_tmp, mut busy) = self::session();
    let ids = prepare(&mut busy);
    let session = Mutex::new(busy);
    let (done, waited) = with_another_holding(&session, |m| command(m, &ids));
    assert!(done.is_ok(), "{:?}", done.err().map(|e| e.code));
    assert!(
        waited < Duration::from_millis(50),
        "the session was kept {waited:?} while the entry waited for the lock"
    );
    effect(&held(&session), &ids);
}

fn on_the_disk(session: &Session, id: &str) -> String {
    tisty_core::docs::read(&session.paths.docs(), id).unwrap()
}

fn a_book_with_a_page_named_old(session: &mut Session) -> Vec<String> {
    let (book_id, book) = filed_under(session, "# Book\n\nintro\n", None);
    let (_, page) = filed_under(session, "# Old name\n\ntext\n", Some(book_id));
    tisty_core::docs::write(
        &session.paths.docs(),
        &book,
        &format!("# Book\n\nintro\n\n![Old name](tisty:doc/{page})\n"),
    )
    .unwrap();
    vec![book, page]
}

fn the_book_calls_its_page_new(session: &Session, ids: &[String]) {
    let book = on_the_disk(session, &ids[0]);
    assert!(
        book.contains(&format!("![New name](tisty:doc/{})", ids[1])),
        "{book}"
    );
    assert!(!book.contains("Old name"), "{book}");
}

#[test]
fn a_save_is_quick_and_leaves_the_session_free_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        |s| vec![filed(s, "# Page\n\nstart\n")],
        |m, ids| saving(m, &ids[0], "# Page\n\nedited\n"),
        |s, ids| assert_eq!(on_the_disk(s, &ids[0]), "# Page\n\nedited\n"),
    );
}

#[test]
fn a_save_over_a_body_is_quick_and_leaves_the_session_free_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        |s| vec![filed(s, "# Page\n\nstart\n")],
        |m, ids| {
            saved(
                m,
                ids[0].clone(),
                "# Page\n\nedited\n".into(),
                None,
                Some(tisty_core::docs::print_of_text("# Page\n\nstart\n")),
                None,
            )
        },
        |s, ids| assert_eq!(on_the_disk(s, &ids[0]), "# Page\n\nedited\n"),
    );
}

#[test]
fn a_save_that_retitles_a_page_renames_its_book_line_quickly_with_the_same_witness() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        a_book_with_a_page_named_old,
        |m, ids| saving(m, &ids[1], "# New name\n\ntext\n"),
        the_book_calls_its_page_new,
    );
}

#[test]
fn a_weave_is_quick_and_leaves_the_session_free_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        |s| vec![filed(s, "# Mine\n\nstart\n")],
        |m, ids| {
            super::super::weaving::weaving(m, ids[0].clone(), None, "# Mine\n\nmerge\n", true, None)
        },
        |s, ids| assert!(on_the_disk(s, &ids[0]).contains("merge")),
    );
}

#[test]
fn a_weave_that_retitles_a_page_renames_its_book_line_quickly_with_the_same_witness() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        a_book_with_a_page_named_old,
        |m, ids| {
            super::super::weaving::weaving(
                m,
                ids[1].clone(),
                None,
                "# New name\n\ntext\n",
                true,
                None,
            )
        },
        the_book_calls_its_page_new,
    );
}

#[test]
fn an_idea_filed_in_a_document_is_quick_and_frees_the_session_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        |s| vec![filed(s, "# Recetas\n\nPan.\n")],
        |m, ids| {
            through(m, |s, alone| {
                super::super::brainstorming::filing(
                    s,
                    alone,
                    &ids[0],
                    "probar integral",
                    "2026-11-12 09:40 · yellow",
                )
            })
        },
        |s, ids| assert!(on_the_disk(s, &ids[0]).contains("> probar integral")),
    );
}

#[test]
fn a_jotted_idea_is_quick_and_frees_the_session_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        |_| Vec::new(),
        |m, _| {
            through(m, |s, alone| {
                super::super::brainstorming::jotting(
                    s,
                    alone,
                    "llamar al vet",
                    "Lluvia de ideas",
                    jiff::civil::date(2026, 11, 11).at(9, 7, 0, 0),
                    0,
                )
            })
        },
        |s, _| {
            let file = s.brainstorm.clone().unwrap();
            assert!(on_the_disk(s, &file).contains("> llamar al vet"));
        },
    );
}

#[test]
fn a_history_emptied_is_quick_and_frees_the_session_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        |s| {
            let id = filed(s, "# Acta\n\nuno\n");
            tisty_core::docs::rewrite(
                &s.paths.docs(),
                &s.writer(),
                &id,
                "# Acta\n\ndos\n",
                &tisty_core::docs::print_of_text("# Acta\n\nuno\n"),
            )
            .unwrap();
            assert!(!tisty_core::history::versions(s.paths.data(), &id).is_empty());
            vec![id]
        },
        |m, ids| {
            through(m, |s, alone| {
                super::super::earlier::emptied(s, &alone, &ids[0])
            })
        },
        |s, ids| assert!(tisty_core::history::versions(s.paths.data(), &ids[0]).is_empty()),
    );
}

#[test]
fn a_redrawn_page_is_quick_and_frees_the_session_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        |s| vec![filed(s, "# Dibujo\n\nuno\n")],
        |m, ids| {
            through(m, |s, alone| {
                writable(&s.state, &ids[0])?;
                tisty_core::docs::amend(&alone, &s.writer(), &ids[0], |was| {
                    Some(format!("{was}\ndos\n"))
                })
                .map_err(unwritten)?;
                Ok(())
            })
        },
        |s, ids| assert!(on_the_disk(s, &ids[0]).ends_with("dos\n")),
    );
}

fn the_diary_in_spanish(session: &mut Session) {
    session.locale = Some("es".to_string());
}

fn the_fifteenth() -> jiff::civil::Date {
    jiff::civil::date(2026, 11, 15)
}

fn the_diary_page(session: &Session) -> String {
    let kept = super::super::diary::kept(session, the_fifteenth());
    kept.page.unwrap()
}

#[test]
fn the_first_diary_write_of_a_month_names_its_page_in_the_book_quickly() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        |s| {
            the_diary_in_spanish(s);
            Vec::new()
        },
        |m, _| {
            through(m, |s, alone| {
                super::super::diary::writing(s, alone, "Lluvia.", the_fifteenth())
            })
        },
        |s, _| {
            let kept = super::super::diary::kept(s, the_fifteenth());
            let page = kept.page.unwrap();
            assert!(on_the_disk(s, &page).contains("Lluvia."));
            let book = on_the_disk(s, &kept.book.unwrap());
            assert!(
                book.contains(&format!("![Noviembre](tisty:doc/{page})")),
                "{book}"
            );
        },
    );
}

#[test]
fn a_diary_note_stuck_is_quick_and_frees_the_session_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        the_diary_with_a_day,
        |m, _| {
            through(m, |s, alone| {
                super::super::diary::sticking(
                    s,
                    alone,
                    "Comprar pan",
                    the_fifteenth().at(14, 30, 0, 0),
                    0,
                )
            })
        },
        |s, _| assert!(on_the_disk(s, &the_diary_page(s)).contains("> Comprar pan")),
    );
}

#[test]
fn an_idea_filed_in_the_diary_is_quick_and_frees_the_session_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        the_diary_with_a_day,
        |m, _| {
            through(m, |s, alone| {
                super::super::diary::filing(
                    s,
                    alone,
                    "probar integral",
                    "2026-11-12 09:40 · yellow",
                    the_fifteenth(),
                )
            })
        },
        |s, _| assert!(on_the_disk(s, &the_diary_page(s)).contains("> probar integral")),
    );
}

fn the_diary_with_a_day(session: &mut Session) -> Vec<String> {
    the_diary_in_spanish(session);
    let alone = in_hand(session);
    super::super::diary::writing(session, alone, "Lluvia.", the_fifteenth()).unwrap();
    let alone = in_hand(session);
    let today =
        super::super::diary::sticking(session, alone, "Pan", the_fifteenth().at(10, 5, 0, 0), 0)
            .unwrap();
    vec![today.page]
}

const SUNDAY: tisty_core::diary_day::DayAt = tisty_core::diary_day::DayAt { day: 15, nth: 0 };

#[test]
fn a_diary_day_rewritten_is_quick_and_frees_the_session_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        the_diary_with_a_day,
        |m, ids| {
            let was =
                tisty_core::diary_day::words(&on_the_disk(&held(m), &ids[0]), SUNDAY).unwrap();
            through(m, |s, alone| {
                super::super::diary::rewriting(s, alone, &ids[0], SUNDAY, &was, "Sol.")
            })
        },
        |s, ids| assert!(on_the_disk(s, &ids[0]).contains("Sol.")),
    );
}

#[test]
fn a_diary_note_taken_off_is_quick_and_frees_the_session_while_another_holds_the_lock() {
    an_entry_is_quick_alone_and_frees_the_session_while_another_holds(
        the_diary_with_a_day,
        |m, ids| {
            let shown = on_the_disk(&held(m), &ids[0]);
            through(m, |s, alone| {
                super::super::diary::unsticking(s, alone, &ids[0], SUNDAY, 0, &shown)
            })
        },
        |s, ids| assert!(!on_the_disk(s, &ids[0]).contains("> Pan")),
    );
}

fn on_disk(session: &Session) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut found = std::collections::BTreeMap::new();
    let mut folders: Vec<std::path::PathBuf> = ["docs", "attachments", "store"]
        .iter()
        .map(|one| session.paths.data().join(one))
        .collect();
    while let Some(folder) = folders.pop() {
        for one in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let at = one.path();
            if at.is_dir() {
                folders.push(at);
            } else if !tisty_core::docs::a_lock(&one.file_name().to_string_lossy()) {
                found.insert(at.clone(), std::fs::read(&at).unwrap());
            }
        }
    }
    found
}

fn a_newer_machine_syncs(session: &Session) {
    tisty_core::crossing::saw_newer(
        session.paths.data(),
        tisty_core::event::SCHEMA_VERSION + 1,
        "dev_b",
    );
}

#[test]
fn a_save_from_the_editor_is_refused_behind_a_newer_machine_however_it_was_asked() {
    let (_tmp, mut session) = session();
    let id = filed(&mut session, "# Idea\n\nlo mio\n");
    let print = tisty_core::docs::print_of_text("# Idea\n\nlo mio\n");
    let before = on_disk(&session);
    a_newer_machine_syncs(&session);
    let session = Mutex::new(session);

    for (anyway, since) in [(None, Some(print)), (Some(true), None), (None, None)] {
        let said = saved(
            &session,
            id.clone(),
            "# Idea\n\nlo nuevo\n".into(),
            anyway,
            since,
            None,
        )
        .map(|_| ())
        .unwrap_err();

        assert_eq!(said.code, "writesBehind");
        assert_eq!(said.name.as_deref(), Some("dev_b"));
        assert_eq!(on_disk(&held(&session)), before);
    }

    tisty_core::crossing::none_newer(held(&session).paths.data());
    saved(
        &session,
        id.clone(),
        "# Idea\n\nlo nuevo\n".into(),
        None,
        None,
        None,
    )
    .unwrap();
    assert_ne!(on_disk(&held(&session)), before);
}

#[test]
fn a_line_tisty_writes_by_hand_is_refused_behind_a_newer_machine() {
    let (_tmp, mut session) = session();
    let id = filed(&mut session, "# Idea\n\nlo mio\n");
    let before = on_disk(&session);
    a_newer_machine_syncs(&session);

    let said = written_by_hand(&mut session, id, "# Idea\n\nlo nuevo\n".into(), None, None)
        .map(|_| ())
        .unwrap_err();

    assert_eq!(said.code, "writesBehind");
    assert_eq!(on_disk(&session), before);
}

#[test]
fn no_document_is_made_behind_a_newer_machine() {
    let (_tmp, mut session) = session();
    let before = on_disk(&session);
    a_newer_machine_syncs(&session);

    let said = doc_made(&mut session, None, None, false)
        .map(|_| ())
        .unwrap_err();

    assert_eq!(said.code, "writesBehind");
    assert_eq!(on_disk(&session), before);

    tisty_core::crossing::none_newer(session.paths.data());
    doc_made(&mut session, None, None, false).unwrap();
    assert_ne!(on_disk(&session), before);
}

#[test]
fn no_attachment_is_kept_behind_a_newer_machine() {
    let (tmp, session) = session();
    let source = tmp.path().join("notes.txt");
    std::fs::write(&source, "words").unwrap();
    let keep = || {
        crate::answers::attaching::kept_alone(
            &Mutex::new(()),
            &source,
            session.paths.data(),
            1_000_000,
            "notes.txt",
        )
    };
    let before = on_disk(&session);
    a_newer_machine_syncs(&session);

    let said = keep().map(|_| ()).unwrap_err();

    assert_eq!(said.code, "writesBehind");
    assert_eq!(on_disk(&session), before);

    tisty_core::crossing::none_newer(session.paths.data());
    keep().unwrap();
    assert_ne!(on_disk(&session), before);
}

#[test]
fn a_copy_kept_for_an_assistant_is_refused_behind_a_newer_machine_in_the_same_words() {
    let (_tmp, mut session) = session();
    let id = filed(&mut session, "# Idea\n\nlo mio\n");
    let before = on_disk(&session);
    a_newer_machine_syncs(&session);

    let said =
        crate::answers::agents_sync::rewritten_by(&mut session, &id, "# Idea\n\nlo nuevo\n", None)
            .unwrap_err();

    assert_eq!(on_disk(&session), before);
    tisty_core::crossing::none_newer(session.paths.data());
    crate::answers::agents_sync::rewritten_by(
        &mut session,
        &id,
        "# Idea

lo nuevo
",
        None,
    )
    .unwrap();
    assert_eq!(said.code, "writesBehind");
}

fn a_turn(hand: &str, n: u64) -> Option<crate::answers::turns::Turn> {
    Some(crate::answers::turns::Turn {
        hand: hand.to_string(),
        n,
    })
}

#[test]
fn a_save_on_one_document_does_not_wait_on_another_thread_that_holds_the_session_for_the_lock() {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let other = filed(&mut session, "# Other\n\nstart\n");
    let root = session.paths.docs();
    let session = Mutex::new(session);
    let rounds = 8;

    let start = Instant::now();
    let (theirs, mine) = std::thread::scope(|scope| {
        let theirs = scope.spawn(|| {
            let begun = Instant::now();
            for _ in 0..rounds {
                let now = held(&session);
                let alone = tisty_core::docs::hold(&root).unwrap();
                std::thread::sleep(Duration::from_millis(15));
                drop(alone);
                drop(now);
                std::thread::sleep(Duration::from_millis(5));
            }
            begun.elapsed()
        });
        let mine = scope.spawn(|| {
            let mut codes = Vec::new();
            let begun = Instant::now();
            for n in 0..rounds {
                let body = format!("# Page\n\nedit {n}\n");
                codes.push(saving(&session, &page, &body).err().map(|e| e.code));
            }
            (codes, begun.elapsed())
        });
        (theirs.join().unwrap(), mine.join().unwrap())
    });

    assert!(
        mine.0.iter().all(Option::is_none),
        "a save was refused: {:?}",
        mine.0
    );
    assert!(
        theirs < Duration::from_millis(2_000),
        "the thread holding the session took {theirs:?}"
    );
    assert!(
        mine.1 < Duration::from_millis(2_000),
        "the saves took {:?}",
        mine.1
    );
    assert!(start.elapsed() < Duration::from_millis(2_000));
    assert_eq!(
        on_the_disk(&held(&session), &page),
        format!("# Page\n\nedit {}\n", rounds - 1)
    );
    assert_eq!(on_the_disk(&held(&session), &other), "# Other\n\nstart\n");
}

#[test]
fn a_save_with_an_old_turn_is_told_it_is_late_and_writes_nothing() {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let root = session.paths.docs();
    let session = Mutex::new(session);

    let first = saved(
        &session,
        page.clone(),
        "# Page\n\nsecond turn\n".into(),
        None,
        None,
        a_turn("hand", 2),
    );
    let late = saved(
        &session,
        page.clone(),
        "# Page\n\nfirst turn\n".into(),
        None,
        None,
        a_turn("hand", 1),
    );
    let from_another_hand = saved(
        &session,
        page.clone(),
        "# Page\n\nanother hand\n".into(),
        None,
        None,
        a_turn("other", 9),
    );

    assert!(first.is_ok());
    assert_eq!(late.err().map(|e| e.code), Some("saveLate"));
    assert_eq!(from_another_hand.err().map(|e| e.code), Some("saveLate"));
    assert_eq!(
        tisty_core::docs::read(&root, &page).unwrap(),
        "# Page\n\nsecond turn\n"
    );
}

#[test]
fn a_save_whose_since_is_stale_is_told_the_document_moved_and_keeps_the_disk() {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let root = session.paths.docs();
    let opened_on = tisty_core::docs::print_of_text("# Page\n\nstart\n");
    tisty_core::docs::write(&root, &page, "# Page\n\nan agent came by\n").unwrap();
    let session = Mutex::new(session);

    let moved = saved(
        &session,
        page.clone(),
        "# Page\n\nmine\n".into(),
        None,
        Some(opened_on),
        a_turn("hand", 1),
    );

    assert_eq!(moved.err().map(|e| e.code), Some("documentMoved"));
    assert_eq!(
        tisty_core::docs::read(&root, &page).unwrap(),
        "# Page\n\nan agent came by\n"
    );
}
