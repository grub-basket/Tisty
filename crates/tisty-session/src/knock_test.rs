use tisty_carrier::Sealed;
use tisty_core::State;

use tisty_share_proto::handing::handed;
use tisty_share_proto::invite::Place;
use tisty_share_proto::seed::Seed;

use super::*;
use crate::testing_cloud::Provider;
use crate::{Desk, Ledger, seat};

const CLOUD: &str = "store_one";

struct Asking {
    _room: tempfile::TempDir,
    door: Door,
    remote: Arc<dyn Remote>,
}

fn paths_of(room: &std::path::Path, name: &str) -> Paths {
    let base = room.join(name);
    Paths::new(base.join("data"), base.join("config"))
}

fn asking() -> Asking {
    let room = tempfile::tempdir().unwrap();
    let remote: Arc<dyn Remote> = Arc::new(Provider::at(room.path().join("provider")));
    asking_over(room, remote)
}

fn asking_over(room: tempfile::TempDir, remote: Arc<dyn Remote>) -> Asking {
    let paths = paths_of(room.path(), "asker");
    let device = Ledger::open(paths.clone())
        .unwrap()
        .config()
        .device_id
        .clone();
    Asking {
        door: Door {
            paths,
            device,
            cloud: CLOUD.to_string(),
            plain: remote.clone(),
            home: room.path().join("asker").join("cloud"),
        },
        remote,
        _room: room,
    }
}

fn key() -> CloudKey {
    CloudKey::of(&Seed::from_bytes(&[9; 32]))
}

fn giver() -> SigningKey {
    SigningKey::from_bytes(&[1; 32])
}

fn answered_with(asking: &Asking, ask: &Ask, key: &CloudKey, signer: &SigningKey) {
    let handed = handed(ask, key, "dev_giver", signer).unwrap();
    knock::answer(
        &*asking.remote,
        &asking.door.home,
        &asking.door.device.0,
        &handed,
    )
    .unwrap();
}

fn marked(asking: &Asking, key: &CloudKey) {
    Sealed::opened(
        asking.remote.clone(),
        key.clone(),
        CLOUD,
        &key.named_for(CLOUD),
    )
    .unwrap()
    .mark_it()
    .unwrap();
}

fn still_answered(asking: &Asking) -> bool {
    knock::answered(&*asking.remote, &asking.door.home, &asking.door.device.0)
        .unwrap()
        .is_some()
}

#[test]
fn an_ask_is_left_up_there_for_the_machines_that_know_the_cloud() {
    let asking = asking();

    let (ask, _) = ask(&asking.door, "My phone", 1_780_000_000).unwrap();

    let knocks = knock::knocks(&*asking.remote, &asking.door.home).unwrap();
    assert_eq!(knocks.len(), 1);
    assert_eq!(knocks[0].device, asking.door.device.0);
    assert_eq!(knocks[0].ask.as_ref(), Some(&ask));
    assert_eq!(ask.name, "My phone");
    assert_eq!(ask.cloud, CLOUD);
    assert!(ask.holds());
}

#[test]
fn with_no_answer_there_is_nothing_to_judge() {
    let asking = asking();
    let (ask, one_use) = ask(&asking.door, "My phone", 1).unwrap();

    let judged = judged(&asking.door, &ask, &one_use, |_| unreachable!()).unwrap();

    assert!(judged.is_none());
}

#[test]
fn an_answer_nobody_has_vouched_for_yet_waits() {
    let asking = asking();
    let (ask, one_use) = ask(&asking.door, "My phone", 1).unwrap();
    answered_with(&asking, &ask, &key(), &giver());

    let judged = judged(&asking.door, &ask, &one_use, |_| None).unwrap();

    assert!(judged.is_none());
    assert!(still_answered(&asking), "the answer was taken away");
}

#[test]
fn an_answer_the_person_did_not_vouch_for_is_withdrawn() {
    let asking = asking();
    let (ask, one_use) = ask(&asking.door, "My phone", 1).unwrap();
    answered_with(&asking, &ask, &key(), &giver());

    let judged = judged(&asking.door, &ask, &one_use, |_| Some(false)).unwrap();

    assert!(judged.is_none());
    assert!(
        !still_answered(&asking),
        "a refused answer was left up there"
    );
}

#[test]
fn a_vouched_answer_hands_over_the_key_when_it_opens_the_cloud() {
    let asking = asking();
    marked(&asking, &key());
    let (ask, one_use) = ask(&asking.door, "My phone", 1).unwrap();
    answered_with(&asking, &ask, &key(), &giver());

    let got = judged(&asking.door, &ask, &one_use, |answer| {
        assert_eq!(answer.by, "dev_giver");
        Some(true)
    })
    .unwrap();

    assert_eq!(*got.unwrap().to_bytes(), *key().to_bytes());
    assert!(opens(&asking.door, &key()).unwrap());
}

#[test]
fn a_vouched_answer_whose_key_does_not_open_the_cloud_is_withdrawn() {
    let asking = asking();
    marked(&asking, &CloudKey::of(&Seed::from_bytes(&[4; 32])));
    let (ask, one_use) = ask(&asking.door, "My phone", 1).unwrap();
    answered_with(&asking, &ask, &key(), &giver());

    let got = judged(&asking.door, &ask, &one_use, |_| Some(true)).unwrap();

    assert!(got.is_none());
    assert!(!still_answered(&asking));
}

#[test]
fn an_answer_made_for_another_one_use_key_does_not_open() {
    let asking = asking();
    marked(&asking, &key());
    let (_, one_use) = ask(&asking.door, "My phone", 1).unwrap();
    let (other, _) = ask_again(&asking);
    answered_with(&asking, &other, &key(), &giver());

    let got = judged(&asking.door, &other, &one_use, |_| Some(true)).unwrap();

    assert!(got.is_none());
}

fn ask_again(asking: &Asking) -> (Ask, OneUse) {
    ask(&asking.door, "My phone", 2).unwrap()
}

#[test]
fn taking_the_key_brings_the_ask_down() {
    let asking = asking();
    ask(&asking.door, "My phone", 1).unwrap();

    taken(&asking.door);

    assert!(
        knock::knocks(&*asking.remote, &asking.door.home)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_ask_is_signed_with_the_key_this_machine_published() {
    let asking = asking();

    let (ask, _) = ask(&asking.door, "My phone", 1).unwrap();

    let mine = tisty_core::signing::mine(&asking.door.paths, &asking.door.device).unwrap();
    assert_eq!(ask.key(), Some(mine.verifying_key()));
}

#[test]
fn a_device_is_named_by_its_given_name_or_a_nickname() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = Ledger::open(paths_of(room.path(), "desk")).unwrap();
    let who = desk.config().device_id.clone();
    assert_eq!(
        name_of(desk.state(), &who),
        tisty_core::config::nicknamed(&who.0)
    );
    desk.config_mut().called = Some("Mario's phone".to_string());

    seat::take_a_seat(&mut desk).unwrap();

    assert_eq!(name_of(desk.state(), &who), "Mario's phone");
}

#[test]
fn only_a_machine_the_log_names_is_seated() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = Ledger::open(paths_of(room.path(), "desk")).unwrap();
    let who = desk.config().device_id.0.clone();
    assert!(!seated(desk.state(), &who));

    seat::take_a_seat(&mut desk).unwrap();

    assert!(seated(desk.state(), &who));
    assert!(!seated(desk.state(), "dev_nobody"));
}

#[test]
fn an_answer_is_ours_only_from_a_seated_machine_signing_with_its_published_key() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = Ledger::open(paths_of(room.path(), "desk")).unwrap();
    let who = desk.config().device_id.clone();
    let asking = asking();
    let (ask, _) = ask(&asking.door, "My phone", 1).unwrap();
    let mine = tisty_core::signing::mine(desk.paths(), &who).unwrap();
    let from_me = handed(&ask, &key(), &who.0, &mine).unwrap();
    let from_a_stranger = handed(&ask, &key(), &who.0, &giver()).unwrap();

    assert!(!from_ours(desk.state(), &from_me), "nobody was seated yet");
    seat::take_a_seat(&mut desk).unwrap();

    assert!(from_ours(desk.state(), &from_me));
    assert!(!from_ours(desk.state(), &from_a_stranger));
    assert!(!from_ours(&State::default(), &from_me));
}

fn invite_for() -> Invite {
    Invite::minted(
        &Place {
            provider: "onedrive",
            account: "0123",
            email: "mario@example.com",
        },
        CLOUD,
        &key(),
        "dev_giver",
        &giver().verifying_key(),
        4_000_000_000,
    )
    .unwrap()
}

#[test]
fn an_ask_still_up_there_has_not_been_turned_away() {
    let asking = asking();
    ask(&asking.door, "My phone", 1).unwrap();
    assert!(!turned_away(&asking.door).unwrap());

    ask_invited(&asking.door, "My phone", 2, &invite_for()).unwrap();

    assert!(!turned_away(&asking.door).unwrap());
}

#[test]
fn an_ask_taken_down_by_a_computer_counts_as_turned_away() {
    let asking = asking();
    ask_invited(&asking.door, "My phone", 2, &invite_for()).unwrap();

    knock::withdrawn(&*asking.remote, &asking.door.home, &asking.door.device.0).unwrap();

    assert!(turned_away(&asking.door).unwrap());
}

fn over_drive_and_onedrive() -> Vec<(&'static str, Arc<dyn Remote>)> {
    vec![
        ("drive", Arc::new(tisty_carrier::fakes::Fake::drive())),
        ("onedrive", Arc::new(tisty_carrier::fakes::Fake::onedrive())),
    ]
}

#[test]
fn an_invited_join_hands_the_key_over_google_drive_and_onedrive() {
    for (which, remote) in over_drive_and_onedrive() {
        let asking = asking_over(tempfile::tempdir().unwrap(), remote);
        marked(&asking, &key());
        let invite = invite_for();
        let (ask, one_use) = ask_invited(&asking.door, "My phone", 1, &invite).unwrap();
        let knocks = knock::knocks(&*asking.remote, &asking.door.home).unwrap();
        assert_eq!(knocks.len(), 1, "{which}");
        assert_eq!(knocks[0].ask.as_ref(), Some(&ask), "{which}");
        assert!(
            judged_invited(&asking.door, &ask, &one_use, &invite)
                .unwrap()
                .is_none(),
            "{which}: judged before any answer"
        );

        answered_with(&asking, &ask, &key(), &giver());
        let got = judged_invited(&asking.door, &ask, &one_use, &invite).unwrap();

        assert_eq!(*got.expect(which).to_bytes(), *key().to_bytes(), "{which}");
        assert!(opens(&asking.door, &key()).unwrap(), "{which}");
    }
}

#[test]
fn an_invited_answer_made_for_another_one_use_secret_is_not_taken_over_drive_and_onedrive() {
    for (which, remote) in over_drive_and_onedrive() {
        let asking = asking_over(tempfile::tempdir().unwrap(), remote);
        marked(&asking, &key());
        let invite = invite_for();
        let (_, one_use) = ask_invited(&asking.door, "My phone", 1, &invite).unwrap();
        let (other, _) = ask_invited(&asking.door, "My phone", 2, &invite).unwrap();
        answered_with(&asking, &other, &key(), &giver());

        let got = judged_invited(&asking.door, &other, &one_use, &invite).unwrap();

        assert!(got.is_none(), "{which}");
        assert!(!still_answered(&asking), "{which}: the bad answer stayed");
    }
}
