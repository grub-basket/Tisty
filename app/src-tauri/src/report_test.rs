use super::*;

fn listed(
    told: &[tisty_core::event::Event],
    mine: &str,
    gone: &std::collections::BTreeSet<tisty_core::DeviceId>,
    assistants: &std::collections::BTreeSet<tisty_core::DeviceId>,
) -> Vec<Machine> {
    let nowhere = tempfile::tempdir().unwrap();
    machines(
        told,
        mine,
        &Known {
            gone,
            assistants,
            keys: &Default::default(),
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &tisty_core::Paths::new(nowhere.path().join("data"), nowhere.path().join("config")),
        None,
    )
}

#[test]
fn an_empty_store_weighs_nothing_instead_of_failing() {
    let tmp = tempfile::tempdir().unwrap();

    assert_eq!(weighed(&tmp.path().join("absent")), 0);
    assert_eq!(devices(&tmp.path().join("absent")), 0);
    assert_eq!(attachments(tmp.path()).files, 0);
}

#[test]
fn what_is_carried_leaves_out_what_else_shares_the_folder() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path();
    std::fs::create_dir_all(data.join("docs")).unwrap();
    std::fs::create_dir_all(data.join("attachments")).unwrap();
    std::fs::create_dir_all(data.join("sandboxes/trial")).unwrap();
    std::fs::write(data.join("docs/a3f1-0001.md"), [0u8; 10]).unwrap();
    std::fs::write(data.join("attachments/foto-a1b2c3d4.png"), [0u8; 20]).unwrap();
    std::fs::write(data.join("sandboxes/trial/huge.bin"), [0u8; 500]).unwrap();
    // Named as no backup takes them, so they are not weighed either.
    std::fs::write(data.join("docs/notes.txt"), [0u8; 40]).unwrap();
    std::fs::write(data.join("attachments/b.png.part"), [0u8; 80]).unwrap();

    assert_eq!(carried(data), 30);
}

#[test]
fn what_is_under_the_root_is_weighed_all_the_way_down() {
    let tmp = tempfile::tempdir().unwrap();
    let deep = tmp.path().join("store").join("dev_a");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("0001.jsonl"), b"0123456789").unwrap();
    std::fs::write(tmp.path().join("loose.txt"), b"12345").unwrap();

    assert_eq!(weighed(tmp.path()), 15);
    assert_eq!(devices(&tmp.path().join("store")), 1);
}

#[test]
fn attachments_are_counted_in_the_one_flat_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("attachments");
    std::fs::create_dir_all(&at).unwrap();
    for leaf in ["one-1a2b3c4d.pdf", "two-5e6f7a8b.pdf"] {
        std::fs::write(at.join(leaf), b"1234").unwrap();
    }

    let held = attachments(tmp.path());
    assert_eq!(held.files, 2);
    assert_eq!(held.bytes, 8);
}

fn wrote(who: &str, ago: i64) -> tisty_core::Event {
    let when = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(ago);
    tisty_core::Event {
        version: 1,
        timestamp: when,
        device: tisty_core::DeviceId(who.into()),
        batch: None,
        undo: false,
        redo: false,
        seq: 0,
        optional: false,
        zone: None,
        via: None,
        op: tisty_core::event::Op::TaskAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::TaskAdd::new("algo", "a0"),
        },
    }
}

#[test]
fn every_machine_that_ever_wrote_is_named() {
    let told = [wrote("mac0", 0), wrote("win1", 60)];

    let all = listed(&told, "mac0", &Default::default(), &Default::default());

    assert_eq!(all.len(), 2);
    assert_eq!(all.iter().filter(|one| one.mine).count(), 1);
    assert!(
        all.iter().all(|one| one.when > 0),
        "without a date there is no way to see who is behind"
    );
}

#[test]
fn a_machine_that_was_removed_stops_being_listed() {
    let told = [wrote("mac0", 0), wrote("win1", 60)];

    let all = listed(
        &told,
        "mac0",
        &[tisty_core::DeviceId("win1".into())].into(),
        &Default::default(),
    );

    assert_eq!(all.len(), 1, "removing did not remove it from the list");
    assert_eq!(all[0].id, "mac0");
}

#[test]
fn the_one_that_wrote_last_is_shown_first() {
    let told = [wrote("old0", 60 * 60 * 24 * 12), wrote("new1", 0)];

    let all = listed(&told, "new1", &Default::default(), &Default::default());

    assert_eq!(all[0].id, "new1");
    assert!(
        all[0].when - all[1].when > 60 * 60 * 24 * 11,
        "a machine twelve days behind has to look twelve days behind"
    );
}

#[test]
fn a_machine_is_dated_by_its_last_write_and_not_its_first() {
    let told = [wrote("mac0", 60 * 60 * 24 * 30), wrote("mac0", 0)];

    let when = listed(&told, "mac0", &Default::default(), &Default::default())[0].when;
    let now = jiff::Timestamp::now().as_second();

    assert!(
        now - when < 60 * 60,
        "an old segment must not make a busy machine look abandoned"
    );
}

#[test]
fn a_machine_is_dated_by_what_it_wrote_not_by_when_the_copy_landed_here() {
    let told = [wrote("mac0", 0), wrote("win1", 60 * 60 * 24 * 12)];

    let all = listed(&told, "mac0", &Default::default(), &Default::default());
    let quiet = all.iter().find(|one| one.id == "win1").unwrap();
    let ago = jiff::Timestamp::now().as_second() - quiet.when;

    assert!(
        ago > 60 * 60 * 24 * 11,
        "a machine twelve days quiet looked freshly written: {ago}s"
    );
}

#[test]
fn an_assistant_is_not_a_machine_anyone_can_be_asked_to_open() {
    let agent = tisty_core::DeviceId("dev_agent".into());
    let told = [wrote("mac0", 0), wrote("dev_agent", 60)];
    let all = listed(&told, "mac0", &Default::default(), &[agent.clone()].into());
    assert_eq!(all.len(), 1, "only the machine is listed");
    assert_eq!(all[0].id, "mac0");
}

#[test]
fn what_the_folder_holds_and_this_machine_let_go_of_is_counted_once() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    let shared = tmp.path().join("shared");

    let here = data.join("attachments").join("ab");
    std::fs::create_dir_all(&here).unwrap();
    std::fs::write(here.join("foto-a1b2c3d4.png"), vec![0u8; 100]).unwrap();

    let theirs = shared.join("attachments");
    std::fs::create_dir_all(theirs.join("ab")).unwrap();
    std::fs::create_dir_all(theirs.join("cd")).unwrap();
    std::fs::write(theirs.join("ab").join("foto-a1b2c3d4.png"), vec![0u8; 100]).unwrap();
    std::fs::write(theirs.join("cd").join("video-9f8e7d6c.mp4"), vec![0u8; 900]).unwrap();

    assert_eq!(also_weighed(&data, None), 0, "nothing is shared");
    assert_eq!(
        also_weighed(&data, Some(&shared)),
        900,
        "the one that is in both places is already weighed at home"
    );
}

#[test]
fn a_machine_shows_both_the_key_it_publishes_and_the_one_somebody_answered_for() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let paths = tisty_core::Paths::new(data.clone(), room.path().join("config"));
    let who = tisty_core::DeviceId("win1".into());
    let said = tisty_core::signing::shown(&tisty_core::signing::mine(&paths, &who).unwrap());
    let told = [wrote("mac0", 0), wrote("win1", 60)];
    let keys = [(who.clone(), said.clone())].into();

    let before = machines(
        &told,
        "mac0",
        &Known {
            gone: &Default::default(),
            assistants: &Default::default(),
            keys: &keys,
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &paths,
        None,
    );
    let one = before.iter().find(|one| one.id == "win1").unwrap();
    assert_eq!(one.signs.as_deref(), Some(said.as_str()));
    assert_eq!(one.confirmed, None, "nobody answered for it yet");
    assert_eq!(one.confirmed_when, 0);

    assert!(tisty_core::vouched::confirm(&data, &who, &said));
    let after = machines(
        &told,
        "mac0",
        &Known {
            gone: &Default::default(),
            assistants: &Default::default(),
            keys: &keys,
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &paths,
        None,
    );
    let one = after.iter().find(|one| one.id == "win1").unwrap();
    assert_eq!(one.confirmed.as_deref(), Some(said.as_str()));
    assert!(
        one.confirmed_when > 0,
        "the day it was answered for is lost"
    );
}

#[test]
fn a_machine_that_followed_its_confirmed_key_to_a_new_one_says_so() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let paths = tisty_core::Paths::new(data.clone(), room.path().join("config"));
    let who = tisty_core::DeviceId("win1".into());
    let was = tisty_core::signing::shown(&tisty_core::signing::SigningKey::from_bytes(&[3; 32]));
    let now = tisty_core::signing::shown(&tisty_core::signing::SigningKey::from_bytes(&[4; 32]));
    let told = [wrote("mac0", 0), wrote("win1", 60)];
    let keys = [(who.clone(), now.clone())].into();
    let listed = || {
        machines(
            &told,
            "mac0",
            &Known {
                gone: &Default::default(),
                assistants: &Default::default(),
                keys: &keys,
                named: &Default::default(),
                hosts: &Default::default(),
            },
            &paths,
            None,
        )
        .into_iter()
        .find(|one| one.id == "win1")
        .unwrap()
    };

    assert!(tisty_core::vouched::confirm(&data, &who, &was));
    assert!(
        !listed().rotated,
        "a key compared by the person was followed from nothing"
    );

    assert!(tisty_core::vouched::rotated(&data, &who, &now, &was));
    let one = listed();
    assert!(one.rotated);
    assert_eq!(one.confirmed.as_deref(), Some(now.as_str()));
}

#[test]
fn a_machine_that_published_nothing_shows_no_key_rather_than_an_empty_one() {
    let told = [wrote("mac0", 0)];

    let all = listed(&told, "mac0", &Default::default(), &Default::default());

    assert_eq!(all[0].signs, None);
    assert_eq!(all[0].confirmed, None);
}

/// The log keeps the first key a machine published and never another, so for this machine the
/// claim can be stale while the key on disk is the one it really signs with. Reading the claim
/// here is how a row says "confirmed" in green while every other machine turns it away.
#[test]
fn this_machine_shows_the_key_it_really_signs_with_not_the_one_the_log_froze() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    std::fs::create_dir_all(paths.data()).unwrap();
    let who = tisty_core::DeviceId("mac0".into());
    let ours = tisty_core::signing::shown(&tisty_core::signing::mine(&paths, &who).unwrap());
    let stale = tisty_core::signing::shown(
        &tisty_core::signing::mine(&paths, &tisty_core::DeviceId("win1".into())).unwrap(),
    );
    let told = [wrote("mac0", 0)];

    let all = machines(
        &told,
        "mac0",
        &Known {
            gone: &Default::default(),
            assistants: &Default::default(),
            keys: &[(who.clone(), stale.clone())].into(),
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &paths,
        None,
    );

    assert_eq!(
        all[0].signs.as_deref(),
        Some(ours.as_str()),
        "the row showed the key the log froze instead of the one on disk"
    );
    assert_ne!(all[0].signs.as_deref(), Some(stale.as_str()));
}

#[test]
fn a_machine_waiting_in_the_folder_is_listed_with_the_key_it_says_it_signs_with() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let paths = tisty_core::Paths::new(data.clone(), room.path().join("config"));
    let folder = tempfile::tempdir().unwrap();
    let who = tisty_core::DeviceId("dev_x".into());
    let said = tisty_core::signing::shown(&tisty_core::signing::mine(&paths, &who).unwrap());
    let mut store =
        tisty_core::Store::open(folder.path().join(tisty_carrier::STORE), who.clone()).unwrap();
    store
        .append(tisty_core::Op::DeviceKey {
            d: who.clone(),
            p: said.clone(),
        })
        .unwrap();
    drop(store);
    tisty_carrier::turned::keep(
        &data,
        &[(
            "dev_x".to_string(),
            tisty_carrier::turned::Away::Unconfirmed,
        )]
        .into(),
    );
    let told = [wrote("mac0", 0)];

    let all = machines(
        &told,
        "mac0",
        &Known {
            gone: &Default::default(),
            assistants: &Default::default(),
            keys: &Default::default(),
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &paths,
        Some(folder.path()),
    );

    let one = all
        .iter()
        .find(|one| one.id == "dev_x")
        .expect("a machine waiting to be answered for is nowhere to be confirmed");
    assert_eq!(one.signs.as_deref(), Some(said.as_str()));
    assert_eq!(one.turned_away.as_deref(), Some("unconfirmed"));
    assert_eq!(one.when, 0, "it has never written here");
}

#[test]
fn a_machine_the_person_removed_is_not_offered_back_because_it_kept_writing() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let paths = tisty_core::Paths::new(data.clone(), room.path().join("config"));
    let gone: std::collections::BTreeSet<tisty_core::DeviceId> =
        [tisty_core::DeviceId("dev_x".into())].into();
    tisty_carrier::turned::keep(
        &data,
        &[(
            "dev_x".to_string(),
            tisty_carrier::turned::Away::Unconfirmed,
        )]
        .into(),
    );
    let told = [wrote("mac0", 0)];

    let all = machines(
        &told,
        "mac0",
        &Known {
            gone: &gone,
            assistants: &Default::default(),
            keys: &Default::default(),
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &paths,
        None,
    );

    assert!(
        all.iter().all(|one| one.id != "dev_x"),
        "a machine the person dropped was offered back as one waiting to be let in"
    );
}

fn waiting_in_folder(
    name: &str,
) -> (
    tempfile::TempDir,
    tempfile::TempDir,
    tisty_core::Paths,
    String,
) {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let paths = tisty_core::Paths::new(data.clone(), room.path().join("config"));
    let folder = tempfile::tempdir().unwrap();
    let who = tisty_core::DeviceId(name.into());
    let said = tisty_core::signing::shown(&tisty_core::signing::mine(&paths, &who).unwrap());
    let mut store =
        tisty_core::Store::open(folder.path().join(tisty_carrier::STORE), who.clone()).unwrap();
    store
        .append(tisty_core::Op::DeviceKey {
            d: who.clone(),
            p: said.clone(),
        })
        .unwrap();
    drop(store);
    tisty_carrier::turned::keep(
        &data,
        &[(name.to_string(), tisty_carrier::turned::Away::Unconfirmed)].into(),
    );
    (room, folder, paths, said)
}

#[test]
fn a_machine_that_wrote_here_before_it_signed_can_still_be_confirmed() {
    let (_room, folder, paths, said) = waiting_in_folder("dev_x");
    let told = [wrote("mac0", 0), wrote("dev_x", 5)];

    let all = machines(
        &told,
        "mac0",
        &Known {
            gone: &Default::default(),
            assistants: &Default::default(),
            keys: &Default::default(),
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &paths,
        Some(folder.path()),
    );

    let one = all.iter().find(|one| one.id == "dev_x").unwrap();
    assert_eq!(
        one.signs.as_deref(),
        Some(said.as_str()),
        "its key waits with the rest of its history, so only the folder can show it"
    );
    assert_eq!(one.turned_away.as_deref(), Some("unconfirmed"));
}

#[test]
fn an_agent_waiting_to_be_answered_for_is_offered_like_any_machine() {
    let (_room, folder, paths, said) = waiting_in_folder("dev_agent");
    let assistants: std::collections::BTreeSet<tisty_core::DeviceId> =
        [tisty_core::DeviceId("dev_agent".into())].into();
    let told = [wrote("mac0", 0), wrote("dev_agent", 5)];

    let all = machines(
        &told,
        "mac0",
        &Known {
            gone: &Default::default(),
            assistants: &assistants,
            keys: &Default::default(),
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &paths,
        Some(folder.path()),
    );

    let one = all
        .iter()
        .find(|one| one.id == "dev_agent")
        .expect("an agent nobody can confirm keeps everything it wrote out for good");
    assert_eq!(one.signs.as_deref(), Some(said.as_str()));
}

#[test]
fn an_agent_nothing_waits_on_stays_out_of_the_machines() {
    let assistants: std::collections::BTreeSet<tisty_core::DeviceId> =
        [tisty_core::DeviceId("dev_agent".into())].into();

    let all = listed(
        &[wrote("mac0", 0), wrote("dev_agent", 5)],
        "mac0",
        &Default::default(),
        &assistants,
    );

    assert!(all.iter().all(|one| one.id != "dev_agent"));
}

#[test]
fn a_waiting_machine_is_shown_by_the_name_it_gave_itself_and_its_code() {
    let (_room, folder, paths, said) = waiting_in_folder("dev_x");
    let who = tisty_core::DeviceId("dev_x".into());
    let mut store =
        tisty_core::Store::open(folder.path().join(tisty_carrier::STORE), who.clone()).unwrap();
    store
        .append(tisty_core::Op::DeviceNamed {
            d: who,
            name: "MacBook Pro de Rodrigo".into(),
            os: Some("macOS".into()),
        })
        .unwrap();
    drop(store);

    let all = machines(
        &[wrote("mac0", 0)],
        "mac0",
        &Known {
            gone: &Default::default(),
            assistants: &Default::default(),
            keys: &Default::default(),
            named: &Default::default(),
            hosts: &Default::default(),
        },
        &paths,
        Some(folder.path()),
    );

    let one = all.iter().find(|one| one.id == "dev_x").unwrap();
    assert_eq!(one.name.as_deref(), Some("MacBook Pro de Rodrigo"));
    assert_eq!(one.os.as_deref(), Some("macOS"));
    assert_eq!(one.code, tisty_core::signing::spoken(&said));
    assert!(
        one.since > 0,
        "when it started writing helps tell which computer it is"
    );
}

#[test]
fn a_waiting_assistant_names_the_computer_it_runs_on() {
    let (_room, folder, paths, _said) = waiting_in_folder("dev_agent");
    let who = tisty_core::DeviceId("dev_agent".into());
    let host = tisty_core::DeviceId("dev_host".into());
    let mut store =
        tisty_core::Store::open(folder.path().join(tisty_carrier::STORE), who.clone()).unwrap();
    store
        .append(tisty_core::Op::DeviceHost {
            d: who,
            of: host.clone(),
            p: None,
        })
        .unwrap();
    drop(store);
    let named = [(
        host,
        tisty_core::Named {
            name: "ESCRITORIO-MARIO".into(),
            os: Some("Windows".into()),
        },
    )]
    .into();

    let all = machines(
        &[wrote("mac0", 0)],
        "mac0",
        &Known {
            gone: &Default::default(),
            assistants: &Default::default(),
            keys: &Default::default(),
            named: &named,
            hosts: &Default::default(),
        },
        &paths,
        Some(folder.path()),
    );

    let one = all.iter().find(|one| one.id == "dev_agent").unwrap();
    assert_eq!(one.host.as_deref(), Some("ESCRITORIO-MARIO"));
}

#[test]
fn a_copy_opened_from_the_disk_image_says_so_whatever_else_it_looks_like() {
    use crate::update::Route;
    assert_eq!(installed(Route::Store, false), "store");
    assert_eq!(installed(Route::Brew, false), "brew");
    assert_eq!(installed(Route::Download, false), "download");
    assert_eq!(installed(Route::Download, true), "disk");
}

#[test]
fn a_phone_let_in_by_qr_is_listed_with_its_os_and_removed_like_any_machine() {
    let kept = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(kept.path().join("data"), kept.path().join("config"));
    let mut session = crate::Session::at(paths.clone()).unwrap();
    let phone = tisty_core::DeviceId("dev_phone".into());
    session
        .commit(tisty_core::Op::DeviceJoin {
            d: phone.clone(),
            k: Some(tisty_core::DeviceKind::Machine),
            p: None,
        })
        .unwrap();
    let named = [(
        phone.clone(),
        tisty_core::Named {
            name: "Pixel 8".into(),
            os: Some("Android".into()),
        },
    )]
    .into();
    let told = [wrote("mac0", 0), wrote("dev_phone", 5)];
    fn known<'a>(
        session: &'a crate::Session,
        named: &'a std::collections::BTreeMap<tisty_core::DeviceId, tisty_core::Named>,
    ) -> Known<'a> {
        Known {
            gone: &session.state.dropped,
            assistants: &session.state.assistants,
            keys: &session.state.keys,
            named,
            hosts: &session.state.hosts,
        }
    }

    let all = machines(&told, "mac0", &known(&session, &named), &paths, None);
    let one = all.iter().find(|one| one.id == "dev_phone").unwrap();
    assert_eq!(one.name.as_deref(), Some("Pixel 8"));
    assert_eq!(one.os.as_deref(), Some("Android"));

    let ops = crate::identity::removing(&session, phone, None);
    session.commit_all(ops).unwrap();
    session.reproject().unwrap();

    let all = machines(&told, "mac0", &known(&session, &named), &paths, None);
    assert!(all.iter().all(|one| one.id != "dev_phone"));
}
