use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::platform;
use crate::processes::{self, Started};

pub use crate::platform::on_path;
pub use crate::processes::{AFTER_END, Ran};
#[cfg(test)]
#[allow(unused_imports)]
use crate::processes::{POLL, SAID_AT_MOST};

pub const SLACK: Duration = Duration::from_secs(2);
pub const BLOCKS: i32 = 2;
pub const EVENT_VAR: &str = "TISTY_HOOK_EVENT";
pub const AGENT_VAR: &str = "TISTY_HOOK_AGENT";
const TIMED_OUT_IN_LINUX: i32 = 124;
const NOT_FOUND_IN_LINUX: i32 = 127;
const NONE_IN_LINUX: &str = "tisty: nothing in this distro runs";
const IN_LINUX: &str = "p=$1; shift; command -v \"$p\" >/dev/null 2>&1 || { echo \"tisty: nothing in this distro runs $p\" >&2; exit 127; }; exec timeout -k 1 \"$@\"";

/// A hook's file name is the person's own words, so the log tells hooks apart by a short print.
pub fn print_of(name: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(name.as_bytes())
        .iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn unnamed(said: &str, name: &str) -> String {
    match name.is_empty() {
        true => said.to_string(),
        false => said.replace(name, "<hook>"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotRun {
    NoInterpreter(&'static str),
    Io(String),
}

pub struct Asked<'a> {
    pub name: &'a str,
    pub script: &'a [u8],
    pub scratch: &'a Path,
    pub heard: Vec<u8>,
    pub event: &'a str,
    pub agent: &'a str,
    pub timeout: Duration,
    pub linux: Option<Linux<'a>>,
}

pub struct Linux<'a> {
    pub distro: &'a str,
    pub folder: &'a str,
}

impl Ran {
    pub fn blocks(&self) -> bool {
        self.code == Some(BLOCKS) && !self.timed_out
    }
}

pub fn run(asked: Asked) -> Result<Ran, NotRun> {
    let asked_at = Instant::now();
    let ext = super::extension(asked.name).ok_or(NotRun::NoInterpreter("none"))?;
    let file = format!("{}-{}", ulid::Ulid::generate(), asked.name);
    let (command, bytes) = match &asked.linux {
        None => (
            here_command(ext, &asked.scratch.join(&file), &asked)?,
            asked.script.to_vec(),
        ),
        Some(linux) => (
            linux_command(ext, linux, &file, &asked)?,
            super::for_linux(asked.script.to_vec()),
        ),
    };
    std::fs::create_dir_all(asked.scratch).map_err(|e| NotRun::Io(e.to_string()))?;
    let copy = asked.scratch.join(&file);
    std::fs::write(&copy, bytes).map_err(|e| NotRun::Io(e.to_string()))?;
    let ran = started(command, &asked, asked_at);
    let _ = std::fs::remove_file(&copy);
    let ran = ran?;
    match &asked.linux {
        Some(_) => in_linux(ran, ext, asked.timeout),
        None => Ok(ran),
    }
}

fn here_command(ext: &str, copy: &Path, asked: &Asked) -> Result<Command, NotRun> {
    let (program, args) = interpreter(ext)?;
    let mut command = Command::new(program);
    command
        .args(args)
        .arg(copy)
        .env(EVENT_VAR, asked.event)
        .env(AGENT_VAR, asked.agent);
    Ok(command)
}

fn linux_command(ext: &str, linux: &Linux, file: &str, asked: &Asked) -> Result<Command, NotRun> {
    let wsl = platform::wsl().ok_or(NotRun::NoInterpreter(ext_word(ext)))?;
    let (program, args) = linux_interpreter(ext).ok_or(NotRun::NoInterpreter(ext_word(ext)))?;
    // Rounded up, so the cut on this side always comes first and the time is never shortened.
    let seconds = asked
        .timeout
        .saturating_add(Duration::from_millis(999))
        .as_secs()
        .max(1)
        .to_string();
    let mut command = Command::new(wsl);
    command
        .args(["-d", linux.distro, "--exec", "/usr/bin/env"])
        .arg(format!("{EVENT_VAR}={}", asked.event))
        .arg(format!("{AGENT_VAR}={}", asked.agent))
        .args(["/bin/sh", "-c", IN_LINUX, "sh", program, &seconds, program])
        .args(args)
        .arg(format!("{}/{file}", linux.folder.trim_end_matches('/')));
    Ok(command)
}

fn in_linux(mut ran: Ran, ext: &str, timeout: Duration) -> Result<Ran, NotRun> {
    if ran.code == Some(NOT_FOUND_IN_LINUX) && ran.said.starts_with(NONE_IN_LINUX) {
        return Err(NotRun::NoInterpreter(ext_word(ext)));
    }
    ran.timed_out |= ran.code == Some(TIMED_OUT_IN_LINUX) && ran.took >= timeout;
    Ok(ran)
}

fn linux_interpreter(ext: &str) -> Option<(&'static str, &'static [&'static str])> {
    match ext {
        "sh" => Some(("bash", &[])),
        "py" => Some(("python3", &[])),
        "js" => Some(("node", &[])),
        "ps1" => Some(("pwsh", &["-NoProfile", "-NonInteractive", "-File"])),
        _ => None,
    }
}

// The time counts from when the run was asked: finding the interpreter and copying the script spend it too.
fn started(command: Command, asked: &Asked, asked_at: Instant) -> Result<Ran, NotRun> {
    processes::run(Started {
        command,
        heard: asked.heard.clone(),
        timeout: asked.timeout,
        asked_at,
    })
    .map_err(|e| NotRun::Io(e.to_string()))
}

pub fn interpreter(ext: &str) -> Result<(PathBuf, Vec<String>), NotRun> {
    let words = |all: &[&str]| all.iter().map(|one| (*one).to_string()).collect();
    match ext {
        "ps1" => platform::powershell().map(|at| {
            let mut args: Vec<String> = words(&["-NoProfile", "-NonInteractive"]);
            args.extend(words(platform::POWERSHELL_ARGS));
            args.push("-File".to_string());
            (at, args)
        }),
        "sh" => platform::bash().map(|at| (at, Vec::new())),
        "py" => platform::python(),
        "js" => platform::node().map(|at| (at, Vec::new())),
        _ => None,
    }
    .ok_or(NotRun::NoInterpreter(ext_word(ext)))
}

fn ext_word(ext: &str) -> &'static str {
    super::EXTENSIONS
        .into_iter()
        .find(|one| *one == ext)
        .unwrap_or("none")
}

#[cfg(test)]
#[path = "hook_run_test.rs"]
mod tests;
