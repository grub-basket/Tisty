use std::fs;
use std::path::Path;
use std::sync::Arc;

use super::{Seal, Sealed};
use crate::{Hitch, Secrets};

struct Flipped;

impl Seal for Flipped {
    fn sealed(&self, open: &[u8]) -> Result<Vec<u8>, Hitch> {
        Ok(open.iter().map(|one| !one).collect())
    }

    fn opened(&self, sealed: &[u8]) -> Result<Vec<u8>, Hitch> {
        self.sealed(sealed)
    }
}

struct Gone;

impl Seal for Gone {
    fn sealed(&self, open: &[u8]) -> Result<Vec<u8>, Hitch> {
        Ok(open.to_vec())
    }

    fn opened(&self, _: &[u8]) -> Result<Vec<u8>, Hitch> {
        Err(Hitch::Lost)
    }
}

struct Scrambled;

impl Seal for Scrambled {
    fn sealed(&self, open: &[u8]) -> Result<Vec<u8>, Hitch> {
        Ok(open.to_vec())
    }

    fn opened(&self, _: &[u8]) -> Result<Vec<u8>, Hitch> {
        Ok(vec![0xff, 0xfe, 0xfd])
    }
}

fn files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for one in fs::read_dir(dir).unwrap() {
        let one = one.unwrap().path();
        if one.is_dir() {
            found.extend(files(&one));
        } else {
            found.push(one);
        }
    }
    found
}

#[test]
fn a_token_written_is_read_back_and_forgotten() {
    let room = tempfile::tempdir().unwrap();
    let kept = Sealed::under(room.path(), "store", Arc::new(Flipped));
    kept.write("drive", "token").unwrap();
    assert_eq!(kept.read("drive").unwrap().as_deref(), Some("token"));
    kept.forget("drive").unwrap();
    assert_eq!(kept.read("drive").unwrap(), None);
}

#[test]
fn a_key_never_written_reads_as_nothing() {
    let room = tempfile::tempdir().unwrap();
    let kept = Sealed::under(room.path(), "store", Arc::new(Flipped));
    assert_eq!(kept.read("drive").unwrap(), None);
}

#[test]
fn forgetting_a_key_never_written_is_fine() {
    let room = tempfile::tempdir().unwrap();
    let kept = Sealed::under(room.path(), "store", Arc::new(Flipped));
    assert!(kept.forget("drive").is_ok());
}

#[test]
fn a_token_written_again_replaces_the_old_one() {
    let room = tempfile::tempdir().unwrap();
    let kept = Sealed::under(room.path(), "store", Arc::new(Flipped));
    kept.write("drive", "old").unwrap();
    kept.write("drive", "new").unwrap();
    assert_eq!(kept.read("drive").unwrap().as_deref(), Some("new"));
}

#[test]
fn the_file_holds_the_sealed_bytes_and_not_the_token() {
    let room = tempfile::tempdir().unwrap();
    let kept = Sealed::under(room.path(), "store", Arc::new(Flipped));
    kept.write("drive", "token").unwrap();
    let found = files(room.path());
    assert_eq!(found.len(), 1);
    let on_disk = fs::read(&found[0]).unwrap();
    let flipped: Vec<u8> = b"token".iter().map(|one| !one).collect();
    assert_eq!(on_disk, flipped);
    assert_ne!(on_disk, b"token");
}

#[test]
fn a_seal_that_lost_its_key_reads_as_lost() {
    let room = tempfile::tempdir().unwrap();
    let kept = Sealed::under(room.path(), "store", Arc::new(Gone));
    kept.write("drive", "token").unwrap();
    assert!(matches!(kept.read("drive"), Err(Hitch::Lost)));
}

#[test]
fn bytes_that_open_to_no_text_read_as_broken() {
    let room = tempfile::tempdir().unwrap();
    let kept = Sealed::under(room.path(), "store", Arc::new(Scrambled));
    kept.write("drive", "token").unwrap();
    assert!(matches!(kept.read("drive"), Err(Hitch::Broke(_))));
}

#[test]
fn a_key_that_climbs_out_stays_inside_its_scope() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path().join("home");
    let kept = Sealed::under(&home, "store", Arc::new(Flipped));
    kept.write("../escape", "token").unwrap();
    assert_eq!(kept.read("../escape").unwrap().as_deref(), Some("token"));
    assert!(!room.path().join("escape").exists());
    assert!(!home.join("escape").exists());
    let found = files(room.path());
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with(home.join("store")));
}

#[test]
fn a_scope_that_climbs_out_stays_inside_home() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path().join("home");
    let kept = Sealed::under(&home, "../../out/side", Arc::new(Flipped));
    kept.write("a/b", "token").unwrap();
    let found = files(room.path());
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with(&home));
    assert_eq!(
        found[0].strip_prefix(&home).unwrap().components().count(),
        2
    );
}

#[test]
fn slashes_and_spaces_in_a_key_are_flattened() {
    let room = tempfile::tempdir().unwrap();
    let kept = Sealed::under(room.path(), "store", Arc::new(Flipped));
    kept.write("drive: ana/one two", "token").unwrap();
    let found = files(room.path());
    assert_eq!(found.len(), 1);
    let name = found[0].file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        name.chars()
            .all(|one| one.is_ascii_alphanumeric() || one == '_' || one == '-')
    );
    assert_eq!(
        kept.read("drive: ana/one two").unwrap().as_deref(),
        Some("token")
    );
}

#[test]
fn two_scopes_keep_the_same_key_apart() {
    let room = tempfile::tempdir().unwrap();
    let one = Sealed::under(room.path(), "one", Arc::new(Flipped));
    let other = Sealed::under(room.path(), "other", Arc::new(Flipped));
    one.write("drive", "first").unwrap();
    other.write("drive", "second").unwrap();
    assert_eq!(one.read("drive").unwrap().as_deref(), Some("first"));
    assert_eq!(other.read("drive").unwrap().as_deref(), Some("second"));
    other.forget("drive").unwrap();
    assert_eq!(one.read("drive").unwrap().as_deref(), Some("first"));
}
