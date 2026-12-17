use std::path::{Path, PathBuf};

use tisty_core::State;

use super::*;

struct Stamped {
    leaf: String,
    sha256: String,
}

fn stored(data: &Path, bytes: &[u8], stem: &str) -> (Stamped, PathBuf) {
    let loose = data.join("loose");
    std::fs::create_dir_all(&loose).unwrap();
    let first = loose.join("first");
    std::fs::write(&first, bytes).unwrap();
    let (sha256, _) = attach::hashed(&first).unwrap();
    let leaf = format!("{stem}-{}.txt", &sha256[2..14]);
    let shelf = data.join("attachments");
    std::fs::create_dir_all(&shelf).unwrap();
    let at = shelf.join(&leaf);
    std::fs::rename(&first, &at).unwrap();
    (Stamped { leaf, sha256 }, at)
}

#[test]
fn a_title_the_doc_has_is_the_title() {
    let said = "Bathroom".to_string();
    assert_eq!(titled(Some(&said), "notes/plan.md"), "Bathroom");
}

#[test]
fn a_doc_without_a_title_is_named_by_its_file_stem() {
    assert_eq!(titled(None, "notes/plan.md"), "plan");
    assert_eq!(titled(None, "plan.md"), "plan");
}

#[test]
fn a_doc_without_a_title_or_a_stem_keeps_its_file_as_it_is() {
    assert_eq!(titled(None, ""), "");
}

#[test]
fn attachments_in_keeps_only_attachments_in_the_order_written() {
    let room = tempfile::tempdir().unwrap();
    let (one, _) = stored(room.path(), b"first", "quote");
    let (two, _) = stored(room.path(), b"second", "photo");
    let body = format!(
        "See [the site](https://example.org) and [a doc](tisty:doc/01ARZ3NDEKTSV4RRFFQ69G5FAV).\n\n\
         ![](attachments/{}) and [Plan](attachments/{})\n",
        one.leaf, two.leaf
    );

    let found = attachments_in(&State::default(), room.path(), &body);

    let references: Vec<&str> = found.iter().map(|one| one.reference.as_str()).collect();
    assert_eq!(
        references,
        vec![
            format!("attachments/{}", one.leaf),
            format!("attachments/{}", two.leaf)
        ]
    );
    assert!(found.iter().all(|one| one.here));
    assert_eq!(found[0].bytes, Some(5));
    assert_eq!(found[1].bytes, Some(6));
}

#[test]
fn attachments_in_names_one_by_its_label_or_else_by_its_file() {
    let room = tempfile::tempdir().unwrap();
    let (one, _) = stored(room.path(), b"first", "quote");
    let (two, _) = stored(room.path(), b"second", "photo");
    let body = format!(
        "[ Plan B ](attachments/{}) and [](attachments/{})",
        one.leaf, two.leaf
    );

    let found = attachments_in(&State::default(), room.path(), &body);

    assert_eq!(found[0].name, "Plan B");
    assert_eq!(found[1].name, two.leaf);
}

#[test]
fn attachments_in_lists_an_attachment_once_however_often_it_is_named() {
    let room = tempfile::tempdir().unwrap();
    let (one, _) = stored(room.path(), b"first", "quote");
    let body = format!(
        "[Quote](attachments/{0}) again [Same](attachments/{0}) and ![](attachments/{0})",
        one.leaf
    );

    let found = attachments_in(&State::default(), room.path(), &body);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Quote");
}

#[test]
fn attachments_in_says_an_attachment_not_on_the_phone_is_away() {
    let room = tempfile::tempdir().unwrap();
    let (one, at) = stored(room.path(), b"first", "quote");
    std::fs::remove_file(at).unwrap();
    let body = format!("[Quote](attachments/{})", one.leaf);

    let mut state = State::default();
    let missing = attachments_in(&state, room.path(), &body);
    assert!(!missing[0].here);
    assert_eq!(missing[0].bytes, None);

    state
        .kept
        .insert(format!("attachments/{}", one.leaf), (one.sha256, 5));
    let logged = attachments_in(&state, room.path(), &body);
    assert!(!logged[0].here);
    assert_eq!(logged[0].bytes, Some(5));
}

#[test]
fn attachments_in_finds_nothing_in_a_body_without_any() {
    let room = tempfile::tempdir().unwrap();
    let found = attachments_in(
        &State::default(),
        room.path(),
        "Plain words and [a link](https://example.org/file.pdf).",
    );
    assert!(found.is_empty());
}

#[test]
fn a_file_whose_name_stamp_matches_its_digest_is_vouched_for() {
    let room = tempfile::tempdir().unwrap();
    let (one, at) = stored(room.path(), b"the bytes", "quote");
    let reference = format!("attachments/{}", one.leaf);

    assert_eq!(vouches(&at, &reference, None), Some(true));
    assert_eq!(vouches(&at, &reference, Some(&one.sha256)), Some(true));
}

#[test]
fn a_file_whose_bytes_differ_from_its_name_stamp_is_not_vouched_for() {
    let room = tempfile::tempdir().unwrap();
    let (one, at) = stored(room.path(), b"the bytes", "quote");
    std::fs::write(&at, b"other bytes").unwrap();
    let reference = format!("attachments/{}", one.leaf);

    assert_eq!(vouches(&at, &reference, None), Some(false));
}

#[test]
fn a_digest_the_log_wrote_down_has_the_last_word() {
    let room = tempfile::tempdir().unwrap();
    let (one, at) = stored(room.path(), b"the bytes", "quote");
    let reference = format!("attachments/{}", one.leaf);

    assert_eq!(vouches(&at, &reference, Some("00")), Some(false));
}

#[test]
fn a_reference_that_names_no_attachment_or_a_missing_file_says_nothing() {
    let room = tempfile::tempdir().unwrap();
    let (one, at) = stored(room.path(), b"the bytes", "quote");

    assert_eq!(vouches(&at, "notes/plan.md", None), None);
    let gone = room.path().join("gone");
    assert_eq!(
        vouches(&gone, &format!("attachments/{}", one.leaf), None),
        None
    );
}

#[test]
fn a_document_is_read_by_its_file_though_the_log_names_it_by_id() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let mut ledger = tisty_session::Ledger::open(paths.clone()).unwrap();
    let body = "# Plan de la semana\n\nLo que queda para el viernes.\n";
    tisty_core::docs::create_named(&paths.docs(), "walk-0001", body).unwrap();
    let id = ulid::Ulid::generate();
    ledger
        .commit(tisty_core::Op::DocAdd {
            id,
            d: tisty_core::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: Some(tisty_core::event::Said::of(body)),
                file: "walk-0001".to_string(),
                order: "a1".to_string(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();

    let read = drawn(&ledger, &id.to_string()).unwrap();

    assert_eq!(read.id, id.to_string());
    assert!(
        read.pieces
            .concat()
            .contains("Lo que queda para el viernes.")
    );
}

#[test]
fn a_document_the_log_does_not_name_is_no_such_doc() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let ledger = tisty_session::Ledger::open(paths).unwrap();

    let refused = drawn(&ledger, "01MA1Q1VPAFXM8XC7ZQQE67Y4W").err().unwrap();

    assert!(refused.starts_with("noSuchDoc"), "{refused}");
}
