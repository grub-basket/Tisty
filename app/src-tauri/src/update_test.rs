use super::*;

const FEED: &str = r#"{"schema":1,"latest":"0.3.0","latestPrerelease":"0.4.0-rc1"}"#;

#[test]
fn a_copy_under_rosetta_asks_for_the_native_build_and_no_other_copy_chooses() {
    assert_eq!(platform(true), Some("darwin-aarch64"));
    assert_eq!(
        platform(false),
        None,
        "the plugin's own architecture stands"
    );
}

#[test]
fn a_stable_copy_is_never_pointed_at_a_candidate() {
    let found = newer("0.2.0", FEED, Kept::plain(Route::Download), None).expect("0.3.0 is newer");

    assert_eq!(found.version, "0.3.0");
}

/// The one a candidate is waiting for: the release it was a candidate of. Nothing else takes
/// it off the track it is on, and a comparison that read the two as the same version would
/// strand it there on the very day it was meant to be replaced.
#[test]
fn a_candidate_is_replaced_by_the_release_it_was_a_candidate_of() {
    let feed = r#"{"schema":1,"latest":"1.5.0"}"#;
    let kept = Kept::plain(Route::Download);

    assert_eq!(
        newer("1.5.0-rc1", feed, kept, None).unwrap().version,
        "1.5.0"
    );
    assert_eq!(
        newer("1.5.0-rc9", feed, kept, Some(false)).unwrap().version,
        "1.5.0",
        "and it arrives whether or not the candidates were asked to stop"
    );
    assert!(
        newer("1.5.0", feed, kept, None).is_none(),
        "and the release itself is not offered to itself"
    );
}

/// The answer can be written down while somebody is turning the candidates off, and what was
/// true when the question went out is not what decides whether it may be shown.
#[test]
fn a_candidate_written_down_before_the_answer_changed_is_not_offered_after_it() {
    let kept = Kept::plain(Route::Download);

    assert_eq!(
        remembered("1.12.0", Some("1.13.0-rc1"), kept, Some(true))
            .unwrap()
            .version,
        "1.13.0-rc1"
    );
    assert!(
        remembered("1.12.0", Some("1.13.0-rc1"), kept, Some(false)).is_none(),
        "a copy that asked to leave the candidates is not handed one it was promised earlier"
    );
    assert_eq!(
        remembered("1.12.0", Some("1.13.0"), kept, Some(false))
            .unwrap()
            .version,
        "1.13.0",
        "and a stable one it was promised still arrives"
    );
}

#[test]
fn nobody_having_said_is_not_somebody_having_said_no() {
    assert!(
        tracking("0.4.0-rc1", None),
        "a candidate installed by hand goes on being offered candidates"
    );
    assert!(!tracking("0.3.0", None), "and a stable copy is left alone");

    assert!(
        tracking("0.3.0", Some(true)),
        "asking for them is the way in"
    );
    assert!(
        !tracking("0.4.0-rc1", Some(false)),
        "and saying no is the way back out, which the next stable release completes"
    );
    assert!(
        !tracking("tomorrow", None),
        "an unreadable version is stable"
    );
}

#[test]
fn a_copy_that_asked_to_leave_the_candidates_is_offered_the_stable_one() {
    let feed = r#"{"schema":1,"latest":"0.3.0","latestPrerelease":"0.4.0-rc2"}"#;
    let kept = Kept::plain(Route::Download);

    assert_eq!(
        newer("0.4.0-rc1", feed, kept, None).unwrap().version,
        "0.4.0-rc2",
        "still on the track it was installed on"
    );
    assert_eq!(
        newer("0.2.0", feed, kept, Some(false)).unwrap().version,
        "0.3.0",
        "and off it, only the stable one is offered"
    );
    assert!(
        newer("0.4.0-rc1", feed, kept, Some(false)).is_none(),
        "a candidate that asked to leave waits for a stable release that passes it"
    );
}

#[test]
fn a_stable_copy_takes_the_candidates_track_only_by_asking_for_it() {
    let found = newer("0.3.0", FEED, Kept::plain(Route::Download), Some(true))
        .expect("asked for the candidates");

    assert_eq!(found.version, "0.4.0-rc1");
    assert!(
        newer("0.3.0", FEED, Kept::plain(Route::Download), None).is_none(),
        "and without asking, the same manifest says nothing"
    );
}

#[test]
fn a_manifest_cannot_walk_a_stable_copy_onto_the_candidates_track() {
    let feed = r#"{"latest":"9.9.9-rc1"}"#;

    assert!(newer("0.3.0", feed, Kept::plain(Route::Download), None).is_none());
}

#[test]
fn a_candidate_is_offered_the_newest_of_either() {
    assert_eq!(
        newer("0.3.0-rc1", FEED, Kept::plain(Route::Download), None)
            .unwrap()
            .version,
        "0.4.0-rc1"
    );
}

#[test]
fn a_candidate_takes_the_stable_one_when_it_is_ahead() {
    let feed = r#"{"latest":"0.5.0","latestPrerelease":"0.4.0-rc1"}"#;

    assert_eq!(
        newer("0.4.0-rc1", feed, Kept::plain(Route::Download), None)
            .unwrap()
            .version,
        "0.5.0"
    );
}

#[test]
fn the_same_version_is_not_an_update() {
    assert!(newer("0.3.0", FEED, Kept::plain(Route::Download), None).is_none());
    assert!(newer("0.4.0-rc1", FEED, Kept::plain(Route::Download), None).is_none());
}

#[test]
fn a_manifest_that_makes_no_sense_says_nothing() {
    assert!(newer("0.1.0", "not json", Kept::plain(Route::Download), None).is_none());
    assert!(
        newer(
            "0.1.0",
            r#"{"latest":"tomorrow"}"#,
            Kept::plain(Route::Download),
            None
        )
        .is_none()
    );
}

#[test]
fn a_manifest_without_a_candidate_still_reads() {
    let feed = r#"{"latest":"0.3.0"}"#;

    assert_eq!(
        newer("0.2.0-rc1", feed, Kept::plain(Route::Download), None)
            .unwrap()
            .version,
        "0.3.0"
    );
}

#[test]
fn a_project_with_no_stable_release_yet_still_works() {
    let feed = r#"{"schema":1,"latest":"0.0.0","latestPrerelease":"0.2.0-rc6"}"#;

    assert_eq!(
        newer("0.2.0-rc5", feed, Kept::plain(Route::Download), None)
            .unwrap()
            .version,
        "0.2.0-rc6"
    );
    assert!(newer("0.1.0", feed, Kept::plain(Route::Download), None).is_none());
}

#[test]
fn only_a_copy_that_owns_its_own_folder_replaces_itself() {
    assert!(self_installs(Route::Download));
    assert!(self_installs(Route::Brew));
    assert!(!self_installs(Route::Store), "the store keeps its own");
}

const INSTALLER: &str = "https://github.com/rgdevment/Tisty/releases/download/v1.59.0/tisty-installer-1.59.0-windows-x86_64.exe";
const HANDED_ON: &str = "https://release-assets.githubusercontent.com/github-production-release-asset/1472668717/cb07d1a2-d1fe-4ea6-8f75-66e7d325c31f?sp=r&sv=2018-11-09&sr=b&spr=https";

fn handed(to: &str) -> bool {
    hop(&to.parse().unwrap())
}

#[test]
fn an_installer_of_our_release_is_taken() {
    assert!(ours(INSTALLER), "the real installer address");
    assert!(
        ours("https://github.com/RGDEVMENT/tisty/releases/download/v1/x.exe"),
        "owner and repo compare without case"
    );
    assert!(
        ours("https://github.com:443/rgdevment/Tisty/releases/download/v1/x.exe"),
        "the default port is dropped by the parser"
    );
}

#[test]
fn an_installer_of_another_owner_or_repo_is_refused() {
    for url in [
        "https://github.com/evil/Tisty/releases/download/v1/x.exe",
        "https://github.com/rgdevment/Tisty-fork/releases/download/v1/x.exe",
        "https://github.com/rgdevment/Tist/releases/download/v1/x.exe",
        "https://github.com/rgdevment/TistyX/releases/download/v1/x.exe",
    ] {
        assert!(!ours(url), "{url}");
    }
}

#[test]
fn an_installer_from_another_path_is_refused() {
    for url in [
        "https://github.com/rgdevment/Tisty/archive/refs/tags/v1.zip",
        "https://github.com/rgdevment/Tisty/releases/tag/v1",
        "https://github.com/rgdevment/Tisty/releases/download/v1",
        "https://github.com/rgdevment/Tisty/releases/download/v1/",
        "https://github.com/rgdevment/Tisty/releases/download/v1/a/x.exe",
        "https://github.com/rgdevment/Tisty/releases/download//x.exe",
        "https://github.com/rgdevment/Tisty/releases/download/v1/x.exe/",
        "https://github.com/rgdevment/Tisty/releases/latest/download/x.exe",
        "https://github.com/",
    ] {
        assert!(!ours(url), "{url}");
    }
}

#[test]
fn an_installer_cannot_climb_out_of_our_release_with_dots() {
    for url in [
        "https://github.com/rgdevment/Tisty/releases/download/../../../evil/repo/releases/download/v1/x.exe",
        "https://github.com/rgdevment/Tisty/releases/download/%2e%2e/%2e%2e/%2e%2e/evil/repo/releases/download/v1/x.exe",
        "https://github.com/rgdevment/Tisty/releases/download/v1/../../../../evil/Tisty/releases/download/v1/x.exe",
        "https://github.com/rgdevment/Tisty/releases/download/%2E%2E/x.exe",
    ] {
        assert!(!ours(url), "{url}");
    }
}

#[test]
fn an_installer_over_plain_http_or_with_a_port_or_userinfo_is_refused() {
    assert!(
        !ours("http://github.com/rgdevment/Tisty/releases/download/v1/x.exe"),
        "plain http"
    );
    assert!(
        !ours("https://github.com:8443/rgdevment/Tisty/releases/download/v1/x.exe"),
        "an explicit port"
    );
    assert!(
        !ours("https://evil@github.com/rgdevment/Tisty/releases/download/v1/x.exe"),
        "a user name"
    );
    assert!(
        !ours("https://github.com@evil.example/rgdevment/Tisty/releases/download/v1/x.exe"),
        "the real host hidden in userinfo"
    );
    assert!(
        !ours("https://:secret@github.com/rgdevment/Tisty/releases/download/v1/x.exe"),
        "a password"
    );
}

#[test]
fn an_installer_with_a_query_or_a_fragment_is_refused() {
    assert!(!ours(&format!("{INSTALLER}?x=1")), "a query");
    assert!(!ours(&format!("{INSTALLER}?")), "an empty query");
    assert!(!ours(&format!("{INSTALLER}#x")), "a fragment");
}

#[test]
fn an_installer_from_a_lookalike_or_another_host_is_refused() {
    for url in [
        "https://github.com.example.invalid/rgdevment/Tisty/releases/download/v1/x.exe",
        "https://raw.githubusercontent.com/rgdevment/Tisty/releases/download/v1/x.exe",
        "https://objects.githubusercontent.com/rgdevment/Tisty/releases/download/v1/x.exe",
        "https://release-assets.githubusercontent.com/rgdevment/Tisty/releases/download/v1/x.exe",
        "https://www.github.com/rgdevment/Tisty/releases/download/v1/x.exe",
        "https://notgithub.com/rgdevment/Tisty/releases/download/v1/x.exe",
        "file:///C:/x.exe",
        "nonsense",
        "",
    ] {
        assert!(!ours(url), "{url}");
    }
}

#[test]
fn a_redirect_is_followed_only_to_where_release_assets_are_served() {
    assert!(handed(HANDED_ON), "the address GitHub hands installers to");
    assert!(handed("https://release-assets.githubusercontent.com/x"));
}

#[test]
fn a_redirect_to_any_other_place_is_refused() {
    for url in [
        "https://evil.example/x",
        "https://objects.githubusercontent.com/x",
        "https://github.com/rgdevment/Tisty/releases/download/v1/x.exe",
        "http://release-assets.githubusercontent.com/x",
        "https://release-assets.githubusercontent.com:8443/x",
        "https://evil@release-assets.githubusercontent.com/x",
        "https://release-assets.githubusercontent.com.evil.example/x",
        "https://evil.release-assets.githubusercontent.com/x",
        "https://release-assets.githubusercontent.com@evil.example/x",
    ] {
        assert!(!handed(url), "{url}");
    }
}

#[test]
fn the_real_installer_chain_passes_both_checks() {
    assert!(ours(INSTALLER) && handed(HANDED_ON));
}

#[test]
fn a_candidate_asks_the_candidates_feed_and_a_stable_one_the_stable_feed() {
    assert_eq!(feeds_for("0.3.0"), vec![LATEST]);
    assert_eq!(
        feeds_for("tomorrow"),
        vec![LATEST],
        "unreadable means stable"
    );
}

/// The release that retires a candidate deletes its channel. A copy still holding that offer
/// asks for a file that is no longer served, and a refusal from the network is not something
/// anybody can act on.
#[test]
fn a_candidate_that_was_retired_is_told_it_is_gone_rather_than_met_with_a_refusal() {
    assert_eq!(feeds_for("0.4.0-rc1"), vec![CANDIDATE, LATEST]);
}

#[test]
fn the_feed_follows_what_is_offered_rather_than_what_is_running() {
    let feed = r#"{"latest":"0.5.0","latestPrerelease":"0.4.0-rc1"}"#;
    let found =
        newer("0.4.0-rc1", feed, Kept::plain(Route::Download), None).expect("0.5.0 is newer");

    assert_eq!(
        feeds_for(&found.version),
        vec![LATEST],
        "a candidate sent to a stable release must be pointed at the stable feed"
    );
}

#[test]
fn what_was_found_is_still_offered_after_the_window_closed() {
    let kept = Kept::plain(Route::Download);

    assert_eq!(
        remembered("0.2.0", Some("0.3.0"), kept, None)
            .unwrap()
            .version,
        "0.3.0"
    );
    assert!(remembered("0.3.0", Some("0.3.0"), kept, None).is_none());
    assert!(
        remembered("0.4.0", Some("0.3.0"), kept, None).is_none(),
        "a copy updated by hand is not owed the old offer"
    );
    assert!(remembered("0.2.0", None, kept, None).is_none());
    assert!(remembered("0.2.0", Some("tomorrow"), kept, None).is_none());
}

/// A release the Store is still certifying is out for everyone else; told of it, a copy the
/// Store keeps has a button that does nothing. Only the Store speaks for what it sells.
#[test]
fn the_manifest_says_nothing_to_a_copy_the_store_keeps() {
    assert!(
        remembered(
            "1.13.0",
            Some("1.13.3"),
            Kept::plain(Route::Store),
            Some(false)
        )
        .is_none()
    );
    let feed = r#"{"schema":1,"latest":"1.13.3"}"#;
    assert!(newer("1.13.0", feed, Kept::plain(Route::Store), Some(false)).is_none());
}

#[test]
fn an_offer_the_store_itself_made_is_one_this_copy_can_take() {
    let offer = from_the_shop(Some("0.3.0"));

    assert_eq!(offer.version, "0.3.0");
    assert_eq!(offer.route, Route::Store);
    assert!(offer.installs);
    assert_eq!(offer.coming, None);
    assert!(
        !self_installs(Route::Store),
        "and the manifest still cannot offer one on the store's behalf"
    );
}

#[test]
fn an_offer_with_no_number_can_still_be_taken() {
    let offer = from_the_shop(None);

    assert_eq!(offer.version, "");
    assert!(
        offer.installs,
        "the Store said it has one, and that is enough"
    );
    assert_eq!(offer.coming, None);
}

fn catalog_naming(packages: &[&str]) -> String {
    let named: Vec<_> = packages
        .iter()
        .map(|full| serde_json::json!({"PackageFullName": full, "PackageFormat": "Msix"}))
        .collect();
    serde_json::json!({"Product": {"DisplaySkuAvailabilities": [
        {"Sku": {"SkuId": "0010", "Properties": {"Packages": named}}},
        {"Sku": {"SkuId": "0011", "Properties": {"Packages": null}}},
    ]}})
    .to_string()
}

#[test]
fn the_catalog_names_the_newest_of_ours_it_lists() {
    let said = catalog_naming(&[
        "rgdevment.Tisty_1.40.1.0_x64__kdjgfdc2rb3gc",
        "rgdevment.Tisty_1.41.1.0_x64__kdjgfdc2rb3gc",
    ]);

    assert_eq!(listed("1.40.1", "x64", &said), Ahead::Is("1.41.1".into()));
    assert_eq!(listed("1.41.1", "x64", &said), Ahead::Nothing);
    assert_eq!(listed("1.42.0", "x64", &said), Ahead::Nothing);
}

#[test]
fn a_package_that_is_not_ours_is_not_counted_as_the_catalog_answering() {
    for full in [
        "Another.App_9.0.0.0_x64__kdjgfdc2rb3gc",
        "rgdevment.Tisty_9.0.0.0_x64__someoneelse",
        "rgdevment.Tisty_9.0_x64__kdjgfdc2rb3gc",
        "rgdevment.Tisty",
    ] {
        assert_eq!(
            listed("1.40.1", "x64", &catalog_naming(&[full])),
            Ahead::Unheard,
            "{full}"
        );
    }
}

#[test]
fn a_package_built_for_another_machine_is_not_one_this_copy_can_be_given() {
    let said = catalog_naming(&[
        "rgdevment.Tisty_1.41.1.0_x64__kdjgfdc2rb3gc",
        "rgdevment.Tisty_9.0.0.0_arm64__kdjgfdc2rb3gc",
    ]);
    assert_eq!(listed("1.40.1", "x64", &said), Ahead::Is("1.41.1".into()));
    assert_eq!(listed("1.40.1", "arm64", &said), Ahead::Is("9.0.0".into()));

    let bundled = catalog_naming(&["rgdevment.Tisty_1.41.1.0_neutral_~_kdjgfdc2rb3gc"]);
    assert_eq!(
        listed("1.40.1", "x64", &bundled),
        Ahead::Is("1.41.1".into())
    );

    let elsewhere = catalog_naming(&["rgdevment.Tisty_9.0.0.0_arm64__kdjgfdc2rb3gc"]);
    assert_eq!(listed("1.40.1", "x64", &elsewhere), Ahead::Unheard);
}

#[test]
fn a_catalog_that_stopped_reading_as_it_did_says_nothing_rather_than_nothing_newer() {
    for said in [
        "",
        "not json",
        "{}",
        r#"{"Product":null}"#,
        r#"{"Product":{"DisplaySkuAvailabilities":[]}}"#,
    ] {
        assert_eq!(listed("1.40.1", "x64", said), Ahead::Unheard, "{said}");
    }
    assert_eq!(
        listed(
            "tomorrow",
            "x64",
            &catalog_naming(&["rgdevment.Tisty_1.41.1.0_x64__kdjgfdc2rb3gc"])
        ),
        Ahead::Unheard
    );
}

#[test]
fn a_catalog_that_answered_is_not_second_guessed_by_the_feed() {
    let no_feed = || panic!("the catalog answered, so nothing should go to GitHub");

    assert_eq!(
        ahead("1.40.1", None, Ahead::Is("1.41.1".into()), no_feed),
        Ahead::Is("1.41.1".into())
    );
    assert_eq!(
        ahead("1.40.1", None, Ahead::Nothing, no_feed),
        Ahead::Nothing
    );
}

#[test]
fn the_feed_stands_in_for_a_catalog_nobody_could_read() {
    let feed = |said: &str| Heard::Said(format!(r#"{{"schema":1,"latest":"{said}"}}"#));

    assert_eq!(
        ahead("1.40.1", None, Ahead::Unheard, || feed("1.41.1")),
        Ahead::Is("1.41.1".into())
    );
    assert_eq!(
        ahead("1.41.1", None, Ahead::Unheard, || feed("1.41.1")),
        Ahead::Nothing
    );
    assert_eq!(
        ahead("1.40.1", None, Ahead::Unheard, || Heard::Unsigned),
        Ahead::Unheard
    );
    assert_eq!(
        ahead("1.40.1", None, Ahead::Unheard, || Heard::Nothing),
        Ahead::Unheard
    );
}

/// The offer and the refusal read the same thing, or the button is shown to somebody it will
/// then be taken from, with a message saying somebody else looks after this copy — when the
/// truth is that nobody does.
#[test]
fn a_copy_that_cannot_replace_itself_is_not_offered_a_button() {
    let feed = r#"{"latest":"0.3.0"}"#;
    let offer = newer("0.2.0", feed, Kept::plain(Route::Download), None).unwrap();

    assert_eq!(
        offer.installs,
        !from_a_mount(),
        "what the offer promises is what the install will allow"
    );
}

#[test]
fn candidates_are_only_asked_for_where_one_could_arrive() {
    assert!(self_installs(Route::Download));
    assert!(self_installs(Route::Brew));
    assert!(
        !self_installs(Route::Store),
        "the store is sent finished versions only"
    );
}

#[test]
fn an_offer_says_whether_this_copy_can_take_it() {
    let feed = r#"{"latest":"0.3.0"}"#;

    assert!(
        newer("0.2.0", feed, Kept::plain(Route::Download), None)
            .unwrap()
            .installs
    );
    assert!(
        newer("0.2.0", feed, Kept::plain(Route::Store), None).is_none(),
        "the manifest makes no offer on the Store's behalf"
    );
}

fn nowhere(_: &std::path::Path) -> bool {
    false
}

fn at(said: &str) -> Option<&std::path::Path> {
    Some(std::path::Path::new(said))
}

fn only(named: &'static str) -> impl Fn(&std::path::Path) -> bool {
    move |what| what == std::path::Path::new(named)
}

const APP: &str = "/Applications/Tisty.app/Contents/MacOS/tisty";

const MSIX: &str =
    r"C:\Program Files\WindowsApps\rgdevment.Tisty_0.2.0.0_x64__8wekyb3d8bbwe\tisty.exe";

#[test]
fn a_copy_under_windowsapps_is_kept_by_the_store() {
    assert_eq!(chosen(at(MSIX), nowhere), Kept::plain(Route::Store));
}

#[test]
fn the_separator_is_read_the_same_on_every_system() {
    assert_eq!(
        chosen(at(&MSIX.replace('\\', "/")), nowhere),
        Kept::plain(Route::Store)
    );
}

#[test]
fn a_folder_is_named_windowsapps_or_it_is_not() {
    let alike = r"C:\Program Files\WindowsAppsBackup\Tisty\tisty.exe";

    assert_eq!(chosen(at(alike), nowhere), Kept::plain(Route::Download));
    assert_eq!(
        chosen(at(&MSIX.to_lowercase()), nowhere),
        Kept::plain(Route::Store),
        "Windows does not distinguish the case of a folder"
    );
}

#[test]
fn a_cask_is_kept_by_brew() {
    assert_eq!(
        chosen(at(APP), only("/opt/homebrew/Caskroom/tisty")),
        Kept::plain(Route::Brew)
    );
}

#[test]
fn a_candidate_cask_is_kept_by_brew_too() {
    assert_eq!(
        chosen(at(APP), only("/opt/homebrew/Caskroom/tisty-beta")),
        Kept::plain(Route::Brew)
    );
}

#[test]
fn the_older_homebrew_root_answers_too() {
    assert_eq!(
        chosen(at(APP), only("/usr/local/Caskroom/tisty")),
        Kept::plain(Route::Brew)
    );
}

#[test]
fn the_window_is_the_window_even_beside_its_own_command_line() {
    assert_eq!(chosen(at(APP), |_| true), Kept::plain(Route::Brew));
}

#[test]
fn what_is_running_wins_over_what_is_merely_installed() {
    assert_eq!(chosen(at(MSIX), |_| true), Kept::plain(Route::Store));
}

#[test]
fn everything_else_gets_the_page() {
    assert_eq!(
        chosen(at(r"C:\Program Files\Tisty\tisty.exe"), nowhere),
        Kept::plain(Route::Download)
    );
    assert_eq!(chosen(at(APP), nowhere), Kept::plain(Route::Download));
    assert_eq!(chosen(None, nowhere), Kept::plain(Route::Download));
}

#[test]
fn nothing_is_owed_before_the_interval_is_up() {
    let now: jiff::Timestamp = "2026-08-12T12:00:00Z".parse().unwrap();
    let recent: jiff::Timestamp = "2026-08-12T09:00:00Z".parse().unwrap();
    let old: jiff::Timestamp = "2026-08-10T09:00:00Z".parse().unwrap();

    let ahead: jiff::Timestamp = "2026-09-01T09:00:00Z".parse().unwrap();

    assert!(due(None, now), "a copy that never looked should look");
    assert!(
        due(Some(ahead), now),
        "a clock put back is not a look owed later"
    );
    assert!(!due(Some(recent), now));
    assert!(due(Some(old), now));
}

#[test]
fn an_update_counts_only_when_its_signature_names_the_version_offered() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();

    assert_eq!(
        config["plugins"]["updater"]["requireSignedVersion"],
        serde_json::Value::Bool(true),
        "without it, the unsigned feed could pass an older signed installer off as a newer one"
    );
}

const FEED_KEY: &str = include_str!("../../../crates/tisty-carrier/src/cloud/signed/key.pub");
const SIGNED: &str = include_str!("../../../crates/tisty-carrier/src/cloud/signed/lowered.json");
const SIGNATURE: &str =
    include_str!("../../../crates/tisty-carrier/src/cloud/signed/lowered.json.minisig");

#[test]
fn a_feed_is_believed_only_with_the_feed_s_own_signature() {
    let (said, signature) = (SIGNED.as_bytes(), SIGNATURE.as_bytes());
    assert!(super::trusted(said, signature, &[FEED_KEY], "lowered.json"));
    let altered = SIGNED.replace("1000", "9000");
    assert!(!super::trusted(
        altered.as_bytes(),
        signature,
        &[FEED_KEY],
        "lowered.json"
    ));
    assert!(!super::trusted(
        said,
        b"not a signature",
        &[FEED_KEY],
        "lowered.json"
    ));
    assert!(!super::trusted(
        said,
        &[0xff, 0xfe],
        &[FEED_KEY],
        "lowered.json"
    ));
}

#[test]
fn a_remembered_version_is_later_only_when_it_truly_is() {
    assert!(super::later("1.30.0", "1.31.0"));
    assert!(!super::later("1.31.0", "1.31.0"));
    assert!(!super::later("1.31.0", "1.30.5"));
    assert!(!super::later("1.31.0", "not a version"));
}

#[test]
fn an_update_installs_only_from_the_very_channel_the_feed_s_key_signed() {
    let read: serde_json::Value = serde_json::from_str(SIGNED).unwrap();
    let (said, signature) = (SIGNED.as_bytes(), SIGNATURE.as_bytes());
    assert!(
        !super::trusted(said, signature, &[FEED_KEY], "latest.json"),
        "a file signed under one name stood in for another"
    );
    assert_eq!(super::named(super::LATEST), "latest.json");
    assert!(super::same_channel(SIGNED.as_bytes(), &read));

    let mut other = read.clone();
    other["serial"] = serde_json::json!(9);
    assert!(!super::same_channel(SIGNED.as_bytes(), &other));
    assert!(!super::same_channel(b"not json", &read));
}

const OTHER_FEED_KEY: &str =
    include_str!("../../../crates/tisty-carrier/src/folio_signed/hosts/key.pub");
const CONFIG_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDMyRTMzOTg4NDlDMkFBQzIKUldUQ3FzSkppRG5qTWtvSW9sUWxORldEditlbEp1WkwrQ0NtYkRWYjRUcUVOZ0M1bkFjeVFjWU4K";
const CONFIG_ID: [u8; 8] = [0xC2, 0xAA, 0xC2, 0x49, 0x88, 0x39, 0xE3, 0x32];

fn minisign_file(first_line: &str, id: [u8; 8]) -> String {
    use base64::Engine;
    let mut body = b"Ed".to_vec();
    body.extend_from_slice(&id);
    body.extend_from_slice(&[7u8; 64]);
    let line = base64::engine::general_purpose::STANDARD.encode(body);
    base64::engine::general_purpose::STANDARD.encode(format!(
        "{first_line}
{line}
trusted comment: x
AAAA
"
    ))
}

#[test]
fn a_feed_signed_by_the_spare_is_believed_when_the_spare_is_listed_second() {
    let (said, signature) = (SIGNED.as_bytes(), SIGNATURE.as_bytes());

    assert!(super::trusted(
        said,
        signature,
        &[OTHER_FEED_KEY.trim(), FEED_KEY],
        "lowered.json"
    ));
    assert!(!super::trusted(
        said,
        signature,
        &[OTHER_FEED_KEY.trim()],
        "lowered.json"
    ));
}

#[test]
fn the_key_id_of_the_updater_key_in_the_config_is_the_one_its_comment_names() {
    assert_eq!(super::key_id_of(CONFIG_PUBKEY), Some(CONFIG_ID));
}

#[test]
fn a_package_signed_with_the_spare_s_id_is_checked_against_the_spare_and_any_other_is_not() {
    let spare = minisign_file("untrusted comment: spare", CONFIG_ID);
    let by_spare = minisign_file("untrusted comment: signature", CONFIG_ID);
    let by_main = minisign_file("untrusted comment: signature", [1; 8]);

    assert_eq!(
        super::updater_key_among(&by_spare, &spare),
        Some(spare.as_str())
    );
    assert_eq!(super::updater_key_among(&by_main, &spare), None);
    assert_eq!(
        super::updater_key_among(&minisign_file("x", CONFIG_ID), CONFIG_PUBKEY),
        Some(CONFIG_PUBKEY),
        "the real key of tauri.conf.json names the id the test builds"
    );
}

#[test]
fn a_signature_or_key_that_is_not_minisign_has_no_spare_to_name() {
    use base64::Engine;
    let spare = minisign_file("untrusted comment: spare", CONFIG_ID);
    let short = base64::engine::general_purpose::STANDARD.encode(
        "a
RWQ=
",
    );
    let not_base64_line = base64::engine::general_purpose::STANDARD.encode(
        "a
!!!
",
    );

    for bad in ["", "not base64 !!", "garbage", &short, &not_base64_line] {
        assert_eq!(super::updater_key_among(bad, &spare), None, "{bad}");
        assert_eq!(super::updater_key_among(&spare, bad), None, "{bad}");
    }
    assert_eq!(super::updater_key(&spare), None);
}

#[test]
fn what_was_kept_is_still_offered_when_the_feed_found_it_and_it_is_newer() {
    assert!(still_offered("0.3.0", "0.2.0", Some("0.3.0")));
}

#[test]
fn what_was_kept_is_not_offered_when_the_feed_found_another_version_or_none() {
    assert!(!still_offered("0.3.0", "0.2.0", Some("0.4.0")));
    assert!(!still_offered("0.3.0", "0.2.0", None));
}

#[test]
fn what_was_kept_is_not_offered_once_this_copy_is_that_version_or_newer() {
    assert!(!still_offered("0.3.0", "0.3.0", Some("0.3.0")));
    assert!(!still_offered("0.3.0", "0.4.0", Some("0.3.0")));
}

#[test]
fn what_was_kept_is_not_offered_when_either_version_is_not_semver() {
    assert!(!still_offered("soon", "0.2.0", Some("soon")));
    assert!(!still_offered("0.3.0", "dev", Some("0.3.0")));
}

#[test]
fn a_candidate_newer_than_the_stable_copy_is_still_offered() {
    assert!(still_offered("0.3.0-rc.1", "0.2.0", Some("0.3.0-rc.1")));
}

#[test]
fn a_candidate_of_the_version_already_running_is_not_offered() {
    assert!(!still_offered("0.3.0-rc.1", "0.3.0", Some("0.3.0-rc.1")));
}

#[test]
fn an_automatic_update_that_did_not_finish_is_the_offered_one_still_ahead_of_this_copy() {
    assert_eq!(
        alone_failed("1.0.0", Some("1.1.0"), Some("1.1.0")),
        Some("1.1.0".to_string())
    );
}

#[test]
fn nothing_failed_when_the_offer_is_another_version_or_none() {
    assert_eq!(alone_failed("1.0.0", Some("1.1.0"), Some("1.2.0")), None);
    assert_eq!(alone_failed("1.0.0", Some("1.1.0"), None), None);
}

#[test]
fn nothing_failed_when_no_automatic_update_was_tried() {
    assert_eq!(alone_failed("1.0.0", None, Some("1.1.0")), None);
    assert_eq!(alone_failed("1.0.0", None, None), None);
}

#[test]
fn nothing_failed_when_the_tried_version_is_already_here_or_behind() {
    assert_eq!(alone_failed("1.1.0", Some("1.1.0"), Some("1.1.0")), None);
    assert_eq!(alone_failed("1.2.0", Some("1.1.0"), Some("1.1.0")), None);
}
