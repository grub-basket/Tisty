use std::collections::BTreeMap;

use super::*;
use serde_json::json;
use tisty_core::Op;
use tisty_core::event::{DeviceId, DocAdd, Event, FolderAdd, ListAdd, TaskAdd};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

fn apply(state: &mut State, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(1).unwrap(),
        op,
    ));
}

fn list(state: &mut State) -> Ulid {
    let id = Ulid::generate();
    let d = ListAdd {
        name: "Casa".into(),
        order: "a0".into(),
        color: None,
    };
    apply(state, Op::ListAdd { id, d });
    id
}

fn task(state: &mut State, title: &str, list: Option<Ulid>) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new(title, "a0");
    d.list = list;
    apply(state, Op::TaskAdd { id, d });
    id
}

fn folder(state: &mut State, parent: Option<Ulid>) -> Ulid {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: "F".into(),
        order: "a0".into(),
        parent,
        icon: None,
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn doc_with(
    state: &mut State,
    docs: &Path,
    body: &str,
    folder: Option<Ulid>,
    page_of: Option<Ulid>,
    task_of: Option<TaskId>,
) -> Ulid {
    let id = Ulid::generate();
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(docs.join(format!("{file}.md")), body).unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: None,
        file,
        order: "a0".into(),
        folder,
        page_of,
        task_of,
        edited: None,
    };
    apply(state, Op::DocAdd { id, d });
    id
}

fn doc(state: &mut State, docs: &Path, body: &str, folder: Option<Ulid>) -> Ulid {
    doc_with(state, docs, body, folder, None, None)
}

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

fn everything() -> Installed {
    holding(vec![
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ])
}

fn unlocked() -> Installed {
    holding(vec![
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("docs.locked", Reach::Everything),
    ])
}

fn room() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn ids(value: &Value) -> Vec<String> {
    let mut out: Vec<String> = value
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_owned())
        .collect();
    out.sort();
    out
}

fn sorted(mut ids: Vec<String>) -> Vec<String> {
    ids.sort();
    ids
}

fn ask(
    state: &State,
    docs: &Path,
    record: &Installed,
    method: Method,
    args: Value,
) -> Result<Value, Refused> {
    answer(state, docs, record, method, &args)
}

#[test]
fn tasks_list_brings_only_open_tasks_in_reach() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let in_home = task(&mut state, "Home", Some(home));
    let in_work = task(&mut state, "Work", Some(work));
    let loose = task(&mut state, "Loose", None);
    let done = task(&mut state, "Done", Some(home));
    let dropped = task(&mut state, "Dropped", Some(home));
    apply(
        &mut state,
        Op::TaskDone {
            id: done,
            filled: false,
        },
    );
    apply(&mut state, Op::TaskDrop { id: dropped });

    let all = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksList,
        json!({}),
    )
    .unwrap();
    assert_eq!(
        ids(&all),
        sorted(vec![
            in_home.to_string(),
            in_work.to_string(),
            loose.to_string()
        ])
    );

    let only_home = holding(vec![grant("tasks.read", Reach::List(home.to_string()))]);
    let some = ask(&state, tmp.path(), &only_home, Method::TasksList, json!({})).unwrap();
    assert_eq!(ids(&some), vec![in_home.to_string()]);
}

#[test]
fn tasks_list_narrows_to_the_list_asked_for() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let in_home = task(&mut state, "Home", Some(home));
    task(&mut state, "Work", Some(work));

    let found = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksList,
        json!({"list": home.to_string()}),
    )
    .unwrap();
    assert_eq!(ids(&found), vec![in_home.to_string()]);
    assert_eq!(found[0]["title"], "Home");
    assert_eq!(found[0]["done"], false);
    assert_eq!(found[0]["list"], home.to_string());
}

#[test]
fn asking_for_a_list_outside_the_reach_brings_nothing() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    task(&mut state, "Work", Some(work));
    let only_home = holding(vec![grant("tasks.read", Reach::List(home.to_string()))]);

    let found = ask(
        &state,
        tmp.path(),
        &only_home,
        Method::TasksList,
        json!({"list": work.to_string()}),
    )
    .unwrap();
    assert!(found.as_array().unwrap().is_empty());
}

#[test]
fn a_list_argument_that_is_not_text_is_invalid() {
    let tmp = room();
    let state = State::default();
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::TasksList,
            json!({"list": 3})
        ),
        Err(Refused::Invalid)
    );
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsList,
            json!({"folder": ["a"]})
        ),
        Err(Refused::Invalid)
    );
}

#[test]
fn tasks_get_denies_a_task_outside_the_reach() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let id = task(&mut state, "Work", Some(work));
    let only_home = holding(vec![grant("tasks.read", Reach::List(home.to_string()))]);

    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &only_home,
            Method::TasksGet,
            json!({"id": id.to_string()})
        ),
        Err(Refused::Denied)
    );
}

#[test]
fn tasks_get_denies_a_dropped_task_and_an_unknown_one() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Gone", None);
    apply(&mut state, Op::TaskDrop { id });

    for asked in [id, Ulid::generate()] {
        assert_eq!(
            ask(
                &state,
                tmp.path(),
                &everything(),
                Method::TasksGet,
                json!({"id": asked.to_string()})
            ),
            Err(Refused::Denied)
        );
    }
}

#[test]
fn tasks_get_with_a_bad_or_missing_id_is_invalid() {
    let tmp = room();
    let state = State::default();
    for args in [json!({}), json!({"id": "nope"}), json!({"id": 7})] {
        assert_eq!(
            ask(&state, tmp.path(), &everything(), Method::TasksGet, args),
            Err(Refused::Invalid)
        );
    }
}

#[test]
fn tasks_get_brings_the_task_without_a_page_when_it_has_none() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Plain", None);

    let got = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksGet,
        json!({"id": id.to_string()}),
    )
    .unwrap();
    assert_eq!(got["id"], id.to_string());
    assert_eq!(got["title"], "Plain");
    assert!(got["page"].is_null());
    assert!(got["steps"].as_array().unwrap().is_empty());
}

#[test]
fn tasks_get_includes_the_page_of_the_task() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Moving", None);
    doc_with(
        &mut state,
        tmp.path(),
        "# Moving\n\nbox it\n",
        None,
        None,
        Some(id),
    );

    let got = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksGet,
        json!({"id": id.to_string()}),
    )
    .unwrap();
    assert_eq!(got["page"]["text"], "# Moving\n\nbox it\n");
    assert_eq!(got["page"]["cut"], false);
}

#[test]
fn a_locked_task_page_is_left_out_unless_docs_locked_is_granted() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Moving", None);
    let page = doc_with(&mut state, tmp.path(), "secret", None, None, Some(id));
    apply(&mut state, Op::DocLock { id: page });
    let args = json!({"id": id.to_string()});

    let without = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksGet,
        args.clone(),
    )
    .unwrap();
    assert!(without["page"].is_null());
    assert_eq!(without["title"], "Moving");

    let with = ask(&state, tmp.path(), &unlocked(), Method::TasksGet, args).unwrap();
    assert_eq!(with["page"]["text"], "secret");
}

#[test]
fn docs_list_follows_the_folder_reach_into_subfolders() {
    let tmp = room();
    let mut state = State::default();
    let top = folder(&mut state, None);
    let sub = folder(&mut state, Some(top));
    let other = folder(&mut state, None);
    let in_top = doc(&mut state, tmp.path(), "a", Some(top));
    let in_sub = doc(&mut state, tmp.path(), "b", Some(sub));
    doc(&mut state, tmp.path(), "c", Some(other));
    doc(&mut state, tmp.path(), "d", None);
    let only_top = holding(vec![grant("docs.read", Reach::Folder(top.to_string()))]);

    let found = ask(&state, tmp.path(), &only_top, Method::DocsList, json!({})).unwrap();
    assert_eq!(
        ids(&found),
        sorted(vec![in_top.to_string(), in_sub.to_string()])
    );

    let narrowed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({"folder": sub.to_string()}),
    )
    .unwrap();
    assert_eq!(ids(&narrowed), vec![in_sub.to_string()]);
}

#[test]
fn docs_list_hides_locked_and_archived_docs_without_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let open = doc(&mut state, tmp.path(), "a", None);
    let locked = doc(&mut state, tmp.path(), "b", None);
    let archived = doc(&mut state, tmp.path(), "c", None);
    apply(&mut state, Op::DocLock { id: locked });
    apply(&mut state, Op::DocArchive { id: archived });

    let without = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(ids(&without), vec![open.to_string()]);

    let with = ask(&state, tmp.path(), &unlocked(), Method::DocsList, json!({})).unwrap();
    assert_eq!(
        ids(&with),
        sorted(vec![
            open.to_string(),
            locked.to_string(),
            archived.to_string()
        ])
    );
}

#[test]
fn a_page_of_a_locked_doc_is_hidden_without_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let up = doc(&mut state, tmp.path(), "up", None);
    let page = doc_with(&mut state, tmp.path(), "page", None, Some(up), None);
    apply(&mut state, Op::DocLock { id: up });
    let args = json!({"id": page.to_string()});

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert!(!ids(&listed).contains(&page.to_string()));
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsRead,
            args.clone()
        ),
        Err(Refused::Denied)
    );
    assert!(ask(&state, tmp.path(), &unlocked(), Method::DocsRead, args).is_ok());
}

#[test]
fn a_doc_in_an_archived_folder_is_hidden_without_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let shelf = folder(&mut state, None);
    let inside = doc(&mut state, tmp.path(), "inside", Some(shelf));
    apply(&mut state, Op::FolderArchive { id: shelf });
    let args = json!({"id": inside.to_string()});

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert!(listed.as_array().unwrap().is_empty());
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsRead,
            args.clone()
        ),
        Err(Refused::Denied)
    );
    let with = ask(&state, tmp.path(), &unlocked(), Method::DocsRead, args).unwrap();
    assert_eq!(with["body"]["text"], "inside");
}

#[test]
fn docs_read_returns_the_body_and_the_card() {
    let tmp = room();
    let mut state = State::default();
    let top = folder(&mut state, None);
    let id = doc(&mut state, tmp.path(), "# Hi\n\nthere\n", Some(top));

    let got = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsRead,
        json!({"id": id.to_string()}),
    )
    .unwrap();
    assert_eq!(got["id"], id.to_string());
    assert_eq!(got["folder"], top.to_string());
    assert_eq!(got["body"]["text"], "# Hi\n\nthere\n");
    assert_eq!(got["body"]["cut"], false);
}

#[test]
fn docs_read_cuts_a_body_past_the_longest() {
    let tmp = room();
    let mut state = State::default();
    let exact = doc(&mut state, tmp.path(), &"a".repeat(LONGEST_BODY), None);
    let over = doc(&mut state, tmp.path(), &"b".repeat(LONGEST_BODY + 5), None);

    let whole = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsRead,
        json!({"id": exact.to_string()}),
    )
    .unwrap();
    assert_eq!(whole["body"]["cut"], false);

    let short = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsRead,
        json!({"id": over.to_string()}),
    )
    .unwrap();
    assert_eq!(short["body"]["cut"], true);
    assert_eq!(
        short["body"]["text"].as_str().unwrap().chars().count(),
        LONGEST_BODY
    );
}

#[test]
fn docs_read_outside_the_reach_or_unknown_is_denied_and_a_bad_id_invalid() {
    let tmp = room();
    let mut state = State::default();
    let top = folder(&mut state, None);
    let other = folder(&mut state, None);
    let id = doc(&mut state, tmp.path(), "x", Some(other));
    let only_top = holding(vec![grant("docs.read", Reach::Folder(top.to_string()))]);

    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &only_top,
            Method::DocsRead,
            json!({"id": id.to_string()})
        ),
        Err(Refused::Denied)
    );
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsRead,
            json!({"id": Ulid::generate().to_string()})
        ),
        Err(Refused::Denied)
    );
    for args in [json!({}), json!({"id": "nope"}), json!({"id": 1})] {
        assert_eq!(
            ask(&state, tmp.path(), &everything(), Method::DocsRead, args),
            Err(Refused::Invalid)
        );
    }
}

#[test]
fn a_record_that_is_not_ready_is_not_opened() {
    let approved = Approved::default();
    let mut stale = everything();
    stale.api = "2.0.0".to_owned();
    assert!(!approved.open(stale));
    assert!(approved.record("kanban-board").is_none());
    let mut garbled = everything();
    garbled.api = "garbage".to_owned();
    assert!(!approved.open(garbled));
}

#[test]
fn a_ready_record_is_opened_and_closing_removes_it() {
    let approved = Approved::default();
    assert!(approved.open(everything()));
    assert_eq!(approved.record("kanban-board"), Some(everything()));
    approved.close("kanban-board");
    assert!(approved.record("kanban-board").is_none());
    approved.close("kanban-board");
}

#[test]
fn keep_holds_only_what_it_was_last_given_and_ready() {
    let approved = Approved::default();
    let mut other = everything();
    other.id = "other-board".to_owned();
    approved.keep([everything()]);
    approved.keep([other.clone()]);
    assert!(approved.record("kanban-board").is_none());
    assert_eq!(approved.record("other-board"), Some(other.clone()));
    let mut stale = other;
    stale.api = "2.0.0".to_owned();
    approved.keep([stale]);
    assert!(approved.record("other-board").is_none());
}

#[test]
fn refusals_carry_their_code() {
    assert_eq!(Refused::Unknown.code(), "unknown");
    assert_eq!(Refused::Denied.code(), "denied");
    assert_eq!(Refused::Invalid.code(), "invalid");
}

#[test]
fn folders_up_walks_to_the_root_and_stops_on_a_missing_parent() {
    let mut state = State::default();
    let top = folder(&mut state, None);
    let sub = folder(&mut state, Some(top));
    assert_eq!(
        folders_up(&state, Some(sub)),
        vec![sub.to_string(), top.to_string()]
    );
    assert!(folders_up(&state, None).is_empty());
}

fn links_only() -> Installed {
    holding(vec![grant("links.read", Reach::Everything)])
}

fn seen_file(state: &State, id: Ulid) -> String {
    state.docs[&id].file.clone()
}

#[test]
fn sight_with_links_read_alone_shows_no_task_and_no_document() {
    let tmp = room();
    let mut state = State::default();
    let one = task(&mut state, "Moving", None);
    let page = doc(&mut state, tmp.path(), "# Plans", None);

    let seen = sight(&state, &links_only());

    assert!(!seen.shows(&one.to_string()));
    assert!(!seen.shows(&seen_file(&state, page)));
}

#[test]
fn sight_shows_what_the_list_and_folder_reach_covers_and_nothing_else() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let in_home = task(&mut state, "Home", Some(home));
    let in_work = task(&mut state, "Work", Some(work));
    let mine = folder(&mut state, None);
    let other = folder(&mut state, None);
    let in_mine = doc(&mut state, tmp.path(), "a", Some(mine));
    let in_other = doc(&mut state, tmp.path(), "b", Some(other));
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List(home.to_string())),
        grant("docs.read", Reach::Folder(mine.to_string())),
    ]);

    let seen = sight(&state, &record);

    assert!(seen.shows(&in_home.to_string()));
    assert!(seen.shows(&seen_file(&state, in_mine)));
    assert!(!seen.shows(&in_work.to_string()));
    assert!(!seen.shows(&seen_file(&state, in_other)));
}

#[test]
fn sight_leaves_out_a_dropped_task_and_a_document_out_of_sight() {
    let tmp = room();
    let mut state = State::default();
    let kept = task(&mut state, "Kept", None);
    let dropped = task(&mut state, "Dropped", None);
    apply(&mut state, Op::TaskDrop { id: dropped });
    let shelf = folder(&mut state, None);
    let archived = doc(&mut state, tmp.path(), "old", Some(shelf));
    apply(&mut state, Op::DocArchive { id: archived });
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ]);

    let seen = sight(&state, &record);

    assert!(seen.shows(&kept.to_string()));
    assert!(!seen.shows(&dropped.to_string()));
    assert!(!seen.shows(&seen_file(&state, archived)));
}

#[test]
fn a_locked_document_and_a_locked_task_page_are_shown_only_with_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let secret = doc(&mut state, tmp.path(), "secret", None);
    apply(&mut state, Op::DocLock { id: secret });
    let owner = task(&mut state, "Moving", None);
    let page = doc_with(&mut state, tmp.path(), "page", None, None, Some(owner));
    apply(&mut state, Op::DocLock { id: page });
    let plain = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ]);
    let opened = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("docs.locked", Reach::Everything),
    ]);

    let without = sight(&state, &plain);
    let with = sight(&state, &opened);

    assert!(!without.shows(&seen_file(&state, secret)));
    assert!(!without.shows(&seen_file(&state, page)));
    assert!(without.shows(&owner.to_string()));
    assert!(with.shows(&seen_file(&state, secret)));
    assert!(with.shows(&seen_file(&state, page)));
}

#[test]
fn an_id_the_state_does_not_know_such_as_a_tag_is_shown_beside_a_shown_node() {
    let state = State::default();

    let seen = sight(&state, &links_only());

    assert!(seen.shows("#home"));
    assert!(seen.shows("attachments/map-1a2b3c4d.png"));
}

#[test]
fn a_task_or_document_the_index_still_holds_but_the_state_lost_is_never_shown() {
    let state = State::default();

    let seen = sight(&state, &links_only());

    assert!(!seen.shows(&Ulid::generate().to_string()));
    assert!(!seen.shows("dev_a-7"));
}

#[test]
fn links_network_with_a_near_that_is_not_text_is_invalid() {
    let tmp = room();
    let state = State::default();

    let got = ask(
        &state,
        tmp.path(),
        &links_only(),
        Method::LinksNetwork,
        json!({"near": 7}),
    );

    assert!(matches!(got, Err(Refused::Invalid)));
}

#[test]
fn links_network_without_a_brain_index_is_null() {
    let tmp = room();
    let state = State::default();

    let got = ask(
        &state,
        tmp.path(),
        &links_only(),
        Method::LinksNetwork,
        json!({}),
    )
    .unwrap();

    assert!(got.is_null());
}

fn lived_in(tmp: &Path) -> (Paths, State, TaskId, TaskId, String, Ulid) {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    let device = tisty_core::DeviceId("dev_a".into());
    let mut store = tisty_core::Store::open(paths.store(), device.clone()).unwrap();
    let home = Ulid::generate();
    let d = ListAdd {
        name: "Casa".into(),
        order: "a0".into(),
        color: None,
    };
    store.append(Op::ListAdd { id: home, d }).unwrap();
    let mut add = |title: &str, tag: &str, list: Option<Ulid>| {
        let id = Ulid::generate();
        let mut d = TaskAdd::new(title, "a0");
        d.tags = vec![tisty_core::model::Tag::new(tag).unwrap()];
        d.list = list;
        store.append(Op::TaskAdd { id, d }).unwrap();
        id
    };
    let reached = add("Reached", "yes", Some(home));
    let outside = add("Outside", "no", None);
    let body = "# Plans\n";
    let made = tisty_core::docs::create(&paths.docs(), &device, body).unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: Some(tisty_core::event::Said::of(body)),
        file: made.id.clone(),
        order: "a0".into(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    let id = Ulid::generate();
    store.append(Op::DocAdd { id, d }).unwrap();
    tisty_core::links::kept_up(&paths, tisty_core::links::Round::Starting).unwrap();
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    (paths, state, reached, outside, made.id, home)
}

#[test]
fn a_real_network_never_shows_a_node_outside_the_reach_and_keeps_the_tag_of_one_in_reach() {
    let tmp = room();
    let (paths, state, reached, outside, plans, home) = lived_in(tmp.path());
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List(home.to_string())),
    ]);

    let got = answer_in(&state, &paths, &record, Method::LinksNetwork, &json!({})).unwrap();

    let named: Vec<&str> = got["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap())
        .collect();
    assert!(named.contains(&reached.to_string().as_str()), "{named:?}");
    assert!(named.contains(&"#yes"), "{named:?}");
    assert!(!named.contains(&outside.to_string().as_str()));
    assert!(!named.contains(&plans.as_str()));
}

struct Walled {
    paths: Paths,
    state: State,
    record: Installed,
    notes: String,
    shared: String,
    secret: String,
    secret_title: &'static str,
    whole: TaskId,
    piece: TaskId,
    parent: TaskId,
}

fn walled(tmp: &Path) -> Walled {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    let device = tisty_core::DeviceId("dev_a".into());
    let mut store = tisty_core::Store::open(paths.store(), device.clone()).unwrap();
    let home = Ulid::generate();
    let d = ListAdd {
        name: "Casa".into(),
        order: "a0".into(),
        color: None,
    };
    store.append(Op::ListAdd { id: home, d }).unwrap();
    let mut folders = Vec::new();
    for _ in 0..2 {
        let id = Ulid::generate();
        let d = FolderAdd {
            name: "F".into(),
            order: "a0".into(),
            parent: None,
            icon: None,
            color: None,
            computer: None,
        };
        store.append(Op::FolderAdd { id, d }).unwrap();
        folders.push(id);
    }
    let (open, shut) = (folders[0], folders[1]);
    let mut add = |title: &str, list: Option<Ulid>, part_of: Option<TaskId>| {
        let id = Ulid::generate();
        let mut d = TaskAdd::new(title, "a0");
        d.list = list;
        d.part_of = part_of;
        store.append(Op::TaskAdd { id, d }).unwrap();
        id
    };
    let parent = add("Hidden parent", None, None);
    let whole = add("Whole", Some(home), Some(parent));
    let piece = add("Hidden piece", None, Some(whole));
    let secret_title = "Hidden plans";
    let mut kept = |body: &str, folder: Ulid| {
        let made = tisty_core::docs::create(&paths.docs(), &device, body).unwrap();
        let d = DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: None,
            said: Some(tisty_core::event::Said::of(body)),
            file: made.id.clone(),
            order: "a0".into(),
            folder: Some(folder),
            page_of: None,
            task_of: None,
            edited: None,
        };
        store
            .append(Op::DocAdd {
                id: Ulid::generate(),
                d,
            })
            .unwrap();
        made.id
    };
    let shared = kept("# Shared ideas\n", open);
    let secret = kept(&format!("# {secret_title}\n"), shut);
    let notes = kept(
        &format!(
            "# Notes\n\n![a](tisty:doc/{shared})\n\n![b](tisty:doc/{secret})\n\nAs [[{secret_title}]] says, call {parent}.\n"
        ),
        open,
    );
    kept(&format!("# Later\n\n![n](tisty:doc/{notes})\n"), shut);
    tisty_core::links::kept_up(&paths, tisty_core::links::Round::Starting).unwrap();
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List(home.to_string())),
        grant("docs.read", Reach::Folder(open.to_string())),
    ]);
    Walled {
        paths,
        state,
        record,
        notes,
        shared,
        secret,
        secret_title,
        whole,
        piece,
        parent,
    }
}

fn card(w: &Walled, id: &str) -> Result<Value, Refused> {
    answer_in(
        &w.state,
        &w.paths,
        &w.record,
        Method::LinksCard,
        &json!({"id": id}),
    )
}

#[test]
fn links_card_without_an_id_or_with_one_that_is_not_text_is_invalid() {
    let tmp = room();
    let state = State::default();

    for args in [json!({}), json!({"id": 7}), json!({"id": null})] {
        let got = ask(&state, tmp.path(), &links_only(), Method::LinksCard, args);
        assert!(matches!(got, Err(Refused::Invalid)));
    }
}

#[test]
fn links_card_on_a_task_or_document_outside_the_reach_is_denied() {
    let tmp = room();
    let w = walled(tmp.path());

    for id in [w.secret.clone(), w.parent.to_string(), w.piece.to_string()] {
        assert!(matches!(card(&w, &id), Err(Refused::Denied)), "{id}");
    }
}

#[test]
fn links_card_on_an_id_the_state_does_not_know_is_denied() {
    let tmp = room();
    let w = walled(tmp.path());

    assert!(matches!(
        card(&w, &Ulid::generate().to_string()),
        Err(Refused::Denied)
    ));
}

#[test]
fn links_card_without_a_brain_index_is_null() {
    let tmp = room();
    let mut state = State::default();
    let one = task(&mut state, "Moving", None);
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
    ]);

    let got = ask(
        &state,
        tmp.path(),
        &record,
        Method::LinksCard,
        json!({"id": one.to_string()}),
    )
    .unwrap();

    assert!(got.is_null());
}

#[test]
fn a_real_document_card_names_what_it_cites_in_reach_and_nothing_outside_it() {
    let tmp = room();
    let w = walled(tmp.path());

    let got = card(&w, &w.notes).unwrap();

    let said = got.to_string();
    assert!(said.contains(&w.shared), "{said}");
    assert!(!said.contains(&w.secret), "{said}");
    assert!(!said.contains(w.secret_title), "{said}");
    assert!(!said.contains(&w.parent.to_string()), "{said}");
    assert!(!said.contains("Hidden parent"), "{said}");
}

#[test]
fn a_real_card_of_a_document_never_names_a_hidden_one_that_cites_it() {
    let tmp = room();
    let w = walled(tmp.path());

    let said = card(&w, &w.shared).unwrap().to_string();

    assert!(said.contains(&w.notes), "{said}");
    assert!(!said.contains(&w.secret), "{said}");
    assert!(!said.contains("Later"), "{said}");
}

#[test]
fn a_real_task_card_does_not_name_a_hidden_task_that_is_its_part_or_parent() {
    let tmp = room();
    let w = walled(tmp.path());

    let got = card(&w, &w.whole.to_string()).unwrap();

    assert_eq!(got["id"], w.whole.to_string());
    let said = got.to_string();
    assert!(!said.contains(&w.parent.to_string()), "{said}");
    assert!(!said.contains("Hidden parent"), "{said}");
    assert!(!said.contains(&w.piece.to_string()), "{said}");
    assert!(!said.contains("Hidden piece"), "{said}");
}

fn diary_book(state: &mut State, docs: &Path, folder: Option<Ulid>) -> Ulid {
    let id = Ulid::generate();
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(docs.join(format!("{file}.md")), "book").unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: Some(tisty_core::event::Said {
            diary: true,
            ..Default::default()
        }),
        file,
        order: "a0".into(),
        folder,
        page_of: None,
        task_of: None,
        edited: None,
    };
    apply(state, Op::DocAdd { id, d });
    id
}

fn diary_only() -> Installed {
    holding(vec![grant("docs.read", Reach::Diary)])
}

#[test]
fn the_diary_is_out_of_docs_read_for_everything_in_list_read_and_sight() {
    let tmp = room();
    let mut state = State::default();
    let ordinary = doc(&mut state, tmp.path(), "plain", None);
    let book = diary_book(&mut state, tmp.path(), None);
    let page = doc_with(&mut state, tmp.path(), "month", None, Some(book), None);

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(ids(&listed), vec![ordinary.to_string()]);
    for hidden in [book, page] {
        assert_eq!(
            ask(
                &state,
                tmp.path(),
                &everything(),
                Method::DocsRead,
                json!({"id": hidden.to_string()})
            ),
            Err(Refused::Denied)
        );
    }
    let seen = sight(&state, &everything());
    assert!(seen.shows(&seen_file(&state, ordinary)));
    assert!(!seen.shows(&seen_file(&state, book)));
    assert!(!seen.shows(&seen_file(&state, page)));
}

#[test]
fn the_diary_reach_brings_only_the_diary_book_and_its_pages() {
    let tmp = room();
    let mut state = State::default();
    let ordinary = doc(&mut state, tmp.path(), "plain", None);
    let book = diary_book(&mut state, tmp.path(), None);
    let page = doc_with(&mut state, tmp.path(), "month", None, Some(book), None);

    let listed = ask(
        &state,
        tmp.path(),
        &diary_only(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(
        ids(&listed),
        sorted(vec![book.to_string(), page.to_string()])
    );
    for shown in [book, page] {
        assert!(
            ask(
                &state,
                tmp.path(),
                &diary_only(),
                Method::DocsRead,
                json!({"id": shown.to_string()})
            )
            .is_ok()
        );
    }
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &diary_only(),
            Method::DocsRead,
            json!({"id": ordinary.to_string()})
        ),
        Err(Refused::Denied)
    );
    let seen = sight(&state, &diary_only());
    assert!(seen.shows(&seen_file(&state, book)));
    assert!(seen.shows(&seen_file(&state, page)));
    assert!(!seen.shows(&seen_file(&state, ordinary)));
}

#[test]
fn a_folder_reach_of_the_folder_holding_the_diary_does_not_see_it() {
    let tmp = room();
    let mut state = State::default();
    let shelf = folder(&mut state, None);
    let ordinary = doc(&mut state, tmp.path(), "plain", Some(shelf));
    let book = diary_book(&mut state, tmp.path(), Some(shelf));
    let page = doc_with(
        &mut state,
        tmp.path(),
        "month",
        Some(shelf),
        Some(book),
        None,
    );
    let by_folder = holding(vec![grant("docs.read", Reach::Folder(shelf.to_string()))]);

    let listed = ask(&state, tmp.path(), &by_folder, Method::DocsList, json!({})).unwrap();
    assert_eq!(ids(&listed), vec![ordinary.to_string()]);
    for hidden in [book, page] {
        assert_eq!(
            ask(
                &state,
                tmp.path(),
                &by_folder,
                Method::DocsRead,
                json!({"id": hidden.to_string()})
            ),
            Err(Refused::Denied)
        );
    }
    let seen = sight(&state, &by_folder);
    assert!(!seen.shows(&seen_file(&state, book)));
    assert!(!seen.shows(&seen_file(&state, page)));
}

struct Diaried {
    paths: Paths,
    state: State,
    notes: String,
    shared: String,
    book: String,
    page: String,
}

fn diaried(tmp: &Path) -> Diaried {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    let device = tisty_core::DeviceId("dev_a".into());
    let mut store = tisty_core::Store::open(paths.store(), device.clone()).unwrap();
    let mut kept = |body: &str, diary: bool, page_of: Option<Ulid>| {
        let made = tisty_core::docs::create(&paths.docs(), &device, body).unwrap();
        let id = Ulid::generate();
        let d = DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: None,
            said: Some(tisty_core::event::Said {
                diary,
                ..tisty_core::event::Said::of(body)
            }),
            file: made.id.clone(),
            order: "a0".into(),
            folder: None,
            page_of,
            task_of: None,
            edited: None,
        };
        store.append(Op::DocAdd { id, d }).unwrap();
        (id, made.id)
    };
    let (book_id, book) = kept("# Diary\n", true, None);
    let (_, page) = kept("# December mornings\n", false, Some(book_id));
    let (_, shared) = kept("# Shared ideas\n", false, None);
    let (_, notes) = kept(
        &format!(
            "# Notes\n\n![a](tisty:doc/{shared})\n\n![b](tisty:doc/{page})\n\n![c](tisty:doc/{book})\n\nAs [[December mornings]] says.\n"
        ),
        false,
        None,
    );
    tisty_core::links::kept_up(&paths, tisty_core::links::Round::Starting).unwrap();
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    Diaried {
        paths,
        state,
        notes,
        shared,
        book,
        page,
    }
}

fn broad() -> Installed {
    holding(vec![
        grant("links.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ])
}

#[test]
fn a_real_card_of_the_diary_book_or_its_page_is_denied_under_a_broad_reach() {
    let tmp = room();
    let d = diaried(tmp.path());

    for id in [&d.book, &d.page] {
        let got = answer_in(
            &d.state,
            &d.paths,
            &broad(),
            Method::LinksCard,
            &json!({"id": id}),
        );
        assert!(matches!(got, Err(Refused::Denied)), "{id}");
    }
}

#[test]
fn a_real_card_of_a_document_citing_the_diary_does_not_name_it_under_a_broad_reach() {
    let tmp = room();
    let d = diaried(tmp.path());

    let got = answer_in(
        &d.state,
        &d.paths,
        &broad(),
        Method::LinksCard,
        &json!({"id": d.notes}),
    )
    .unwrap();

    let said = got.to_string();
    assert!(said.contains(&d.shared), "{said}");
    assert!(!said.contains(&d.book), "{said}");
    assert!(!said.contains(&d.page), "{said}");
    assert!(!said.contains("December mornings"), "{said}");
}

#[test]
fn a_real_card_names_the_diary_page_it_cites_once_the_diary_is_in_reach() {
    let tmp = room();
    let d = diaried(tmp.path());
    let with_diary = holding(vec![
        grant("links.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("docs.read", Reach::Diary),
    ]);

    let page = answer_in(
        &d.state,
        &d.paths,
        &with_diary,
        Method::LinksCard,
        &json!({"id": d.page}),
    )
    .unwrap();
    assert!(!page.is_null());
    let said = answer_in(
        &d.state,
        &d.paths,
        &with_diary,
        Method::LinksCard,
        &json!({"id": d.notes}),
    )
    .unwrap()
    .to_string();
    assert!(said.contains(&d.page), "{said}");
}

fn opened_session(tmp: &Path) -> Mutex<crate::Session> {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    Mutex::new(crate::Session::at(paths).unwrap())
}

fn filed(session: &Mutex<crate::Session>, body: &str) -> String {
    let mut now = session.lock().unwrap();
    let made = tisty_core::docs::create(&now.paths.docs(), &now.config.device_id, body).unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: None,
        file: made.id.clone(),
        order: made.id.clone(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    now.commit(Op::DocAdd {
        id: Ulid::generate(),
        d,
    })
    .unwrap();
    made.id
}

fn saving(session: &Mutex<crate::Session>, file: &str, body: &str) -> bool {
    crate::answers::laying::saved(session, file.to_owned(), body.to_owned(), None, None, None)
        .is_ok()
}

#[test]
fn a_plugin_runs_at_most_its_share_of_calls_and_all_together_at_most_the_bridge_s() {
    let calls = Calls::default();

    let mine: Vec<Ticket> = (0..MOST_RUNNING_EACH)
        .map(|n| calls.begin("one-plugin", &format!("c{n}")).unwrap())
        .collect();
    assert_eq!(calls.begin("one-plugin", "more").err(), Some(Refused::Busy));
    let others: Vec<Ticket> = (MOST_RUNNING_EACH..MOST_RUNNING)
        .map(|n| calls.begin(&format!("plugin-{}", n % 7), &format!("c{n}")))
        .filter_map(Result::ok)
        .collect();
    assert_eq!(calls.running(), MOST_RUNNING.min(mine.len() + others.len()));
    if calls.running() == MOST_RUNNING {
        assert_eq!(calls.begin("fresh-plugin", "c").err(), Some(Refused::Busy));
    }
    drop(mine);
    assert!(calls.begin("one-plugin", "again").is_ok());
}

#[test]
fn a_call_token_must_be_short_and_not_already_running() {
    let calls = Calls::default();
    let _first = calls.begin("one-plugin", "same").unwrap();

    assert_eq!(
        calls.begin("one-plugin", "same").err(),
        Some(Refused::Invalid)
    );
    assert_eq!(calls.begin("one-plugin", "").err(), Some(Refused::Invalid));
    assert_eq!(
        calls.begin("one-plugin", &"x".repeat(65)).err(),
        Some(Refused::Invalid)
    );
    assert!(calls.begin("other-plugin", "same").is_ok());
}

#[test]
fn cancelling_stops_only_that_call_and_its_place_comes_back_when_it_ends() {
    let tmp = room();
    let session = opened_session(tmp.path());
    filed(&session, "# One");
    let calls = Calls::default();
    let stopped = calls.begin("kanban-board", "a").unwrap();
    let running = calls.begin("kanban-board", "b").unwrap();

    calls.cancel("kanban-board", "a");
    calls.cancel("kanban-board", "unknown");
    calls.cancel("other-plugin", "b");

    assert!(stopped.stopped());
    assert!(!running.stopped());
    let got = call_now(
        &session,
        &everything(),
        &stopped,
        Method::DocsList,
        &json!({}),
    );
    assert_eq!(got, Err(Refused::Cancelled));
    assert!(
        call_now(
            &session,
            &everything(),
            &running,
            Method::DocsList,
            &json!({})
        )
        .is_ok()
    );
    drop((stopped, running));
    assert_eq!(calls.running(), 0);
}

#[test]
fn a_call_plans_with_the_session_free_and_lets_go_of_its_snapshot_before_it_reads() {
    let tmp = room();
    let session = opened_session(tmp.path());
    let file = filed(&session, "# Notes");
    filed(&session, "# Other");
    let seen = std::cell::RefCell::new(Vec::new());
    let saved_meanwhile = std::cell::Cell::new(false);

    let got = call_until(
        &session,
        &everything(),
        Method::DocsList,
        &json!({}),
        &|| {
            let now = session
                .try_lock()
                .expect("the session is free while a plugin call runs");
            seen.borrow_mut().push(Arc::strong_count(&now.state));
            drop(now);
            if !saved_meanwhile.get() {
                saved_meanwhile.set(saving(&session, &file, "# Notes\n\nWritten meanwhile."));
            }
            false
        },
    );

    assert!(got.is_ok());
    assert!(
        saved_meanwhile.get(),
        "a document saves while a plugin call plans"
    );
    let seen = seen.into_inner();
    assert_eq!(seen.first(), Some(&2), "{seen:?}");
    assert_eq!(
        seen.last(),
        Some(&1),
        "the snapshot is let go before the files are read: {seen:?}"
    );
    let body = std::fs::read_to_string(
        session
            .lock()
            .unwrap()
            .paths
            .docs()
            .join(format!("{file}.md")),
    )
    .unwrap();
    assert!(body.contains("Written meanwhile."), "{body}");
}

#[test]
fn a_document_saves_while_the_bridge_is_full_of_parked_calls_and_one_more_call_is_busy() {
    let tmp = room();
    let session = Arc::new(opened_session(tmp.path()));
    let file = filed(&session, "# Notes");
    let calls = Arc::new(Calls::default());
    let (parked, all_parked) = std::sync::mpsc::channel::<()>();
    let gate = Arc::new(std::sync::Barrier::new(MOST_RUNNING + 1));
    let workers: Vec<_> = (0..MOST_RUNNING)
        .map(|n| {
            let (session, calls, gate, parked) = (
                Arc::clone(&session),
                Arc::clone(&calls),
                Arc::clone(&gate),
                parked.clone(),
            );
            let plugin = format!("plugin-{}", n / MOST_RUNNING_EACH);
            let ticket = calls.begin(&plugin, &format!("c{n}")).unwrap();
            std::thread::spawn(move || {
                let once = std::sync::Once::new();
                call_until(
                    &session,
                    &everything(),
                    Method::DocsList,
                    &json!({}),
                    &|| {
                        once.call_once(|| {
                            parked.send(()).unwrap();
                            gate.wait();
                        });
                        ticket.stopped()
                    },
                )
            })
        })
        .collect();
    for _ in 0..MOST_RUNNING {
        all_parked.recv().unwrap();
    }

    assert!(
        session.try_lock().is_ok(),
        "no parked call holds the session"
    );
    assert!(saving(&session, &file, "# Notes\n\nSaved under load."));
    assert_eq!(
        calls.begin("plugin-0", "one-more").err(),
        Some(Refused::Busy)
    );
    assert_eq!(
        calls.begin("fresh-plugin", "one-more").err(),
        Some(Refused::Busy)
    );

    gate.wait();
    for worker in workers {
        assert!(worker.join().unwrap().is_ok());
    }
}

fn ideas_sheet(state: &mut State, docs: &Path) -> Ulid {
    let id = Ulid::generate();
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(
        docs.join(format!("{file}.md")),
        "---\nview: notes\nbrainstorm: on\n---\n\n# Ideas\n",
    )
    .unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: Some(tisty_core::event::Said {
            brainstorm: true,
            ..Default::default()
        }),
        file,
        order: "a0".into(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    apply(state, Op::DocAdd { id, d });
    id
}

// Ideas is a document like any other to a plugin: a broad reach lists it, reads it and sees it.
#[test]
fn the_ideas_sheet_is_in_docs_read_for_everything_in_list_read_and_sight() {
    let tmp = room();
    let mut state = State::default();
    let ordinary = doc(&mut state, tmp.path(), "plain", None);
    let sheet = ideas_sheet(&mut state, tmp.path());

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(
        ids(&listed),
        sorted(vec![ordinary.to_string(), sheet.to_string()])
    );
    let read = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsRead,
        json!({"id": sheet.to_string()}),
    )
    .unwrap();
    assert!(read.to_string().contains("brainstorm: on"), "{read}");
    assert!(sight(&state, &everything()).shows(&seen_file(&state, sheet)));
    assert!(
        ask(
            &state,
            tmp.path(),
            &diary_only(),
            Method::DocsRead,
            json!({"id": sheet.to_string()})
        )
        .is_err(),
        "the diary's own reach does not hold Ideas"
    );
}

// What the person lets agents read is not what plugins reach: the diary opened to agents stays out of a broad reach.
#[test]
fn the_diary_opened_to_agents_stays_out_of_a_broad_reach() {
    let tmp = room();
    let mut state = State::default();
    let book = diary_book(&mut state, tmp.path(), None);
    apply(&mut state, Op::DiaryAgents { open: true });
    assert!(state.diary_open);

    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsRead,
            json!({"id": book.to_string()})
        ),
        Err(Refused::Denied)
    );
    assert!(!sight(&state, &everything()).shows(&seen_file(&state, book)));
}

#[test]
fn wsl_list_without_the_grant_is_denied() {
    let state = State::default();
    assert_eq!(
        ask(
            &state,
            Path::new("."),
            &everything(),
            Method::WslList,
            json!({})
        ),
        Err(Refused::Denied)
    );
    assert!(matches!(
        plan(&state, &everything(), Method::WslList, &json!({})),
        Err(Refused::Denied)
    ));
}

#[test]
fn wsl_list_with_the_grant_plans_the_distros() {
    let state = State::default();
    let mut record = holding(vec![grant("platform.wsl", Reach::Everything)]);
    record.provenance = Provenance::Reviewed;
    assert!(matches!(
        plan(&state, &record, Method::WslList, &json!({})),
        Ok(Planned::Distros)
    ));
    assert!(
        ask(&state, Path::new("."), &record, Method::WslList, json!({}))
            .unwrap()
            .is_array()
    );
}

#[test]
fn wsl_list_granted_above_the_ceiling_is_denied() {
    let state = State::default();
    let record = holding(vec![grant("platform.wsl", Reach::Everything)]);
    assert!(matches!(
        plan(&state, &record, Method::WslList, &json!({})),
        Err(Refused::Denied)
    ));
}

#[path = "plugin_cancel_test.rs"]
mod cancelling;
