use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::event::{Op, TaskMove};
use tisty_core::model::{ListId, Task, TaskId};
use tisty_core::{Paths, State};

use super::asked::text;
use super::chores::{reaching, still_in_sight};
use super::jsonrpc::told;
use super::{Refused, hitch, lists, moved, opened};

enum Whole {
    Untouched,
    Under(TaskId),
    LetGo,
}

pub(super) fn move_task(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("moving needs a `task` id.".into()));
    };
    let whole = match args.get("part_of") {
        None => Whole::Untouched,
        Some(Value::Null) => Whole::LetGo,
        Some(_) => match text(args, "part_of").map(|one| one.parse::<TaskId>()) {
            Some(Ok(id)) => Whole::Under(id),
            _ => {
                return Err(Refused::Tool(
                    "`part_of` is the id of the task to hang this one under, or null to let it \
                     go. Use the `id` that `workspace_search` or `task_create` gave you."
                        .into(),
                ));
            }
        },
    };
    let listed = text(args, "list");
    if listed.is_none() && matches!(whole, Whole::Untouched) {
        return Err(Refused::Tool(
            "moving needs a `list` to put the task in, or `part_of`: a task to hang it under, \
             or null to let it go."
                .into(),
        ));
    }
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    let list = match &listed {
        Some(name) => Some(list_named(&state, name)?),
        None => None,
    };
    let part_of = match whole {
        Whole::Untouched => None,
        Whole::Under(up) => Some(Some(hung_under(&state, task, up)?)),
        Whole::LetGo => Some(None),
    };
    let held_by = task.part_of.and_then(|up| state.tasks.get(&up));
    let mut d = TaskMove {
        list: list.map(Some),
        part_of,
        ..Default::default()
    };
    if part_of == Some(None) {
        let Some(up) = held_by else {
            return Ok(told(
                format!(
                    "{:?} stands on its own already; nothing changed.",
                    task.title
                ),
                json!({ "id": id.to_string(), "title": task.title, "moved": false }),
            ));
        };
        if d.list.is_none()
            && task.list.is_none()
            && up.list.is_some()
            && state.filed_by_agents(task)
        {
            d.list = Some(up.list);
        }
    }
    if part_of.is_none_or(|up| up == task.part_of) && d.list.is_none_or(|one| one == task.list) {
        return Ok(told(
            format!(
                "{:?} is already where you asked; nothing changed.",
                task.title
            ),
            json!({ "id": id.to_string(), "title": task.title, "moved": false }),
        ));
    }
    let written = store
        .write_unless(vec![Op::TaskMove { id, d: d.clone() }], |events| {
            let held = State::replay(events);
            let next_gone = d.part_of.flatten().is_some_and(|up| {
                held.tasks
                    .get(&up)
                    .is_none_or(|now| !still_in_sight(now) || now.resolved.is_some())
            });
            next_gone || held.tasks.get(&id).is_none_or(|now| !still_in_sight(now))
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let list_name = |one: Option<ListId>| {
        one.and_then(|at| state.lists.get(&at)).map_or_else(
            || "the inbox".to_string(),
            |list| format!("the list {}", list.name),
        )
    };
    let mut said = Vec::new();
    match part_of {
        Some(Some(up)) => said.push(format!(
            "Hung {:?} under {:?} as one of its parts.",
            task.title,
            state.tasks.get(&up).map_or("", |one| one.title.as_str())
        )),
        Some(None) => {
            let seen = held_by.filter(|one| !one.hidden);
            let inherited = list.is_none() && d.list.is_some();
            let landed = match (seen, inherited) {
                (None, true) => "in the list its whole stood in".to_string(),
                _ => format!("in {}", list_name(d.list.unwrap_or(task.list))),
            };
            said.push(format!(
                "Let {:?} go from {}: it stands on its own, {landed}.",
                task.title,
                seen.map_or_else(|| "its whole".to_string(), |one| format!("{:?}", one.title)),
            ))
        }
        None => {}
    }
    if let Some(list) = list {
        said.push(format!(
            "Moved {:?} to {}.",
            task.title,
            list_name(Some(list))
        ));
    }
    Ok(told(
        said.join(" "),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "moved": true,
            "part_of": part_of.map(|up| up.map(|one| one.to_string())),
            "list": listed,
        }),
    ))
}

pub(super) fn list_named(state: &State, name: &str) -> Result<ListId, Refused> {
    match lists::called(state, name)
        .map_err(Refused::Tool)?
        .as_slice()
    {
        [one] if one.archived => Err(Refused::Tool(format!(
            "the list {name:?} is put away, so nothing new goes in it."
        ))),
        [one] => Ok(one.id),
        _ => Err(Refused::Tool(format!(
            "{name:?} matches more than one list. Send the whole name."
        ))),
    }
}

pub(super) fn hung_under(state: &State, task: &Task, up: TaskId) -> Result<TaskId, Refused> {
    let Some(whole) = state.tasks.get(&up).filter(|one| !one.folded()) else {
        return Err(super::dropped::refused(state, up)
            .unwrap_or_else(|| Refused::Tool(format!("no task here has the id {up}."))));
    };
    let repeats = |one: &Task| one.repeat.is_some() || one.after.is_some();
    let why = if up == task.id {
        Some("is the task itself, and a task is never a part of itself".to_string())
    } else if !whole.is_open() {
        Some("is closed, and a closed task takes no new parts".into())
    } else if whole.part_of.is_some() {
        Some("is itself a part, and a part holds no parts: one level only".into())
    } else if state.holds_parts(task.id) {
        Some(format!(
            "would hold {:?}, which has parts of its own: one level only, so let its parts go \
             first or hang them there one by one",
            task.title
        ))
    } else if repeats(whole) || repeats(task) {
        Some("comes back, or the task does, and something that never ends holds no parts".into())
    } else if whole.resolved.is_some() {
        Some(
            "has been said done or not to be done, and the person has not decided yet: a new \
             part would stand under that mark unlooked at"
                .into(),
        )
    } else {
        None
    };
    match why {
        Some(why) => Err(Refused::Tool(format!(
            "{:?} {why}. Nothing was moved.",
            whole.title
        ))),
        None => Ok(up),
    }
}
