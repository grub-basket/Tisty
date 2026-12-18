use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::Pen;

use tisty_core::State;
use tisty_core::event::{LogEdit, Op, StepAdd, StepRef, StepText, TaskPatch};
use tisty_core::model::{StepId, Task, TaskId};

use super::asked::text;
use super::chores::{
    already_said_done, reaching, steps_asked, steps_fit, steps_named, still_in_sight,
};
use super::companion::{Companion, companion};
use super::jsonrpc::told;
use super::{Refused, hitch, moved, opened};
use tisty_core::api::mcp::agent;
use tisty_core::api::tasks::stages;

pub(super) fn rename(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("renaming needs a `task` id.".into()));
    };
    let Some(title) = text(args, "title") else {
        return Err(Refused::Tool("renaming needs the new `title`.".into()));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(why) = already_said_done(task, "renaming it") {
        return Err(why);
    }
    if task.title == title {
        return Ok(told(
            format!("{title:?} is already its title; nothing changed."),
            json!({ "id": id.to_string(), "title": title }),
        ));
    }
    let had = task.title.clone();
    let written = store
        .write_unless(
            vec![Op::TaskUpdate {
                id,
                d: TaskPatch {
                    title: Some(title.clone()),
                    ..Default::default()
                },
            }],
            |events| {
                let held = State::replay(events);
                held.tasks
                    .get(&id)
                    .is_none_or(|now| unsteady(now) || now.title != had)
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!("Renamed {had:?} to {title:?}."),
        json!({ "id": id.to_string(), "title": title, "was": { "title": had } }),
    ))
}

pub(super) fn reword_step(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("rewording needs a `task` id.".into()));
    };
    let (Some(step), Some(words)) = (text(args, "step"), text(args, "text")) else {
        return Err(Refused::Tool(
            "rewording needs the `step` as `workspace_read` shows it and the new `text`.".into(),
        ));
    };
    steps_fit(std::slice::from_ref(&words))?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(why) = already_said_done(task, "rewording a step") {
        return Err(why);
    }
    let Some((step, was)) = open_steps(task, &[step], "reworded")?.pop() else {
        return Err(moved(task));
    };
    if was == words {
        return Ok(told(
            format!("{words:?} already reads that way; nothing changed."),
            json!({ "id": id.to_string(), "title": task.title, "reworded": 0 }),
        ));
    }
    let written = store
        .write_unless(
            vec![Op::StepText {
                id,
                d: StepText {
                    step,
                    text: words.clone(),
                },
            }],
            |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    unsteady(now) || now.step(step).is_none_or(|one| one.done || one.text != was)
                })
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let page = super::worded::worded(paths, &mut store, id, |body, _| {
        stages::reworded(body, task, step, &words)
    });
    let unsaid = match task.step(step).is_some_and(|one| one.said) {
        true => {
            " Your word that it was done went with the old words: tick it again with \
                  `task_edit_steps` if the new ones are done too."
        }
        false => "",
    };
    Ok(told(
        format!(
            "Reworded {was:?} to {words:?} on {:?}.{unsaid}{page}",
            task.title
        ),
        json!({ "id": id.to_string(), "title": task.title, "reworded": 1 }),
    ))
}

pub(super) fn unplan(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let (said, wanted) = steps_asked(args, "unplanning", "each step to take off")?;
    let to_person = args.get("to_person").and_then(Value::as_bool) == Some(true);
    let another = args.get("new").and_then(Value::as_bool) == Some(true);
    if another && !to_person {
        return Err(Refused::Tool(
            "`new` goes with `to_person`: it makes another part for the person instead of \
             reusing theirs. Nothing was moved."
                .into(),
        ));
    }
    if to_person && text(args, "to").is_some() {
        return Err(Refused::Tool(
            "`to` names a task and `to_person` hands the steps to the person's: send one of the \
             two. Nothing was moved."
                .into(),
        ));
    }
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(why) = already_said_done(task, "taking a step off") {
        return Err(why);
    }
    let chosen = open_steps(task, &wanted, "taken off")?;
    let handed = to_person || text(args, "to").is_some();
    // Handed on, a step's notes and records stay on this task; its page or its why could not.
    let held_back = move |task: &Task, step: StepId| match handed {
        true => task
            .step(step)
            .is_some_and(|one| one.paged || one.dropped.is_some()),
        false => task.step_kept(step),
    };
    if let Some((step, words)) = chosen.iter().find(|(step, _)| held_back(task, *step)) {
        return Err(Refused::Tool(match handed {
            true => format!(
                "{words:?} has its own page or a reason it was set aside, and handing it on would \
                 leave them behind; nothing was taken off."
            ),
            false if task.step(*step).is_some_and(|one| one.dropped.is_some()) => format!(
                "{words:?} is discarded, with why, so it is not removed: it stays in sight."
            ),
            false => format!(
                "{words:?} has notes, records or a page, so it is not removed: discard it with \
                 `why` and it stays in sight."
            ),
        }));
    }
    let staying = chosen
        .iter()
        .filter(|(step, _)| task.step_kept(*step))
        .count();
    let ids: Vec<StepId> = chosen.iter().map(|(step, _)| *step).collect();
    let words: Vec<String> = chosen.iter().map(|(_, words)| words.clone()).collect();
    let handing = match (text(args, "to"), to_person) {
        (Some(other), _) => {
            let (there, other) = handed_to(&state, id, &other)?;
            Some(Companion::Held(there, other))
        }
        (None, true) => {
            let lang = tisty_core::Config::load(&paths.config_file())
                .ok()
                .flatten()
                .map_or_else(crate::i18n::Lang::default, |config| {
                    crate::i18n::Lang::detect(config.locale.as_deref())
                });
            Some(companion(
                &state,
                task,
                text(args, "title"),
                another,
                &words,
                lang,
            )?)
        }
        (None, false) => None,
    };
    let mut ops: Vec<Op> = ids
        .iter()
        .map(|step| Op::StepRemove {
            id,
            d: StepRef { step: *step },
        })
        .collect();
    let mother_of = |one: TaskId| state.tasks.get(&one).map(|up| up.title.clone());
    let (there, fresh_under, mother) = match handing {
        Some(Companion::Held(there, other)) => {
            let mut order = state.step_order_between(there, other.steps.last().map(|s| s.id), None);
            for words in &words {
                ops.push(Op::StepAdd {
                    id: there,
                    d: StepAdd {
                        step: ulid::Ulid::generate(),
                        text: words.clone(),
                        order: order.clone(),
                    },
                });
                order = tisty_core::order::after(&order);
            }
            let mother = other.part_of.and_then(mother_of);
            (Some((there, other.title.clone())), None, mother)
        }
        Some(Companion::Fresh(drafted, sought)) => {
            let there = (drafted.id, drafted.title.clone());
            ops.extend(drafted.ops);
            let mother = mother_of(sought.anchor);
            (Some(there), Some(sought), mother)
        }
        None => (None, None, None),
    };
    let target = there.as_ref().map(|(one, _)| *one);
    let written = store
        .write_unless(ops, |events| {
            let held = State::replay(events);
            let gone = |one: TaskId| held.tasks.get(&one).is_none_or(unsteady);
            gone(id)
                || (fresh_under.is_none() && target.is_some_and(gone))
                || fresh_under
                    .as_ref()
                    .is_some_and(|sought| gone(sought.anchor) || sought.found_in(&held))
                || held.tasks.get(&id).is_some_and(|now| {
                    !ids.iter().all(|one| {
                        now.step(*one).is_some_and(|step| !step.done) && !held_back(now, *one)
                    })
                })
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let mut page = super::worded::worded(paths, &mut store, id, |body, _| {
        Some(stages::unplanned(body, task, &ids))
    });
    if let Some(there) = target.filter(|_| fresh_under.is_none()) {
        let also = super::worded::worded(paths, &mut store, there, |was, now| {
            Some(stages::ticked(now, was))
        });
        if page.is_empty() {
            page = also;
        }
    }
    let left = task
        .steps
        .iter()
        .filter(|step| !step.done && step.dropped.is_none() && !ids.contains(&step.id))
        .count();
    let stays = match staying {
        0 => String::new(),
        1 if ids.len() == 1 => format!(
            " Its notes and records stay on {:?}, no longer on a step.",
            task.title
        ),
        n => format!(
            " The notes and records of {n} of them stay on {:?}, no longer on a step.",
            task.title
        ),
    };
    let part_of = mother
        .as_ref()
        .map_or_else(String::new, |up| format!(", a part of {up:?}"));
    let made = fresh_under.is_some();
    let said = match (&there, to_person, made) {
        (Some((_, other)), true, true) => format!(
            "Handed {} step(s) to the person's task {other:?}{part_of}, made for them now: it \
             never holds yours open. {left} left on {:?}; add a round still planned as steps, and call \
             `task_resolve` (`outcome: \"done\"`) once the whole task is done.{stays}{page}",
            ids.len(),
            task.title
        ),
        (Some((_, other)), true, false) => format!(
            "Handed {} step(s) to the person's task {other:?}{part_of}, at the end of its steps. \
             {left} left on {:?}; add a round still planned as steps, and call `task_resolve` (`outcome: \"done\"`) once the whole task is done.{stays}{page}",
            ids.len(),
            task.title
        ),
        (Some((_, other)), false, _) => format!(
            "Moved {} step(s) from {:?} to the end of {other:?}'s steps. {left} left on {:?}.{stays}{page}",
            ids.len(),
            task.title,
            task.title
        ),
        (None, _, _) => format!(
            "Took {} step(s) off {:?}. {left} left.{page}",
            ids.len(),
            task.title
        ),
    };
    let mut kept = json!({
        "id": id.to_string(),
        "title": task.title,
        "removed": ids.len(),
        "left": left,
        "to": target.map(|one| one.to_string()),
    });
    if to_person {
        kept["to_person"] = json!(true);
        kept["companion_made"] = json!(fresh_under.is_some());
    }
    Ok(told(said, kept))
}

fn handed_to<'a>(
    state: &'a State,
    from: TaskId,
    said: &str,
) -> Result<(TaskId, &'a Task), Refused> {
    let (there, other) = reaching(state, said)?;
    if there == from {
        return Err(Refused::Tool(
            "`to` names the same task the steps are on; nothing was moved.".into(),
        ));
    }
    if let Some(why) = already_said_done(other, "adding steps to it") {
        return Err(why);
    }
    Ok((there, other))
}

pub(super) fn reword_note(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("rewording a note needs a `task` id.".into()));
    };
    let (Some(entry), Some(body)) = (text(args, "note"), text(args, "body")) else {
        return Err(Refused::Tool(
            "rewording a note needs the `note` id, as `workspace_read` shows it in the journal, \
             and the new `body`. Taking a note out is the person's."
                .into(),
        ));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(why) = already_said_done(task, "rewording a note") {
        return Err(why);
    }
    let Some(note) = task.journal().find(|one| one.id.to_string() == entry) else {
        return Err(Refused::Tool(format!(
            "no note of {:?} has the id {entry}. `workspace_read` it with `notes: 0` to see each \
             note's id.",
            task.title
        )));
    };
    if let Some(why) = not_yours(&state, store.device(), task, note) {
        return Err(why);
    }
    let (entry, was) = (note.id, note.body.clone());
    if super::task_notes::note_length(&body) > super::task_notes::note_length(&was)
        && let Some(why) = super::task_notes::too_long_a_note(&state, task, &body, true)
    {
        return Err(why);
    }
    if was == body {
        return Ok(told(
            "The note already reads that way; nothing changed.".into(),
            json!({ "id": id.to_string(), "title": task.title, "note": entry.to_string() }),
        ));
    }
    let written = store
        .write_unless(
            vec![Op::TaskLogEdit {
                id,
                d: LogEdit { entry, body },
            }],
            |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    unsteady(now)
                        || now
                            .journal()
                            .find(|one| one.id == entry)
                            .is_none_or(|one| one.body != was)
                })
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!("Reworded a note on {:?}.", task.title),
        json!({ "id": id.to_string(), "title": task.title, "note": entry.to_string() }),
    ))
}

// A note is reworded only by whoever wrote it: this agent, through this same client.
fn not_yours(
    state: &State,
    me: &tisty_core::DeviceId,
    task: &Task,
    note: &tisty_core::model::LogEntry,
) -> Option<Refused> {
    let on = super::when(note.at);
    let title = &task.title;
    let by_an_agent = note
        .by
        .as_ref()
        .is_some_and(|by| state.assistants.contains(by));
    if !by_an_agent {
        return Some(Refused::Tool(format!(
            "the note of {on} on {title:?} is the person's, and rewording it is theirs; nothing \
             was written. `task_note` (`action: \"add\"`) what you found, and tell them."
        )));
    }
    let hand = super::resuming::hand;
    let mine = hand(super::jsonrpc::speaking_through().as_deref());
    if note.by.as_ref() == Some(me) && hand(note.via.as_deref()) == mine {
        return None;
    }
    let who = note
        .via
        .as_deref()
        .map(agent::client_named)
        .unwrap_or_else(|| "another assistant".to_string());
    Some(Refused::Tool(format!(
        "the note of {on} on {title:?} was written by {who}, not through this connection, and \
         only its writer rewords it; nothing was written. To set it right, `task_note` \
         (`action: \"add\"`) with `replaces` and its id."
    )))
}

fn unsteady(now: &Task) -> bool {
    !still_in_sight(now) || now.resolved.is_some()
}

fn open_steps(
    task: &Task,
    wanted: &[String],
    doing: &str,
) -> Result<Vec<(StepId, String)>, Refused> {
    let chosen = steps_named(task, wanted, doing, |step| !step.done)?;
    if let Some(step) = chosen.iter().find(|step| step.done) {
        return Err(Refused::Tool(format!(
            "{:?} is ticked, and a closed step is not yours to change; nothing was {doing}. If \
             you ticked it by mistake, untick it first with `task_edit_steps` (`action: \"untick\"`).",
            step.text
        )));
    }
    Ok(chosen
        .into_iter()
        .map(|step| (step.id, step.text.clone()))
        .collect())
}
