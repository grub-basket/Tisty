use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::event::{Op, StepAdd, StepReorder};
use tisty_core::model::{Step, StepId, Task, TaskId};
use tisty_core::{Paths, State, order};
use ulid::Ulid;

use super::asked::{strings, text};
use super::chores::{already_said_done, reaching, steps_fit, steps_named, still_in_sight};
use super::jsonrpc::told;
use super::{Refused, hitch, moved, opened};
use tisty_core::api::tasks::stages;

enum Beside {
    Before(String),
    After(String),
}

fn beside(args: &Value) -> Result<Option<Beside>, Refused> {
    match (text(args, "before"), text(args, "after")) {
        (Some(_), Some(_)) => Err(Refused::Tool(
            "name one place: `before` a step or `after` one, not both.".into(),
        )),
        (Some(one), None) => Ok(Some(Beside::Before(one))),
        (None, Some(one)) => Ok(Some(Beside::After(one))),
        (None, None) => Ok(None),
    }
}

fn anchor<'a>(task: &'a Task, said: &str) -> Result<&'a Step, Refused> {
    let found = steps_named(task, &[said.to_string()], "placed", |_| true)?;
    Ok(found[0])
}

// The keys between the anchor and its neighbour, leaving out the step being moved.
fn keys_beside(
    task: &Task,
    at: &Beside,
    anchor: StepId,
    skip: Option<StepId>,
    n: usize,
) -> Vec<String> {
    let ordered: Vec<&Step> = task.steps.iter().filter(|s| Some(s.id) != skip).collect();
    let Some(here) = ordered.iter().position(|s| s.id == anchor) else {
        return Vec::new();
    };
    let (low, high) = match at {
        Beside::Before(_) => (
            here.checked_sub(1).map(|i| ordered[i].order.clone()),
            Some(ordered[here].order.clone()),
        ),
        Beside::After(_) => (
            Some(ordered[here].order.clone()),
            ordered.get(here + 1).map(|s| s.order.clone()),
        ),
    };
    let mut keys = Vec::with_capacity(n);
    let mut from = low;
    for _ in 0..n {
        let key = match (&from, &high) {
            (Some(a), Some(b)) if a >= b && matches!(at, Beside::Before(_)) => order::before(b),
            (Some(a), Some(b)) if a >= b => order::after(a),
            (a, b) => order::between(a.as_deref(), b.as_deref()),
        };
        from = Some(key.clone());
        keys.push(key);
    }
    keys
}

fn paged_again(paths: &Paths, store: &mut tisty_core::Store, id: TaskId) -> &'static str {
    super::worded::worded(paths, store, id, |was, now| Some(stages::ticked(now, was)))
}

pub(super) fn plan_beside(paths: &Paths, args: &Value) -> Result<Option<Value>, Refused> {
    let Some(at) = beside(args)? else {
        return Ok(None);
    };
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("planning needs a `task` id.".into()));
    };
    let steps = strings(args, "steps")?;
    if steps.is_empty() {
        return Err(Refused::Tool(
            "planning needs `steps`, the checklist to add, one string each.".into(),
        ));
    }
    steps_fit(&steps)?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(refusal) = already_said_done(task, "planning its steps") {
        return Err(refusal);
    }
    let (Beside::Before(name) | Beside::After(name)) = &at;
    let near = anchor(task, name)?.id;
    let keys = keys_beside(task, &at, near, None, steps.len());
    let ops: Vec<Op> = steps
        .iter()
        .zip(keys)
        .map(|(text, order)| Op::StepAdd {
            id,
            d: StepAdd {
                step: Ulid::generate(),
                text: text.clone(),
                order,
            },
        })
        .collect();
    let written = store
        .write_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks.get(&id).is_none_or(|now| {
                !still_in_sight(now) || now.resolved.is_some() || now.step(near).is_none()
            })
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let page = paged_again(paths, &mut store, id);
    Ok(Some(told(
        format!(
            "Planned {} step(s) on {:?}, beside {name:?}.{page}",
            steps.len(),
            task.title
        ),
        json!({ "id": id.to_string(), "title": task.title, "added": steps.len() }),
    )))
}

pub(super) fn move_step(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    super::owning::door_open("moving a step")?;
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("moving a step needs a `task` id.".into()));
    };
    let named = strings(args, "steps")?;
    let Some(which) = text(args, "step").or_else(|| match named.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }) else {
        return Err(Refused::Tool(
            "moving needs the one `step` to move, by its `ref` or its words.".into(),
        ));
    };
    let Some(at) = beside(args)? else {
        return Err(Refused::Tool(
            "moving a step needs where: `before` or `after` another step.".into(),
        ));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(refusal) = already_said_done(task, "moving a step") {
        return Err(refusal);
    }
    let step = steps_named(task, &[which], "moved", |one| !one.done)?[0];
    if step.done {
        return Err(Refused::Tool(format!(
            "{:?} is ticked: only open steps move. Nothing changed.",
            step.text
        )));
    }
    let (Beside::Before(name) | Beside::After(name)) = &at;
    let near = anchor(task, name)?.id;
    if near == step.id {
        return Err(Refused::Tool(
            "a step cannot go beside itself; nothing changed.".into(),
        ));
    }
    let Some(key) = keys_beside(task, &at, near, Some(step.id), 1).pop() else {
        return Err(moved(task));
    };
    let moving: (TaskId, StepId) = (id, step.id);
    let written = store
        .write_unless(
            vec![Op::StepReorder {
                id,
                d: StepReorder {
                    step: step.id,
                    order: key,
                },
            }],
            |events| {
                let held = State::replay(events);
                held.tasks.get(&moving.0).is_none_or(|now| {
                    !still_in_sight(now)
                        || now.resolved.is_some()
                        || now.step(moving.1).is_none_or(|one| one.done)
                        || now.step(near).is_none()
                })
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let page = paged_again(paths, &mut store, id);
    Ok(told(
        format!(
            "Moved {:?} beside {name:?} on {:?}.{page}",
            step.text, task.title
        ),
        json!({ "id": id.to_string(), "title": task.title, "moved": step.text }),
    ))
}
