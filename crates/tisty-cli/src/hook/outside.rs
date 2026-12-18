use std::path::{Component, Path, PathBuf};
use tisty_platform::{Current, Facts};

use tisty_core::api::syncing::agents::{Told, guarded_folders, told_here};

const PROSE: [&str; 6] = ["md", "markdown", "txt", "rst", "adoc", "org"];
const BARE: [&str; 6] = ["handoff", "notes", "todo", "plan", "prompt", "brief"];
const PROSE_WHEN_HANDED_OVER: [&str; 3] = ["html", "htm", "csv"];
const HANDED_OVER: [&str; 3] = ["handoff", "brief", "prompt"];
const READ_BY_PROGRAMS: [&str; 9] = [
    "agents.md",
    "claude.md",
    "gemini.md",
    "skill.md",
    "memory.md",
    "cmakelists.txt",
    "robots.txt",
    "llms.txt",
    "constraints.txt",
];
const STARTS_READ_BY_PROGRAMS: [&str; 4] = ["readme", "license", "changelog", "requirements"];
const SET_APART: [&str; 10] = [
    "tmp",
    "temp",
    "node_modules",
    "target",
    "vendor",
    "site-packages",
    "appdata",
    "programdata",
    "program files",
    "program files (x86)",
];
const SYSTEM: [&str; 6] = ["/etc", "/usr", "/var", "/opt", "/private", "/Library"];
// Notes one session leaves for another are read later, so no folder above them sets them apart.
const LEFT_BETWEEN_SESSIONS: &str = "side-session-notes";
const PR_BODY_STARTS: [&str; 1] = ["pr-"];
const PR_BODY_ENDS: [&str; 3] = ["-body.md", ".pr.md", "-title.txt"];
const HELD_BY: [&str; 18] = [
    ".git",
    ".hg",
    ".svn",
    ".jj",
    ".obsidian",
    ".logseq",
    "package.json",
    "Cargo.toml",
    "pyproject.toml",
    "setup.py",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "composer.json",
    "Gemfile",
    "CMakeLists.txt",
    "Makefile",
];
const VERSIONED: [&str; 4] = [".git", ".hg", ".svn", ".jj"];
const ABOVE_AT_MOST: usize = 40;
const HOMES: [&str; 6] = [
    "~",
    "$home",
    "${home}",
    "$env:userprofile",
    "${env:userprofile}",
    "%userprofile%",
];

pub struct Here {
    pub home: Option<PathBuf>,
    pub temp: PathBuf,
}

impl Here {
    pub fn now() -> Self {
        Self {
            home: std::env::home_dir(),
            temp: std::env::temp_dir(),
        }
    }

    pub fn left_outside(&self, said: &str, cwd: &str) -> Option<PathBuf> {
        let at = prose_at(said, cwd)?;
        if at.symlink_metadata().is_ok() {
            return None;
        }
        let folder = at.parent()?;
        let claimed = pr_body(&at) || self.set_apart(folder) || self.held(folder);
        (!claimed).then_some(at)
    }

    pub fn is_project_work(&self, said: &str, cwd: &str) -> bool {
        let said = said.trim();
        if said.is_empty() {
            return true;
        }
        let whole = native(said).is_some_and(|it| Path::new(&it).is_absolute());
        let said = match whole {
            true => Some(said.to_string()),
            false => self.filled(said),
        };
        let Some(folder) = said
            .and_then(|said| placed(&said, cwd))
            .and_then(|at| at.parent().map(Path::to_path_buf))
        else {
            return true;
        };
        if under(&folder, &self.temp) {
            return false;
        }
        match self.home.as_deref().filter(|home| dotted(home, &folder)) {
            Some(home) => !agents_own(home, &folder) && self.held_by(&folder, &VERSIONED),
            None => self.held(&folder),
        }
    }

    pub fn left_outside_in_shell(&self, said: &str, cwd: &str) -> Option<PathBuf> {
        let (said, cwd) = self.in_shell(said, cwd)?;
        self.left_outside(&said, &cwd)
    }

    pub fn may_leave(&self, said: &str, cwd: &str) -> bool {
        prose_at(said, cwd).is_some()
    }

    pub fn may_leave_in_shell(&self, said: &str, cwd: &str) -> bool {
        self.in_shell(said, cwd)
            .is_some_and(|(said, cwd)| self.may_leave(&said, &cwd))
    }

    fn in_shell(&self, said: &str, cwd: &str) -> Option<(String, String)> {
        let cwd = match cwd {
            "~" => self.home.as_ref()?.to_string_lossy().into_owned(),
            _ if cwd.starts_with("~/") || cwd.starts_with("~\\") => self.filled(cwd)?,
            _ => cwd.to_string(),
        };
        Some((self.filled(said)?, cwd))
    }

    pub fn is_folder_in_shell(&self, said: &str, cwd: &str) -> bool {
        let homed = HOMES.iter().any(|one| said.eq_ignore_ascii_case(one));
        homed
            || said.ends_with(['/', '\\'])
            || self
                .in_shell(said, cwd)
                .and_then(|(said, cwd)| placed(&said, &cwd))
                .is_some_and(|at| at.is_dir())
    }

    pub fn at_in_shell(&self, said: &str, cwd: &str) -> Option<PathBuf> {
        let (said, cwd) = self.in_shell(said, cwd)?;
        placed(&said, &cwd)
    }

    pub fn at(&self, said: &str, cwd: &str) -> Option<PathBuf> {
        placed(&self.filled(said)?, cwd)
    }

    fn filled(&self, said: &str) -> Option<String> {
        let under_home = HOMES.iter().find_map(|one| {
            let (start, rest) = said.split_at_checked(one.len())?;
            (start.eq_ignore_ascii_case(one) && rest.starts_with(['/', '\\'])).then_some(rest)
        });
        if under_home
            .unwrap_or(said)
            .contains(['$', '%', '`', '*', '?', '~'])
        {
            return None;
        }
        Some(match under_home {
            Some(rest) => format!("{}{rest}", self.home.as_ref()?.display()),
            None => said.to_string(),
        })
    }

    fn set_apart(&self, folder: &Path) -> bool {
        self.set_apart_with(folder, Current::HOME_SET_APART)
    }

    fn set_apart_with(&self, folder: &Path, home_set_apart: &[&str]) -> bool {
        if folder.starts_with(&self.temp) {
            return true;
        }
        if names(folder).any(|one| one == LEFT_BETWEEN_SESSIONS) {
            return false;
        }
        let systems_own = |home: &PathBuf| {
            home_set_apart
                .iter()
                .any(|one| folder.starts_with(home.join(one)))
        };
        SYSTEM.iter().any(|one| folder.starts_with(one))
            || self.home.as_ref().is_some_and(systems_own)
            || names(folder).any(|one| one.starts_with('.') || SET_APART.contains(&one.as_str()))
    }

    // The person's own folder and the disk's root hold everything, so what they carry claims nothing.
    fn held(&self, folder: &Path) -> bool {
        self.held_by(folder, &HELD_BY)
    }

    fn held_by(&self, folder: &Path, by: &[&str]) -> bool {
        folder
            .ancestors()
            .take(ABOVE_AT_MOST)
            .take_while(|one| !self.is_home(one) && one.parent().is_some())
            .any(|one| by.iter().any(|name| one.join(name).exists()))
    }

    fn is_home(&self, folder: &Path) -> bool {
        self.home
            .as_deref()
            .is_some_and(|home| match Current::PATHS_FOLD_CASE {
                true => names(home).eq(names(folder)),
                false => home == folder,
            })
    }
}

fn dotted(home: &Path, folder: &Path) -> bool {
    let (home, folder) = (keyed(home), keyed(folder));
    folder.len() > home.len() && folder.starts_with(&home) && folder[home.len()].starts_with('.')
}

fn agents_own(home: &Path, folder: &Path) -> bool {
    let usual = guarded_folders(home, &Told::new());
    let moved = guarded_folders(home, &told_here());
    usual.iter().chain(&moved).any(|one| under(folder, one))
}

fn pr_body(at: &Path) -> bool {
    at.file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .is_some_and(|name| {
            PR_BODY_STARTS.iter().any(|one| name.starts_with(one))
                || PR_BODY_ENDS.iter().any(|one| name.ends_with(one))
        })
}

fn names(folder: &Path) -> impl Iterator<Item = String> {
    folder.components().filter_map(|one| match one {
        Component::Normal(name) => Some(name.to_string_lossy().to_lowercase()),
        _ => None,
    })
}

fn keyed(path: &Path) -> Vec<String> {
    path.components()
        .map(|one| one.as_os_str().to_string_lossy())
        .map(|one| match Current::PATHS_FOLD_CASE {
            true => one.to_lowercase(),
            false => one.into_owned(),
        })
        .collect()
}

fn under(folder: &Path, root: &Path) -> bool {
    keyed(folder).starts_with(&keyed(root))
}

fn is_prose(at: &Path) -> bool {
    let lower = |it: &std::ffi::OsStr| it.to_string_lossy().to_lowercase();
    let Some(name) = at.file_name().map(lower) else {
        return false;
    };
    let for_programs = READ_BY_PROGRAMS.contains(&name.as_str())
        || STARTS_READ_BY_PROGRAMS
            .iter()
            .any(|one| name.starts_with(one));
    let prose = match at.extension().map(lower) {
        Some(extension) if PROSE_WHEN_HANDED_OVER.contains(&extension.as_str()) => {
            is_handed_over(at)
        }
        Some(extension) => PROSE.contains(&extension.as_str()),
        None => BARE.contains(&name.as_str()),
    };
    prose && !for_programs
}

pub fn is_handed_over(at: &Path) -> bool {
    let Some(stem) = at.file_stem().map(|it| it.to_string_lossy().to_lowercase()) else {
        return false;
    };
    stem.split(|it: char| !it.is_alphabetic())
        .map(|word| word.strip_suffix('s').unwrap_or(word))
        .any(|word| HANDED_OVER.contains(&word))
}

fn prose_at(said: &str, cwd: &str) -> Option<PathBuf> {
    placed(said, cwd).filter(|at| is_prose(at))
}

fn placed(said: &str, cwd: &str) -> Option<PathBuf> {
    let at = PathBuf::from(native(said)?);
    let at = match at.is_absolute() {
        true => at,
        false => {
            let from = PathBuf::from(native(cwd)?);
            from.is_absolute().then(|| from.join(at))?
        }
    };
    let mut plain = PathBuf::new();
    for one in at.components() {
        match one {
            Component::CurDir => {}
            Component::ParentDir => {
                plain.pop();
            }
            one => plain.push(one),
        }
    }
    Some(plain)
}

// A network path could hold the turn up, and one of another system cannot be told from here.
fn native(said: &str) -> Option<String> {
    if !Current::BACKSLASH_PATHS {
        return Some(said.to_string());
    }
    let plain = said.replace('\\', "/");
    if plain.starts_with("//") {
        return None;
    }
    let Some(rooted) = plain.strip_prefix('/') else {
        return Some(plain);
    };
    let mut left = rooted.strip_prefix("mnt/").unwrap_or(rooted).chars();
    let disk = left.next().filter(char::is_ascii_alphabetic)?;
    let rest = left.as_str().strip_prefix(':').unwrap_or(left.as_str());
    rest.starts_with('/').then(|| format!("{disk}:{rest}"))
}

pub fn depends_on_where_it_runs(said: &str) -> bool {
    let homed = HOMES.iter().any(|one| {
        said.split_at_checked(one.len())
            .is_some_and(|(start, _)| start.eq_ignore_ascii_case(one))
    });
    !homed && native(said).is_some_and(|it| !Path::new(&it).is_absolute())
}

#[cfg(test)]
#[path = "outside_test.rs"]
mod tests;
