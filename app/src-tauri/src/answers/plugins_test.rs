use super::*;
use tisty_core::State;
use tisty_core::model::{Folder, List};
use tisty_plugin::manifest;
use tisty_plugin::package::{LISTING, sha256};
use tisty_plugin::trust::{SealFault, listed};
use tisty_share_proto::identity::{Root, ShareKey};

const ID: &str = "kanban-board";

fn manifest_text(id: &str, permissions: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"Kanban","version":"1.0.0","api":"1.0.0","permissions":[{permissions}]}}"#
    )
}

fn perm(id: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","required":{required}}}"#)
}

fn write_package(folder: &Path, id: &str, permissions: &[String]) {
    std::fs::write(
        folder.join("manifest.json"),
        manifest_text(id, &permissions.join(",")),
    )
    .unwrap();
    std::fs::write(folder.join("app.js"), b"x").unwrap();
}

fn loose(permissions: &[String]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    write_package(folder.path(), ID, permissions);
    folder
}

fn said(looked: &Looked) -> serde_json::Value {
    serde_json::to_value(looked).unwrap()
}

fn judged_loose(permissions: &[String]) -> (tempfile::TempDir, Judged) {
    let folder = loose(permissions);
    let cache = tempfile::tempdir().unwrap();
    let (_, judged) = looked_at(folder.path(), true, cache.path());
    (folder, judged.unwrap())
}

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

fn judged_listed(permissions: &[String]) -> (tempfile::TempDir, Judged) {
    let folder = loose(permissions);
    let bare = Package::from_contents(read_folder(folder.path()).unwrap().unwrap()).unwrap();
    let parsed = manifest::read(bare.manifest()).unwrap();
    let key = ShareKey::from_bytes(&[2; 32]);
    let at = jiff::Timestamp::from_second(1_000).unwrap();
    let certificate = root(5).certify(&key.public(), at);
    let seal = listed(&key, &certificate, &parsed, &bare).unwrap();
    std::fs::write(
        folder.path().join(LISTING),
        serde_json::to_vec(&seal).unwrap(),
    )
    .unwrap();
    let package = Package::from_contents(read_folder(folder.path()).unwrap().unwrap()).unwrap();
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());
    let admission = admit(
        &package,
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
    )
    .unwrap();
    let judged = Judged {
        admission,
        package,
        folder: folder.path().to_path_buf(),
    };
    (folder, judged)
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn world() -> (State, String, String) {
    let mut state = State::default();
    let list = ulid::Ulid::generate();
    let folder = ulid::Ulid::generate();
    state.lists.insert(list, List::new(list, "Launch", "a0"));
    state
        .folders
        .insert(folder, Folder::new(folder, "Notes", "a0"));
    (state, list.to_string(), folder.to_string())
}

fn record(id: &str, api: &str, provenance: Provenance) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: api.to_owned(),
        print: String::new(),
        provenance,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
    }
}

fn granted_ids(record: &Installed) -> Vec<&str> {
    record.granted.iter().map(|one| one.id.as_str()).collect()
}

fn chosen(
    judged: &Judged,
    path: &str,
    warning_read: bool,
    community: bool,
    cache: &Path,
) -> Answer<Installed> {
    let (state, _, _) = world();
    chosen_record(
        judged,
        path,
        warning_read,
        &BTreeMap::new(),
        community,
        cache,
        &state,
    )
}

#[test]
fn a_package_with_no_manifest_is_malformed() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("app.js"), b"x").unwrap();
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "malformed");
    assert!(judged.is_none());
}

#[test]
fn a_folder_that_does_not_exist_is_unreadable() {
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(&cache.path().join("nowhere"), true, cache.path());

    assert_eq!(said(&looked)["code"], "unreadable");
}

#[test]
fn nested_files_come_back_with_slash_joined_paths() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(folder.path().join("src/deep")).unwrap();
    std::fs::write(folder.path().join("top.js"), b"1").unwrap();
    std::fs::write(folder.path().join("src/deep/inner.js"), b"22").unwrap();

    let found = read_folder(folder.path()).unwrap().unwrap();

    let names: Vec<&str> = found.keys().map(String::as_str).collect();
    assert_eq!(names, ["src/deep/inner.js", "top.js"]);
    assert_eq!(found["src/deep/inner.js"], b"22");
}

#[test]
fn a_folder_with_more_than_the_most_files_is_too_much() {
    let folder = tempfile::tempdir().unwrap();
    for n in 0..=MOST_FILES {
        std::fs::write(folder.path().join(format!("f{n}.txt")), b"x").unwrap();
    }

    assert!(read_folder(folder.path()).unwrap().is_none());
}

#[test]
fn a_folder_with_exactly_the_most_files_is_read() {
    let folder = tempfile::tempdir().unwrap();
    for n in 0..MOST_FILES {
        std::fs::write(folder.path().join(format!("f{n}.txt")), b"x").unwrap();
    }

    assert_eq!(
        read_folder(folder.path()).unwrap().unwrap().len(),
        MOST_FILES
    );
}

#[test]
fn a_loose_package_is_a_card_with_its_permissions_and_a_judged_package() {
    let folder = loose(&[
        perm("store.own", true),
        perm("tasks.write", false),
        perm("links.read", false),
    ]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["kind"], "card");
    assert_eq!(card["id"], ID);
    assert_eq!(card["name"], "Kanban");
    assert_eq!(card["version"], "1.0.0");
    assert_eq!(card["provenance"], "loose");
    assert_eq!(card["official"], false);
    assert_eq!(card["required"].as_array().unwrap().len(), 1);
    assert_eq!(card["required"][0]["id"], "store.own");
    assert_eq!(card["required"][0]["required"], true);
    assert_eq!(card["optional"][0]["id"], "tasks.write");
    assert_eq!(card["optional"][0]["chosen"], "list");
    assert_eq!(card["optional"][1]["id"], "links.read");
    assert!(card["optional"][1]["chosen"].is_null());
    assert!(card["warnedAll"].is_null());
    let judged = judged.unwrap();
    assert_eq!(judged.folder, folder.path());
    assert_eq!(judged.admission.manifest().id, ID);
}

#[test]
fn a_loose_package_is_refused_while_community_plugins_are_off() {
    let folder = loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), false, cache.path());

    assert_eq!(said(&looked)["kind"], "refused");
    assert_eq!(said(&looked)["code"], "communityOff");
    assert!(judged.is_none());
}

#[test]
fn a_package_whose_id_is_already_recorded_is_already_installed() {
    let folder = loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let records = cache.path().join(RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    let kept = record(ID, "1.0.0", Provenance::Loose);
    std::fs::write(
        records.join(format!("{ID}.json")),
        serde_json::to_vec(&kept).unwrap(),
    )
    .unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "alreadyInstalled");
    assert_eq!(said(&looked)["about"], ID);
    assert!(judged.is_none());
}

#[test]
fn a_critical_permission_required_of_a_loose_package_is_over_the_ceiling() {
    let folder = loose(&[perm("processes.run", true)]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "overCeiling");
    assert_eq!(said(&looked)["about"], "processes.run");
    assert!(judged.is_none());
}

#[test]
fn a_risky_permission_asked_optionally_by_a_loose_package_is_withheld_and_not_warned() {
    let folder = loose(&[
        perm("store.own", true),
        r#"{"id":"network","required":false,"hosts":["api.example.com"]}"#.to_owned(),
    ]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["withheld"][0]["id"], "network");
    assert_eq!(card["withheld"][0]["class"], "risky");
    assert_eq!(card["optional"].as_array().unwrap().len(), 0);
    assert!(card["warnedAll"].is_null());
}

#[test]
fn a_package_sealed_by_a_directory_this_tisty_does_not_know_is_a_seal_refusal() {
    let (folder, _) = judged_listed(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "seal");
    assert!(judged.is_none());
}

#[test]
fn a_listed_package_asking_a_risky_permission_warns_with_the_risky_class() {
    let (_folder, judged) = judged_listed(&[
        perm("store.own", true),
        r#"{"id":"network","required":false,"hosts":["api.example.com"]}"#.to_owned(),
    ]);
    let admission = &judged.admission;

    let all = warning(admission.is_official(), admission.offered().iter()).unwrap();
    let required = warning(admission.is_official(), admission.required());

    assert_eq!(all.class, "risky");
    assert_eq!(all.ids, ["network"]);
    assert!(required.is_none());
}

#[test]
fn the_warning_takes_the_highest_class_among_the_risky_and_critical() {
    let rule = |id| rule_of(id).unwrap();
    let permission = |id| Permission {
        rule: rule(id),
        required: true,
        reach: Reach::Everything,
    };
    let asked = [
        permission("store.own"),
        permission("sync.round"),
        permission("sync.linked"),
    ];

    let warned = warning(false, asked.iter()).unwrap();

    assert_eq!(warned.class, "critical");
    assert_eq!(warned.ids, ["sync.round", "sync.linked"]);
}

#[test]
fn an_official_package_is_never_warned() {
    let permission = Permission {
        rule: rule_of("processes.run").unwrap(),
        required: true,
        reach: Reach::Everything,
    };

    assert!(warning(true, [permission].iter()).is_none());
}

#[test]
fn a_picked_list_that_exists_is_kept_in_the_grant() {
    let (state, list, _) = world();
    let mut one = grant("tasks.write", Reach::Everything);

    narrow(&mut one, Some(&list), &state).unwrap();

    assert_eq!(one.within, Some(list));
}

#[test]
fn a_picked_folder_that_exists_is_kept_in_the_grant() {
    let (state, _, folder) = world();
    let mut one = grant("docs.read", Reach::Everything);

    narrow(&mut one, Some(&folder), &state).unwrap();

    assert_eq!(one.within, Some(folder));
}

#[test]
fn a_picked_id_that_is_gone_or_not_an_id_gives_scope_gone() {
    let (state, list, folder) = world();
    let unknown = ulid::Ulid::generate().to_string();
    let cases = [
        ("tasks.write", unknown.clone()),
        ("docs.write", unknown),
        ("tasks.write", "not-an-id".to_owned()),
        ("docs.write", list),
        ("tasks.write", folder),
    ];
    for (id, picked) in cases {
        let mut one = grant(id, Reach::Everything);

        let refusal = narrow(&mut one, Some(&picked), &state).unwrap_err();

        assert_eq!(refusal.code, "scopeGone", "{id} {picked}");
        assert!(one.within.is_none());
    }
}

#[test]
fn no_pick_is_fine_when_the_grant_reaches_everything() {
    let (state, _, _) = world();
    let mut one = grant("tasks.read", Reach::Everything);

    narrow(&mut one, None, &state).unwrap();

    assert!(one.within.is_none());
}

#[test]
fn no_pick_for_a_grant_reaching_one_list_gives_scope_missing() {
    let (state, _, _) = world();
    let mut one = grant("tasks.read", Reach::List("Work".to_owned()));

    assert_eq!(
        narrow(&mut one, None, &state).unwrap_err().code,
        "scopeMissing"
    );
}

#[test]
fn a_grant_with_no_narrowing_is_left_alone_even_with_a_pick() {
    let (state, list, _) = world();
    let mut one = grant("links.read", Reach::Everything);

    narrow(&mut one, Some(&list), &state).unwrap();
    narrow(&mut one, Some(&"garbage".to_owned()), &state).unwrap();

    assert!(one.within.is_none());
}

#[test]
fn narrowed_applies_each_pick_to_its_own_grant() {
    let (state, list, folder) = world();
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    kept.granted = vec![
        grant("tasks.write", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("links.read", Reach::Everything),
    ];
    let within = BTreeMap::from([
        (key_of("tasks.write", &Reach::Everything), list.clone()),
        (key_of("docs.read", &Reach::Everything), folder.clone()),
    ]);

    narrowed(&mut kept, &within, &state).unwrap();

    assert_eq!(kept.granted[0].within, Some(list));
    assert_eq!(kept.granted[1].within, Some(folder));
    assert!(kept.granted[2].within.is_none());
}

#[test]
fn one_permission_asked_twice_takes_a_pick_for_each_reach() {
    let (state, list, _) = world();
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    let inbox = Reach::List("Inbox".to_owned());
    kept.granted = vec![
        grant("tasks.read", Reach::Everything),
        grant("tasks.read", inbox.clone()),
    ];
    let within = BTreeMap::from([(key_of("tasks.read", &inbox), list.clone())]);

    narrowed(&mut kept, &within, &state).unwrap();

    assert!(kept.granted[0].within.is_none());
    assert_eq!(kept.granted[1].within, Some(list));
}

#[test]
fn narrowed_stops_at_a_grant_that_needs_a_pick_and_has_none() {
    let (state, _, _) = world();
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    kept.granted = vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List("Work".to_owned())),
    ];

    let refusal = narrowed(&mut kept, &BTreeMap::new(), &state).unwrap_err();

    assert_eq!(refusal.code, "scopeMissing");
}

#[test]
fn the_required_path_keeps_only_the_required_grants() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true), perm("tasks.write", false)]);
    let cache = tempfile::tempdir().unwrap();

    let kept = chosen(&judged, "required", false, true, cache.path()).unwrap();

    assert_eq!(granted_ids(&kept), ["store.own"]);
    assert_eq!(kept.declared.len(), 2);
}

#[test]
fn the_all_path_keeps_the_optional_grants_too() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true), perm("tasks.write", false)]);
    let cache = tempfile::tempdir().unwrap();

    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();

    assert_eq!(granted_ids(&kept), ["store.own", "tasks.write"]);
}

#[test]
fn a_path_that_is_not_all_or_required_is_invalid() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();

    for path in ["", "dontInstall", "ALL", "everything"] {
        let refusal = chosen(&judged, path, false, true, cache.path()).unwrap_err();
        assert_eq!(refusal.code, "invalid", "{path:?}");
    }
}

#[test]
fn a_risky_grant_whose_warning_was_not_read_is_refused() {
    let (_folder, judged) = judged_listed(&[
        perm("store.own", true),
        r#"{"id":"network","required":false,"hosts":["api.example.com"]}"#.to_owned(),
    ]);
    let cache = tempfile::tempdir().unwrap();

    let unread = chosen(&judged, "all", false, true, cache.path()).unwrap_err();
    let read = chosen(&judged, "all", true, true, cache.path()).unwrap();
    let required_only = chosen(&judged, "required", false, true, cache.path()).unwrap();

    assert_eq!(unread.code, "warningUnread");
    assert_eq!(granted_ids(&read), ["store.own", "network"]);
    assert_eq!(granted_ids(&required_only), ["store.own"]);
}

#[test]
fn a_community_package_is_refused_when_community_went_off_before_installing() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();

    let refusal = chosen(&judged, "all", false, false, cache.path()).unwrap_err();

    assert_eq!(refusal.code, "communityOff");
}

#[test]
fn a_pick_for_a_list_that_is_gone_refuses_the_install() {
    let (_folder, judged) = judged_loose(&[perm("tasks.write", true)]);
    let cache = tempfile::tempdir().unwrap();
    let (state, _, _) = world();
    let within = BTreeMap::from([(
        key_of("tasks.write", &Reach::Everything),
        ulid::Ulid::generate().to_string(),
    )]);

    let refusal =
        chosen_record(&judged, "all", false, &within, true, cache.path(), &state).unwrap_err();

    assert_eq!(refusal.code, "scopeGone");
}

#[test]
fn a_package_written_leaves_its_files_and_its_record() {
    let (folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();

    written(cache.path(), &kept, &judged).unwrap();

    let home = cache.path().join(PACKAGES).join(ID);
    assert_eq!(std::fs::read(home.join("app.js")).unwrap(), b"x");
    assert_eq!(
        std::fs::read(home.join("manifest.json")).unwrap(),
        std::fs::read(folder.path().join("manifest.json")).unwrap()
    );
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join(format!("{ID}.part"))
            .exists()
    );
    assert_eq!(installed(cache.path()), std::slice::from_ref(&kept));
    let again = chosen(&judged, "all", false, true, cache.path()).unwrap_err();
    assert_eq!(again.code, "alreadyInstalled");
}

#[test]
fn a_folder_changed_after_looking_installs_nothing() {
    let (folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    std::fs::write(folder.path().join("manifest.json"), b"{}").unwrap();

    let why = written(cache.path(), &kept, &judged).unwrap_err();

    assert_eq!(why.kind(), std::io::ErrorKind::InvalidData);
    let packages = cache.path().join(PACKAGES);
    assert!(!packages.join(ID).exists());
    assert!(!packages.join(format!("{ID}.part")).exists());
    assert!(installed(cache.path()).is_empty());
}

#[test]
fn a_file_removed_after_looking_asks_to_look_again_and_leaves_nothing() {
    let (folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    std::fs::remove_file(folder.path().join("app.js")).unwrap();

    let why = written(cache.path(), &kept, &judged).unwrap_err();

    assert_eq!(why.kind(), std::io::ErrorKind::InvalidData);
    assert!(!cache.path().join(PACKAGES).join(ID).exists());
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join(format!("{ID}.part"))
            .exists()
    );
}

#[test]
fn a_package_written_again_replaces_the_one_before() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    let home = cache.path().join(PACKAGES).join(ID);
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("stale.js"), b"old").unwrap();

    written(cache.path(), &kept, &judged).unwrap();

    assert!(!home.join("stale.js").exists());
    assert_eq!(
        sha256(&std::fs::read(home.join("app.js")).unwrap()),
        sha256(b"x")
    );
}

#[test]
fn a_record_with_an_api_this_tisty_no_longer_serves_is_disabled() {
    let kept = record(ID, "2.0.0", Provenance::Loose);

    assert_eq!(standing(&kept, true), ("disabled", Some("apiOther")));
    assert_eq!(standing(&kept, false), ("disabled", Some("apiOther")));
}

#[test]
fn a_record_with_an_api_newer_than_this_tisty_knows_is_disabled() {
    let kept = record(ID, "1.9.0", Provenance::Loose);

    assert_eq!(standing(&kept, true), ("disabled", Some("apiAhead")));
}

#[test]
fn a_record_with_an_unreadable_api_is_disabled_as_malformed() {
    let kept = record(ID, "latest", Provenance::Loose);

    assert_eq!(standing(&kept, true), ("disabled", Some("malformed")));
}

#[test]
fn a_community_record_is_off_while_community_is_off() {
    let kept = record(ID, "1.0.0", Provenance::Loose);

    assert_eq!(standing(&kept, false), ("off", Some("communityOff")));
    assert_eq!(standing(&kept, true), ("ready", None));
}

#[test]
fn an_official_record_stays_ready_with_community_off() {
    let kept = record("agentes", "1.0.0", Provenance::Reviewed);

    assert_eq!(standing(&kept, false), ("ready", None));
}

#[test]
fn a_reserved_id_that_is_not_reviewed_is_not_official() {
    let kept = record("agentes", "1.0.0", Provenance::Loose);

    assert_eq!(standing(&kept, false), ("off", Some("communityOff")));
}

#[test]
fn refusals_that_say_the_package_is_unsound_all_say_malformed() {
    for refusal in [
        Refused::NoManifest,
        Refused::BadPath("a".to_owned()),
        Refused::BadId("A".to_owned()),
        Refused::EmptyTheme,
        Refused::GuideMissing,
        Refused::GuideUnasked,
        Refused::Unfitting {
            id: "network".to_owned(),
            field: "hosts",
        },
    ] {
        assert_eq!(code(&refusal), ("malformed", None), "{refusal:?}");
    }
}

#[test]
fn refusals_with_a_name_carry_it_as_what_they_are_about() {
    let major = Refused::ApiMajor("2.0.0".parse().unwrap());
    let ahead = Refused::ApiAhead("1.7.0".parse().unwrap());

    assert_eq!(code(&major), ("apiOther", Some("2.0.0".to_owned())));
    assert_eq!(code(&ahead), ("apiAhead", Some("1.7.0".to_owned())));
    assert_eq!(
        code(&Refused::UnknownPermission("x.y".to_owned())),
        ("unknownPermission", Some("x.y".to_owned()))
    );
    assert_eq!(
        code(&Refused::ReservedId("agentes".to_owned())),
        ("reserved", Some("agentes".to_owned()))
    );
    assert_eq!(
        code(&Refused::WarningUnread("network".to_owned())),
        ("warningUnread", Some("network".to_owned()))
    );
    assert_eq!(
        code(&Refused::AlreadyInstalled(ID.to_owned())),
        ("alreadyInstalled", Some(ID.to_owned()))
    );
    assert_eq!(
        code(&Refused::NotOffered("links.read".to_owned())),
        ("notOffered", Some("links.read".to_owned()))
    );
}

#[test]
fn the_ceiling_the_seal_and_the_update_refusals_have_their_own_words() {
    let over = Refused::OverCeiling {
        id: "processes.run".to_owned(),
        class: Class::Critical,
        provenance: Provenance::Loose,
    };
    let seal = Refused::Seal {
        file: LISTING,
        fault: SealFault::Broken,
    };

    assert_eq!(
        code(&over),
        ("overCeiling", Some("processes.run".to_owned()))
    );
    assert_eq!(code(&seal), ("seal", None));
    assert_eq!(
        code(&Refused::NotNewer("1.0.0".to_owned())),
        ("notAnUpdate", None)
    );
    assert_eq!(
        code(&Refused::OtherPlugin("other".to_owned())),
        ("notAnUpdate", None)
    );
}

#[test]
fn a_folder_is_named_by_its_path_so_two_alike_stay_apart() {
    let (mut state, _, outer) = world();
    let outer: ulid::Ulid = outer.parse().unwrap();
    let inner = ulid::Ulid::generate();
    let mut child = Folder::new(inner, "Notes", "a1");
    child.parent = Some(outer);
    state.folders.insert(inner, child);

    assert_eq!(path_of(&state, outer), "Notes");
    assert_eq!(path_of(&state, inner), "Notes / Notes");
}

#[test]
fn the_diary_reach_offers_no_place_and_keeps_none() {
    let (state, _, folder) = world();
    let mut diary = grant("docs.read", Reach::Diary);

    assert_eq!(chosen_as("docs.read", &Reach::Diary), None);
    assert_eq!(chosen_as("docs.read", &Reach::Everything), Some("folder"));
    narrow(&mut diary, Some(&folder), &state).unwrap();
    assert!(diary.within.is_none());
}
