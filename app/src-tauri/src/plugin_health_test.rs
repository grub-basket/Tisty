use std::collections::BTreeMap;

use tisty_plugin::health::FAILURES_BEFORE_STOP;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::{Grant, Installed};
use tisty_plugin::trust::Provenance;

use super::*;

fn record(id: &str) -> Installed {
    let grant = Grant {
        id: "tasks.read".to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    };
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        declared: vec![grant.clone()],
        granted: vec![grant],
        guides: BTreeMap::new(),
        linked: Vec::new(),
    }
}

fn opened(id: &str) -> (Approved, Live) {
    let approved = Approved::default();
    assert!(approved.open(record(id)));
    let live = Live::default();
    assert!(live.open(id, std::path::PathBuf::from("x")));
    (approved, live)
}

#[test]
fn a_plugin_keeps_its_place_until_its_third_failure_in_a_row_and_then_leaves_bridge_and_frames() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("kanban-board");
    let warding = Warding::default();

    for _ in 1..FAILURES_BEFORE_STOP {
        let said = told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            "kanban-board",
            Fault::Silent,
        );
        assert_eq!(said, Told::Again);
        assert!(approved.record("kanban-board").is_some());
    }
    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        "kanban-board",
        Fault::Silent,
    );

    assert_eq!(said, Told::Stopped);
    assert!(approved.record("kanban-board").is_none());
    assert!(live.folder("kanban-board").is_none());
    assert_eq!(
        marks(cache.path()).stopped("kanban-board"),
        Some(Fault::Silent)
    );
}

#[test]
fn a_mark_names_the_fault_that_stopped_it_and_keeps_the_others() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    for (id, fault) in [
        ("kanban-board", Fault::Flooded),
        ("calendar-view", Fault::Navigated),
    ] {
        let (approved, live) = opened(id);
        for _ in 0..FAILURES_BEFORE_STOP {
            told(&warding, cache.path(), &approved, Some(&live), id, fault);
        }
    }

    let kept = marks(cache.path());
    assert_eq!(kept.stopped("kanban-board"), Some(Fault::Flooded));
    assert_eq!(kept.stopped("calendar-view"), Some(Fault::Navigated));
}

#[test]
fn an_official_comes_back_once_from_the_installer_before_it_is_stopped() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("cerebro");
    let warding = Warding::default();
    let mut said = Vec::new();

    for _ in 0..2 * FAILURES_BEFORE_STOP {
        said.push(told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            "cerebro",
            Fault::Silent,
        ));
    }

    let at = usize::from(FAILURES_BEFORE_STOP) - 1;
    assert_eq!(said[at], Told::Restored);
    assert_eq!(said.last(), Some(&Told::Stopped));
    assert!(said[..at].iter().all(|one| *one == Told::Again));
}

#[test]
fn where_no_frame_is_served_a_stop_still_leaves_the_bridge_and_is_marked() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, _) = opened("kanban-board");
    let warding = Warding::default();

    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            None,
            "kanban-board",
            Fault::Unreadable,
        );
    }

    assert!(approved.record("kanban-board").is_none());
    assert_eq!(
        marks(cache.path()).stopped("kanban-board"),
        Some(Fault::Unreadable)
    );
}

#[test]
fn marks_in_a_cache_that_holds_none_are_empty() {
    let cache = tempfile::tempdir().unwrap();

    assert_eq!(marks(cache.path()), Marks::default());
}

#[test]
fn a_plugin_turned_on_again_in_the_same_run_starts_from_no_failures() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    let (approved, live) = opened("kanban-board");
    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            "kanban-board",
            Fault::Silent,
        );
    }
    let (approved, live) = opened("kanban-board");

    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        "kanban-board",
        Fault::Silent,
    );

    assert_eq!(said, Told::Again);
    assert!(approved.record("kanban-board").is_some());
}

#[test]
fn a_plugin_turned_on_again_loses_its_mark_and_keeps_the_others() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    for id in ["kanban-board", "calendar-view"] {
        let (approved, live) = opened(id);
        for _ in 0..FAILURES_BEFORE_STOP {
            told(
                &warding,
                cache.path(),
                &approved,
                Some(&live),
                id,
                Fault::Silent,
            );
        }
    }

    assert!(cleared(cache.path(), "kanban-board").unwrap());
    assert!(!cleared(cache.path(), "kanban-board").unwrap());

    let kept = marks(cache.path());
    assert_eq!(kept.stopped("kanban-board"), None);
    assert_eq!(kept.stopped("calendar-view"), Some(Fault::Silent));
}

#[test]
fn clearing_a_cache_with_no_marks_writes_nothing() {
    let cache = tempfile::tempdir().unwrap();

    assert!(!cleared(cache.path(), "kanban-board").unwrap());
    assert!(!cache.path().join(HEALTH).exists());
}

#[test]
fn a_forgotten_official_comes_back_from_the_installer_once_more() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    let (approved, live) = opened("cerebro");
    for _ in 1..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            "cerebro",
            Fault::Silent,
        );
    }
    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        "cerebro",
        Fault::Silent,
    );
    assert_eq!(said, Told::Restored);

    forgotten(&warding, "cerebro");
    for _ in 1..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            "cerebro",
            Fault::Silent,
        );
    }
    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        "cerebro",
        Fault::Silent,
    );

    assert_eq!(said, Told::Restored);
}

#[test]
fn one_plugin_stopping_leaves_the_others_in_the_bridge_and_the_frames() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("kanban-board");
    assert!(approved.open(record("calendar-view")));
    assert!(live.open("calendar-view", std::path::PathBuf::from("y")));
    let warding = Warding::default();

    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            "kanban-board",
            Fault::Silent,
        );
    }

    assert!(approved.record("calendar-view").is_some());
    assert!(live.folder("calendar-view").is_some());
    assert_eq!(marks(cache.path()).stopped("calendar-view"), None);
}

#[test]
fn an_answered_call_in_between_keeps_a_plugin_from_ever_being_stopped() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("kanban-board");
    let warding = Warding::default();

    for _ in 0..FAILURES_BEFORE_STOP * 3 {
        for _ in 1..FAILURES_BEFORE_STOP {
            let said = told(
                &warding,
                cache.path(),
                &approved,
                Some(&live),
                "kanban-board",
                Fault::Silent,
            );
            assert_eq!(said, Told::Again);
        }
        warding
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .worked("kanban-board");
    }

    assert!(approved.record("kanban-board").is_some());
    assert_eq!(marks(cache.path()).stopped("kanban-board"), None);
}

#[test]
fn a_mark_file_that_does_not_read_is_replaced_by_the_next_stop() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(cache.path().join(HEALTH), b"{broken").unwrap();
    let (approved, live) = opened("kanban-board");
    let warding = Warding::default();

    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            "kanban-board",
            Fault::Navigated,
        );
    }

    assert_eq!(
        marks(cache.path()).stopped("kanban-board"),
        Some(Fault::Navigated)
    );
}

#[test]
fn an_official_stopped_after_its_installer_copy_is_marked_and_leaves_the_bridge() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("cerebro");
    let warding = Warding::default();
    let mut all = Vec::new();

    for _ in 0..FAILURES_BEFORE_STOP * 2 {
        all.push(told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            "cerebro",
            Fault::Silent,
        ));
    }

    assert_eq!(all.iter().filter(|one| **one == Told::Restored).count(), 1);
    assert_eq!(all.last(), Some(&Told::Stopped));
    assert!(approved.record("cerebro").is_none());
    assert_eq!(marks(cache.path()).stopped("cerebro"), Some(Fault::Silent));
}
