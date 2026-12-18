use super::*;
use crate::handed::tests::{Shut, Two, key, knows, sealed_with, syncing_with_onedrive, two};
use tisty_share_proto::handing::{OneUse, SigningKey, handed};

fn knocking_of(two: &Two) -> Knocking {
    std::sync::Arc::make_mut(&mut held(&two.asker).state)
        .devices
        .clear();
    sealed_with(two, &key(7));
    let knocking = Knocking::default();
    ask(&two.asker, &knocking, &two.asking, None).unwrap();
    knocking
}

fn step(two: &Two, knocking: &Knocking) -> Admitted {
    shown(&two.asker, knocking, &two.asking, None).unwrap()
}

fn newcomer(two: &Two) -> &str {
    &two.asking.device.0
}

fn code_shown(two: &Two, knocking: &Knocking) -> String {
    let compared = step(two, knocking);
    assert_eq!(compared.step, "compare");
    compared.code.unwrap()
}

fn impostor() -> SigningKey {
    SigningKey::from_bytes(&[5; 32])
}

#[test]
fn a_new_computer_is_let_in_once_its_code_is_typed_there_and_said_yes_to_here() {
    let two = two();
    let knocking = knocking_of(&two);
    let newcomers = looked(&two.giver, &two.giving, Some(key(7))).unwrap();
    assert_eq!(newcomers.len(), 1);
    assert!(!newcomers[0].taken);
    assert_eq!(step(&two, &knocking).step, "waiting");

    offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two)).unwrap();
    let code = code_shown(&two, &knocking);
    granted(&two.giver, &two.giving, Some(key(7)), newcomer(&two), &code).unwrap();
    assert_eq!(
        step(&two, &knocking).step,
        "compare",
        "taken before the person said yes here"
    );

    trusted(&knocking, &two.asking, &code).unwrap();

    assert_eq!(step(&two, &knocking).step, "done");
    assert_eq!(
        crate::handed::kept(&two.cloud)
            .unwrap()
            .map(|one| one.named_for(&two.cloud)),
        Some(key(7).named_for(&two.cloud))
    );
}

#[test]
fn a_code_typed_wrong_or_before_the_new_computer_shows_one_hands_nothing_over() {
    let two = two();
    let knocking = knocking_of(&two);
    offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two)).unwrap();

    let early = granted(&two.giver, &two.giving, Some(key(7)), newcomer(&two), "1");
    assert_eq!(early.unwrap_err().code, "admitNotYet");
    let code = code_shown(&two, &knocking);
    let wrong: String = code
        .chars()
        .map(|one| match one {
            '0'..='8' => char::from(one as u8 + 1),
            '9' => '0',
            other => other,
        })
        .collect();
    let refused = granted(
        &two.giver,
        &two.giving,
        Some(key(7)),
        newcomer(&two),
        &wrong,
    );

    assert_eq!(refused.unwrap_err().code, "admitWrongCode");
    assert_eq!(
        knock::answered(&*two.plain, &two.asking.home, newcomer(&two)).unwrap(),
        None
    );
    let spaced = code.replace(' ', "");
    granted(
        &two.giver,
        &two.giving,
        Some(key(7)),
        newcomer(&two),
        &spaced,
    )
    .unwrap();
}

#[test]
fn a_giver_swapped_on_the_way_makes_the_typed_code_fail() {
    let two = two();
    let knocking = knocking_of(&two);
    offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two)).unwrap();
    let (ask, _) = asked_now(&knocking, &two.asking).unwrap();
    knock::knocked(&*two.plain, &two.asking.home, &ask).unwrap();
    let fake = Giver::of("dev_zz", "Impostor", &impostor().verifying_key());
    knock::offered(&*two.plain, &two.asking.home, newcomer(&two), &fake).unwrap();

    let shown_there = code_shown(&two, &knocking);

    assert!(
        granted(
            &two.giver,
            &two.giving,
            Some(key(7)),
            newcomer(&two),
            &shown_there
        )
        .is_err()
    );
}

#[test]
fn an_answer_from_another_than_the_trusted_giver_is_taken_away() {
    let two = two();
    let knocking = knocking_of(&two);
    offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two)).unwrap();
    let code = code_shown(&two, &knocking);
    trusted(&knocking, &two.asking, &code).unwrap();
    let (ask, _) = asked_now(&knocking, &two.asking).unwrap();
    let forged = handed(&ask, &key(4), "dev_zz", &impostor()).unwrap();
    knock::answer(&*two.plain, &two.asking.home, newcomer(&two), &forged).unwrap();

    assert_eq!(step(&two, &knocking).step, "trusted");
    assert!(crate::handed::kept(&two.cloud).unwrap().is_none());
    assert_eq!(
        knock::answered(&*two.plain, &two.asking.home, newcomer(&two)).unwrap(),
        None
    );
}

#[test]
fn only_the_first_computer_to_take_an_ask_lets_it_in() {
    let two = two();
    let _knocking = knocking_of(&two);
    let other = Giver::of("dev_zz", "PC", &impostor().verifying_key());
    knock::offered(&*two.plain, &two.asking.home, newcomer(&two), &other).unwrap();

    let taken = offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two));
    assert_eq!(taken.unwrap_err().code, "admitTaken");
    let refused = granted(&two.giver, &two.giving, Some(key(7)), newcomer(&two), "");
    assert_eq!(refused.unwrap_err().code, "admitTaken");
    assert!(looked(&two.giver, &two.giving, Some(key(7))).unwrap()[0].taken);
}

#[test]
fn a_computer_that_only_knows_itself_and_never_carried_here_asks_as_a_newcomer() {
    let two = two();
    sealed_with(&two, &key(7));
    std::fs::remove_file(two.asking.home.join(tisty_carrier::CARRIED)).unwrap();
    let knocking = Knocking::default();

    ask(&two.asker, &knocking, &two.asking, None).unwrap();

    assert!(held(&two.asker).state.devices.contains(&two.asking.device));
    assert!(!crate::handed::joined_here(
        &held(&two.asker),
        &two.asking.home
    ));
}

#[test]
fn a_computer_already_on_the_list_is_no_newcomer_and_one_without_the_key_lets_nobody_in() {
    let two = two();
    sealed_with(&two, &key(7));
    knows(&two.giver, &two.asking);
    let knocking = Knocking::default();
    let on_list = ask(&two.asker, &knocking, &two.asking, None);
    assert_eq!(on_list.unwrap_err().code, "admitOnList");
    let mut asked = None;
    crate::handed::ask_now(&two.asker, &mut asked, &two.asking).unwrap();

    assert!(
        looked(&two.giver, &two.giving, Some(key(7)))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        looked(&two.giver, &two.giving, None).unwrap_err().code,
        "admitNoKey"
    );
    let already = ask(&two.asker, &knocking, &two.asking, Some(key(7)));
    assert_eq!(already.unwrap_err().code, "admitAlreadyIn");
}

#[test]
fn cancelling_takes_the_ask_its_giver_and_its_reveal_away() {
    let two = two();
    let knocking = knocking_of(&two);
    offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two)).unwrap();
    code_shown(&two, &knocking);

    cancelled(&knocking, &two.asking).unwrap();

    assert_eq!(step(&two, &knocking).step, "idle");
    assert!(
        knock::knocks(&*two.plain, &two.asking.home)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        knock::reveal_of(&*two.plain, &two.asking.home, newcomer(&two)).unwrap(),
        None
    );
}

#[test]
fn letting_it_in_twice_keeps_the_answer_already_put_up() {
    let two = two();
    let knocking = knocking_of(&two);
    offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two)).unwrap();
    let code = code_shown(&two, &knocking);
    granted(&two.giver, &two.giving, Some(key(7)), newcomer(&two), &code).unwrap();
    let first = knock::answered(&*two.plain, &two.asking.home, newcomer(&two)).unwrap();

    granted(&two.giver, &two.giving, Some(key(7)), newcomer(&two), &code).unwrap();

    assert_eq!(
        knock::answered(&*two.plain, &two.asking.home, newcomer(&two)).unwrap(),
        first
    );
}

#[test]
fn an_answer_already_trusted_is_taken_even_past_the_ask_s_hour() {
    let two = two();
    let knocking = knocking_of(&two);
    let one_use = OneUse::minted().unwrap();
    let mine = tisty_core::signing::mine(&two.asking.paths, &two.asking.device).unwrap();
    let old = Ask::signed(
        newcomer(&two),
        "PC",
        &mine,
        &one_use,
        &two.cloud,
        now() - NEW_FOR - 60,
    );
    knock::knocked(&*two.plain, &two.asking.home, &old).unwrap();
    let reveal = one_use.revealed();
    *knocking.asked.lock().unwrap() = Some((old.clone(), one_use));
    let giving = tisty_core::signing::mine(&two.giving.paths, &two.giving.device).unwrap();
    let giver = Giver::of(&two.giving.device.0, "Mac", &giving.verifying_key());
    knock::offered(&*two.plain, &two.asking.home, newcomer(&two), &giver).unwrap();
    let code = old.code(&giving.verifying_key(), &reveal).unwrap();
    trusted(&knocking, &two.asking, &code).unwrap();
    let answer = handed(&old, &key(7), &two.giving.device.0, &giving).unwrap();
    knock::answer(&*two.plain, &two.asking.home, newcomer(&two), &answer).unwrap();

    assert_eq!(step(&two, &knocking).step, "done");
}

#[test]
fn an_ask_past_its_hour_is_made_again_rather_than_left_waiting() {
    let two = two();
    let knocking = knocking_of(&two);
    let one_use = OneUse::minted().unwrap();
    let signer = tisty_core::signing::mine(&two.asking.paths, &two.asking.device).unwrap();
    let old = Ask::signed(
        newcomer(&two),
        "PC",
        &signer,
        &one_use,
        &two.cloud,
        now() - NEW_FOR - 60,
    );
    *knocking.asked.lock().unwrap() = Some((old.clone(), one_use));

    assert_eq!(step(&two, &knocking).step, "waiting");

    let up_there = knock::ask_of(&*two.plain, &two.asking.home, newcomer(&two))
        .unwrap()
        .unwrap();
    assert_ne!(up_there, old);
    assert!(now() - up_there.at < 60);
}

#[test]
fn an_answer_already_standing_from_another_is_put_aside_for_this_one() {
    let two = two();
    let knocking = knocking_of(&two);
    offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two)).unwrap();
    let code = code_shown(&two, &knocking);
    let (ask, _) = asked_now(&knocking, &two.asking).unwrap();
    let forged = handed(&ask, &key(4), "dev_zz", &impostor()).unwrap();
    knock::answer(&*two.plain, &two.asking.home, newcomer(&two), &forged).unwrap();

    granted(&two.giver, &two.giving, Some(key(7)), newcomer(&two), &code).unwrap();
    trusted(&knocking, &two.asking, &code).unwrap();

    assert_eq!(step(&two, &knocking).step, "done");
}

#[test]
fn the_computer_that_took_an_ask_still_sees_it_as_its_own() {
    let two = two();
    let _knocking = knocking_of(&two);
    offer(&two.giver, &two.giving, Some(key(7)), newcomer(&two)).unwrap();

    assert!(!looked(&two.giver, &two.giving, Some(key(7))).unwrap()[0].taken);
}

#[test]
fn an_ask_past_its_hour_that_a_computer_took_is_not_made_again() {
    let two = two();
    let knocking = knocking_of(&two);
    let one_use = OneUse::minted().unwrap();
    let mine = tisty_core::signing::mine(&two.asking.paths, &two.asking.device).unwrap();
    let old = Ask::signed(
        newcomer(&two),
        "PC",
        &mine,
        &one_use,
        &two.cloud,
        now() - NEW_FOR - 60,
    );
    knock::knocked(&*two.plain, &two.asking.home, &old).unwrap();
    *knocking.asked.lock().unwrap() = Some((old.clone(), one_use));
    let giver = Giver::of("dev_zz", "Mac", &impostor().verifying_key());
    knock::offered(&*two.plain, &two.asking.home, newcomer(&two), &giver).unwrap();

    assert_eq!(step(&two, &knocking).step, "compare");

    assert_eq!(
        knock::ask_of(&*two.plain, &two.asking.home, newcomer(&two)).unwrap(),
        Some(old)
    );
}

fn asked_of(hitch: fn() -> tisty_carrier::Hitch) -> Refusal {
    let mut two = two();
    std::sync::Arc::make_mut(&mut held(&two.asker).state)
        .devices
        .clear();
    syncing_with_onedrive(&two.asker);
    two.asking.plain = std::sync::Arc::new(Shut(hitch));
    let refused = ask(&two.asker, &Knocking::default(), &two.asking, None).expect_err("shut");
    named(&two.asker, refused)
}

#[test]
fn asking_to_be_let_in_with_the_access_lost_says_who_no_longer_lets_tisty_in() {
    let refused = asked_of(|| tisty_carrier::Hitch::Lost);

    assert_eq!(refused.code, "cloudLost");
    assert_eq!(refused.name.as_deref(), Some("OneDrive"));
}

#[test]
fn asking_to_be_let_in_while_the_cloud_is_out_of_reach_is_still_one_to_try_later() {
    let refused = asked_of(|| tisty_carrier::Hitch::Unreachable(None, "no answer".into()));

    assert_eq!(refused.code, "admitNotNow");
    assert_eq!(refused.name, None);
}

#[test]
fn a_refusal_that_already_names_who_or_has_no_cloud_to_name_stays_as_it_was() {
    let two = two();
    let lost = named(&two.asker, Refusal::of("cloudLost"));
    assert_eq!((lost.code, lost.name), ("cloudLost", None));

    syncing_with_onedrive(&two.asker);
    let lost = named(&two.asker, Refusal::about("cloudLost", "Google Drive"));
    assert_eq!(lost.name.as_deref(), Some("Google Drive"));
}

fn inviting(two: &Two) -> Knocking {
    sealed_with(two, &key(7));
    syncing_with_onedrive(&two.giver);
    std::sync::Arc::make_mut(&mut held(&two.asker).state)
        .devices
        .clear();
    let knocking = Knocking::default();
    invite(&two.giver, &knocking, &two.giving, Some(key(7))).unwrap();
    knocking
}

fn shown_invite(knocking: &Knocking) -> Invite {
    invited_now(knocking).as_ref().unwrap().invite.clone()
}

fn phone_asks(two: &Two, invite: &Invite, at: i64) -> (Ask, OneUse) {
    tisty_session::knock::ask_invited(&two.asking, "Pixel", at, invite).unwrap()
}

fn polled(two: &Two, knocking: &Knocking) -> Invited {
    invited(&two.giver, knocking, &two.giving, Some(key(7))).unwrap()
}

fn other_invite(two: &Two) -> Invite {
    let giver = tisty_core::signing::mine(&two.giving.paths, &two.giving.device).unwrap();
    Invite::minted(
        &Place {
            provider: "onedrive",
            account: "0123",
            email: "mario@example.com",
        },
        &two.cloud,
        &key(7),
        &two.giving.device.0,
        &giver.verifying_key(),
        now() + 300,
    )
    .unwrap()
}

fn ask_without_proof(two: &Two, at: i64) -> Ask {
    let mine = tisty_core::signing::mine(&two.asking.paths, &two.asking.device).unwrap();
    let ask = Ask::signed(
        newcomer(two),
        "PC",
        &mine,
        &OneUse::minted().unwrap(),
        &two.cloud,
        at,
    );
    knock::knocked(&*two.plain, &two.asking.home, &ask).unwrap();
    ask
}

fn aged(knocking: &Knocking, by: Duration) {
    invited_now(knocking).as_mut().unwrap().made = Instant::now().checked_sub(by).unwrap();
}

fn answered_there(two: &Two) -> bool {
    knock::answered(&*two.plain, &two.asking.home, newcomer(two))
        .unwrap()
        .is_some()
}

#[test]
fn inviting_draws_a_qr_that_runs_out_after_five_minutes() {
    let two = two();
    sealed_with(&two, &key(7));
    syncing_with_onedrive(&two.giver);
    let knocking = Knocking::default();

    let shown = invite(&two.giver, &knocking, &two.giving, Some(key(7))).unwrap();

    assert!(shown.qr.starts_with("<svg"));
    assert!(shown.qr.contains("<path"));
    assert!((now() + 295..=now() + 301).contains(&shown.until));
    let made = shown_invite(&knocking);
    assert_eq!(made.cloud, two.cloud);
    assert_eq!(made.by, two.giving.device.0);
    assert_eq!(made.until, shown.until);
    assert!(made.opened_by(&key(7)));
}

#[test]
fn inviting_without_the_key_is_refused() {
    let two = two();
    syncing_with_onedrive(&two.giver);
    let knocking = Knocking::default();

    let refused = invite(&two.giver, &knocking, &two.giving, None);

    assert_eq!(refused.unwrap_err().code, "admitNoKey");
    assert!(invited_now(&knocking).is_none());
    let polled = invited(&two.giver, &knocking, &two.giving, None);
    assert_eq!(polled.unwrap_err().code, "admitNoKey");
}

#[test]
fn a_phone_that_reads_the_qr_is_let_in_without_any_code_typed() {
    let two = two();
    let knocking = inviting(&two);
    let invite = Invite::read(&shown_invite(&knocking).said()).unwrap();
    assert_eq!(
        polled(&two, &knocking),
        Invited {
            step: "showing",
            name: None
        }
    );

    let (ask, one_use) = phone_asks(&two, &invite, now());
    let joined = polled(&two, &knocking);

    assert_eq!(
        joined,
        Invited {
            step: "joined",
            name: Some("Pixel".into())
        }
    );
    assert_eq!(polled(&two, &knocking), joined);
    let got = tisty_session::knock::judged_invited(&two.asking, &ask, &one_use, &invite)
        .unwrap()
        .unwrap();
    assert_eq!(got.named_for(&two.cloud), key(7).named_for(&two.cloud));
}

#[test]
fn an_ask_with_no_proof_is_not_let_in_by_the_qr_and_still_waits_for_its_code() {
    let two = two();
    let knocking = inviting(&two);
    ask_without_proof(&two, now());

    assert_eq!(polled(&two, &knocking).step, "showing");

    assert!(!answered_there(&two));
    let waiting = looked(&two.giver, &two.giving, Some(key(7))).unwrap();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].name, "PC");
    assert!(invited_now(&knocking).as_ref().unwrap().spent.is_none());
}

#[test]
fn a_proof_from_another_invite_is_not_let_in() {
    let two = two();
    let knocking = inviting(&two);
    let stranger = other_invite(&two);
    assert!(stranger != shown_invite(&knocking));
    phone_asks(&two, &stranger, now());

    assert_eq!(polled(&two, &knocking).step, "showing");

    assert!(!answered_there(&two));
    assert!(invited_now(&knocking).as_ref().unwrap().joined.is_none());
}

#[test]
fn a_proof_copied_onto_an_ask_changed_afterwards_is_not_let_in() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    let (mut ask, _) = phone_asks(&two, &invite, now());
    ask.name = "Someone else".into();
    knock::knocked(&*two.plain, &two.asking.home, &ask).unwrap();

    assert_eq!(polled(&two, &knocking).step, "showing");

    assert!(!answered_there(&two));
}

#[test]
fn an_invite_past_its_five_minutes_lets_nobody_in() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    phone_asks(&two, &invite, now());
    aged(&knocking, INVITED_FOR + Duration::from_secs(1));

    let late = polled(&two, &knocking);

    assert_eq!(
        late,
        Invited {
            step: "expired",
            name: None
        }
    );
    assert!(!answered_there(&two));
    assert_eq!(polled(&two, &knocking).step, "none");
}

#[test]
fn an_invite_still_within_its_five_minutes_lets_in() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    phone_asks(&two, &invite, now());
    aged(&knocking, INVITED_FOR - Duration::from_secs(30));

    assert_eq!(polled(&two, &knocking).step, "joined");
}

#[test]
fn once_one_ask_has_spent_the_invite_a_different_ask_is_not_let_in() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    let (first, _) = phone_asks(&two, &invite, now());
    assert_eq!(polled(&two, &knocking).step, "joined");
    let (second, _) = phone_asks(&two, &invite, now() + 1);
    assert_ne!(first.sig, second.sig);

    assert!(!claimed(&knocking, &invite, &second));
    invited_now(&knocking).as_mut().unwrap().joined = None;
    assert_eq!(polled(&two, &knocking).step, "showing");

    assert_eq!(
        invited_now(&knocking).as_ref().unwrap().spent.as_deref(),
        Some(first.sig.as_str())
    );
    assert!(invited_now(&knocking).as_ref().unwrap().joined.is_none());
}

#[test]
fn the_same_ask_that_spent_the_invite_may_come_back_after_a_failed_answer() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    let (ask, _) = phone_asks(&two, &invite, now());
    invited_now(&knocking).as_mut().unwrap().spent = Some(ask.sig.clone());
    assert!(!answered_there(&two));

    let again = polled(&two, &knocking);

    assert_eq!(again.step, "joined");
    assert!(answered_there(&two));
    assert!(claimed(&knocking, &invite, &ask));
}

#[test]
fn an_ask_past_the_expiry_that_already_spent_the_invite_is_still_let_in() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    let (ask, _) = phone_asks(&two, &invite, now());
    invited_now(&knocking).as_mut().unwrap().spent = Some(ask.sig.clone());
    aged(&knocking, INVITED_FOR + Duration::from_secs(60));

    assert_eq!(polled(&two, &knocking).step, "joined");
}

#[test]
fn after_the_invite_is_taken_away_nothing_is_shown_and_nobody_is_let_in() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    phone_asks(&two, &invite, now());

    uninvited(&knocking);

    assert_eq!(
        polled(&two, &knocking),
        Invited {
            step: "none",
            name: None
        }
    );
    assert!(!answered_there(&two));
}

#[test]
fn a_new_qr_replaces_the_one_before_so_the_old_proof_stops_working() {
    let two = two();
    let knocking = inviting(&two);
    let old = shown_invite(&knocking);
    invite(&two.giver, &knocking, &two.giving, Some(key(7))).unwrap();
    assert!(old != shown_invite(&knocking));
    phone_asks(&two, &old, now());

    assert_eq!(polled(&two, &knocking).step, "showing");

    assert!(!answered_there(&two));
}

#[test]
fn a_phone_asking_with_the_qr_is_not_offered_for_a_typed_code() {
    let two = two();
    let knocking = inviting(&two);
    phone_asks(&two, &shown_invite(&knocking), now());

    assert!(
        looked(&two.giver, &two.giving, Some(key(7)))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_answer_put_up_but_never_read_back_still_shows_the_phone_as_in() {
    let two = two();
    let knocking = inviting(&two);
    let (ask, _) = phone_asks(&two, &shown_invite(&knocking), now());
    invited_now(&knocking).as_mut().unwrap().spent = Some(ask.sig.clone());
    let signer = tisty_core::signing::mine(&two.giving.paths, &two.giving.device).unwrap();
    let answer = handed(&ask, &key(7), &two.giving.device.0, &signer).unwrap();
    knock::answer(&*two.plain, &two.asking.home, newcomer(&two), &answer).unwrap();

    assert_eq!(
        polled(&two, &knocking),
        Invited {
            step: "joined",
            name: Some("Pixel".into())
        }
    );
}

#[test]
fn the_ask_that_spent_the_invite_stops_coming_back_once_its_retries_run_out() {
    let two = two();
    let knocking = inviting(&two);
    let (ask, _) = phone_asks(&two, &shown_invite(&knocking), now());
    invited_now(&knocking).as_mut().unwrap().spent = Some(ask.sig.clone());
    aged(&knocking, RETRIED_FOR + Duration::from_secs(1));

    assert_eq!(polled(&two, &knocking).step, "expired");
    assert!(!answered_there(&two));
}

#[test]
fn a_key_that_is_not_the_one_the_qr_named_is_refused_and_taken_down() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    let (ask, one_use) = phone_asks(&two, &invite, now());
    assert_eq!(polled(&two, &knocking).step, "joined");
    let mut named_otherwise = invite.clone();
    named_otherwise.named = key(8).named_for(&two.cloud);

    let got = tisty_session::knock::judged_invited(&two.asking, &ask, &one_use, &named_otherwise)
        .unwrap();

    assert!(got.is_none());
    assert!(!answered_there(&two));
}

fn ask_up_there(two: &Two) -> Option<Ask> {
    knock::ask_of(&*two.plain, &two.asking.home, newcomer(two)).unwrap()
}

#[test]
fn an_invited_ask_past_its_hour_is_taken_down_and_not_listed() {
    let two = two();
    let knocking = inviting(&two);
    phone_asks(&two, &shown_invite(&knocking), now() - NEW_FOR - 60);

    let listed = looked(&two.giver, &two.giving, Some(key(7))).unwrap();

    assert!(listed.is_empty());
    assert_eq!(ask_up_there(&two), None);
}

#[test]
fn a_fresh_invited_ask_stays_up_and_is_not_listed() {
    let two = two();
    let knocking = inviting(&two);
    let (ask, _) = phone_asks(&two, &shown_invite(&knocking), now());

    let listed = looked(&two.giver, &two.giving, Some(key(7))).unwrap();

    assert!(listed.is_empty());
    assert_eq!(ask_up_there(&two), Some(ask));
}

#[test]
fn an_old_ask_with_no_proof_is_not_taken_down_by_looking() {
    let two = two();
    let _knocking = inviting(&two);
    let old = ask_without_proof(&two, now() - NEW_FOR - 60);

    looked(&two.giver, &two.giving, Some(key(7))).unwrap();

    assert_eq!(ask_up_there(&two), Some(old));
}

#[test]
fn an_ask_that_proves_an_invite_already_spent_on_another_ask_is_taken_down() {
    let two = two();
    let knocking = inviting(&two);
    let invite = shown_invite(&knocking);
    let (first, _) = phone_asks(&two, &invite, now());
    invited_now(&knocking).as_mut().unwrap().spent = Some(first.sig.clone());
    let (second, _) = phone_asks(&two, &invite, now() + 1);
    assert_ne!(first.sig, second.sig);
    assert_eq!(ask_up_there(&two), Some(second));

    assert_eq!(polled(&two, &knocking).step, "showing");

    assert_eq!(ask_up_there(&two), None);
}

#[cfg(not(tisty_flag = "phone"))]
#[test]
fn with_the_phone_flag_off_no_qr_is_minted_for_a_phone() {
    assert_eq!(phones_join().unwrap_err().code, "admitNotNow");
}

#[cfg(tisty_flag = "phone")]
#[test]
fn with_the_phone_flag_on_a_qr_is_minted_for_a_phone() {
    assert!(phones_join().is_ok());
}
