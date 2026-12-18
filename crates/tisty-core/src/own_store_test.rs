use super::*;
use std::cell::Cell;

fn at_second(second: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(second).unwrap()
}

#[test]
fn appending_creates_the_folder_and_the_file_and_adds_lines() {
    let cache = tempfile::tempdir().unwrap();
    let store = OwnStore::of(cache.path(), "things");
    assert_eq!(store.folder(), cache.path().join("things"));
    assert!(store.appended("a.jsonl", b"one\n", |_| {}));
    assert!(store.appended("a.jsonl", b"two\n", |_| {}));
    let kept = std::fs::read_to_string(cache.path().join("things").join("a.jsonl")).unwrap();
    assert_eq!(kept, "one\ntwo\n");
}

#[test]
fn the_new_file_hook_runs_only_for_a_new_file() {
    let cache = tempfile::tempdir().unwrap();
    let store = OwnStore::at(cache.path().join("things"));
    let calls = Cell::new(0);
    let seen = std::cell::RefCell::new(None);
    store.appended("a.jsonl", b"x\n", |folder| {
        calls.set(calls.get() + 1);
        *seen.borrow_mut() = Some(folder.to_path_buf());
    });
    store.appended("a.jsonl", b"y\n", |_| calls.set(calls.get() + 1));
    store.appended("b.jsonl", b"z\n", |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
    assert_eq!(seen.into_inner(), Some(cache.path().join("things")));
}

#[test]
fn appending_fails_when_the_folder_cannot_be_made() {
    let cache = tempfile::tempdir().unwrap();
    let blocker = cache.path().join("blocker");
    std::fs::write(&blocker, b"").unwrap();
    let store = OwnStore::at(blocker.join("inside"));
    assert!(!store.appended("a.jsonl", b"x\n", |_| {}));
}

#[test]
fn files_from_filters_by_extension_and_first_name_and_sorts() {
    let cache = tempfile::tempdir().unwrap();
    let store = OwnStore::at(cache.path().to_path_buf());
    for name in [
        "2026-03-02.jsonl",
        "2026-03-01.jsonl",
        "2026-02-01.jsonl",
        "2026-03-03.cols",
        "notes.txt",
    ] {
        std::fs::write(cache.path().join(name), b"").unwrap();
    }
    let names: Vec<String> = store
        .files_from("jsonl", "2026-03-01")
        .iter()
        .map(|one| one.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["2026-03-01.jsonl", "2026-03-02.jsonl"]);
}

#[test]
fn files_from_a_missing_folder_is_empty() {
    let cache = tempfile::tempdir().unwrap();
    let store = OwnStore::of(cache.path(), "absent");
    assert!(store.files_from("jsonl", "").is_empty());
}

#[test]
fn removed_before_honours_what_counts() {
    let cache = tempfile::tempdir().unwrap();
    let store = OwnStore::at(cache.path().to_path_buf());
    for name in ["2026-01-01.jsonl", "2026-01-01.cols", "2026-03-01.jsonl"] {
        std::fs::write(cache.path().join(name), b"").unwrap();
    }
    store.removed_before("2026-02-01", |path| {
        path.extension().is_some_and(|ext| ext == "jsonl")
    });
    assert!(!cache.path().join("2026-01-01.jsonl").exists());
    assert!(cache.path().join("2026-01-01.cols").exists());
    assert!(cache.path().join("2026-03-01.jsonl").exists());
}

#[test]
fn named_from_compares_the_file_name() {
    assert!(named_from(Path::new("x/2026-03-01.jsonl"), "2026-03-01"));
    assert!(!named_from(Path::new("x/2026-02-28.jsonl"), "2026-03-01"));
}

#[test]
fn the_day_file_is_named_by_the_utc_day() {
    assert_eq!(
        day_file(at_second(1_772_323_199), "jsonl"),
        "2026-02-28.jsonl"
    );
    assert_eq!(
        day_file(at_second(1_772_323_200), "cols"),
        "2026-03-01.cols"
    );
}

#[test]
fn hook_runs_and_skill_runs_keep_their_day_files_where_they_always_did() {
    let cache = tempfile::tempdir().unwrap();
    let at = at_second(1_772_323_201);
    let hook = crate::hook_runs::Run::asked(at, "h", "codex", "before-tool");
    assert!(crate::hook_runs::kept(cache.path(), &hook));
    let skill =
        crate::skill_runs::SkillRun::of(at, "codex", "commit", crate::skill_runs::By::Agent)
            .unwrap();
    assert!(crate::skill_runs::kept(cache.path(), &skill));
    assert!(
        cache
            .path()
            .join("hook-runs")
            .join("2026-03-01.jsonl")
            .is_file()
    );
    assert!(
        cache
            .path()
            .join("skill-runs")
            .join("2026-03-01.jsonl")
            .is_file()
    );
}

#[test]
fn named_accepts_one_plain_component_and_keeps_it_under_the_cache() {
    let cache = tempfile::tempdir().unwrap();
    let store = OwnStore::named(cache.path(), "hook-runs").unwrap();
    assert_eq!(store.folder(), cache.path().join("hook-runs"));
}

#[test]
fn named_refuses_anything_but_one_plain_component() {
    let cache = tempfile::tempdir().unwrap();
    let absolute = cache.path().to_string_lossy().into_owned();
    for name in ["..", ".", "a/b", "../a", "", absolute.as_str()] {
        assert!(OwnStore::named(cache.path(), name).is_none(), "{name:?}");
    }
}
