use std::collections::BTreeMap;

use super::*;
use crate::permission::{Class, TABLE};
use crate::record::Grant;
use crate::trust::Provenance;

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn holding(granted: Vec<Grant>) -> Installed {
    Installed {
        id: "kanban-board".to_owned(),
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

fn folders(names: &[&str]) -> Vec<String> {
    names.iter().map(|one| (*one).to_owned()).collect()
}

#[test]
fn every_method_is_found_by_its_name() {
    for (name, method) in METHODS {
        assert_eq!(Method::named(name), Some(*method));
    }
    assert_eq!(Method::named("tasks.list"), Some(Method::TasksList));
    assert_eq!(Method::named("tasks.get"), Some(Method::TasksGet));
    assert_eq!(Method::named("docs.list"), Some(Method::DocsList));
    assert_eq!(Method::named("docs.read"), Some(Method::DocsRead));
    assert_eq!(Method::named("links.network"), Some(Method::LinksNetwork));
    assert_eq!(Method::named("links.card"), Some(Method::LinksCard));
}

#[test]
fn a_name_that_is_not_a_method_is_not_found() {
    assert_eq!(Method::named("tasks.write"), None);
    assert_eq!(Method::named("Tasks.List"), None);
    assert_eq!(Method::named(""), None);
}

#[test]
fn a_method_asks_for_the_permission_of_what_it_reads() {
    assert_eq!(Method::TasksList.permission(), "tasks.read");
    assert_eq!(Method::TasksGet.permission(), "tasks.read");
    assert_eq!(Method::DocsList.permission(), "docs.read");
    assert_eq!(Method::DocsRead.permission(), "docs.read");
    assert_eq!(Method::LinksNetwork.permission(), "links.read");
    assert_eq!(Method::LinksCard.permission(), "links.read");
}

#[test]
fn links_read_is_served_and_no_longer_waiting() {
    assert!(!NOT_YET.contains(&"links.read"));
    assert!(METHODS.iter().any(|(name, _)| *name == "links.network"));
    assert!(METHODS.iter().any(|(name, _)| *name == "links.card"));
}

#[test]
fn a_grant_for_everything_reaches_any_task_and_any_doc() {
    let one = holding(vec![
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ]);
    assert!(reaches(&one, "tasks.read", Target::Task { list: None }));
    assert!(reaches(
        &one,
        "tasks.read",
        Target::Task { list: Some("L1") }
    ));
    assert!(reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &[],
            held_back: false,
            diary: false
        }
    ));
}

#[test]
fn a_grant_for_a_list_reaches_only_tasks_in_that_list() {
    let one = holding(vec![grant("tasks.read", Reach::List("L1".to_owned()))]);
    assert!(reaches(
        &one,
        "tasks.read",
        Target::Task { list: Some("L1") }
    ));
    assert!(!reaches(
        &one,
        "tasks.read",
        Target::Task { list: Some("L2") }
    ));
}

#[test]
fn a_grant_for_a_list_does_not_reach_a_task_without_one() {
    let one = holding(vec![grant("tasks.read", Reach::List("L1".to_owned()))]);
    assert!(!reaches(&one, "tasks.read", Target::Task { list: None }));
}

#[test]
fn a_grant_for_a_folder_reaches_a_doc_anywhere_under_it() {
    let one = holding(vec![grant("docs.read", Reach::Folder("A".to_owned()))]);
    let chain = folders(&["C", "B", "A"]);
    assert!(reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            held_back: false,
            diary: false
        }
    ));
}

#[test]
fn a_grant_for_a_folder_does_not_reach_a_doc_outside_it() {
    let one = holding(vec![grant("docs.read", Reach::Folder("A".to_owned()))]);
    let chain = folders(&["C", "B"]);
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            held_back: false,
            diary: false
        }
    ));
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &[],
            held_back: false,
            diary: false
        }
    ));
}

#[test]
fn a_folder_grant_never_reaches_a_task_nor_a_list_grant_a_doc() {
    let by_folder = holding(vec![grant("tasks.read", Reach::Folder("A".to_owned()))]);
    assert!(!reaches(
        &by_folder,
        "tasks.read",
        Target::Task { list: Some("A") }
    ));
    let by_list = holding(vec![grant("docs.read", Reach::List("A".to_owned()))]);
    let chain = folders(&["A"]);
    assert!(!reaches(
        &by_list,
        "docs.read",
        Target::Doc {
            folders: &chain,
            held_back: false,
            diary: false
        }
    ));
}

#[test]
fn a_grant_for_another_permission_reaches_nothing() {
    let one = holding(vec![grant("docs.read", Reach::Everything)]);
    assert!(!reaches(&one, "tasks.read", Target::Task { list: None }));
    let none = holding(Vec::new());
    assert!(!reaches(&none, "tasks.read", Target::Task { list: None }));
}

#[test]
fn a_held_back_doc_needs_the_locked_grant_besides_its_reach() {
    let chain = folders(&["A"]);
    let held = Target::Doc {
        folders: &chain,
        held_back: true,
        diary: false,
    };
    let without = holding(vec![grant("docs.read", Reach::Everything)]);
    assert!(!reaches(&without, "docs.read", held));
    let with = holding(vec![
        grant("docs.read", Reach::Everything),
        grant(LOCKED, Reach::Everything),
    ]);
    assert!(reaches(&with, "docs.read", held));
}

#[test]
fn the_locked_grant_alone_reaches_nothing() {
    let chain = folders(&["A"]);
    let one = holding(vec![grant(LOCKED, Reach::Everything)]);
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            held_back: true,
            diary: false
        }
    ));
}

#[test]
fn the_locked_grant_does_not_widen_the_reach_of_the_folder() {
    let chain = folders(&["B"]);
    let one = holding(vec![
        grant("docs.read", Reach::Folder("A".to_owned())),
        grant(LOCKED, Reach::Everything),
    ]);
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            held_back: true,
            diary: false
        }
    ));
}

#[test]
fn every_permission_below_critical_has_a_place() {
    let served: Vec<&str> = METHODS
        .iter()
        .map(|(_, method)| method.permission())
        .collect();
    let missing: Vec<&str> = TABLE
        .iter()
        .filter(|rule| rule.class != Class::Critical)
        .map(|rule| rule.id)
        .filter(|id| {
            !served.contains(id)
                && *id != LOCKED
                && !NOT_YET.contains(id)
                && !IN_WINDOW.contains(id)
                && !ELSEWHERE.contains(id)
        })
        .collect();
    assert!(missing.is_empty(), "left without a place: {missing:?}");
}

#[test]
fn nothing_served_or_waiting_is_missing_from_the_table() {
    let known = |id: &str| TABLE.iter().any(|rule| rule.id == id);
    let unknown: Vec<&str> = METHODS
        .iter()
        .map(|(_, method)| method.permission())
        .chain(NOT_YET.iter().copied())
        .chain(IN_WINDOW.iter().copied())
        .chain(ELSEWHERE.iter().copied())
        .chain([LOCKED])
        .filter(|id| !known(id))
        .collect();
    assert!(unknown.is_empty(), "not in the table: {unknown:?}");
}

#[test]
fn each_permission_has_one_place_only() {
    let places: Vec<&str> = METHODS
        .iter()
        .map(|(_, method)| method.permission())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .chain(NOT_YET.iter().copied())
        .chain(IN_WINDOW.iter().copied())
        .chain(ELSEWHERE.iter().copied())
        .chain([LOCKED])
        .collect();
    let mut twice: Vec<&str> = places
        .iter()
        .copied()
        .filter(|id| places.iter().filter(|one| *one == id).count() > 1)
        .collect();
    twice.dedup();
    assert!(twice.is_empty(), "in more than one place: {twice:?}");
}

#[test]
fn events_and_guides_wait_no_longer() {
    for id in ["events.hear", "mcp.guide"] {
        assert!(ELSEWHERE.contains(&id), "{id}");
        assert!(!NOT_YET.contains(&id), "{id}");
    }
    assert!(NOT_YET.contains(&"share.provider"));
}

#[test]
fn a_permission_is_not_both_served_and_waiting() {
    for (_, method) in METHODS {
        assert!(!NOT_YET.contains(&method.permission()));
    }
    assert!(!NOT_YET.contains(&LOCKED));
}

#[test]
fn only_a_locked_grant_unlocks() {
    assert!(unlocks(&holding(vec![grant(LOCKED, Reach::Everything)])));
    assert!(!unlocks(&holding(vec![grant(
        "docs.read",
        Reach::Everything
    )])));
    assert!(!unlocks(&holding(Vec::new())));
}

fn chosen(id: &str, within: &str) -> Grant {
    Grant {
        within: Some(within.to_owned()),
        ..grant(id, Reach::Everything)
    }
}

fn diary_doc(chain: &[String]) -> Target<'_> {
    Target::Doc {
        folders: chain,
        held_back: false,
        diary: true,
    }
}

#[test]
fn a_list_the_person_chose_narrows_a_grant_declared_for_everything() {
    let record = holding(vec![chosen("tasks.read", "L1")]);

    assert!(reaches(
        &record,
        "tasks.read",
        Target::Task { list: Some("L1") }
    ));
    assert!(!reaches(
        &record,
        "tasks.read",
        Target::Task { list: Some("L2") }
    ));
    assert!(!reaches(&record, "tasks.read", Target::Task { list: None }));
}

#[test]
fn a_folder_the_person_chose_reaches_its_subfolders_and_nothing_else() {
    let record = holding(vec![chosen("docs.read", "F1")]);
    let under = folders(&["F2", "F1"]);
    let beside = folders(&["F3"]);

    let doc = |folders| Target::Doc {
        folders,
        held_back: false,
        diary: false,
    };
    assert!(reaches(&record, "docs.read", doc(&under)));
    assert!(!reaches(&record, "docs.read", doc(&beside)));
}

#[test]
fn the_chosen_list_wins_over_the_list_the_plugin_suggested() {
    let suggested = Grant {
        within: Some("L1".to_owned()),
        ..grant("tasks.read", Reach::List("Inbox".to_owned()))
    };
    let record = holding(vec![suggested]);

    assert!(reaches(
        &record,
        "tasks.read",
        Target::Task { list: Some("L1") }
    ));
    assert!(!reaches(
        &record,
        "tasks.read",
        Target::Task {
            list: Some("Inbox")
        }
    ));
}

#[test]
fn a_grant_for_everything_does_not_reach_a_diary_doc() {
    let one = holding(vec![grant("docs.read", Reach::Everything)]);
    assert!(!reaches(&one, "docs.read", diary_doc(&[])));
}

#[test]
fn a_grant_for_a_folder_holding_the_diary_does_not_reach_it() {
    let one = holding(vec![grant("docs.read", Reach::Folder("A".to_owned()))]);
    let chain = folders(&["A"]);
    assert!(!reaches(&one, "docs.read", diary_doc(&chain)));
}

#[test]
fn a_grant_for_the_diary_reaches_a_diary_doc_wherever_it_sits() {
    let one = holding(vec![grant("docs.read", Reach::Diary)]);
    let chain = folders(&["B", "A"]);
    assert!(reaches(&one, "docs.read", diary_doc(&chain)));
    assert!(reaches(&one, "docs.read", diary_doc(&[])));
}

#[test]
fn a_grant_for_the_diary_reaches_no_doc_outside_it_and_no_task() {
    let one = holding(vec![
        grant("docs.read", Reach::Diary),
        grant("tasks.read", Reach::Diary),
    ]);
    let chain = folders(&["A"]);
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            held_back: false,
            diary: false
        }
    ));
    assert!(!reaches(&one, "tasks.read", Target::Task { list: None }));
    assert!(!reaches(
        &one,
        "tasks.read",
        Target::Task { list: Some("A") }
    ));
}

#[test]
fn a_held_back_diary_doc_needs_the_locked_grant_besides_the_diary_reach() {
    let held = Target::Doc {
        folders: &[],
        held_back: true,
        diary: true,
    };
    let without = holding(vec![grant("docs.read", Reach::Diary)]);
    assert!(!reaches(&without, "docs.read", held));
    let with = holding(vec![
        grant("docs.read", Reach::Diary),
        grant(LOCKED, Reach::Everything),
    ]);
    assert!(reaches(&with, "docs.read", held));
}

#[test]
fn every_method_has_exactly_one_name_and_each_name_maps_back_to_it() {
    let all = [
        Method::TasksList,
        Method::TasksGet,
        Method::DocsList,
        Method::DocsRead,
        Method::LinksNetwork,
        Method::LinksCard,
        Method::StoreGet,
        Method::StoreSet,
        Method::StoreDelete,
        Method::StoreKeys,
        Method::WslList,
    ];
    for method in all {
        let names: Vec<&str> = METHODS
            .iter()
            .filter(|(_, one)| *one == method)
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(names.len(), 1, "{method:?}");
        assert_eq!(Method::named(names[0]), Some(method));
    }
    assert_eq!(METHODS.len(), all.len());
}

#[test]
fn the_store_methods_ask_for_store_own_and_it_is_no_longer_waiting() {
    for name in ["store.get", "store.set", "store.delete", "store.keys"] {
        let method = Method::named(name).unwrap();
        assert_eq!(method.permission(), "store.own", "{name}");
    }
    assert!(!NOT_YET.contains(&"store.own"));
}

#[test]
fn a_plugin_holds_only_the_permissions_granted_to_it() {
    let one = holding(vec![grant("store.own", Reach::Everything)]);

    assert!(holds(&one, "store.own"));
    assert!(!holds(&one, "docs.read"));
    assert!(!holds(&holding(Vec::new()), "store.own"));
}

#[test]
fn a_grant_above_what_its_provenance_allows_is_not_held() {
    let one = holding(vec![
        grant("store.own", Reach::Everything),
        grant("sync.linked", Reach::Everything),
        grant("not.a.permission", Reach::Everything),
    ]);

    assert!(holds(&one, "store.own"));
    assert!(!holds(&one, "sync.linked"));
    assert!(!holds(&one, "not.a.permission"));
}

#[test]
fn the_wsl_list_is_named_served_and_asks_for_platform_wsl() {
    assert_eq!(Method::named("platform.wsl.list"), Some(Method::WslList));
    assert!(METHODS.iter().any(|(name, _)| *name == "platform.wsl.list"));
    assert_eq!(Method::WslList.permission(), "platform.wsl");
}

#[test]
fn a_permission_is_held_when_granted_within_the_ceiling() {
    let mut one = holding(vec![grant("platform.wsl", Reach::Everything)]);
    one.provenance = Provenance::Reviewed;
    assert!(holds(&one, "platform.wsl"));
}

#[test]
fn a_permission_not_granted_is_not_held() {
    let one = holding(vec![grant("tasks.read", Reach::Everything)]);
    assert!(!holds(&one, "platform.wsl"));
    assert!(!holds(&holding(Vec::new()), "platform.wsl"));
}

#[test]
fn a_permission_granted_above_the_ceiling_is_not_held() {
    let one = holding(vec![grant("platform.wsl", Reach::Everything)]);
    assert!(!holds(&one, "platform.wsl"));
}

#[test]
fn a_folder_the_person_chose_never_reaches_the_diary_inside_it() {
    let record = holding(vec![chosen("docs.read", "F1")]);
    let chain = folders(&["F1"]);

    assert!(!reaches(&record, "docs.read", diary_doc(&chain)));
}
