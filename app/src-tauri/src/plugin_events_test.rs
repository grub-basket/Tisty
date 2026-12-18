use super::*;

fn kinds(of: &[&str]) -> Vec<String> {
    of.iter().map(|one| one.to_string()).collect()
}

fn both() -> BTreeSet<Layer> {
    [Layer::Tasks, Layer::Docs].into_iter().collect()
}

#[test]
fn nothing_is_heard_until_a_plugin_asks() {
    let hearing = Hearing::default();
    assert!(!hearing.any());
    assert!(hearing.heard(&both()).is_empty());
}

#[test]
fn a_wanted_kind_is_the_only_one_heard() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["tasks"]));
    assert!(hearing.any());
    assert_eq!(hearing.heard(&both()), vec!["tasks"]);
}

#[test]
fn both_wanted_kinds_are_heard_in_layer_order() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["docs", "tasks"]));
    assert_eq!(hearing.heard(&both()), vec!["tasks", "docs"]);
}

#[test]
fn a_wanted_kind_that_was_not_written_is_not_heard() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["tasks"]));
    let written: BTreeSet<Layer> = [Layer::Docs].into_iter().collect();
    assert!(hearing.heard(&written).is_empty());
}

#[test]
fn unknown_kinds_and_the_ones_the_window_derives_set_nothing() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["links", "sync", "nope", "TASKS", ""]));
    assert!(!hearing.any());
    assert!(hearing.heard(&both()).is_empty());
}

#[test]
fn an_empty_set_clears_what_was_wanted() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["tasks", "docs"]));
    hearing.set(&[]);
    assert!(!hearing.any());
    assert!(hearing.heard(&both()).is_empty());
}

#[test]
fn setting_again_replaces_what_was_wanted() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["tasks"]));
    hearing.set(&kinds(&["docs"]));
    assert_eq!(hearing.heard(&both()), vec!["docs"]);
}
