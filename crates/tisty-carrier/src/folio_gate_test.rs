use std::cell::RefCell;
use std::path::Path;

use super::*;
use crate::folio_client::{Answered, Asked};

const NOW: u64 = 1_700_000_000;
const ID: &str = "Ab3xK9pQ";

#[derive(Default)]
struct RecordingDoor {
    asked: RefCell<Vec<String>>,
}

impl RecordingDoor {
    fn count(&self) -> usize {
        self.asked.borrow().len()
    }
}

impl Door for RecordingDoor {
    fn ask(&self, asked: &Asked<'_>) -> Option<Answered> {
        self.asked.borrow_mut().push(asked.path.clone());
        None
    }
}

fn home_with(limits: FolioLimits) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    keep(home.path(), &limits);
    home
}

fn keep(home: &Path, limits: &FolioLimits) {
    std::fs::write(
        home.join(folio_limits::KEPT),
        serde_json::to_vec(limits).unwrap(),
    )
    .unwrap();
}

fn plain() -> FolioLimits {
    FolioLimits {
        serial: 2,
        ..FolioLimits::default()
    }
}

fn envelope_of(parts: &[(&str, u64, u64)]) -> Vec<u8> {
    let listed: Vec<serde_json::Value> = parts
        .iter()
        .map(|(name, sealed, open)| {
            serde_json::json!({ "name": name, "sealed_size": sealed, "open_size": open })
        })
        .collect();
    let manifest = serde_json::to_vec(&serde_json::json!({ "parts": listed })).unwrap();
    let mut envelope = b"TENV".to_vec();
    envelope.extend_from_slice(&(manifest.len() as u32).to_be_bytes());
    envelope.extend_from_slice(&manifest);
    envelope
}

fn version<'a>(envelope: &'a [u8]) -> Version<'a> {
    Version {
        id: ID,
        envelope,
        files_hash: None,
        first: None,
        reviewed: None,
    }
}

fn admitted_with(limits: FolioLimits) -> (tempfile::TempDir, Pass) {
    let home = home_with(limits);
    let door = RecordingDoor::default();
    let pass = Folio::new(&door, home.path())
        .admit(&Admission::renewal(NOW))
        .unwrap();
    (home, pass)
}

fn sending_main(limits: FolioLimits, envelope: &[u8]) -> (Result<Stored, Stopped>, usize) {
    let (home, pass) = admitted_with(limits);
    let door = RecordingDoor::default();
    let sent = Folio::new(&door, home.path()).send_version(&pass, &version(envelope));
    (sent, door.count())
}

fn denied_too_big(sent: (Result<Stored, Stopped>, usize)) {
    assert_eq!(sent.0, Err(Stopped::Gated(Refused::TooBig)));
    assert_eq!(sent.1, 0);
}

#[test]
fn start_without_admission_is_refused_in_a_quota_hold_and_asks_nothing() {
    let home = home_with(plain());
    folio_pace::hold(home.path(), folio_pace::NETWORK, NOW + 600, NOW);
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let refused = folio.admit(&Admission {
        pressed: Some(ID),
        now: NOW,
        ..Admission::default()
    });
    assert_eq!(
        refused,
        Err(Stopped::Gated(Refused::Quota {
            until: (NOW + 600) * 1000
        }))
    );
    assert_eq!(door.count(), 0);
}

#[test]
fn start_with_a_pass_reaches_the_door() {
    let (home, pass) = admitted_with(plain());
    let door = RecordingDoor::default();
    let _ = Folio::new(&door, home.path()).start(&pass);
    assert_eq!(door.asked.borrow().as_slice(), ["/start"]);
}

#[test]
fn a_main_envelope_over_the_envelope_limit_never_reaches_the_door() {
    let limits = FolioLimits {
        envelope_bytes_at_most: Some(10),
        ..plain()
    };
    denied_too_big(sending_main(limits, &[7u8; 11]));
}

#[test]
fn a_main_envelope_at_the_envelope_limit_reaches_the_door() {
    let limits = FolioLimits {
        envelope_bytes_at_most: Some(11),
        ..plain()
    };
    let (sent, asked) = sending_main(limits, &[7u8; 11]);
    assert_eq!(sent, Err(Stopped::Unreached));
    assert_eq!(asked, 1);
}

#[test]
fn too_many_pictures_never_reach_the_door() {
    let limits = FolioLimits {
        pictures_at_most: Some(2),
        ..plain()
    };
    let envelope = envelope_of(&[("picture", 1, 1), ("picture", 1, 1), ("picture", 1, 1)]);
    denied_too_big(sending_main(limits, &envelope));
}

#[test]
fn one_picture_too_big_never_reaches_the_door() {
    let limits = FolioLimits {
        picture_bytes_at_most: Some(100),
        ..plain()
    };
    let envelope = envelope_of(&[("picture", 50, 50), ("picture", 50, 101)]);
    denied_too_big(sending_main(limits, &envelope));
}

#[test]
fn pictures_summing_past_their_total_never_reach_the_door() {
    let limits = FolioLimits {
        pictures_bytes_at_most: Some(100),
        ..plain()
    };
    let envelope = envelope_of(&[("picture", 60, 60), ("picture", 41, 41)]);
    denied_too_big(sending_main(limits, &envelope));
}

#[test]
fn a_first_part_too_big_never_reaches_the_door() {
    let limits = FolioLimits {
        first_bytes_at_most: Some(100),
        ..plain()
    };
    let envelope = envelope_of(&[("first", 101, 101)]);
    denied_too_big(sending_main(limits, &envelope));
}

#[test]
fn a_rest_part_too_big_never_reaches_the_door() {
    let limits = FolioLimits {
        rest_bytes_at_most: Some(100),
        ..plain()
    };
    let envelope = envelope_of(&[("rest", 10, 101)]);
    denied_too_big(sending_main(limits, &envelope));
}

#[test]
fn an_envelope_within_every_top_reaches_the_door() {
    let limits = FolioLimits {
        pictures_at_most: Some(2),
        picture_bytes_at_most: Some(100),
        pictures_bytes_at_most: Some(150),
        first_bytes_at_most: Some(100),
        rest_bytes_at_most: Some(100),
        ..plain()
    };
    let envelope = envelope_of(&[
        ("picture", 100, 100),
        ("picture", 50, 50),
        ("first", 100, 100),
        ("rest", 100, 100),
    ]);
    let (sent, asked) = sending_main(limits, &envelope);
    assert_eq!(sent, Err(Stopped::Unreached));
    assert_eq!(asked, 1);
}

#[test]
fn too_many_files_never_reach_the_door() {
    let (home, pass) = admitted_with(FolioLimits {
        files_at_most: Some(1),
        ..plain()
    });
    let door = RecordingDoor::default();
    let envelope = envelope_of(&[("a", 1, 1), ("b", 1, 1)]);
    let sent = Folio::new(&door, home.path()).send_files(&pass, ID, &envelope);
    assert_eq!(sent, Err(Stopped::Gated(Refused::TooBig)));
    assert_eq!(door.count(), 0);
}

#[test]
fn files_sealed_past_the_bytes_limit_never_reach_the_door() {
    let (home, pass) = admitted_with(FolioLimits {
        files_bytes_at_most: Some(100),
        ..plain()
    });
    let door = RecordingDoor::default();
    let envelope = envelope_of(&[("a", 60, 10), ("b", 41, 10)]);
    let sent = Folio::new(&door, home.path()).send_files(&pass, ID, &envelope);
    assert_eq!(sent, Err(Stopped::Gated(Refused::TooBig)));
    assert_eq!(door.count(), 0);
}

#[test]
fn files_opened_past_the_bytes_limit_never_reach_the_door() {
    let (home, pass) = admitted_with(FolioLimits {
        files_bytes_at_most: Some(100),
        ..plain()
    });
    let door = RecordingDoor::default();
    let envelope = envelope_of(&[("a", 10, 60), ("b", 10, 41)]);
    let sent = Folio::new(&door, home.path()).send_files(&pass, ID, &envelope);
    assert_eq!(sent, Err(Stopped::Gated(Refused::TooBig)));
    assert_eq!(door.count(), 0);
}

#[test]
fn files_within_their_limits_reach_the_door() {
    let (home, pass) = admitted_with(FolioLimits {
        files_at_most: Some(2),
        files_bytes_at_most: Some(100),
        ..plain()
    });
    let door = RecordingDoor::default();
    let envelope = envelope_of(&[("a", 50, 50), ("b", 50, 50)]);
    let sent = Folio::new(&door, home.path()).send_files(&pass, ID, &envelope);
    assert_eq!(sent, Err(Stopped::Unreached));
    assert_eq!(door.count(), 1);
}

#[test]
fn a_renewal_in_a_quota_hold_is_refused_and_asks_nothing() {
    let home = home_with(plain());
    folio_pace::hold(home.path(), folio_pace::NETWORK, NOW + 60, NOW);
    let door = RecordingDoor::default();
    let refused = Folio::new(&door, home.path()).admit(&Admission::renewal(NOW));
    assert_eq!(
        refused,
        Err(Stopped::Gated(Refused::Quota {
            until: (NOW + 60) * 1000
        }))
    );
    assert_eq!(door.count(), 0);
}

fn halted() -> FolioLimits {
    FolioLimits {
        uploads_halted_until: Some(crate::policy::now() + 3600),
        ..plain()
    }
}

#[test]
fn a_renewal_under_a_halt_is_admitted_and_reaches_the_door() {
    let home = home_with(halted());
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let pass = folio
        .admit(&Admission::renewal(crate::policy::now()))
        .unwrap();
    let _ = folio.renew(&pass, ID, "admin", None);
    assert_eq!(door.count(), 1);
}

#[test]
fn start_under_a_kept_halt_is_uploads_off_and_asks_nothing() {
    let (home, pass) = admitted_with(halted());
    let door = RecordingDoor::default();
    let sent = Folio::new(&door, home.path()).start(&pass);
    assert_eq!(sent, Err(Stopped::Gated(Refused::UploadsOff)));
    assert_eq!(door.count(), 0);
}

#[test]
fn send_version_under_a_kept_halt_is_uploads_off_and_asks_nothing() {
    let (sent, asked) = sending_main(halted(), b"sealed");
    assert_eq!(sent, Err(Stopped::Gated(Refused::UploadsOff)));
    assert_eq!(asked, 0);
}

#[test]
fn send_files_under_a_kept_halt_is_uploads_off_and_asks_nothing() {
    let (home, pass) = admitted_with(halted());
    let door = RecordingDoor::default();
    let envelope = envelope_of(&[("a", 1, 1)]);
    let sent = Folio::new(&door, home.path()).send_files(&pass, ID, &envelope);
    assert_eq!(sent, Err(Stopped::Gated(Refused::UploadsOff)));
    assert_eq!(door.count(), 0);
}

#[test]
fn a_renewal_after_the_halt_has_passed_is_admitted_and_reaches_the_door() {
    let home = home_with(FolioLimits {
        uploads_halted_until: Some(1),
        ..plain()
    });
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let pass = folio.admit(&Admission::renewal(NOW)).unwrap();
    let _ = folio.renew(&pass, ID, "admin", None);
    assert_eq!(door.asked.borrow().len(), 1);
}

#[test]
fn a_full_day_refuses_new_shares_until_it_ends() {
    let home = home_with(plain());
    folio_today::full_until(home.path(), NOW + 500, NOW);
    let door = RecordingDoor::default();
    let refused = Folio::new(&door, home.path()).admit(&Admission {
        new_shares: 1,
        now: NOW,
        ..Admission::default()
    });
    assert_eq!(
        refused,
        Err(Stopped::Gated(Refused::SharesToday {
            until: (NOW + 500) * 1000
        }))
    );
}

#[test]
fn a_full_day_does_not_stop_a_new_version_of_a_share_already_made() {
    let home = home_with(plain());
    folio_today::full_until(home.path(), NOW + 500, NOW);
    let door = RecordingDoor::default();
    assert!(
        Folio::new(&door, home.path())
            .admit(&Admission::renewal(NOW))
            .is_ok()
    );
}

#[test]
fn new_shares_past_the_day_count_are_refused_until_the_next_day() {
    let home = home_with(FolioLimits {
        new_shares_a_day: Some(2),
        ..plain()
    });
    folio_today::counted(home.path(), "one", NOW);
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let one_more = Admission {
        new_shares: 1,
        now: NOW,
        ..Admission::default()
    };
    assert!(folio.admit(&one_more).is_ok());
    let two_more = Admission {
        new_shares: 2,
        ..one_more
    };
    assert_eq!(
        folio.admit(&two_more),
        Err(Stopped::Gated(Refused::SharesToday {
            until: folio_today::next_day(NOW) * 1000
        }))
    );
}

#[test]
fn holding_as_many_shares_as_the_limit_refuses_with_shares_full() {
    let home = home_with(FolioLimits {
        shares_at_most: Some(2),
        ..plain()
    });
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let held = |shares| Admission {
        shares_held: Some(shares),
        now: NOW,
        ..Admission::default()
    };
    assert!(folio.admit(&held(1)).is_ok());
    assert_eq!(
        folio.admit(&held(2)),
        Err(Stopped::Gated(Refused::SharesFull))
    );
}

#[test]
fn a_ttl_the_limits_do_not_offer_is_a_bad_upload() {
    let home = home_with(FolioLimits {
        ttl_days: Some(vec![1, 3, 7]),
        ..plain()
    });
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let days = |days| Admission {
        ttl_days: Some(days),
        now: NOW,
        ..Admission::default()
    };
    assert!(folio.admit(&days(7)).is_ok());
    assert_eq!(
        folio.admit(&days(5)),
        Err(Stopped::Gated(Refused::BadUpload))
    );
}

#[test]
fn a_second_press_inside_the_wait_is_slow_until_the_wait_ends() {
    let home = home_with(FolioLimits {
        upload_waits_minutes: Some(vec![1]),
        ..plain()
    });
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let press = |now| Admission {
        pressed: Some(ID),
        now,
        ..Admission::default()
    };
    assert!(folio.admit(&press(NOW)).is_ok());
    assert_eq!(
        folio.admit(&press(NOW + 10)),
        Err(Stopped::Gated(Refused::Slow {
            until: (NOW + 60) * 1000
        }))
    );
    assert!(folio.admit(&press(NOW + 60)).is_ok());
}

#[test]
fn a_refused_admission_records_no_press() {
    let home = home_with(FolioLimits {
        upload_waits_minutes: Some(vec![5]),
        ttl_days: Some(vec![7]),
        ..plain()
    });
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let refused = folio.admit(&Admission {
        pressed: Some(ID),
        ttl_days: Some(2),
        now: NOW,
        ..Admission::default()
    });
    assert_eq!(refused, Err(Stopped::Gated(Refused::BadUpload)));
    let later = folio.admit(&Admission {
        pressed: Some(ID),
        ttl_days: Some(7),
        now: NOW + 1,
        ..Admission::default()
    });
    assert!(later.is_ok());
}

#[test]
fn fits_refusing_gives_back_the_press() {
    let home = home_with(FolioLimits {
        upload_waits_minutes: Some(vec![5]),
        envelope_bytes_at_most: Some(10),
        ..plain()
    });
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let press = |now| Admission {
        pressed: Some(ID),
        now,
        ..Admission::default()
    };
    let pass = folio.admit(&press(NOW)).unwrap();
    assert_eq!(
        folio.fits(&pass, &[0u8; 11], None),
        Err(Stopped::Gated(Refused::TooBig))
    );
    assert!(folio.admit(&press(NOW + 1)).is_ok());
    assert_eq!(door.count(), 0);
}

#[test]
fn fits_refusing_the_files_gives_back_the_press() {
    let home = home_with(FolioLimits {
        upload_waits_minutes: Some(vec![5]),
        files_at_most: Some(1),
        ..plain()
    });
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let press = |now| Admission {
        pressed: Some(ID),
        now,
        ..Admission::default()
    };
    let pass = folio.admit(&press(NOW)).unwrap();
    let files = envelope_of(&[("a", 1, 1), ("b", 1, 1)]);
    assert_eq!(
        folio.fits(&pass, b"main", Some(&files)),
        Err(Stopped::Gated(Refused::TooBig))
    );
    assert!(folio.admit(&press(NOW + 1)).is_ok());
}

#[test]
fn fits_accepting_keeps_the_press() {
    let home = home_with(FolioLimits {
        upload_waits_minutes: Some(vec![5]),
        ..plain()
    });
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let press = |now| Admission {
        pressed: Some(ID),
        now,
        ..Admission::default()
    };
    let pass = folio.admit(&press(NOW)).unwrap();
    assert_eq!(folio.fits(&pass, b"main", None), Ok(()));
    assert!(matches!(
        folio.admit(&press(NOW + 1)),
        Err(Stopped::Gated(Refused::Slow { .. }))
    ));
}

#[test]
fn an_unreadable_manifest_passes_the_manifest_checks() {
    let limits = FolioLimits {
        pictures_at_most: Some(0),
        files_at_most: Some(0),
        files_bytes_at_most: Some(0),
        envelope_bytes_at_most: Some(1000),
        ..plain()
    };
    let (home, pass) = admitted_with(limits);
    let door = RecordingDoor::default();
    let folio = Folio::new(&door, home.path());
    let mut broken = b"TENV".to_vec();
    broken.extend_from_slice(&5u32.to_be_bytes());
    broken.extend_from_slice(b"{nope");
    assert_eq!(folio.fits(&pass, &broken, Some(&broken)), Ok(()));
    assert_eq!(folio.fits(&pass, b"no mark at all", Some(b"x")), Ok(()));
}

#[test]
fn an_unreadable_manifest_still_meets_the_raw_length_check() {
    let (sent, asked) = sending_main(
        FolioLimits {
            envelope_bytes_at_most: Some(10),
            ..plain()
        },
        b"TENV\0\0\0\x05{nope-and-more",
    );
    assert_eq!(sent, Err(Stopped::Gated(Refused::TooBig)));
    assert_eq!(asked, 0);
}
