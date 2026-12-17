use crate::event::{DeviceId, Op};
use crate::{Named, State};
use tisty_platform::{Current, Facts, Identity};

pub const AT_MOST: usize = 64;

// Read once per run: a window asks after every round, and on a Mac that is a process each time.
pub fn here() -> Option<Named> {
    static ONCE: std::sync::OnceLock<Option<Named>> = std::sync::OnceLock::new();
    ONCE.get_or_init(|| {
        let name = cleaned(&Current.computer_name()?);
        (!name.is_empty()).then(|| Named {
            name,
            os: Some(SYSTEM.to_string()),
        })
    })
    .clone()
}

pub fn chosen(given: Option<&str>) -> Option<Named> {
    given
        .map(cleaned)
        .filter(|name| !name.is_empty())
        .map(|name| Named {
            name,
            os: Some(SYSTEM.to_string()),
        })
        .or_else(here)
}

// A phone has no name of its own to read: it says the one the others already show for it, so they learn its system.
pub fn or_nicknamed(who: &DeviceId, now: Option<Named>) -> Named {
    now.unwrap_or_else(|| Named {
        name: crate::config::nicknamed(&who.0),
        os: Some(SYSTEM.to_string()),
    })
}

/// One shape for a name wherever it is read, or a long one would never match what was kept.
pub fn cleaned(said: &str) -> String {
    crate::text::plainly(said.trim())
        .chars()
        .take(AT_MOST)
        .collect::<String>()
        .trim()
        .to_string()
}

/// What to write so the others learn this machine's name, when they do not know it yet.
pub fn told(state: &State, who: &DeviceId, now: Option<Named>) -> Option<Op> {
    let now = now?;
    (state.named.get(who) != Some(&now)).then(|| Op::DeviceNamed {
        d: who.clone(),
        name: now.name,
        os: now.os,
    })
}

const SYSTEM: &str = Current::NAME;

#[cfg(test)]
#[path = "called_test.rs"]
mod tests;
