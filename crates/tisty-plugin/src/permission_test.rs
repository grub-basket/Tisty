use std::collections::BTreeSet;

use super::*;

#[test]
fn every_id_of_the_table_is_unique() {
    let ids: BTreeSet<&str> = TABLE.iter().map(|one| one.id).collect();

    assert_eq!(ids.len(), TABLE.len());
}

#[test]
fn a_known_id_finds_its_rule_and_an_unknown_one_does_not() {
    assert_eq!(rule_of("network").map(|one| one.class), Some(Class::Risky));
    assert_eq!(rule_of("tasks.read").map(|one| one.id), Some("tasks.read"));
    assert!(rule_of("tasks.delete").is_none());
    assert!(rule_of("").is_none());
}

#[test]
fn locked_docs_can_only_be_optional() {
    let rule = rule_of("docs.locked").unwrap();

    assert!(rule.optional_only);
    assert!(TABLE.iter().filter(|one| one.optional_only).count() == 1);
}

#[test]
fn the_two_permissions_that_change_tisty_are_critical() {
    for id in ["settings.tisty", "docs.protect"] {
        let rule = rule_of(id).unwrap();
        assert_eq!(rule.class, Class::Critical, "{id}");
        assert!(rule.changes_tisty, "{id}");
    }
    assert_eq!(TABLE.iter().filter(|one| one.changes_tisty).count(), 2);
}

#[test]
fn classes_grow_from_minimal_to_critical() {
    assert!(Class::Minimal < Class::Medium);
    assert!(Class::Medium < Class::Risky);
    assert!(Class::Risky < Class::Critical);
}

#[test]
fn a_class_name_reads_back_to_the_same_class() {
    for class in [Class::Minimal, Class::Medium, Class::Risky, Class::Critical] {
        assert_eq!(Class::named(class.name()), Some(class));
    }
}

#[test]
fn a_word_that_is_not_a_class_name_reads_as_none() {
    assert_eq!(Class::named("opcional"), None);
    assert_eq!(Class::named("Minimal"), None);
}

#[test]
fn the_ui_permissions_are_minimal_and_take_no_narrowing() {
    for id in ["ui.commands", "ui.views", "ui.bars", "ui.blocks", "ui.open"] {
        let rule = rule_of(id).unwrap_or_else(|| panic!("{id} is not in the table"));
        assert_eq!(rule.class, Class::Minimal, "{id}");
        assert_eq!(rule.narrowing, Narrowing::Nothing, "{id}");
        assert!(!rule.optional_only, "{id}");
        assert!(!rule.changes_tisty, "{id}");
    }
}
