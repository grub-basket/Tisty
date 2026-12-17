use std::fs;

use super::drawn_in;

fn leftovers(dir: &std::path::Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn an_id_drawn_once_is_the_one_read_after() {
    let room = tempfile::tempdir().unwrap();
    let first = drawn_in(room.path()).unwrap();
    assert_eq!(drawn_in(room.path()), Some(first));
}

#[test]
fn the_id_is_thirty_two_lowercase_hex_characters() {
    let room = tempfile::tempdir().unwrap();
    let id = drawn_in(room.path()).unwrap();
    assert_eq!(id.len(), 32);
    assert!(
        id.bytes()
            .all(|one| matches!(one, b'0'..=b'9' | b'a'..=b'f'))
    );
}

#[test]
fn two_folders_draw_two_different_ids() {
    let one = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    assert_ne!(drawn_in(one.path()), drawn_in(other.path()));
}

#[test]
fn an_empty_file_is_replaced_by_a_valid_id() {
    let room = tempfile::tempdir().unwrap();
    fs::write(room.path().join("inst"), "").unwrap();
    let id = drawn_in(room.path()).unwrap();
    assert_eq!(id.len(), 32);
    assert_eq!(fs::read_to_string(room.path().join("inst")).unwrap(), id);
}

#[test]
fn a_truncated_id_is_replaced_by_a_valid_id() {
    let room = tempfile::tempdir().unwrap();
    fs::write(room.path().join("inst"), "0123456789abcdef").unwrap();
    let id = drawn_in(room.path()).unwrap();
    assert_eq!(id.len(), 32);
    assert_ne!(id, "0123456789abcdef");
}

#[test]
fn garbage_is_replaced_by_a_valid_id() {
    let room = tempfile::tempdir().unwrap();
    fs::write(room.path().join("inst"), "z".repeat(32)).unwrap();
    let id = drawn_in(room.path()).unwrap();
    assert!(
        id.bytes()
            .all(|one| matches!(one, b'0'..=b'9' | b'a'..=b'f'))
    );
}

#[test]
fn an_uppercase_id_is_replaced_by_a_lowercase_one() {
    let room = tempfile::tempdir().unwrap();
    let upper = "ABCDEF0123456789ABCDEF0123456789";
    fs::write(room.path().join("inst"), upper).unwrap();
    let id = drawn_in(room.path()).unwrap();
    assert_ne!(id, upper);
    assert_eq!(id, id.to_lowercase());
}

#[test]
fn an_id_written_by_hand_is_kept_as_it_is() {
    let room = tempfile::tempdir().unwrap();
    let mine = "0123456789abcdef0123456789abcdef";
    fs::write(room.path().join("inst"), mine).unwrap();
    assert_eq!(drawn_in(room.path()).as_deref(), Some(mine));
    assert_eq!(fs::read_to_string(room.path().join("inst")).unwrap(), mine);
}

#[test]
fn whitespace_around_a_valid_id_is_trimmed() {
    let room = tempfile::tempdir().unwrap();
    let mine = "fedcba9876543210fedcba9876543210";
    fs::write(room.path().join("inst"), format!("  {mine}\r\n")).unwrap();
    assert_eq!(drawn_in(room.path()).as_deref(), Some(mine));
}

#[test]
fn a_missing_folder_is_created() {
    let room = tempfile::tempdir().unwrap();
    let deep = room.path().join("a").join("b");
    let id = drawn_in(&deep).unwrap();
    assert_eq!(fs::read_to_string(deep.join("inst")).unwrap(), id);
}

#[test]
fn nothing_is_left_beside_the_id() {
    let room = tempfile::tempdir().unwrap();
    drawn_in(room.path()).unwrap();
    assert_eq!(leftovers(room.path()), vec!["inst".to_string()]);
}

#[test]
fn nothing_is_left_beside_a_replaced_id() {
    let room = tempfile::tempdir().unwrap();
    fs::write(room.path().join("inst"), "broken").unwrap();
    drawn_in(room.path()).unwrap();
    assert!(
        leftovers(room.path())
            .iter()
            .all(|one| !one.ends_with(".new"))
    );
}

#[test]
fn a_folder_that_cannot_be_made_gives_no_id() {
    let room = tempfile::tempdir().unwrap();
    let file = room.path().join("plain");
    fs::write(&file, "x").unwrap();
    assert_eq!(drawn_in(&file.join("inside")), None);
}

#[test]
fn a_second_draw_racing_the_first_keeps_the_first_id() {
    let room = tempfile::tempdir().unwrap();
    let first = drawn_in(room.path()).unwrap();
    let at = room.path().join(super::FILE);
    super::written(room.path(), &at, "0123456789abcdef0123456789abcdef").unwrap();
    assert_eq!(drawn_in(room.path()), Some(first));
}

#[test]
fn the_folder_the_shell_names_first_keeps_the_id() {
    let room = tempfile::tempdir().unwrap();
    assert!(super::keep_identity_in(room.path()));
    assert!(!super::keep_identity_in(room.path().join("later")));
    let id = super::kept().unwrap();
    assert_eq!(super::kept(), Some(id.clone()));
    assert_eq!(drawn_in(room.path()), Some(id));
}
