use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use tisty_share_proto::identity::{Root, ShareKey};

use crate::archive::LIMITS;
use crate::manifest::{self, Manifest};
use crate::package::{LISTING, Package, REVIEW};
use crate::permission::Class;
use crate::trust::{Level, Provenance, Roots, listed, reviewed};
use crate::{Admission, RESERVED_IDS, Refusal, admit, api, guide};

const IDS: [&str; 2] = ["agentes", "cerebro"];
const GUIDES: [&str; 3] = ["guide.md", "guide.en.md", "guide.fr.md"];
const CARRIED: [&str; 9] = [
    "manifest.json",
    "guide.md",
    "guide.en.md",
    "guide.fr.md",
    "LICENSE",
    "README.md",
    "locales/es.json",
    "locales/en.json",
    "locales/fr.json",
];

enum Seal {
    None,
    Listing,
    Review(Level),
}

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

fn share() -> ShareKey {
    ShareKey::from_bytes(&[2; 32])
}

fn file(id: &str, name: &str) -> Vec<u8> {
    let path = format!("{}/../../plugins/{id}/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|why| panic!("{path}: {why}"))
}

fn plugin_dir(id: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../plugins/{id}"))
}

fn walk(root: &Path, at: &Path, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(at).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(root, &path, into);
            continue;
        }
        let name = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        into.insert(name, std::fs::read(&path).unwrap());
    }
}

// A plugin with code ships what its build leaves in package/; one without ships its six files.
fn contents(id: &str) -> BTreeMap<String, Vec<u8>> {
    let built = plugin_dir(id).join("package");
    if built.is_dir() {
        let mut all = BTreeMap::new();
        walk(&built, &built, &mut all);
        return all;
    }
    CARRIED
        .iter()
        .map(|name| ((*name).to_owned(), file(id, name)))
        .collect()
}

fn manifest_of(id: &str) -> Manifest {
    manifest::read(&file(id, "manifest.json")).unwrap()
}

fn package(id: &str, seal: Seal) -> Package {
    let bare = Package::from_contents(contents(id)).unwrap();
    let manifest = manifest_of(id);
    let at = Timestamp::from_second(1_000).unwrap();
    let mut all = contents(id);
    match seal {
        Seal::None => {}
        Seal::Listing => {
            let certificate = root(5).certify(&share().public(), at);
            let seal = listed(&share(), &certificate, &manifest, &bare).unwrap();
            all.insert(LISTING.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
        Seal::Review(level) => {
            let certificate = root(1).certify(&share().public(), at);
            let seal = reviewed(&share(), &certificate, level, &manifest, &bare).unwrap();
            all.insert(REVIEW.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
    }
    Package::from_contents(all).unwrap()
}

fn admitted(id: &str, seal: Seal) -> Result<Admission, Refusal> {
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());
    admit(
        &package(id, seal),
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
    )
}

fn class_of(id: &str, permission: &str) -> Class {
    manifest_of(id)
        .permissions
        .iter()
        .find(|one| one.rule.id == permission)
        .unwrap()
        .rule
        .class
}

#[test]
fn each_official_manifest_reads_under_its_own_reserved_id() {
    for id in IDS {
        let manifest = manifest_of(id);

        assert_eq!(manifest.id, id);
        assert!(RESERVED_IDS.contains(&id));
    }
}

#[test]
fn each_official_manifest_asks_for_an_api_tisty_serves() {
    for id in IDS {
        let manifest = manifest_of(id);

        assert!(api::served(&manifest.api.to_string()).is_ok(), "{id}");
    }
}

#[test]
fn each_official_manifest_asks_for_the_guide_permission() {
    for id in IDS {
        let asked = manifest_of(id)
            .permissions
            .iter()
            .any(|one| one.rule.id == guide::PERMISSION && one.required);

        assert!(asked, "{id}");
    }
}

#[test]
fn each_official_plugin_carries_a_base_guide_and_every_guide_reads_within_the_limit() {
    for id in IDS {
        assert!(
            std::path::Path::new(&format!(
                "{}/../../plugins/{id}/guide.md",
                env!("CARGO_MANIFEST_DIR")
            ))
            .exists(),
            "{id}"
        );
        for name in GUIDES {
            let bytes = file(id, name);
            let text = guide::read(name, &bytes).unwrap_or_else(|why| panic!("{id}/{name}: {why}"));

            assert!(text.chars().count() <= guide::LONGEST_GUIDE, "{id}/{name}");
            assert!(!text.trim().is_empty(), "{id}/{name}");
        }
    }
}

#[test]
fn each_official_folder_builds_into_a_package_that_keeps_its_guides() {
    for id in IDS {
        let package = Package::from_contents(contents(id)).unwrap();

        assert_eq!(package.guides().len(), GUIDES.len(), "{id}");
        assert!(
            CARRIED
                .iter()
                .all(|name| package.files().contains_key(*name))
        );
    }
}

#[test]
fn cerebro_is_admitted_with_a_review_and_offered_every_permission() {
    let admission = admitted("cerebro", Seal::Review(Level::Reviewed)).unwrap();

    assert_eq!(admission.provenance(), Provenance::Reviewed);
    assert_eq!(
        admission.offered().len(),
        manifest_of("cerebro").permissions.len()
    );
    assert!(admission.withheld().is_empty());
    assert!(admission.is_official());
}

#[test]
fn cerebro_is_also_admitted_with_the_review_that_may_change_tisty() {
    let admission = admitted("cerebro", Seal::Review(Level::ReviewedToChangeTisty)).unwrap();

    assert!(admission.is_official());
    assert!(admission.withheld().is_empty());
}

#[test]
fn agentes_with_a_plain_review_is_over_the_ceiling_on_protecting_documents() {
    assert_eq!(
        admitted("agentes", Seal::Review(Level::Reviewed)).unwrap_err(),
        Refusal::OverCeiling {
            id: "docs.protect".to_owned(),
            class: Class::Critical,
            provenance: Provenance::Reviewed,
        }
    );
}

#[test]
fn agentes_with_the_review_that_may_change_tisty_is_admitted_with_every_required_permission() {
    let admission = admitted("agentes", Seal::Review(Level::ReviewedToChangeTisty)).unwrap();
    let wanted = manifest_of("agentes");

    assert_eq!(admission.provenance(), Provenance::ReviewedToChangeTisty);
    assert!(admission.is_official());
    assert_eq!(admission.offered().len(), wanted.permissions.len());
    assert_eq!(
        admission.required().count(),
        wanted.permissions.iter().filter(|one| one.required).count()
    );
}

#[test]
fn a_loose_or_listed_copy_of_an_official_id_is_refused() {
    for id in IDS {
        for seal in [Seal::None, Seal::Listing] {
            assert_eq!(
                admitted(id, seal).unwrap_err(),
                Refusal::ReservedId(id.to_owned()),
                "{id}"
            );
        }
    }
}

#[test]
fn cerebro_asks_for_nothing_critical_and_nothing_that_changes_tisty() {
    for one in &manifest_of("cerebro").permissions {
        assert!(one.rule.class < Class::Critical, "{}", one.rule.id);
        assert!(!one.rule.changes_tisty, "{}", one.rule.id);
    }
}

#[test]
fn agentes_linked_access_process_running_and_guarding_the_mcp_are_critical() {
    for permission in [
        "linked.read",
        "linked.write",
        "linked.resolve",
        "processes.run",
        "mcp.guard",
    ] {
        assert_eq!(
            class_of("agentes", permission),
            Class::Critical,
            "{permission}"
        );
    }
}

#[test]
fn agentes_is_the_only_official_asking_to_change_tisty() {
    let changes = |id: &str| {
        manifest_of(id)
            .permissions
            .iter()
            .any(|one| one.rule.changes_tisty)
    };

    assert!(changes("agentes"));
    assert!(!changes("cerebro"));
}

#[test]
fn a_built_package_carries_the_same_files_its_plugin_keeps() {
    for id in IDS {
        let built = plugin_dir(id).join("package");
        if !built.is_dir() {
            continue;
        }
        for name in CARRIED {
            let shipped = std::fs::read(built.join(name)).unwrap();
            assert_eq!(
                shipped,
                file(id, name),
                "{id}/package/{name} is stale: run its build"
            );
        }
    }
}

#[test]
fn a_built_package_holds_no_seal_and_fits_the_archive_limits() {
    for id in IDS {
        let all = contents(id);
        assert!(
            !all.contains_key(REVIEW) && !all.contains_key(LISTING),
            "{id}"
        );
        let total: u64 = all.values().map(|bytes| bytes.len() as u64).sum();
        assert!(all.len() <= LIMITS.files, "{id}");
        assert!(total <= LIMITS.total_bytes, "{id}: {total}");
        for (name, bytes) in &all {
            assert!(bytes.len() as u64 <= LIMITS.file_bytes, "{id}/{name}");
        }
        assert!(Package::from_contents(all).is_ok(), "{id}");
    }
}

#[test]
fn each_view_an_official_contributes_is_a_file_its_package_holds() {
    for id in IDS {
        let all = contents(id);
        for view in &manifest_of(id).contributes.views {
            assert!(all.contains_key(&view.entry), "{id}: {}", view.entry);
        }
    }
}

#[test]
fn each_official_names_itself_and_titles_all_it_adds_in_every_language_tisty_speaks() {
    for id in IDS {
        let manifest = manifest_of(id);
        let admission = admitted(id, Seal::Review(Level::ReviewedToChangeTisty)).unwrap();
        for tongue in crate::guide::TONGUES {
            let said = admission
                .locales()
                .get(*tongue)
                .unwrap_or_else(|| panic!("{id} has no locales/{tongue}.json"));
            assert!(said.name.is_some(), "{id}/{tongue}: name");
            assert_eq!(
                said.description.is_some(),
                manifest.description.is_some(),
                "{id}/{tongue}: description"
            );
            let adds = &manifest.contributes;
            for (kind, ids, titled) in [
                (
                    "views",
                    adds.views
                        .iter()
                        .map(|one| one.id.as_str())
                        .collect::<Vec<_>>(),
                    &said.views,
                ),
                (
                    "commands",
                    adds.commands.iter().map(|one| one.id.as_str()).collect(),
                    &said.commands,
                ),
                (
                    "bars",
                    adds.bars.iter().map(|one| one.id.as_str()).collect(),
                    &said.bars,
                ),
            ] {
                for one in ids {
                    assert!(titled.contains_key(one), "{id}/{tongue}: {kind}.{one}");
                }
            }
        }
    }
}

#[test]
fn the_english_words_of_each_official_are_its_manifest_s_own() {
    for id in IDS {
        let manifest = manifest_of(id);
        let admission = admitted(id, Seal::Review(Level::ReviewedToChangeTisty)).unwrap();
        let en = &admission.locales()[crate::locale::FALLBACK];
        assert_eq!(en.name.as_deref(), Some(manifest.name.as_str()), "{id}");
        assert_eq!(en.description, manifest.description, "{id}");
        for view in &manifest.contributes.views {
            assert_eq!(en.views.get(&view.id), Some(&view.title), "{id}");
        }
    }
}
