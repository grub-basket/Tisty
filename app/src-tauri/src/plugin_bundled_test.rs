use std::path::PathBuf;

use tisty_plugin::bundled::TEST_ROOT;
use tisty_plugin::record::Grant;

use super::*;
use crate::plugin_open::listed;

fn carried() -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let room = tempfile::tempdir().unwrap().keep();
    let into = room.join("cerebro");
    let mut contents = BTreeMap::new();
    read(&repo.join("plugins/cerebro/package"), "", &mut contents).unwrap();
    contents.insert(
        "review.json".to_owned(),
        std::fs::read(repo.join("plugins/cerebro/review.json")).unwrap(),
    );
    for (name, bytes) in &contents {
        let file = into.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }
    room
}

fn makers() -> Vec<&'static str> {
    bundled::makers(MAKER_ROOT)
}

#[test]
fn the_carried_copy_installs_once_and_opens_from_the_cache() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());

    let first = settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();
    let again = settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();

    assert!(matches!(first, Settled::Installed(_)), "{first:?}");
    assert_eq!(again, Settled::Current);
    let opened = listed(cache.path());
    assert_eq!(opened.len(), 1);
    assert_eq!(opened[0].1.id, "cerebro");
    assert_eq!(opened[0].1.contributes.views[0].entry, "index.html");
    assert!(!opened[0].1.granted.contains(&"docs.locked".to_owned()));
}

#[test]
fn a_removed_copy_is_not_brought_back() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    std::fs::create_dir_all(cache.path().join(REMOVED)).unwrap();
    std::fs::write(cache.path().join(REMOVED).join("cerebro"), b"").unwrap();

    let settled = settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();

    assert_eq!(settled, Settled::Declined);
    assert!(listed(cache.path()).is_empty());
    assert!(!cache.path().join(PACKAGES).join("cerebro").exists());
}

#[test]
fn a_copy_only_the_test_root_signed_is_refused_where_only_the_maker_is_accepted() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());

    let settled = settle_one(&carried, cache.path(), "cerebro", &[MAKER_ROOT]).unwrap();

    assert!(matches!(settled, Settled::Refused(_)), "{settled:?}");
    assert!(listed(cache.path()).is_empty());
    assert_ne!(MAKER_ROOT, TEST_ROOT);
}

#[test]
fn a_tampered_cache_copy_is_replaced_by_the_carried_one_on_the_next_start() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let Settled::Installed(mut record) =
        settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap()
    else {
        panic!("not installed");
    };
    record.version = "0.1.0".to_owned();
    record.print = "old".to_owned();
    record.granted.push(Grant {
        id: "docs.locked".to_owned(),
        required: false,
        reach: tisty_plugin::manifest::Reach::Everything,
        within: None,
    });
    std::fs::write(
        cache.path().join(RECORDS).join("cerebro.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
    std::fs::write(cache.path().join(PACKAGES).join("cerebro/view.js"), b"x").unwrap();

    let settled = settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();

    let Settled::Updated(record) = settled else {
        panic!("{settled:?}");
    };
    assert!(record.granted.iter().any(|one| one.id == "docs.locked"));
    assert_eq!(listed(cache.path()).len(), 1);
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join(".cerebro.incoming")
            .exists()
    );
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join(".cerebro.outgoing")
            .exists()
    );
}

#[test]
fn nothing_carried_leaves_the_cache_as_it_was() {
    let (carried, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());

    assert!(settle_one(carried.path(), cache.path(), "cerebro", &makers()).is_err());
    assert!(!cache.path().join(PACKAGES).exists());
}

#[test]
fn the_installer_carries_the_package_and_its_review_where_the_app_reads_them() {
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let resources = &conf["bundle"]["resources"];

    for id in OFFICIALS {
        assert_eq!(
            resources[format!("../../plugins/{id}/package")],
            format!("{CARRIED}/{id}")
        );
        assert_eq!(
            resources[format!("../../plugins/{id}/review.json")],
            format!("{CARRIED}/{id}/review.json")
        );
    }
    assert_eq!(resources["resources/guide"], "resources/guide");
}

#[test]
fn an_unreadable_record_is_taken_for_no_record_and_the_copy_installs_again() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    std::fs::create_dir_all(cache.path().join(RECORDS)).unwrap();
    std::fs::write(
        cache.path().join(RECORDS).join("cerebro.json"),
        b"{not json",
    )
    .unwrap();

    let settled = settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();

    assert!(matches!(settled, Settled::Installed(_)), "{settled:?}");
    assert_eq!(listed(cache.path()).len(), 1);
}

#[test]
fn the_leftovers_of_an_interrupted_install_do_not_get_in_the_way() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let stale = cache.path().join(PACKAGES).join(".cerebro.incoming");
    std::fs::create_dir_all(&stale).unwrap();
    std::fs::write(stale.join("junk.js"), b"x").unwrap();

    let settled = settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();

    assert!(matches!(settled, Settled::Installed(_)), "{settled:?}");
    assert!(!stale.exists());
    assert!(!cache.path().join(PACKAGES).join("cerebro/junk.js").exists());
}

#[test]
fn another_plugin_removed_does_not_keep_the_official_from_installing() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    std::fs::create_dir_all(cache.path().join(REMOVED)).unwrap();
    std::fs::write(cache.path().join(REMOVED).join("other"), b"").unwrap();

    let settled = settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();

    assert!(matches!(settled, Settled::Installed(_)), "{settled:?}");
}

#[test]
fn a_damaged_cache_copy_is_laid_down_again_and_keeps_its_grants() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let Settled::Installed(mut record) =
        settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap()
    else {
        panic!("not installed");
    };
    record.granted.push(Grant {
        id: "docs.locked".to_owned(),
        required: false,
        reach: tisty_plugin::manifest::Reach::Everything,
        within: None,
    });
    std::fs::write(
        cache.path().join(RECORDS).join("cerebro.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
    std::fs::write(cache.path().join(PACKAGES).join("cerebro/view.js"), b"x").unwrap();
    assert!(listed(cache.path()).is_empty());

    let settled = settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();

    assert_eq!(settled, Settled::Current);
    let opened = listed(cache.path());
    assert_eq!(opened.len(), 1);
    assert!(opened[0].1.granted.contains(&"docs.locked".to_owned()));
}

#[test]
fn two_starts_at_once_leave_one_whole_copy() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let resources = tempfile::tempdir().unwrap().keep();
    std::fs::create_dir_all(resources.join(CARRIED)).unwrap();
    std::fs::rename(
        carried.join("cerebro"),
        resources.join(CARRIED).join("cerebro"),
    )
    .unwrap();
    let both: Vec<_> = (0..2)
        .map(|_| {
            let (resources, cache) = (resources.clone(), cache.path().to_path_buf());
            std::thread::spawn(move || settle_officials(&resources, &cache))
        })
        .collect();
    for one in both {
        assert!(
            one.join()
                .unwrap()
                .iter()
                .all(|(_, outcome)| outcome.is_ok())
        );
    }

    assert_eq!(listed(cache.path()).len(), 1);
}

#[test]
fn the_carried_copy_opens_with_its_words_in_each_language_in_the_shape_the_window_reads() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    settle_one(&carried, cache.path(), "cerebro", &makers()).unwrap();

    let opened = listed(cache.path());
    let said = serde_json::to_value(&opened[0].1).unwrap();

    assert_eq!(said["locales"]["es"]["name"], "Visor del cerebro");
    assert_eq!(said["locales"]["es"]["views"]["brain"], "Cerebro");
    assert_eq!(said["locales"]["en"]["name"], said["name"]);
    assert!(said["locales"]["fr"]["commands"].is_null());
}
