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
    assert!(ours(INSTALLER, "1.59.0"), "the real installer address");
    assert!(
        ours(
            "https://github.com/RGDEVMENT/tisty/releases/download/v1/x.exe",
            "1"
        ),
        "owner and repo are not compared"
    );
    assert!(
        ours(
            "https://github.com:443/rgdevment/Tisty/releases/download/v1/x.exe",
            "1"
        ),
        "the default port is dropped by the parser"
    );
}

#[test]
fn an_installer_of_another_owner_or_repo_is_taken_so_a_rename_strands_nobody() {
    for url in [
        "https://github.com/renamed/Tisty/releases/download/v1/x.exe",
        "https://github.com/rgdevment/Tisty-next/releases/download/v1/x.exe",
    ] {
        assert!(ours(url, "1"), "{url}");
    }
}

#[test]
fn an_installer_of_another_tag_than_the_version_offered_is_refused() {
    for url in [
        "https://github.com/rgdevment/Tisty/releases/download/v2/x.exe",
        "https://github.com/rgdevment/Tisty/releases/download/1/x.exe",
        "https://github.com/rgdevment/Tisty/releases/download/v1.0/x.exe",
        "https://github.com/rgdevment/Tisty/releases/download/V1/x.exe",
    ] {
        assert!(!ours(url, "1"), "{url}");
    }
    assert!(!ours(INSTALLER, "1.59.1"));
    assert!(!ours(INSTALLER, "1"));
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
        assert!(!ours(url, "1"), "{url}");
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
        assert!(!ours(url, "1"), "{url}");
    }
}

#[test]
fn an_installer_over_plain_http_or_with_a_port_or_userinfo_is_refused() {
    assert!(
        !ours(
            "http://github.com/rgdevment/Tisty/releases/download/v1/x.exe",
            "1"
        ),
        "plain http"
    );
    assert!(
        !ours(
            "https://github.com:8443/rgdevment/Tisty/releases/download/v1/x.exe",
            "1"
        ),
        "an explicit port"
    );
    assert!(
        !ours(
            "https://evil@github.com/rgdevment/Tisty/releases/download/v1/x.exe",
            "1"
        ),
        "a user name"
    );
    assert!(
        !ours(
            "https://github.com@evil.example/rgdevment/Tisty/releases/download/v1/x.exe",
            "1"
        ),
        "the real host hidden in userinfo"
    );
    assert!(
        !ours(
            "https://:secret@github.com/rgdevment/Tisty/releases/download/v1/x.exe",
            "1"
        ),
        "a password"
    );
}

#[test]
fn an_installer_with_a_query_or_a_fragment_is_refused() {
    assert!(!ours(&format!("{INSTALLER}?x=1"), "1.59.0"), "a query");
    assert!(!ours(&format!("{INSTALLER}?"), "1.59.0"), "an empty query");
    assert!(!ours(&format!("{INSTALLER}#x"), "1.59.0"), "a fragment");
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
        assert!(!ours(url, "1"), "{url}");
    }
}

#[test]
fn a_redirect_is_followed_only_to_where_release_assets_are_served() {
    assert!(handed(HANDED_ON), "the address GitHub hands installers to");
    assert!(handed("https://release-assets.githubusercontent.com/x"));
}

#[test]
fn objects_githubusercontent_is_accepted_only_as_a_hop_and_never_as_an_installer_address() {
    assert!(handed("https://objects.githubusercontent.com/x"));
    assert!(!handed("http://objects.githubusercontent.com/x"));
    assert!(!handed("https://objects.githubusercontent.com:8443/x"));
    assert!(!handed("https://evil.objects.githubusercontent.com/x"));
    assert!(!ours(
        "https://objects.githubusercontent.com/rgdevment/Tisty/releases/download/v1/x.exe",
        "1"
    ));
}

#[test]
fn a_redirect_to_any_other_place_is_refused() {
    for url in [
        "https://evil.example/x",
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
    assert!(ours(INSTALLER, "1.59.0") && handed(HANDED_ON));
}

#[test]
fn a_candidate_asks_the_candidates_feed_and_a_stable_one_the_stable_feed() {
    assert_eq!(feeds_for("0.3.0"), vec!["latest.json"]);
    assert_eq!(
        feeds_for("tomorrow"),
        vec!["latest.json"],
        "unreadable means stable"
    );
}

/// The release that retires a candidate deletes its channel. A copy still holding that offer
/// asks for a file that is no longer served, and a refusal from the network is not something
/// anybody can act on.
#[test]
fn a_candidate_that_was_retired_is_told_it_is_gone_rather_than_met_with_a_refusal() {
    assert_eq!(
        feeds_for("0.4.0-rc1"),
        vec!["candidate.json", "latest.json"]
    );
}

#[test]
fn the_feed_follows_what_is_offered_rather_than_what_is_running() {
    let feed = r#"{"latest":"0.5.0","latestPrerelease":"0.4.0-rc1"}"#;
    let found =
        newer("0.4.0-rc1", feed, Kept::plain(Route::Download), None).expect("0.5.0 is newer");

    assert_eq!(
        feeds_for(&found.version),
        vec!["latest.json"],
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
    let feed = |said: &str| {
        Heard::Said(Accepted {
            said: format!(r#"{{"schema":1,"latest":"{said}"}}"#),
            published: None,
            feeds: None,
        })
    };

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
fn a_file_signed_under_one_name_does_not_stand_in_for_another() {
    let (said, signature) = (SIGNED.as_bytes(), SIGNATURE.as_bytes());
    assert!(
        !super::trusted(said, signature, &[FEED_KEY], "latest.json"),
        "a file signed under one name stood in for another"
    );
    assert_eq!(
        super::named("https://x.example/update/latest.json?at=5"),
        "latest.json"
    );
}

#[test]
fn a_channel_offers_only_the_version_that_was_wanted() {
    assert!(offers(br#"{"version":"1.59.0"}"#, "1.59.0"));
    assert!(!offers(br#"{"version":"1.59.1"}"#, "1.59.0"));
    assert!(!offers(br#"{"version":59}"#, "59"));
    assert!(!offers(br#"{"notes":"1.59.0"}"#, "1.59.0"));
    assert!(!offers(b"not json", "1.59.0"));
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

fn say(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn stamp(text: &str) -> jiff::Timestamp {
    text.parse().unwrap()
}

#[test]
fn a_base_is_normalized_to_end_with_a_slash() {
    assert_eq!(
        base("https://a.example/update").as_deref(),
        Some("https://a.example/update/")
    );
    assert_eq!(
        base("  https://a.example/update/  ").as_deref(),
        Some("https://a.example/update/")
    );
    assert_eq!(
        base("https://a.example").as_deref(),
        Some("https://a.example/")
    );
    assert_eq!(
        base("https://a.example:443/x").as_deref(),
        Some("https://a.example/x/"),
        "the default port is dropped by the parser"
    );
}

#[test]
fn a_base_that_is_not_plain_https_or_is_too_long_is_refused() {
    let long = format!("https://a.example/{}", "x".repeat(256));
    let just = format!(
        "https://a.example/{}",
        "x".repeat(256 - "https://a.example/".len())
    );
    for (said, why) in [
        ("http://a.example/update/", "plain http"),
        ("https://a.example:8443/update/", "an explicit port"),
        ("https://who@a.example/update/", "a user name"),
        ("https://who:secret@a.example/update/", "a password"),
        ("https://a.example/update/?x=1", "a query"),
        ("https://a.example/update/?", "an empty query"),
        ("https://a.example/update/#x", "a fragment"),
        ("ftp://a.example/update/", "another scheme"),
        ("file:///C:/update/", "a file"),
        ("nonsense", "no address"),
        ("https://", "no host"),
        ("", "nothing"),
        ("   ", "only blanks"),
        (long.as_str(), "too long"),
    ] {
        assert_eq!(base(said), None, "{why}");
    }
    assert!(base(&just).is_some(), "the longest one that still fits");
}

#[test]
fn what_a_manifest_announces_keeps_only_valid_bases_once_and_at_most_four() {
    let feeds = say(
        "https://a.example/u http://bad.example/u https://a.example/u/ https://b.example/u \
         https://c.example:99/u https://d.example/u https://e.example/u https://f.example/u",
    );

    assert_eq!(
        announced(&feeds),
        say("https://a.example/u/ https://b.example/u/ https://d.example/u/ https://e.example/u/")
    );
    assert!(announced(&[]).is_empty());
}

#[test]
fn the_sources_go_own_first_then_ours_then_what_was_announced_without_repeats() {
    let standing = Standing {
        own: Some("https://own.example/update".into()),
        announced: say(
            "https://rgment.dev/update/tisty https://a.example/u/ https://own.example/update/",
        ),
        newest: None,
    };

    assert_eq!(
        standing.sources(),
        say("https://own.example/update/ https://www.tisty.app/update/ \
             https://rgment.dev/update/tisty/ https://raw.githubusercontent.com/rgdevment/Tisty/manifest/ \
             https://a.example/u/")
    );
}

#[test]
fn a_copy_with_nothing_of_its_own_asks_only_ours() {
    assert_eq!(
        Standing::default().sources(),
        OURS.map(str::to_owned).to_vec()
    );
}

#[test]
fn an_own_source_that_is_not_valid_is_skipped_rather_than_trusted() {
    let standing = Standing {
        own: Some("http://own.example/update/".into()),
        announced: say("http://a.example/"),
        newest: None,
    };

    assert_eq!(standing.sources(), OURS.map(str::to_owned).to_vec());
}

#[test]
fn the_policy_asks_the_raw_address_first_and_once() {
    let standing = Standing {
        own: Some("https://own.example/p/".into()),
        announced: say("https://a.example/u/"),
        newest: None,
    };
    let policy = standing.policy_sources();

    assert_eq!(policy[0], RAW);
    assert_eq!(policy.iter().filter(|one| *one == RAW).count(), 1);
    assert_eq!(
        policy,
        say(
            "https://raw.githubusercontent.com/rgdevment/Tisty/manifest/ https://own.example/p/ \
             https://www.tisty.app/update/ https://rgment.dev/update/tisty/ https://a.example/u/"
        )
    );
    assert_eq!(Standing::default().policy_sources()[0], RAW);
}

#[test]
fn a_manifest_older_than_the_newest_one_believed_is_refused_and_an_equal_one_is_not() {
    let floor = Some(stamp("2026-06-01T00:00:00Z"));
    let at = |when: &str| {
        believed(
            format!(r#"{{"latest":"1.5.0","published":"{when}"}}"#).as_bytes(),
            floor,
        )
    };

    assert!(at("2026-05-31T23:59:59Z").is_none(), "older");
    assert!(at("2026-06-01T00:00:00Z").is_some(), "equal");
    assert!(at("2026-06-02T00:00:00Z").is_some(), "newer");
}

#[test]
fn a_manifest_without_a_date_is_read_as_older_only_once_a_floor_exists() {
    let said = br#"{"latest":"1.5.0"}"#;

    let before = believed(said, None).expect("with no floor it is believed");
    assert_eq!(before.published, None);
    assert!(believed(said, Some(stamp("2026-06-01T00:00:00Z"))).is_none());
}

#[test]
fn a_dated_manifest_is_believed_with_or_without_a_floor() {
    let said = br#"{"latest":"1.5.0","published":"2026-06-01T00:00:00Z"}"#;

    assert_eq!(
        believed(said, None).unwrap().published,
        Some(stamp("2026-06-01T00:00:00Z"))
    );
    assert!(believed(said, Some(stamp("2026-01-01T00:00:00Z"))).is_some());
}

#[test]
fn a_manifest_that_is_not_one_is_never_believed() {
    assert!(believed(b"not json", None).is_none());
    assert!(believed(&[0xff, 0xfe, 0x00], None).is_none());
    assert!(believed(br#"{"schema":1}"#, None).is_none());
    assert!(believed(br#"{"latest":"1.5.0","published":"yesterday"}"#, None).is_none());
}

#[test]
fn the_feeds_a_manifest_announces_are_normalized_when_it_is_believed() {
    let said = br#"{"latest":"1.5.0","feeds":["https://a.example/u","http://bad.example/","https://a.example/u/"]}"#;

    assert_eq!(
        believed(said, None).unwrap().feeds,
        Some(say("https://a.example/u/"))
    );
    assert_eq!(
        believed(br#"{"latest":"1.5.0"}"#, None).unwrap().feeds,
        None
    );
    assert_eq!(
        believed(br#"{"latest":"1.5.0","feeds":[]}"#, None)
            .unwrap()
            .feeds,
        Some(vec![]),
        "an empty list is a list that says there are none"
    );
}

#[test]
fn the_manifest_installed_copies_read_still_reads_with_the_dates_and_feeds_added() {
    let old = r#"{"schema":1,"latest":"1.59.0"}"#;
    let new = r#"{"schema":1,"latest":"1.59.0","latestPrerelease":"1.60.0-rc1","published":"2026-12-01T00:00:00Z","feeds":["https://a.example/u/"]}"#;
    let kept = Kept::plain(Route::Download);

    assert_eq!(newer("1.58.0", old, kept, None).unwrap().version, "1.59.0");
    assert_eq!(newer("1.58.0", new, kept, None).unwrap().version, "1.59.0");
    assert_eq!(
        newer("1.58.0", new, kept, Some(true)).unwrap().version,
        "1.60.0-rc1"
    );
    assert_eq!(published("1.58.0", new, None).as_deref(), Some("1.59.0"));
    let accepted = believed(new.as_bytes(), None).unwrap();
    assert_eq!(accepted.said, new);
    assert_eq!(accepted.published, Some(stamp("2026-12-01T00:00:00Z")));
}

const SIGNED_KEY: &str = include_str!("update_signed/key.pub");
const PQ_KEY: &str = include_str!("update_signed/pq_key.pub");

fn ed_trust() -> Trust<'static> {
    Trust {
        pq: vec![],
        ed: vec![SIGNED_KEY],
    }
}

fn pq_trust() -> Trust<'static> {
    Trust {
        pq: vec![PQ_KEY],
        ed: vec![],
    }
}

fn both_trust() -> Trust<'static> {
    Trust {
        pq: vec![PQ_KEY],
        ed: vec![SIGNED_KEY],
    }
}

fn fixture(name: &str) -> Vec<u8> {
    match name {
        "manifest_old.json" => &include_bytes!("update_signed/manifest_old.json")[..],
        "manifest_old.json.sig" => &include_bytes!("update_signed/manifest_old.json.sig")[..],
        "manifest_mid.json" => &include_bytes!("update_signed/manifest_mid.json")[..],
        "manifest_mid.json.sig" => &include_bytes!("update_signed/manifest_mid.json.sig")[..],
        "manifest_new.json" => &include_bytes!("update_signed/manifest_new.json")[..],
        "manifest_new.json.sig" => &include_bytes!("update_signed/manifest_new.json.sig")[..],
        "manifest_undated.json" => &include_bytes!("update_signed/manifest_undated.json")[..],
        "manifest_undated.json.sig" => {
            &include_bytes!("update_signed/manifest_undated.json.sig")[..]
        }
        "misnamed.json" => &include_bytes!("update_signed/misnamed.json")[..],
        "misnamed.json.sig" => &include_bytes!("update_signed/misnamed.json.sig")[..],
        "latest_stable.json" => &include_bytes!("update_signed/latest_stable.json")[..],
        "latest_stable.json.sig" => &include_bytes!("update_signed/latest_stable.json.sig")[..],
        "latest_candidate.json" => &include_bytes!("update_signed/latest_candidate.json")[..],
        "latest_candidate.json.sig" => {
            &include_bytes!("update_signed/latest_candidate.json.sig")[..]
        }
        "candidate_candidate.json" => &include_bytes!("update_signed/candidate_candidate.json")[..],
        "candidate_candidate.json.sig" => {
            &include_bytes!("update_signed/candidate_candidate.json.sig")[..]
        }
        "pq_manifest_new.json.minisig2" => {
            &include_bytes!("update_signed/manifest_new.json.minisig2")[..]
        }
        "pq_manifest_old.json.minisig2" => {
            &include_bytes!("update_signed/manifest_old.json.minisig2")[..]
        }
        "pq_manifest_misnamed.json.minisig2" => {
            &include_bytes!("update_signed/manifest_new.json.minisig2.misnamed")[..]
        }
        "pq_manifest_otherkey.json.minisig2" => {
            &include_bytes!("update_signed/manifest_new.json.minisig2.otherkey")[..]
        }
        "pq_latest_stable.json.minisig2" => {
            &include_bytes!("update_signed/latest_stable.json.minisig2")[..]
        }
        other => panic!("no fixture named {other}"),
    }
    .to_vec()
}

const A: &str = "https://a.example/";
const B: &str = "https://b.example/";

#[derive(Default)]
struct Net {
    files: std::collections::HashMap<String, Vec<u8>>,
    asked: std::cell::RefCell<Vec<String>>,
}

impl Net {
    fn signed(mut self, url: &str, file: &str) -> Self {
        self.files.insert(url.to_owned(), fixture(file));
        self.files
            .insert(format!("{url}.sig"), fixture(&format!("{file}.sig")));
        self
    }

    fn signed_by(mut self, url: &str, file: &str, signature_of: &str) -> Self {
        self.files.insert(url.to_owned(), fixture(file));
        self.files.insert(
            format!("{url}.sig"),
            fixture(&format!("{signature_of}.sig")),
        );
        self
    }

    fn pq_signed(mut self, url: &str, file: &str, signature: &str) -> Self {
        self.files.insert(url.to_owned(), fixture(file));
        self.files
            .insert(format!("{url}.minisig2"), fixture(signature));
        self
    }

    fn bare(mut self, url: &str, file: &str) -> Self {
        self.files.insert(url.to_owned(), fixture(file));
        self
    }

    fn get(&self, url: &str) -> Option<Vec<u8>> {
        self.asked.borrow_mut().push(url.to_owned());
        self.files
            .get(url.split('?').next().unwrap_or(url))
            .cloned()
    }
}

fn manifests(net: &Net, sources: &[&str], newest: Option<&str>, every: bool) -> Heard {
    let sources: Vec<String> = sources.iter().map(|one| (*one).to_owned()).collect();
    walk_manifest(
        &|url| net.get(url),
        &sources,
        &ed_trust(),
        newest.map(stamp),
        every,
    )
}

fn manifests_with(net: &Net, sources: &[&str], trust: &Trust) -> Heard {
    let sources: Vec<String> = sources.iter().map(|one| (*one).to_owned()).collect();
    walk_manifest(&|url| net.get(url), &sources, trust, None, false)
}

fn heard(one: Heard) -> (&'static str, Option<Accepted>) {
    match one {
        Heard::Nothing => ("nothing", None),
        Heard::Unsigned => ("unsigned", None),
        Heard::Said(one) => ("said", Some(one)),
    }
}

const MANIFEST_AT_A: &str = "https://a.example/release-manifest.json";
const MANIFEST_AT_B: &str = "https://b.example/release-manifest.json";

#[test]
fn a_source_that_answers_nothing_falls_through_to_the_next() {
    let net = Net::default().signed(MANIFEST_AT_B, "manifest_new.json");

    let (kind, one) = heard(manifests(&net, &[A, B], None, false));

    assert_eq!(kind, "said");
    assert_eq!(one.unwrap().said.as_bytes(), fixture("manifest_new.json"));
}

#[test]
fn a_walk_that_reached_nothing_says_nothing() {
    let net = Net::default();

    assert_eq!(heard(manifests(&net, &[A, B], None, false)).0, "nothing");
    assert_eq!(heard(manifests(&net, &[], None, true)).0, "nothing");
}

#[test]
fn a_file_with_the_wrong_signature_falls_through_to_the_next_source() {
    let net = Net::default()
        .signed_by(MANIFEST_AT_A, "manifest_new.json", "manifest_undated.json")
        .signed(MANIFEST_AT_B, "manifest_mid.json");

    let (kind, one) = heard(manifests(&net, &[A, B], None, false));

    assert_eq!(kind, "said");
    assert_eq!(one.unwrap().published, Some(stamp("2026-06-01T00:00:00Z")));
}

#[test]
fn a_file_signed_under_another_name_is_not_believed_and_is_heard_as_unsigned() {
    let net = Net::default().signed(MANIFEST_AT_A, "misnamed.json");

    assert_eq!(heard(manifests(&net, &[A], None, false)).0, "unsigned");
}

#[test]
fn a_file_signed_by_another_key_is_heard_as_unsigned() {
    let net = Net::default().signed(MANIFEST_AT_A, "manifest_new.json");
    let other = include_str!("../../../crates/tisty-carrier/src/cloud/signed/key.pub").trim();
    let sources = vec![A.to_owned()];

    let one = walk_manifest(
        &|url| net.get(url),
        &sources,
        &Trust {
            pq: vec![],
            ed: vec![other],
        },
        None,
        false,
    );

    assert_eq!(heard(one).0, "unsigned");
}

#[test]
fn a_file_whose_signature_never_comes_is_heard_as_nothing() {
    let mut net = Net::default().signed(MANIFEST_AT_A, "manifest_new.json");
    net.files.remove(&format!("{MANIFEST_AT_A}.sig"));

    assert_eq!(heard(manifests(&net, &[A], None, false)).0, "nothing");
}

#[test]
fn an_older_dated_manifest_falls_through_to_a_newer_one() {
    let net = Net::default()
        .signed(MANIFEST_AT_A, "manifest_old.json")
        .signed(MANIFEST_AT_B, "manifest_new.json");

    let (kind, one) = heard(manifests(
        &net,
        &[A, B],
        Some("2026-06-01T00:00:00Z"),
        false,
    ));

    assert_eq!(kind, "said");
    assert_eq!(one.unwrap().published, Some(stamp("2026-12-01T00:00:00Z")));
}

#[test]
fn nothing_but_older_manifests_is_not_believed() {
    let net = Net::default().signed(MANIFEST_AT_A, "manifest_old.json");

    assert_eq!(
        heard(manifests(&net, &[A], Some("2026-06-01T00:00:00Z"), true)).0,
        "unsigned"
    );
}

#[test]
fn an_undated_manifest_is_refused_once_a_floor_exists_and_taken_without_one() {
    let net = Net::default().signed(MANIFEST_AT_A, "manifest_undated.json");

    assert_eq!(
        heard(manifests(&net, &[A], Some("2026-01-01T00:00:00Z"), false)).0,
        "unsigned"
    );
    assert_eq!(heard(manifests(&net, &[A], None, false)).0, "said");
}

#[test]
fn a_walk_that_wants_one_answer_takes_the_first_believed() {
    let net = Net::default()
        .signed(MANIFEST_AT_A, "manifest_mid.json")
        .signed(MANIFEST_AT_B, "manifest_new.json");

    let (_, one) = heard(manifests(&net, &[A, B], None, false));

    assert_eq!(one.unwrap().published, Some(stamp("2026-06-01T00:00:00Z")));
    assert!(
        !net.asked.borrow().iter().any(|url| url.starts_with(B)),
        "and the rest are not asked"
    );
}

#[test]
fn a_walk_that_wants_every_answer_keeps_the_newest_whatever_the_order() {
    let net = Net::default()
        .signed(MANIFEST_AT_A, "manifest_mid.json")
        .signed(MANIFEST_AT_B, "manifest_new.json");

    for sources in [[A, B], [B, A]] {
        let (_, one) = heard(manifests(&net, &sources, None, true));
        let one = one.unwrap();
        assert_eq!(one.published, Some(stamp("2026-12-01T00:00:00Z")));
        assert!(one.said.contains("1.59.0"));
    }
}

#[test]
fn a_walk_that_wants_every_answer_still_serves_when_one_source_is_dead_or_unsigned() {
    let net = Net::default()
        .signed_by(MANIFEST_AT_A, "manifest_new.json", "misnamed.json")
        .signed(
            "https://c.example/release-manifest.json",
            "manifest_mid.json",
        );

    let (kind, one) = heard(manifests(&net, &[A, B, "https://c.example/"], None, true));

    assert_eq!(kind, "said");
    assert!(one.unwrap().said.contains("1.55.0"));
}

#[test]
fn a_pair_that_the_cache_served_apart_is_asked_again_past_the_cache() {
    let net = Net::default().signed(MANIFEST_AT_A, "manifest_new.json");
    let wrong = fixture("manifest_undated.json.sig");
    let calls = std::cell::RefCell::new(Vec::<String>::new());
    let get = |url: &str| {
        calls.borrow_mut().push(url.to_owned());
        if url == format!("{MANIFEST_AT_A}.sig") {
            return Some(wrong.clone());
        }
        net.get(url)
    };
    let sources = vec![A.to_owned()];

    let one = walk_manifest(&get, &sources, &ed_trust(), None, false);

    assert_eq!(heard(one).0, "said");
    let calls = calls.borrow();
    assert!(calls.iter().any(|url| url.contains("?at=")));
    assert!(calls.iter().filter(|url| url.contains(".sig?at=")).count() == 1);
}

const LATEST_AT_A: &str = "https://a.example/latest.json";
const LATEST_AT_B: &str = "https://b.example/latest.json";
const CANDIDATE_AT_B: &str = "https://b.example/candidate.json";

fn channels(net: &Net, sources: &[&str], keys: Option<&Trust>, want: &str) -> Channel {
    let sources: Vec<String> = sources.iter().map(|one| (*one).to_owned()).collect();
    walk_channel(&|url| net.get(url), &sources, keys, want)
}

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn a_stable_channel_is_found_in_the_first_source_that_has_it_signed() {
    let net = Net::default().signed(LATEST_AT_B, "latest_stable.json");

    let found = channels(&net, &[A, B], Some(&ed_trust()), "1.59.0");

    assert_eq!(
        found,
        Channel::Found(json(r#"{"version":"1.59.0","from":"latest"}"#))
    );
    assert!(
        !net.asked
            .borrow()
            .iter()
            .any(|url| url.contains("candidate")),
        "a stable version never asks the candidates"
    );
}

#[test]
fn a_candidate_is_looked_for_among_candidates_in_every_source_before_the_stable_file() {
    let net = Net::default()
        .signed(LATEST_AT_A, "latest_candidate.json")
        .signed(CANDIDATE_AT_B, "candidate_candidate.json");

    let found = channels(&net, &[A, B], Some(&ed_trust()), "1.60.0-rc1");

    assert_eq!(
        found,
        Channel::Found(json(r#"{"version":"1.60.0-rc1","from":"candidate"}"#))
    );
}

#[test]
fn a_candidate_that_was_retired_is_found_gone_when_the_stable_feed_has_another_version() {
    let net = Net::default().signed(LATEST_AT_A, "latest_stable.json");

    assert_eq!(
        channels(&net, &[A, B], Some(&ed_trust()), "1.60.0-rc1"),
        Channel::Elsewhere
    );
}

#[test]
fn a_signed_channel_of_another_version_is_elsewhere() {
    let net = Net::default().signed(LATEST_AT_A, "latest_stable.json");

    assert_eq!(
        channels(&net, &[A], Some(&ed_trust()), "1.58.0"),
        Channel::Elsewhere
    );
}

#[test]
fn a_channel_signed_under_another_name_is_not_believed() {
    let net = Net::default().signed_by(
        LATEST_AT_A,
        "latest_stable.json",
        "candidate_candidate.json",
    );

    assert_eq!(
        channels(&net, &[A], Some(&ed_trust()), "1.59.0"),
        Channel::Unbelieved
    );
}

#[test]
fn a_channel_that_is_elsewhere_in_one_source_wins_over_one_unbelieved_in_another() {
    let net = Net::default()
        .signed_by(
            LATEST_AT_A,
            "latest_stable.json",
            "candidate_candidate.json",
        )
        .signed(LATEST_AT_B, "latest_stable.json");

    assert_eq!(
        channels(&net, &[A, B], Some(&ed_trust()), "1.58.0"),
        Channel::Elsewhere
    );
}

#[test]
fn a_channel_that_nobody_answers_is_unreached() {
    let net = Net::default();

    assert_eq!(
        channels(&net, &[A, B], Some(&ed_trust()), "1.59.0"),
        Channel::Unreached
    );
    assert_eq!(channels(&net, &[A, B], None, "1.59.0"), Channel::Unreached);
}

#[test]
fn a_build_without_a_key_reads_the_channel_unsigned() {
    let net = Net::default()
        .bare(LATEST_AT_A, "latest_stable.json")
        .bare(CANDIDATE_AT_B, "candidate_candidate.json");

    assert_eq!(
        channels(&net, &[A, B], None, "1.59.0"),
        Channel::Found(json(r#"{"version":"1.59.0","from":"latest"}"#))
    );
    assert_eq!(channels(&net, &[A, B], None, "1.58.0"), Channel::Elsewhere);
    assert_eq!(
        channels(&net, &[A, B], None, "1.60.0-rc1"),
        Channel::Found(json(r#"{"version":"1.60.0-rc1","from":"candidate"}"#))
    );
    assert!(
        !net.asked.borrow().iter().any(|url| url.contains(".sig")),
        "no signature is asked for"
    );
}

#[test]
fn a_file_that_is_no_channel_is_elsewhere_when_read_unsigned() {
    let net = Net::default().bare(LATEST_AT_A, "manifest_new.json");

    assert_eq!(channels(&net, &[A], None, "1.59.0"), Channel::Elsewhere);
}

const PQ_ONLY_MANIFEST: &str = "pq_manifest_new.json.minisig2";

#[test]
fn a_feed_signed_only_with_slh_dsa_is_believed_by_a_trust_holding_only_the_pq_key() {
    let net = Net::default().pq_signed(MANIFEST_AT_A, "manifest_new.json", PQ_ONLY_MANIFEST);
    let sources = vec![A.to_owned()];

    let one = walk_manifest(&|url| net.get(url), &sources, &pq_trust(), None, false);

    assert_eq!(heard(one).0, "said");
}

#[test]
fn a_feed_signed_only_with_slh_dsa_is_believed_by_a_trust_holding_both_keys() {
    let net = Net::default().pq_signed(MANIFEST_AT_A, "manifest_new.json", PQ_ONLY_MANIFEST);
    let sources = vec![A.to_owned()];

    let one = walk_manifest(&|url| net.get(url), &sources, &both_trust(), None, false);

    assert_eq!(heard(one).0, "said");
}

#[test]
fn a_feed_signed_only_with_ed25519_is_believed_through_the_fallback() {
    let net = Net::default().signed(MANIFEST_AT_A, "manifest_new.json");
    let sources = vec![A.to_owned()];

    let one = walk_manifest(&|url| net.get(url), &sources, &both_trust(), None, false);

    assert_eq!(heard(one).0, "said");
}

#[test]
fn a_feed_signed_only_with_ed25519_is_not_believed_and_heard_as_nothing_by_a_trust_holding_only_the_pq_key()
 {
    let net = Net::default().signed(MANIFEST_AT_A, "manifest_new.json");
    let sources = vec![A.to_owned()];

    let one = walk_manifest(&|url| net.get(url), &sources, &pq_trust(), None, false);

    assert_eq!(heard(one).0, "nothing");
}

#[test]
fn a_pq_signature_over_other_bytes_falls_back_to_a_valid_ed25519_signature() {
    let net = Net::default()
        .signed(MANIFEST_AT_A, "manifest_new.json")
        .pq_signed(
            MANIFEST_AT_A,
            "manifest_new.json",
            "pq_manifest_old.json.minisig2",
        );
    let mut net = net;
    net.files.insert(
        format!("{MANIFEST_AT_A}.sig"),
        fixture("manifest_new.json.sig"),
    );
    let sources = vec![A.to_owned()];

    let one = walk_manifest(&|url| net.get(url), &sources, &both_trust(), None, false);

    assert_eq!(heard(one).0, "said");
}

#[test]
fn a_pq_signature_by_another_key_falls_back_to_a_valid_ed25519_signature() {
    let mut net = Net::default().signed(MANIFEST_AT_A, "manifest_new.json");
    net.files.insert(
        format!("{MANIFEST_AT_A}.minisig2"),
        fixture("pq_manifest_otherkey.json.minisig2"),
    );
    let sources = vec![A.to_owned()];

    let one = walk_manifest(&|url| net.get(url), &sources, &both_trust(), None, false);

    assert_eq!(heard(one).0, "said");
}

#[test]
fn two_invalid_signatures_are_heard_as_unsigned_and_the_walk_moves_to_the_next_source() {
    let mut net = Net::default()
        .pq_signed(
            MANIFEST_AT_A,
            "manifest_new.json",
            "pq_manifest_old.json.minisig2",
        )
        .signed_by(MANIFEST_AT_B, "manifest_old.json", "manifest_old.json");
    net.files.insert(
        format!("{MANIFEST_AT_A}.sig"),
        fixture("manifest_old.json.sig"),
    );

    let one = manifests_with(&net, &[A], &both_trust());
    assert_eq!(heard(one).0, "unsigned");

    let one = manifests_with(&net, &[A, B], &both_trust());
    let (kind, accepted) = heard(one);
    assert_eq!(kind, "said");
    assert!(accepted.unwrap().said.contains("1.5"));
    assert!(
        net.asked
            .borrow()
            .iter()
            .any(|url| url.starts_with(MANIFEST_AT_B))
    );
}

#[test]
fn a_pq_signature_naming_another_file_is_refused() {
    let net = Net::default().pq_signed(
        MANIFEST_AT_A,
        "manifest_new.json",
        "pq_manifest_misnamed.json.minisig2",
    );

    let one = manifests_with(&net, &[A], &pq_trust());

    assert_eq!(heard(one).0, "unsigned");
}

#[test]
fn a_channel_signed_only_with_slh_dsa_is_found() {
    let net = Net::default().pq_signed(
        LATEST_AT_A,
        "latest_stable.json",
        "pq_latest_stable.json.minisig2",
    );

    let found = channels(&net, &[A], Some(&pq_trust()), "1.59.0");

    assert_eq!(
        found,
        Channel::Found(json(r#"{"version":"1.59.0","from":"latest"}"#))
    );
}

#[test]
fn a_pq_signature_fixture_fits_what_the_policy_reader_takes() {
    for file in [
        "update_signed/manifest_new.json.minisig2",
        "update_signed/latest_stable.json.minisig2",
    ] {
        let size = std::fs::metadata(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .join(file),
        )
        .unwrap()
        .len() as usize;
        assert!(size < tisty_carrier::policy::READ_AT_MOST, "{file}");
    }
}

#[test]
fn a_trust_lists_its_signatures_pq_first_and_leaves_out_an_empty_one() {
    let both = both_trust();
    let order: Vec<_> = both
        .signatures()
        .map(|(suffix, keys)| (suffix, keys.len()))
        .collect();
    assert_eq!(order, vec![(".minisig2", 1), (".sig", 1)]);

    assert_eq!(
        pq_trust()
            .signatures()
            .map(|(suffix, _)| suffix)
            .collect::<Vec<_>>(),
        vec![".minisig2"]
    );
    assert_eq!(
        ed_trust()
            .signatures()
            .map(|(suffix, _)| suffix)
            .collect::<Vec<_>>(),
        vec![".sig"]
    );
    assert_eq!(Trust::default().signatures().count(), 0);
}
