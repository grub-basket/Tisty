use std::sync::Mutex;

use tisty_core::Task;
use tisty_core::api::tasks::view::Scope;

use crate::{Answer, Session, answers, held, summing, today};
use tisty_core::api::documents::docs;
use tisty_core::api::tasks::pace;
use tisty_core::api::tasks::standing;

#[tauri::command(async)]
pub fn search(
    session: tauri::State<'_, Mutex<Session>>,
    query: String,
    scope: Option<String>,
) -> Answer<Found> {
    let mut session = held(&session);
    session.reload()?;
    let began = std::time::Instant::now();
    let found = sought(&mut session, &query, scope.as_deref());
    slow(began.elapsed(), &found);
    Ok(found)
}

/// Measured in release: 100 000 tasks search in about 60 ms; documents add the rest.
const SLOW_SEARCH: std::time::Duration = std::time::Duration::from_millis(1_000);

fn slow(took: std::time::Duration, found: &Found) {
    if took < SLOW_SEARCH {
        return;
    }
    tisty_core::witness::note(
        tisty_core::witness::channel::WINDOW,
        "a search was slow",
        &[
            ("tasks", tisty_core::witness::Fact::Count(found.total)),
            ("docs", tisty_core::witness::Fact::Count(found.papers.len())),
            (
                "ms",
                tisty_core::witness::Fact::Count(tisty_core::opened::coarse(took)),
            ),
        ],
    );
}

fn sought(session: &mut Session, query: &str, scope: Option<&str>) -> Found {
    let scope = match scope {
        Some("open") => Scope::Open,
        Some("archived") => Scope::Archived,
        _ => Scope::Either,
    };
    let listed: std::collections::BTreeMap<String, bool> = session
        .state
        .papers()
        .filter(|one| session.state.doc_kept_by(scope, one))
        .map(|one| (one.file.clone(), session.state.held_away(one)))
        .collect();
    let root = session.paths.docs();
    let found = tisty_core::api::links::search::search(
        &session.state,
        &mut tisty_core::api::links::search::Walked {
            root: &root,
            corpus: &mut session.corpus,
        },
        &tisty_core::api::links::search::Asked {
            query,
            scope,
            order: tisty_core::api::links::search::Order::Window,
            papers_most: PAPERS_MOST,
            task_readable: &|_| true,
            doc_readable: &|id| listed.contains_key(id),
        },
    );
    let total = found.tasks.len();
    let tasks: Vec<Task> = found.tasks.into_iter().take(MOST).cloned().collect();
    let sighted = found.papers;
    let terms = tisty_core::text::terms(query);
    let papers = answers::tongues::once_each(&session.state, sighted, |one| &one.id)
        .into_iter()
        .map(|one| Paper {
            archived: listed.get(&one.id).copied().unwrap_or(false),
            id: one.id,
            title: one.title,
            line: docs::cut_around(one.line, &terms, docs::SAID_AT_MOST),
        })
        .collect();
    let wholes = answers::parts::wholes(&session.state);
    Found {
        standings: summing::standings(&session.state, today(), &tasks),
        paces: summing::paces(&wholes, today(), &tasks),
        held_up: summing::held_up(&session.paths, &session.state, &tasks),
        tasks,
        total,
        papers,
        wholes,
    }
}

const MOST: usize = 200;
const PAPERS_MOST: usize = 40;

#[derive(serde::Serialize)]
pub struct Paper {
    id: String,
    title: String,
    line: String,
    archived: bool,
}

#[derive(serde::Serialize)]
pub struct Found {
    tasks: Vec<Task>,
    papers: Vec<Paper>,
    total: usize,
    wholes: std::collections::BTreeMap<String, answers::parts::Whole>,
    standings: std::collections::BTreeMap<String, standing::Standing>,
    paces: std::collections::BTreeMap<String, pace::Paced>,
    held_up: std::collections::BTreeMap<String, bool>,
}

#[cfg(test)]
#[path = "searching_test.rs"]
mod tests;
