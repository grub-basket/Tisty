use super::*;

fn draft(key: &str, words: &str, at: u64) -> KeptDraft {
    KeptDraft {
        key: key.into(),
        words: words.into(),
        base: "# Tarea\n".into(),
        at,
        sent: Vec::new(),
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
fn only_a_task_key_with_a_plain_id_names_a_task_file() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    for key in ["task:", "task:../x", "task:a/b", "task:a\\b"] {
        assert_eq!(
            kept_in(&at, &draft(key, "x", 1)).unwrap_err().code,
            "notATaskId"
        );
        assert_eq!(dropped_in(&at, key).unwrap_err().code, "notATaskId");
    }
    assert_eq!(
        kept_in(&at, &draft("aside:ONE", "x", 1)).unwrap_err().code,
        "noSuchDoc"
    );
    assert!(!at.exists());
}

#[test]
fn no_folder_yet_means_no_drafts() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(all_in(&tmp.path().join("drafts")).is_empty());
}

#[test]
fn a_document_draft_comes_back_as_its_own_file_and_goes_when_dropped() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    let one = draft("hevp3wf9-0001", "lo recién escrito", 7);

    kept_in(&at, &one).unwrap();
    assert!(at.join("doc-hevp3wf9-0001.json").is_file());
    assert_eq!(all_in(&at), vec![one.clone()]);

    dropped_in(&at, &one.key).unwrap();
    assert!(all_in(&at).is_empty());
    assert!(!at.join("doc-hevp3wf9-0001.json").exists());
}

#[test]
fn a_task_and_a_document_draft_live_side_by_side() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("task:ONE", "tarea", 1)).unwrap();
    kept_in(&at, &draft("hevp3wf9-0001", "documento", 2)).unwrap();

    let mut keys: Vec<_> = all_in(&at).into_iter().map(|one| one.key).collect();
    keys.sort();
    assert_eq!(
        keys,
        vec!["hevp3wf9-0001".to_string(), "task:ONE".to_string()]
    );
}

#[test]
fn a_key_that_is_no_document_file_name_names_no_file() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    for key in ["../x", "a.b", "x-", "", "x-12a", "a/b-0001", "a\\b-0001"] {
        assert_eq!(
            kept_in(&at, &draft(key, "x", 1)).unwrap_err().code,
            "noSuchDoc",
            "key {key:?}"
        );
        assert_eq!(
            dropped_in(&at, key).unwrap_err().code,
            "noSuchDoc",
            "key {key:?}"
        );
    }
    assert!(!at.exists());
}

#[test]
fn a_file_whose_name_is_not_the_one_its_key_names_is_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "propio", 1)).unwrap();
    // A file cannot speak for a document that is not its own.
    std::fs::write(
        at.join("doc-hevp3wf9-0002.json"),
        br#"{"key":"hevp3wf9-0001","words":"ajeno","base":"","at":9}"#,
    )
    .unwrap();
    std::fs::write(
        at.join("task-ONE.json"),
        br#"{"key":"hevp3wf9-0003","words":"ajeno","base":"","at":9}"#,
    )
    .unwrap();

    assert_eq!(all_in(&at), vec![draft("hevp3wf9-0001", "propio", 1)]);
}

#[test]
fn a_broken_document_file_is_skipped_and_no_temporary_file_is_left() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "uno", 1)).unwrap();
    kept_in(&at, &draft("hevp3wf9-0001", "dos", 2)).unwrap();
    std::fs::write(at.join("doc-hevp3wf9-0002.json"), b"{\"key\":\"hevp3wf9-00").unwrap();

    assert_eq!(all_in(&at), vec![draft("hevp3wf9-0001", "dos", 2)]);
    let mut names: Vec<_> = std::fs::read_dir(&at)
        .unwrap()
        .flatten()
        .map(|one| one.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            "doc-hevp3wf9-0001.json".to_string(),
            "doc-hevp3wf9-0002.json".to_string()
        ]
    );
    assert!(names.iter().all(|one| !one.ends_with(".tmp")));
}

#[test]
fn a_temporary_file_a_dead_process_left_is_swept_and_one_of_this_process_is_not() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    std::fs::create_dir_all(&at).unwrap();
    let dead = at.join("doc-hevp3wf9-0001.0.7.tmp");
    let ours = at.join(format!("doc-hevp3wf9-0001.{}.7.tmp", std::process::id()));
    std::fs::write(&dead, b"{").unwrap();
    std::fs::write(&ours, b"{").unwrap();

    assert!(all_in(&at).is_empty());

    assert!(!dead.exists());
    assert!(ours.exists());
}

fn edit(at: u64, from: usize, to: usize, insert: &str) -> DraftEdit {
    DraftEdit {
        at,
        from,
        to,
        insert: insert.into(),
        sent: None,
        landed: None,
    }
}

#[test]
fn the_changes_typed_after_a_whole_draft_are_read_back_over_it() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "hola", 1)).unwrap();

    edited_in(&at, "hevp3wf9-0001", &[edit(2, 4, 4, " mundo")]).unwrap();
    edited_in(
        &at,
        "hevp3wf9-0001",
        &[edit(3, 0, 1, "H"), edit(4, 10, 10, "!")],
    )
    .unwrap();

    let back = all_in(&at);
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].words, "Hola mundo!");
    assert_eq!(back[0].at, 4);
    assert_eq!(back[0].base, "# Tarea\n");
}

#[test]
fn changes_count_in_the_window_s_units_so_a_word_after_an_emoji_lands_where_it_was_typed() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "a😀b", 1)).unwrap();

    // The emoji is two units in the window, four bytes on the disk.
    edited_in(&at, "hevp3wf9-0001", &[edit(2, 3, 3, "ñ")]).unwrap();

    assert_eq!(all_in(&at)[0].words, "a😀ñb");
}

#[test]
fn a_line_the_process_died_in_the_middle_of_ends_the_reading_and_keeps_what_came_before() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "hola", 1)).unwrap();
    edited_in(&at, "hevp3wf9-0001", &[edit(2, 4, 4, " mundo")]).unwrap();
    let file = at.join("doc-hevp3wf9-0001.json");
    let mut bytes = std::fs::read(&file).unwrap();
    bytes.extend_from_slice(br#"{"at":3,"from":0,"to":0,"ins"#);
    std::fs::write(&file, bytes).unwrap();

    assert_eq!(all_in(&at)[0].words, "hola mundo");
}

#[test]
fn a_change_out_of_the_words_ends_the_reading_instead_of_breaking_them() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "hola", 1)).unwrap();

    edited_in(
        &at,
        "hevp3wf9-0001",
        &[edit(2, 9, 12, "x"), edit(3, 4, 4, "!")],
    )
    .unwrap();

    assert_eq!(all_in(&at)[0].words, "hola");
}

#[test]
fn a_change_with_no_whole_draft_to_go_over_is_refused_and_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    std::fs::create_dir_all(&at).unwrap();

    assert!(edited_in(&at, "hevp3wf9-0001", &[edit(2, 0, 0, "x")]).is_err());

    assert!(all_in(&at).is_empty());
    assert!(!at.join("doc-hevp3wf9-0001.json").exists());
}

#[test]
fn a_whole_draft_written_again_leaves_the_old_changes_behind() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "hola", 1)).unwrap();
    edited_in(&at, "hevp3wf9-0001", &[edit(2, 4, 4, " mundo")]).unwrap();

    kept_in(&at, &draft("hevp3wf9-0001", "adios", 5)).unwrap();

    assert_eq!(all_in(&at)[0].words, "adios");
}

// The app died after a save of the first words landed and before the draft took them as its base: woven from the older
// base, more words typed at the same place are a clash. So the draft marks where a save went out, and the next run
// takes the disk as the base when it holds those very words.
#[test]
fn the_words_a_save_went_out_with_are_read_back_with_the_draft() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "leche", 1)).unwrap();
    let mut sent = edit(2, 5, 5, " y pan");
    edited_in(&at, "hevp3wf9-0001", std::slice::from_ref(&sent)).unwrap();
    sent = edit(3, 11, 11, "");
    sent.sent = Some(1);
    edited_in(&at, "hevp3wf9-0001", &[sent, edit(4, 11, 11, " y miel")]).unwrap();

    let back = &all_in(&at)[0];
    assert_eq!(back.words, "leche y pan y miel");
    assert_eq!(back.sent, vec!["leche y pan".to_string()]);
}

#[test]
fn woven_from_the_older_base_the_same_paragraph_clashes_which_is_why_the_save_is_marked() {
    let s0 = "# Compras\n\nleche\n";
    let a = "# Compras\n\nleche y pan\n";
    let ab = "# Compras\n\nleche y pan y miel\n";
    assert_eq!(tisty_core::merge::merged(s0, ab, a), None);
    assert_eq!(tisty_core::merge::merged(a, ab, a).as_deref(), Some(ab));
}

#[test]
fn a_save_that_landed_while_typing_goes_on_takes_the_marked_words_as_the_base() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "leche", 1)).unwrap();
    let mut sent = edit(2, 5, 5, " y pan");
    sent.sent = Some(1);
    let mut landed = edit(3, 0, 0, "");
    landed.landed = Some(1);
    edited_in(
        &at,
        "hevp3wf9-0001",
        &[sent, edit(3, 11, 11, " y miel"), landed],
    )
    .unwrap();

    let back = &all_in(&at)[0];
    assert_eq!(back.words, "leche y pan y miel");
    assert_eq!(back.base, "leche y pan");
}

#[test]
fn a_document_draft_whose_words_all_landed_is_not_brought_back_and_goes() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "leche", 1)).unwrap();
    let mut sent = edit(2, 5, 5, " y pan");
    sent.sent = Some(1);
    let mut landed = edit(3, 0, 0, "");
    landed.landed = Some(1);
    edited_in(&at, "hevp3wf9-0001", &[sent, landed]).unwrap();

    assert!(all_in(&at).is_empty());
    assert!(!at.join("doc-hevp3wf9-0001.json").exists());
}

#[test]
fn a_save_that_lands_while_a_later_one_waits_takes_its_own_words_as_the_base() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("drafts");
    kept_in(&at, &draft("hevp3wf9-0001", "a", 1)).unwrap();
    let mut first = edit(2, 1, 1, "b");
    first.sent = Some(7);
    let mut second = edit(3, 2, 2, "c");
    second.sent = Some(8);
    let mut landed = edit(4, 0, 0, "");
    landed.landed = Some(7);
    edited_in(
        &at,
        "hevp3wf9-0001",
        &[first, second, edit(5, 3, 3, "d"), landed],
    )
    .unwrap();

    let back = &all_in(&at)[0];
    assert_eq!(back.words, "abcd");
    assert_eq!(back.base, "ab");
    assert_eq!(back.sent, vec!["abc".to_string()]);
}
