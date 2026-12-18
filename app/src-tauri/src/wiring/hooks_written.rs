use serde_json::Value;
use tisty_core::api::mcp::hook_table::{
    ALL, ANTIGRAVITY_BEFORE, ANTIGRAVITY_MCP, ANTIGRAVITY_WRITES, BEFORE, Entry, SHELL, SKILL,
    SKILL_MOMENTS, START, TYPED,
};

use super::running::{self, Run};
use super::{Kind, apart_here, pushed, runs, sound, windows};
use crate::wiring::hook_clients::{self, Wired};
use crate::wiring::places::Place;

struct Written {
    kinds: &'static [Kind],
    left_out: &'static [&'static str],
    old_before: bool,
    old_names: bool,
    powershell: bool,
    short_seconds: bool,
}

const FIRST: &[Kind] = &[Kind::Claude, Kind::Cursor, Kind::Gemini, Kind::Copilot];
const SIX: &[Kind] = &[
    Kind::Claude,
    Kind::Cursor,
    Kind::Gemini,
    Kind::Copilot,
    Kind::Codex,
    Kind::Antigravity,
];

const SHORT_BEFORE_SECONDS: u64 = 3;
const SHORT_TURN_SECONDS: u64 = 5;

const OLD_BEFORE: [(Kind, &str, &str); 3] = [
    (
        Kind::Cursor,
        "beforeShellExecution",
        r"\.(md|markdown|txt|rst|adoc|org)",
    ),
    (Kind::Gemini, "BeforeTool", "^write_file$"),
    (Kind::Copilot, "preToolUse", "create"),
];

// The tool names Antigravity CLI retired, as Tisty wrote them before it matched the new ones too.
const OLD_NAMES: [(Kind, &str, &str); 3] = [
    (
        Kind::Antigravity,
        ANTIGRAVITY_WRITES,
        "^(write_to_file|replace_file_content|multi_replace_file_content)$",
    ),
    (Kind::Antigravity, ANTIGRAVITY_MCP, "^mcp_tisty_"),
    (
        Kind::Antigravity,
        ANTIGRAVITY_BEFORE,
        "^(write_to_file|run_command)$",
    ),
];

const PAST: [Written; 9] = [
    Written {
        kinds: FIRST,
        left_out: &[SHELL, BEFORE, SKILL, TYPED],
        old_before: false,
        old_names: true,
        powershell: false,
        short_seconds: true,
    },
    Written {
        kinds: SIX,
        left_out: &[SHELL, SKILL, TYPED],
        old_before: true,
        old_names: true,
        powershell: true,
        short_seconds: true,
    },
    Written {
        kinds: SIX,
        left_out: &[SHELL, SKILL, TYPED],
        old_before: true,
        old_names: true,
        powershell: false,
        short_seconds: true,
    },
    Written {
        kinds: SIX,
        left_out: &[SKILL, TYPED],
        old_before: true,
        old_names: true,
        powershell: true,
        short_seconds: true,
    },
    Written {
        kinds: SIX,
        left_out: &[SKILL, TYPED],
        old_before: true,
        old_names: true,
        powershell: false,
        short_seconds: true,
    },
    Written {
        kinds: &ALL,
        left_out: &[SKILL, TYPED],
        old_before: false,
        old_names: true,
        powershell: false,
        short_seconds: true,
    },
    Written {
        kinds: &[Kind::Claude],
        left_out: &[SKILL, TYPED],
        old_before: false,
        old_names: true,
        powershell: false,
        short_seconds: false,
    },
    Written {
        kinds: &[Kind::Antigravity],
        left_out: &[],
        old_before: false,
        old_names: true,
        powershell: false,
        short_seconds: false,
    },
    // Copilot CLI counted its skill tool before it counted a skill typed by hand.
    Written {
        kinds: &[Kind::Copilot],
        left_out: &[TYPED],
        old_before: false,
        old_names: false,
        powershell: false,
        short_seconds: false,
    },
];

const NOW: Written = Written {
    kinds: &[],
    left_out: &[],
    old_before: false,
    old_names: false,
    powershell: false,
    short_seconds: false,
};

const QUIET: Written = Written {
    kinds: &[],
    left_out: &SKILL_MOMENTS,
    old_before: false,
    old_names: false,
    powershell: false,
    short_seconds: false,
};

type Laid = Vec<(&'static str, Value)>;

fn now(kind: Kind, text: &str, skill_use: bool) -> &'static Written {
    match skill_use && super::skills_fit(kind, text) {
        true => &NOW,
        false => &QUIET,
    }
}

pub(super) fn behind(kind: Kind, text: &str, place: &Place, skill_use: bool) -> bool {
    let Some(found) = found(kind, text) else {
        return false;
    };
    if found.is_empty() || counted_alike(&found, &laid(kind, place, now(kind, text, skill_use))) {
        return false;
    }
    let past = PAST.iter().filter(|one| one.kinds.contains(&kind));
    [&NOW, &QUIET]
        .into_iter()
        .chain(past)
        .any(|one| alike(&found, &laid(kind, place, one)))
}

pub(super) fn refreshed(kind: Kind, text: &str, place: &Place, skill_use: bool) -> Option<String> {
    if !behind(kind, text, place, skill_use) || apart_here(kind, text, place) {
        return None;
    }
    let wanted = laid(kind, place, now(kind, text, skill_use));
    let mut now = text.to_string();
    while let Some(run) = spare(kind, &now, &wanted) {
        let cut = running::taken_out(&now, &run).filter(|cut| *cut != now)?;
        now = cut;
    }
    let held = found(kind, &now)?;
    let missing: Laid = wanted
        .iter()
        .filter(|one| !held.contains(one))
        .cloned()
        .collect();
    let now = pushed(now, kind.root(), missing)?;
    let settled = found(kind, &now).is_some_and(|all| counted_alike(&all, &wanted));
    (settled && sound(kind, text, &now)).then_some(now)
}

fn spare(kind: Kind, text: &str, wanted: &Laid) -> Option<Run> {
    let mut kept: Laid = Vec::new();
    runs(kind, text).into_iter().find(|run| {
        let Some(one) = read(run, text) else {
            return false;
        };
        let spare = !wanted.contains(&one) || kept.contains(&one);
        kept.push(one);
        spare
    })
}

fn read(run: &Run, text: &str) -> Option<(&'static str, Value)> {
    let standing = run.standing(text)?;
    Some((run.event, serde_json::from_str(standing).ok()?))
}

fn found(kind: Kind, text: &str) -> Option<Laid> {
    runs(kind, text).iter().map(|run| read(run, text)).collect()
}

fn laid(kind: Kind, place: &Place, written: &Written) -> Laid {
    kind.table()
        .iter()
        .filter(|entry| !written.left_out.contains(&entry.moment))
        .map(|entry| {
            let entry = Entry {
                matcher: matcher(kind, *entry, written),
                ..*entry
            };
            let seconds = match (written.short_seconds, entry.moment) {
                (false, _) | (_, START) => entry.seconds(),
                (true, BEFORE) => SHORT_BEFORE_SECONDS,
                (true, _) => SHORT_TURN_SECONDS,
            };
            let run = hook_clients::run(kind, place, entry, seconds);
            let run = spoken(kind, place, run, written);
            (entry.event, kind.held(entry, run))
        })
        .collect()
}

fn matcher(kind: Kind, entry: Entry, written: &Written) -> Option<&'static str> {
    let old = OLD_BEFORE
        .iter()
        .find(|(of, event, _)| *of == kind && *event == entry.event)
        .filter(|_| written.old_before && entry.moment == BEFORE);
    let matcher = old.map_or(entry.matcher, |(_, _, matcher)| Some(*matcher));
    let renamed = OLD_NAMES
        .iter()
        .find(|(of, now, _)| *of == kind && matcher == Some(*now))
        .filter(|_| written.old_names);
    renamed.map_or(matcher, |(_, _, was)| Some(*was))
}

fn spoken(kind: Kind, place: &Place, mut run: Value, written: &Written) -> Value {
    if !(written.powershell && kind == Kind::Antigravity && windows(place)) {
        return run;
    }
    let quoted = kind.quoted(place);
    let before = format!("& '{}'", place.command.replace('\'', "''"));
    if let Some(Value::String(said)) = run.get_mut("command")
        && let Some(rest) = said.strip_prefix(&quoted)
    {
        *said = format!("{before}{rest}");
    }
    run
}

fn alike(found: &Laid, written: &Laid) -> bool {
    found.iter().all(|one| written.contains(one)) && written.iter().all(|one| found.contains(one))
}

fn counted_alike(found: &Laid, written: &Laid) -> bool {
    let count = |all: &Laid, one: &(&str, Value)| all.iter().filter(|it| *it == one).count();
    found.len() == written.len()
        && found
            .iter()
            .all(|one| count(found, one) == count(written, one))
}

#[cfg(test)]
#[path = "hooks_written_test.rs"]
mod tests;
