use std::collections::BTreeMap;

use super::*;
use crate::api::SERVED;
use crate::manifest::Reach;
use crate::permission::{Class, TABLE};
use crate::record::Grant;
use crate::trust::Provenance;

const PROVENANCES: [Provenance; 4] = [
    Provenance::Loose,
    Provenance::Listed,
    Provenance::Reviewed,
    Provenance::ReviewedToChangeTisty,
];

fn reach_of(id: &str) -> Reach {
    match id {
        "network" => Reach::Hosts(vec!["example.com".to_owned()]),
        "events.hear" => Reach::Event("tasks".to_owned()),
        _ => Reach::Everything,
    }
}

fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: reach_of(id),
        within: None,
    }
}

fn record(id: &str, provenance: Provenance, granted: &[&str]) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Plugin".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "print".to_owned(),
        provenance,
        declared: granted.iter().map(|one| grant(one)).collect(),
        granted: granted.iter().map(|one| grant(one)).collect(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
    }
}

fn everything() -> Vec<&'static str> {
    TABLE.iter().map(|rule| rule.id).collect()
}

#[test]
fn no_approved_surface_is_ever_changeable_whatever_the_provenance_and_grants() {
    let all = everything();
    for provenance in PROVENANCES {
        for id in ["agentes", "kanban-board"] {
            let installed = record(id, provenance, &all);
            for approved in APPROVED {
                assert!(
                    !may_change(&installed, SERVED, Part::Approved(*approved)),
                    "{approved:?} changeable by {id} at {provenance:?}"
                );
            }
        }
    }
}

#[test]
fn approved_lists_every_surface_exactly_once() {
    let covered = |one: Approved| match one {
        Approved::PermissionsDialog
        | Approved::Installing
        | Approved::PluginsSettings
        | Approved::SealCheck
        | Approved::About
        | Approved::Privacy
        | Approved::AgentsConnection
        | Approved::NetworkApproved
        | Approved::LinkedTargets
        | Approved::LinkedWrite
        | Approved::ProcessYes
        | Approved::FolderGuard => 1,
    };
    let mut seen = APPROVED.to_vec();
    seen.sort();
    seen.dedup();

    assert_eq!(seen.len(), APPROVED.len());
    assert_eq!(APPROVED.iter().map(|one| covered(*one)).sum::<usize>(), 12);
    assert_eq!(APPROVED.len(), 12);
}

#[test]
fn the_editor_is_changeable_only_by_reviewed_plugins_that_were_granted_it() {
    for provenance in PROVENANCES {
        let with = record("kanban-board", provenance, &[EDITOR]);
        let without = record("kanban-board", provenance, &["store.own"]);
        let reviewed = provenance >= Provenance::Reviewed;

        assert_eq!(
            may_change(&with, SERVED, Part::Editor),
            reviewed,
            "{provenance:?}"
        );
        assert!(
            !may_change(&without, SERVED, Part::Editor),
            "{provenance:?}"
        );
    }
}

#[test]
fn tisty_is_changeable_only_by_a_plugin_reviewed_to_change_tisty_that_was_granted_it() {
    for provenance in PROVENANCES {
        let with = record("kanban-board", provenance, &[CHANGE_TISTY]);
        let without = record("kanban-board", provenance, &everything_but(CHANGE_TISTY));

        assert_eq!(
            may_change(&with, SERVED, Part::Tisty),
            provenance == Provenance::ReviewedToChangeTisty,
            "{provenance:?}"
        );
        assert!(!may_change(&without, SERVED, Part::Tisty), "{provenance:?}");
    }
}

fn everything_but(id: &str) -> Vec<&'static str> {
    TABLE
        .iter()
        .map(|rule| rule.id)
        .filter(|one| *one != id)
        .collect()
}

#[test]
fn a_grant_over_the_ceiling_does_not_let_a_plugin_change_the_editor_or_tisty() {
    let loose = record("kanban-board", Provenance::Loose, &[EDITOR, CHANGE_TISTY]);
    let reviewed = record(
        "kanban-board",
        Provenance::Reviewed,
        &[EDITOR, CHANGE_TISTY],
    );

    assert!(!may_change(&loose, SERVED, Part::Editor));
    assert!(!may_change(&loose, SERVED, Part::Tisty));
    assert!(may_change(&reviewed, SERVED, Part::Editor));
    assert!(!may_change(&reviewed, SERVED, Part::Tisty));
}

#[test]
fn a_rule_that_changes_tisty_is_allowed_only_when_reviewed_to_change_tisty() {
    for rule in TABLE.iter().filter(|rule| rule.changes_tisty) {
        for provenance in PROVENANCES {
            assert_eq!(
                provenance.allows(rule),
                provenance == Provenance::ReviewedToChangeTisty,
                "{} at {provenance:?}",
                rule.id
            );
        }
    }
}

#[test]
fn every_critical_rule_is_allowed_from_reviewed_up_and_never_to_listed_or_loose() {
    let critical: Vec<_> = TABLE
        .iter()
        .filter(|rule| rule.class == Class::Critical && !rule.changes_tisty)
        .collect();

    assert!(critical.iter().any(|rule| rule.id == EDITOR));
    for rule in critical {
        for provenance in PROVENANCES {
            assert_eq!(
                provenance.allows(rule),
                provenance >= Provenance::Reviewed,
                "{} at {provenance:?}",
                rule.id
            );
        }
    }
}

#[test]
fn a_plugin_on_an_api_major_tisty_no_longer_serves_changes_nothing() {
    let mut installed = record(
        "kanban-board",
        Provenance::ReviewedToChangeTisty,
        &everything(),
    );
    installed.api = "9.0.0".to_owned();

    assert!(!may_change(&installed, SERVED, Part::Editor));
    assert!(!may_change(&installed, SERVED, Part::Tisty));
}

#[test]
fn the_linked_dialogs_are_approved_surfaces_no_seal_or_grant_changes() {
    let all = everything();
    for one in [
        Approved::LinkedTargets,
        Approved::LinkedWrite,
        Approved::ProcessYes,
        Approved::FolderGuard,
    ] {
        assert!(APPROVED.contains(&one), "{one:?}");
        for provenance in PROVENANCES {
            let installed = record("agentes", provenance, &all);
            assert!(
                !may_change(&installed, SERVED, Part::Approved(one)),
                "{one:?} changeable at {provenance:?}"
            );
        }
    }
}
