use serde_json::json;
use tisty_core::model::{Task, TaskId};
use tisty_core::{Op, State, order};

use super::Refused;
use super::chores::{Drafted, already_said_done, drafted, still_in_sight};

pub(super) enum Companion<'a> {
    Held(TaskId, &'a Task),
    Fresh(Drafted, Sought),
}

pub(super) struct Sought {
    pub(super) anchor: TaskId,
    title: String,
    /// No title was asked: any part of the person's on the top task is the one to reuse.
    alone: bool,
    /// `new: true` was asked: another part is wanted even beside one of theirs.
    another: bool,
}

impl Sought {
    pub(super) fn found_in(&self, state: &State) -> bool {
        match (self.another, self.alone) {
            (true, _) => false,
            (false, true) => theirs(state, self.anchor).next().is_some(),
            (false, false) => held(state, self.anchor, &self.title).is_some(),
        }
    }
}

/// The person's parts on the top task still open to take steps.
fn theirs(state: &State, anchor: TaskId) -> impl Iterator<Item = &Task> {
    state
        .parts_of(anchor)
        .filter(|part| part.for_person && still_in_sight(part) && part.resolved.is_none())
}

pub(super) fn anchor_of<'a>(state: &'a State, task: &'a Task) -> &'a Task {
    task.part_of
        .and_then(|whole| state.tasks.get(&whole))
        .unwrap_or(task)
}

fn alike(one: &str, other: &str) -> bool {
    tisty_core::text::folded(one.trim()) == tisty_core::text::folded(other.trim())
}

// Parts hold no parts, so every companion hangs from the top task and its title says whose it is.
fn held<'a>(state: &'a State, anchor: TaskId, title: &str) -> Option<&'a Task> {
    theirs(state, anchor)
        .filter(|part| alike(&part.title, title))
        .min_by(|one, other| one.order.cmp(&other.order))
}

pub(super) fn companion<'a>(
    state: &'a State,
    task: &'a Task,
    title: Option<String>,
    another: bool,
    steps: &[String],
    lang: crate::i18n::Lang,
) -> Result<Companion<'a>, Refused> {
    if !state.agents_own(task) {
        return Err(Refused::Tool(format!(
            "{:?} is the person's already, so its steps are theirs: nothing was moved. \
             `to_person` hands over steps from a task of yours.",
            task.title
        )));
    }
    let anchor = anchor_of(state, task);
    let asked = title.filter(|one| !one.trim().is_empty());
    if anchor.id != task.id
        && !state.agents_own(anchor)
        && still_in_sight(anchor)
        && asked.as_deref().is_none_or(|one| alike(one, &anchor.title))
    {
        if let Some(why) = already_said_done(anchor, "adding steps to it") {
            return Err(why);
        }
        return Ok(Companion::Held(anchor.id, anchor));
    }
    let alone = asked.is_none();
    let title = asked.unwrap_or_else(|| lang.fill("companion-title", &[("task", &task.title)]));
    if !another && let Some(one) = reused(state, anchor, &title, alone)? {
        return Ok(Companion::Held(one.id, one));
    }
    if anchor.id != task.id
        && let Some(why) = already_said_done(anchor, "hanging the person's part on it")
    {
        return Err(why);
    }
    let repeats = anchor.repeat.is_some() || anchor.after.is_some();
    if repeats || !still_in_sight(anchor) {
        return Err(Refused::Tool(format!(
            "{:?} {} so it holds no part for the person: nothing was moved. Call `task_create` \
             with `for` \"person\" in the same list, then hand the steps to it with `to`.",
            anchor.title,
            match repeats {
                true => "is a turn of something that repeats,",
                false => "is closed,",
            }
        )));
    }
    let asked = json!({ "title": title, "steps": steps });
    let mut fresh = drafted(state, &asked, &title, Some(anchor.id), true)?;
    for op in &mut fresh.ops {
        if let Op::TaskAdd { id, d } = op
            && *id == fresh.id
        {
            d.list = anchor.list;
            d.order = order::after(&anchor.order);
        }
    }
    let sought = Sought {
        anchor: anchor.id,
        title,
        alone,
        another,
    };
    Ok(Companion::Fresh(fresh, sought))
}

// Asked by title, the part of that title is reused. Asked with none, the person's one part on the
// top task is, wherever it came from, so a second hand-over never makes a twin; among several,
// the one named after this task, else the caller picks.
fn reused<'a>(
    state: &'a State,
    anchor: &'a Task,
    title: &str,
    alone: bool,
) -> Result<Option<&'a Task>, Refused> {
    // With no title asked, a part named after this task wins; the rest is weighed below, so the
    // first of several is never taken by chance.
    if let Some(one) = held(state, anchor.id, title) {
        return Ok(Some(one));
    }
    if !alone {
        return Ok(None);
    }
    let mut all: Vec<&Task> = theirs(state, anchor.id).collect();
    all.sort_by(|one, other| one.order.cmp(&other.order));
    match all.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        many => Err(Refused::Tool(format!(
            "{:?} holds {} parts for the person: {}. Name the one that takes the steps with `to` \
             (its id), or send `new: true` for another; nothing was moved.",
            anchor.title,
            many.len(),
            many.iter()
                .map(|one| format!("{:?} [{}]", one.title, one.id))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}
