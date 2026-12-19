use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::json;
use tisty_core::{Paths, State};
use tisty_plugin::manifest::Reach;
use tisty_plugin::own::{LARGEST_VALUE, MOST_KEYS};
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

use super::*;
use crate::plugin_bridge::answer_in;

fn holding(id: &str, permissions: &[&str]) -> Installed {
    let granted: Vec<Grant> = permissions
        .iter()
        .map(|permission| Grant {
            id: (*permission).to_owned(),
            required: true,
            reach: Reach::Everything,
            within: None,
        })
        .collect();
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
    }
}

fn keeper() -> Installed {
    holding("kanban-board", &["store.own"])
}

fn call(paths: &Paths, record: &Installed, method: Method, args: Value) -> Result<Value, Refused> {
    answer_in(&State::default(), paths, record, method, &args)
}

fn room() -> (tempfile::TempDir, Paths) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    (tmp, paths)
}

#[test]
fn a_value_set_through_the_bridge_is_read_back_after_a_restart() {
    let (_tmp, paths) = room();
    let set = call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "board", "value": {"cols": 3}}),
    );
    assert_eq!(set, Ok(Value::Null));

    let read = call(&paths, &keeper(), Method::StoreGet, json!({"key": "board"}));
    let keys = call(&paths, &keeper(), Method::StoreKeys, json!({}));

    assert_eq!(read, Ok(json!({"cols": 3})));
    assert_eq!(keys, Ok(json!(["board"])));
    assert!(file(&paths.private(), "kanban-board").is_file());
}

#[test]
fn a_key_never_set_reads_as_null_and_deleting_it_says_false() {
    let (_tmp, paths) = room();

    assert_eq!(
        call(&paths, &keeper(), Method::StoreGet, json!({"key": "none"})),
        Ok(Value::Null)
    );
    assert_eq!(
        call(
            &paths,
            &keeper(),
            Method::StoreDelete,
            json!({"key": "none"})
        ),
        Ok(json!(false))
    );
    assert!(!file(&paths.private(), "kanban-board").exists());
}

#[test]
fn deleting_a_key_takes_it_out_of_the_file() {
    let (_tmp, paths) = room();
    call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "gone", "value": 1}),
    )
    .unwrap();

    assert_eq!(
        call(
            &paths,
            &keeper(),
            Method::StoreDelete,
            json!({"key": "gone"})
        ),
        Ok(json!(true))
    );
    assert_eq!(
        call(&paths, &keeper(), Method::StoreKeys, json!({})),
        Ok(json!([]))
    );
}

#[test]
fn a_plugin_without_the_grant_is_denied_before_anything_is_read() {
    let (_tmp, paths) = room();
    let reader = holding("kanban-board", &["docs.read"]);

    for method in [
        Method::StoreGet,
        Method::StoreSet,
        Method::StoreDelete,
        Method::StoreKeys,
    ] {
        let said = call(&paths, &reader, method, json!({"key": "k", "value": 1}));
        assert_eq!(said, Err(Refused::Denied), "{method:?}");
    }
    assert!(!&paths.private().join(STORE).exists());
}

#[test]
fn each_plugin_reads_only_its_own_store() {
    let (_tmp, paths) = room();
    let other = holding("calendar-view", &["store.own"]);
    call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "secret", "value": "mine"}),
    )
    .unwrap();

    assert_eq!(
        call(&paths, &other, Method::StoreGet, json!({"key": "secret"})),
        Ok(Value::Null)
    );
    assert_eq!(
        call(&paths, &other, Method::StoreKeys, json!({})),
        Ok(json!([]))
    );
}

#[test]
fn a_call_missing_its_key_or_value_is_invalid() {
    let (_tmp, paths) = room();
    for (method, args) in [
        (Method::StoreGet, json!({})),
        (Method::StoreGet, json!({"key": 7})),
        (Method::StoreSet, json!({"key": "k"})),
        (Method::StoreSet, json!({"value": 1})),
        (Method::StoreDelete, json!({})),
        (Method::StoreSet, json!({"key": "", "value": 1})),
        (
            Method::StoreSet,
            json!({"key": "k", "value": "x".repeat(LARGEST_VALUE)}),
        ),
    ] {
        assert_eq!(
            call(&paths, &keeper(), method, args.clone()),
            Err(Refused::Invalid),
            "{args}"
        );
    }
}

#[test]
fn a_store_past_its_keys_says_full_and_keeps_what_it_had() {
    let (_tmp, paths) = room();
    for i in 0..MOST_KEYS {
        call(
            &paths,
            &keeper(),
            Method::StoreSet,
            json!({"key": format!("k{i}"), "value": i}),
        )
        .unwrap();
    }

    let said = call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "one more", "value": 1}),
    );

    assert_eq!(said, Err(Refused::Full));
    let keys = call(&paths, &keeper(), Method::StoreKeys, json!({})).unwrap();
    assert_eq!(keys.as_array().unwrap().len(), MOST_KEYS);
}

#[test]
fn writes_at_once_from_many_calls_lose_nothing() {
    let (_tmp, paths) = room();
    let paths = Arc::new(paths);
    let workers: Vec<_> = (0..8)
        .map(|worker| {
            let paths = Arc::clone(&paths);
            std::thread::spawn(move || {
                for i in 0..25 {
                    let args = json!({"key": format!("w{worker}-{i}"), "value": i});
                    call(&paths, &keeper(), Method::StoreSet, args).unwrap();
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }

    let keys = call(&paths, &keeper(), Method::StoreKeys, json!({})).unwrap();
    assert_eq!(keys.as_array().unwrap().len(), 200);
}

#[test]
fn a_store_file_that_does_not_read_starts_empty_and_is_written_over() {
    let (_tmp, paths) = room();
    let at = file(&paths.private(), "kanban-board");
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, b"not json").unwrap();

    assert_eq!(
        call(&paths, &keeper(), Method::StoreGet, json!({"key": "k"})),
        Ok(Value::Null)
    );
    call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "k", "value": 1}),
    )
    .unwrap();
    assert_eq!(
        call(&paths, &keeper(), Method::StoreGet, json!({"key": "k"})),
        Ok(json!(1))
    );
}

#[test]
fn a_get_or_a_list_writes_no_file() {
    let (_tmp, paths) = room();

    call(&paths, &keeper(), Method::StoreGet, json!({"key": "k"})).unwrap();
    call(&paths, &keeper(), Method::StoreKeys, json!({})).unwrap();

    assert!(!&paths.private().join(STORE).exists());
}

#[test]
fn a_refused_set_leaves_the_file_as_it_was() {
    let (_tmp, paths) = room();
    call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "k", "value": "before"}),
    )
    .unwrap();
    let at = file(&paths.private(), "kanban-board");
    let before = std::fs::read(&at).unwrap();

    let said = call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "k", "value": "x".repeat(LARGEST_VALUE)}),
    );

    assert_eq!(said, Err(Refused::Invalid));
    assert_eq!(std::fs::read(&at).unwrap(), before);
}

#[test]
fn a_write_leaves_no_temporary_file_beside_the_store() {
    let (_tmp, paths) = room();
    call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "k", "value": 1}),
    )
    .unwrap();

    let names: Vec<String> = std::fs::read_dir(paths.private().join(STORE))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    assert_eq!(names, vec!["kanban-board.json"]);
}

#[test]
fn a_store_grant_held_only_beyond_the_ceiling_is_denied() {
    let (_tmp, paths) = room();
    let record = holding("kanban-board", &["sync.linked"]);

    assert_eq!(
        call(&paths, &record, Method::StoreKeys, json!({})),
        Err(Refused::Denied)
    );
}

#[test]
fn a_method_that_is_not_a_store_call_is_unknown_to_the_store() {
    let record = keeper();

    assert_eq!(
        asked(&record, Method::DocsList, &json!({})),
        Err(Refused::Unknown)
    );
}

#[test]
fn a_call_is_read_into_what_it_asks() {
    let record = keeper();

    assert_eq!(
        asked(
            &record,
            Method::StoreSet,
            &json!({"key": "k", "value": null})
        ),
        Ok(Asked::Set("k".to_owned(), Value::Null))
    );
    assert_eq!(
        asked(&record, Method::StoreGet, &json!({"key": "k", "extra": 1})),
        Ok(Asked::Get("k".to_owned()))
    );
    assert_eq!(
        asked(&record, Method::StoreKeys, &json!(null)),
        Ok(Asked::Keys)
    );
}

#[test]
fn a_removed_plugin_leaves_an_empty_store_to_the_next_with_its_id() {
    let (_tmp, paths) = room();
    call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "token", "value": "old"}),
    )
    .unwrap();

    forget(&paths.private(), "kanban-board").unwrap();
    forget(&paths.private(), "kanban-board").unwrap();

    assert_eq!(
        call(&paths, &keeper(), Method::StoreKeys, json!({})),
        Ok(json!([]))
    );
    assert!(!file(&paths.private(), "kanban-board").exists());
}

#[test]
fn forgetting_one_plugin_keeps_the_others_store() {
    let (_tmp, paths) = room();
    let other = holding("calendar-view", &["store.own"]);
    call(
        &paths,
        &other,
        Method::StoreSet,
        json!({"key": "kept", "value": 1}),
    )
    .unwrap();

    forget(&paths.private(), "kanban-board").unwrap();

    assert_eq!(
        call(&paths, &other, Method::StoreGet, json!({"key": "kept"})),
        Ok(json!(1))
    );
}

#[test]
fn the_store_lives_outside_the_cache_a_restore_empties() {
    let (_tmp, paths) = room();
    call(
        &paths,
        &keeper(),
        Method::StoreSet,
        json!({"key": "kept", "value": 1}),
    )
    .unwrap();

    std::fs::remove_dir_all(paths.cache()).ok();

    assert_eq!(
        call(&paths, &keeper(), Method::StoreGet, json!({"key": "kept"})),
        Ok(json!(1))
    );
    assert!(file(&paths.private(), "kanban-board").starts_with(paths.private()));
    assert!(!file(&paths.private(), "kanban-board").starts_with(paths.cache()));
}

#[test]
fn the_store_is_where_leaving_this_computer_sweeps() {
    let (_dir, paths) = room();

    assert_eq!(
        super::file(&paths.private(), "kanban-board").parent(),
        Some(paths.plugin_stores().as_path())
    );
    assert!(paths.swept_on_leaving().contains(&paths.plugin_stores()));
}
