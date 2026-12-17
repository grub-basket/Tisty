use super::*;

fn put(dir: &Path, named: &str, body: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(named), body).unwrap();
}

fn read(dir: &Path, named: &str) -> String {
    std::fs::read_to_string(dir.join(named)).unwrap_or_default()
}

#[test]
fn what_is_installed_is_what_was_copied_aside_however_the_folder_changes_after() {
    let room = tempfile::tempdir().unwrap();
    let (theirs, mine, aside) = (
        room.path().join("theirs"),
        room.path().join("mine"),
        room.path().join("aside"),
    );
    put(&theirs, "000001.tisty", "lo cerrado\n");
    put(&mine, "000001.tisty", "lo cerrado\n");
    put(&theirs, "active.tisty", "lo comprobado\n");
    put(&theirs, "active.sig", "la firma\n");
    let known: Named = [std::ffi::OsString::from("000001.tisty")]
        .into_iter()
        .collect();

    staged(&theirs, &mine, &known, &aside).unwrap();
    put(&theirs, "active.tisty", "lo que nadie comprobó\n");
    copy_segments(&aside, &mine, false, &known).unwrap();

    assert_eq!(read(&mine, "active.tisty"), "lo comprobado\n");
    assert_eq!(read(&mine, "active.sig"), "la firma\n");
    assert_eq!(read(&aside, "000001.tisty"), "lo cerrado\n");
}

#[test]
fn what_both_sides_hold_the_same_is_copied_aside_from_this_side() {
    let room = tempfile::tempdir().unwrap();
    let (theirs, mine, aside) = (
        room.path().join("theirs"),
        room.path().join("mine"),
        room.path().join("aside"),
    );
    put(&theirs, "000001.tisty", "cambiado en la carpeta\n");
    put(&mine, "000001.tisty", "lo de aquí\n");
    let known: Named = [std::ffi::OsString::from("000001.tisty")]
        .into_iter()
        .collect();

    staged(&theirs, &mine, &known, &aside).unwrap();

    assert_eq!(read(&aside, "000001.tisty"), "lo de aquí\n");
}

#[test]
fn only_plain_files_are_copied_aside_and_an_old_copy_is_cleared_first() {
    let room = tempfile::tempdir().unwrap();
    let (theirs, mine, aside) = (
        room.path().join("theirs"),
        room.path().join("mine"),
        room.path().join("aside"),
    );
    put(&theirs, "active.tisty", "lo nuevo\n");
    std::fs::create_dir_all(theirs.join("un-directorio")).unwrap();
    put(&aside, "de-antes.tisty", "lo de la vuelta pasada\n");

    staged(&theirs, &mine, &Named::default(), &aside).unwrap();

    assert_eq!(read(&aside, "active.tisty"), "lo nuevo\n");
    assert!(!aside.join("un-directorio").exists());
    assert!(!aside.join("de-antes.tisty").exists());
}

#[test]
fn a_signature_changed_beside_segments_held_the_same_is_something_new() {
    let room = tempfile::tempdir().unwrap();
    let (theirs, mine) = (room.path().join("theirs"), room.path().join("mine"));
    put(&theirs, "active.tisty", "lo mismo\n");
    put(&mine, "active.tisty", "lo mismo\n");
    put(&theirs, "active.sig", "la firma de allá\n");
    put(&mine, "active.sig", "la firma de acá\n");

    assert!(beside_differs(&theirs, &mine));

    put(&mine, "active.sig", "la firma de allá\n");
    assert!(!beside_differs(&theirs, &mine));
}

#[test]
fn a_live_segment_the_closed_one_already_holds_is_not_carried() {
    let room = tempfile::tempdir().unwrap();
    let (theirs, mine) = (room.path().join("theirs"), room.path().join("mine"));
    put(&theirs, "000001.tisty", "uno\ndos\ntres\n");
    put(&theirs, "active.tisty", "uno\ndos\n");
    put(&theirs, "active.sig", "la firma vieja\n");

    let (done, _) = copy_segments(&theirs, &mine, false, &Named::default()).unwrap();

    assert_eq!(done, 1);
    assert_eq!(read(&mine, "000001.tisty"), "uno\ndos\ntres\n");
    assert!(
        !mine.join("active.tisty").exists(),
        "a leftover of a rotation became the live segment"
    );
}

#[test]
fn an_empty_live_segment_is_carried_all_the_same() {
    let room = tempfile::tempdir().unwrap();
    let (theirs, mine) = (room.path().join("theirs"), room.path().join("mine"));
    put(&theirs, "000001.tisty", "uno\ndos\n");
    put(&theirs, "active.tisty", "");

    copy_segments(&theirs, &mine, false, &Named::default()).unwrap();

    assert!(mine.join("active.tisty").is_file());
}

#[test]
fn a_leftover_live_segment_does_not_stop_one_history_from_growing_into_the_other() {
    let room = tempfile::tempdir().unwrap();
    let (ours, theirs) = (room.path().join("ours"), room.path().join("theirs"));
    put(&ours, "000001.tisty", "uno\ndos\ntres\n");
    put(&ours, "active.tisty", "uno\ndos\n");
    put(&theirs, "000001.tisty", "uno\ndos\ntres\n");
    put(&theirs, "000002.tisty", "cuatro\n");

    let grew = one_grew_from_the_other(&ours, &theirs);

    assert!(
        matches!(grew, Grew::Yes),
        "a leftover was counted as part of the history"
    );
}

fn sown(store: &Path, device: &str, many: usize) {
    let whose = tisty_core::event::DeviceId(device.into());
    let paths = tisty_core::Paths::new(store.to_path_buf(), store.join("config"));
    let mut held = tisty_core::Store::open(store, whose.clone())
        .unwrap()
        .signing_with(tisty_core::signing::mine(&paths, &whose));
    for n in 0..many {
        held.append(tisty_core::Op::TaskAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::TaskAdd::new(format!("t{n}"), "a0"),
        })
        .unwrap();
    }
}

fn counted_before(mine: &Path, theirs: &Path) -> bool {
    let held = match tisty_core::store::distinct_in(mine) {
        Ok(held) => held,
        Err(tisty_core::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => 0,
        Err(_) => return false,
    };
    if tisty_core::store::check_device(theirs).is_err() {
        return false;
    }
    let Ok(coming) = tisty_core::store::distinct_in(theirs) else {
        return false;
    };
    coming > held && (held == 0 || matches!(one_grew_from_the_other(mine, theirs), Grew::Yes))
}

fn answers(mine: &Path, theirs: &Path) -> bool {
    let now = ours_went_missing(mine, theirs, &Named::default());
    assert_eq!(now, counted_before(mine, theirs), "the answer changed");
    now
}

fn grown(room: &Path, mine: usize, theirs: usize) -> (std::path::PathBuf, std::path::PathBuf) {
    let (a, b) = (room.join("a"), room.join("b"));
    sown(&a, "dev_c", mine);
    std::fs::create_dir_all(b.join("dev_c")).unwrap();
    std::fs::copy(
        a.join("dev_c").join("active.tisty"),
        b.join("dev_c").join("active.tisty"),
    )
    .unwrap();
    sown(&b, "dev_c", theirs - mine);
    (a.join("dev_c"), b.join("dev_c"))
}

#[test]
fn a_folder_segment_identical_to_ours_is_nothing_gone_missing() {
    let room = tempfile::tempdir().unwrap();
    let (mine, theirs) = grown(room.path(), 3, 3);

    assert!(!answers(&mine, &theirs));
}

#[test]
fn a_live_segment_in_the_folder_that_is_a_prefix_of_ours_is_nothing_gone_missing() {
    let room = tempfile::tempdir().unwrap();
    let (theirs, mine) = grown(room.path(), 3, 5);

    assert!(!answers(&mine, &theirs));
}

#[test]
fn a_folder_segment_with_more_events_than_ours_is_still_history_gone_missing() {
    let room = tempfile::tempdir().unwrap();
    let (mine, theirs) = grown(room.path(), 3, 5);

    assert!(answers(&mine, &theirs));
}

#[test]
fn a_segment_only_the_folder_has_is_counted_as_before() {
    let room = tempfile::tempdir().unwrap();
    let (mine, theirs) = grown(room.path(), 3, 3);
    std::fs::copy(mine.join("active.tisty"), theirs.join("000001.tisty")).unwrap();

    assert!(!each_opens_ours(&mine, &theirs, &Named::default()));
    answers(&mine, &theirs);
}

#[test]
fn a_folder_segment_holding_more_in_a_closed_file_is_counted_as_before() {
    let room = tempfile::tempdir().unwrap();
    let (mine, theirs) = grown(room.path(), 3, 3);
    let (more, _) = grown(&room.path().join("more"), 6, 6);
    std::fs::remove_file(theirs.join("active.tisty")).unwrap();
    std::fs::copy(more.join("active.tisty"), theirs.join("000001.tisty")).unwrap();

    assert!(!each_opens_ours(&mine, &theirs, &Named::default()));
    answers(&mine, &theirs);
}

#[test]
fn a_segment_of_the_same_length_but_other_bytes_is_counted_as_before() {
    let room = tempfile::tempdir().unwrap();
    let (mine, theirs) = grown(room.path(), 3, 3);
    let said = std::fs::read_to_string(theirs.join("active.tisty")).unwrap();
    std::fs::write(theirs.join("active.tisty"), said.replace("t1", "t9")).unwrap();

    assert!(!each_opens_ours(&mine, &theirs, &Named::default()));
    answers(&mine, &theirs);
}

#[test]
fn a_history_of_ours_that_is_missing_is_counted_as_before() {
    let room = tempfile::tempdir().unwrap();
    let (_, theirs) = grown(room.path(), 2, 2);
    let mine = room.path().join("nothing").join("dev_c");

    assert!(answers(&mine, &theirs));
}

#[test]
fn a_closed_segment_already_known_alike_is_trusted_without_being_read() {
    let room = tempfile::tempdir().unwrap();
    let (mine, theirs) = grown(room.path(), 3, 3);
    let (more, _) = grown(&room.path().join("more"), 6, 6);
    for dir in [&mine, &theirs] {
        std::fs::remove_file(dir.join("active.tisty")).unwrap();
    }
    std::fs::copy(more.join("active.tisty"), theirs.join("000001.tisty")).unwrap();
    let said = std::fs::read_to_string(more.join("active.tisty")).unwrap();
    std::fs::write(mine.join("000001.tisty"), said.replace("t1", "t9")).unwrap();
    let known: Named = [std::ffi::OsString::from("000001.tisty")]
        .into_iter()
        .collect();

    assert!(!ours_went_missing(&mine, &theirs, &known));
    assert!(!each_opens_ours(&mine, &theirs, &Named::default()));
    answers(&mine, &theirs);
}
