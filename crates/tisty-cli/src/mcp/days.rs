use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::Pen;
use tisty_core::State;
use tisty_core::event::{Op, TaskPatch};
use tisty_core::model::DateSpec;

use super::asked::{day, in_order, text};
use super::chores::{seen_task, still_in_sight};
use super::jsonrpc::told;
use super::{Refused, history, hitch, moved, opened};
use tisty_core::api::tasks::standing;

pub(super) fn reschedule(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("moving a day needs a `task` id.".into()));
    };
    let on = day(args, "date")?;
    let owed = day(args, "deadline")?;
    let clears = |key: &str| args.get(key).is_some_and(Value::is_null);
    if on.is_none() && owed.is_none() && !clears("date") && !clears("deadline") {
        return Err(Refused::Tool(
            "moving a day needs a `date` or a `deadline`. Send null to take one off.".into(),
        ));
    }
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    if !task.is_open() {
        return Err(history(task));
    }
    // A mark said done judges the work, not the person's plan, so its days still move.
    if !super::owning::plans_reach(&state, task) {
        let asked: Vec<&str> = DAYS
            .into_iter()
            .filter(|key| args.get(key).is_some())
            .collect();
        return Err(Refused::Tool(format!(
            "{} nothing changed.",
            only_theirs(task, &asked)
        )));
    }
    let standing =
        |given: &Option<DateSpec>, key: &str, held: &Option<DateSpec>| match (given, clears(key)) {
            (Some(one), _) => Some(one.clone()),
            (None, true) => None,
            (None, false) => held.clone(),
        };
    in_order(on.as_ref(), owed.as_ref())?;
    let day_of = |one: &Option<DateSpec>| one.as_ref().map(|it| (it.at, it.has_time));
    if day_of(&standing(&on, "date", &task.date)) == day_of(&task.date)
        && day_of(&standing(&owed, "deadline", &task.deadline)) == day_of(&task.deadline)
    {
        return Ok(told(
            format!("{:?} already has those days; nothing changed.", task.title),
            json!({ "id": id.to_string(), "title": task.title, "moved": false }),
        ));
    }

    let was = (
        task.date.as_ref().map(|one| one.date().to_string()),
        task.deadline.as_ref().map(|one| one.date().to_string()),
    );
    let patch = TaskPatch {
        date: match (on.clone(), clears("date")) {
            (Some(one), _) => Some(Some(one)),
            (None, true) => Some(None),
            (None, false) => None,
        },
        deadline: match (owed.clone(), clears("deadline")) {
            (Some(one), _) => Some(Some(one)),
            (None, true) => Some(None),
            (None, false) => None,
        },
        ..Default::default()
    };
    let (had_on, had_owed) = (day_of(&task.date), day_of(&task.deadline));
    // Judged again under the lock: the person may have moved a day since it was read.
    let written = store
        .write_unless(vec![Op::TaskUpdate { id, d: patch }], |events| {
            let held = State::replay(events);
            held.tasks.get(&id).is_none_or(|now| {
                !still_in_sight(now)
                    || day_of(&now.date) != had_on
                    || day_of(&now.deadline) != had_owed
            })
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }

    let now = (
        on.as_ref().map(|one| one.date().to_string()),
        owed.as_ref().map(|one| one.date().to_string()),
    );
    let moved = |what: &str, was: &Option<String>, now: &Option<String>, cleared: bool| match (
        now, cleared,
    ) {
        (Some(one), _) => Some(format!(
            "{what} {} \u{2192} {one}",
            was.as_deref().unwrap_or("none")
        )),
        (None, true) => Some(format!(
            "{what} {} \u{2192} none",
            was.as_deref().unwrap_or("none")
        )),
        (None, false) => None,
    };
    let said = [
        moved("date", &was.0, &now.0, clears("date")),
        moved("deadline", &was.1, &now.1, clears("deadline")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");

    let due = standing(&owed, "deadline", &task.deadline);
    let gone = due.as_ref().map(DateSpec::date).filter(|due| {
        standing::standing_on(None, Some(*due), jiff::ZonedDateTime::now().date())
            == standing::Standing::Overdue
    });
    let mut kept = json!({
        "id": id.to_string(),
        "title": task.title,
        "date": standing(&on, "date", &task.date).map(|one| one.date().to_string()),
        "deadline": due.as_ref().map(|one| one.date().to_string()),
        "moved": true,
        "was": { "date": was.0, "deadline": was.1 },
    });
    // Said only when this call set the deadline: one kept from before is not news.
    let gone = gone.filter(|_| owed.is_some());
    if gone.is_some() {
        kept["overdue"] = json!(true);
    }
    Ok(told(
        match gone {
            Some(day) => format!(
                "Moved {:?}: {said}. Its deadline, {day}, has already gone, so it reads as \
                 overdue.",
                task.title
            ),
            None => format!("Moved {:?}: {said}.", task.title),
        },
        kept,
    ))
}

pub(super) const DAYS: [&str; 2] = ["date", "deadline"];

// Before the wider door the log lets an agent's day land only on a task an agent filed.
pub(super) fn only_theirs(task: &tisty_core::model::Task, keys: &[&str]) -> String {
    let named = keys
        .iter()
        .map(|key| format!("`{key}`"))
        .collect::<Vec<_>>()
        .join(" and ");
    format!(
        "Moving the {named} of a task the person wrote, as {:?} is, opens on {}; until then \
         tell them the new day;",
        task.title,
        super::when(tisty_core::AGENTS_WIDER_FROM)
    )
}
