use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::docs::{Corpus, Sighting};
use crate::model::{Task, TaskId};
use crate::state::State;
use crate::task_state::last_moved;
use crate::view::Scope;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Window,
    Agent,
}

pub struct Asked<'r> {
    pub query: &'r str,
    pub scope: Scope,
    pub order: Order,
    pub papers_most: usize,
    pub task_readable: &'r dyn Fn(&Task) -> bool,
    pub doc_readable: &'r dyn Fn(&str) -> bool,
}

pub struct Found<'a> {
    pub tasks: Vec<&'a Task>,
    pub lined: HashMap<TaskId, String>,
    pub papers: Vec<Sighting>,
    pub every_word: bool,
    pub at_least: Option<(usize, usize)>,
    pub under_half: Option<usize>,
}

impl Found<'_> {
    pub fn empty() -> Self {
        Found {
            tasks: Vec::new(),
            lined: HashMap::new(),
            papers: Vec::new(),
            every_word: true,
            at_least: None,
            under_half: None,
        }
    }
}

pub trait Pages {
    fn sightings(
        &mut self,
        query: &str,
        most: usize,
        wanted: &dyn Fn(&str) -> bool,
    ) -> Vec<Sighting>;
}

pub struct Walked<'c> {
    pub root: &'c Path,
    pub corpus: &'c mut Corpus,
}

impl Pages for Walked<'_> {
    fn sightings(
        &mut self,
        query: &str,
        most: usize,
        wanted: &dyn Fn(&str) -> bool,
    ) -> Vec<Sighting> {
        self.corpus.searching(self.root, query, most, wanted)
    }
}

pub struct Carded<'c> {
    pub root: &'c Path,
    pub cache: Option<crate::cache::Cache>,
}

impl<'c> Carded<'c> {
    pub fn open(root: &'c Path, cache_dir: &Path) -> Self {
        let cache = crate::cache::Cache::open(cache_dir).ok().flatten();
        Carded { root, cache }
    }
}

impl Pages for Carded<'_> {
    fn sightings(
        &mut self,
        query: &str,
        most: usize,
        wanted: &dyn Fn(&str) -> bool,
    ) -> Vec<Sighting> {
        crate::docs::sighted(self.root, self.cache.as_ref(), query, most, wanted)
            .unwrap_or_else(|| Corpus::default().searching(self.root, query, most, wanted))
    }
}

pub fn search<'a>(state: &'a State, pages: &mut dyn Pages, asked: &Asked<'_>) -> Found<'a> {
    match asked.order {
        Order::Window => in_window_order(state, pages, asked),
        Order::Agent => ranked(state, pages, asked),
    }
}

fn in_window_order<'a>(state: &'a State, pages: &mut dyn Pages, asked: &Asked<'_>) -> Found<'a> {
    let behind = crate::task_docs::behind(state);
    let (own, _) = state.searching(asked.query, asked.scope, usize::MAX);
    let mut tasks: Vec<&Task> = own
        .into_iter()
        .filter(|task| (asked.task_readable)(task))
        .collect();
    let mut seen: HashSet<TaskId> = tasks.iter().map(|one| one.id).collect();
    let worded = pages.sightings(asked.query, usize::MAX, &|id| behind.contains_key(id));
    let mut lined = HashMap::new();
    for one in worded {
        let Some(task) = behind.get(&one.id).and_then(|id| state.tasks.get(id)) else {
            continue;
        };
        if asked.scope.keeps(task) && (asked.task_readable)(task) && seen.insert(task.id) {
            tasks.push(task);
            lined.insert(task.id, one.line);
        }
    }
    let papers = pages.sightings(asked.query, asked.papers_most, asked.doc_readable);
    Found {
        tasks,
        lined,
        papers,
        ..Found::empty()
    }
}

struct Held {
    sighting: Sighting,
    found: usize,
    named: usize,
}

fn ranked<'a>(state: &'a State, pages: &mut dyn Pages, asked: &Asked<'_>) -> Found<'a> {
    let query = asked.query;
    let terms = crate::text::terms(query);
    let whole = gathered(
        state,
        pages,
        asked,
        &[(query.to_string(), terms.len())],
        None,
    );
    let none = whole.0.is_empty() && whole.2.is_empty();
    let ((found, lined, papers), least, cut) = match none && terms.len() > 1 {
        true => {
            let each: Vec<(String, usize)> = terms.iter().map(|one| (alone(one), 1)).collect();
            nearest(
                gathered(state, pages, asked, &each, Some(&terms)),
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
        let named = terms.len() - crate::view::unnamed(task, &terms).len();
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
    Found {
        tasks: tasks.into_iter().map(|(task, _)| task).collect(),
        lined,
        papers: papers
            .into_iter()
            .take(asked.papers_most)
            .map(|one| one.sighting)
            .collect(),
        every_word,
        at_least,
        under_half,
    }
}

fn bare_words(said: &str) -> Vec<String> {
    crate::text::folded(said)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn alone(term: &str) -> String {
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
    state: &'a State,
    pages: &mut dyn Pages,
    asked: &Asked<'_>,
    asks: &[(String, usize)],
    by_word: Option<&[String]>,
) -> Gathered<'a> {
    let keeps = asked.task_readable;
    let mut tasks: HashMap<TaskId, (&Task, usize)> = HashMap::new();
    let mut lined = HashMap::new();
    let mut papers: HashMap<String, Held> = HashMap::new();
    let behind = crate::task_docs::behind(state);
    let mut holds: HashMap<TaskId, HashSet<&String>> = HashMap::new();
    if let Some(words) = by_word {
        for task in state.tasks.values().filter(|task| keeps(task)) {
            let held = crate::view::terms_held(task, words);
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
            for task in state.searching(ask, asked.scope, usize::MAX).0 {
                if keeps(task) && counted.insert(task.id) {
                    tasks.entry(task.id).or_insert((task, 0)).1 += worth;
                }
            }
        }
        for one in pages.sightings(ask, usize::MAX, &|_| true) {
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
            if !(asked.doc_readable)(&one.id) {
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

#[cfg(test)]
#[path = "search_test.rs"]
mod tests;
