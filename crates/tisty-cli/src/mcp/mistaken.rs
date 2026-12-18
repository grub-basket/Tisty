use serde_json::Value;
use tisty_core::api::documents::address;
use tisty_core::api::tasks::task_docs;
use tisty_core::model::{Kept, Task};
use tisty_core::{State, TaskId};

pub(super) const NAMES_A_DOCUMENT: [&str; 10] = [
    "doc",
    "docs",
    "page_of",
    "parent",
    "translation_of",
    "of",
    "after",
    "before",
    "order",
    "instead",
];

pub(super) const NAMES_A_FOLDER: [&str; 2] = ["folder", "inside"];

// The door and every tool read one value: a name without the blanks around it, an address as its id.
pub(super) fn as_the_tools_read(mut args: Value) -> Value {
    for (keys, read) in [
        (&NAMES_A_DOCUMENT[..], by_its_id as fn(&str) -> String),
        (&NAMES_A_FOLDER[..], |said: &str| said.trim().to_string()),
    ] {
        for key in keys {
            match args.get_mut(*key) {
                Some(Value::Array(many)) => many.iter_mut().for_each(|one| reread(one, read)),
                Some(one) => reread(one, read),
                None => {}
            }
        }
    }
    args
}

fn reread(said: &mut Value, read: fn(&str) -> String) {
    if let Some(text) = said.as_str() {
        *said = Value::String(read(text));
    }
}

fn by_its_id(said: &str) -> String {
    let said = said.trim();
    address::doc_asked(said)
        .or_else(|| address::doc_linked(said))
        .unwrap_or(said)
        .to_string()
}

pub(super) fn named_document<'a>(state: &'a State, said: &str) -> Option<&'a Kept> {
    state
        .docs
        .values()
        .find(|one| one.file == said && state.doc_in_sight(one))
}

pub(super) fn named_task<'a>(state: &'a State, said: &str) -> Option<&'a Task> {
    said.parse::<TaskId>()
        .ok()
        .and_then(|id| state.tasks.get(&id))
        .filter(|one| !one.folded())
}

fn paged_task<'a>(state: &'a State, said: &str) -> Option<&'a Task> {
    task_docs::behind(state)
        .get(said)
        .and_then(|id| state.tasks.get(id))
        .filter(|one| !one.folded())
}

pub(super) fn not_a_task_id(state: &State, said: &str) -> String {
    let said = address::doc_asked(said).unwrap_or(said);
    if let Some(task) = paged_task(state, said) {
        return format!(
            "{said:?} is the page of the task {:?}, and a task is named by its own id: [{}].",
            task.title, task.id
        );
    }
    match named_document(state, said) {
        Some(kept) => format!(
            "{said:?} is {}, not a task: `workspace_read` with `doc` reads it (`view: \"card\"` \
             first when it is long), and `doc_edit` writes in it.",
            a_document(kept)
        ),
        None => match tasks_titled(state, said).as_slice() {
            [] => {
                let said = super::quoting::clip(said);
                format!(
                    "{said:?} is not a task id. Use the `id` that `workspace_search` or `task_create` gave you."
                )
            }
            [one] if !one.is_open() => format!(
                "the only task titled {:?} is closed, and a title stands for a task only while it \
                 is open: name it by its id [{}].",
                super::quoting::clip(said),
                one.id
            ),
            [one] => format!(
                "{:?} is the title of the task [{}]: name it by that id.",
                super::quoting::clip(said),
                one.id
            ),
            many => format!(
                "{} tasks are titled {:?}: {}. Name one by its id.",
                many.len(),
                super::quoting::clip(said),
                listed(many.iter().map(|one| a_task_line(state, one)))
            ),
        },
    }
}

/// The tasks in sight whose title reads as `said`, accents and case aside.
pub(super) fn tasks_titled<'a>(state: &'a State, said: &str) -> Vec<&'a Task> {
    let wanted = tisty_core::text::folded(said.trim());
    state
        .tasks
        .values()
        .filter(|one| !one.folded() && tisty_core::text::folded(one.title.trim()) == wanted)
        .collect()
}

/// The person's documents in sight whose title reads as `said`, accents and case aside; a task's pages go by their file.
pub(super) fn docs_titled<'a>(state: &'a State, said: &str) -> Vec<&'a Kept> {
    let wanted = tisty_core::text::folded(said.trim());
    if wanted.is_empty() {
        return Vec::new();
    }
    state
        .papers()
        .filter(|one| state.doc_in_sight(one))
        .filter(|one| {
            one.title
                .as_deref()
                .is_some_and(|title| tisty_core::text::folded(title.trim()) == wanted)
        })
        .collect()
}

/// A read takes the archive too; a write counts only the open documents.
pub(super) fn the_one_doc_titled<'a>(
    state: &'a State,
    said: &str,
    reading: bool,
) -> Option<&'a Kept> {
    let alike: Vec<_> = docs_titled(state, said)
        .into_iter()
        .filter(|one| reading || !state.held_away(one))
        .collect();
    match alike.as_slice() {
        [one] => Some(one),
        _ => None,
    }
}

const NAMED_AT_MOST: usize = 8;

fn listed(lines: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = lines.collect();
    let more = all.len().saturating_sub(NAMED_AT_MOST);
    let mut said = all
        .into_iter()
        .take(NAMED_AT_MOST)
        .collect::<Vec<_>>()
        .join("; ");
    if more > 0 {
        said.push_str(&format!("; and {more} more"));
    }
    said
}

fn a_task_line(state: &State, task: &Task) -> String {
    let list = task
        .list
        .and_then(|id| state.lists.get(&id))
        .map_or_else(|| "the inbox".to_string(), |one| one.name.clone());
    let closed = if task.is_open() { "" } else { ", closed" };
    format!("{:?} in {list}{closed} [{}]", task.title, task.id)
}

fn a_doc_line(state: &State, kept: &Kept) -> String {
    let title = kept.title.as_deref().unwrap_or_default().trim();
    let folder = kept
        .folder
        .and_then(|id| state.folders.get(&id))
        .map_or_else(|| "no folder".to_string(), |one| one.name.clone());
    let away = if state.held_away(kept) {
        ", archived"
    } else {
        ""
    };
    format!("{title:?} in {folder}{away} [{}]", kept.file)
}

// Two or more documents share the title, or the only one is archived and the call writes.
fn titled_but_not_one(state: &State, which: &str) -> Option<String> {
    if super::ideas::reserved(which) {
        let titled = docs_titled(state, which);
        return Some(match titled.is_empty() {
            true => super::ideas::NO_SHEET_YET.to_string(),
            false => format!(
                "{} `doc: \"Ideas\"` names the sheet, not a document titled so: name {} by its id.",
                super::ideas::NO_SHEET_YET,
                listed(titled.iter().map(|one| a_doc_line(state, one)))
            ),
        });
    }
    let alike = docs_titled(state, which);
    let which = super::quoting::clip(which);
    match alike.as_slice() {
        [] => None,
        [one] if !state.held_away(one) => None,
        [one] => Some(format!(
            "the only document titled {which:?} is archived [{}], and a title stands for a \
             document in a write only while it is open: name it by its id, or unarchive it first.",
            one.file
        )),
        many => Some(format!(
            "{} documents are titled {which:?}: {}. Name one by its id.{}",
            many.len(),
            listed(many.iter().map(|one| a_doc_line(state, one))),
            match many.iter().all(|one| state.held_away(one)) {
                true => " All are archived, and a write needs an open one: unarchive it first.",
                false => "",
            }
        )),
    }
}

pub(super) fn not_a_document(state: &State, which: &str) -> Option<String> {
    named_task(state, which).map(|task| {
        let owner = task_docs::owner(state, task.id);
        let page = match task_docs::of(state, owner) {
            Some(kept) if task.is_open() && !state.shut(kept.id) => format!(
                " Its page is `{}`: the document tools read and write it by that name.",
                kept.file
            ),
            Some(kept) => format!(" Its page is `{}`, to read by that name.", kept.file),
            None => String::new(),
        };
        format!(
            "{which:?} is the task {:?}, not a document: `workspace_read` shows it, `task_note` \
             adds to its journal, and `doc_edit` with its id adds to its page (`mode: \"append\"`) \
             or folds assistant notes into one digest (`mode: \"digest_task_notes\"`).{page}",
            task.title
        )
    })
}

pub(super) fn no_document_called(state: &State, which: &str) -> String {
    not_a_document(state, which)
        .or_else(|| titled_but_not_one(state, which))
        .unwrap_or_else(|| {
        let which = super::quoting::clip(which);
        format!(
            "no document here is called {which:?}. `workspace_search` with a `query` finds one by its words."
        )
    })
}

pub(super) fn no_document_by_that_id(state: &State, which: &str) -> String {
    not_a_document(state, which)
        .or_else(|| titled_but_not_one(state, which))
        .unwrap_or_else(|| {
            let which = super::quoting::clip(which);
            format!(
                "no document here is called {which:?}. Ids are opaque, like q7ntmzbm-0001; a title \
                 stands for one only when a single document bears it. `workspace_search` gives the \
                 id beside the title of every document it finds."
            )
        })
}

pub(super) fn a_document(kept: &Kept) -> String {
    match kept.title.as_deref().map(str::trim) {
        Some(title) if !title.is_empty() => format!("the document {title:?}"),
        _ => "an untitled document".into(),
    }
}

#[cfg(test)]
#[path = "mistaken_test.rs"]
mod tests;
