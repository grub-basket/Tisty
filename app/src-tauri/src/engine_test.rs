use super::*;

#[test]
fn an_engine_starts_with_no_name_to_resolve_and_no_udp() {
    assert!(ENGINE_ARGS.contains("MAP * ~NOTFOUND\""));
    assert!(ENGINE_ARGS.contains("--webrtc-ip-handling-policy=disable_non_proxied_udp"));
}

#[test]
fn the_only_address_an_engine_can_name_is_the_dev_server() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    assert_eq!(config["build"]["devUrl"], "http://localhost:1420");

    assert!(
        ENGINE_ARGS.contains(
            "--host-resolver-rules=\"MAP localhost:1420 localhost:1420, MAP * ~NOTFOUND\""
        )
    );
}

#[test]
fn naming_the_engine_arguments_keeps_what_the_webview_passed_by_default() {
    assert!(ENGINE_ARGS.contains("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"));
    assert!(ENGINE_ARGS.contains("--autoplay-policy=no-user-gesture-required"));
}

#[test]
fn every_window_the_config_opens_starts_its_engine_cut_off() {
    let mut config: tauri::Config =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    assert!(config.app.windows.len() >= 2);

    cut_off(&mut config);

    for window in &config.app.windows {
        assert_eq!(
            window.additional_browser_args,
            Some(args()),
            "{} would start its engine differently and WebView2 would refuse it",
            window.label
        );
    }
}

#[test]
fn a_shipped_window_leaves_find_reload_and_print_to_tisty_and_a_dev_one_keeps_its_tools() {
    let mut config: tauri::Config =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();

    cut_off(&mut config);

    for window in &config.app.windows {
        assert_eq!(
            window.browser_accelerator_keys,
            cfg!(debug_assertions),
            "{} would open the engine's find bar over the window's buttons",
            window.label
        );
    }
}

fn sources_under(at: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(at).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources_under(&path, found);
        } else if path
            .extension()
            .is_some_and(|one| one == "rs" || one == "ts" || one == "tsx")
        {
            found.push(path);
        }
    }
}

fn holding(folder: &str, words: &str) -> Vec<std::path::PathBuf> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let mut sources = Vec::new();
    sources_under(&root, &mut sources);
    assert!(!sources.is_empty(), "nothing to look through at {folder}");
    sources
        .into_iter()
        .filter(|path| {
            let inside = path.strip_prefix(&root).unwrap_or(path).to_string_lossy();
            let text = std::fs::read_to_string(path).unwrap_or_default();
            !inside.contains("tests") && !inside.ends_with("engine_test.rs") && text.contains(words)
        })
        .collect()
}

#[test]
fn no_window_is_built_but_through_the_one_that_cuts_the_engine_off() {
    let elsewhere: Vec<_> = holding("src", "WebviewWindowBuilder::new(")
        .into_iter()
        .filter(|path| !path.ends_with("engine.rs"))
        .collect();

    assert!(
        elsewhere.is_empty(),
        "these build a window of their own, which WebView2 would refuse: {elsewhere:?}"
    );
}

fn plugin_frame_file() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/plugins/frame.ts")
}

fn the_plugin_frame(path: &std::path::Path) -> bool {
    path == plugin_frame_file()
}

#[test]
fn nothing_a_document_holds_ever_runs_in_a_window() {
    let running: Vec<_> = holding("../src", "allow-scripts")
        .into_iter()
        .filter(|path| !the_plugin_frame(path))
        .collect();
    assert!(
        running.is_empty(),
        "these let a frame run a script, and only a plugin's frame may: {running:?}"
    );

    let served = holding("src", "register_uri_scheme_protocol(\"widget\"");
    assert!(
        served.is_empty(),
        "a scheme to serve a page from is back: {served:?}"
    );

    let config = include_str!("../tauri.conf.json");
    assert!(
        !config.contains("widget:") && !config.contains("widget.localhost"),
        "the window may frame a page again"
    );
}

#[test]
fn a_plugin_frame_never_shares_the_window_origin_nor_leaves_its_place() {
    for loosening in [
        "allow-same-origin",
        "allow-top-navigation",
        "allow-popups",
        "allow-forms",
        "allow-modals",
    ] {
        let found = holding("../src/plugins", loosening);
        assert!(
            found.is_empty(),
            "a plugin frame is let {loosening}; with allow-same-origin it would reach every command: {found:?}"
        );
    }

    let frame = plugin_frame_file();
    let text = std::fs::read_to_string(&frame).unwrap();
    assert_eq!(
        text.matches("sandbox").count(),
        1,
        "the plugin frame sets its sandbox in more than one place"
    );
    assert!(
        text.contains(r#"setAttribute("sandbox", "allow-scripts")"#),
        "the plugin frame is no longer sandboxed to scripts alone"
    );
}

#[test]
fn only_the_plugin_frame_names_the_plugin_scheme() {
    let window: Vec<_> = holding("../src", "tisty-plugin")
        .into_iter()
        .filter(|path| !the_plugin_frame(path))
        .collect();
    assert!(
        window.is_empty(),
        "the window points at a plugin's page outside its frame: {window:?}"
    );

    let rust: Vec<_> = holding("src", "tisty-plugin")
        .into_iter()
        .filter(|path| {
            !path.ends_with("plugin_frame.rs")
                && !path.ends_with("plugin_frame_test.rs")
                && !path.ends_with("lib_isolation.rs")
        })
        .collect();
    assert!(
        rust.is_empty(),
        "something other than the plugin frame serves or opens the plugin scheme: {rust:?}"
    );

    let config = include_str!("../tauri.conf.json");
    let outside_frames = config
        .split(';')
        .filter(|directive| directive.contains("tisty-plugin"))
        .any(|directive| !directive.trim_start().starts_with("frame-src"));
    assert!(
        !outside_frames,
        "the window's policy lets the plugin scheme in somewhere other than a frame"
    );
}

#[test]
fn only_the_plugin_frame_file_itself_is_spared_the_ban_on_scripts() {
    let elsewhere = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../src")
        .join("ui/plugins/frame.ts");
    assert!(the_plugin_frame(&plugin_frame_file()));
    assert!(!the_plugin_frame(&elsewhere));
}

#[test]
fn a_window_never_leaves_the_app_for_a_plugin_page_or_any_other_scheme() {
    let at = |said: &str| url::Url::parse(said).unwrap();
    let dev = at("http://localhost:1420/");
    assert!(stays_home(
        &at("http://tauri.localhost/index.html"),
        "main",
        None
    ));
    assert!(stays_home(
        &at("tauri://localhost/index.html"),
        "main",
        None
    ));
    assert!(stays_home(&at("about:blank"), "main", None));
    assert!(stays_home(&at("file:///C:/paper.html"), "paper-01", None));
    for away in [
        "http://tisty-plugin.localhost/demo/index.html",
        "tisty-plugin://localhost/demo/",
        "http://asset.localhost/x",
        "http://ipc.localhost/x",
        "https://example.com/",
        "file:///C:/paper.html",
        "data:text/html,hi",
        "blob:http://tauri.localhost/1",
        "about:srcdoc",
        "javascript:alert(1)",
    ] {
        assert!(!stays_home(&at(away), "main", Some(&dev)), "{away}");
    }
    assert_eq!(
        stays_home(&at("http://localhost:1420/"), "main", Some(&dev)),
        cfg!(debug_assertions)
    );
}

#[test]
fn a_new_window_is_born_with_the_theme_the_config_saved() {
    use crate::answers::settings::window_theme;
    use tisty_core::config::Theme;

    assert_eq!(window_theme(Some(Theme::Dark)), Some(tauri::Theme::Dark));
    assert_eq!(window_theme(Some(Theme::Light)), Some(tauri::Theme::Light));
    assert_eq!(window_theme(None), None);
}
