use std::collections::BTreeMap;

use jiff::Timestamp;
use tisty_share_proto::identity::Root;

use super::*;
use crate::manifest;

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

fn share() -> ShareKey {
    ShareKey::from_bytes(&[2; 32])
}

fn certificate(root: &Root) -> Certificate {
    root.certify(&share().public(), Timestamp::from_second(1_000).unwrap())
}

fn manifest_bytes(version: &str) -> Vec<u8> {
    format!(
        r#"{{"id":"kanban-board","name":"Kanban","version":"{version}","api":"1.0.0","permissions":[]}}"#
    )
    .into_bytes()
}

fn contents(version: &str, app: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest_bytes(version));
    all.insert("app.js".to_owned(), app.to_vec());
    all
}

fn bare() -> (Manifest, Package) {
    let package = Package::from_contents(contents("1.0.0", b"x")).unwrap();
    (manifest::read(package.manifest()).unwrap(), package)
}

fn sealed(
    mut all: BTreeMap<String, Vec<u8>>,
    listing: Option<Vec<u8>>,
    review: Option<Vec<u8>>,
) -> Package {
    if let Some(bytes) = listing {
        all.insert(LISTING.to_owned(), bytes);
    }
    if let Some(bytes) = review {
        all.insert(REVIEW.to_owned(), bytes);
    }
    Package::from_contents(all).unwrap()
}

fn check_with(package: &Package, maker: &Root, directory: &Root) -> Result<Provenance, Refusal> {
    let manifest = manifest::read(package.manifest()).unwrap();
    let (maker, directory) = (maker.person().shown(), directory.person().shown());
    vouched(
        &manifest,
        package,
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
    )
}

fn review_of(level: Level, by: &Root) -> Vec<u8> {
    let (manifest, package) = bare();
    let review = reviewed(&share(), &certificate(by), level, &manifest, &package).unwrap();
    serde_json::to_vec(&review).unwrap()
}

fn listing_of(by: &Root) -> Vec<u8> {
    let (manifest, package) = bare();
    let listing = listed(&share(), &certificate(by), &manifest, &package).unwrap();
    serde_json::to_vec(&listing).unwrap()
}

fn fault(result: Result<Provenance, Refusal>) -> (&'static str, SealFault) {
    match result {
        Err(Refusal::Seal { file, fault }) => (file, fault),
        other => panic!("expected a seal fault, got {other:?}"),
    }
}

#[test]
fn a_package_without_seals_is_loose() {
    let (_, package) = bare();

    assert_eq!(
        check_with(&package, &root(1), &root(5)),
        Ok(Provenance::Loose)
    );
}

#[test]
fn a_listing_from_the_directory_root_is_listed() {
    let package = sealed(contents("1.0.0", b"x"), Some(listing_of(&root(5))), None);

    assert_eq!(
        check_with(&package, &root(1), &root(5)),
        Ok(Provenance::Listed)
    );
}

#[test]
fn a_review_from_the_maker_root_gives_its_level() {
    for (level, expected) in [
        (Level::Reviewed, Provenance::Reviewed),
        (
            Level::ReviewedToChangeTisty,
            Provenance::ReviewedToChangeTisty,
        ),
    ] {
        let package = sealed(
            contents("1.0.0", b"x"),
            None,
            Some(review_of(level, &root(1))),
        );

        assert_eq!(check_with(&package, &root(1), &root(5)), Ok(expected));
    }
}

#[test]
fn a_listing_and_a_review_together_give_the_reviews_provenance() {
    let package = sealed(
        contents("1.0.0", b"x"),
        Some(listing_of(&root(5))),
        Some(review_of(Level::Reviewed, &root(1))),
    );

    assert_eq!(
        check_with(&package, &root(1), &root(5)),
        Ok(Provenance::Reviewed)
    );
}

#[test]
fn a_review_whose_level_was_edited_is_broken() {
    let mut review: serde_json::Value =
        serde_json::from_slice(&review_of(Level::Reviewed, &root(1))).unwrap();
    review["level"] = "reviewed-to-change-tisty".into();
    let package = sealed(
        contents("1.0.0", b"x"),
        None,
        Some(serde_json::to_vec(&review).unwrap()),
    );

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (REVIEW, SealFault::Broken)
    );
}

#[test]
fn a_file_changed_after_signing_breaks_the_seal() {
    let package = sealed(
        contents("1.0.0", b"changed"),
        None,
        Some(review_of(Level::Reviewed, &root(1))),
    );

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (REVIEW, SealFault::Broken)
    );
}

#[test]
fn a_version_changed_and_rehashed_breaks_the_seal() {
    let package = sealed(contents("1.0.1", b"x"), Some(listing_of(&root(5))), None);

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (LISTING, SealFault::Broken)
    );
}

#[test]
fn a_manifest_with_another_id_breaks_the_seal() {
    let mut all = contents("1.0.0", b"x");
    all.insert(
        "manifest.json".to_owned(),
        String::from_utf8(manifest_bytes("1.0.0"))
            .unwrap()
            .replace("kanban-board", "other-board")
            .into_bytes(),
    );
    let package = sealed(all, None, Some(review_of(Level::Reviewed, &root(1))));

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (REVIEW, SealFault::Broken)
    );
}

#[test]
fn a_review_signed_by_another_root_is_foreign() {
    let package = sealed(
        contents("1.0.0", b"x"),
        None,
        Some(review_of(Level::Reviewed, &root(9))),
    );

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (REVIEW, SealFault::ForeignRoot)
    );
}

#[test]
fn a_seal_checked_against_the_real_maker_root_is_foreign() {
    let package = sealed(
        contents("1.0.0", b"x"),
        None,
        Some(review_of(Level::Reviewed, &root(1))),
    );
    let manifest = manifest::read(package.manifest()).unwrap();
    let directory = root(5).person().shown();
    let roots = Roots {
        maker: tisty_core::guide_seal::MAKER_ROOT,
        directory: &directory,
    };

    assert_eq!(
        fault(vouched(&manifest, &package, roots, &[])),
        (REVIEW, SealFault::ForeignRoot)
    );
}

#[test]
fn the_real_maker_root_reads_as_a_person() {
    assert!(Person::read(tisty_core::guide_seal::MAKER_ROOT).is_some());
}

#[test]
fn a_listing_signed_by_the_maker_root_is_foreign_to_the_directory() {
    let package = sealed(contents("1.0.0", b"x"), Some(listing_of(&root(1))), None);

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (LISTING, SealFault::ForeignRoot)
    );
}

#[test]
fn a_review_signed_by_the_directory_root_is_foreign_to_the_maker() {
    let package = sealed(
        contents("1.0.0", b"x"),
        None,
        Some(review_of(Level::Reviewed, &root(5))),
    );

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (REVIEW, SealFault::ForeignRoot)
    );
}

#[test]
fn a_review_signature_cannot_pass_as_a_listing() {
    let review: Review = serde_json::from_slice(&review_of(Level::Reviewed, &root(5))).unwrap();
    let listing = serde_json::to_vec(&Listing {
        signed: review.signed,
    })
    .unwrap();
    let package = sealed(contents("1.0.0", b"x"), Some(listing), None);

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (LISTING, SealFault::Broken)
    );
}

#[test]
fn garbage_in_a_seal_file_is_unreadable() {
    let package = sealed(contents("1.0.0", b"x"), None, Some(b"not json".to_vec()));
    let listing = sealed(contents("1.0.0", b"x"), Some(b"{}".to_vec()), None);

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (REVIEW, SealFault::Unreadable)
    );
    assert_eq!(
        fault(check_with(&listing, &root(1), &root(5))),
        (LISTING, SealFault::Unreadable)
    );
}

#[test]
fn a_signature_that_is_not_encoded_is_unreadable() {
    let mut review: serde_json::Value =
        serde_json::from_slice(&review_of(Level::Reviewed, &root(1))).unwrap();
    review["signed"]["sig"] = "!!".into();
    let package = sealed(
        contents("1.0.0", b"x"),
        None,
        Some(serde_json::to_vec(&review).unwrap()),
    );

    assert_eq!(
        fault(check_with(&package, &root(1), &root(5))),
        (REVIEW, SealFault::Unreadable)
    );
}

#[test]
fn a_signature_of_the_right_shape_with_other_bytes_is_broken() {
    let mut review: Review = serde_json::from_slice(&review_of(Level::Reviewed, &root(1))).unwrap();
    let other = signed_over(b"something else");
    review.signed.sig = other.sig;
    let package = sealed(
        contents("1.0.0", b"x"),
        None,
        Some(serde_json::to_vec(&review).unwrap()),
    );

    assert_eq!(
        fault(check_with(&package, &root(1), &root(1))),
        (REVIEW, SealFault::Broken)
    );
}

fn signed_over(said: &[u8]) -> Signed {
    share()
        .sign(&certificate(&root(1)), REVIEWED, said)
        .unwrap()
}

#[test]
fn a_revoked_share_key_of_the_same_root_is_revoked() {
    let package = sealed(
        contents("1.0.0", b"x"),
        None,
        Some(review_of(Level::Reviewed, &root(1))),
    );
    let manifest = manifest::read(package.manifest()).unwrap();
    let revocation = root(1).revoke(&share().public(), Timestamp::from_second(2_000).unwrap());
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());
    let roots = Roots {
        maker: &maker,
        directory: &directory,
    };

    assert_eq!(
        fault(vouched(&manifest, &package, roots, &[revocation])),
        (REVIEW, SealFault::Revoked)
    );
}

#[test]
fn a_revocation_by_another_root_does_not_touch_the_seal() {
    let package = sealed(
        contents("1.0.0", b"x"),
        None,
        Some(review_of(Level::Reviewed, &root(1))),
    );
    let manifest = manifest::read(package.manifest()).unwrap();
    let revocation = root(9).revoke(&share().public(), Timestamp::from_second(2_000).unwrap());
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());
    let roots = Roots {
        maker: &maker,
        directory: &directory,
    };

    assert_eq!(
        vouched(&manifest, &package, roots, &[revocation]),
        Ok(Provenance::Reviewed)
    );
}

#[test]
fn what_each_provenance_allows_follows_the_class_ceiling() {
    let rule = |id| crate::permission::rule_of(id).unwrap();

    assert!(Provenance::Loose.allows(rule("tasks.write")));
    assert!(!Provenance::Loose.allows(rule("network")));
    assert!(Provenance::Listed.allows(rule("network")));
    assert!(!Provenance::Listed.allows(rule("mcp.guard")));
    assert!(Provenance::Reviewed.allows(rule("mcp.guard")));
    assert!(!Provenance::Reviewed.allows(rule("docs.protect")));
    assert!(Provenance::ReviewedToChangeTisty.allows(rule("docs.protect")));
    assert!(Provenance::Loose < Provenance::Listed);
    assert!(Provenance::Reviewed < Provenance::ReviewedToChangeTisty);
}
