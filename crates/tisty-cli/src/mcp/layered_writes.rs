use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::Pen;
use tisty_core::State;
use tisty_core::event::{Mark, Op, Restage, StepDrop, StepRef};
use tisty_core::model::{RecordId, RecordStage, StepId, Task, TaskId};
use ulid::Ulid;

use super::asked::text;
use super::chores::{already_said_done, reaching, steps_asked, still_in_sight};
use super::jsonrpc::told;
use super::layer_refs::{Held, Refs};
use super::task_notes::NOTE_AT_MOST;
use super::{Refused, hitch, moved, opened};
use tisty_core::api::tasks::up_next;

pub(super) fn discard(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(why) = text(args, "why") else {
        return Err(Refused::Tool(
            "`discard` needs `why`: the reason this step or record will not go on, kept on it."
                .into(),
        ));
    };
    if why.chars().count() > NOTE_AT_MOST {
        return Err(Refused::Tool(format!(
            "`why` says in a line why it will not be done, at most {NOTE_AT_MOST} characters; \
             nothing was discarded."
        )));
    }
    if why
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\t'))
    {
        return Err(Refused::Tool(
            "`why` carries control characters. Send plain text; nothing was discarded.".into(),
        ));
    }
    let (said, wanted) = steps_asked(args, "discarding", "each step that will not be done")?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(refusal) = already_said_done(task, "discarding a step") {
        return Err(refusal);
    }
    let chosen = named(task, &wanted, true, |held| match held {
        Held::Step(one) => !one.done && one.dropped.is_none(),
        Held::Record(one) => one.stage.open(),
        Held::Note(_) => false,
    })?;
    if let Some(Held::Step(done)) = chosen
        .iter()
        .find(|held| matches!(held, Held::Step(one) if one.done))
    {
        return Err(Refused::Tool(format!(
            "{:?} is ticked done; untick it before discarding it.",
            done.text
        )));
    }
    let steps: Vec<StepId> = chosen
        .iter()
        .filter_map(|held| match held {
            Held::Step(one) if one.dropped.is_none() => Some(one.id),
            _ => None,
        })
        .collect();
    let records: Vec<RecordId> = chosen
        .iter()
        .filter_map(|held| match held {
            Held::Record(one) if one.stage.open() => Some(one.id),
            _ => None,
        })
        .collect();
    let already = chosen.len() - steps.len() - records.len();
    let refs = Refs::of(task);
    if steps.is_empty() && records.is_empty() {
        return Ok(told(
            format!(
                "Nothing new discarded on {:?}: every one you named is discarded or closed already.",
                task.title
            ),
            json!({ "id": id.to_string(), "title": task.title, "discarded": 0, "already": already }),
        ));
    }
    let ops = steps
        .iter()
        .map(|step| Op::StepDrop {
            id,
            d: StepDrop::new(*step, why.clone()),
        })
        .chain(records.iter().map(|record| Op::RecordStage {
            id,
            d: Restage {
                record: *record,
                stage: RecordStage::Discarded,
                why: Some(why.clone()),
                branch: None,
                commit: None,
            },
        }))
        .collect();
    written(&mut store, task, ops, |now| {
        steps.iter().all(|step| {
            now.step(*step)
                .is_some_and(|one| !one.done && one.dropped.is_none())
        }) && records
            .iter()
            .all(|record| now.record(*record).is_some_and(|one| one.stage.open()))
    })?;
    let named_steps: Vec<StepId> = chosen
        .iter()
        .filter_map(|held| match held {
            Held::Step(one) => Some(one.id),
            Held::Record(_) | Held::Note(_) => None,
        })
        .collect();
    let still_open: Vec<String> = task
        .records
        .iter()
        .filter(|one| one.stage.open() && !records.contains(&one.id))
        .filter(|one| one.step.is_some_and(|step| named_steps.contains(&step)))
        .map(|one| refs.of_id(one.id))
        .collect();
    let mut said = format!("Discarded on {:?}:", task.title);
    if !steps.is_empty() {
        said.push_str(&format!(
            " {} step(s), which stay in sight with why; `undiscard` brings one back.",
            steps.len()
        ));
    }
    if !records.is_empty() {
        said.push_str(&format!(" {} record(s).", records.len()));
    }
    if already > 0 {
        said.push_str(&format!(" {already} were discarded or closed already."));
    }
    if !still_open.is_empty() {
        said.push_str(&format!(
            " Still open on those steps: {}. Discard each by its ref with the same call if it will \
             not go on.",
            still_open.join(", ")
        ));
    }
    said.push_str(&format!(" {} still unticked.", left(task, &steps)));
    Ok(told(
        said,
        json!({
            "id": id.to_string(),
            "title": task.title,
            "discarded": steps.len(),
            "records": records.len(),
            "already": already,
            "still_open": still_open,
        }),
    ))
}

pub(super) fn undiscard(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let (said, wanted) = steps_asked(args, "bringing a step back", "each discarded step")?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(refusal) = already_said_done(task, "bringing a step back") {
        return Err(refusal);
    }
    let chosen = named(task, &wanted, false, |held| match held {
        Held::Note(_) => false,
        Held::Step(one) => one.dropped.is_some(),
        Held::Record(_) => false,
    })?;
    let steps: Vec<StepId> = chosen
        .iter()
        .filter_map(|held| match held {
            Held::Step(one) if one.dropped.is_some() => Some(one.id),
            _ => None,
        })
        .collect();
    let already = chosen.len() - steps.len();
    if !steps.is_empty() {
        let ops = steps
            .iter()
            .map(|step| Op::StepUndrop {
                id,
                d: StepRef { step: *step },
            })
            .collect();
        written(&mut store, task, ops, |now| {
            steps
                .iter()
                .all(|step| now.step(*step).is_some_and(|one| one.dropped.is_some()))
        })?;
    }
    let left = left(task, &[]) + steps.len();
    let mut said = match steps.len() {
        0 => format!("Nothing brought back on {:?}:", task.title),
        n => format!("Brought back {n} step(s) on {:?}.", task.title),
    };
    if already > 0 {
        said.push_str(&format!(" {already} were not discarded."));
    }
    said.push_str(&format!(" {left} still unticked."));
    Ok(told(
        said,
        json!({
            "id": id.to_string(),
            "title": task.title,
            "undiscarded": steps.len(),
            "already": already,
            "left": left,
        }),
    ))
}

pub(super) fn mark(paths: &Paths, args: &Value, on: bool) -> Result<Value, Refused> {
    let doing = match on {
        true => "marking it important",
        false => "taking its important mark off",
    };
    let (said, wanted) = steps_asked(args, doing, "each step, record or note")?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(refusal) = already_said_done(task, doing) {
        return Err(refusal);
    }
    let chosen = marked_named(task, &wanted)?;
    let fresh: Vec<Ulid> = chosen
        .iter()
        .map(|held| target(*held))
        .filter(|one| task.important(*one).is_some() != on)
        .collect();
    let already = chosen.len() - fresh.len();
    if !fresh.is_empty() {
        let ops = fresh
            .iter()
            .map(|one| Op::TaskMark {
                id,
                d: Mark::new(*one, on),
            })
            .collect();
        written(&mut store, task, ops, |now| {
            fresh.iter().all(|one| {
                now.step(*one).is_some()
                    || now.record(*one).is_some()
                    || super::layer_refs::note(now, &one.to_string()).is_some()
            })
        })?;
    }
    let refs = Refs::of(task);
    let named: Vec<String> = fresh
        .iter()
        .map(|one| named_mark(task, &refs, *one))
        .collect();
    let mut said = match (fresh.len(), on) {
        (0, true) => format!("Nothing new marked important on {:?}:", task.title),
        (0, false) => format!("Nothing on {:?} lost its important mark:", task.title),
        (_, true) if !first_up_next(paths, id, &fresh)? => {
            format!("Marked {} important on {:?}.", named.join(", "), task.title)
        }
        (_, true) => format!(
            "Marked {} important on {:?}: it comes first in what is up next.",
            named.join(", "),
            task.title
        ),
        (_, false) => format!(
            "Took the important mark off {} on {:?}.",
            named.join(", "),
            task.title
        ),
    };
    if already > 0 {
        said.push_str(&match on {
            true => format!(" {already} were important already."),
            false => format!(" {already} were not marked."),
        });
    }
    let loose: Vec<String> = fresh
        .iter()
        .filter(|one| loose_record(task, **one))
        .map(|one| refs.of_id(*one))
        .collect();
    if on && !loose.is_empty() {
        let (sits, it) = match loose.len() {
            1 => ("sits", "it belongs"),
            _ => ("sit", "each belongs"),
        };
        said.push_str(&format!(
            " {} {sits} on no step, so what is up next stays as it was: mark the step {it} to \
             instead.",
            loose.join(", ")
        ));
    }
    Ok(told(
        said,
        json!({
            "id": id.to_string(),
            "title": task.title,
            "marked": named,
            "on": on,
            "already": already,
        }),
    ))
}

// Read after the mark is written: a step ticked, set aside or behind another marked one is not next.
fn first_up_next(paths: &Paths, id: TaskId, marked: &[Ulid]) -> Result<bool, Refused> {
    let (now, _) = opened(paths)?;
    Ok(now
        .tasks
        .get(&id)
        .and_then(|task| {
            let step = up_next::up_next_step(&now, task)?;
            let on_it = |one: &Ulid| {
                *one == step.id
                    || task
                        .record(*one)
                        .is_some_and(|kept| kept.step == Some(step.id))
            };
            Some(marked.iter().any(on_it))
        })
        .unwrap_or(false))
}

// What is up next names steps, so a record on none raises nothing however it is marked.
fn loose_record(task: &Task, id: Ulid) -> bool {
    task.record(id).is_some_and(|record| record.step.is_none())
}

fn target(held: Held<'_>) -> Ulid {
    match held {
        Held::Step(one) => one.id,
        Held::Record(one) => one.id,
        Held::Note(one) => one.id,
    }
}

// A step or record goes by its `ref`; a note by its id, since a note has no `ref`.
fn named_mark(task: &Task, refs: &Refs, one: Ulid) -> String {
    match task.entry(one) {
        Some(note) if task.step(one).is_none() && task.record(one).is_none() => {
            format!("note {}", note.id)
        }
        _ => refs.of_id(one),
    }
}

/// By `ref`, or a step by its words; a line repeated reaches the next one that `fits`.
fn named<'a>(
    task: &'a Task,
    wanted: &[String],
    records: bool,
    fits: impl Fn(Held<'a>) -> bool,
) -> Result<Vec<Held<'a>>, Refused> {
    let refs = Refs::of(task);
    let mut chosen: Vec<Held<'a>> = Vec::new();
    let had = |chosen: &[Held<'a>], id: Ulid| chosen.iter().any(|one| target(*one) == id);
    for one in wanted {
        if let Some(held) = refs.find(task, one) {
            if matches!(held, Held::Record(_)) && !records {
                return Err(Refused::Tool(format!(
                    "{one:?} is a record, and `undiscard` brings back steps: move a record on \
                     with `task_note` (`record` with its `ref` and `stage`). Nothing changed."
                )));
            }
            if !had(&chosen, target(held)) {
                chosen.push(held);
            }
            continue;
        }
        let sought = tisty_core::text::folded(one.trim());
        let alike: Vec<Held<'a>> = task
            .steps
            .iter()
            .filter(|step| tisty_core::text::folded(step.text.trim()) == sought)
            .map(Held::Step)
            .collect();
        let found = alike
            .iter()
            .find(|held| fits(**held) && !had(&chosen, target(**held)))
            .or_else(|| alike.first())
            .copied();
        let Some(held) = found else {
            return Err(Refused::Tool(match records {
                true => format!("{one:?} is not a step or a record of this task."),
                false => format!("{one:?} is not a step of this task."),
            }));
        };
        if !had(&chosen, target(held)) {
            chosen.push(held);
        }
    }
    Ok(chosen)
}

/// A repeated line is marked on its open copy, never on one already ticked or set aside.
fn marked_named<'a>(task: &'a Task, wanted: &[String]) -> Result<Vec<Held<'a>>, Refused> {
    let refs = Refs::of(task);
    let mut chosen: Vec<Held<'a>> = Vec::new();
    for one in wanted {
        let held = match refs.find(task, one) {
            Some(held) => held,
            None if let Some(note) = super::layer_refs::note(task, one) => Held::Note(note),
            None => match super::layer_refs::open_alike(task, one) {
                Ok(Some(step)) => Held::Step(step),
                Ok(None) => {
                    return Err(Refused::Tool(format!(
                        "{one:?} is not a step, a record or a note of this task: a note goes by \
                         its whole id."
                    )));
                }
                Err(why) => return Err(Refused::Tool(format!("{why} Nothing changed."))),
            },
        };
        if !chosen.iter().any(|had| target(*had) == target(held)) {
            chosen.push(held);
        }
    }
    Ok(chosen)
}

// Judged again under the lock: what was read must still hold when it is written.
fn written(
    store: &mut tisty_core::Store,
    task: &Task,
    ops: Vec<Op>,
    still: impl Fn(&Task) -> bool,
) -> Result<(), Refused> {
    let id: TaskId = task.id;
    let written = store
        .write_unless(ops, |events| {
            State::replay(events)
                .tasks
                .get(&id)
                .is_none_or(|now| !still_in_sight(now) || now.resolved.is_some() || !still(now))
        })
        .map_err(hitch)?;
    match written {
        Some(_) => Ok(()),
        None => Err(moved(task)),
    }
}

fn left(task: &Task, set_aside: &[StepId]) -> usize {
    task.steps
        .iter()
        .filter(|step| step.open() && !set_aside.contains(&step.id))
        .count()
}
