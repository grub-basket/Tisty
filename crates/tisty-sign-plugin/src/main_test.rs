use super::*;

#[test]
fn the_test_key_is_the_test_root_a_dev_build_accepts() {
    assert_eq!(
        Root::from_bytes(&TEST_ROOT_SEED).person().shown(),
        tisty_plugin::bundled::TEST_ROOT
    );
    assert!(certified_by(&tested().1, tisty_plugin::bundled::TEST_ROOT).is_some());
}

#[test]
fn the_test_key_signs_the_same_bytes_every_time() {
    let (key, certificate) = tested();
    let one = review_of("cerebro", &key, &certificate).unwrap();
    let other = review_of("cerebro", &key, &certificate).unwrap();

    assert_eq!(
        serde_json::to_vec(&one).unwrap(),
        serde_json::to_vec(&other).unwrap()
    );
}

#[test]
fn the_stored_review_admits_the_package_built_today() {
    let built = plugin_dir("cerebro").join("package");
    let mut contents = BTreeMap::new();
    gather(&built, &built, &mut contents).unwrap();
    let stored = std::fs::read(plugin_dir("cerebro").join(REVIEW)).unwrap();
    contents.insert(REVIEW.to_owned(), stored);
    let package = Package::from_contents(contents).unwrap();
    let makers = tisty_plugin::bundled::makers(MAKER_ROOT);

    let settled = tisty_plugin::bundled::settle_by(&package, None, false, &makers, &[]);

    assert!(
        matches!(settled, tisty_plugin::bundled::Settled::Installed(_)),
        "plugins/cerebro/review.json does not admit plugins/cerebro/package ({settled:?}): run cargo run -p tisty-sign-plugin -- cerebro --test"
    );
}

#[test]
fn no_plugin_named_is_said_and_nothing_is_written() {
    let none: Vec<String> = vec![];
    let only_a_flag = vec!["--test".to_owned()];

    assert!(signed(&none).unwrap_err().contains("name the plugin"));
    assert!(
        signed(&only_a_flag)
            .unwrap_err()
            .contains("name the plugin")
    );
}

#[test]
fn a_plugin_with_no_built_package_is_refused_before_the_review_is_touched() {
    let args = vec!["no-such-plugin".to_owned(), "--test".to_owned()];

    assert!(signed(&args).is_err());
    assert!(!plugin_dir("no-such-plugin").join(REVIEW).exists());
}

#[test]
fn gathering_a_folder_that_is_not_there_names_it() {
    let mut into = BTreeMap::new();
    let gone = plugin_dir("no-such-plugin");

    assert!(gather(&gone, &gone, &mut into).is_err());
    assert!(into.is_empty());
}
