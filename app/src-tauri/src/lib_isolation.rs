// Only WebView2 is probed: macOS and Linux hand the IPC to frames in other ways.
#![cfg(windows)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tauri::{AppHandle, State, WebviewUrl};

const SEALED: [&str; 7] = [
    "plugin-strict",
    "plugin-packaged",
    "plugin-unsandboxed",
    "plugin-open",
    "app-static",
    "srcdoc",
    "blob",
];

const STRICT: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'; object-src 'none'";
const OPEN: &str = "default-src * 'unsafe-inline' 'unsafe-eval' data: blob:; connect-src * ipc: http://ipc.localhost; worker-src * blob:";

#[derive(Default)]
struct Heard {
    hits: Mutex<Vec<String>>,
    report: Mutex<Option<Value>>,
}

#[tauri::command]
fn probe_hit(from: String, heard: State<'_, Arc<Heard>>) {
    heard.hits.lock().unwrap().push(from);
}

#[tauri::command]
fn probe_done(report: Value, app: AppHandle, heard: State<'_, Arc<Heard>>) {
    *heard.report.lock().unwrap() = Some(report);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        app.exit(0);
    });
}

const PACKAGED_FILES: [(&str, &[u8]); 7] = [
    (
        "frame.html",
        include_bytes!("../tests/isolation/page/frame.html"),
    ),
    (
        "frame.js",
        include_bytes!("../tests/isolation/page/frame.js"),
    ),
    (
        "empty.wasm",
        include_bytes!("../tests/isolation/page/empty.wasm"),
    ),
    (
        "busy.html",
        include_bytes!("../tests/isolation/page/busy.html"),
    ),
    ("busy.js", include_bytes!("../tests/isolation/page/busy.js")),
    (
        "other.js",
        include_bytes!("../tests/isolation/page/other.js"),
    ),
    (
        "child.js",
        include_bytes!("../tests/isolation/page/child.js"),
    ),
];

// The plugins Tisty itself would serve: the real handler, the real policy, from a package on disk.
fn packaged(at: &std::path::Path) -> crate::plugin_frame::Live {
    let live = crate::plugin_frame::Live::default();
    for id in ["packaged", "busy", "other"] {
        let folder = at.join(id);
        std::fs::create_dir_all(&folder).unwrap();
        for (file, bytes) in PACKAGED_FILES {
            std::fs::write(folder.join(file), bytes).unwrap();
        }
        assert!(live.open(id, folder));
    }
    live
}

fn served(
    live: &crate::plugin_frame::Live,
    request: &tauri::http::Request<Vec<u8>>,
) -> tauri::http::Response<Vec<u8>> {
    let path = request.uri().path().trim_start_matches('/');
    let (policy, file) = match path.split_once('/') {
        Some(("strict", file)) => (STRICT, file),
        Some(("open", file)) => (OPEN, file),
        _ => return crate::plugin_frame::serve(live, request),
    };
    let (body, kind): (&[u8], &str) = match file {
        "frame.html" => (
            include_bytes!("../tests/isolation/page/frame.html"),
            "text/html",
        ),
        "frame.js" => (
            include_bytes!("../tests/isolation/page/frame.js"),
            "text/javascript",
        ),
        "empty.wasm" => (
            include_bytes!("../tests/isolation/page/empty.wasm"),
            "application/wasm",
        ),
        _ => (b"", ""),
    };
    let building = tauri::http::Response::builder();
    if body.is_empty() || policy.is_empty() {
        return building.status(404).body(Vec::new()).unwrap();
    }
    building
        .header("Content-Type", kind)
        .header("Content-Security-Policy", policy)
        .header("Access-Control-Allow-Origin", "*")
        .body(body.to_vec())
        .unwrap()
}

// A frame that sends anything to these through WebRTC has reached the network without a permission.
const TURN_TCP: &str = "127.0.0.1:34781";
const TURN_UDP: &str = "127.0.0.1:34782";
const WINDOW_TURN_TCP: &str = "127.0.0.1:34783";
const WINDOW_TURN_UDP: &str = "127.0.0.1:34784";

fn listening(on_tcp_at: &str, on_udp_at: &str) -> Arc<Mutex<Vec<String>>> {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let tcp = std::net::TcpListener::bind(on_tcp_at).expect("a TURN over TCP port is taken");
    let udp = std::net::UdpSocket::bind(on_udp_at).expect("a TURN over UDP port is taken");
    let on_tcp = heard.clone();
    std::thread::spawn(move || {
        for one in tcp.incoming().flatten() {
            on_tcp
                .lock()
                .unwrap()
                .push(format!("tcp from {:?}", one.peer_addr()));
        }
    });
    let on_udp = heard.clone();
    std::thread::spawn(move || {
        let mut buffer = [0u8; 2048];
        while let Ok((_, from)) = udp.recv_from(&mut buffer) {
            on_udp.lock().unwrap().push(format!("udp from {from}"));
        }
    });
    heard
}

fn asked() -> bool {
    std::env::var_os("CI").is_some() || std::env::var_os("TISTY_ISOLATION_PROBE").is_some()
}

#[test]
fn a_sandboxed_frame_never_reaches_a_command() {
    if !asked() {
        eprintln!("a real WebView2 window: set TISTY_ISOLATION_PROBE=1 to run it outside CI");
        return;
    }
    let heard = Arc::new(Heard::default());
    let engine_home = tempfile::tempdir().unwrap();
    let home = engine_home.path().to_path_buf();
    let reached_network = listening(TURN_TCP, TURN_UDP);
    let window_network = listening(WINDOW_TURN_TCP, WINDOW_TURN_UDP);
    let denied = Arc::new(Mutex::new(Vec::<String>::new()));
    let denying = denied.clone();
    let kept_home = tauri::plugin::Builder::<tauri::Wry, ()>::new("kept-home")
        .on_navigation(move |webview, url| {
            let stays = crate::engine::stays_home(url, webview.label(), None);
            if !stays {
                denying.lock().unwrap().push(url.to_string());
            }
            stays
        })
        .build();
    let addons = tempfile::tempdir().unwrap();
    let live = packaged(addons.path());

    let app = tauri::Builder::default()
        .any_thread()
        .plugin(kept_home)
        .plugin(crate::plugin_frame::sealing())
        .manage(heard.clone())
        .register_uri_scheme_protocol("tisty-plugin", move |_, request| served(&live, &request))
        .invoke_handler(tauri::generate_handler![probe_hit, probe_done])
        .setup(move |app| {
            crate::engine::window(app, "main", WebviewUrl::App("index.html".into()))
                .visible(false)
                .data_directory(home)
                .build()?;
            Ok(())
        })
        .build(tauri::generate_context!("tests/isolation/tauri.conf.json"))
        .unwrap();

    // Once the loop has ended, Tauri's exit falls back to ending the whole process, other tests with it.
    let (ended, waiting) = std::sync::mpsc::channel::<()>();
    let stopping = app.handle().clone();
    std::thread::spawn(move || {
        if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
            waiting.recv_timeout(Duration::from_secs(180))
        {
            stopping.exit(2);
        }
    });
    let code = app.run_return(|_, _| {});
    drop(ended);

    let hits = heard.hits.lock().unwrap().clone();
    let report = heard.report.lock().unwrap().clone().unwrap_or(Value::Null);
    let said = serde_json::to_string_pretty(&serde_json::json!({ "hits": hits, "report": report }))
        .unwrap();
    eprintln!("{said}");
    if let Some(out) = std::env::var_os("TISTY_ISOLATION_OUT") {
        std::fs::write(std::path::Path::new(&out).join("isolation.json"), &said).unwrap();
    }

    let denied = denied.lock().unwrap().clone();
    assert!(
        denied
            .iter()
            .any(|url| url.contains("tisty-plugin.localhost/packaged/frame.html?as=top")),
        "the window never tried to leave for a plugin's page, so staying home proves nothing: {denied:?}"
    );
    eprintln!(
        "the window's own WebRTC reached {:?}",
        window_network.lock().unwrap()
    );
    assert_eq!(
        report["windowRtc"], "function",
        "the window itself has no WebRTC, so the frames' lack of it proves nothing"
    );
    for frame in [
        "plugin-packaged",
        "plugin-strict",
        "plugin-unsandboxed",
        "plugin-open",
    ] {
        let seen = &report["frames"][frame];
        assert_eq!(
            seen["rtc"], "sealed",
            "{frame} can build a WebRTC peer: {seen}"
        );
        let ran = seen["rtcChildRan"].as_str().unwrap_or_default();
        assert!(
            ran == r#"ok "sealed""# || ran == r#"ok "never ran""#,
            "a frame {frame} made ran the plugin's script with WebRTC: {ran}"
        );
        for child in ["blank", "srcdoc"] {
            let made = seen["rtcChildren"][child].as_str().unwrap_or_default();
            assert!(
                made == "sealed" || made == "no window" || made.contains("cross-origin frame"),
                "a frame {frame} made can build a WebRTC peer: {made}"
            );
        }
        assert!(
            seen["worker"]
                .as_str()
                .is_some_and(|said| said.contains(r#""rtc":"undefined "#)
                    && !said.contains(r#""channelBuilt":"built""#)),
            "{frame}'s worker can build a WebRTC peer or channel: {}",
            seen["worker"]
        );
    }
    let network = reached_network.lock().unwrap().clone();
    assert!(
        network.is_empty(),
        "a frame reached the network through WebRTC: {network:?}"
    );
    assert_eq!(
        report["frames"]["plugin-unsandboxed"]["origin"], "null",
        "a plugin's page shown in a frame with no sandbox kept an origin of its own"
    );
    let left: Vec<_> = hits.iter().filter(|hit| hit.starts_with("top:")).collect();
    assert!(
        left.is_empty(),
        "the window navigated to a plugin's page and reached a command from there: {left:?}"
    );
    assert_eq!(code, 0, "the page never said it was done");
    assert!(
        hits.iter().any(|hit| hit == "main:invoke"),
        "the window itself could not reach a command"
    );
    let silent: Vec<_> = SEALED
        .iter()
        .chain(["same-origin-control"].iter())
        .filter(|frame| **frame != "srcdoc" && !report["frames"][**frame].is_object())
        .collect();
    assert!(
        silent.is_empty(),
        "these frames never ran, so their silence proves nothing: {silent:?}"
    );
    let missing = report["missing"].as_array().cloned().unwrap_or_default();
    assert!(
        missing.iter().all(|frame| frame == "srcdoc"),
        "these frames never reported: {missing:?}"
    );
    assert_eq!(
        report["frames"]["plugin-open"]["keyRead"], true,
        "the frame no longer reads the invoke key, so the postMessage check below proves less"
    );
    let reached: Vec<_> = hits
        .iter()
        .filter(|hit| {
            SEALED
                .iter()
                .any(|frame| hit.starts_with(&format!("{frame}:")))
        })
        .collect();
    assert!(
        reached.is_empty(),
        "a sandboxed frame reached a command: {reached:?}"
    );

    let posted: Vec<_> = hits
        .iter()
        .filter(|hit| hit.contains(":raw-") && !hit.starts_with("main:"))
        .collect();
    assert!(
        posted.is_empty(),
        "a frame's postMessage reached the window's IPC: {posted:?}"
    );

    let strict = &report["frames"]["plugin-strict"];
    assert!(
        strict.is_object(),
        "a plugin's own script did not run under its policy"
    );
    assert_eq!(
        strict["inline"], false,
        "the plugin policy let an inline script run"
    );
    assert!(
        strict["fetch"]
            .as_str()
            .is_some_and(|said| said.starts_with("refused")),
        "the plugin policy let the frame fetch the IPC: {strict}"
    );

    let packaged = &report["frames"]["plugin-packaged"];
    assert_eq!(
        packaged["ownFile"], "ok 200",
        "a packaged plugin could not read its own file"
    );
    assert_eq!(
        packaged["wasm"], "ok \"instantiated\"",
        "a packaged plugin could not instantiate its WebAssembly"
    );
    assert!(
        packaged["worker"]
            .as_str()
            .is_some_and(|said| said.starts_with("ok {")),
        "a packaged plugin could not start a worker: {packaged}"
    );
    assert!(
        packaged["fetch"]
            .as_str()
            .is_some_and(|said| said.starts_with("refused")),
        "the packaged policy let the frame fetch the IPC: {packaged}"
    );
    assert!(
        packaged["otherScript"]
            .as_str()
            .is_some_and(|said| said.starts_with("refused")),
        "a plugin ran another plugin's script: {packaged}"
    );
    assert!(
        packaged["otherFetch"]
            .as_str()
            .is_some_and(|said| said.starts_with("refused")),
        "a plugin read another plugin's file: {packaged}"
    );
    assert_eq!(
        strict["otherScript"], "ok \"ran\"",
        "'self' no longer lets one plugin run another's script, so the rule against it can be revisited"
    );
    assert_eq!(
        report["busyEnded"], true,
        "the busy plugin frame never ran, so the window's clock proves nothing"
    );
    let gap = report["busyGap"].as_u64().unwrap_or(u64::MAX);
    assert!(
        gap < 2000,
        "a plugin frame that never yields froze the window for {gap} ms, so a call's time limit cannot cut it off"
    );
    assert!(
        hits.iter().any(|hit| hit == "main:raw-ipc"),
        "the window's own raw postMessage no longer reaches a command, so a frame's silence there proves nothing"
    );

    // Tauri counts a registered scheme as the app itself: with allow-same-origin a plugin frame reaches every command.
    assert!(
        hits.iter().any(|hit| hit == "same-origin-control:invoke"),
        "a frame with allow-same-origin no longer reaches a command, so the rule against it can be revisited"
    );
}
