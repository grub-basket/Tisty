use super::Session;
use tisty_core::model::DocId;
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

fn wrote(session: &mut Session, title: &str, up: Option<DocId>) -> DocId {
    let made = tisty_core::docs::create(
        &session.paths.docs(),
        &session.config.device_id,
        &format!("# {title}"),
    )
    .unwrap();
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
                file: made.id,
                order: tisty_core::order::last_of(
                    session
                        .state
                        .docs
                        .values()
                        .filter(|one| one.page_of == up)
                        .map(|one| one.order.as_str()),
                ),
                folder: None,
                page_of: up,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    id
}

fn twin_of(session: &Session, made: &tisty_core::docs::Doc) -> DocId {
    session
        .state
        .docs
        .values()
        .find(|one| one.file == made.id)
        .unwrap()
        .id
}

#[test]
fn a_copy_of_a_page_in_the_archive_is_in_the_archive_too() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let book = wrote(&mut session, "Book", None);
    let page = wrote(&mut session, "Page", Some(book));
    session.commit(Op::DocArchive { id: page }).unwrap();

    let made = session.copy_doc(&page.to_string()).unwrap();
    let twin = twin_of(&session, &made);

    assert!(
        session.state.docs[&twin].archived,
        "a copy of what was put away comes back awake and loses what the person had decided"
    );
    assert_eq!(session.state.docs[&twin].page_of, Some(book));
}

#[test]
fn copying_a_book_keeps_each_page_where_the_person_left_it() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let book = wrote(&mut session, "Book", None);
    let first = wrote(&mut session, "First", Some(book));
    wrote(&mut session, "Second", Some(book));
    session.commit(Op::DocArchive { id: first }).unwrap();

    let made = session.copy_doc(&book.to_string()).unwrap();
    let twin = twin_of(&session, &made);

    assert!(!session.state.docs[&twin].archived);
    let pages: Vec<bool> = session
        .state
        .pages_of(twin)
        .iter()
        .map(|one| one.archived)
        .collect();
    assert_eq!(
        pages,
        vec![true, false],
        "the copy has to hold the same two pages, one of them put away"
    );
}

#[test]
fn a_page_of_a_document_in_the_archive_is_not_copied_into_it() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let book = wrote(&mut session, "Book", None);
    let page = wrote(&mut session, "Page", Some(book));
    session.commit(Op::DocArchive { id: book }).unwrap();

    assert!(
        session.copy_doc(&page.to_string()).is_err(),
        "a copy is a new page, and nothing new goes into the archive"
    );
    assert_eq!(session.state.pages_of(book).len(), 1);
}

#[test]
fn copying_a_document_in_the_archive_leaves_the_copy_there() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let book = wrote(&mut session, "Book", None);
    wrote(&mut session, "Page", Some(book));
    session.commit(Op::DocArchive { id: book }).unwrap();

    let made = session.copy_doc(&book.to_string()).unwrap();
    let twin = twin_of(&session, &made);

    assert!(session.state.docs[&twin].archived);
    let page = session.state.pages_of(twin)[0];
    assert!(
        !page.archived && session.state.held_away(page),
        "the page is covered by the copy, not marked on its own"
    );
}

#[test]
fn a_copy_and_its_pages_carry_the_print_of_what_was_written() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let book = wrote(&mut session, "Book", None);
    wrote(&mut session, "First", Some(book));

    let made = session.copy_doc(&book.to_string()).unwrap();
    let twin = twin_of(&session, &made);

    let root = desk.paths.docs();
    for one in std::iter::once(&session.state.docs[&twin])
        .chain(session.state.pages_of(twin).iter().copied())
    {
        let body = tisty_core::docs::read(&root, &one.file).unwrap();
        assert_eq!(
            one.print,
            tisty_core::event::Said::of(&body).print,
            "a body written at 17 went down without the print of what is there"
        );
    }
}

#[test]
fn a_copy_of_someone_elses_document_is_still_theirs() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let made = tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, "# Guía")
        .unwrap();
    let guide = ulid::Ulid::generate();
    session
        .commit(Op::DocAdd {
            id: guide,
            d: tisty_core::event::DocAdd {
                guest: true,
                by: Some("Tisty".into()),
                file: made.id,
                order: "a0".into(),
                ..Default::default()
            },
        })
        .unwrap();

    let copy = session.copy_doc(&guide.to_string()).unwrap();
    let twin = &session.state.docs[&twin_of(&session, &copy)];

    assert!(twin.guest);
    assert_eq!(twin.by.as_deref(), Some("Tisty"));
    assert!(!session.state.mine(twin));
}

#[test]
fn someone_else_s_page_in_a_copy_of_my_document_is_still_theirs() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let mine = tisty_core::docs::create(
        &session.paths.docs(),
        &session.config.device_id,
        "# Mío

[[Ajena]]",
    )
    .unwrap();
    let theirs =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, "# Ajena")
            .unwrap();
    let doc = ulid::Ulid::generate();
    session
        .commit(Op::DocAdd {
            id: doc,
            d: tisty_core::event::DocAdd {
                file: mine.id,
                order: "a0".into(),
                ..Default::default()
            },
        })
        .unwrap();
    session
        .commit(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                guest: true,
                by: Some("ana".into()),
                file: theirs.id,
                order: "a0".into(),
                page_of: Some(doc),
                ..Default::default()
            },
        })
        .unwrap();

    let copy = session.copy_doc(&doc.to_string()).unwrap();
    let twin = twin_of(&session, &copy);
    let page = session
        .state
        .docs
        .values()
        .find(|one| one.page_of == Some(twin))
        .unwrap();

    assert!(page.guest);
    assert_eq!(page.by.as_deref(), Some("ana"));
    assert!(!session.state.docs[&twin].guest);
}

#[test]
fn a_copy_of_a_document_someone_else_signed_is_a_guest_copy_even_when_it_was_not_one() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let made = tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, "# Suyo")
        .unwrap();
    let theirs = ulid::Ulid::generate();
    session
        .commit(Op::DocAdd {
            id: theirs,
            d: tisty_core::event::DocAdd {
                by: Some("Otra persona".into()),
                file: made.id,
                order: "a0".into(),
                ..Default::default()
            },
        })
        .unwrap();

    let copy = session.copy_doc(&theirs.to_string()).unwrap();
    let twin = &session.state.docs[&twin_of(&session, &copy)];

    assert!(twin.guest);
    assert_eq!(twin.by.as_deref(), Some("Otra persona"));
}

#[test]
fn a_copy_keeps_the_properties_and_names_itself_where_the_title_comes_from() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    session.locale = Some("en".into());
    let root = session.paths.docs();
    let mut copied = |body: &str| {
        let made = tisty_core::docs::create(&root, &session.config.device_id, body).unwrap();
        let id = ulid::Ulid::generate();
        session
            .commit(Op::DocAdd {
                id,
                d: tisty_core::event::DocAdd {
                    file: made.id,
                    order: "a0".into(),
                    ..Default::default()
                },
            })
            .unwrap();
        let copy = session.copy_doc(&id.to_string()).unwrap();
        tisty_core::docs::read(&root, &copy.id).unwrap()
    };

    assert_eq!(
        copied("---\npaper: letter\n---\n# Walks\n\nRina.\n"),
        "---\npaper: letter\n---\n# Walks (copy)\n\nRina.\n",
        "the mark went onto the `---` and every property became words on the page"
    );
    assert_eq!(
        copied("---\ntitle: Walks\n---\nRina.\n"),
        "---\ntitle: \"Walks (copy)\"\n---\nRina.\n"
    );
}

#[test]
fn a_copy_takes_no_key_that_would_join_it_to_other_languages() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    session.locale = Some("en".into());
    let root = session.paths.docs();
    let body = "---\nlang: es\ntranslationKey: k\n---\n# Paseos\n";
    let made = tisty_core::docs::create(&root, &session.config.device_id, body).unwrap();
    let id = ulid::Ulid::generate();
    session
        .commit(Op::DocAdd {
            id,
            d: tisty_core::event::DocAdd {
                file: made.id,
                order: "a0".into(),
                said: Some(tisty_core::event::Said::of(body)),
                ..Default::default()
            },
        })
        .unwrap();

    let copy = session.copy_doc(&id.to_string()).unwrap();

    assert_eq!(
        tisty_core::docs::read(&root, &copy.id).unwrap(),
        "---\nlang: es\n---\n# Paseos (copy)\n"
    );
    assert_eq!(session.state.docs[&twin_of(&session, &copy)].key, None);
}

#[test]
fn a_copy_takes_no_line_that_would_put_it_away_with_the_task_of_the_original() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    session.locale = Some("en".into());
    let root = session.paths.docs();
    let task = ulid::Ulid::generate();
    let body = format!(
        "---
with_task: {task}
---
# Paseos
"
    );
    let made = tisty_core::docs::create(&root, &session.config.device_id, &body).unwrap();
    let id = ulid::Ulid::generate();
    session
        .commit(Op::DocAdd {
            id,
            d: tisty_core::event::DocAdd {
                file: made.id,
                order: "a0".into(),
                said: Some(tisty_core::event::Said::of(&body)),
                ..Default::default()
            },
        })
        .unwrap();
    assert_eq!(session.state.docs[&id].with_task, Some(task));

    let copy = session.copy_doc(&id.to_string()).unwrap();

    let copied = tisty_core::docs::read(&root, &copy.id).unwrap();
    assert!(!copied.contains("with_task"), "{copied}");
    assert_eq!(
        session.state.docs[&twin_of(&session, &copy)].with_task,
        None
    );
    assert_eq!(session.state.docs[&id].with_task, Some(task));
}
