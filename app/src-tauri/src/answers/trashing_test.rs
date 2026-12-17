use super::*;
use tisty_core::Op;
use tisty_core::Paths;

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

fn a_doc(
    session: &mut Session,
    body: &str,
    up: Option<tisty_core::model::DocId>,
) -> (String, tisty_core::model::DocId) {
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
                said: Some(tisty_core::event::Said::of(body)),
                file: made.id.clone(),
                order: tisty_core::order::first(),
                folder: None,
                page_of: up,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    (made.id, id)
}

#[test]
fn an_empty_trash_lists_nothing() {
    let desk = desk();
    let session = Session::at(desk.paths.clone()).unwrap();

    assert!(listed(&session).is_empty());
}

#[test]
fn the_list_names_each_thrown_document_with_its_title_and_the_day_it_goes() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let (_, plan) = a_doc(&mut session, "# Plan", None);
    let (_, other) = a_doc(&mut session, "# Otro", None);
    session.drop_doc(&plan.to_string()).unwrap();
    session.drop_doc(&other.to_string()).unwrap();

    let rows = listed(&session);

    assert_eq!(rows.len(), 2);
    let row = rows.iter().find(|one| one.id == plan.to_string()).unwrap();
    assert_eq!(row.title, "Plan");
    assert_eq!(row.pages, 0);
    assert_eq!(row.tongues, 0);
    assert!(row.by.is_none(), "thrown here, so nobody else is named");
    let thrown: jiff::Timestamp = row.at.parse().unwrap();
    let until: jiff::Timestamp = row.until.parse().unwrap();
    assert_eq!(until.as_second() - thrown.as_second(), 30 * 24 * 60 * 60);
}

#[test]
fn a_document_with_pages_is_one_row_that_counts_them() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let (_, book) = a_doc(&mut session, "# Libro", None);
    a_doc(&mut session, "# Uno", Some(book));
    a_doc(&mut session, "# Dos", Some(book));
    session.drop_doc(&book.to_string()).unwrap();

    let rows = listed(&session);

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, book.to_string());
    assert_eq!(rows[0].pages, 2);
    assert_eq!(rows[0].tongues, 0);
}

#[test]
fn a_restored_document_leaves_the_list_and_a_purged_one_too() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let (_, back) = a_doc(&mut session, "# Vuelve", None);
    let (_, gone) = a_doc(&mut session, "# Se va", None);
    session.drop_doc(&back.to_string()).unwrap();
    session.drop_doc(&gone.to_string()).unwrap();
    assert_eq!(listed(&session).len(), 2);

    session.restore_doc(&back.to_string()).unwrap();
    assert_eq!(listed(&session).len(), 1);

    session.purge_doc(&gone.to_string()).unwrap();
    assert!(listed(&session).is_empty());
}

#[test]
fn the_list_keeps_the_most_recently_thrown_first() {
    let desk = desk();
    let mut session = Session::at(desk.paths.clone()).unwrap();
    let (_, old) = a_doc(&mut session, "# Viejo", None);
    let (_, new) = a_doc(&mut session, "# Nuevo", None);
    session.drop_doc(&old.to_string()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    session.drop_doc(&new.to_string()).unwrap();

    let ids: Vec<String> = listed(&session).into_iter().map(|one| one.id).collect();

    assert_eq!(ids, vec![new.to_string(), old.to_string()]);
}
