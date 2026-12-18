use super::*;
use crate::DeviceId;

fn list(name: &str) -> Op {
    Op::ListAdd {
        id: ulid::Ulid::generate(),
        d: crate::event::ListAdd {
            name: name.into(),
            order: "a0".into(),
            color: None,
        },
    }
}

fn opened(root: &tempfile::TempDir) -> Store {
    Store::open(root.path(), DeviceId("dev_desk".into())).unwrap()
}

// What matters of an event for comparing two writers: the op and how it was tagged.
fn shape(events: &[Event]) -> Vec<(Op, bool, bool, bool)> {
    events
        .iter()
        .map(|e| (e.op.clone(), e.batch.is_some(), e.undo, e.redo))
        .collect()
}

#[test]
fn a_pen_writes_what_the_store_reads_back() {
    let root = tempfile::tempdir().unwrap();
    let mut store = opened(&root);
    let one = store.write_one(list("Casa")).unwrap();
    let read = store.read_all().unwrap();
    assert_eq!(read, vec![one]);
    assert_eq!(opened(&root).read_all().unwrap(), read);
}

#[test]
#[allow(clippy::disallowed_methods)]
fn write_one_is_what_append_writes() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let op = list("Casa");
    let by_pen = opened(&a).write_one(op.clone()).unwrap();
    let by_store = opened(&b).append(op).unwrap();
    assert_eq!(shape(std::slice::from_ref(&by_pen)), shape(&[by_store]));
    assert!(by_pen.batch.is_none() && !by_pen.undo && !by_pen.redo);
}

#[test]
#[allow(clippy::disallowed_methods)]
fn write_batch_sets_a_batch_id_only_for_more_than_one_op() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let ops = vec![list("Uno"), list("Dos"), list("Tres")];
    let by_pen = opened(&a).write_batch(ops.clone()).unwrap();
    let by_store = opened(&b).append_batch(ops).unwrap();
    assert_eq!(shape(&by_pen), shape(&by_store));
    assert_eq!(by_pen.len(), 3);
    let id = by_pen[0].batch.expect("a batch id");
    assert!(
        by_pen
            .iter()
            .all(|e| e.batch == Some(id) && !e.undo && !e.redo)
    );

    let c = tempfile::tempdir().unwrap();
    let single = opened(&c).write_batch(vec![list("Solo")]).unwrap();
    assert!(single[0].batch.is_none());
    assert!(opened(&c).write_batch(vec![]).unwrap().is_empty());
}

#[test]
#[allow(clippy::disallowed_methods)]
fn write_marked_and_write_tagged_carry_the_undo_and_redo_flags() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let ops = vec![list("Uno"), list("Dos")];
    let marked = opened(&a).write_marked(ops.clone(), true).unwrap();
    let expected = opened(&b).append_batch_marked(ops.clone(), true).unwrap();
    assert_eq!(shape(&marked), shape(&expected));
    assert!(marked.iter().all(|e| e.undo && !e.redo));

    for (undo, redo) in [(false, false), (true, false), (false, true), (true, true)] {
        let (c, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let by_pen = opened(&c).write_tagged(ops.clone(), undo, redo).unwrap();
        let by_store = opened(&d)
            .append_batch_tagged(ops.clone(), undo, redo)
            .unwrap();
        assert_eq!(shape(&by_pen), shape(&by_store));
        assert!(by_pen.iter().all(|e| e.undo == undo && e.redo == redo));
        assert_eq!(opened(&c).read_all().unwrap(), by_pen);
    }
}

#[test]
fn write_unless_writes_nothing_when_settled_and_after_the_newest_event_otherwise() {
    let root = tempfile::tempdir().unwrap();
    let mut store = opened(&root);
    let first = store.write_one(list("Casa")).unwrap();

    let skipped = store
        .write_unless(vec![list("Nunca")], |held| held.contains(&first))
        .unwrap();
    assert!(skipped.is_none());
    assert_eq!(store.read_all().unwrap(), vec![first.clone()]);

    let mut saw = 0;
    let written = store
        .write_unless(vec![list("Uno"), list("Dos")], |held| {
            saw = held.len();
            false
        })
        .unwrap()
        .expect("written");
    assert_eq!(saw, 1);
    assert_eq!(written.len(), 2);
    assert!(written[0].batch.is_some());
    assert!(written.iter().all(|e| e.timestamp >= first.timestamp));

    let read = store.read_all().unwrap();
    assert_eq!(read.len(), 3);
    assert_eq!(read[0], first);
    assert_eq!(&read[1..], &written[..]);
    assert_eq!(opened(&root).read_all().unwrap(), read);
}

#[test]
fn write_event_writes_the_event_as_it_is() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let made = opened(&a).write_one(list("Casa")).unwrap();

    let mut store = opened(&b);
    store.write_event(&made).unwrap();
    assert_eq!(store.read_all().unwrap(), vec![made.clone()]);
    assert_eq!(opened(&b).read_all().unwrap(), vec![made]);
}
