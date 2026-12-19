//! The guards a tool call meets before any tool runs, in the order they are registered here:
//! each lets the call pass, answers it in the tool's stead, or refuses it. The order is part of
//! what they do, and each reads the store in its own way.

use serde_json::Value;
use tisty_core::Paths;

use super::Refused;

pub(super) mod asking;
pub(super) mod kinds;

/// Lets the call pass with `None`, answers it with `Some`, or refuses it.
pub(super) type Guard = fn(&Paths, &str, &Value) -> Result<Option<Value>, Refused>;

/// Every guard, first to last: an ask is noted, AGENTS keeps its documents and folders, then the diary is left alone.
pub(super) const GUARDS: &[(&str, Guard)] = &[
    ("asked", asking::asked),
    ("agents_kept", super::agents_kept::proposed_or_left),
    ("diary", diary_left_alone),
];

/// The first guard that answers or refuses settles the call; past them all, the tool runs.
pub(super) fn ruled(paths: &Paths, name: &str, args: &Value) -> Result<Option<Value>, Refused> {
    for (_, guard) in GUARDS {
        if let Some(said) = guard(paths, name, args)? {
            return Ok(Some(said));
        }
    }
    Ok(None)
}

fn diary_left_alone(paths: &Paths, name: &str, args: &Value) -> Result<Option<Value>, Refused> {
    super::diary::left_alone(paths, name, args).map(|()| None)
}

#[cfg(test)]
#[path = "guards_test.rs"]
mod tests;
