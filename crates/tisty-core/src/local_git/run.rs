use std::ffi::OsStr;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub const WAITED_AT_MOST: Duration = Duration::from_millis(1_500);
const LONGEST_ASKED: Duration = Duration::from_secs(60);
const LOOKED_EVERY: Duration = Duration::from_millis(10);
const SAID_AT_MOST: usize = 4 * 1024 * 1024;
const READ_IN: usize = 64 * 1024;

pub const BASES: [&str; 3] = [
    "refs/remotes/origin/HEAD",
    "refs/remotes/origin/main",
    "refs/remotes/origin/master",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub code: Option<i32>,
    pub said: String,
    pub cut: bool,
}

impl Ran {
    pub fn fine(&self) -> bool {
        self.code == Some(0)
    }
}

// A test on a busy machine sets its own wait; the person's git keeps to WAITED_AT_MOST.
fn waited() -> Duration {
    static ASKED: OnceLock<Duration> = OnceLock::new();
    *ASKED.get_or_init(|| asked_wait(std::env::var("TISTY_GIT_WAIT_MS").ok().as_deref()))
}

pub(crate) fn asked_wait(said: Option<&str>) -> Duration {
    said.and_then(|said| said.trim().parse().ok())
        .map(Duration::from_millis)
        .map_or(WAITED_AT_MOST, |asked| {
            asked.clamp(WAITED_AT_MOST, LONGEST_ASKED)
        })
}

pub fn ran(cwd: &Path, args: &[&str]) -> Option<Ran> {
    ran_with(cwd, args, &[])
}

/// Given up once `deadline` passes, so a reading shared by many calls keeps to one allowance.
pub fn ran_until(cwd: &Path, args: &[&str], deadline: Instant) -> Option<Ran> {
    let wait = deadline.checked_duration_since(Instant::now())?;
    spoken(cwd, args, &[], Heard::Out, wait.min(waited()))
}

/// Set after the inherited ones are cleared, so a caller can point git at its own object store.
pub fn ran_with(cwd: &Path, args: &[&str], env: &[(&str, &OsStr)]) -> Option<Ran> {
    spoken(cwd, args, env, Heard::Out, waited())
}

/// What git said on stderr, in English whatever the person's language, so one refusal can be told
/// from another. Only asked after a call failed, so a working git pays nothing for it.
pub(crate) fn complained(cwd: &Path, args: &[&str], env: &[(&str, &OsStr)]) -> Option<Ran> {
    let mut english = vec![("LC_ALL", OsStr::new("C"))];
    english.extend_from_slice(env);
    spoken(cwd, args, &english, Heard::Err, waited())
}

#[derive(Clone, Copy)]
enum Heard {
    Out,
    Err,
}

const REPO_PROGRAMS_OFF: [&str; 3] = ["--no-pager", "-c", "core.fsmonitor="];
const OBJECTS_ONLY: [&str; 10] = [
    "branch",
    "config",
    "diff-tree",
    "for-each-ref",
    "log",
    "merge-base",
    "merge-tree",
    "rev-list",
    "rev-parse",
    "symbolic-ref",
];
const FILTERS: &str = "^filter\\.";
const FILTER_KEYS: [&str; 4] = ["clean", "smudge", "process", "required"];
const PERSON_SCOPES: [&str; 3] = ["system", "global", "command"];

fn spoken(
    cwd: &Path,
    args: &[&str],
    env: &[(&str, &OsStr)],
    kept: Heard,
    waited: Duration,
) -> Option<Ran> {
    let until = Instant::now() + waited;
    let guarded = guarded(cwd, args, env, waited)?;
    let left = until.checked_duration_since(Instant::now())?;
    let guarded: Vec<&str> = guarded.iter().map(String::as_str).collect();
    launched(cwd, &guarded, env, kept, left)
}

fn guarded(
    cwd: &Path,
    args: &[&str],
    env: &[(&str, &OsStr)],
    waited: Duration,
) -> Option<Vec<String>> {
    let mut guarded: Vec<String> = REPO_PROGRAMS_OFF
        .iter()
        .map(|one| (*one).to_string())
        .collect();
    let at = verb_at(args);
    let verb = at.map(|at| args[at]);
    if verb.is_none_or(|verb| !OBJECTS_ONLY.contains(&verb)) {
        for name in repo_filters(cwd, env, waited)? {
            for key in FILTER_KEYS {
                let off = if key == "required" { "false" } else { "" };
                guarded.extend(["-c".to_string(), format!("filter.{name}.{key}={off}")]);
            }
        }
    }
    let (before, after) = args.split_at(at.map_or(args.len(), |at| at + 1));
    guarded.extend(before.iter().map(|one| (*one).to_string()));
    // A submodule's own filters are not in this repo's config, so status never enters one.
    if verb == Some("status") {
        guarded.push("--ignore-submodules=dirty".to_string());
    }
    guarded.extend(after.iter().map(|one| (*one).to_string()));
    Some(guarded)
}

fn verb_at(args: &[&str]) -> Option<usize> {
    let mut at = 0;
    while let Some(one) = args.get(at) {
        match *one {
            "-c" | "-C" | "--git-dir" | "--work-tree" | "--namespace" | "--config-env" => at += 2,
            flag if flag.starts_with('-') => at += 1,
            _ => return Some(at),
        }
    }
    None
}

fn repo_filters(cwd: &Path, env: &[(&str, &OsStr)], waited: Duration) -> Option<Vec<String>> {
    let args = ["config", "-z", "--show-scope", "--get-regexp", FILTERS];
    let said = launched(cwd, &args, env, Heard::Out, waited)?;
    match said.code {
        Some(0) if !said.cut => {}
        Some(1) => return Some(Vec::new()),
        _ => return None,
    }
    let mut person = Vec::new();
    let mut repo = Vec::new();
    let mut parts = said.said.split('\0');
    while let (Some(scope), Some(entry)) = (parts.next(), parts.next()) {
        let (key, value) = entry
            .split_once('\n')
            .map_or((entry, None), |(key, value)| (key, Some(value)));
        match PERSON_SCOPES.contains(&scope) {
            true => person.push((key, value)),
            false => repo.push((key, value)),
        }
    }
    let mut names: Vec<String> = Vec::new();
    // The person's own driver, repeated unchanged in the repo (`git lfs install --local`), keeps working.
    for (key, _) in repo.iter().filter(|one| !person.contains(one)) {
        let name = key
            .strip_prefix("filter.")
            .and_then(|rest| rest.rsplit_once('.'))
            .map(|(name, _)| name)?;
        if name.is_empty() || name.contains(['=', '\n']) {
            return None;
        }
        if !names.iter().any(|one| one == name) {
            names.push(name.to_string());
        }
    }
    Some(names)
}

fn launched(
    cwd: &Path,
    args: &[&str],
    env: &[(&str, &OsStr)],
    kept: Heard,
    waited: Duration,
) -> Option<Ran> {
    let git = super::reach::git()?;
    let piped = |on: bool| match on {
        true => Stdio::piped(),
        false => Stdio::null(),
    };
    let mut command = Command::new(git);
    command
        .args(args)
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(piped(matches!(kept, Heard::Out)))
        .stderr(piped(matches!(kept, Heard::Err)));
    tisty_platform::Processes::windowless(&tisty_platform::Current, &mut command);
    let mut child = command.spawn().ok()?;
    let out: Box<dyn Read + Send> = match kept {
        Heard::Out => Box::new(child.stdout.take()?),
        Heard::Err => Box::new(child.stderr.take()?),
    };
    let (tell, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tell.send(drained(out));
    });
    let started = Instant::now();
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() < waited => std::thread::sleep(LOOKED_EVERY),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let code = ended?.code();
    let left = waited.saturating_sub(started.elapsed()) + LOOKED_EVERY;
    let (said, cut) = heard.recv_timeout(left).ok()??;
    Some(Ran {
        code,
        said: String::from_utf8_lossy(&said).into_owned(),
        cut,
    })
}

// Reads on past the cap without keeping it, so git never blocks on a full pipe.
fn drained(mut out: impl Read) -> Option<(Vec<u8>, bool)> {
    let mut kept = Vec::new();
    let mut cut = false;
    let mut chunk = vec![0; READ_IN];
    loop {
        let got = out.read(&mut chunk).ok()?;
        if got == 0 {
            return Some((kept, cut));
        }
        let room = SAID_AT_MOST.saturating_sub(kept.len());
        cut |= got > room;
        kept.extend_from_slice(&chunk[..got.min(room)]);
    }
}

pub fn is_hash(said: &str) -> bool {
    (4..=64).contains(&said.len()) && said.bytes().all(|one| one.is_ascii_hexdigit())
}

pub fn has_commit(cwd: &Path, commit: &str) -> Option<bool> {
    if !is_hash(commit) {
        return None;
    }
    let asked = format!("{commit}^{{commit}}");
    match ran(cwd, &["rev-parse", "--verify", "--quiet", &asked])?.code {
        Some(0) => Some(true),
        Some(1) => Some(false),
        _ => None,
    }
}

#[cfg(test)]
#[path = "run_test.rs"]
mod tests;
