use super::*;

fn draft(key: &str, words: &str, at: u64) -> KeptDraft {
    KeptDraft {
        key: key.into(),
        words: words.into(),
        base: "# Tarea\n".into(),
        at,
    }
}

#[test]
fn a_kept_draft_comes_back_from_the_disk_and_goes_when_dropped() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    let one = draft("task:01M9RBSWM2AB01CFFEWJ398ZHF", "lo escrito sin disco", 1);

    kept_in(&at, &one).unwrap();
    assert_eq!(all_in(&at), vec![one.clone()]);

    dropped_in(&at, &one.key).unwrap();
    assert!(all_in(&at).is_empty());
    dropped_in(&at, &one.key).unwrap();
}

#[test]
fn a_newer_draft_takes_the_place_of_the_last_and_leaves_no_temporary_file() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("task:ONE", "antes", 1)).unwrap();
    kept_in(&at, &draft("task:ONE", "después", 2)).unwrap();

    assert_eq!(all_in(&at), vec![draft("task:ONE", "después", 2)]);
    let names: Vec<_> = std::fs::read_dir(&at)
        .unwrap()
        .flatten()
        .map(|one| one.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["task-ONE.json".to_string()]);
}

#[test]
fn a_broken_file_is_skipped_and_the_others_still_come_back() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("task:GOOD", "sigue", 1)).unwrap();
    std::fs::write(at.join("task-BROKEN.json"), b"{\"key\":\"task:BROK").unwrap();
    std::fs::write(
        at.join("task-ELSE.json"),
        br#"{"key":"../x","words":"","base":"","at":1}"#,
    )
    .unwrap();

    assert_eq!(all_in(&at), vec![draft("task:GOOD", "sigue", 1)]);
}

#[test]
fn only_a_task_key_names_a_file() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    for key in [
        "4nnctnme-0001",
        "task:",
        "task:../x",
        "task:a/b",
        "task:a\\b",
        "aside:ONE",
    ] {
        assert_eq!(
            kept_in(&at, &draft(key, "x", 1)).unwrap_err().code,
            "notATaskId"
        );
        assert_eq!(dropped_in(&at, key).unwrap_err().code, "notATaskId");
    }
    assert!(!at.exists());
}

#[test]
fn no_folder_yet_means_no_drafts() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(all_in(&tmp.path().join("drafts")).is_empty());
}
