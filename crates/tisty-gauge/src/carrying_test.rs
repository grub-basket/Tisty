use tisty_carrier::Stage;

use super::*;
use crate::sow::{Sowing, sow};

fn today() -> jiff::civil::Date {
    jiff::civil::date(2026, 6, 15)
}

fn sown_in(room: &tempfile::TempDir) -> Sown {
    let small = Sowing {
        open: 20,
        closed: 10,
        docs: 12,
        big_doc_bytes: 8 * 1024,
        seed: 1,
    };
    sow(room.path(), &small, today()).unwrap()
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn a_round_with_no_signals_is_all_the_rest() {
    let began = Instant::now();
    let ended = began + ms(50);
    let stages = stages_of(began, &[], ended);
    assert_eq!(stages.log, Duration::ZERO);
    assert_eq!(stages.papers, Duration::ZERO);
    assert_eq!(stages.attachments, Duration::ZERO);
    assert_eq!(stages.rest, ms(50));
    assert_eq!(stages.whole, ms(50));
}

#[test]
fn the_stages_split_at_the_first_and_last_page_and_the_last_attachment() {
    let began = Instant::now();
    let kept = |at: &str| Reached::Kept {
        at: at.into(),
        sha256: String::new(),
        bytes: 1,
    };
    let heard = vec![
        (began + ms(10), Reached::Log),
        (began + ms(20), Reached::Papers),
        (
            began + ms(30),
            Reached::Along {
                stage: Stage::Papers,
                done: 1,
                whole: 2,
            },
        ),
        (began + ms(40), kept("a")),
        (
            began + ms(50),
            Reached::Along {
                stage: Stage::Attachments,
                done: 1,
                whole: 1,
            },
        ),
    ];
    let stages = stages_of(began, &heard, began + ms(80));
    assert_eq!(stages.log, ms(20));
    assert_eq!(stages.papers, ms(10));
    assert_eq!(stages.attachments, ms(20));
    assert_eq!(stages.rest, ms(30));
    assert_eq!(stages.whole, ms(80));
}

#[test]
fn without_pages_the_log_ends_at_its_last_signal() {
    let began = Instant::now();
    let heard = vec![
        (began + ms(5), Reached::Log),
        (
            began + ms(15),
            Reached::Along {
                stage: Stage::Log,
                done: 1,
                whole: 1,
            },
        ),
    ];
    let stages = stages_of(began, &heard, began + ms(40));
    assert_eq!(stages.log, ms(15));
    assert_eq!(stages.papers, Duration::ZERO);
    assert_eq!(stages.attachments, Duration::ZERO);
    assert_eq!(stages.rest, ms(25));
}

#[test]
fn attachments_heard_before_the_pages_end_are_not_counted_after_them() {
    let began = Instant::now();
    let heard = vec![
        (
            began + ms(5),
            Reached::Kept {
                at: "a".into(),
                sha256: String::new(),
                bytes: 1,
            },
        ),
        (began + ms(10), Reached::Papers),
    ];
    let stages = stages_of(began, &heard, began + ms(20));
    assert_eq!(stages.attachments, Duration::ZERO);
    assert_eq!(stages.rest, ms(10));
}

#[test]
fn two_machines_join_and_make_their_first_rounds() {
    let room = tempfile::tempdir().unwrap();
    let sown = sown_in(&room);
    let (mut near, mut far, folder) = joined(room.path(), &sown).unwrap();
    let out = first_rounds(&mut near, &mut far, &folder).unwrap();
    assert!(out.len() >= 10);
    for one in &out {
        assert!(one.value.is_finite(), "{} is {}", one.name, one.value);
    }
    let brought = out
        .iter()
        .find(|one| one.name == "sync: pieces a joining machine brought")
        .unwrap();
    assert!(brought.value > 0.0);
}

#[test]
fn a_change_crosses_to_the_other_machine_whoever_made_it() {
    let room = tempfile::tempdir().unwrap();
    let sown = sown_in(&room);
    let (mut near, mut far, folder) = joined(room.path(), &sown).unwrap();
    first_rounds(&mut near, &mut far, &folder).unwrap();
    for by_agent in [false, true] {
        let crossed = crossing(&mut near, &mut far, &folder, &sown, 2, by_agent).unwrap();
        assert_eq!(crossed.missed, 0, "by_agent {by_agent}");
        assert_eq!(crossed.whole.len(), 2);
        assert_eq!(crossed.pushed.len(), 2);
        assert_eq!(crossed.pulled.len(), 2);
        assert_eq!(crossed.read.len(), 2);
        let out = crossing_measured("x", &crossed);
        assert_eq!(
            out.last().unwrap().name,
            "x: changes not seen on the other machine"
        );
        assert_eq!(out.last().unwrap().value, 0.0);
    }
}
