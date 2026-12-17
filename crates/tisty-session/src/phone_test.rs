use std::sync::Arc;

use tisty_carrier::Way;
use tisty_core::Paths;
use tisty_core::event::TaskAdd;
use tisty_core::{Config, Op};
use ulid::Ulid;

use super::*;
use crate::Desk;
use crate::testing_cloud::{Machine, Provider};

fn now() -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_780_000_000).unwrap()
}

fn titles(ledger: &Ledger) -> Vec<String> {
    let mut all: Vec<String> = ledger
        .state()
        .tasks
        .values()
        .map(|task| task.title.clone())
        .collect();
    all.sort();
    all
}

fn rounds(room: &std::path::Path) -> (Machine, Machine) {
    let remote = Arc::new(Provider::at(room.join("provider")));
    let desktop = Machine::at(room, "desktop", &remote);
    let phone = Machine::at(room, "phone", &remote);
    desktop.vouches_for(&phone);
    phone.vouches_for(&desktop);
    (desktop, phone)
}

fn a_phone_round(phone: &mut Machine, way: Way) -> Settled {
    let carrier: Shared = phone.carrier.clone();
    let setting = Setting::of(&phone.desk, carrier).unwrap();
    let done = setting.carry(way, &mut |_| {});
    after(&mut phone.desk, &setting, done, now()).unwrap()
}

#[test]
fn what_the_desktop_wrote_reaches_the_phone_and_is_kept_as_the_last_round() {
    let room = tempfile::tempdir().unwrap();
    let (mut desktop, mut phone) = rounds(room.path());
    desktop
        .desk
        .commit_all(vec![Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("call the bank", "a0"),
        }])
        .unwrap();
    desktop.carry(Way::Both, tisty_core::config::Holds::Everywhere);
    assert!(titles(&phone.desk).is_empty());

    let said = a_phone_round(&mut phone, Way::Both);

    assert!(matches!(said.carried, "came" | "both"), "{}", said.carried);
    assert_eq!(titles(&phone.desk), ["call the bank"]);
    assert_eq!(phone.desk.config().synced_at, Some(now()));
    let paths = Paths::new(
        room.path().join("phone").join("data"),
        room.path().join("phone").join("config"),
    );
    assert_eq!(Config::load_or_init(&paths).unwrap().synced_at, Some(now()));
}

#[test]
fn a_round_with_nothing_new_says_the_same() {
    let room = tempfile::tempdir().unwrap();
    let (mut desktop, mut phone) = rounds(room.path());
    desktop
        .desk
        .commit_all(vec![Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new("call the bank", "a0"),
        }])
        .unwrap();
    desktop.carry(Way::Both, tisty_core::config::Holds::Everywhere);
    a_phone_round(&mut phone, Way::Both);
    a_phone_round(&mut phone, Way::Both);

    let said = a_phone_round(&mut phone, Way::Both);

    assert_eq!(said.carried, "same");
    assert!(said.deferred.is_none());
    assert!(said.refused.is_none());
}

#[test]
fn the_setting_reads_the_documents_the_phone_holds_and_the_last_good_round() {
    let room = tempfile::tempdir().unwrap();
    let (_desktop, mut phone) = rounds(room.path());
    a_phone_round(&mut phone, Way::Both);
    let carrier: Shared = phone.carrier.clone();

    let setting = Setting::of(&phone.desk, carrier).unwrap();

    assert_eq!(setting.last_ok, Some(now()));
    assert_eq!(setting.home.device, phone.desk.config().device_id.0);
    assert!(setting.alive.is_empty());
}

#[test]
fn a_round_toward_a_place_that_is_not_there_does_not_stamp_the_time() {
    let room = tempfile::tempdir().unwrap();
    let (_desktop, mut phone) = rounds(room.path());
    let carrier: Shared = Arc::new(tisty_carrier::Folder::at(room.path().join("missing")));
    let setting = Setting::of(&phone.desk, carrier).unwrap();
    let done = setting.carry(Way::Both, &mut |_| {});

    let said = after(&mut phone.desk, &setting, done, now());

    assert_eq!(
        said.err().map(|refusal| refusal.code),
        Some("noMeetingPlace")
    );
    assert!(phone.desk.config().synced_at.is_none());
}

#[test]
fn bodies_a_failed_round_took_in_are_still_told_to_the_log() {
    let room = tempfile::tempdir().unwrap();
    let (_desktop, mut phone) = rounds(room.path());
    let carrier: Shared = phone.carrier.clone();
    let setting = Setting::of(&phone.desk, carrier).unwrap();
    let reference = "attachments/plano-12345678.png".to_string();
    let carried = Carried {
        done: Err(tisty_carrier::Trouble::NotNow("offline".into())),
        kept: vec![(
            reference.clone(),
            format!("ab12345678{}", "0".repeat(54)),
            3,
        )],
    };

    let said = after(&mut phone.desk, &setting, carried, now());

    assert!(said.is_err());
    assert!(phone.desk.state().kept.contains_key(&reference));
}

#[test]
fn a_phone_round_brings_what_a_computer_sent_over_google_drive_and_onedrive() {
    use tisty_carrier::fakes::Fake;
    for (which, fake) in [("drive", Fake::drive()), ("onedrive", Fake::onedrive())] {
        let room = tempfile::tempdir().unwrap();
        let remote: Arc<dyn tisty_carrier::Remote> = Arc::new(fake);
        let desktop = Machine::over(room.path(), "desktop", remote.clone());
        let mut phone = Machine::over(room.path(), "phone", remote);
        desktop.vouches_for(&phone);
        phone.vouches_for(&desktop);
        let mut desktop = desktop;
        desktop
            .desk
            .commit_all(vec![Op::TaskAdd {
                id: Ulid::generate(),
                d: TaskAdd::new("call the bank", "a0"),
            }])
            .unwrap();
        desktop.carry(Way::Both, tisty_core::config::Holds::Everywhere);
        assert!(titles(&phone.desk).is_empty(), "{which}");

        let said = a_phone_round(&mut phone, Way::Both);

        assert!(
            matches!(said.carried, "came" | "both"),
            "{which}: {}",
            said.carried
        );
        assert_eq!(titles(&phone.desk), ["call the bank"], "{which}");
        assert_eq!(phone.desk.config().synced_at, Some(now()), "{which}");
    }
}
