use std::path::Path;
use tisty_platform::{Current, Facts};

pub(crate) use tisty_core::api::mcp::local_git::{common, root_of};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Places {
    pub folder: Option<String>,
    pub project: Option<String>,
}

pub fn of(cwd: &str) -> Places {
    let cwd = cwd.trim();
    if cwd.is_empty() {
        return Places::default();
    }
    let Some(root) = root_of(Path::new(cwd)) else {
        return Places::default();
    };
    let project = common(&root).unwrap_or_else(|| root.join(".git"));
    Places {
        folder: Some(key("folder", &root)),
        project: Some(key("project", &project)),
    }
}

fn key(kind: &str, at: &Path) -> String {
    let at = std::fs::canonicalize(at).unwrap_or_else(|_| at.to_path_buf());
    let said = at.to_string_lossy().replace('\\', "/");
    let said = match Current::PATHS_FOLD_CASE {
        true => said.to_lowercase(),
        false => said,
    };
    format!("{kind}-{:016x}", printed(said.trim_end_matches('/')))
}

fn printed(said: &str) -> u64 {
    said.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
#[path = "places_test.rs"]
mod tests;
