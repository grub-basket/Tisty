pub(super) mod alike;
pub(super) mod compacting;
pub(super) mod editing;
pub(super) mod filing;
pub(super) mod flagging;
pub(super) mod highlights;
pub(super) mod importing;
pub(super) mod in_tables;
pub(super) mod listing;
pub(super) mod outward;
pub(super) mod paging;
pub(super) mod reading;
pub(super) mod tabling;
pub(super) mod task_pages;
pub(super) mod tongues;
pub(super) mod versions;
pub(super) mod writing;

use serde_json::{Value, json};
use tisty_core::{Paths, State, Store};

use super::Refused;
use super::asked::text;
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::links::links;
use tisty_core::api::links::refs;
use tisty_core::api::mcp::agent;
use tisty_core::api::tasks::task_docs;

pub(super) const FOLDERS_AT_MOST: usize = 64;

pub(super) const PRINT_SHORTEST: usize = 12;

pub(super) fn same_print(said: &str, now: &str) -> bool {
    let said = said.trim();
    said == now
        || (said.len() >= PRINT_SHORTEST
            && said.len() < now.len()
            && said.bytes().all(|one| one.is_ascii_hexdigit())
            && now.starts_with(&said.to_ascii_lowercase()))
}

pub(super) fn widened_print(paths: &Paths, which: &str, said: &str) -> String {
    let said = said.trim();
    let now = docs::read(&paths.docs(), which)
        .map(|body| attach::printed(body.as_bytes()))
        .unwrap_or_default();
    match same_print(said, &now) {
        true => now,
        false => said.to_string(),
    }
}

// Saying nothing is there outside the reachable folders would tell what exists anywhere on the disk.
pub(super) fn nothing_there(asked: &std::path::Path) -> bool {
    if asked.exists() {
        return false;
    }
    let roots = agent::reachable();
    asked
        .ancestors()
        .skip(1)
        .filter(|up| !up.as_os_str().is_empty())
        .find_map(|up| up.canonicalize().ok())
        .is_some_and(|up| roots.iter().any(|root| up.starts_with(root)))
}

pub(super) fn plain_path(at: &std::path::Path) -> String {
    let shown = at.display().to_string();
    match shown.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => shown
            .strip_prefix(r"\\?\")
            .map_or(shown.clone(), str::to_string),
    }
}

// A put-away document is the person's to bring back, and a second one on its subject would drift.
pub(super) fn put_away(state: &State, kept: &tisty_core::model::Kept, named: &str) -> Refused {
    Refused::Tool(format!(
        "{named} is put away, so nothing was written. If it should change, tell the person: {}. \
         If its subject moved on, ask `workspace_search` for the document that covers it now and \
         write there.",
        brought_back(state, kept)
    ))
}

pub(super) fn not_a_page_while_away(
    state: &State,
    kept: &tisty_core::model::Kept,
    named: &str,
) -> Refused {
    Refused::Tool(format!(
        "{named} is put away, and as a page it would leave the archive with no way back, so \
         nothing was moved. If it should become a page, tell the person: {}.",
        brought_back(state, kept)
    ))
}

fn brought_back(state: &State, kept: &tisty_core::model::Kept) -> String {
    if state.closed_with_its_task(kept) {
        return "it is the page of a closed task, which they reopen if the work came back".into();
    }
    match (state.held_by_another(kept), kept.archived) {
        (true, true) => format!(
            "they bring back {} and then this document, from the window",
            super::holder(state, kept)
        ),
        (true, false) => format!(
            "they bring back {}, from the window",
            super::holder(state, kept)
        ),
        (false, _) => {
            "they bring it back, or ask you to with `doc_annotate` (`action: \"unarchive\"`)".into()
        }
    }
}

pub(super) fn still_arriving(state: &State, which: &str) -> Refused {
    Refused::Missing(format!(
        "{} is named in the log but its text is not on this machine yet. It may still be \
         arriving from another one.",
        super::doc_named(state, which)
    ))
}

pub(super) fn reachable_or(
    paths: &Paths,
    said: &str,
    asked: &std::path::Path,
    doing: &str,
) -> Result<std::path::PathBuf, Refused> {
    agent::may_reach(asked, paths).map_err(|_| {
        if nothing_there(asked) {
            return Refused::Tool(format!(
                "nothing is at {said:?}, so nothing was done. Check the name and the folder: \
                 the folder it would be in is one an assistant may reach."
            ));
        }
        Refused::Tool(format!(
            "{said:?} is not somewhere an assistant may {doing}. Those are the person's {} \
             folders, and the temporary folder.",
            agent::reachable()
                .iter()
                .skip(1)
                .filter_map(|one| one
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned()))
                .collect::<Vec<_>>()
                .join(", ")
        ))
    })
}

pub(super) fn pointed_at(paths: &Paths, state: &State, which: &str) -> Vec<String> {
    pointed_from(paths, state, which, super::brain::base(paths).as_ref())
}

pub(super) fn pointed_from(
    paths: &Paths,
    state: &State,
    which: &str,
    base: Option<&links::Brain>,
) -> Vec<String> {
    let citing = base.and_then(|base| base.pointing_at(which).ok().flatten());
    match citing {
        Some(citing) => linked_from(state, which, citing),
        None => walked_to(paths, state, which),
    }
}

// A task's links live on its page, which is where the person would see one left hanging.
fn linked_from(state: &State, which: &str, citing: Vec<links::Citing>) -> Vec<String> {
    let by_file: std::collections::HashMap<&str, &tisty_core::model::Kept> = state
        .docs
        .values()
        .map(|kept| (kept.file.as_str(), kept))
        .collect();
    let mut found: Vec<String> = citing
        .into_iter()
        .filter_map(|one| {
            let kept = match one.id.parse::<tisty_core::TaskId>() {
                Ok(task) if one.kind == "task" => {
                    let owner = task_docs::owner(state, task);
                    task_docs::of(state, owner)?
                }
                _ => by_file.get(one.id.as_str()).copied()?,
            };
            (kept.file != which && state.doc_in_sight(kept)).then(|| kept.file.clone())
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

// Without the base the only way is to look: a link left hanging says nothing about being broken.
fn walked_to(paths: &Paths, state: &State, which: &str) -> Vec<String> {
    let named: Vec<String> = state
        .docs
        .values()
        .filter(|one| one.file != which && state.doc_in_sight(one))
        .map(|one| one.file.clone())
        .collect();
    // Only a body with a link or a picture in it can be pointing anywhere, and the cards say
    // which those are without reading one byte of the rest.
    let held = tisty_core::cache::Cache::open(paths.cache()).ok().flatten();
    let cards = docs::cards_of(&paths.docs(), held.as_ref(), &named);
    let mut found: Vec<String> = named
        .into_iter()
        .filter(|one| {
            cards
                .get(one)
                .is_none_or(|card| card.links > 0 || card.pictures > 0)
        })
        .filter(|one| {
            // Pointing at a document is any reference to it, card or mention alike: this answers
            // what would be left hanging, not what reads it as a chapter.
            docs::read(&paths.docs(), one)
                .map(|body| {
                    refs::extract(&body)
                        .iter()
                        .filter_map(|one| refs::doc_aimed(&one.target))
                        .any(|(at, _)| at == which)
                })
                .unwrap_or(false)
        })
        .collect();
    found.sort();
    found
}

pub(super) fn many_docs(args: &Value, what: &str) -> Result<(Vec<String>, bool), Refused> {
    match args.get("doc") {
        Some(Value::Array(many)) => {
            if many.is_empty() {
                return Err(Refused::Tool(format!(
                    "`docs` came as an empty list, so there is nothing to {what}. Send one name, or several."
                )));
            }
            let mut named = Vec::new();
            for one in many {
                match one.as_str().map(str::trim).filter(|said| !said.is_empty()) {
                    Some(said) => named.push(said.to_string()),
                    None => {
                        return Err(Refused::Tool(format!(
                            "{one} is not a document name, and a list is taken whole or not at all, so nothing moved. `workspace_search` gives the names."
                        )));
                    }
                }
            }
            let mut once: Vec<String> = Vec::with_capacity(named.len());
            for one in named {
                if !once.contains(&one) {
                    once.push(one);
                }
            }
            Ok((once, true))
        }
        _ => match text(args, "doc") {
            Some(one) => Ok((vec![one], false)),
            None => Err(Refused::Tool(format!(
                "to {what} a document, name it in `docs`."
            ))),
        },
    }
}

pub(super) fn said_docs(many: &[String], listed: bool) -> Value {
    match listed {
        true => json!(many),
        false => json!(many.first().cloned().unwrap_or_default()),
    }
}

// A page that took a new heading shows it where its document lists it, and the agent is told.
pub(super) fn named_anew(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    page: &str,
    whole: &str,
) -> String {
    let title = docs::titled(whole);
    let Some(up) = docs::book_to_relabel(state, page, &title) else {
        return String::new();
    };
    let Ok(Some(now)) = docs::relabel_page(
        &paths.docs(),
        &crate::mcp::writing(paths),
        &up.file,
        page,
        &title,
    ) else {
        return String::new();
    };
    let unsettled = match super::retold(state, store, &up.file, &now) {
        Ok(()) => "",
        Err(_) => " That document's record settles the next time it is written or opened.",
    };
    format!(
        " Its line in {:?} now shows the new title, so a print you hold of that one is old.{unsettled}",
        docs::titled(&now)
    )
}

const WRITES_DOCUMENTS: [&str; 6] = [
    "doc_create",
    "doc_edit",
    "doc_edit_table",
    "doc_organize",
    "doc_annotate",
    "file_transfer",
];

// A task's page is written like a document, but it ends, moves and holds files as its task does.
pub(super) fn not_a_task_s_words(name: &str, args: &Value) -> Result<(), Refused> {
    if !WRITES_DOCUMENTS.contains(&name) || task_pages::page_named(name, args).is_some() {
        return Ok(());
    }
    let named = ["doc", "docs", "page_of", "parent"]
        .iter()
        .filter_map(|key| args.get(*key))
        .flat_map(|one| match one {
            Value::Array(all) => all.iter().filter_map(Value::as_str).collect::<Vec<_>>(),
            other => other.as_str().into_iter().collect(),
        })
        .map(str::trim)
        .find(|file| task_docs::task_of_file(file).is_some());
    let exporting =
        name == "file_transfer" && args.get("action").and_then(Value::as_str) == Some("export_doc");
    if exporting && args.get("task").is_some() {
        return Ok(());
    }
    match named {
        Some(file) if exporting => Err(Refused::Tool(format!(
            "{file} is a task's page: `file_transfer` (`action: \"export_doc\"`) takes its task's id as `task`, and copies the page out with the files on its notes."
        ))),
        Some(file) => Err(Refused::Tool(format!(
            "{file} is a task's page: write it with `doc_edit` or `doc_edit_table` by its own name. It is no document to put away, mark, file or hang as a page: the task ends with `task_resolve`, moves with `task_update`, and keeps files with `file_transfer` (`action: \"attach\"`) and the task's id."
        ))),
        None => Ok(()),
    }
}
