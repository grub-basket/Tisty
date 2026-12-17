use super::untie_at;
use std::path::PathBuf;

struct Laid {
    shelf: PathBuf,
    link: PathBuf,
    folder: PathBuf,
    _tmp: tempfile::TempDir,
}

fn laid() -> Laid {
    let tmp = tempfile::tempdir().unwrap();
    let shelf = tmp.path().join("bin");
    let folder = tmp.path().join("Tisty.app/Contents/MacOS");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("tisty"), b"#!/bin/sh\n").unwrap();
    Laid {
        link: shelf.join("tisty"),
        shelf,
        folder,
        _tmp: tmp,
    }
}

fn linked(it: &Laid) {
    std::fs::create_dir_all(&it.shelf).unwrap();
    std::os::unix::fs::symlink(it.folder.join("tisty"), &it.link).unwrap();
}

#[test]
fn the_link_is_taken_back_out() {
    let it = laid();
    linked(&it);

    assert!(untie_at(&it.link).unwrap());
    assert!(it.link.symlink_metadata().is_err());
}

#[test]
fn taking_out_what_was_never_there_changes_nothing() {
    let it = laid();

    assert!(!untie_at(&it.link).unwrap());
}

#[test]
fn somebody_elses_command_is_left_alone_when_the_link_is_taken_out() {
    let it = laid();
    std::fs::create_dir_all(&it.shelf).unwrap();
    std::fs::write(&it.link, b"somebody else's command").unwrap();

    assert!(!untie_at(&it.link).unwrap());
    assert!(it.link.is_file());
}

#[test]
fn a_link_to_a_command_installed_some_other_way_is_left_alone() {
    let it = laid();
    std::fs::create_dir_all(&it.shelf).unwrap();
    std::os::unix::fs::symlink("/opt/homebrew/bin/tisty", &it.link).unwrap();

    assert!(!untie_at(&it.link).unwrap());
    assert!(it.link.symlink_metadata().is_ok());
}

#[test]
fn a_link_of_ours_left_pointing_at_an_old_install_is_still_ours_to_take_out() {
    let it = laid();
    let gone = it.folder.parent().unwrap().join("Old/tisty");
    std::fs::create_dir_all(&it.shelf).unwrap();
    std::os::unix::fs::symlink(&gone, &it.link).unwrap();

    assert!(untie_at(&it.link).unwrap());
    assert!(it.link.symlink_metadata().is_err());
}
