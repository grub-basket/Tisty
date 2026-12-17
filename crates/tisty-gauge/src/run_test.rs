use std::path::{Path, PathBuf};

use super::*;

fn made(root: &Path, tail: &str) -> PathBuf {
    let at = root.join(tail);
    std::fs::create_dir_all(&at).unwrap();
    at
}

#[test]
fn a_profile_under_sandboxes_is_accepted() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path(), "data/sandboxes/carga");
    let config = made(room.path(), "config/Sandboxes/carga");
    assert_eq!(sandbox_only(&data, &config), Ok(()));
}

#[test]
fn folders_that_are_not_a_profile_under_sandboxes_are_refused() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path(), "data/profile");
    let config = made(room.path(), "config/profile");
    assert!(sandbox_only(&data, &config).is_err());
}

#[test]
fn one_folder_outside_the_sandboxes_is_enough_to_refuse() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path(), "data/sandboxes/carga");
    let config = made(room.path(), "config/profile");
    assert!(sandbox_only(&data, &config).is_err());
    assert!(sandbox_only(&config, &data).is_err());
}

#[test]
fn a_path_that_climbs_out_of_sandboxes_is_refused() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path(), "data/sandboxes/carga");
    made(room.path(), "config/sandboxes/carga");
    let config = room.path().join("config/sandboxes/carga/..");
    assert!(sandbox_only(&data, &config).is_err());
}

#[test]
fn a_name_that_only_contains_sandboxes_is_not_the_parent() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path(), "my-sandboxes-here/carga");
    let config = made(room.path(), "my-sandboxes-here/other");
    assert!(sandbox_only(&data, &config).is_err());
}

#[test]
fn folders_that_do_not_exist_are_refused() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data/sandboxes/none");
    let config = room.path().join("config/sandboxes/none");
    assert!(sandbox_only(&data, &config).is_err());
}
