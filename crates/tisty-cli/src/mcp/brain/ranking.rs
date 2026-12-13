use std::collections::{HashMap, HashSet};

use tisty_core::docs::Sighting;
use tisty_core::model::{LogId, StepId, Task, TaskId};
use tisty_core::view::Scope;
use tisty_core::{Paths, State};

use super::project::last_moved;

pub(super) struct Ranked<'a> {
    pub(super) tasks: Vec<&'a Task>,
    pub(super) lined: HashMap<TaskId, String>,
    pub(super) papers: Vec<Sighting>,
    pub(super) every_word: bool,
    /// Short of every word, how many of how many each hit holds at the least.
    pub(super) at_least: Option<(usize, usize)>,
    /// Of how many words some hits held fewer than half, when that left nothing.
    pub(super) under_half: Option<usize>,
}

struct Held {
    sighting: Sighting,
    found: usize,
    named: usize,
}

pub(super) fn ranked<'a>(
    paths: &Paths,
    state: &'a State,
    query: &str,
    scope: Scope,
    keeps: &dyn Fn(&Task) -> bool,
    paper_kept: &dyn Fn(&str) -> bool,
) -> Ranked<'a> {
    let terms = tisty_core::text::terms(query);
    let whole = gathered(
        paths,
        state,
        &[(query.to_string(), terms.len())],
        scope,
        keeps,
        paper_kept,
        None,
    );
    let none = whole.0.is_empty() && whole.2.is_empty();
    let ((found, lined, papers), least, cut) = match none && terms.len() > 1 {
        true => {
            let each: Vec<(String, usize)> = terms.iter().map(|one| (asked(one), 1)).collect();
            nearest(
                gathered(paths, state, &each, scope, keeps, paper_kept, Some(&terms)),
                terms.len(),
            )
        }
        false => (whole, 0, false),
    };
    let every_word = found.is_empty() && papers.is_empty() || !(none && terms.len() > 1);
    let at_least = (!every_word).then_some((least, terms.len()));
    let under_half = (cut && found.is_empty() && papers.is_empty()).then_some(terms.len());
    let query_words = bare_words(query);
    let exact = |title: &str| !query_words.is_empty() && bare_words(title) == query_words;
    let mut tasks: Vec<(&Task, usize)> = found.into_values().collect();
    tasks.sort_by_cached_key(|(task, found)| {
        let named = terms.len() - tisty_core::view::unnamed(task, &terms).len();
        (
            std::cmp::Reverse(*found),
            std::cmp::Reverse(named),
            std::cmp::Reverse(exact(&task.title)),
            std::cmp::Reverse(last_moved(task)),
            task.id,
        )
    });
    let written: HashMap<&str, Option<jiff::Timestamp>> = state
        .docs
        .values()
        .map(|kept| (kept.file.as_str(), kept.wrote))
        .collect();
    let mut papers: Vec<Held> = papers.into_values().collect();
    papers.sort_by_cached_key(|one| {
        let wrote = written.get(one.sighting.id.as_str()).copied().flatten();
        (
            std::cmp::Reverse(one.found),
            std::cmp::Reverse(one.named),
            std::cmp::Reverse(exact(&one.sighting.title)),
            std::cmp::Reverse(wrote),
            one.sighting.id.clone(),
        )
    });
    Ranked {
        tasks: tasks.into_iter().map(|(task, _)| task).collect(),
        lined,
        papers: papers.into_iter().map(|one| one.sighting).collect(),
        every_word,
        at_least,
        under_half,
    }
}

// Marks and emoji left out, so «🍚 Arroz árabe» is the exact title «arroz arabe» asks for.
fn bare_words(said: &str) -> Vec<String> {
    tisty_core::text::folded(said)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

// A phrase stays a phrase when it is asked alone, as it was within the whole query.
fn asked(term: &str) -> String {
    match term.contains(char::is_whitespace) {
        true => format!("\"{term}\""),
        false => term.to_string(),
    }
}

// One common word alone would bring half the store, so only what comes within a word of the best stays; from three words on, what holds fewer than half of them is noise too.
fn nearest(gathered: Gathered<'_>, words: usize) -> (Gathered<'_>, usize, bool) {
    let (mut tasks, lined, mut papers) = gathered;
    let best = tasks
        .values()
        .map(|(_, found)| *found)
        .chain(papers.values().map(|one| one.found))
        .max()
        .unwrap_or(0);
    let half = match words >= 3 {
        true => words.div_ceil(2),
        false => 1,
    };
    let least = best.saturating_sub(1).max(half);
    let before = tasks.len() + papers.len();
    tasks.retain(|_, (_, found)| *found >= least);
    papers.retain(|_, one| one.found >= least);
    let cut = tasks.len() + papers.len() < before;
    ((tasks, lined, papers), least, cut)
}

type Gathered<'a> = (
    HashMap<TaskId, (&'a Task, usize)>,
    HashMap<TaskId, String>,
    HashMap<String, Held>,
);

fn gathered<'a>(
    paths: &Paths,
    state: &'a State,
    asks: &[(String, usize)],
    scope: Scope,
    keeps: &dyn Fn(&Task) -> bool,
    paper_kept: &dyn Fn(&str) -> bool,
    by_word: Option<&[String]>,
) -> Gathered<'a> {
    let mut tasks: HashMap<TaskId, (&Task, usize)> = HashMap::new();
    let mut lined = HashMap::new();
    let mut papers: HashMap<String, Held> = HashMap::new();
    let behind = tisty_core::task_docs::behind(state);
    let mut holds: HashMap<TaskId, HashSet<&String>> = HashMap::new();
    if let Some(words) = by_word {
        for task in state.tasks.values().filter(|task| keeps(task)) {
            let held = tisty_core::view::terms_held(task, words);
            if !held.is_empty() {
                tasks.insert(task.id, (task, held.len()));
                holds.insert(task.id, held.into_iter().collect());
            }
        }
    }
    for (at, (ask, worth)) in asks.iter().enumerate() {
        let mut counted: HashSet<TaskId> = HashSet::new();
        let word = by_word.and_then(|words| words.get(at));
        if by_word.is_none() {
            for task in state.searching(ask, scope, usize::MAX).0 {
                if keeps(task) && counted.insert(task.id) {
                    tasks.entry(task.id).or_insert((task, 0)).1 += worth;
                }
            }
        }
        for one in super::search::sightings(paths, ask) {
            if let Some(id) = behind.get(&one.id) {
                let Some(task) = state.tasks.get(id).filter(|task| keeps(task)) else {
                    continue;
                };
                let held =
                    word.is_some_and(|word| holds.get(id).is_some_and(|all| all.contains(word)));
                if !held && counted.insert(*id) {
                    tasks.entry(*id).or_insert((task, 0)).1 += worth;
                    lined.entry(*id).or_insert_with(|| one.line.clone());
                }
                continue;
            }
            if !paper_kept(&one.id) {
                continue;
            }
            let named = if one.line.is_empty() { *worth } else { 0 };
            let held = papers.entry(one.id.clone()).or_insert_with(|| Held {
                sighting: one.clone(),
                found: 0,
                named: 0,
            });
            held.found += worth;
            held.named += named;
            if held.sighting.line.is_empty() {
                held.sighting.line = one.line;
            }
        }
    }
    (tasks, lined, papers)
}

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
    let unnamed = tisty_core::view::unnamed(task, terms);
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
    let body = tisty_core::docs::read(&paths.docs(), file).ok()?;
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
    best.map(|(_, _, line)| tisty_core::docs::bare(line))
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
