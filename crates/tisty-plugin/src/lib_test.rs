use std::collections::BTreeMap;

use jiff::Timestamp;
use tisty_share_proto::identity::{Root, ShareKey};

use super::*;
use crate::package::{LISTING, REVIEW};
use crate::trust::{Level, listed, reviewed};

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

fn share() -> ShareKey {
    ShareKey::from_bytes(&[2; 32])
}

fn manifest_bytes(id: &str, permissions: &str) -> Vec<u8> {
    format!(
        r#"{{"id":"{id}","name":"Kanban","version":"1.0.0","api":"1.0.0","permissions":[{permissions}]}}"#
    )
    .into_bytes()
}

fn one(id: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","required":{required}}}"#)
}

fn contents(id: &str, permissions: &str) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest_bytes(id, permissions));
    all.insert("app.js".to_owned(), b"x".to_vec());
    all
}

#[derive(Clone, Copy)]
enum Seal {
    None,
    Listing,
    Review(Level),
    Both(Level),
}

fn package(permissions: &str, seal: Seal) -> Package {
    package_as("kanban-board", permissions, seal)
}

fn package_as(id: &str, permissions: &str, seal: Seal) -> Package {
    let bare = Package::from_contents(contents(id, permissions)).unwrap();
    let manifest = manifest::read(bare.manifest()).unwrap();
    let mut all = contents(id, permissions);
    let at = Timestamp::from_second(1_000).unwrap();
    let listing = || {
        let certificate = root(5).certify(&share().public(), at);
        listed(&share(), &certificate, &manifest, &bare).unwrap()
    };
    let review = |level| {
        let certificate = root(1).certify(&share().public(), at);
        reviewed(&share(), &certificate, level, &manifest, &bare).unwrap()
    };
    match seal {
        Seal::None => {}
        Seal::Listing => {
            all.insert(LISTING.to_owned(), serde_json::to_vec(&listing()).unwrap());
        }
        Seal::Review(level) => {
            all.insert(
                REVIEW.to_owned(),
                serde_json::to_vec(&review(level)).unwrap(),
            );
        }
        Seal::Both(level) => {
            all.insert(LISTING.to_owned(), serde_json::to_vec(&listing()).unwrap());
            all.insert(
                REVIEW.to_owned(),
                serde_json::to_vec(&review(level)).unwrap(),
            );
        }
    }
    Package::from_contents(all).unwrap()
}

fn admitted(permissions: &[String], seal: Seal) -> Result<Admission, Refusal> {
    admitted_as("kanban-board", permissions, seal)
}

fn admitted_as(id: &str, permissions: &[String], seal: Seal) -> Result<Admission, Refusal> {
    let package = package_as(id, &permissions.join(","), seal);
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());
    admit(
        &package,
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
    )
}

fn ids<'a>(permissions: impl Iterator<Item = &'a Permission>) -> Vec<&'static str> {
    permissions.map(|one| one.rule.id).collect()
}

fn over(id: &str, class: Class, provenance: Provenance) -> Refusal {
    Refusal::OverCeiling {
        id: id.to_owned(),
        class,
        provenance,
    }
}

#[test]
fn a_loose_plugin_with_medium_permissions_is_offered_all_of_them() {
    let admission = admitted(
        &[one("tasks.write", true), one("sync.status", false)],
        Seal::None,
    )
    .unwrap();

    assert_eq!(admission.provenance(), Provenance::Loose);
    assert_eq!(ids(admission.required()), ["tasks.write"]);
    assert_eq!(ids(admission.optional()), ["sync.status"]);
    assert!(admission.withheld().is_empty());
    assert_eq!(admission.manifest().id, "kanban-board");
}

#[test]
fn a_loose_plugin_requiring_a_risky_permission_is_over_the_ceiling() {
    assert_eq!(
        admitted(&[one("sync.round", true)], Seal::None),
        Err(over("sync.round", Class::Risky, Provenance::Loose))
    );
}

#[test]
fn an_optional_risky_permission_is_withheld_and_the_plugin_installs() {
    let admission = admitted(
        &[one("store.own", true), one("sync.round", false)],
        Seal::None,
    )
    .unwrap();

    assert_eq!(ids(admission.withheld().iter()), ["sync.round"]);
    assert_eq!(ids(admission.required()), ["store.own"]);
    assert_eq!(ids(admission.optional()), Vec::<&str>::new());
}

#[test]
fn a_listed_plugin_may_require_risky_but_not_critical() {
    let admission = admitted(&[one("sync.round", true)], Seal::Listing).unwrap();

    assert_eq!(admission.provenance(), Provenance::Listed);
    assert_eq!(ids(admission.required()), ["sync.round"]);
    assert_eq!(
        admitted(&[one("sync.linked", true)], Seal::Listing),
        Err(over("sync.linked", Class::Critical, Provenance::Listed))
    );
}

#[test]
fn a_listed_plugin_has_an_optional_critical_permission_withheld() {
    let admission = admitted(&[one("sync.linked", false)], Seal::Listing).unwrap();

    assert_eq!(ids(admission.withheld().iter()), ["sync.linked"]);
}

#[test]
fn a_reviewed_plugin_may_require_critical_but_not_to_change_tisty() {
    let admission = admitted(&[one("sync.linked", true)], Seal::Review(Level::Reviewed)).unwrap();

    assert_eq!(admission.provenance(), Provenance::Reviewed);
    assert_eq!(
        admitted(
            &[one("settings.tisty", true)],
            Seal::Review(Level::Reviewed)
        ),
        Err(over(
            "settings.tisty",
            Class::Critical,
            Provenance::Reviewed
        ))
    );
}

#[test]
fn a_reviewed_plugin_has_an_optional_change_to_tisty_withheld() {
    let admission = admitted(&[one("docs.protect", false)], Seal::Review(Level::Reviewed)).unwrap();

    assert_eq!(ids(admission.withheld().iter()), ["docs.protect"]);
}

#[test]
fn a_review_to_change_tisty_allows_changing_tisty() {
    let admission = admitted(
        &[one("settings.tisty", true), one("docs.protect", true)],
        Seal::Review(Level::ReviewedToChangeTisty),
    )
    .unwrap();

    assert_eq!(admission.provenance(), Provenance::ReviewedToChangeTisty);
    assert_eq!(
        ids(admission.required()),
        ["settings.tisty", "docs.protect"]
    );
}

#[test]
fn a_listing_and_a_review_together_admit_by_the_reviews_provenance() {
    let admission = admitted(&[one("sync.linked", true)], Seal::Both(Level::Reviewed)).unwrap();

    assert_eq!(admission.provenance(), Provenance::Reviewed);
}

#[test]
fn a_seal_that_does_not_hold_refuses_the_plugin_instead_of_loosening_it() {
    let package = package(&one("store.own", true), Seal::Review(Level::Reviewed));
    let (maker, directory) = (root(9).person().shown(), root(5).person().shown());

    assert_eq!(
        admit(
            &package,
            Roots {
                maker: &maker,
                directory: &directory
            },
            &[]
        ),
        Err(Refusal::Seal {
            file: REVIEW,
            fault: SealFault::ForeignRoot
        })
    );
}

#[test]
fn a_revoked_key_refuses_the_plugin() {
    let package = package(&one("store.own", true), Seal::Review(Level::Reviewed));
    let revocation = root(1).revoke(&share().public(), Timestamp::from_second(2_000).unwrap());
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());

    assert_eq!(
        admit(
            &package,
            Roots {
                maker: &maker,
                directory: &directory
            },
            &[revocation]
        ),
        Err(Refusal::Seal {
            file: REVIEW,
            fault: SealFault::Revoked
        })
    );
}

#[test]
fn a_bad_manifest_is_refused_before_any_seal_is_read() {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), b"nope".to_vec());
    let package = Package::from_contents(all).unwrap();

    assert!(matches!(
        admit(
            &package,
            Roots {
                maker: "x",
                directory: "y"
            },
            &[]
        ),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn the_offered_permissions_keep_the_manifest_order() {
    let admission = admitted(
        &[
            one("tasks.write", true),
            one("store.own", false),
            one("docs.read", true),
            one("links.read", false),
            one("settings.own", true),
        ],
        Seal::None,
    )
    .unwrap();

    assert_eq!(
        ids(admission.required()),
        ["tasks.write", "docs.read", "settings.own"]
    );
    assert_eq!(ids(admission.optional()), ["store.own", "links.read"]);
}

#[test]
fn an_official_id_is_admitted_only_with_a_review() {
    for id in ["agentes", "cerebro", "tisty"] {
        for seal in [Seal::None, Seal::Listing] {
            assert_eq!(
                admitted_as(id, &[], seal).map(|one| one.provenance()),
                Err(Refusal::ReservedId(id.to_owned())),
                "{id}"
            );
        }
        assert_eq!(
            admitted_as(id, &[], Seal::Review(Level::Reviewed)).map(|one| one.provenance()),
            Ok(Provenance::Reviewed)
        );
    }
}
