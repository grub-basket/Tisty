use super::*;
use crate::sow::{Sowing, sow};

fn today() -> jiff::civil::Date {
    jiff::civil::date(2026, 6, 15)
}

fn sown_in(room: &tempfile::TempDir) -> Sown {
    let small = Sowing {
        open: 20,
        closed: 10,
        docs: 12,
        big_doc_bytes: 8 * 1024,
        seed: 1,
    };
    sow(room.path(), &small, today()).unwrap()
}

fn names(measured: &[Measured]) -> Vec<&str> {
    measured.iter().map(|one| one.name.as_str()).collect()
}

fn all_finite(measured: &[Measured]) {
    for one in measured {
        assert!(one.value.is_finite(), "{} is {}", one.name, one.value);
    }
}

#[test]
fn a_photograph_has_bytes_and_the_open_tasks() {
    let room = tempfile::tempdir().unwrap();
    let sown = sown_in(&room);
    let mut desk = ledger(&sown.paths).unwrap();
    let photo = photographed(&mut desk, today()).unwrap();
    assert!(photo.bytes > 0);
    assert_eq!(photo.bytes, photo.json.len());
    assert!(photo.tasks >= 20);
}

#[test]
fn snapshots_report_their_five_measures() {
    let room = tempfile::tempdir().unwrap();
    let sown = sown_in(&room);
    let mut desk = ledger(&sown.paths).unwrap();
    let out = snapshots(&mut desk, &sown, 2, "t").unwrap();
    assert_eq!(
        names(&out),
        vec![
            "snapshot t",
            "snapshot, counting the tags t",
            "snapshot, all but the tags t",
            "snapshot bytes t",
            "snapshot tasks t",
        ]
    );
    all_finite(&out);
    assert!(out[3].value > 0.0);
}

#[test]
fn completing_reports_its_measures_and_closes_the_tasks() {
    let room = tempfile::tempdir().unwrap();
    let sown = sown_in(&room);
    let mut desk = ledger(&sown.paths).unwrap();
    let out = completing(&mut desk, &sown, 2, "t").unwrap();
    assert_eq!(
        names(&out),
        vec![
            "complete t",
            "complete and snapshot t",
            "events written by a complete t",
        ]
    );
    all_finite(&out);
    let fresh = ledger(&sown.paths).unwrap();
    for id in sown.person_open.iter().rev().take(2) {
        assert_ne!(
            fresh.state().tasks[id].status,
            tisty_core::model::Status::Open
        );
    }
}

#[test]
fn writing_a_page_reports_the_name_it_was_given() {
    let room = tempfile::tempdir().unwrap();
    let sown = sown_in(&room);
    let mut desk = ledger(&sown.paths).unwrap();
    let one = writing(&mut desk, &sown.small_doc, 2, "save").unwrap();
    assert_eq!(one.name, "save");
    assert_eq!(one.rounds, 2);
    assert!(one.value.is_finite());
    let text = tisty_core::docs::read(&sown.paths.docs(), &sown.small_doc).unwrap();
    assert!(text.contains("Una línea más, la 1."));
}

#[test]
fn returning_reports_the_reload_and_the_way_back() {
    let room = tempfile::tempdir().unwrap();
    let sown = sown_in(&room);
    let mut desk = ledger(&sown.paths).unwrap();
    let out = returning(&mut desk, &sown, 2, "t").unwrap();
    assert_eq!(
        names(&out),
        vec![
            "read again after an agent wrote t",
            "back to the window after an agent wrote t",
        ]
    );
    all_finite(&out);
}

#[test]
fn the_parts_of_a_commit_are_reported() {
    let room = tempfile::tempdir().unwrap();
    let sown = sown_in(&room);
    let out = commit_parts(&sown, 2, "t").unwrap();
    assert_eq!(
        names(&out),
        vec![
            "write: fsync of one line alone t",
            "write: fingerprint of the store t",
            "write: lock, line and fsync t",
            "write: SQLite cache t",
            "write: the kinds a plugin hears t",
        ]
    );
    all_finite(&out);
}
