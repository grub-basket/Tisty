use super::*;
use std::path::PathBuf;
use tisty_core::event::DeviceId;
use tisty_core::{DeviceKind, Op, Store};

fn id(name: &str) -> DeviceId {
    DeviceId(name.into())
}

fn aged(store: &Path, secs: u64) {
    let when = SystemTime::now() - Duration::from_secs(secs);
    for device in std::fs::read_dir(store).unwrap() {
        let device = device.unwrap().path();
        if !device.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&device).unwrap() {
            std::fs::File::options()
                .write(true)
                .open(file.unwrap().path())
                .unwrap()
                .set_modified(when)
                .unwrap();
        }
    }
}

fn join(store: &Path, who: &str, named: &str) {
    Store::open(store, id(who))
        .unwrap()
        .append(Op::DeviceJoin {
            d: id(named),
            k: Some(DeviceKind::Machine),
            p: None,
        })
        .unwrap();
}

fn remove(store: &Path, who: &str, named: &str) {
    Store::open(store, id(who))
        .unwrap()
        .append(Op::DeviceRemove { d: id(named) })
        .unwrap();
}

fn segment_of(store: &Path, who: &str) -> PathBuf {
    std::fs::read_dir(store.join(who))
        .unwrap()
        .map(|one| one.unwrap().path())
        .find(|one| one.extension().is_some_and(|ext| ext == "tisty"))
        .unwrap()
}

fn same_as_fresh(store: &Path) -> tisty_core::store::Ledger {
    let kept = ledger(store).unwrap();
    assert_eq!(kept, tisty_core::store::ledger(store).unwrap());
    kept
}

#[test]
fn an_aged_store_gets_the_same_ledger_as_reading_it_fresh_every_time() {
    let dir = tempfile::tempdir().unwrap();
    join(dir.path(), "uno", "uno");
    join(dir.path(), "uno", "dos");
    aged(dir.path(), 30);

    let first = same_as_fresh(dir.path());
    let second = same_as_fresh(dir.path());

    assert_eq!(first, second);
    assert!(first.may_write(&id("dos")));
}

#[test]
fn a_device_removed_after_the_ledger_was_kept_shows_as_removed() {
    let dir = tempfile::tempdir().unwrap();
    join(dir.path(), "uno", "uno");
    join(dir.path(), "uno", "dos");
    aged(dir.path(), 30);
    let before = same_as_fresh(dir.path());
    assert!(before.may_write(&id("dos")));
    assert!(!before.was_removed(&id("dos")));

    remove(dir.path(), "uno", "dos");
    aged(dir.path(), 30);

    let after = same_as_fresh(dir.path());
    assert!(after.was_removed(&id("dos")));
    assert!(!after.may_write(&id("dos")));
}

#[test]
fn a_new_device_directory_is_seen_after_the_ledger_was_kept() {
    let dir = tempfile::tempdir().unwrap();
    join(dir.path(), "uno", "uno");
    aged(dir.path(), 30);
    let before = same_as_fresh(dir.path());
    assert!(!before.named.contains(&id("tres")));

    join(dir.path(), "tres", "tres");
    aged(dir.path(), 30);

    let after = same_as_fresh(dir.path());
    assert!(after.named.contains(&id("tres")));
}

#[test]
fn a_segment_that_grew_in_a_known_device_is_seen_after_the_ledger_was_kept() {
    let dir = tempfile::tempdir().unwrap();
    join(dir.path(), "uno", "uno");
    aged(dir.path(), 30);
    let before = same_as_fresh(dir.path());
    assert!(!before.named.contains(&id("cuatro")));

    join(dir.path(), "uno", "cuatro");
    aged(dir.path(), 30);

    let after = same_as_fresh(dir.path());
    assert!(after.named.contains(&id("cuatro")));
}

#[test]
fn a_store_with_a_file_just_written_still_gets_the_right_ledger() {
    let dir = tempfile::tempdir().unwrap();
    join(dir.path(), "uno", "uno");
    join(dir.path(), "uno", "dos");
    aged(dir.path(), 30);
    same_as_fresh(dir.path());

    remove(dir.path(), "uno", "dos");

    assert!(stamped(dir.path()).is_none());
    let told = same_as_fresh(dir.path());
    assert!(told.was_removed(&id("dos")));
    assert!(same_as_fresh(dir.path()).was_removed(&id("dos")));
}

#[test]
fn a_file_stamped_in_the_future_is_never_trusted_for_a_key() {
    let dir = tempfile::tempdir().unwrap();
    join(dir.path(), "uno", "uno");
    let file = segment_of(dir.path(), "uno");
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(SystemTime::now() + Duration::from_secs(3600))
        .unwrap();

    assert!(stamped(dir.path()).is_none());
    same_as_fresh(dir.path());
}

#[test]
fn an_unreadable_store_listing_reads_fresh_and_gives_the_same_answer() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("nada");

    assert!(stamped(&missing).is_none());
    assert_eq!(
        ledger(&missing).unwrap(),
        tisty_core::store::ledger(&missing).unwrap()
    );
}

#[test]
fn two_stores_asked_in_turn_each_get_their_own_ledger() {
    let one = tempfile::tempdir().unwrap();
    let two = tempfile::tempdir().unwrap();
    join(one.path(), "uno", "uno");
    join(one.path(), "uno", "solo-en-uno");
    join(two.path(), "uno", "uno");
    join(two.path(), "uno", "solo-en-dos");
    aged(one.path(), 30);
    aged(two.path(), 30);

    for _ in 0..3 {
        let in_one = same_as_fresh(one.path());
        let in_two = same_as_fresh(two.path());
        assert!(in_one.named.contains(&id("solo-en-uno")));
        assert!(!in_one.named.contains(&id("solo-en-dos")));
        assert!(in_two.named.contains(&id("solo-en-dos")));
        assert!(!in_two.named.contains(&id("solo-en-uno")));
    }
}

#[test]
fn a_segment_rewritten_with_the_same_length_and_a_new_time_is_read_again() {
    let one = tempfile::tempdir().unwrap();
    join(one.path(), "uno", "aaaa");
    aged(one.path(), 30);
    let before = same_as_fresh(one.path());
    assert!(before.named.contains(&id("aaaa")));

    let target = segment_of(one.path(), "uno");
    // Same bytes with the name swapped for one of equal width: the length cannot differ.
    let original = std::fs::read(&target).unwrap();
    let swapped = String::from_utf8(original.clone())
        .unwrap()
        .replace("aaaa", "bbbb")
        .into_bytes();
    assert_ne!(swapped, original);
    assert_eq!(swapped.len(), original.len());
    std::fs::write(&target, swapped).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&target)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(20))
        .unwrap();

    let after = same_as_fresh(one.path());
    assert_ne!(before, after);
    assert!(after.named.contains(&id("bbbb")));
    assert!(!after.named.contains(&id("aaaa")));
}

#[test]
fn a_segment_grown_through_a_handle_still_open_is_read_again() {
    use std::io::Write;

    let dir = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    join(dir.path(), "uno", "uno");
    join(dir.path(), "uno", "dos");
    aged(dir.path(), 30);
    let before = same_as_fresh(dir.path());
    assert!(before.may_write(&id("dos")));

    // The very line the store writes for the removal, taken from a scratch copy.
    let target = segment_of(dir.path(), "uno");
    let name = target.file_name().unwrap();
    std::fs::create_dir(scratch.path().join("uno")).unwrap();
    std::fs::copy(&target, scratch.path().join("uno").join(name)).unwrap();
    remove(scratch.path(), "uno", "dos");
    let grown = std::fs::read(segment_of(scratch.path(), "uno")).unwrap();
    let old = std::fs::read(&target).unwrap();
    assert!(grown.starts_with(&old) && grown.len() > old.len());

    let mut held = std::fs::File::options().append(true).open(&target).unwrap();
    held.write_all(&grown[old.len()..]).unwrap();
    held.flush().unwrap();
    held.set_modified(SystemTime::now() - Duration::from_secs(20))
        .unwrap();

    let after = same_as_fresh(dir.path());
    assert_ne!(before, after);
    assert!(after.was_removed(&id("dos")));
    assert!(!after.may_write(&id("dos")));
    drop(held);
}
