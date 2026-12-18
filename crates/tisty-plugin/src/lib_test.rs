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

fn guided(id: &str, permissions: &str, extra: &[(&str, &[u8])], seal: Seal) -> Package {
    let mut all = contents(id, permissions);
    for (path, bytes) in extra {
        all.insert((*path).to_owned(), bytes.to_vec());
    }
    let bare = Package::from_contents(all.clone()).unwrap();
    let manifest = manifest::read(bare.manifest()).unwrap();
    let at = Timestamp::from_second(1_000).unwrap();
    match seal {
        Seal::Listing => {
            let certificate = root(5).certify(&share().public(), at);
            let sealed = listed(&share(), &certificate, &manifest, &bare).unwrap();
            all.insert(LISTING.to_owned(), serde_json::to_vec(&sealed).unwrap());
        }
        Seal::Review(level) => {
            let certificate = root(1).certify(&share().public(), at);
            let sealed = reviewed(&share(), &certificate, level, &manifest, &bare).unwrap();
            all.insert(REVIEW.to_owned(), serde_json::to_vec(&sealed).unwrap());
        }
        _ => {}
    }
    Package::from_contents(all).unwrap()
}

fn admitted_guided(
    id: &str,
    permissions: &[String],
    extra: &[(&str, &[u8])],
    seal: Seal,
) -> Result<Admission, Refusal> {
    let package = guided(id, &permissions.join(","), extra, seal);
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

fn bad_guide(file: &str, why: &'static str) -> Refusal {
    Refusal::BadGuide {
        file: file.to_owned(),
        why,
    }
}

#[test]
fn asking_for_a_guide_without_a_guide_md_is_refused() {
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", false)],
            &[],
            Seal::Listing
        )
        .map(|one| one.provenance()),
        Err(Refusal::GuideMissing)
    );
}

#[test]
fn a_guide_md_without_asking_for_mcp_guide_is_refused() {
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[],
            &[("guide.md", b"# Hi".as_slice())],
            Seal::Listing
        )
        .map(|one| one.provenance()),
        Err(Refusal::GuideUnasked)
    );
}

#[test]
fn only_a_tongue_guide_with_mcp_guide_is_missing_the_base_guide() {
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", false)],
            &[("guide.es.md", b"# Hola".as_slice())],
            Seal::Listing
        )
        .map(|one| one.provenance()),
        Err(Refusal::GuideMissing)
    );
}

#[test]
fn a_guide_with_a_hidden_character_is_refused() {
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", false)],
            &[("guide.md", "a\u{202e}b".as_bytes())],
            Seal::Listing
        )
        .map(|one| one.provenance()),
        Err(bad_guide("guide.md", "control or hidden characters"))
    );
}

#[test]
fn a_good_guide_is_kept_with_its_print_and_so_is_a_tongue_one() {
    let admission = admitted_guided(
        "kanban-board",
        &[one("mcp.guide", false)],
        &[
            ("guide.md", b"# Hi".as_slice()),
            ("guide.es.md", b"# Hola".as_slice()),
        ],
        Seal::Listing,
    )
    .unwrap();

    let mut want = BTreeMap::new();
    want.insert("guide.md".to_owned(), crate::package::sha256(b"# Hi"));
    want.insert("guide.es.md".to_owned(), crate::package::sha256(b"# Hola"));
    assert_eq!(admission.guides(), &want);
}

#[test]
fn a_plugin_without_a_guide_holds_none() {
    assert!(admitted(&[], Seal::None).unwrap().guides().is_empty());
}

#[test]
fn mcp_guide_is_risky_so_a_loose_plugin_may_not_require_it_and_a_listed_one_may() {
    let extra = [("guide.md", b"# Hi".as_slice())];
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", true)],
            &extra,
            Seal::None
        )
        .map(|one| one.provenance()),
        Err(over("mcp.guide", Class::Risky, Provenance::Loose))
    );
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", true)],
            &extra,
            Seal::Listing
        )
        .map(|one| one.provenance()),
        Ok(Provenance::Listed)
    );
}

#[test]
fn a_package_built_from_parts_cannot_carry_a_guide() {
    let manifest = manifest_bytes("kanban-board", &one("mcp.guide", false));
    let mut files = BTreeMap::new();
    files.insert(
        "manifest.json".to_owned(),
        crate::package::sha256(&manifest),
    );
    files.insert("guide.md".to_owned(), crate::package::sha256(b"# Hi"));
    let package = Package::from_parts(files, manifest, None, None).unwrap();
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());

    assert_eq!(
        admit(
            &package,
            Roots {
                maker: &maker,
                directory: &directory,
            },
            &[],
        )
        .map(|one| one.provenance()),
        Err(bad_guide("guide.md", "not read with the package"))
    );
}

const OPENING: &str = r#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0",
    "permissions":[{"id":"ui.commands","required":true},{"id":"ui.views","required":true}],
    "contributes":{"commands":[{"id":"go","title":"Go"}],
    "views":[{"id":"board","title":"Board","icon":"kanban","entry":"ui/board.html"}]}}"#;

fn admitted_opening(pages: &[&str]) -> Result<Admission, Refusal> {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), OPENING.as_bytes().to_vec());
    for page in pages {
        all.insert((*page).to_owned(), b"<html></html>".to_vec());
    }
    let package = Package::from_contents(all).unwrap();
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

#[test]
fn an_entry_the_manifest_opens_and_the_package_lacks_is_refused() {
    assert_eq!(
        admitted_opening(&["ui/board.html"]).map(|one| one.provenance()),
        Err(Refusal::EntryMissing("index.html".to_owned()))
    );
    assert_eq!(
        admitted_opening(&["index.html"]).map(|one| one.provenance()),
        Err(Refusal::EntryMissing("ui/board.html".to_owned()))
    );
    assert_eq!(
        admitted_opening(&[]).map(|one| one.provenance()),
        Err(Refusal::EntryMissing("index.html".to_owned()))
    );
}

#[test]
fn a_package_with_every_entry_the_manifest_opens_is_admitted() {
    let admission = admitted_opening(&["index.html", "ui/board.html"]).unwrap();

    assert_eq!(admission.provenance(), Provenance::Loose);
    assert_eq!(ids(admission.offered.iter()), ["ui.commands", "ui.views"]);
}
