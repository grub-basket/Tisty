use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use tisty_core::model::{Kept, TaskId};
use tisty_core::{Paths, State, Task};
use tisty_markdown::named::{Named, spots};
use tisty_markdown::refs::{DOC, TASK, doc_aimed, labelled, link_spots};

use super::referencing::Known;
use tisty_core::api::documents::docs;
use tisty_core::api::syncing::agents;
use tisty_core::api::tasks::task_docs;

const SAID_SHOWN: usize = 3;
const LISTED: usize = 10;
const NESTED: [&str; 2] = ["tasks", "parts"];
const SECTION: char = '§';
const CLOSING: [char; 3] = ['"', '»', '”'];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Node {
    Task(TaskId),
    Doc(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece {
    Description,
    Journal,
    Body,
}

struct Mention {
    node: Node,
    card: bool,
    quoted: bool,
    piece: Piece,
    after: String,
}

pub(super) struct Before {
    holder: Option<Node>,
    named: BTreeSet<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Back {
    task: TaskId,
    task_title: String,
    doc: String,
    doc_title: String,
    under: Option<String>,
    from_task: bool,
}

pub(super) fn before(paths: &Paths, tool: &str, sent: &Value, field: &str) -> Option<Before> {
    if !aims(sent, field) {
        return None;
    }
    let seen = Seen::of(paths)?;
    let holder = holder_of(&seen.state, tool, sent);
    let named = holder
        .as_ref()
        .map(|one| seen.names(one))
        .unwrap_or_default();
    Some(Before { holder, named })
}

pub(super) fn after(paths: &Paths, tool: &str, answer: &Value, before: Before) -> Vec<Back> {
    let Some(seen) = Seen::of(paths) else {
        return Vec::new();
    };
    let holders = match &before.holder {
        Some(one) => vec![one.clone()],
        None => made(tool, answer),
    };
    let mut backs: Vec<Back> = Vec::new();
    for holder in holders {
        for named in seen.written(&holder) {
            if before.named.contains(&named.node) || in_passing(&holder, &named) {
                continue;
            }
            let Some(back) = seen.owed(&holder, &named) else {
                continue;
            };
            if !backs
                .iter()
                .any(|had| had.task == back.task && had.doc == back.doc)
            {
                backs.push(back);
            }
        }
    }
    if before.holder.is_none() {
        seen.parts_along(&mut backs);
    }
    backs
}

fn in_passing(holder: &Node, named: &Mention) -> bool {
    match holder {
        Node::Task(_) => named.piece != Piece::Description && !named.card,
        Node::Doc(_) => !named.card,
    }
}

struct Seen<'a> {
    paths: &'a Paths,
    state: State,
    known: Known,
    ties: RefCell<BTreeMap<Node, BTreeSet<Node>>>,
}

impl<'a> Seen<'a> {
    fn of(paths: &'a Paths) -> Option<Self> {
        let state = super::referencing::seen(paths)?;
        let known = Known::of(&state);
        Some(Self {
            paths,
            state,
            known,
            ties: RefCell::default(),
        })
    }

    fn owed(&self, holder: &Node, named: &Mention) -> Option<Back> {
        let (task, kept, from_task) = match (holder, &named.node) {
            (Node::Task(task), Node::Doc(file)) => (*task, file, true),
            (Node::Doc(file), Node::Task(task)) => (*task, file, false),
            _ => return None,
        };
        let named_task = self
            .state
            .tasks
            .get(&task)
            .filter(|one| !one.folded() && (from_task || one.is_open()))?;
        let kept = writable(&self.state, kept)?;
        let (target, back_to) = match from_task {
            true => (Node::Doc(kept.file.clone()), Node::Task(task)),
            false => (Node::Task(task), Node::Doc(kept.file.clone())),
        };
        if self.ties_of(&target).contains(&back_to) {
            return None;
        }
        let under = from_task
            .then(|| self.section(kept, &named.after))
            .flatten();
        Some(Back {
            task,
            task_title: named_task.title.clone(),
            doc: kept.file.clone(),
            doc_title: title_of(kept),
            under,
            from_task,
        })
    }

    fn section(&self, kept: &Kept, after: &str) -> Option<String> {
        let body = docs::read(&self.paths.docs(), &kept.file).ok()?;
        section_in(&body, after)
    }

    /// Parts written in the same call as their whole go where its card goes: a part that names
    /// no document of its own still belongs beside its whole there.
    fn parts_along(&self, backs: &mut Vec<Back>) {
        let wholes: Vec<Back> = backs.iter().filter(|one| one.from_task).cloned().collect();
        for whole in wholes {
            let target = Node::Doc(whole.doc.clone());
            let mut parts: Vec<&Task> = self
                .state
                .tasks
                .values()
                .filter(|one| one.part_of == Some(whole.task) && !one.folded() && one.is_open())
                .filter(|one| {
                    backs
                        .iter()
                        .all(|had| !(had.task == one.id && had.doc == whole.doc))
                })
                .collect();
            parts.sort_by(|a, b| a.order.cmp(&b.order));
            for part in parts {
                if self.ties_of(&target).contains(&Node::Task(part.id)) {
                    continue;
                }
                backs.push(Back {
                    task: part.id,
                    task_title: part.title.clone(),
                    ..whole.clone()
                });
            }
        }
    }

    fn names(&self, node: &Node) -> BTreeSet<Node> {
        self.written(node).into_iter().map(|one| one.node).collect()
    }

    fn ties_of(&self, node: &Node) -> BTreeSet<Node> {
        if let Some(known) = self.ties.borrow().get(node) {
            return known.clone();
        }
        let ties: BTreeSet<Node> = self
            .written(node)
            .into_iter()
            .filter(|one| !one.quoted)
            .map(|one| one.node)
            .collect();
        self.ties.borrow_mut().insert(node.clone(), ties.clone());
        ties
    }

    fn written(&self, node: &Node) -> Vec<Mention> {
        let mut found = Vec::new();
        match node {
            Node::Task(id) => {
                let Some(task) = self.state.tasks.get(id) else {
                    return found;
                };
                for (text, piece) in self.said_of(task) {
                    self.read_in(&text, piece, node, &mut found);
                }
            }
            Node::Doc(file) => {
                if let Ok(body) = docs::read(&self.paths.docs(), file) {
                    self.read_in(&body, Piece::Body, node, &mut found);
                }
            }
        }
        found
    }

    fn said_of(&self, task: &Task) -> Vec<(String, Piece)> {
        let mut said: Vec<(String, Piece)> = task
            .description
            .iter()
            .map(|one| (one.clone(), Piece::Description))
            .collect();
        said.extend(
            task.log
                .iter()
                .map(|entry| (entry.body.clone(), Piece::Journal)),
        );
        said.extend(
            task.steps
                .iter()
                .map(|step| (step.text.clone(), Piece::Journal)),
        );
        let pages = self
            .state
            .docs
            .values()
            .filter(|kept| kept.task_of == Some(task.id));
        for page in pages {
            if let Ok(body) = docs::read(&self.paths.docs(), &page.file) {
                said.push((body, Piece::Journal));
            }
        }
        said
    }

    fn read_in(&self, text: &str, piece: Piece, own: &Node, found: &mut Vec<Mention>) {
        for (link, at) in link_spots(text) {
            let Some(node) = aimed(&self.state, &link.target) else {
                continue;
            };
            if &node == own {
                continue;
            }
            let shut = format!("]({})", link.target);
            let end = text[at..]
                .find(&shut)
                .map_or(text.len(), |n| at + n + shut.len());
            found.push(Mention {
                node,
                card: link.card,
                quoted: false,
                piece,
                after: rest_of_line(text, end),
            });
        }
        for spot in spots(text) {
            let node = match &spot.named {
                Named::Id(id) => self.by_id(id),
                Named::Quoted(said) => self.by_title(said),
                Named::Wiki(_) => None,
            };
            if let Some(node) = node.filter(|one| one != own) {
                found.push(Mention {
                    node,
                    card: false,
                    quoted: matches!(spot.named, Named::Quoted(_)),
                    piece,
                    after: rest_of_line(text, spot.at.end),
                });
            }
        }
    }

    fn by_id(&self, id: &str) -> Option<Node> {
        match id.parse::<TaskId>() {
            Ok(task) if self.state.tasks.contains_key(&task) => Some(Node::Task(task)),
            _ => self
                .state
                .docs
                .values()
                .find(|one| one.file == id && self.state.of_a_task(one).is_none())
                .map(|one| Node::Doc(one.file.clone())),
        }
    }

    fn by_title(&self, said: &str) -> Option<Node> {
        let (task, id) = self.known.surely(said)?;
        match task {
            true => id.parse::<TaskId>().ok().map(Node::Task),
            false => Some(Node::Doc(id.to_string())),
        }
    }
}

fn rest_of_line(text: &str, from: usize) -> String {
    let end = text[from..].find('\n').map_or(text.len(), |n| from + n);
    text[from..end].to_string()
}

fn writable<'a>(state: &'a State, file: &str) -> Option<&'a Kept> {
    state.docs.values().find(|one| {
        one.file == file
            && state.of_a_task(one).is_none()
            && state.doc_in_sight(one)
            && !state.held_away(one)
            && !state.shut(one.id)
            && one.compacted.is_none()
            && !agents::holds(state, one)
    })
}

fn title_of(kept: &Kept) -> String {
    kept.title.clone().unwrap_or_else(|| kept.file.clone())
}

fn section_in(body: &str, after: &str) -> Option<String> {
    let said = after
        .trim_start_matches(CLOSING)
        .trim_start()
        .strip_prefix(SECTION)?
        .trim();
    let fits = |heading: &str| {
        let (Some(start), Some(rest)) = (said.get(..heading.len()), said.get(heading.len()..))
        else {
            return false;
        };
        start.eq_ignore_ascii_case(heading)
            && rest
                .chars()
                .next()
                .is_none_or(|next| !next.is_alphanumeric())
    };
    let mut fitting: Vec<String> = docs::headings(body)
        .into_iter()
        .map(|(_, _, title)| title.trim().to_string())
        .filter(|title| !title.is_empty() && fits(title))
        .collect();
    fitting.sort_by_key(|title| std::cmp::Reverse(title.len()));
    let longest = fitting.first()?.clone();
    let same = fitting
        .iter()
        .filter(|one| one.eq_ignore_ascii_case(&longest))
        .count();
    (same == 1).then_some(longest)
}

fn aims(value: &Value, field: &str) -> bool {
    let here = value
        .get(field)
        .and_then(Value::as_str)
        .is_some_and(|text| text.contains(TASK) || text.contains(DOC));
    here || NESTED.iter().any(|nested| {
        value
            .get(nested)
            .and_then(Value::as_array)
            .is_some_and(|all| all.iter().any(|one| aims(one, field)))
    })
}

fn holder_of(state: &State, tool: &str, sent: &Value) -> Option<Node> {
    if matches!(tool, "task_create" | "doc_create") {
        return None;
    }
    if let Some(task) = sent.get("task").and_then(Value::as_str) {
        return task_of(state, task).map(Node::Task);
    }
    let doc = sent.get("doc").and_then(Value::as_str)?.trim();
    if let Some(task) = task_of(state, doc) {
        return Some(Node::Task(task));
    }
    let kept = state.docs.values().find(|one| one.file == doc)?;
    match kept.task_of {
        Some(task) => Some(Node::Task(task)),
        None => Some(Node::Doc(kept.file.clone())),
    }
}

fn task_of(state: &State, said: &str) -> Option<TaskId> {
    let said = said.trim();
    said.parse::<TaskId>()
        .ok()
        .or_else(|| task_docs::task_of_file(said))
        .filter(|id| state.tasks.contains_key(id))
}

fn made(tool: &str, answer: &Value) -> Vec<Node> {
    let shown = &answer["structuredContent"];
    match tool {
        "task_create" => {
            let mut ids = Vec::new();
            created(shown, &mut ids);
            ids.into_iter().map(Node::Task).collect()
        }
        "doc_create" => shown["doc"]
            .as_str()
            .map(|file| vec![Node::Doc(file.to_string())])
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn created(shown: &Value, ids: &mut Vec<TaskId>) {
    if shown.get("proposed") == Some(&json!(true))
        && let Some(id) = shown["id"].as_str().and_then(|one| one.parse().ok())
    {
        ids.push(id);
        for part in shown["parts"].as_array().into_iter().flatten() {
            if let Some(id) = part["id"].as_str().and_then(|one| one.parse().ok()) {
                ids.push(id);
            }
        }
    }
    for one in shown["tasks"].as_array().into_iter().flatten() {
        created(one, ids);
    }
}

fn aimed(state: &State, target: &str) -> Option<Node> {
    if let Some(named) = target.strip_prefix(TASK) {
        let named = named.split('#').next().unwrap_or(named).trim();
        return named.parse::<TaskId>().ok().map(Node::Task);
    }
    let (file, _) = doc_aimed(target)?;
    if let Some(task) = task_docs::task_of_file(file) {
        return Some(Node::Task(task));
    }
    let kept = state
        .docs
        .values()
        .find(|one| one.file == file || one.id.to_string() == file)?;
    Some(match kept.task_of {
        Some(task) => Node::Task(task),
        None => Node::Doc(kept.file.clone()),
    })
}

impl Back {
    fn card(&self) -> String {
        match self.from_task {
            true => format!("![{}]({TASK}{})", labelled(&self.task_title), self.task),
            false => format!("![{}]({DOC}{})", labelled(&self.doc_title), self.doc),
        }
    }

    fn call(&self) -> Value {
        match self.from_task {
            true => {
                let mut arguments = json!({
                    "doc": self.doc,
                    "mode": "append",
                    "content": self.card(),
                });
                if let Some(under) = &self.under {
                    arguments["under"] = json!(under);
                }
                json!({ "tool": "doc_edit", "arguments": arguments })
            }
            false => json!({
                "tool": "task_note",
                "arguments": {
                    "task": self.task.to_string(),
                    "action": "add",
                    "body": self.card(),
                },
            }),
        }
    }

    fn json(&self) -> Value {
        let mut one = json!({
            "task": self.task.to_string(),
            "title": self.task_title,
            "call": self.call(),
        });
        if let Some(under) = &self.under {
            one["under"] = json!(under);
        }
        one
    }
}

fn grouped(backs: &[Back]) -> Vec<Vec<&Back>> {
    let mut groups: Vec<Vec<&Back>> = Vec::new();
    for back in backs {
        match groups
            .iter_mut()
            .find(|one| one[0].doc == back.doc && one[0].from_task == back.from_task)
        {
            Some(group) => group.push(back),
            None => groups.push(vec![back]),
        }
    }
    groups
}

fn said(group: &[&Back]) -> String {
    let first = group[0];
    let call = serde_json::to_string(&first.call()["arguments"]).unwrap_or_default();
    match (first.from_task, group.len(), &first.under) {
        (true, 1, Some(under)) => format!(
            "the document {:?} does not cite the task {:?} yet: put its card under {under:?} with `doc_edit` {call}",
            first.doc_title, first.task_title
        ),
        (true, 1, None) => format!(
            "the document {:?} does not cite the task {:?} yet: put its card, alone in its paragraph, in the section it belongs to with `doc_edit` {call} and `under` that heading, or `mode: \"patch\"` for a precise spot",
            first.doc_title, first.task_title
        ),
        (true, n, _) => format!(
            "the document {:?} does not cite {n} of these tasks yet: put each one's card, alone in its paragraph, in the section it belongs to with `doc_edit` (`mode: \"append\"` with `under`, or `mode: \"patch\"`); `link_back` holds each card and its call",
            first.doc_title
        ),
        (false, 1, _) => format!(
            "the task {:?} does not name the document {:?} yet: note it there with `task_note` {call}, adding under the card one line on what the document holds",
            first.task_title, first.doc_title
        ),
        (false, n, _) => format!(
            "{n} tasks the document {:?} cites do not name it yet: note it on each with `task_note`, its card alone in its paragraph and one line on what it holds; `link_back` holds each call",
            first.doc_title
        ),
    }
}

pub(super) fn sentence(backs: &[Back]) -> Option<String> {
    let groups = grouped(backs);
    if groups.is_empty() {
        return None;
    }
    let said: Vec<String> = groups
        .iter()
        .take(SAID_SHOWN)
        .map(|one| said(one))
        .collect();
    let more = match groups.len().saturating_sub(SAID_SHOWN) {
        0 => String::new(),
        left => format!(", and {left} more document(s)"),
    };
    Some(format!(
        "Link each both ways, so one finds the other: {}{more}.",
        said.join("; ")
    ))
}

pub(super) fn listed(backs: &[Back]) -> Value {
    let all: Vec<Value> = grouped(backs)
        .iter()
        .take(LISTED)
        .map(|group| {
            let first = group[0];
            let mut one = json!({
                "doc": first.doc,
                "doc_title": first.doc_title,
                "edit": if first.from_task { "doc" } else { "task" },
                "tasks": group.iter().take(LISTED).map(|back| back.json()).collect::<Vec<_>>(),
            });
            if group.len() > LISTED {
                one["tasks_more"] = json!(group.len() - LISTED);
            }
            one
        })
        .collect();
    json!(all)
}

#[cfg(test)]
#[path = "both_ways_test.rs"]
mod tests;
