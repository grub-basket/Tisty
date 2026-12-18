// Only WebView2 is probed: macOS and Linux hand the IPC to frames in other ways.
#![cfg(windows)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tauri::{AppHandle, State, WebviewUrl};

const SEALED: [&str; 6] = [
    "plugin-strict",
    "plugin-packaged",
    "plugin-open",
    "app-static",
    "srcdoc",
    "blob",
];

const STRICT: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'; object-src 'none'";
const PACKAGED: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src http://tisty-plugin.localhost/packaged/; frame-src 'none'; form-action 'none'; base-uri 'none'; object-src 'none'";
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

fn served(request: &tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
    let path = request.uri().path().trim_start_matches('/');
    let (policy, file) = match path.split_once('/') {
        Some(("strict", file)) => (STRICT, file),
        Some(("packaged", file)) => (PACKAGED, file),
        Some(("open", file)) => (OPEN, file),
        _ => ("", ""),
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

    let app = tauri::Builder::default()
        .any_thread()
        .manage(heard.clone())
        .register_uri_scheme_protocol("tisty-plugin", |_, request| served(&request))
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
        hits.iter().any(|hit| hit == "main:raw-ipc"),
        "the window's own raw postMessage no longer reaches a command, so a frame's silence there proves nothing"
    );

    // Tauri counts a registered scheme as the app itself: with allow-same-origin a plugin frame reaches every command.
    assert!(
        hits.iter().any(|hit| hit == "same-origin-control:invoke"),
        "a frame with allow-same-origin no longer reaches a command, so the rule against it can be revisited"
    );
}
