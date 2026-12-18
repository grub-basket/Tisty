#![recursion_limit = "256"]
// Every write goes through `tisty_core::Pen`; tests keep the store's own calls.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

mod hook;
mod hooks;
mod i18n;
mod mcp;
mod run_hook;

use std::process::ExitCode;

use i18n::Lang;
use tisty_core::api::syncing::moving;

pub const EXIT_ERROR: u8 = 1;

fn main() -> ExitCode {
    let first = std::env::args().nth(1);
    match first.as_deref() {
        Some("mcp") => served(),
        Some("hook") => hook::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        Some("hooks") => hooks::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        Some("run-hook") => run_hook::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        Some("--version" | "-V") => {
            let said = spoken().fill("version", &[("version", env!("CARGO_PKG_VERSION"))]);
            println!("{said}");
            ExitCode::SUCCESS
        }
        // Bare, it may be an assistant missing `mcp`, whose stdout is the protocol: words go to stderr.
        None => {
            eprintln!("{}", spoken().get("retired"));
            ExitCode::SUCCESS
        }
        Some("--help" | "-h" | "help") => {
            helped();
            ExitCode::SUCCESS
        }
        _ => retired(),
    }
}

// On stdout and in the usual shape, so a launcher that looks for `mcp` in the help still finds it.
fn helped() {
    let lang = spoken();
    println!(
        "{}\n\n{}\n\n{}\n  mcp    {}\n  hook   {}\n  hooks  {}",
        lang.get("retired"),
        lang.get("help-usage"),
        lang.get("help-commands"),
        lang.get("help-mcp"),
        lang.get("help-hook"),
        lang.get("help-hooks")
    );
}

fn retired() -> ExitCode {
    let lang = spoken();
    eprintln!("{}", lang.get("retired"));
    ExitCode::from(EXIT_ERROR)
}

fn served() -> ExitCode {
    match serve() {
        Ok(code) => code,
        Err(e) => {
            let mut facts = Vec::new();
            if let Some(ours) = e.downcast_ref::<tisty_core::Error>() {
                facts.extend(ours.told());
            }
            tisty_core::witness::warn(
                tisty_core::witness::channel::DOOR,
                "the assistant's door ended in an error",
                &facts,
            );
            let lang = spoken();
            let said = match e.downcast_ref::<tisty_core::Error>() {
                Some(tisty_core::Error::UnsupportedVersion { version, .. })
                    if *version == moving::FENCE_VERSION =>
                {
                    lang.get("store-moved").to_string()
                }
                Some(tisty_core::Error::UnsupportedVersion { device, .. }) => {
                    let said = lang.fill("store-newer", &[("device", device)]);
                    match tisty_core::paths::from_the_store() {
                        true => format!("{said}. {}", lang.get("store-newer-store")),
                        false => said,
                    }
                }
                Some(tisty_core::Error::BehindAPeer { device, .. }) => {
                    lang.fill("behind-a-peer", &[("device", device)])
                }
                Some(tisty_core::Error::NotKeptBefore { why }) => {
                    lang.fill("not-kept-before", &[("why", why)])
                }
                _ => e.to_string(),
            };
            eprintln!("{}: {said}", lang.get("error"));
            ExitCode::from(EXIT_ERROR)
        }
    }
}

// Serving does not hold a store open: each call reads what is on disk, so a window writing beside it is never a stale read.
fn serve() -> anyhow::Result<ExitCode> {
    let paths = tisty_core::Paths::resolve()?;
    tisty_core::witness::opens(&paths, tisty_core::witness::mark::DOOR);
    tisty_core::witness::catches(tisty_core::witness::channel::DOOR);
    tisty_core::store::brought_home(&paths);
    if paths.the_persons_own() {
        tisty_core::store::keys_guarded(&paths);
    }
    tisty_core::witness::note(
        tisty_core::witness::channel::DOOR,
        "the assistant's door opened",
        &[(
            "version",
            tisty_core::witness::Fact::Id(env!("CARGO_PKG_VERSION").to_string()),
        )],
    );
    mcp::serve(paths)
}

// Read straight off the file: loading the settings may settle and write them, which a command that only answers must not do.
fn spoken() -> Lang {
    let configured = tisty_core::Paths::resolve()
        .ok()
        .and_then(|paths| std::fs::read_to_string(paths.config_file()).ok())
        .and_then(|text| toml::from_str::<toml::Table>(&text).ok())
        .and_then(|table| table.get("locale")?.as_str().map(str::to_string));
    Lang::detect(configured.as_deref())
}
