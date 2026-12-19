use std::collections::BTreeMap;

use jiff::Timestamp;
use tisty_share_proto::identity::{Root, ShareKey};

use super::*;
use crate::manifest;
use crate::package::REVIEW;
use crate::trust::{Level, Provenance, reviewed};

const TEST_SEED: [u8; 32] = [0x54; 32];

fn maker() -> String {
    Root::from_bytes(&[1; 32]).person().shown()
}

fn contents(version: &str, code: &str) -> BTreeMap<String, Vec<u8>> {
    let manifest = format!(
        r#"{{"id":"cerebro","name":"Brain","version":"{version}","api":"1.0.0","permissions":[{{"id":"links.read","required":true}},{{"id":"docs.locked","required":false}}]}}"#
    );
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest.into_bytes());
    all.insert("view.js".to_owned(), code.as_bytes().to_vec());
    all
}

fn sealed_by(seed: [u8; 32], version: &str, code: &str) -> Package {
    let bare = Package::from_contents(contents(version, code)).unwrap();
    let parsed = manifest::read(bare.manifest()).unwrap();
    let share = ShareKey::from_bytes(&[2; 32]);
    let at = Timestamp::from_second(1_000).unwrap();
    let certificate = Root::from_bytes(&seed).certify(&share.public(), at);
    let seal = reviewed(&share, &certificate, Level::Reviewed, &parsed, &bare).unwrap();
    let mut all = contents(version, code);
    all.insert(REVIEW.to_owned(), serde_json::to_vec(&seal).unwrap());
    Package::from_contents(all).unwrap()
}

fn sealed(version: &str, code: &str) -> Package {
    sealed_by([1; 32], version, code)
}

fn settled(package: &Package, current: Option<&Installed>, removed: bool) -> Settled {
    let maker = maker();
    settle_by(package, current, removed, &makers(&maker), &[])
}

fn installed(version: &str, code: &str) -> Installed {
    match settled(&sealed(version, code), None, false) {
        Settled::Installed(record) => record,
        other => panic!("{other:?}"),
    }
}

fn granted(record: &Installed) -> Vec<&str> {
    record.granted.iter().map(|one| one.id.as_str()).collect()
}

#[test]
fn the_test_root_is_the_one_its_public_seed_gives() {
    assert_eq!(Root::from_bytes(&TEST_SEED).person().shown(), TEST_ROOT);
}

#[test]
fn a_test_build_accepts_the_maker_first_and_then_the_test_root() {
    assert_eq!(makers("maker"), vec!["maker", TEST_ROOT]);
}

#[test]
fn no_release_profile_turns_debug_assertions_on_so_a_release_never_knows_the_test_root() {
    let workspace = include_str!("../../../Cargo.toml");
    let mut in_release = false;
    for line in workspace.lines().map(str::trim) {
        if line.starts_with('[') {
            in_release = line.starts_with("[profile.release");
        } else if in_release {
            assert!(!line.starts_with("debug-assertions"), "{line}");
        }
    }
}

#[test]
fn a_first_copy_installs_with_only_what_it_requires() {
    let record = installed("1.0.0", "a");

    assert_eq!(record.id, "cerebro");
    assert_eq!(record.provenance, Provenance::Reviewed);
    assert_eq!(granted(&record), vec!["links.read"]);
}

#[test]
fn a_copy_the_test_root_signed_installs_in_a_test_build() {
    let package = sealed_by(TEST_SEED, "1.0.0", "a");

    assert!(matches!(
        settled(&package, None, false),
        Settled::Installed(_)
    ));
}

#[test]
fn a_copy_a_foreign_root_signed_is_refused() {
    let package = sealed_by([9; 32], "1.0.0", "a");

    assert_eq!(
        settled(&package, None, false),
        Settled::Refused(Refusal::Seal {
            file: REVIEW,
            fault: SealFault::ForeignRoot,
        })
    );
}

#[test]
fn a_copy_without_a_review_is_refused_for_its_reserved_id() {
    let package = Package::from_contents(contents("1.0.0", "a")).unwrap();

    assert_eq!(
        settled(&package, None, false),
        Settled::Refused(Refusal::ReservedId("cerebro".to_owned()))
    );
}

#[test]
fn a_copy_the_person_removed_never_comes_back() {
    let was = installed("1.0.0", "a");

    assert_eq!(
        settled(&sealed("1.0.0", "a"), None, true),
        Settled::Declined
    );
    assert_eq!(
        settled(&sealed("2.0.0", "b"), Some(&was), true),
        Settled::Declined
    );
}

#[test]
fn the_same_copy_again_is_current() {
    let was = installed("1.0.0", "a");

    assert_eq!(
        settled(&sealed("1.0.0", "a"), Some(&was), false),
        Settled::Current
    );
}

#[test]
fn a_newer_copy_updates_and_keeps_what_was_granted() {
    let mut was = installed("1.0.0", "a");
    was.granted.push(crate::record::Grant {
        id: "docs.locked".to_owned(),
        required: false,
        reach: manifest::Reach::Everything,
        within: None,
    });

    let Settled::Updated(record) = settled(&sealed("1.1.0", "b"), Some(&was), false) else {
        panic!("not updated");
    };
    assert_eq!(record.version, "1.1.0");
    assert_eq!(granted(&record), vec!["links.read", "docs.locked"]);
}

#[test]
fn an_older_copy_leaves_the_newer_one_in_place() {
    let was = installed("2.0.0", "b");

    assert_eq!(
        settled(&sealed("1.0.0", "a"), Some(&was), false),
        Settled::Current
    );
}

#[test]
fn other_bytes_under_the_same_version_are_refused_not_kept_quiet() {
    let was = installed("1.0.0", "a");

    assert_eq!(
        settled(&sealed("1.0.0", "b"), Some(&was), false),
        Settled::Refused(Refusal::NotNewer("1.0.0".to_owned()))
    );
}

#[test]
fn a_newer_copy_that_requires_a_new_permission_pauses_instead_of_updating() {
    let was = installed("1.0.0", "a");
    let mut all = contents("1.1.0", "b");
    all.insert(
        "manifest.json".to_owned(),
        br#"{"id":"cerebro","name":"Brain","version":"1.1.0","api":"1.0.0","permissions":[{"id":"links.read","required":true},{"id":"docs.read","required":true}]}"#.to_vec(),
    );
    let bare = Package::from_contents(all.clone()).unwrap();
    let parsed = manifest::read(bare.manifest()).unwrap();
    let share = ShareKey::from_bytes(&[2; 32]);
    let certificate =
        Root::from_bytes(&[1; 32]).certify(&share.public(), Timestamp::from_second(1_000).unwrap());
    let seal = reviewed(&share, &certificate, Level::Reviewed, &parsed, &bare).unwrap();
    all.insert(REVIEW.to_owned(), serde_json::to_vec(&seal).unwrap());
    let package = Package::from_contents(all).unwrap();

    let Settled::Paused(paused) = settled(&package, Some(&was), false) else {
        panic!("not paused");
    };
    assert_eq!(paused.record.version, "1.1.0");
    assert!(paused.asks.iter().any(|one| one.id == "docs.read"));
}

#[test]
fn no_root_to_try_leaves_the_copy_refused_as_foreign() {
    assert_eq!(
        settle_by(&sealed("1.0.0", "a"), None, false, &[], &[]),
        Settled::Refused(Refusal::Seal {
            file: REVIEW,
            fault: SealFault::ForeignRoot,
        })
    );
}

#[test]
fn a_removed_copy_is_declined_even_when_a_foreign_root_signed_it() {
    assert_eq!(
        settled(&sealed_by([9; 32], "1.0.0", "a"), None, true),
        Settled::Declined
    );
}
