use std::io::Write;
use std::net::TcpListener;

use super::*;

fn ana() -> CloudAt {
    CloudAt {
        provider: GOOGLE.into(),
        account: "0123".into(),
        email: "ana@example.com".into(),
    }
}

#[test]
fn a_build_without_google_s_ids_offers_no_cloud_and_says_so() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::new(home.path().join("data"), home.path().join("config"));
    let reaching = Reaching::of(&paths);
    let chosen = tisty_core::config::Sync::cloud(ana());

    let keeping = tisty_carrier::chosen_with(Some(&chosen), Some(&reaching));

    assert_eq!(keeping.chosen, tisty_carrier::Chosen::Cloud);
    assert_eq!(keeping.carrier.is_some(), offers(GOOGLE));
    assert_eq!(offers(GOOGLE), tisty_google::client().is_some());
}

#[test]
fn a_provider_this_build_does_not_know_is_never_built() {
    let home = tempfile::tempdir().unwrap();
    let at = CloudAt {
        provider: "dropbox".into(),
        ..ana()
    };

    assert!(cloud_of(home.path(), &at, None).is_err());
}

#[test]
fn google_s_token_stays_where_1_30_kept_it_and_another_provider_is_named_first() {
    let other = CloudAt {
        provider: "onedrive".into(),
        ..ana()
    };

    assert_eq!(scope_of(&ana()), "0123");
    assert_eq!(scope_of(&other), "onedrive-0123");
    assert_eq!(offers(GOOGLE), tisty_google::client().is_some());
    assert_eq!(offers(ONEDRIVE), tisty_onedrive::client().is_some());
    assert!(!offers("dropbox"));
    assert_eq!(offered(), !clouds().is_empty());
}

#[test]
fn each_account_keeps_its_own_home() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::new(home.path().join("data"), home.path().join("config"));
    let reaching = Reaching::of(&paths);
    let other = CloudAt {
        account: "9999".into(),
        ..ana()
    };

    assert_ne!(reaching.home_of(&ana()), reaching.home_of(&other));
}

fn served(answer: &'static [u8]) -> String {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let at = format!(
        "http://127.0.0.1:{}/cloud.json",
        listener.local_addr().unwrap().port()
    );
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut asked = [0u8; 2048];
            let _ = std::io::Read::read(&mut stream, &mut asked);
            let _ = stream.write_all(answer);
        }
    });
    at
}

#[test]
fn a_word_is_never_followed_elsewhere_nor_read_past_what_it_can_weigh() {
    let moved = served(
        b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:9/other\r\nContent-Length: 0\r\n\r\n",
    );
    assert_eq!(brought(&moved), None);

    let big: &'static [u8] = Box::leak(
        [
            b"HTTP/1.1 200 OK\r\nContent-Length: 40000\r\n\r\n".to_vec(),
            vec![b'x'; 40_000],
        ]
        .concat()
        .into_boxed_slice(),
    );
    let at = served(big);
    let held = brought(&at).unwrap();
    assert_eq!(held.len(), policy::READ_AT_MOST + 1);
}

fn serving(bytes: usize) -> String {
    let answer: &'static [u8] = Box::leak(
        [
            format!("HTTP/1.1 200 OK\r\nContent-Length: {bytes}\r\n\r\n").into_bytes(),
            vec![b'x'; bytes],
        ]
        .concat()
        .into_boxed_slice(),
    );
    served(answer)
}

#[test]
fn folio_s_terms_come_whole_past_what_the_cloud_s_word_can_weigh() {
    let held = brought_from_folio(&serving(17_000)).unwrap();

    assert_eq!(held.len(), 17_000);
}

#[test]
fn a_file_from_folio_past_its_measure_is_not_taken_cut() {
    let over = usize::try_from(FOLIO_FILE_AT_MOST).unwrap() + 1;

    assert_eq!(brought_from_folio(&serving(over)), None);
}

#[test]
fn a_build_without_the_maintainer_s_key_never_asks() {
    let home = tempfile::tempdir().unwrap();
    if policy_key().is_some() {
        return;
    }

    heed(home.path(), GOOGLE, &[]);

    assert!(!home.path().join(POLICY_ASKED).exists());
}

#[test]
fn what_kept_a_cloud_from_being_built_is_said_and_nothing_was_kept() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::new(home.path().join("data"), home.path().join("config"));
    let reaching = Reaching::of(&paths);
    let elsewhere = CloudAt {
        provider: "dropbox".into(),
        ..ana()
    };

    assert!(reaching.cloud(&elsewhere).is_none());
    assert!(
        reaching
            .why_not()
            .is_some_and(|why| why.contains("dropbox"))
    );
    assert!(reaching.taken().is_none());
    assert!(reaching.cloud(&elsewhere).is_none());
}

#[test]
fn a_cloud_built_apart_leaves_the_one_kept_for_the_chosen_account_alone() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let reaching = Reaching::of(&paths);
    let other = CloudAt {
        provider: "elsewhere".into(),
        account: "9999".into(),
        email: "otra@example.com".into(),
    };

    assert!(reaching.apart(&other).is_none());
    assert!(reaching.built.lock().unwrap().is_none());
}

#[test]
fn a_webdav_server_is_always_offered_and_its_password_kept_under_a_short_name() {
    let dav = CloudAt {
        provider: WEBDAV.into(),
        account: "https://mario@cloud.example.com/remote.php/dav/files/mario/Tisty/".into(),
        email: "mario@cloud.example.com".into(),
    };
    let scope = scope_of(&dav);

    assert!(offers(WEBDAV));
    assert!(clouds().contains(&WEBDAV));
    assert!(scope.starts_with("webdav-"));
    assert!(
        scope
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || one == '-')
    );
    assert_ne!(
        scope,
        scope_of(&CloudAt {
            account: "https://rodrigo@cloud.example.com/remote.php/dav/files/rodrigo/Tisty/".into(),
            ..dav.clone()
        })
    );
}

#[test]
fn a_webdav_cloud_is_built_from_its_account_and_one_that_is_no_address_is_not() {
    let home = tempfile::tempdir().unwrap();
    let dav = CloudAt {
        provider: WEBDAV.into(),
        account: "https://mario@cloud.example.com/dav/Tisty/".into(),
        email: "mario@cloud.example.com".into(),
    };
    let broken = CloudAt {
        account: "not an address".into(),
        ..dav.clone()
    };

    assert!(cloud_of(home.path(), &dav, None).is_ok());
    let keyed = Keyed {
        locked: Locked {
            at: dav.clone(),
            cloud: "store_one".into(),
            named: tisty_share_proto::cloud::CloudKey::of(
                &tisty_share_proto::seed::Seed::from_bytes(&[7; 32]),
            )
            .named_for("store_one"),
        },
        key: tisty_share_proto::cloud::CloudKey::of(&tisty_share_proto::seed::Seed::from_bytes(
            &[7; 32],
        )),
    };
    assert!(cloud_of(home.path(), &dav, Some(&keyed)).is_ok());
    assert!(cloud_of(home.path(), &broken, None).is_err());
}

#[test]
fn a_new_address_on_the_account_keeps_the_key_its_sealed_cloud_was_built_with() {
    let kept = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(kept.path().join("data"), kept.path().join("config"));
    let reaching = Reaching::of(&paths);
    let dav = CloudAt {
        provider: WEBDAV.into(),
        account: "https://mario@cloud.example.com/dav/Tisty/".into(),
        email: "mario@cloud.example.com".into(),
    };
    reaching.seal_with(Some(Keyed {
        locked: Locked {
            at: dav.clone(),
            cloud: "store_one".into(),
            named: tisty_share_proto::cloud::CloudKey::of(
                &tisty_share_proto::seed::Seed::from_bytes(&[7; 32]),
            )
            .named_for("store_one"),
        },
        key: tisty_share_proto::cloud::CloudKey::of(&tisty_share_proto::seed::Seed::from_bytes(
            &[7; 32],
        )),
    }));
    let moved = CloudAt {
        email: "otro@cloud.example.com".into(),
        ..dav
    };

    assert!(reaching.cloud(&moved).is_some());

    let built = reaching.built.lock().unwrap();
    assert!(
        built.as_ref().unwrap().sealed.is_some(),
        "built plain over a sealed cloud"
    );
}
