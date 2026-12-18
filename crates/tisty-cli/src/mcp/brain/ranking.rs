use tisty_core::api::documents::docs;
use tisty_core::api::tasks::view;
use tisty_core::model::{LogId, StepId, Task};
use tisty_core::{Paths, State};

// The newest note that still holds, so a decision taken back is never quoted as standing.
#[cfg(test)]
pub(super) fn newest_line(task: &Task, terms: &[String]) -> Option<(&'static str, String)> {
    newest_said(task, terms).map(|said| (said.kind, said.line))
}

/// Where a task's best line sits: the note it is in, and the step that note or line is about.
pub(super) struct Said {
    pub(super) kind: &'static str,
    pub(super) line: String,
    pub(super) note: Option<LogId>,
    pub(super) step: Option<StepId>,
}

pub(super) fn newest_said(task: &Task, terms: &[String]) -> Option<Said> {
    let unnamed = view::unnamed(task, terms);
    if unnamed.is_empty() {
        return None;
    }
    let replaced = task.replaced();
    let mut notes: Vec<&tisty_core::model::LogEntry> = task
        .log
        .iter()
        .filter(|one| !replaced.contains(&one.id))
        .collect();
    notes.sort_by_key(|one| std::cmp::Reverse(one.at));
    let said = notes
        .into_iter()
        .map(|one| ("journal", one.body.as_str(), Some(one.id), one.step))
        .chain(
            task.description
                .as_deref()
                .map(|one| ("description", one, None, None)),
        )
        .chain(
            task.steps
                .iter()
                .map(|one| ("step", one.text.as_str(), None, Some(one.id))),
        );
    let mut best: Option<(usize, Said)> = None;
    for (kind, text, note, step) in said {
        for line in text.lines().map(str::trim) {
            let saying = counted(line, &unnamed);
            let here = || Said {
                kind,
                line: line.to_string(),
                note,
                step,
            };
            if saying == unnamed.len() {
                return Some(here());
            }
            if saying > best.as_ref().map_or(0, |(most, _)| *most) {
                best = Some((saying, here()));
            }
        }
    }
    best.map(|(_, said)| said)
}

// A log grows at its end, so the last line saying the most is the newest word on it.
pub(super) fn newest_paper_line(
    paths: &Paths,
    state: &State,
    file: &str,
    terms: &[String],
    flat: Option<&str>,
) -> Option<String> {
    let body = docs::read(&paths.docs(), file).ok()?;
    let (body, names_one_unseen) = match super::super::masking::masked(state, &body) {
        Some(masked) => (masked, true),
        None => (body, false),
    };
    let mut best: Option<(usize, bool, &str)> = None;
    for line in prose(&body) {
        let saying = counted(line, terms);
        if saying == 0 {
            continue;
        }
        let standing = !line.contains("~~");
        let better = best.is_none_or(|(most, stood, _)| (saying, standing) >= (most, stood));
        if better {
            best = Some((saying, standing, line));
        }
    }
    // The core's line is already flat, so a mask could no longer find what to cover in it.
    best.map(|(_, _, line)| docs::bare(line))
        .or_else(|| flat.filter(|_| !names_one_unseen).map(str::to_string))
}

fn prose(body: &str) -> Vec<&str> {
    let mut lines = body.lines().peekable();
    if lines.peek().is_some_and(|one| one.trim_end() == "---") {
        lines.next();
        for one in lines.by_ref() {
            if one.trim_end() == "---" {
                break;
            }
        }
    }
    let mut fenced = false;
    lines
        .filter(|one| {
            let said = one.trim_start();
            if said.starts_with("```") {
                fenced = !fenced;
                return false;
            }
            !fenced && !said.starts_with('#')
        })
        .collect()
}

fn counted(line: &str, terms: &[String]) -> usize {
    let flat = tisty_core::text::folded(line);
    terms
        .iter()
        .filter(|term| flat.contains(term.as_str()))
        .count()
}
