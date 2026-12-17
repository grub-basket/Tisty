use tisty_core::Config;
use tisty_core::config::{CloudAt, GOOGLE, WEBDAV};

use super::*;

fn webdav_at() -> CloudAt {
    let dav = tisty_webdav::DavAt::under("https://dav.example.org/files/", "ana").unwrap();
    CloudAt {
        provider: WEBDAV.into(),
        account: dav.account(),
        email: String::new(),
    }
}

fn google_at() -> CloudAt {
    CloudAt {
        provider: GOOGLE.into(),
        account: "ana@example.org".into(),
        email: "ana@example.org".into(),
    }
}

fn paths_in(room: &std::path::Path) -> Paths {
    Paths::new(room.join("data"), room.join("config"))
}

#[test]
fn a_webdav_token_is_named_the_way_the_desktop_window_names_it() {
    let at = webdav_at();
    let desktop = format!(
        "{WEBDAV}-{}",
        tisty_core::attach::printed(at.account.as_bytes())
    );
    assert_eq!(scope_of(&at), desktop);
}

#[test]
fn a_webdav_token_name_holds_no_address_to_name_a_file() {
    let scope = scope_of(&webdav_at());
    assert!(scope.starts_with("webdav-"));
    assert!(!scope.contains('/') && !scope.contains(':') && !scope.contains('@'));
}

#[test]
fn a_provider_the_phone_does_not_know_is_refused_by_name() {
    let room = tempfile::tempdir().unwrap();
    let paths = paths_in(room.path());
    let config = Config::load_or_init(&paths).unwrap();
    let held = Arc::new(crate::holding::Unsaved::holding("secret"));
    let dropbox = CloudAt {
        provider: "dropbox".into(),
        ..google_at()
    };
    let hitch = door(&paths, &config, &dropbox, "cloud-1", held)
        .err()
        .unwrap();
    assert!(hitch.contains("dropbox"), "{hitch}");
}

#[test]
fn a_door_for_google_in_a_build_google_does_not_know_says_so() {
    let room = tempfile::tempdir().unwrap();
    let paths = paths_in(room.path());
    let config = Config::load_or_init(&paths).unwrap();
    let held = Arc::new(crate::holding::Unsaved::holding("ana@example.org"));
    let hitch = door(&paths, &config, &google_at(), "cloud-1", held)
        .err()
        .unwrap();
    assert!(hitch.contains("Google Drive"), "{hitch}");
}

#[test]
fn a_webdav_remote_is_not_built_without_a_place_to_keep_its_password() {
    let room = tempfile::tempdir().unwrap();
    let hitch = plain(&paths_in(room.path()), &webdav_at()).err().unwrap();
    assert!(hitch.contains("only on a phone"), "{hitch}");
}

#[test]
fn the_shelf_and_the_account_home_stay_under_the_given_paths() {
    let room = tempfile::tempdir().unwrap();
    let paths = paths_in(room.path());
    assert!(shelf(&paths).starts_with(room.path().join("config")));
    assert!(home_of(&paths, &webdav_at()).starts_with(room.path()));
}

#[test]
fn a_webdav_door_is_built_over_the_password_it_is_handed_without_a_keystore() {
    let room = tempfile::tempdir().unwrap();
    let paths = paths_in(room.path());
    let config = Config::load_or_init(&paths).unwrap();
    let held = Arc::new(crate::holding::Unsaved::holding("secret"));

    let door = door(&paths, &config, &webdav_at(), "cloud-1", held).unwrap();

    assert_eq!(door.cloud, "cloud-1");
    assert_eq!(door.device, config.device_id);
    assert_eq!(door.home, home_of(&paths, &webdav_at()));
}
