use super::*;
use std::io::Write;

fn registered(at: &PathBuf) -> bool {
    LIVE.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(at)
}

#[test]
fn a_live_temporary_counts_for_what_it_holds_and_leaves_the_registry_when_dropped() {
    const HELD: usize = 7_000_003;
    let temp = Temp::new();
    let at = temp.0.clone();
    assert!(registered(&at));
    let mut file = temp.create().unwrap();
    file.write_all(&vec![1u8; HELD]).unwrap();
    file.flush().unwrap();

    assert!(largest_in_flight() >= HELD as u64);

    drop(file);
    drop(temp);
    assert!(!registered(&at));
    assert!(!at.exists());
}

#[test]
fn a_temporary_not_yet_created_counts_for_nothing() {
    let temp = Temp::new();
    let at = temp.0.clone();

    assert!(registered(&at));
    assert!(std::fs::metadata(&at).is_err());
    drop(temp);
    assert!(!registered(&at));
}
