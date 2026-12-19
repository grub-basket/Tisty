use std::collections::BTreeMap;

use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

use super::*;

const VIEW_MANIFEST: &str = r#"{"id":"ID","name":"Kanban","version":"1.0.0","api":"1.0.0",
    "permissions":[{"id":"ui.views","required":true}],
    "contributes":{"views":[{"id":"board","title":"Board","icon":"kanban","entry":"board.html"}]}}"#;

fn manifest_for(id: &str) -> Vec<u8> {
    VIEW_MANIFEST.replace("ID", id).into_bytes()
}

fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    }
}

fn files_of(id: &str) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([
        ("manifest.json".to_owned(), manifest_for(id)),
        ("board.html".to_owned(), b"<p>board</p>".to_vec()),
    ])
}

fn record_for(id: &str, files: &BTreeMap<String, Vec<u8>>) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: Package::from_contents(files.clone()).unwrap().print(),
        provenance: Provenance::Loose,
        declared: vec![grant("ui.views")],
        granted: vec![grant("ui.views")],
        guides: BTreeMap::new(),
        linked: Vec::new(),
    }
}

fn write_package(cache: &Path, id: &str, files: &BTreeMap<String, Vec<u8>>) {
    let folder = cache.join(PACKAGES).join(id);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in files {
        std::fs::write(folder.join(name), bytes).unwrap();
    }
}

fn write_record(cache: &Path, stem: &str, record: &Installed) {
    let folder = cache.join(RECORDS);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join(format!("{stem}.json")),
        serde_json::to_vec(record).unwrap(),
    )
    .unwrap();
}

fn install(cache: &Path, id: &str) -> Installed {
    let files = files_of(id);
    write_package(cache, id, &files);
    let record = record_for(id, &files);
    write_record(cache, id, &record);
    record
}

fn ids(cache: &Path) -> Vec<String> {
    listed(cache).into_iter().map(|(_, one)| one.id).collect()
}

#[test]
fn listed_returns_the_plugin_with_its_contributes_and_granted_ids() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install(tmp.path(), "kanban-board");

    let all = listed(tmp.path());

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].0, record);
    let expected = manifest::read(&manifest_for("kanban-board"))
        .unwrap()
        .contributes;
    assert_eq!(all[0].1.contributes, expected);
    assert_eq!(all[0].1.contributes.views.len(), 1);
    assert_eq!(all[0].1.name, "Kanban");
    assert_eq!(all[0].1.granted, vec!["ui.views".to_owned()]);
}

#[test]
fn a_changed_file_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    let page = tmp.path().join(PACKAGES).join("kanban-board/board.html");
    std::fs::write(page, b"<p>tampered</p>").unwrap();

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn an_extra_file_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    let extra = tmp.path().join(PACKAGES).join("kanban-board/extra.js");
    std::fs::write(extra, b"1").unwrap();

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_record_whose_stem_differs_from_its_id_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("kanban-board");
    write_package(tmp.path(), "kanban-board", &files);
    write_record(tmp.path(), "other", &record_for("kanban-board", &files));

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_malformed_id_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("Bad_Id");
    write_package(tmp.path(), "Bad_Id", &files);
    write_record(tmp.path(), "Bad_Id", &record_for("Bad_Id", &files));

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_record_whose_api_is_not_served_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    record.api = "9.0.0".to_owned();
    write_record(tmp.path(), "kanban-board", &record);

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_manifest_id_different_from_the_record_id_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("another-one");
    write_package(tmp.path(), "kanban-board", &files);
    write_record(
        tmp.path(),
        "kanban-board",
        &record_for("kanban-board", &files),
    );

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_grant_above_the_provenance_ceiling_is_dropped() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    record.granted.push(grant("sync.round"));
    write_record(tmp.path(), "kanban-board", &record);

    let all = listed(tmp.path());

    assert_eq!(all[0].1.granted, vec!["ui.views".to_owned()]);
}

#[test]
fn results_are_sorted_by_id() {
    let tmp = tempfile::tempdir().unwrap();
    for id in ["zeta", "alpha", "mid"] {
        install(tmp.path(), id);
    }

    assert_eq!(ids(tmp.path()), ["alpha", "mid", "zeta"]);
}

#[test]
fn a_missing_records_folder_lists_nothing() {
    let tmp = tempfile::tempdir().unwrap();

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_file_over_the_size_limit_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    let big = tmp.path().join(PACKAGES).join("kanban-board/big.bin");
    let file = std::fs::File::create(big).unwrap();
    file.set_len(LIMITS.file_bytes + 1).unwrap();

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_folder_nested_too_deep_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    let mut deep = tmp.path().join(PACKAGES).join("kanban-board");
    for _ in 0..=DEEPEST {
        deep.push("d");
    }
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("f.txt"), b"1").unwrap();

    assert!(listed(tmp.path()).is_empty());
}

fn install_with(cache: &Path, id: &str, extra: &[(&str, &str)]) {
    let mut files = files_of(id);
    for (path, text) in extra {
        files.insert((*path).to_owned(), text.as_bytes().to_vec());
    }
    let folder = cache.join(PACKAGES).join(id).join("locales");
    std::fs::create_dir_all(folder).unwrap();
    write_package(cache, id, &files);
    write_record(cache, id, &record_for(id, &files));
}

#[test]
fn a_plugin_without_locales_sends_none() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");

    let said = serde_json::to_value(&listed(tmp.path())[0].1).unwrap();

    assert!(said.get("locales").is_none(), "{said}");
}

#[test]
fn a_plugin_s_locales_reach_the_window_by_language() {
    let tmp = tempfile::tempdir().unwrap();
    install_with(
        tmp.path(),
        "kanban-board",
        &[(
            "locales/es.json",
            r#"{"name":"Tablero","views":{"board":"Tablero"}}"#,
        )],
    );

    let said = serde_json::to_value(&listed(tmp.path())[0].1).unwrap();

    assert_eq!(said["locales"]["es"]["name"], "Tablero");
    assert_eq!(said["locales"]["es"]["views"]["board"], "Tablero");
}

#[test]
fn a_locale_that_does_not_read_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install_with(
        tmp.path(),
        "kanban-board",
        &[("locales/es.json", r#"{"views":{"ghost":"X"}}"#)],
    );

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_plugin_stopped_for_failing_stays_out_until_turned_on_again() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    install(tmp.path(), "calendar-view");
    let mut marks = tisty_plugin::health::Marks::default();
    marks.stop("kanban-board", tisty_plugin::health::Fault::Silent);
    std::fs::write(
        tmp.path().join(tisty_plugin::health::HEALTH),
        marks.written(),
    )
    .unwrap();

    assert_eq!(ids(tmp.path()), vec!["calendar-view".to_owned()]);
}

#[test]
fn a_plugin_hears_the_kinds_its_grants_name_once_each_and_nothing_else() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("kanban-board");
    write_package(tmp.path(), "kanban-board", &files);
    let mut record = record_for("kanban-board", &files);
    let hears = |kind: &str| Grant {
        id: "events.hear".to_owned(),
        required: true,
        reach: Reach::Event(kind.to_owned()),
        within: None,
    };
    record.granted = vec![
        grant("ui.views"),
        hears("tasks"),
        hears("links"),
        hears("tasks"),
        hears("calendar"),
        Grant {
            id: "tasks.read".to_owned(),
            required: true,
            reach: Reach::Event("docs".to_owned()),
            within: None,
        },
    ];
    write_record(tmp.path(), "kanban-board", &record);

    let all = listed(tmp.path());

    assert_eq!(all[0].1.hears, vec!["links".to_owned(), "tasks".to_owned()]);
}

#[test]
fn a_plugin_with_no_event_granted_hears_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");

    assert!(listed(tmp.path())[0].1.hears.is_empty());
}

const THEMED_MANIFEST: &str = r##"{"id":"ID","name":"Kanban","version":"1.0.0","api":"1.0.0",
    "permissions":[{"id":"ui.views","required":true}],
    "contributes":{"views":[{"id":"board","title":"Board","icon":"kanban","entry":"board.html"}]},
    "theme":{
      "light":{"bg":"#FBF7F0","panel":"#f6f0e6","rail":"#f3ecdf","desk":"#ece3d3","sheet":"#fffdf8",
        "ink":"#2a2118","soft":"#57493a","faint":"#5f5241","accent":"#9a3412","accent-soft":"#9A341214"},
      "dark":{"bg":"#1d1a16","panel":"#221e19","rail":"#1a1714","desk":"#15120f","sheet":"#27221c",
        "ink":"#f3ece2","soft":"#c9bba8","faint":"#b0a28f","accent":"#f59e6b","accent-soft":"#f59e6b1c"}}}"##;

fn install_themed(cache: &Path, id: &str) -> Installed {
    let mut files = files_of(id);
    files.insert(
        "manifest.json".to_owned(),
        THEMED_MANIFEST.replace("ID", id).into_bytes(),
    );
    write_package(cache, id, &files);
    let record = record_for(id, &files);
    write_record(cache, id, &record);
    record
}

#[test]
fn a_plugin_with_a_theme_comes_back_with_it_painted_in_lowercase_hex() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install_themed(tmp.path(), "warm-theme");

    let open = opened(tmp.path(), &record).expect("opens");

    let painted = open.theme.expect("theme");
    assert_eq!(painted.light.get("bg").map(String::as_str), Some("#fbf7f0"));
    assert_eq!(
        painted.light.get("accent-soft").map(String::as_str),
        Some("#9a341214")
    );
    assert_eq!(
        painted.dark.get("accent").map(String::as_str),
        Some("#f59e6b")
    );
    assert_eq!(painted.light.len(), 10);
    assert_eq!(painted.dark.len(), 10);
    for colour in painted.light.values().chain(painted.dark.values()) {
        assert!(colour.starts_with('#'), "{colour}");
        assert_eq!(colour, &colour.to_lowercase());
    }
    let sent = serde_json::to_value(&painted).unwrap();
    assert_eq!(sent["light"]["ink"], "#2a2118");
}

#[test]
fn a_plugin_without_a_theme_has_none_and_sends_no_field() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install(tmp.path(), "plain-one");

    let open = opened(tmp.path(), &record).expect("opens");

    assert_eq!(open.theme, None);
    assert!(serde_json::to_value(&open).unwrap().get("theme").is_none());
}
