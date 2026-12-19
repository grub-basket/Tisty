use super::*;
use crate::event::{DeviceId, LogAdd, StepAdd, TaskAdd};
use crate::{Op, Store};
use ulid::Ulid;

struct Fixture {
    _tmp: tempfile::TempDir,
    store_root: std::path::PathBuf,
    cache_dir: std::path::PathBuf,
    task: Ulid,
}

fn loaded() -> Fixture {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");

    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    let task = Ulid::generate();
    store
        .append(Op::TaskAdd {
            id: task,
            d: TaskAdd::new("write the report", "a0"),
        })
        .unwrap();
    for body in ["spoke to accounting", "still waiting"] {
        store
            .append(Op::TaskLog {
                id: task,
                d: LogAdd::new(Ulid::generate(), body),
            })
            .unwrap();
    }
    store
        .append(Op::StepAdd {
            id: task,
            d: StepAdd {
                step: Ulid::generate(),
                text: "collect the figures".into(),
                order: "a0".into(),
            },
        })
        .unwrap();

    Fixture {
        _tmp: tmp,
        store_root,
        cache_dir,
        task,
    }
}

#[test]
fn a_word_about_a_machine_never_leaves_the_cache_claiming_to_be_current() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let state = State::default();
    cache.store(&state, "before").unwrap();

    let said = crate::Event::new(
        crate::DeviceId("mac0".into()),
        jiff::Timestamp::from_second(1).unwrap(),
        crate::Op::DeviceRemove {
            d: crate::DeviceId("win1".into()),
        },
    );
    advance(Some(&mut cache), &state, &[said], dir.path(), false);

    assert!(
        cache.load("before", true).is_none(),
        "the cache still says it holds what it never saw"
    );
}

#[test]
fn what_the_cache_gives_back_still_knows_which_machines_write() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let mut state = State::default();
    state.devices.insert(crate::DeviceId("mac0".into()));
    state.agents.insert(crate::DeviceId("dev_agent".into()));
    let id = ulid::Ulid::generate();
    let mut task = crate::Task::new(id, "buy pink card stock", "a0");
    task.source = Some("wa:msg-991".into());
    task.created_by = Some(crate::DeviceId("dev_agent".into()));
    task.filled = true;
    state.sourced.insert("wa:msg-991".into(), id);
    state.tasks.insert(id, task);
    state.shed.insert("a-0009".into());
    state.assistants.insert(crate::DeviceId("dev_agent".into()));
    state.forebears.insert("store-was".into());
    state
        .retired
        .insert("attachments/ab/charla-a3f9.mp4".into());

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(back.devices, state.devices, "the list of machines was lost");
    assert_eq!(
        back.agents, state.agents,
        "which of them is an agent was lost"
    );
    assert_eq!(
        back.assistants, state.assistants,
        "who ever assisted must outlive the badge"
    );
    assert_eq!(
        back.forebears, state.forebears,
        "the stores this one grew from were lost"
    );
    assert_eq!(
        back.sourced, state.sourced,
        "the index is rebuilt from the tasks themselves, so it cannot outlive one"
    );
    let kept = &back.tasks[&id];
    assert_eq!(kept.source, state.tasks[&id].source);
    assert_eq!(kept.created_by, state.tasks[&id].created_by);
    assert!(
        kept.filled,
        "a backfilled turn came back as an ordinary one"
    );
    assert_eq!(back.retired, state.retired, "the retirements were lost");
    assert_eq!(
        back.shed, state.shed,
        "sin esto el barrido de documentos borrados no correria nunca con la cache caliente"
    );
}

#[test]
fn shelving_a_folder_needs_no_rebuild_because_no_documents_row_changes() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let shelf = Ulid::generate();
    store
        .append(Op::FolderAdd {
            id: shelf,
            d: crate::event::FolderAdd {
                name: "linio".into(),
                order: "a0".into(),
                parent: None,
                icon: None,
                color: None,
                computer: None,
            },
        })
        .unwrap();
    let doc = Ulid::generate();
    store
        .append(Op::DocAdd {
            id: doc,
            d: crate::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: "a3f1-0001".into(),
                order: "a0".into(),
                folder: Some(shelf),
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();

    let mut state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let away = store.append(Op::FolderArchive { id: shelf }).unwrap();
    state.apply(&away);
    advance(cache.as_mut(), &state, &[away], &f.store_root, false);

    // The mark lives on the folder, so the documents rows are untouched and the row this
    // does rewrite carries it: reading it back has to agree with replaying the whole log.
    let again = project(&f.store_root, &f.cache_dir).unwrap();
    assert!(
        again.folders[&shelf].archived,
        "the shelved folder came back open"
    );
    assert!(again.stowed(doc), "what it holds came back into the tree");
    assert!(
        !again.docs[&doc].archived,
        "the document was marked one by one"
    );
}

#[test]
fn deleting_a_document_with_pages_leaves_no_page_behind_in_the_cache() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let doc = Ulid::generate();
    let page = Ulid::generate();
    for (id, file, page_of) in [(doc, "a3f1-0001", None), (page, "a3f1-0002", Some(doc))] {
        store
            .append(Op::DocAdd {
                id,
                d: crate::event::DocAdd {
                    step_of: None,
                    wrote: None,
                    guest: false,
                    sown: false,
                    made: None,
                    by: None,
                    said: None,
                    file: file.into(),
                    order: "a0".into(),
                    folder: None,
                    page_of,
                    task_of: None,
                    edited: None,
                },
            })
            .unwrap();
    }

    let mut state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let gone = store.append(Op::DocDelete { id: doc }).unwrap();
    state.apply(&gone);
    advance(cache.as_mut(), &state, &[gone], &f.store_root, false);

    let again = project(&f.store_root, &f.cache_dir).unwrap();

    assert!(again.docs.is_empty(), "the page outlived its document");
    assert_eq!(again.shed, state.shed, "its file would never be swept");
    assert_eq!(again.docs.get(&page), None);
}

#[test]
fn a_second_launch_still_has_its_folders_and_documents() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let folder = Ulid::generate();
    store
        .append(Op::FolderAdd {
            id: folder,
            d: crate::event::FolderAdd {
                name: "trabajo".into(),
                order: "a0".into(),
                parent: None,
                icon: None,
                color: None,
                computer: None,
            },
        })
        .unwrap();
    store
        .append(Op::DocAdd {
            id: Ulid::generate(),
            d: crate::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: "a3f1-0001".into(),
                order: "a0".into(),
                folder: Some(folder),
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();

    let first = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(first.folders.len(), 1, "the log itself lost them");

    let second = project(&f.store_root, &f.cache_dir).unwrap();

    assert_eq!(second.folders.len(), 1, "the tree emptied itself");
    assert_eq!(second.docs.len(), 1, "every document came back unfiled");
    assert_eq!(second.inside(folder).len(), 1);
}

#[test]
fn a_summary_asked_for_on_a_cold_cache_is_as_light_as_on_a_warm_one() {
    let f = loaded();
    let cold = summarised(&f.store_root, &f.cache_dir).unwrap();
    let warm = summarised(&f.store_root, &f.cache_dir).unwrap();

    assert!(
        !cold.has_bodies(),
        "el primer resumen tras vaciar la cache traia el cuerpo entero"
    );
    assert!(
        cold.tasks[&f.task].steps.is_empty() && cold.tasks[&f.task].log.is_empty(),
        "el cuerpo viajo en el resumen"
    );
    assert_eq!(
        cold, warm,
        "el resumen depende de si la cache estaba caliente"
    );
}

#[test]
fn a_summary_knows_how_much_body_it_left_behind() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();

    let light = summarised(&f.store_root, &f.cache_dir).unwrap();
    let task = &light.tasks[&f.task];

    assert!(task.log.is_empty(), "the body came along");
    assert!(task.steps.is_empty(), "the body came along");
    assert_eq!(task.journal_count(), 2);
    assert_eq!((task.step_count().done, task.step_count().all), (0, 1));
}

#[test]
fn the_full_load_carries_everything_the_log_had() {
    let f = loaded();
    let cached = project(&f.store_root, &f.cache_dir).unwrap();
    let replayed = State::replay(&store::read_all(&f.store_root).unwrap());

    assert_eq!(cached, replayed, "the cache disagrees with the log");
    assert_eq!(cached.tasks[&f.task].log.len(), 2);
}

#[test]
fn a_cache_built_once_is_reused_and_a_deleted_one_is_rebuilt() {
    let f = loaded();
    let first = project(&f.store_root, &f.cache_dir).unwrap();
    assert!(matches!(
        audit(&f.store_root, &f.cache_dir).unwrap(),
        Audit::Agrees { .. }
    ));

    std::fs::remove_dir_all(&f.cache_dir).unwrap();
    assert_eq!(project(&f.store_root, &f.cache_dir).unwrap(), first);
}

#[test]
fn a_log_that_grew_leaves_the_cache_behind() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();

    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("something later", "a1"),
        })
        .unwrap();

    assert!(matches!(
        audit(&f.store_root, &f.cache_dir).unwrap(),
        Audit::Stale { .. }
    ));
    assert_eq!(project(&f.store_root, &f.cache_dir).unwrap().tasks.len(), 2);
}

fn an_attachment_that_answers_for_itself(body: &[u8]) -> (String, String) {
    let sha256 = crate::attach::printed(body);
    let reference = format!("attachments/charla-{}.mp4", &sha256[2..10]);
    (reference, sha256)
}

#[test]
fn what_an_attachment_holds_comes_back_from_the_cache_and_not_only_from_the_log() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();

    let body = b"lo grabado";
    let (reference, sha256) = an_attachment_that_answers_for_itself(body);
    store
        .append(Op::AttachKept {
            d: crate::event::Held::of(reference.clone(), sha256.clone(), body.len() as u64),
        })
        .unwrap();

    let held = (sha256, body.len() as u64);
    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .kept
            .get(&reference),
        Some(&held),
        "the log said what it holds and the first projection lost it"
    );
    assert!(matches!(
        audit(&store_root, &cache_dir).unwrap(),
        Audit::Agrees { .. }
    ));
    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .kept
            .get(&reference),
        Some(&held),
        "the cache handed back a store that had forgotten what its attachments hold"
    );
}

#[test]
fn a_digest_the_name_does_not_avow_is_not_taken_in() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();

    let (reference, _) = an_attachment_that_answers_for_itself(b"lo grabado");
    let other = crate::attach::printed(b"otra cosa");
    for said in [other, "not a digest".into(), String::new()] {
        store
            .append(Op::AttachKept {
                d: crate::event::Held::of(reference.clone(), said, 10),
            })
            .unwrap();
    }

    assert!(
        project(&store_root, &cache_dir).unwrap().kept.is_empty(),
        "a digest that contradicts the name it arrived under was written down"
    );
}

#[test]
fn retiring_an_attachment_forgets_what_it_held() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();

    let body = b"lo grabado";
    let (reference, sha256) = an_attachment_that_answers_for_itself(body);
    store
        .append(Op::AttachKept {
            d: crate::event::Held::of(reference.clone(), sha256, body.len() as u64),
        })
        .unwrap();
    store
        .append(Op::AttachRetire {
            d: reference.clone(),
            why: None,
        })
        .unwrap();

    let state = project(&store_root, &cache_dir).unwrap();
    assert!(
        state.kept.is_empty(),
        "what nothing keeps any more still said what it held"
    );
    assert!(state.retired.contains(&reference));
}

#[test]
fn a_later_word_on_the_same_attachment_stands_and_the_case_is_not_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();

    let body = b"lo grabado";
    let (reference, sha256) = an_attachment_that_answers_for_itself(body);
    for (said, bytes) in [
        (sha256.to_uppercase(), 1),
        (sha256.clone(), body.len() as u64),
    ] {
        store
            .append(Op::AttachKept {
                d: crate::event::Held::of(reference.clone(), said, bytes),
            })
            .unwrap();
    }

    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .kept
            .get(&reference),
        Some(&(sha256, body.len() as u64)),
        "the last word did not stand, or the digest kept the case it arrived in"
    );
}

#[test]
fn who_holds_a_body_survives_the_cache_and_letting_go_takes_it_off_the_list() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");

    let body = b"lo grabado";
    let (reference, sha256) = an_attachment_that_answers_for_itself(body);
    for named in ["dev_a", "dev_b"] {
        let mut store = Store::open(&store_root, DeviceId(named.into())).unwrap();
        store
            .append(Op::AttachKept {
                d: crate::event::Held::of(reference.clone(), sha256.clone(), body.len() as u64),
            })
            .unwrap();
    }

    let held = project(&store_root, &cache_dir).unwrap();
    assert_eq!(
        held.holders.get(&reference).map(|who| who.len()),
        Some(2),
        "both machines said they had it"
    );
    assert!(matches!(
        audit(&store_root, &cache_dir).unwrap(),
        Audit::Agrees { .. }
    ));
    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .holders
            .get(&reference)
            .map(|who| who.len()),
        Some(2),
        "the cache handed back a store that had forgotten who holds what"
    );

    Store::open(&store_root, DeviceId("dev_a".into()))
        .unwrap()
        .append(Op::AttachLetGo {
            d: reference.clone(),
        })
        .unwrap();

    let now = project(&store_root, &cache_dir).unwrap();
    let who = now
        .holders
        .get(&reference)
        .expect("one machine still has it");
    assert_eq!(who.len(), 1, "letting go did not take it off the list");
    assert!(who.contains(&DeviceId("dev_b".into())));
    assert!(
        now.kept.contains_key(&reference),
        "letting go of a copy does not unsay what the file holds"
    );
}

#[test]
fn a_machine_taken_off_the_store_stops_counting_as_one_that_has_it() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");

    let body = b"lo grabado";
    let (reference, sha256) = an_attachment_that_answers_for_itself(body);
    let mut store = Store::open(&store_root, DeviceId("dev_b".into())).unwrap();
    store
        .append(Op::AttachKept {
            d: crate::event::Held::of(reference.clone(), sha256, body.len() as u64),
        })
        .unwrap();
    store
        .append(Op::DeviceRemove {
            d: DeviceId("dev_b".into()),
        })
        .unwrap();

    assert!(
        !project(&store_root, &cache_dir)
            .unwrap()
            .holders
            .contains_key(&reference),
        "a machine nobody counts on any more was still counted as holding a body"
    );
}

#[test]
fn an_attachment_avowed_after_the_cache_was_built_is_not_lost_by_the_tail() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("something first", "a0"),
        })
        .unwrap();

    project(&store_root, &cache_dir).unwrap();

    let body = b"lo grabado";
    let (reference, sha256) = an_attachment_that_answers_for_itself(body);
    let task = Ulid::generate();
    store
        .append_batch(vec![
            Op::AttachKept {
                d: crate::event::Held::of(reference.clone(), sha256.clone(), body.len() as u64),
            },
            Op::TaskAdd {
                id: task,
                d: TaskAdd::new("what the file was kept with", "a1"),
            },
        ])
        .unwrap();

    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .kept
            .get(&reference),
        Some(&(sha256.clone(), body.len() as u64)),
        "the tail was applied onto a warm cache and what it said was thrown away"
    );
    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .kept
            .get(&reference),
        Some(&(sha256, body.len() as u64)),
        "and the cache it stamped as current gives it back missing for good"
    );
}

fn a_key_that_reads_back() -> String {
    let room = tempfile::tempdir().unwrap();
    let paths = crate::Paths::new(room.path().join("data"), room.path().join("config"));
    let key = crate::signing::mine(&paths, &DeviceId("dev_a".into())).unwrap();
    crate::signing::shown(&key)
}

#[test]
fn the_key_a_machine_published_survives_the_cache_and_the_first_one_stands() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let said = a_key_that_reads_back();
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::DeviceJoin {
            d: DeviceId("dev_a".into()),
            k: None,
            p: Some(said.clone()),
        })
        .unwrap();

    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .keys
            .get(&DeviceId("dev_a".into())),
        Some(&said)
    );
    assert!(matches!(
        audit(&store_root, &cache_dir).unwrap(),
        Audit::Agrees { .. }
    ));
    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .keys
            .get(&DeviceId("dev_a".into())),
        Some(&said),
        "the cache handed back a store that had forgotten what a machine publishes"
    );

    store
        .append(Op::DeviceJoin {
            d: DeviceId("dev_a".into()),
            k: None,
            p: Some(a_key_that_reads_back()),
        })
        .unwrap();

    assert_eq!(
        project(&store_root, &cache_dir)
            .unwrap()
            .keys
            .get(&DeviceId("dev_a".into())),
        Some(&said),
        "a second key took the place of the first, which is how a forged history gets washed"
    );
}

#[test]
fn a_key_published_about_somebody_else_is_not_believed() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::DeviceJoin {
            d: DeviceId("dev_b".into()),
            k: None,
            p: Some(a_key_that_reads_back()),
        })
        .unwrap();

    let state = project(&store_root, &cache_dir).unwrap();

    assert!(
        !state.keys.contains_key(&DeviceId("dev_b".into())),
        "one machine spoke for another's key and was believed"
    );
    assert!(state.devices.contains(&DeviceId("dev_b".into())));
}

#[test]
fn what_is_not_a_key_is_not_written_down_as_one() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::DeviceJoin {
            d: DeviceId("dev_a".into()),
            k: None,
            p: Some("not a key at all".into()),
        })
        .unwrap();

    assert!(
        project(&store_root, &cache_dir).unwrap().keys.is_empty(),
        "anything a machine says is a key was taken for one"
    );
}

#[test]
fn tombstones_survive_the_round_trip() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    store.append(Op::TaskDelete { id: f.task }).unwrap();

    let state = project(&f.store_root, &f.cache_dir).unwrap();
    assert!(state.is_erased(f.task));

    let again = project(&f.store_root, &f.cache_dir).unwrap();
    assert!(again.is_erased(f.task), "the cache forgot a deletion");
}

/// An assistant reading the same message again is told the task was let go, and that
/// has to hold on a cache read back as much as on a log replayed.
#[test]
fn the_grave_keeps_what_the_task_was_written_from() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let filed = ulid::Ulid::generate();
    let mut d = crate::event::TaskAdd::new("comprar pan", "a9");
    d.source = Some("wa:msg-4410".into());
    store.append(Op::TaskAdd { id: filed, d }).unwrap();
    store.append(Op::TaskDelete { id: filed }).unwrap();

    let state = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(state.sourced.get("wa:msg-4410"), Some(&filed));
    assert!(state.is_erased(filed));

    let again = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(
        again.sourced.get("wa:msg-4410"),
        Some(&filed),
        "the cache forgot where an erased task came from"
    );
    let light = summarised(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(light.sourced.get("wa:msg-4410"), Some(&filed));
}

/// Erased, filed again from the same message with `again`, erased again: the cache caught
/// up one event at a time must point the source at the later grave, as a replay does.
#[test]
fn a_source_erased_twice_points_at_its_later_grave_however_the_cache_was_built() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let mut filed = Vec::new();
    for _ in 0..2 {
        let id = ulid::Ulid::generate();
        let mut d = crate::event::TaskAdd::new("comprar pan", "a9");
        d.source = Some("wa:msg-4410".into());
        store.append(Op::TaskAdd { id, d }).unwrap();
        project(&f.store_root, &f.cache_dir).unwrap();
        store.append(Op::TaskDelete { id }).unwrap();
        project(&f.store_root, &f.cache_dir).unwrap();
        filed.push(id);
    }

    let caught_up = summarised(&f.store_root, &f.cache_dir).unwrap();
    let replayed = State::replay(&store.read_all().unwrap());
    assert_eq!(replayed.sourced.get("wa:msg-4410"), Some(&filed[1]));
    assert_eq!(
        caught_up.sourced.get("wa:msg-4410"),
        replayed.sourced.get("wa:msg-4410"),
        "the cache and the log disagree on which grave the source points at"
    );
}

#[test]
fn advancing_leaves_the_cache_current_after_a_write() {
    let f = loaded();
    let mut state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();

    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let event = store
        .append(Op::TaskDone {
            id: f.task,
            filled: false,
        })
        .unwrap();
    state.apply(&event);

    let print = advance(
        cache.as_mut(),
        &state,
        std::slice::from_ref(&event),
        &f.store_root,
        false,
    );

    assert_eq!(print, fingerprint(&f.store_root));
    assert!(
        matches!(
            audit(&f.store_root, &f.cache_dir).unwrap(),
            Audit::Agrees { .. }
        ),
        "the cache fell behind the log"
    );
}

#[test]
fn a_summary_that_writes_never_erases_the_bodies_it_left_behind() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();

    let mut light = summarised(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();

    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let event = store
        .append(Op::TaskDone {
            id: f.task,
            filled: false,
        })
        .unwrap();
    light.apply(&event);
    advance(
        cache.as_mut(),
        &light,
        std::slice::from_ref(&event),
        &f.store_root,
        false,
    );

    let whole = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(
        whole,
        State::replay(&store::read_all(&f.store_root).unwrap()),
        "the cache kept a body-less state and called it fresh"
    );
    assert_eq!(whole.tasks[&f.task].log.len(), 2, "the journal was erased");
    assert_eq!(whole.tasks[&f.task].steps.len(), 1, "the steps were erased");
}

#[test]
fn a_summary_keeps_the_volume_it_was_handed() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();

    let mut light = summarised(&f.store_root, &f.cache_dir).unwrap();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let event = store
        .append(Op::TaskDone {
            id: f.task,
            filled: false,
        })
        .unwrap();
    light.apply(&event);

    let task = &light.tasks[&f.task];
    assert_eq!(task.journal_count(), 2, "the volume was recounted from air");
    assert_eq!((task.step_count().done, task.step_count().all), (0, 1));
}

/// The tombstone table gained a column this schema: a cache written before it must be
/// rebuilt whole, or every write into it fails and the cache never loads again.
#[test]
fn a_cache_from_an_older_schema_is_rebuilt_rather_than_left_dead() {
    let f = loaded();
    std::fs::create_dir_all(&f.cache_dir).unwrap();
    let db = Connection::open(f.cache_dir.join("read.db")).unwrap();
    db.execute_batch(
        "CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE tombstone(id TEXT PRIMARY KEY);
             INSERT INTO meta VALUES ('schema', '1');",
    )
    .unwrap();
    drop(db);

    project(&f.store_root, &f.cache_dir).unwrap();

    let print = fingerprint(&f.store_root);
    let cache = Cache::open(&f.cache_dir).unwrap().unwrap();
    assert_eq!(
        cache.meta("schema").as_deref(),
        Some(SCHEMA.to_string().as_str())
    );
    assert!(
        cache.load(&print, true).is_some(),
        "the cache loads again after the rebuild"
    );
}

#[test]
fn a_gist_outlives_a_schema_that_moved() {
    let f = loaded();
    let cache = Cache::open(&f.cache_dir).unwrap().unwrap();
    let said = crate::docs::Gist {
        print: "abc".into(),
        summary: "the roof, and who pays for it".into(),
        notes: String::new(),
        at: jiff::Timestamp::UNIX_EPOCH,
        by: None,
    };
    assert!(cache.note_gist("mac0-0001", &said));
    let card = crate::docs::Card::read_from("# Roof\n\nwho pays\n");
    cache.note_card("mac0-0001", (7, 7), &card, "roof who pays");
    assert!(cache.card("mac0-0001", (7, 7)).is_some());
    drop(cache);

    let db = Connection::open(f.cache_dir.join("read.db")).unwrap();
    db.execute("INSERT OR REPLACE INTO meta VALUES ('schema', '1')", [])
        .unwrap();
    drop(db);

    let cache = Cache::open(&f.cache_dir).unwrap().unwrap();
    assert!(
        cache.card("mac0-0001", (7, 7)).is_none(),
        "the rebuild did not run, so nothing was put to the test"
    );
    assert_eq!(
        cache.gist("mac0-0001").map(|one| one.summary),
        Some(said.summary),
        "the rebuild threw the agents' margin away"
    );
}

#[test]
fn a_gist_whose_document_is_gone_is_forgotten_even_without_a_card() {
    let f = loaded();
    let cache = Cache::open(&f.cache_dir).unwrap().unwrap();
    let said = crate::docs::Gist {
        print: "abc".into(),
        summary: "gone".into(),
        notes: String::new(),
        at: jiff::Timestamp::UNIX_EPOCH,
        by: None,
    };
    assert!(cache.note_gist("mac0-0009", &said));

    cache.forget_cards(&std::collections::BTreeSet::new());
    assert!(cache.gist("mac0-0009").is_none());
}

#[test]
fn a_summary_keeps_the_conversion_it_was_handed() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskDone {
            id: f.task,
            filled: false,
        })
        .unwrap();
    store
        .append(Op::TaskUpdate {
            id: f.task,
            d: crate::event::TaskPatch {
                read_as: Some(Some(crate::Reading::Trace)),
                ..Default::default()
            },
        })
        .unwrap();
    project(&f.store_root, &f.cache_dir).unwrap();

    let mut light = summarised(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(light.tasks[&f.task].read_as, Some(crate::Reading::Trace));
    assert_eq!(light.tasks[&f.task].reading(), crate::Reading::Trace);

    let event = store
        .append(Op::TaskUpdate {
            id: f.task,
            d: crate::event::TaskPatch {
                title: Some("retitled while light".into()),
                ..Default::default()
            },
        })
        .unwrap();
    light.apply(&event);
    assert_eq!(
        light.tasks[&f.task].read_as,
        Some(crate::Reading::Trace),
        "a patch in summary mode does not shake the conversion off"
    );
}

#[test]
fn a_cache_remembers_where_each_agent_lives() {
    let f = loaded();
    let agent = DeviceId("dev_agent".into());
    let mut store = Store::open(&f.store_root, agent.clone()).unwrap();
    store
        .append_batch(vec![
            Op::DeviceJoin {
                d: agent.clone(),
                k: Some(crate::event::DeviceKind::Agent),
                p: None,
            },
            Op::DeviceHost {
                d: agent.clone(),
                of: DeviceId("dev_a".into()),
                p: None,
            },
        ])
        .unwrap();
    project(&f.store_root, &f.cache_dir).unwrap();

    let light = summarised(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(light.hosts.get(&agent), Some(&DeviceId("dev_a".into())));
}

#[test]
fn a_host_said_in_a_tail_is_still_known_at_the_next_open() {
    let f = loaded();
    let agent = DeviceId("dev_agent".into());
    Store::open(&f.store_root, agent.clone())
        .unwrap()
        .append(Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        })
        .unwrap();
    project(&f.store_root, &f.cache_dir).unwrap();

    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::DeviceHost {
            d: agent.clone(),
            of: DeviceId("dev_a".into()),
            p: None,
        })
        .unwrap();
    store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("after the host was said", "a1"),
        })
        .unwrap();

    let caught = project(&f.store_root, &f.cache_dir).unwrap();
    let opened = project(&f.store_root, &f.cache_dir).unwrap();
    let light = summarised(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(caught.hosts.get(&agent), Some(&DeviceId("dev_a".into())));
    assert_eq!(
        opened.hosts, caught.hosts,
        "a tail applied on a warm cache must leave the host where a replay would"
    );
    assert_eq!(light.hosts, caught.hosts);
}

#[test]
fn a_summary_keeps_the_door_to_agents_it_was_handed() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskUpdate {
            id: f.task,
            d: crate::event::TaskPatch {
                open_to_agents: Some(true),
                ..Default::default()
            },
        })
        .unwrap();
    project(&f.store_root, &f.cache_dir).unwrap();

    let light = summarised(&f.store_root, &f.cache_dir).unwrap();
    assert!(light.tasks[&f.task].open_to_agents);
}

#[test]
fn a_write_that_is_not_carried_leaves_the_cache_behind() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();

    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskDone {
            id: f.task,
            filled: false,
        })
        .unwrap();

    assert!(matches!(
        audit(&f.store_root, &f.cache_dir).unwrap(),
        Audit::Stale { .. }
    ));
}

#[test]
fn a_state_that_was_overtaken_is_thrown_away_instead_of_carried() {
    let f = loaded();
    let state = project(&f.store_root, &f.cache_dir).unwrap();

    let mut theirs = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let event = theirs
        .append(Op::TaskDone {
            id: f.task,
            filled: false,
        })
        .unwrap();

    let mut cache = Cache::open(&f.cache_dir).unwrap();
    advance(
        cache.as_mut(),
        &state,
        std::slice::from_ref(&event),
        &f.store_root,
        true,
    );

    let fresh = Cache::open(&f.cache_dir).unwrap().unwrap();
    assert!(
        fresh.load(&fingerprint(&f.store_root), true).is_none(),
        "a cache written from an overtaken state must not answer as fresh"
    );
}

#[test]
fn one_file_growing_is_told_apart_on_either_platform() {
    let mac = |n: u64, m: u64| {
        format!(
            "/Users/mario/Library/Tisty/store/dev_a/0001.tisty:{n}|/Users/mario/Library/Tisty/store/dev_a/active.tisty:{m}"
        )
    };
    let found = grown(&mac(8330, 3936), &mac(8330, 4100)).expect("a tail on macOS");
    let [(at, from)] = found.as_slice() else {
        panic!("one file grew: {found:?}")
    };
    assert_eq!(*from, 3936);
    assert_eq!(
        at.to_str(),
        Some("/Users/mario/Library/Tisty/store/dev_a/active.tisty")
    );

    let win = |n: u64, m: u64| {
        format!(
            "D:\\Code\\Tisty\\store\\dev_a\\0001.tisty:{n}|D:\\Code\\Tisty\\store\\dev_a\\active.tisty:{m}"
        )
    };
    let found =
        grown(&win(8330, 3936), &win(8330, 4100)).expect("a drive letter is not a separator");
    let [(at, from)] = found.as_slice() else {
        panic!("one file grew: {found:?}")
    };
    assert_eq!(*from, 3936);
    assert_eq!(at.to_str(), Some(r"D:\Code\Tisty\store\dev_a\active.tisty"));
}

#[test]
fn every_file_that_grew_is_told_and_nothing_else_is() {
    let two = |n: u64, m: u64| format!("/s/a.tisty:{n}|/s/b.tisty:{m}");
    assert_eq!(
        grown(&two(10, 20), &two(11, 21)),
        Some(vec![
            (std::path::PathBuf::from("/s/a.tisty"), 10),
            (std::path::PathBuf::from("/s/b.tisty"), 20),
        ]),
        "two files grew"
    );
    assert!(
        grown(&two(10, 20), &two(11, 19)).is_none(),
        "one grew and one shrank"
    );
    assert!(
        grown(&two(10, 20), &two(10, 19)).is_none(),
        "a file that shrank"
    );
    assert!(
        grown(&two(10, 20), &two(10, 20)).is_none(),
        "nothing changed"
    );
    assert!(
        grown(&two(10, 20), "/s/a.tisty:10|/s/b.tisty:20|/s/c.tisty:5").is_none(),
        "a file appeared"
    );
    assert!(grown("", &two(10, 20)).is_none(), "no cache to catch up");
    assert!(
        grown("/s/a.tisty:0", "/s/a.tisty:9").is_none(),
        "a file that was empty has no line to land after"
    );
}

#[test]
fn a_key_compares_as_its_parts_do() {
    let one = |at: i64, who: &str, seq: u64| {
        let mut event = crate::Event::new(
            crate::event::DeviceId(who.into()),
            jiff::Timestamp::from_second(at).unwrap(),
            crate::Op::TaskReopen {
                id: ulid::Ulid::generate(),
            },
        );
        event.seq = seq;
        keyed(&event).unwrap()
    };
    assert!(
        one(10, "dev_a", 1) < one(11, "dev_a", 1),
        "an earlier second sorts first"
    );
    assert!(
        one(10, "dev_a", 1) < one(10, "dev_b", 1),
        "a tie breaks by device"
    );
    assert!(
        one(10, "dev_a", 2) < one(10, "dev_a", 30),
        "seq is not compared as text"
    );
    assert!(
        one(10, "dev_a", 9) < one(10, "dev_b", 1),
        "device outranks seq"
    );
    assert!(
        one(10, "dev_a", 1) < one(10, "dev_a1", 1),
        "a device id that is another's prefix must not invert the order"
    );
}

#[test]
fn the_mark_only_ever_climbs() {
    let room = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(room.path()).unwrap().unwrap();
    cache.mark("b");
    cache.mark("a");
    assert_eq!(
        cache.meta("last_key").as_deref(),
        Some("b"),
        "a batch of fresh events must not lower what the cache already holds"
    );
    cache.mark("c");
    assert_eq!(cache.meta("last_key").as_deref(), Some("c"));
}

#[test]
fn a_write_another_process_finishes_meanwhile_does_not_cost_the_cache_its_rows() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let mut state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let said = store
        .append(Op::TaskLog {
            id: f.task,
            d: LogAdd::new(Ulid::generate(), "the window wrote while the assistant did"),
        })
        .unwrap();
    state.apply(&said);

    let other = rusqlite::Connection::open(f.cache_dir.join("read.db")).unwrap();
    other
        .execute_batch("BEGIN IMMEDIATE; INSERT OR REPLACE INTO meta VALUES ('elsewhere', 'x');")
        .unwrap();
    let finishing = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        other.execute_batch("COMMIT").unwrap();
    });
    let print = advance(cache.as_mut(), &state, &[said], &f.store_root, false);
    finishing.join().unwrap();

    let cache = cache.unwrap();
    assert_eq!(cache.meta("fingerprint"), Some(print));
}

#[test]
fn who_the_person_is_comes_back_from_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let seed = tisty_share_proto::seed::Seed::from_bytes(&[7; 32]);
    let key = tisty_share_proto::identity::ShareKey::from_bytes(&[8; 32]);
    let now = jiff::Timestamp::from_second(100).unwrap();
    let mut state = State::default();
    state
        .persons
        .keys
        .insert(crate::DeviceId("dev_a".into()), vec![key.shown()]);
    state
        .persons
        .certificates
        .push(seed.root().certify(&key.public(), now));
    state
        .persons
        .revocations
        .push(seed.root().revoke(&key.public(), now));

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(back.persons, state.persons, "who the person is was lost");
}

#[test]
fn an_empty_step_never_calls_a_cache_current_that_fell_behind() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let was = cache.as_ref().unwrap().meta("fingerprint");
    store
        .append(Op::TaskLog {
            id: f.task,
            d: LogAdd::new(Ulid::generate(), "written where this cache did not look"),
        })
        .unwrap();

    advance(cache.as_mut(), &state, &[], &f.store_root, false);

    assert_eq!(cache.unwrap().meta("fingerprint"), was);
}

#[test]
fn the_version_each_machine_runs_comes_back_from_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let mut state = State::default();
    state
        .runs
        .insert(crate::DeviceId("dev_a".into()), "1.34.0".into());

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(back.runs, state.runs, "the versions were lost");
}

#[test]
fn the_stores_said_to_be_sealed_come_back_from_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let mut state = State::default();
    state.sealed.insert("store_one".into(), "key_a".into());

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(back.sealed, state.sealed, "the sealed stores were lost");
}

#[test]
fn when_each_machine_last_wrote_comes_back_from_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let mut state = State::default();
    state
        .heard
        .insert(crate::DeviceId("dev_a".into()), 1_761_400_000);

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(back.heard, state.heard, "when the machines wrote was lost");
}

#[test]
fn a_cache_carried_forward_one_event_at_a_time_still_agrees_on_when_each_machine_wrote() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let mut state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let later = store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("call the bank", "a1"),
        })
        .unwrap();
    state.apply(&later);

    advance(cache.as_mut(), &state, &[later], &f.store_root, false);

    assert!(
        matches!(
            crate::cache::audit(&f.store_root, &f.cache_dir).unwrap(),
            crate::cache::Audit::Agrees { .. }
        ),
        "the cache diverged from the log"
    );
}

#[test]
fn when_each_cloud_was_said_sealed_comes_back_from_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let mut state = State::default();
    state.sealed_at.insert("store_one".into(), 1_761_400_000);

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(
        back.sealed_at, state.sealed_at,
        "when the cloud was sealed was lost"
    );
}

#[test]
fn the_diary_s_door_survives_the_cache_whether_built_whole_or_advanced_by_a_write() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let mut state = State::replay(&store.read_all().unwrap());
    for open in [true, false] {
        let door = store.append(Op::DiaryAgents { open }).unwrap();
        let beside = store
            .append(Op::TaskAdd {
                id: Ulid::generate(),
                d: TaskAdd::new("written in the same round", "a1"),
            })
            .unwrap();
        state.apply(&door);
        state.apply(&beside);
        advance(
            cache.as_mut(),
            &state,
            &[door, beside],
            &f.store_root,
            false,
        );
        let opened = project(&f.store_root, &f.cache_dir).unwrap();
        assert_eq!(opened.diary_open, open, "the cache kept an old door");
    }
}

#[test]
fn the_policies_survive_the_cache_whether_built_whole_or_advanced_by_a_write() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let mut state = State::replay(&store.read_all().unwrap());
    let after = crate::policy::POLICY_FROM.as_millisecond();
    for (n, agents) in ["ask", "open", "closed"].into_iter().enumerate() {
        let word = Event::new(
            DeviceId("dev_a".into()),
            jiff::Timestamp::from_millisecond(after + n as i64 * 1_000).unwrap(),
            Op::DocPolicy(crate::policy::Declared {
                kind: crate::policy::DIARY.into(),
                d: crate::policy::Word::from(serde_json::json!({ "agents": agents })),
            }),
        );
        store.append_event(&word).unwrap();
        state.apply(&word);
        advance(cache.as_mut(), &state, &[word], &f.store_root, false);
        let opened = project(&f.store_root, &f.cache_dir).unwrap();
        assert_eq!(
            opened.policies, state.policies,
            "the cache kept old policies"
        );
        assert_eq!(opened.diary_open, agents == "open");
        assert!(opened.policies.told_by_doc_policy);

        cache.as_mut().unwrap().invalidate();
        let whole = project(&f.store_root, &f.cache_dir).unwrap();
        assert_eq!(
            whole.policies, state.policies,
            "a whole rebuild read them otherwise"
        );
    }
}

#[test]
fn an_agent_s_note_survives_the_cache_whether_built_whole_or_advanced_by_a_write() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let doc = Ulid::generate();
    store
        .append(Op::DocAdd {
            id: doc,
            d: crate::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: "a3f1-0001".into(),
                order: "a0".into(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    let said = |summary: &str| Op::DocGist {
        id: doc,
        d: crate::event::Gist {
            print: "print".into(),
            summary: summary.into(),
            notes: String::new(),
        },
    };
    store.append(said("built whole")).unwrap();
    project(&f.store_root, &f.cache_dir).unwrap();
    let whole = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(whole.agent_notes[&doc].summary, "built whole");

    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let mut state = whole;
    let note = store.append(said("advanced by a write")).unwrap();
    state.apply(&note);
    advance(cache.as_mut(), &state, &[note], &f.store_root, false);

    let advanced = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(advanced.agent_notes[&doc].summary, "advanced by a write");
}

#[test]
fn a_proposal_survives_the_cache_and_a_settled_one_leaves_no_row() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let doc = Ulid::generate();
    store
        .append(Op::DocAdd {
            id: doc,
            d: crate::event::DocAdd {
                file: "a3f1-0001".into(),
                order: "a0".into(),
                ..Default::default()
            },
        })
        .unwrap();
    let proposed = |body: Option<&str>, settles: Option<String>| Op::DocProposal {
        id: doc,
        d: crate::event::Proposal {
            body: body.map(str::to_string),
            base: None,
            settles,
            taken: false,
        },
    };
    store.append(proposed(Some("built whole"), None)).unwrap();
    project(&f.store_root, &f.cache_dir).unwrap();
    let whole = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(whole.proposals[&doc].body, "built whole");

    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let mut state = whole;
    let settled = store
        .append(proposed(
            None,
            Some(crate::docs::print_of_text("built whole")),
        ))
        .unwrap();
    state.apply(&settled);
    advance(cache.as_mut(), &state, &[settled], &f.store_root, false);

    let advanced = project(&f.store_root, &f.cache_dir).unwrap();
    assert!(advanced.proposals.is_empty());
}

#[test]
fn where_an_approved_text_came_from_survives_the_cache_whether_built_whole_or_advanced_by_a_write()
{
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let doc = Ulid::generate();
    store
        .append(Op::DocAdd {
            id: doc,
            d: crate::event::DocAdd {
                file: "a3f1-0001".into(),
                order: "a0".into(),
                ..Default::default()
            },
        })
        .unwrap();
    let proposal = |body: Option<&str>, settles: Option<String>, taken: bool| Op::DocProposal {
        id: doc,
        d: crate::event::Proposal {
            body: body.map(str::to_string),
            base: None,
            settles,
            taken,
        },
    };
    store
        .append(proposal(Some("built whole"), None, false))
        .unwrap();
    let mut state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let settled = store
        .append(proposal(
            None,
            Some(crate::docs::print_of_text("built whole")),
            true,
        ))
        .unwrap();
    state.apply(&settled);
    assert_eq!(state.came.len(), 1);
    advance(cache.as_mut(), &state, &[settled], &f.store_root, false);

    let opened = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(opened.came, state.came);
    assert_eq!(
        opened.came[&doc].print,
        crate::docs::print_of_text("built whole")
    );
    let rebuilt = State::replay(&store.read_all().unwrap());
    assert_eq!(rebuilt.came, state.came);
}

#[test]
fn asking_for_documents_with_no_words_never_hands_sqlite_a_query_without_a_condition() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::open(dir.path()).unwrap().expect("a cache opens");

    assert_eq!(cache.holding(&[]), Some(Vec::new()));
    assert_eq!(cache.holding(&["report".to_string()]), Some(Vec::new()));
}

#[test]
fn what_the_person_passed_in_pick_up_survives_the_cache_whether_built_whole_or_advanced_by_a_write()
{
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let mut state = State::replay(&store.read_all().unwrap());
    let (first, second) = (crate::TaskId::generate(), crate::TaskId::generate());
    for (task, second_seen) in [(first, 1_760_000_100), (second, 1_760_000_200)] {
        let seen = jiff::Timestamp::from_second(second_seen).unwrap();
        let pass = store.append(Op::RelayPass { task, seen }).unwrap();
        let beside = store
            .append(Op::TaskAdd {
                id: Ulid::generate(),
                d: TaskAdd::new("written in the same round", "a1"),
            })
            .unwrap();
        state.apply(&pass);
        state.apply(&beside);
        advance(
            cache.as_mut(),
            &state,
            &[pass, beside],
            &f.store_root,
            false,
        );
        let opened = project(&f.store_root, &f.cache_dir).unwrap();
        assert!(
            opened.relay_passed.contains_key(&task),
            "the cache lost a pass"
        );
        assert_eq!(opened.relay_passed.get(&task), Some(&seen));
        assert_eq!(opened.relay_passed, state.relay_passed);
    }
    assert_eq!(state.relay_passed.len(), 2);
}

#[test]
fn a_document_put_away_with_its_task_reads_back_from_the_cache_as_the_log_has_it() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let doc = Ulid::generate();
    let page = Ulid::generate();
    let twin = Ulid::generate();
    let anchor_body = format!("---\nlang: en\nwith_task: {}\n---\n# Plan\n", f.task);
    let twin_body = "---\nlang: es\n---\n# Plan\n";
    for (id, file, page_of, said) in [
        (doc, "a3f1-0001", None, anchor_body.as_str()),
        (page, "a3f1-0002", Some(doc), "# Page\n"),
        (twin, "a3f1-0003", None, twin_body),
    ] {
        store
            .append(Op::DocAdd {
                id,
                d: crate::event::DocAdd {
                    file: file.into(),
                    order: "a0".into(),
                    page_of,
                    said: Some(crate::event::Said::of(said)),
                    ..Default::default()
                },
            })
            .unwrap();
    }
    store
        .append(Op::DocTongue {
            id: twin,
            d: crate::event::Tongue { of: Some(doc) },
        })
        .unwrap();

    let mut state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    assert_eq!(state.docs[&doc].with_task, Some(f.task));
    assert_eq!(state.docs[&twin].translation_of, Some(doc));

    let steps = [
        (
            Op::TaskDone {
                id: f.task,
                filled: false,
            },
            true,
            true,
        ),
        (Op::TaskReopen { id: f.task }, false, true),
        (
            Op::TaskDone {
                id: f.task,
                filled: false,
            },
            true,
            true,
        ),
        // Deleting the task leaves the cache behind, so the log is read again.
        (Op::TaskDelete { id: f.task }, true, false),
    ];
    for (op, away, served) in steps {
        let step = format!("{op:?}");
        let event = store.append(op).unwrap();
        state.apply(&event);
        advance(cache.as_mut(), &state, &[event], &f.store_root, false);

        // Agreeing with the log proves nothing about the rows unless they were the ones read.
        let held = Cache::open(&f.cache_dir).unwrap().unwrap();
        assert_eq!(
            held.load(&fingerprint(&f.store_root), true).is_some(),
            served,
            "the cache was not where it should be after {step}"
        );

        let cached = project(&f.store_root, &f.cache_dir).unwrap();
        let replayed = State::replay(&store::read_all(&f.store_root).unwrap());

        assert_eq!(
            cached, replayed,
            "the cache disagrees with the log after {step}"
        );
        for one in [doc, page, twin] {
            assert!(
                cached.docs.contains_key(&one),
                "a document was lost after {step}"
            );
        }
        assert_eq!(cached.docs[&doc].with_task, Some(f.task));
        assert_eq!(cached.docs[&page].page_of, Some(doc));
        assert_eq!(cached.docs[&twin].translation_of, Some(doc));
        assert_eq!(
            cached.gone_with_its_mother(&cached.docs[&doc]) || cached.docs[&doc].archived,
            away,
            "the document is not where the log has it after {step}"
        );
    }
    let last = project(&f.store_root, &f.cache_dir).unwrap();
    assert!(
        last.docs[&doc].archived,
        "deleting the task left its document out of the archive"
    );
}

fn a_diary_in(room: &std::path::Path) -> std::path::PathBuf {
    let at = room.join("tisty.log");
    crate::witness::keeps(at.clone(), true);
    at
}

fn what_the_diary_says(at: &std::path::Path) -> String {
    crate::witness::stops();
    std::fs::read_to_string(at).unwrap_or_default()
}

fn a_canary_task(f: &Fixture, title: &str) {
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new(title, "a9"),
        })
        .unwrap();
}

#[test]
fn a_projection_says_how_the_cache_stood() {
    let f = loaded();

    let (_, first) = project_telling(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(first, Read::Rebuilt);

    let (_, second) = project_telling(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(second, Read::Fresh);

    a_canary_task(&f, "CANARIO-7f3a later");
    let (state, third) = project_telling(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(third, Read::CaughtUp);
    assert_eq!(state.tasks.len(), 2);
}

#[test]
fn a_cache_that_cannot_be_opened_is_told_as_uncached() {
    let f = loaded();
    std::fs::write(&f.cache_dir, b"not a directory").unwrap();

    let (state, read) = project_telling(&f.store_root, &f.cache_dir).unwrap();

    assert_eq!(read, Read::Uncached);
    assert_eq!(state.tasks.len(), 1);
}

#[test]
fn the_codes_a_read_is_told_by_are_the_ones_the_log_documents() {
    assert_eq!(Read::Fresh.code(), "fresh");
    assert_eq!(Read::CaughtUp.code(), "caught-up");
    assert_eq!(Read::Rebuilt.code(), "rebuilt");
    assert_eq!(Read::Uncached.code(), "none");
}

#[test]
fn a_cache_of_another_schema_says_from_which_to_which_and_nothing_of_the_tasks() {
    let _alone = crate::witness::ALONE
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let f = loaded();
    a_canary_task(&f, "CANARIO-7f3a title");
    let room = tempfile::tempdir().unwrap();
    let at = a_diary_in(room.path());
    std::fs::create_dir_all(&f.cache_dir).unwrap();
    let db = Connection::open(f.cache_dir.join("read.db")).unwrap();
    db.execute_batch(
        "CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
         INSERT INTO meta VALUES ('schema', '3');",
    )
    .unwrap();
    drop(db);

    project(&f.store_root, &f.cache_dir).unwrap();

    let diary = what_the_diary_says(&at);
    let line = diary
        .lines()
        .find(|line| {
            line.contains("an older cache was cleared for this version's schema")
                && line.contains("from=3")
        })
        .unwrap_or_else(|| panic!("{diary}"));
    assert!(line.contains(&format!("to={SCHEMA}")), "{line}");
    assert!(!diary.contains("CANARIO"), "{diary}");
}

#[test]
fn a_schema_that_is_not_a_number_is_not_repeated() {
    let _alone = crate::witness::ALONE
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let f = loaded();
    let room = tempfile::tempdir().unwrap();
    let at = a_diary_in(room.path());
    std::fs::create_dir_all(&f.cache_dir).unwrap();
    let db = Connection::open(f.cache_dir.join("read.db")).unwrap();
    db.execute_batch(
        "CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
         INSERT INTO meta VALUES ('schema', 'CANARIO-7f3a');",
    )
    .unwrap();
    drop(db);

    project(&f.store_root, &f.cache_dir).unwrap();

    let diary = what_the_diary_says(&at);
    assert!(diary.contains("from=other"), "{diary}");
    assert!(!diary.contains("CANARIO"), "{diary}");
}

#[test]
fn a_cache_that_disagrees_with_the_store_is_warned_with_counts_and_no_titles() {
    let _alone = crate::witness::ALONE
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let f = loaded();
    a_canary_task(&f, "CANARIO-7f3a title");
    project(&f.store_root, &f.cache_dir).unwrap();
    let db = Connection::open(f.cache_dir.join("read.db")).unwrap();
    db.execute("DELETE FROM task WHERE doc LIKE '%CANARIO%'", [])
        .unwrap();
    drop(db);
    let room = tempfile::tempdir().unwrap();
    let at = a_diary_in(room.path());

    let audited = audit(&f.store_root, &f.cache_dir).unwrap();

    let diary = what_the_diary_says(&at);
    assert!(matches!(audited, Audit::Diverged { .. }));
    let line = diary
        .lines()
        .find(|line| line.contains("the cache disagreed with the store"))
        .unwrap_or_else(|| panic!("{diary}"));
    assert!(line.contains(" WARN "), "{line}");
    assert!(line.contains("tasks_cached=1"), "{line}");
    assert!(line.contains("tasks_stored=2"), "{line}");
    assert!(!diary.contains("CANARIO"), "{diary}");
}

#[test]
fn a_cache_that_agrees_says_nothing() {
    let _alone = crate::witness::ALONE
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();
    let room = tempfile::tempdir().unwrap();
    let at = a_diary_in(room.path());

    audit(&f.store_root, &f.cache_dir).unwrap();

    let diary = what_the_diary_says(&at);
    assert!(!diary.contains("disagreed"), "{diary}");
}

#[test]
fn a_whole_a_part_layered_after_the_cache_was_built_comes_back_layered() {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    let whole = Ulid::generate();
    let mut old = crate::event::Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::now(),
        Op::TaskAdd {
            id: whole,
            d: TaskAdd::new("a whole of an older build", "a0"),
        },
    );
    old.version = crate::event::LAYERED_FROM - 1;
    store.append_event(&old).unwrap();

    assert!(!project(&store_root, &cache_dir).unwrap().tasks[&whole].layered);

    let mut d = TaskAdd::new("its first part", "a1");
    d.part_of = Some(whole);
    store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d,
        })
        .unwrap();

    assert!(project(&store_root, &cache_dir).unwrap().tasks[&whole].layered);
    assert!(
        project(&store_root, &cache_dir).unwrap().tasks[&whole].layered,
        "and the cache it stamped as current gives it back unlayered"
    );
}

fn noted(store_root: &std::path::Path, task: Ulid, body: &str) {
    let mut store = Store::open(store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskLog {
            id: task,
            d: LogAdd::new(Ulid::generate(), body),
        })
        .unwrap();
}

fn notes(state: &State, task: Ulid) -> Vec<Ulid> {
    state.tasks[&task].log.iter().map(|e| e.id).collect()
}

fn as_the_log_says(f: &Fixture) -> Vec<Ulid> {
    notes(
        &State::replay(&store::read_all(&f.store_root).unwrap()),
        f.task,
    )
}

#[test]
fn a_note_another_process_caught_up_while_this_one_read_the_cache_is_not_taken_twice() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();
    noted(
        &f.store_root,
        f.task,
        "an agent wrote this while the window was open",
    );

    // The window reads the cache from before the note just as the agent catches it up.
    let (store_root, cache_dir) = (f.store_root.clone(), f.cache_dir.clone());
    step_in("rows", move || {
        project(&store_root, &cache_dir).unwrap();
    });
    let seen = project(&f.store_root, &f.cache_dir).unwrap();

    assert_eq!(
        notes(&seen, f.task),
        as_the_log_says(&f),
        "the window shows it twice"
    );
    let again = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(
        notes(&again, f.task),
        as_the_log_says(&f),
        "the cache keeps it twice"
    );
}

#[test]
fn a_rebuild_that_read_past_its_fingerprint_is_not_caught_up_twice() {
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();
    Cache::open(&f.cache_dir).unwrap().unwrap().invalidate();
    noted(&f.store_root, f.task, "read by the rebuild");

    // A note lands after the rebuild took its fingerprint and before it read the log, and
    // another process reads the cache the moment the rebuild has written it.
    let store_root = f.store_root.clone();
    let task = f.task;
    step_in("print", move || {
        noted(&store_root, task, "landed mid-rebuild")
    });
    let (store_root, cache_dir) = (f.store_root.clone(), f.cache_dir.clone());
    step_in("stored", move || {
        project(&store_root, &cache_dir).unwrap();
    });
    project(&f.store_root, &f.cache_dir).unwrap();

    let again = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(
        notes(&again, f.task),
        as_the_log_says(&f),
        "the cache keeps a note twice"
    );
}

#[test]
fn who_dropped_a_task_survives_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let mut state = State::default();
    let id = ulid::Ulid::generate();
    let mut task = crate::Task::new(id, "migrate the billing database", "a0");
    task.status = crate::model::Status::Dropped;
    task.dropped_by = Some(crate::model::Owner::Agent);
    state.tasks.insert(id, task);

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(back.tasks[&id].dropped_by, Some(crate::model::Owner::Agent));
    assert!(back.tasks[&id].dropped_by_agent());
}

#[test]
fn a_word_about_a_trashed_document_reaches_the_row_the_cache_keeps_of_it() {
    let f = loaded();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let doc = Ulid::generate();
    store
        .append(Op::DocAdd {
            id: doc,
            d: crate::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: "a3f1-0001".into(),
                order: "a0".into(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    store
        .append(Op::DocTrash {
            id: doc,
            with: None,
        })
        .unwrap();

    let mut state = project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    assert!(state.trash.contains_key(&doc));
    let said = store
        .append(Op::DocSaid {
            id: doc,
            d: crate::event::Said::of("# dicho en la papelera"),
        })
        .unwrap();
    state.apply(&said);
    advance(cache.as_mut(), &state, &[said], &f.store_root, false);

    let again = project(&f.store_root, &f.cache_dir).unwrap();

    assert_eq!(
        again.trash.get(&doc),
        state.trash.get(&doc),
        "the cache kept the row as it was before the word"
    );
    assert_eq!(
        again.trash[&doc].kept.title.as_deref(),
        Some("dicho en la papelera")
    );
}

#[test]
fn what_the_cache_gives_back_still_knows_the_pages_waiting_to_hang_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut cache = Cache::open(dir.path()).unwrap().expect("a cache opens");
    let mut state = State::default();
    let page = ulid::Ulid::generate();
    let book = ulid::Ulid::generate();
    let home = ulid::Ulid::generate();
    state.unhung.insert(page, (book, Some(home)));

    cache.store(&state, "print").unwrap();
    let back = cache.load("print", true).expect("the cache had it");

    assert_eq!(back.unhung, state.unhung);
}

#[test]
fn the_asks_survive_the_cache_whether_built_whole_or_advanced_by_a_write() {
    use crate::policy::asks::{Answer, Asking, Reach, Step};
    let f = loaded();
    project(&f.store_root, &f.cache_dir).unwrap();
    let mut cache = Cache::open(&f.cache_dir).unwrap();
    let mut store = Store::open(&f.store_root, DeviceId("dev_a".into())).unwrap();
    let mut state = State::replay(&store.read_all().unwrap());
    let after = crate::policy::POLICY_FROM.as_millisecond();
    let agent = DeviceId("dev_agent".into());
    let (id, doc) = (Ulid::generate(), Ulid::generate());
    let words = [
        (
            agent.clone(),
            Op::DeviceJoin {
                d: agent.clone(),
                k: Some(crate::event::DeviceKind::Agent),
                p: None,
            },
        ),
        (
            agent.clone(),
            Op::DocAsk(Asking {
                id,
                d: Step::Ask { doc },
            }),
        ),
        (
            DeviceId("dev_a".into()),
            Op::DocAsk(Asking {
                id,
                d: Step::Answer(Answer {
                    yes: true,
                    reach: Reach::Once,
                }),
            }),
        ),
        (agent.clone(), Op::DocAsk(Asking { id, d: Step::Spend })),
    ];
    let mut agents_store = Store::open(&f.store_root, agent.clone()).unwrap();
    for (n, (by, op)) in words.into_iter().enumerate() {
        let word = Event::new(
            by.clone(),
            jiff::Timestamp::from_millisecond(after + n as i64 * 1_000).unwrap(),
            op,
        );
        match by == agent {
            true => agents_store.append_event(&word).unwrap(),
            false => store.append_event(&word).unwrap(),
        }
        state.apply(&word);
        advance(cache.as_mut(), &state, &[word], &f.store_root, false);
        let opened = project(&f.store_root, &f.cache_dir).unwrap();
        assert_eq!(opened.asks, state.asks, "the cache kept old asks at {n}");
    }
    assert!(state.asks.asked[&id].spent);
    cache.as_mut().unwrap().invalidate();
    let whole = project(&f.store_root, &f.cache_dir).unwrap();
    assert_eq!(
        whole.asks, state.asks,
        "a whole rebuild read them otherwise"
    );
}
