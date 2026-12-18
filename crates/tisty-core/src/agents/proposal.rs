use super::{Card, Kind};

pub const PROPOSAL_AT_MOST: usize = 64_000;
// The card compares both texts whole up to here, and the person approves only what was shown.
pub const PROPOSAL_LINES_AT_MOST: usize = 2_000;
pub const HOOK_LINES_AT_MOST: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unfit {
    NoCard,
    Memory,
    Retargeted,
    TooLong,
    TooManyLines,
    NotWritable,
    HookFront,
    HookLines,
    HookTrigger,
    Hidden,
}

pub fn proposable(approved: &str, proposed: &str) -> Result<(), Unfit> {
    let card = Card::of(approved).ok_or(Unfit::NoCard)?;
    if card.kind == Kind::Memory {
        return Err(Unfit::Memory);
    }
    let target = |one: &Card| Card {
        trigger: None,
        ..one.clone()
    };
    match Card::of(proposed) {
        Some(now) if target(&now) == target(&card) => {}
        None if card.kind == Kind::Hook && hook_card_kept(approved, proposed) => {
            return Err(Unfit::HookTrigger);
        }
        _ => return Err(Unfit::Retargeted),
    }
    if proposed.chars().count() > PROPOSAL_AT_MOST {
        return Err(Unfit::TooLong);
    }
    let lines = |text: &str| text.lines().count();
    if lines(approved).max(lines(proposed)) > PROPOSAL_LINES_AT_MOST {
        return Err(Unfit::TooManyLines);
    }
    if card.kind == Kind::Hook {
        hook_proposable(approved, proposed)?;
    }
    super::rendered(proposed)
        .map(|_| ())
        .map_err(|_| Unfit::NotWritable)
}

// Its trigger may change by proposal, never its card: every other line of its front stays as it is.
fn hook_proposable(approved: &str, proposed: &str) -> Result<(), Unfit> {
    let (before, was, after) = super::script_split(approved).ok_or(Unfit::NotWritable)?;
    let Some((new_before, script, new_after)) = super::script_split(proposed) else {
        return Err(Unfit::HookFront);
    };
    if untriggered(before) != untriggered(new_before) || after != new_after {
        return Err(Unfit::HookFront);
    }
    if was.lines().count().max(script.lines().count()) > HOOK_LINES_AT_MOST {
        return Err(Unfit::HookLines);
    }
    let had: std::collections::HashSet<&str> = before.lines().chain(was.lines()).collect();
    if new_before
        .lines()
        .chain(script.lines())
        .any(|line| line.chars().any(hides) && !had.contains(line))
    {
        return Err(Unfit::Hidden);
    }
    Ok(())
}

fn triggering(line: &str) -> bool {
    line.split_once(':').is_some_and(|(key, _)| {
        let key = key.trim().to_ascii_lowercase();
        key.starts_with("hook-") && !line.starts_with([' ', '\t'])
    })
}

fn untriggered(front: &str) -> Vec<&str> {
    front.lines().filter(|line| !triggering(line)).collect()
}

fn hook_card_kept(approved: &str, proposed: &str) -> bool {
    match (super::script_split(approved), super::script_split(proposed)) {
        (Some((before, _, _)), Some((new_before, _, _))) => {
            untriggered(before) == untriggered(new_before)
        }
        _ => false,
    }
}

// A mark that reads as nothing or as a plain space can change what a line runs while the card shows it unchanged.
pub(super) fn hides(c: char) -> bool {
    super::invisible(c) || (c.is_control() && c != '\t') || (c.is_whitespace() && !c.is_ascii())
}

#[cfg(test)]
#[path = "proposal_test.rs"]
mod tests;
