use tisty_core::event::{DeviceId, TaskAdd, TaskPatch};
use tisty_core::{Op, Store, cache};
use ulid::Ulid;

fn seeded(root: &std::path::Path, many: usize) -> Store {
    let mut store = Store::open(root, DeviceId("dev_a".into())).unwrap();
    for lot in 0..(many / 5_000).max(1) {
        let ops: Vec<Op> = (0..many.min(5_000))
            .map(|n| Op::TaskAdd {
                id: Ulid::generate(),
                d: TaskAdd::new(format!("t {lot}-{n}"), "a0"),
            })
            .collect();
        store.append_batch(ops).unwrap();
    }
    store
}

#[test]
fn catching_up_lands_where_a_full_replay_would() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let store = seeded(&store_root, 20_000);
    let _ = cache::project(&store_root, &cache_dir).unwrap();

    let mut outside = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    let watched = Ulid::generate();
    outside
        .append(Op::TaskAdd {
            id: watched,
            d: TaskAdd::new("desde el mcp", "a0"),
        })
        .unwrap();
    outside
        .append(Op::TaskDone {
            id: watched,
            filled: false,
        })
        .unwrap();

    let quick = cache::project(&store_root, &cache_dir).unwrap();
    let whole = tisty_core::State::replay(&store.read_all().unwrap());
    assert_eq!(
        quick.tasks, whole.tasks,
        "catching up did not land where a replay does"
    );
    assert!(quick.tasks.contains_key(&watched), "the tail was not taken");
}

#[test]
fn a_rewritten_log_is_replayed_not_caught_up() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let store = seeded(&store_root, 5_000);
    let _ = cache::project(&store_root, &cache_dir).unwrap();
    drop(store);

    let at = std::fs::read_dir(store_root.join("dev_a"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.extension().is_some_and(|e| e == "tisty"))
        .unwrap();
    let mut said = std::fs::read(&at).unwrap();
    said.extend_from_slice(b"{broken}\n");
    std::fs::write(&at, &said).unwrap();

    assert!(
        cache::project(&store_root, &cache_dir).is_err(),
        "corruption slipped through the tail"
    );
}

#[test]
fn a_tail_that_belongs_earlier_is_replayed_not_caught_up() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    let which = Ulid::generate();
    store
        .append(Op::TaskAdd {
            id: which,
            d: TaskAdd::new("primero", "a0"),
        })
        .unwrap();
    store
        .append(Op::TaskUpdate {
            id: which,
            d: TaskPatch {
                title: Some("lo tarde".into()),
                ..Default::default()
            },
        })
        .unwrap();
    let seen = cache::project(&store_root, &cache_dir).unwrap();
    assert_eq!(seen.tasks[&which].title, "lo tarde");

    let apart = room.path().join("apart");
    let mut other = Store::open(&apart, DeviceId("dev_a".into())).unwrap();
    other
        .append(Op::TaskAdd {
            id: which,
            d: TaskAdd::new("x", "a0"),
        })
        .unwrap();
    other
        .append(Op::TaskUpdate {
            id: which,
            d: TaskPatch {
                title: Some("lo temprano".into()),
                ..Default::default()
            },
        })
        .unwrap();
    drop(other);
    drop(store);

    let seg = |root: &std::path::Path| {
        std::fs::read_dir(root.join("dev_a"))
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| p.extension().is_some_and(|e| e == "tisty"))
            .unwrap()
    };
    let borrowed = std::fs::read_to_string(seg(&apart)).unwrap();
    let mut one: serde_json::Value =
        serde_json::from_str(borrowed.lines().nth(1).unwrap()).unwrap();
    one["ts"] = serde_json::json!("2001-01-01T00:00:00Z");
    one["n"] = serde_json::json!(1u64);

    let at = seg(&store_root);
    let mut said = std::fs::read_to_string(&at).unwrap();
    said.push_str(&serde_json::to_string(&one).unwrap());
    said.push('\n');
    std::fs::write(&at, said).unwrap();

    let after = cache::project(&store_root, &cache_dir).unwrap();
    assert_eq!(
        after.tasks[&which].title, "lo tarde",
        "an out-of-order tail was applied last instead of in its place"
    );
}

/// Reading the tail means the segments before it are not read at all, and the surest way to see
/// that is to leave one behind that no reader could get through.
#[test]
fn catching_up_does_not_read_the_whole_log_again() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    for n in 0..6_000 {
        store
            .append(Op::TaskAdd {
                id: Ulid::generate(),
                d: TaskAdd::new(format!("t {n}"), "a0"),
            })
            .unwrap();
    }
    let seen = cache::project(&store_root, &cache_dir).unwrap();

    let mut outside = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    outside
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("desde el mcp", "a0"),
        })
        .unwrap();
    drop(outside);
    drop(store);

    let mut closed: Vec<std::path::PathBuf> = std::fs::read_dir(store_root.join("dev_a"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "tisty"))
        .collect();
    closed.sort();
    let first = closed.first().unwrap().clone();
    // Same length, so the only thing the fingerprint sees changed is the file that grew.
    let mut said = std::fs::read(&first).unwrap();
    said[..42].copy_from_slice(b"{ not an event at all, not one bit of it }");
    std::fs::write(&first, said).unwrap();

    let after = cache::project(&store_root, &cache_dir).unwrap();
    assert_eq!(
        after.tasks.len(),
        seen.tasks.len() + 1,
        "the tail was not taken on its own: the whole log was read again"
    );
}

#[test]
fn a_sync_tools_conflict_copy_is_not_taken_as_a_tail() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("la mia", "a0"),
        })
        .unwrap();

    let beside = store_root.join("dev_a").join("active 2.tisty");
    std::fs::write(&beside, "\n").unwrap();
    let seen = cache::project(&store_root, &cache_dir).unwrap();

    store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("la del conflicto", "a1"),
        })
        .unwrap();
    let told = std::fs::read_to_string(store_root.join("dev_a").join("active.tisty")).unwrap();
    let ghost = told.lines().next_back().unwrap();
    std::fs::write(
        store_root.join("dev_a").join("active.tisty"),
        format!("{}\n", told.lines().next().unwrap()),
    )
    .unwrap();
    std::fs::write(&beside, format!("\n{ghost}\n")).unwrap();

    let after = cache::project(&store_root, &cache_dir).unwrap();
    let whole = tisty_core::State::replay(&tisty_core::store::read_all(&store_root).unwrap());
    assert_eq!(
        after.tasks.len(),
        whole.tasks.len(),
        "a file no replay reads was taken as the log growing"
    );
    assert_eq!(after.tasks.len(), seen.tasks.len());
}

#[test]
fn a_cache_thrown_out_is_not_declared_current_again_by_the_next_ordinary_event() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();

    let paper = Ulid::generate();
    store
        .append(Op::DocAdd {
            id: paper,
            d: tisty_core::event::DocAdd {
                file: "dev_a-0001".into(),
                order: "a0".into(),
                ..Default::default()
            },
        })
        .unwrap();
    let _ = cache::project(&store_root, &cache_dir).unwrap();

    let mut cache = cache::Cache::open(&cache_dir).unwrap().unwrap();
    let mut state = tisty_core::State::replay(&store.read_all().unwrap());

    let shelved = store.append(Op::DocArchive { id: paper }).unwrap();
    state.apply(&shelved);
    cache::advance(
        Some(&mut cache),
        &state,
        std::slice::from_ref(&shelved),
        &store_root,
        false,
    );

    let after = store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("cualquier otra cosa", "a0"),
        })
        .unwrap();
    state.apply(&after);
    cache::advance(
        Some(&mut cache),
        &state,
        std::slice::from_ref(&after),
        &store_root,
        false,
    );
    drop(cache);

    let read = cache::project(&store_root, &cache_dir).unwrap();
    assert!(
        read.docs[&paper].archived,
        "the cache came back to life and unarchived a document"
    );
}

/// Two processes share one cache: while one keeps writing notes, others keep reading. No read may
/// show a note twice, and the last one must land where a replay does.
/// The race is narrow, so this only adds confidence: the seams in `cache_test.rs` are the guard.
#[test]
fn readers_racing_a_writer_never_see_a_note_twice() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let mut store = seeded(&store_root, 500);
    let watched = Ulid::generate();
    store
        .append(Op::TaskAdd {
            id: watched,
            d: TaskAdd::new("la que recibe notas", "a0"),
        })
        .unwrap();
    drop(store);
    let _ = cache::project(&store_root, &cache_dir).unwrap();

    let doubled = |state: &tisty_core::State| {
        let mut seen = std::collections::HashSet::new();
        state.tasks[&watched]
            .log
            .iter()
            .any(|entry| !seen.insert(entry.id))
    };

    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let readers: Vec<_> = (0..3)
            .map(|_| {
                scope.spawn(|| {
                    let mut reads = 0usize;
                    while !done.load(Ordering::Acquire) {
                        let state = cache::project(&store_root, &cache_dir).unwrap();
                        assert!(!doubled(&state), "a note showed up twice in a read");
                        reads += 1;
                    }
                    reads
                })
            })
            .collect();

        for n in 0..60 {
            let mut writer = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
            writer
                .append(Op::TaskLog {
                    id: watched,
                    d: tisty_core::event::LogAdd::new(Ulid::generate(), format!("nota {n}")),
                })
                .unwrap();
        }
        done.store(true, Ordering::Release);
        for reader in readers {
            reader.join().unwrap();
        }
    });

    let last = cache::project(&store_root, &cache_dir).unwrap();
    let whole = tisty_core::State::replay(&tisty_core::store::read_all(&store_root).unwrap());
    assert!(!doubled(&last), "a note showed up twice in the last read");
    assert_eq!(last.tasks[&watched].log.len(), 60);
    let ids = |state: &tisty_core::State| -> Vec<_> {
        state.tasks[&watched].log.iter().map(|e| e.id).collect()
    };
    assert_eq!(ids(&last), ids(&whole));
    assert_eq!(last.tasks[&watched].steps, whole.tasks[&watched].steps);
    assert_eq!(last.tasks, whole.tasks);
}

fn a_tick() {
    std::thread::sleep(std::time::Duration::from_millis(3));
}

fn replayed(store_root: &std::path::Path) -> tisty_core::State {
    tisty_core::State::replay(&tisty_core::store::read_all(store_root).unwrap())
}

fn note(store: &mut Store, title: &str) -> Ulid {
    let id = Ulid::generate();
    store
        .append(Op::TaskAdd {
            id,
            d: TaskAdd::new(title, "a0"),
        })
        .unwrap();
    a_tick();
    id
}

fn two_devices(root: &std::path::Path) -> (Store, Store) {
    let mut one = Store::open(root, DeviceId("dev_a".into())).unwrap();
    let mut two = Store::open(root, DeviceId("dev_b".into())).unwrap();
    note(&mut one, "de a");
    note(&mut two, "de b");
    (one, two)
}

fn active_of(root: &std::path::Path, device: &str) -> std::path::PathBuf {
    root.join(device).join("active.tisty")
}

#[test]
fn two_devices_growing_at_once_are_caught_up_together_and_read_back_fresh() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let (mut one, mut two) = two_devices(&store_root);
    let (_, first) = cache::project_telling(&store_root, &cache_dir).unwrap();
    assert_eq!(first, cache::Read::Rebuilt);

    let late_a = note(&mut one, "a tarde");
    let late_b = note(&mut two, "b tarde");
    let later_a = note(&mut one, "a mas tarde");

    let (caught, how) = cache::project_telling(&store_root, &cache_dir).unwrap();
    assert_eq!(how, cache::Read::CaughtUp);
    assert_eq!(caught, replayed(&store_root));
    for id in [late_a, late_b, later_a] {
        assert!(caught.tasks.contains_key(&id));
    }

    let (again, how) = cache::project_telling(&store_root, &cache_dir).unwrap();
    assert_eq!(how, cache::Read::Fresh);
    assert_eq!(again, replayed(&store_root));
}

#[test]
fn one_of_two_grown_tails_belonging_earlier_replays_everything() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let (mut one, mut two) = two_devices(&store_root);
    cache::project_telling(&store_root, &cache_dir).unwrap();

    note(&mut one, "a tarde");
    note(&mut two, "b tarde");
    drop((one, two));

    let at = active_of(&store_root, "dev_b");
    let told = std::fs::read_to_string(&at).unwrap();
    let (rest, last) = told.trim_end().rsplit_once('\n').unwrap();
    let mut early: serde_json::Value = serde_json::from_str(last).unwrap();
    early["ts"] = serde_json::json!("2001-01-01T00:00:00Z");
    std::fs::write(
        &at,
        format!("{rest}\n{}\n", serde_json::to_string(&early).unwrap()),
    )
    .unwrap();

    let (state, how) = cache::project_telling(&store_root, &cache_dir).unwrap();
    assert_eq!(how, cache::Read::Rebuilt);
    assert_eq!(state, replayed(&store_root));
}

#[test]
fn a_device_appearing_is_not_a_tail() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let (mut one, _two) = two_devices(&store_root);
    cache::project_telling(&store_root, &cache_dir).unwrap();

    note(&mut one, "a tarde");
    let mut three = Store::open(&store_root, DeviceId("dev_c".into())).unwrap();
    note(&mut three, "de c");

    let (state, how) = cache::project_telling(&store_root, &cache_dir).unwrap();
    assert_eq!(how, cache::Read::Rebuilt);
    assert_eq!(state, replayed(&store_root));
}

#[test]
fn one_of_two_grown_tails_being_corrupt_is_an_error() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let (mut one, mut two) = two_devices(&store_root);
    cache::project_telling(&store_root, &cache_dir).unwrap();

    note(&mut one, "a tarde");
    note(&mut two, "b tarde");
    drop((one, two));

    let at = active_of(&store_root, "dev_b");
    let mut said = std::fs::read(&at).unwrap();
    said.extend_from_slice(b"{broken}\n");
    std::fs::write(&at, said).unwrap();

    assert!(
        cache::project_telling(&store_root, &cache_dir).is_err(),
        "corruption in one tail slipped through"
    );
}

#[test]
fn an_op_that_throws_the_cache_out_in_one_tail_leaves_no_stale_cache_behind() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    let (mut one, mut two) = two_devices(&store_root);
    let paper = Ulid::generate();
    one.append(Op::DocAdd {
        id: paper,
        d: tisty_core::event::DocAdd {
            file: "dev_a-0001".into(),
            order: "a0".into(),
            ..Default::default()
        },
    })
    .unwrap();
    a_tick();
    cache::project_telling(&store_root, &cache_dir).unwrap();

    note(&mut one, "a tarde");
    two.append(Op::DocArchive { id: paper }).unwrap();
    a_tick();
    note(&mut two, "b tarde");

    let (state, how) = cache::project_telling(&store_root, &cache_dir).unwrap();
    assert_eq!(how, cache::Read::CaughtUp);
    assert_eq!(state, replayed(&store_root));
    assert!(state.docs[&paper].archived);

    let (again, how) = cache::project_telling(&store_root, &cache_dir).unwrap();
    assert_ne!(
        how,
        cache::Read::Fresh,
        "the cache that archiving threw out answered"
    );
    assert_eq!(again, replayed(&store_root));
    assert!(again.docs[&paper].archived, "a stale cache answered");
}

#[test]
fn a_closed_segment_that_grew_is_read_whole_not_caught_up() {
    let room = tempfile::tempdir().unwrap();
    let store_root = room.path().join("store");
    let cache_dir = room.path().join("cache");
    drop(two_devices(&store_root));
    let closed = store_root.join("dev_b").join("000001.tisty");
    std::fs::rename(active_of(&store_root, "dev_b"), &closed).unwrap();
    cache::project_telling(&store_root, &cache_dir).unwrap();

    let elsewhere = room.path().join("elsewhere");
    let mut lent = Store::open(&elsewhere, DeviceId("dev_b".into())).unwrap();
    let late = note(&mut lent, "b tarde");
    drop(lent);
    let line = std::fs::read(active_of(&elsewhere, "dev_b")).unwrap();
    let mut said = std::fs::read(&closed).unwrap();
    said.extend_from_slice(&line);
    std::fs::write(&closed, said).unwrap();

    let (state, how) = cache::project_telling(&store_root, &cache_dir).unwrap();
    assert_ne!(how, cache::Read::CaughtUp);
    assert_eq!(state, replayed(&store_root));
    assert!(state.tasks.contains_key(&late));
}
