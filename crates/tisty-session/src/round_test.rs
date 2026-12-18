use tisty_carrier::{Cause, Deferred, Moved, Reason, Way};
use tisty_core::Paths;

use super::*;
use crate::Ledger;

fn now() -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_780_000_000).unwrap()
}

fn nothing() -> Settled {
    settled(Moved::default(), false, false, None)
}

fn deferred(reason: Reason) -> Deferred {
    Deferred {
        reason,
        left: 3,
        retry_after: None,
        names: vec!["attachments/a.png".into()],
        cause: Some(Cause::Slow),
    }
}

fn let_go_events(desk: &Ledger) -> Vec<String> {
    tisty_core::store::read_all(desk.paths().store())
        .unwrap()
        .into_iter()
        .filter_map(|event| match event.op {
            Op::AttachLetGo { d } => Some(d),
            _ => None,
        })
        .collect()
}

#[test]
fn a_round_asked_by_name_sets_out_that_way() {
    assert_eq!(way_of(Some("push")), Way::Push);
    assert_eq!(way_of(Some("pull")), Way::Pull);
    assert_eq!(way_of(Some("again")), Way::Again);
    assert_eq!(way_of(Some("sideways")), Way::Both);
    assert_eq!(way_of(None), Way::Both);
}

#[test]
fn only_a_round_asked_as_the_person_counts_as_theirs() {
    assert!(matches!(
        by_of(Some("person")),
        tisty_carrier::Consumer::Person
    ));
    for other in [Some("tisty"), Some("x"), Some("Person"), Some(""), None] {
        assert!(
            matches!(by_of(other), tisty_carrier::Consumer::Tisty),
            "{other:?}"
        );
    }
}

#[test]
fn a_way_is_worded_as_it_was_asked() {
    assert_eq!(way_worded(Way::Both), "both");
    assert_eq!(way_worded(Way::Push), "push");
    assert_eq!(way_worded(Way::Pull), "pull");
    assert_eq!(way_worded(Way::Again), "again");
}

#[test]
fn a_round_says_whether_it_sent_or_brought_or_both_or_neither() {
    let sent = Moved {
        sent: 2,
        ..Default::default()
    };
    let brought = Moved {
        brought: 1,
        ..Default::default()
    };

    assert_eq!(settled(sent.clone(), true, false, None).carried, "both");
    assert_eq!(settled(sent, false, false, None).carried, "sent");
    assert_eq!(settled(brought, false, false, None).carried, "came");
    assert_eq!(settled(Moved::default(), true, false, None).carried, "came");
    assert_eq!(nothing().carried, "same");
}

#[test]
fn a_deferred_round_copies_its_reason_and_what_is_left() {
    let moved = Moved {
        deferred: Some(deferred(Reason::Limit)),
        ..Default::default()
    };

    let said = settled(moved, false, true, None);

    let waiting = said.deferred.unwrap();
    assert_eq!(waiting.reason, "limit");
    assert_eq!(waiting.left, 3);
    assert_eq!(waiting.names, ["attachments/a.png"]);
    assert_eq!(waiting.cause, Some("slow"));
    assert!(said.owed);
}

#[test]
fn every_reason_a_round_waits_for_is_worded_like_its_code() {
    for reason in [
        Reason::Budget,
        Reason::Limit,
        Reason::Offline,
        Reason::Busy,
        Reason::Paused,
        Reason::Changed,
        Reason::Troubled,
        Reason::Unsent,
    ] {
        let moved = Moved {
            deferred: Some(deferred(reason)),
            ..Default::default()
        };
        assert_eq!(
            settled(moved, false, false, None).deferred.unwrap().reason,
            reason.code()
        );
    }
}

#[test]
fn a_round_noted_is_stamped_with_the_time_handed_in() {
    let home = tempfile::tempdir().unwrap();

    let round = noted(home.path(), &Ok(nothing()), 77, now()).unwrap();

    assert_eq!(round.at, now().as_second().unsigned_abs());
    assert_eq!(round.code, "ok");
    assert_eq!(round.since, 77);
}

#[test]
fn a_round_that_was_turned_away_as_busy_is_not_noted() {
    let home = tempfile::tempdir().unwrap();
    let busy = Settled {
        carried: "busy",
        ..nothing()
    };

    assert!(noted(home.path(), &Ok(busy), 0, now()).is_none());
}

#[test]
fn a_deferred_round_is_noted_with_its_reason_in_the_code() {
    let home = tempfile::tempdir().unwrap();
    let moved = Moved {
        deferred: Some(deferred(Reason::Offline)),
        ..Default::default()
    };

    let round = noted(
        home.path(),
        &Ok(settled(moved, false, false, None)),
        5,
        now(),
    )
    .unwrap();

    assert_eq!(round.code, "deferred-offline");
    assert_eq!(round.left, 3);
    assert_eq!(round.cause.as_deref(), Some("slow"));
}

#[test]
fn a_refused_round_is_noted_with_the_code_and_name_it_ended_with() {
    let home = tempfile::tempdir().unwrap();

    let round = noted(
        home.path(),
        &Err(Refusal::about("cloudGone", "foto.png")),
        0,
        now(),
    )
    .unwrap();

    assert_eq!(round.code, "cloudGone");
    assert_eq!(round.name.as_deref(), Some("foto.png"));
}

#[test]
fn what_held_a_round_apart_is_read_from_the_stuck_part_or_the_refusal() {
    let stuck = Settled {
        refused: Some(Stuck {
            code: "attachmentTorn",
            name: Some("a.png".into()),
        }),
        ..nothing()
    };

    assert_eq!(
        held_apart(&Ok(stuck)),
        ("attachmentTorn", Some("a.png".to_string()))
    );
    assert_eq!(held_apart(&Ok(nothing())), ("", None));
    assert_eq!(
        held_apart(&Err(Refusal::about("noRemote", "x"))),
        ("noRemote", Some("x".to_string()))
    );
}

#[test]
fn a_refusal_is_stuck_only_when_the_setting_did_not_change_meanwhile() {
    let same = Some(tisty_core::config::Sync::Folder("/a".into()));
    let other = Some(tisty_core::config::Sync::Folder("/b".into()));

    let stuck = stuck_after(Some(&Refusal::about("cloudGone", "x")), &same, &same).unwrap();
    assert_eq!(
        (stuck.code, stuck.name.as_deref()),
        ("cloudGone", Some("x"))
    );
    assert!(stuck_after(Some(&Refusal::of("cloudGone")), &same, &other).is_none());
    assert!(stuck_after(Some(&Refusal::of("noRemote")), &same, &same).is_none());
    assert!(stuck_after(None, &same, &same).is_none());
}

#[test]
fn a_sealing_refusal_says_whose_sealing_it_is() {
    assert_eq!(
        sealing_here(Refusal::of("cloudSealing"), Some(false)).code,
        "cloudSealingHere"
    );
    assert_eq!(
        sealing_here(Refusal::of("cloudSealing"), Some(true)).code,
        "cloudSealingStopped"
    );
    assert_eq!(
        sealing_here(Refusal::of("cloudSealing"), None).code,
        "cloudSealing"
    );
}

#[test]
fn a_round_put_off_or_stopped_that_moved_nothing_did_not_sync() {
    let waiting = deferred(Reason::Limit);
    assert!(!synced_now(Some(&waiting), false, 0, false));
    assert!(!synced_now(None, true, 0, false));
    assert!(synced_now(None, false, 0, false));
    assert!(synced_now(Some(&waiting), false, 1, false));
    assert!(synced_now(Some(&deferred(Reason::Unsent)), false, 0, false));
}

#[test]
fn copies_let_go_are_told_to_the_log_one_by_one() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = Ledger::open(Paths::new(
        room.path().join("data"),
        room.path().join("config"),
    ))
    .unwrap();

    said_no_longer_held(
        &mut desk,
        &[
            "attachments/a-0123456789.png".to_string(),
            "attachments/b-0123456789.png".to_string(),
        ],
    );

    assert_eq!(
        let_go_events(&desk),
        [
            "attachments/a-0123456789.png",
            "attachments/b-0123456789.png"
        ]
    );
}

#[test]
fn nothing_let_go_commits_nothing() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = Ledger::open(Paths::new(
        room.path().join("data"),
        room.path().join("config"),
    ))
    .unwrap();
    let before = desk.writes();

    said_no_longer_held(&mut desk, &[]);

    assert_eq!(desk.writes(), before);
    assert!(let_go_events(&desk).is_empty());
}
