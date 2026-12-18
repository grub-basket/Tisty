use super::*;
use crate::event::{DeviceKind, DocAdd, Filed, FolderAdd, Look, Name};
use ulid::Ulid;

const PERSON: &str = "dev_person";
const AGENT: &str = "dev_agent";

fn at(ms: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_millisecond(GUARDS_FROM.as_millisecond() + ms).unwrap()
}

fn ev(ms: i64, who: &str, op: Op) -> Event {
    Event::new(DeviceId(who.into()), at(ms), op)
}

fn add_folder(id: FolderId, name: &str, icon: Option<&str>, parent: Option<FolderId>) -> Op {
    Op::FolderAdd {
        id,
        d: FolderAdd {
            name: name.into(),
            order: "a0".into(),
            parent,
            icon: icon.map(str::to_string),
            color: None,
            computer: None,
        },
    }
}

fn guard(id: FolderId, by: &str) -> Op {
    Op::FolderGuard {
        id,
        d: Guarding { by: by.into() },
    }
}

fn rename(id: FolderId, name: &str) -> Op {
    Op::FolderRename {
        id,
        d: Name { name: name.into() },
    }
}

fn look(id: FolderId, icon: Option<Option<&str>>, color: Option<Option<&str>>) -> Op {
    Op::FolderLook {
        id,
        d: Look {
            icon: icon.map(|one| one.map(str::to_string)),
            color: color.map(|one| one.map(str::to_string)),
        },
    }
}

fn moved(id: FolderId, to: Option<FolderId>) -> Op {
    Op::FolderMove {
        id,
        d: Filed {
            folder: Some(to),
            page_of: None,
            order: None,
        },
    }
}

fn joined(who: &str) -> Event {
    ev(
        0,
        who,
        Op::DeviceJoin {
            d: DeviceId(who.into()),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    )
}

fn doc_in(folder: FolderId) -> Op {
    Op::DocAdd {
        id: Ulid::generate(),
        d: DocAdd {
            file: "recipe".into(),
            order: "a0".into(),
            folder: Some(folder),
            ..Default::default()
        },
    }
}

struct Shelf {
    state: State,
    folder: FolderId,
    other: FolderId,
    ms: i64,
}

impl Shelf {
    fn apply(&mut self, op: Op) {
        self.ms += 1;
        self.state.apply(&ev(self.ms, PERSON, op));
    }
}

/// "Recetas" guarded by a person after the date, plus another folder to move it under.
fn shelf() -> Shelf {
    let mut shelf = Shelf {
        state: State::default(),
        folder: Ulid::generate(),
        other: Ulid::generate(),
        ms: 10,
    };
    shelf.apply(add_folder(shelf.folder, "Recetas", Some("book"), None));
    shelf.apply(add_folder(shelf.other, "Notes", None, None));
    shelf.apply(guard(shelf.folder, "mario"));
    shelf
}

#[test]
fn a_guarded_folder_keeps_its_name_its_icon_and_its_place() {
    let mut shelf = shelf();
    let (folder, other) = (shelf.folder, shelf.other);
    assert!(guard_of(&shelf.state, &folder).is_some());
    let before = shelf.state.clone();
    for op in [
        moved(folder, Some(other)),
        rename(folder, "Cocina"),
        look(folder, Some(Some("home")), None),
        look(folder, Some(None), None),
        Op::FolderArchive { id: folder },
        add_folder(folder, "Recetas", Some("book"), None),
    ] {
        shelf.apply(op);
        assert_eq!(shelf.state.folders, before.folders);
        assert_eq!(shelf.state.guards, before.guards);
    }
}

#[test]
fn a_guarded_folder_is_not_deleted_while_it_holds_a_document() {
    let mut shelf = shelf();
    let folder = shelf.folder;
    shelf.apply(doc_in(folder));
    shelf.apply(Op::FolderDelete { id: folder });
    assert!(shelf.state.folders.contains_key(&folder));
    assert_eq!(guarded(&shelf.state), vec![folder]);
}

#[test]
fn a_guarded_folder_is_not_deleted_while_it_holds_a_folder() {
    let mut shelf = shelf();
    let folder = shelf.folder;
    shelf.apply(add_folder(Ulid::generate(), "Postres", None, Some(folder)));
    shelf.apply(Op::FolderDelete { id: folder });
    assert!(shelf.state.folders.contains_key(&folder));
}

#[test]
fn a_guarded_folder_still_takes_what_does_not_loosen_it() {
    let mut shelf = shelf();
    let folder = shelf.folder;
    shelf.apply(rename(folder, "Recetas"));
    shelf.apply(moved(folder, None));
    shelf.apply(look(folder, Some(Some("book")), Some(Some("purple"))));
    shelf.apply(look(folder, None, Some(Some("blue"))));
    let one = &shelf.state.folders[&folder];
    assert_eq!(one.name, "Recetas");
    assert_eq!(one.icon.as_deref(), Some("book"));
    assert_eq!(one.color.as_deref(), Some("blue"));
    assert!(guard_of(&shelf.state, &folder).is_some());
}

#[test]
fn a_guarded_folder_that_is_empty_can_be_deleted() {
    let mut shelf = shelf();
    let folder = shelf.folder;
    shelf.apply(Op::FolderDelete { id: folder });
    assert!(!shelf.state.folders.contains_key(&folder));
    assert!(guarded(&shelf.state).is_empty());
}

#[test]
fn the_guard_pins_the_name_and_icon_it_found() {
    let shelf = shelf();
    let held = &shelf.state.guards[&shelf.folder];
    assert_eq!(held.by, "mario");
    assert_eq!(held.name, "Recetas");
    assert_eq!(held.icon.as_deref(), Some("book"));
    assert_eq!(held.since, at(shelf.ms));
}

#[test]
fn what_came_before_the_word_applies_normally() {
    let folder = Ulid::generate();
    let log = vec![
        ev(1, PERSON, add_folder(folder, "Recetas", Some("book"), None)),
        ev(2, PERSON, rename(folder, "Cocina")),
        ev(3, PERSON, look(folder, Some(Some("home")), None)),
        ev(4, PERSON, guard(folder, "mario")),
        ev(5, PERSON, rename(folder, "Otra")),
    ];
    let state = State::replay(&log);
    let one = &state.folders[&folder];
    assert_eq!(one.name, "Cocina");
    assert_eq!(one.icon.as_deref(), Some("home"));
    assert_eq!(state.guards[&folder].name, "Cocina");
}

#[test]
fn a_word_dated_before_the_day_guards_nothing() {
    let folder = Ulid::generate();
    let early = Event::new(
        DeviceId(PERSON.into()),
        jiff::Timestamp::from_millisecond(GUARDS_FROM.as_millisecond() - 1).unwrap(),
        guard(folder, "mario"),
    );
    let log = vec![
        ev(-10, PERSON, add_folder(folder, "Recetas", None, None)),
        early,
        ev(1, PERSON, rename(folder, "Cocina")),
    ];
    let state = State::replay(&log);
    assert!(state.guards.is_empty());
    assert_eq!(state.folders[&folder].name, "Cocina");
}

#[test]
fn a_word_from_an_assistant_guards_nothing() {
    let folder = Ulid::generate();
    let log = vec![
        joined(AGENT),
        ev(1, PERSON, add_folder(folder, "Recetas", None, None)),
        ev(2, AGENT, guard(folder, "robot")),
        ev(3, PERSON, rename(folder, "Cocina")),
    ];
    let state = State::replay(&log);
    assert!(state.assistants.contains(&DeviceId(AGENT.into())));
    assert!(state.guards.is_empty());
    assert_eq!(state.folders[&folder].name, "Cocina");
}

#[test]
fn the_second_word_changes_nothing_of_the_first() {
    let mut shelf = shelf();
    let folder = shelf.folder;
    let first = shelf.state.guards[&folder].clone();
    shelf.apply(guard(folder, "someone else"));
    assert_eq!(shelf.state.guards[&folder], first);
    assert_eq!(shelf.state.guards.len(), 1);
}

#[test]
fn a_word_for_a_folder_not_yet_here_guards_nothing_even_when_it_comes() {
    let folder = Ulid::generate();
    let log = vec![
        ev(1, PERSON, guard(folder, "mario")),
        ev(2, PERSON, add_folder(folder, "Recetas", None, None)),
        ev(3, PERSON, rename(folder, "Cocina")),
    ];
    let state = State::replay(&log);
    assert!(state.guards.is_empty());
    assert_eq!(state.folders[&folder].name, "Cocina");
}

#[test]
fn an_archived_folder_is_no_longer_guarded_but_the_word_stays() {
    let mut shelf = shelf();
    let folder = shelf.folder;
    shelf.state.folders.get_mut(&folder).unwrap().archived = true;
    assert!(guard_of(&shelf.state, &folder).is_none());
    assert!(shelf.state.guards.contains_key(&folder));
}

#[test]
fn the_order_of_arrival_does_not_change_what_is_guarded() {
    let folder = Ulid::generate();
    let added = ev(1, PERSON, add_folder(folder, "Recetas", Some("book"), None));
    let before = ev(2, PERSON, rename(folder, "Cocina"));
    let word = ev(3, PERSON, guard(folder, "mario"));
    let after = ev(4, PERSON, rename(folder, "Otra"));

    let mut log = vec![added, word, after, before];
    log.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    let replayed = State::replay(&log);
    assert_eq!(replayed.folders[&folder].name, "Cocina");
    assert_eq!(replayed.guards[&folder].name, "Cocina");

    let mut ordered = State::default();
    for one in &log {
        ordered.apply(one);
    }
    assert_eq!(ordered.folders, replayed.folders);
    assert_eq!(ordered.guards, replayed.guards);
}

#[test]
fn the_word_then_a_rename_and_the_reverse_land_where_the_timestamps_say() {
    let folder = Ulid::generate();
    let added = ev(1, PERSON, add_folder(folder, "Recetas", None, None));
    let word = ev(3, PERSON, guard(folder, "mario"));
    let kept = ev(4, PERSON, rename(folder, "Cocina"));
    let early = ev(2, PERSON, rename(folder, "Cocina"));

    let late = State::replay(&[added.clone(), word.clone(), kept]);
    assert_eq!(late.folders[&folder].name, "Recetas");
    let first = State::replay(&[added, early, word]);
    assert_eq!(first.folders[&folder].name, "Cocina");
    assert_eq!(first.guards[&folder].name, "Cocina");
}

/// A log as the build before this one wrote it: version 20, AGENTS only, no folder.guard.
fn as_written_before(events: &[Event]) -> Vec<Event> {
    events
        .iter()
        .map(|one| {
            let mut line = serde_json::to_value(one).unwrap();
            line["v"] = serde_json::json!(20);
            let text = serde_json::to_string(&line).unwrap();
            assert!(!text.contains("folder.guard"));
            serde_json::from_str(&text).unwrap()
        })
        .collect()
}

#[test]
fn a_log_the_last_build_wrote_still_protects_agents_and_nothing_else() {
    use crate::agents::{FOLDER, ICON, root_of, unhooks};
    let root = Ulid::generate();
    let outside = Ulid::generate();
    let mut log = vec![
        ev(1, PERSON, add_folder(root, FOLDER, Some(ICON), None)),
        ev(2, PERSON, add_folder(outside, "Notes", None, None)),
        ev(3, PERSON, doc_in(root)),
    ];
    let attempts = [
        rename(root, "Notes"),
        moved(root, Some(outside)),
        look(root, Some(Some("home")), None),
        Op::FolderArchive { id: root },
        Op::FolderDelete { id: root },
    ];
    let state = State::replay(&log);
    for (n, op) in attempts.iter().enumerate() {
        assert!(unhooks(&state, op));
        assert_eq!(loosens(&state, op), Some(Loosened::Agents));
        log.push(ev(10 + n as i64, PERSON, op.clone()));
    }
    let parsed = as_written_before(&log);
    let state = State::replay(&parsed);
    assert_eq!(root_of(&state), Some(root));
    assert_eq!(state.folders[&root].name, FOLDER);
    assert_eq!(state.folders[&root].icon.as_deref(), Some(ICON));
    assert!(state.guards.is_empty());
    assert!(guarded(&state).is_empty());
    // any other folder stays free
    let free = State::replay(&as_written_before(&[
        log[1].clone(),
        ev(20, PERSON, rename(outside, "Elsewhere")),
    ]));
    assert_eq!(free.folders[&outside].name, "Elsewhere");
}

#[test]
fn agents_is_protected_with_no_word_at_all_after_the_day() {
    use crate::agents::{FOLDER, ICON, root_of};
    let root = Ulid::generate();
    let log = vec![
        ev(1, PERSON, add_folder(root, FOLDER, Some(ICON), None)),
        ev(2, PERSON, doc_in(root)),
        ev(3, PERSON, rename(root, "Notes")),
        ev(4, PERSON, Op::FolderDelete { id: root }),
    ];
    let state = State::replay(&log);
    assert_eq!(root_of(&state), Some(root));
    assert!(state.guards.is_empty());
}

#[test]
fn the_word_to_guard_is_optional_known_and_round_trips() {
    let folder = Ulid::generate();
    let op = guard(folder, "mario");
    assert!(op.is_optional());
    assert!(crate::event::KNOWN_OPS.contains(&"folder.guard"));
    let event = ev(1, PERSON, op);
    let line = serde_json::to_value(&event).unwrap();
    assert_eq!(line["op"], "folder.guard");
    let back: Event = serde_json::from_str(&serde_json::to_string(&event).unwrap()).unwrap();
    assert_eq!(back, event);
}

#[test]
fn only_a_persons_hand_approves_words() {
    let mut state = State::default();
    state.assistants.insert(DeviceId(AGENT.into()));
    let said = Said {
        agreed: true,
        print: Some("abc".into()),
        ..Default::default()
    };
    let by = |who: &str| {
        ev(
            1,
            who,
            Op::DocSaid {
                id: Ulid::generate(),
                d: said.clone(),
            },
        )
    };
    assert_eq!(approved(&state, &by(PERSON), &said).as_deref(), Some("abc"));
    assert_eq!(approved(&state, &by(AGENT), &said), None);
    let unsaid = Said {
        agreed: false,
        ..said.clone()
    };
    assert_eq!(approved(&state, &by(PERSON), &unsaid), None);
}

fn stored(
    who: &str,
) -> (
    tempfile::TempDir,
    crate::Store,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("store");
    let cache = tmp.path().join("cache");
    let store = crate::Store::open(&root, DeviceId(who.into())).unwrap();
    (tmp, store, root, cache)
}

fn written(who: &str, ms: i64, op: Op) -> Event {
    ev(ms, who, op)
}

#[test]
fn the_guards_come_back_from_the_cache() {
    let (_tmp, mut store, root, cache) = stored("dev_a");
    let folder = Ulid::generate();
    store
        .append_event(&written(
            "dev_a",
            1,
            add_folder(folder, "Recetas", Some("book"), None),
        ))
        .unwrap();
    store
        .append_event(&written("dev_a", 2, guard(folder, "mario")))
        .unwrap();
    let first = crate::cache::project(&root, &cache).unwrap();
    assert_eq!(first.guards[&folder].name, "Recetas");
    let (second, how) = crate::cache::project_telling(&root, &cache).unwrap();
    assert_eq!(how, crate::cache::Read::Fresh);
    assert_eq!(second.guards, first.guards);
    assert!(guard_of(&second, &folder).is_some());
}

#[test]
fn a_word_that_arrives_as_a_tail_lands_in_the_cached_state() {
    let (_tmp, mut store, root, cache) = stored("dev_a");
    let folder = Ulid::generate();
    store
        .append_event(&written(
            "dev_a",
            1,
            add_folder(folder, "Recetas", None, None),
        ))
        .unwrap();
    let before = crate::cache::project(&root, &cache).unwrap();
    assert!(before.guards.is_empty());
    store
        .append_event(&written("dev_a", 2, guard(folder, "mario")))
        .unwrap();
    let (tail, how) = crate::cache::project_telling(&root, &cache).unwrap();
    assert_eq!(how, crate::cache::Read::CaughtUp);
    assert!(tail.guards.contains_key(&folder));
    let (again, how) = crate::cache::project_telling(&root, &cache).unwrap();
    assert_eq!(how, crate::cache::Read::Fresh);
    assert_eq!(again.guards, tail.guards);
}

#[test]
fn a_word_to_guard_in_any_later_shape_still_reads() {
    let id = Ulid::generate();
    let shapes = [
        serde_json::json!({ "by": "recipes", "why": "a field this build never heard of" }),
        serde_json::json!({}),
        serde_json::json!({ "by": { "name": "recipes" } }),
        serde_json::json!("recipes"),
    ];
    for d in shapes {
        let line = serde_json::json!({
            "v": crate::event::SCHEMA_VERSION,
            "ts": "2027-03-01T00:00:00Z",
            "by": "dev_desk",
            "op": "folder.guard",
            "id": id.to_string(),
            "d": d,
        });
        let event: Event = serde_json::from_value(line.clone())
            .unwrap_or_else(|why| panic!("{line} did not read: {why}"));
        assert!(matches!(event.op, Op::FolderGuard { id: at, .. } if at == id));
    }
    let bare = serde_json::json!({
        "v": crate::event::SCHEMA_VERSION,
        "ts": "2027-03-01T00:00:00Z",
        "by": "dev_desk",
        "op": "folder.guard",
        "id": id.to_string(),
    });
    let event: Event = serde_json::from_value(bare).unwrap();
    assert!(matches!(event.op, Op::FolderGuard { d, .. } if d.by.is_empty()));
}
