use zeroize::Zeroizing;

use crate::DeviceId;
use crate::signing::{self, KeySeal};
use crate::store::identity::Kept;

use super::{opened, placed};

struct Flipped;

impl KeySeal for Flipped {
    fn sealed(&self, open: &[u8]) -> Option<Vec<u8>> {
        let mut sealed = b"sealed:".to_vec();
        sealed.extend(open.iter().map(|one| !one));
        Some(sealed)
    }

    fn opened(&self, sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let inside = sealed.strip_prefix(b"sealed:")?;
        Some(Zeroizing::new(inside.iter().map(|one| !one).collect()))
    }
}

struct Lost;

impl KeySeal for Lost {
    fn sealed(&self, open: &[u8]) -> Option<Vec<u8>> {
        Flipped.sealed(open)
    }

    fn opened(&self, _sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        None
    }
}

struct Short;

impl KeySeal for Short {
    fn sealed(&self, open: &[u8]) -> Option<Vec<u8>> {
        Flipped.sealed(open)
    }

    fn opened(&self, _sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        Some(Zeroizing::new(vec![1u8; 16]))
    }
}

fn me() -> DeviceId {
    DeviceId("dev_sealedkey".into())
}

fn you() -> DeviceId {
    DeviceId("dev_other".into())
}

fn room() -> (tempfile::TempDir, crate::Paths) {
    let room = tempfile::tempdir().unwrap();
    let paths = crate::Paths::new(room.path().join("data"), room.path().join("config"));
    (room, paths)
}

#[test]
fn a_sealed_key_is_the_same_key_on_every_start() {
    let (_room, paths) = room();
    let me = DeviceId("dev_sealedkey".into());
    let first = signing::mine_with(&paths, &me, Some(&Flipped)).unwrap();
    let again = signing::mine_with(&paths, &me, Some(&Flipped)).unwrap();
    assert_eq!(first.to_bytes(), again.to_bytes());
    let held = std::fs::read(signing::sealed_at(&paths, &me).unwrap()).unwrap();
    assert!(!held.windows(32).any(|part| part == first.to_bytes()));
    assert!(!signing::kept_at(&paths, &me).unwrap().exists());
}

#[test]
fn the_device_ids_used_here_are_valid_device_names() {
    assert!(crate::store::is_device_name(&me().0));
    assert!(crate::store::is_device_name(&you().0));
}

#[test]
fn a_plain_key_is_sealed_with_the_same_key_and_the_plain_file_goes() {
    let (_room, paths) = room();
    let plain = signing::kept_at(&paths, &me()).unwrap();
    std::fs::create_dir_all(plain.parent().unwrap()).unwrap();
    std::fs::write(&plain, [5u8; 32]).unwrap();
    let key = signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    assert_eq!(key.to_bytes(), [5u8; 32]);
    assert!(signing::sealed_at(&paths, &me()).unwrap().exists());
    assert!(!plain.exists());
    let again = signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    assert_eq!(again.to_bytes(), [5u8; 32]);
}

#[test]
fn a_plain_key_other_than_the_sealed_one_is_left_where_it_is() {
    let (_room, paths) = room();
    let first = signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    let plain = signing::kept_at(&paths, &me()).unwrap();
    std::fs::write(&plain, [6u8; 32]).unwrap();
    let again = signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    assert_eq!(again.to_bytes(), first.to_bytes());
    assert_eq!(std::fs::read(&plain).unwrap(), [6u8; 32]);
}

#[test]
fn a_seal_that_will_not_open_gives_no_key_and_leaves_the_sealed_file_alone() {
    let (_room, paths) = room();
    signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    let sealed = signing::sealed_at(&paths, &me()).unwrap();
    let before = std::fs::read(&sealed).unwrap();
    assert!(signing::mine_with(&paths, &me(), Some(&Lost)).is_none());
    assert_eq!(std::fs::read(&sealed).unwrap(), before);
    assert!(!signing::kept_at(&paths, &me()).unwrap().exists());
}

#[test]
fn a_seal_that_gives_back_the_wrong_length_gives_no_key() {
    let (_room, paths) = room();
    signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    let sealed = signing::sealed_at(&paths, &me()).unwrap();
    let before = std::fs::read(&sealed).unwrap();
    assert!(signing::mine_with(&paths, &me(), Some(&Short)).is_none());
    assert_eq!(std::fs::read(&sealed).unwrap(), before);
    assert!(!signing::kept_at(&paths, &me()).unwrap().exists());
}

#[test]
fn without_a_seal_a_sealed_file_gives_no_key_and_mints_no_plain_one() {
    let (_room, paths) = room();
    signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    assert!(signing::mine_with(&paths, &me(), None).is_none());
    assert!(!signing::kept_at(&paths, &me()).unwrap().exists());
}

#[test]
fn without_a_seal_and_no_sealed_file_a_plain_key_is_minted_as_before() {
    let (_room, paths) = room();
    let key = signing::mine_with(&paths, &me(), None).unwrap();
    let plain = signing::kept_at(&paths, &me()).unwrap();
    assert_eq!(std::fs::read(&plain).unwrap(), key.to_bytes());
    assert!(!signing::sealed_at(&paths, &me()).unwrap().exists());
    let again = signing::mine(&paths, &me()).unwrap();
    assert_eq!(again.to_bytes(), key.to_bytes());
}

#[test]
fn showing_a_sealed_key_mints_nothing_when_there_is_none() {
    let (_room, paths) = room();
    assert!(signing::shown_kept_with(&paths, &me(), Some(&Flipped)).is_none());
    assert!(!signing::kept_at(&paths, &me()).unwrap().exists());
    assert!(!signing::sealed_at(&paths, &me()).unwrap().exists());
}

#[test]
fn showing_a_sealed_key_reads_the_sealed_file() {
    let (_room, paths) = room();
    let key = signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    let shown = signing::shown_kept_with(&paths, &me(), Some(&Flipped)).unwrap();
    assert_eq!(shown, signing::shown(&key));
    assert!(signing::shown_kept_with(&paths, &me(), Some(&Lost)).is_none());
}

#[test]
fn showing_a_key_not_yet_sealed_falls_back_to_the_plain_file() {
    let (_room, paths) = room();
    let key = signing::mine_with(&paths, &me(), None).unwrap();
    let shown = signing::shown_kept_with(&paths, &me(), Some(&Flipped)).unwrap();
    assert_eq!(shown, signing::shown(&key));
    assert!(!signing::sealed_at(&paths, &me()).unwrap().exists());
}

#[test]
fn a_sealed_key_is_handed_on_sealed_to_the_new_device() {
    let (_room, paths) = room();
    let key = signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    assert!(signing::handed_on_with(
        &paths,
        &me(),
        &you(),
        Some(&Flipped)
    ));
    let there = signing::mine_with(&paths, &you(), Some(&Flipped)).unwrap();
    assert_eq!(there.to_bytes(), key.to_bytes());
    assert!(signing::sealed_at(&paths, &you()).unwrap().exists());
    assert!(!signing::kept_at(&paths, &you()).unwrap().exists());
}

#[test]
fn a_sealed_key_that_will_not_open_is_not_handed_on() {
    let (_room, paths) = room();
    signing::mine_with(&paths, &me(), Some(&Flipped)).unwrap();
    assert!(!signing::handed_on_with(&paths, &me(), &you(), Some(&Lost)));
    assert!(!signing::sealed_at(&paths, &you()).unwrap().exists());
}

#[test]
fn a_plain_key_is_handed_on_sealed_when_there_is_a_seal() {
    let (_room, paths) = room();
    let key = signing::mine_with(&paths, &me(), None).unwrap();
    assert!(signing::handed_on_with(
        &paths,
        &me(),
        &you(),
        Some(&Flipped)
    ));
    let there = signing::mine_with(&paths, &you(), Some(&Flipped)).unwrap();
    assert_eq!(there.to_bytes(), key.to_bytes());
}

#[test]
fn placing_a_key_where_one_is_sealed_already_returns_the_one_there() {
    let (_room, paths) = room();
    let at = signing::sealed_at(&paths, &me()).unwrap();
    assert_eq!(placed(&paths, &Flipped, &at, &[1u8; 32]), Some([1u8; 32]));
    assert_eq!(placed(&paths, &Flipped, &at, &[2u8; 32]), Some([1u8; 32]));
    assert!(matches!(opened(&Flipped, &at), Kept::Good(one) if one == [1u8; 32]));
}
