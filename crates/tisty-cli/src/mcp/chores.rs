use serde_json::{Value, json};
use tisty_core::Paths;

use tisty_core::capture::{Draft, Rejected};
use tisty_core::event::{Body, LogAdd, Op, StepAdd, StepRef, TaskPatch};
use tisty_core::model::{Tag, Task, TaskId};
use tisty_core::{State, Store};
use ulid::Ulid;

use super::asked::{
    Takes, day, in_order, moments, only_what_it_takes, ranked, short_and_plain, strings, text,
};
use super::jsonrpc::told;
use super::mistaken::not_a_task_id;
use super::{
    INBOX_TAG, Refused, already, gone, history, hitch, how_it_ended, moved, opened, order, said,
    when,
};

/// Eight tasks in one call instead of eight calls: what the door costs an agent is mostly the
/// conversation it has to send again each time, not the writing.
pub(super) fn propose(
    paths: &Paths,
    taken: Option<&Takes>,
    args: &Value,
) -> Result<Value, Refused> {
    let Some(many) = args.get("tasks") else {
        if text(args, "title").is_none() {
            return Err(Refused::Tool(
                "send a `title` for one task, or `tasks` for several.".into(),
            ));
        }
        return proposed(paths, taken, args);
    };
    let Some(many) = many.as_array() else {
        return Err(Refused::Tool(
            "`tasks` is a list of what you want to propose. One on its own needs no list at all."
                .into(),
        ));
    };
    if let Some(beside) = args
        .as_object()
        .and_then(|all| all.keys().find(|key| *key != "tasks"))
    {
        return Err(Refused::Tool(format!(
            "with `tasks`, every field goes inside each task, so `{beside}` beside them would be \
             lost. Nothing was written."
        )));
    }
    if many.is_empty() {
        return Err(Refused::Tool(
            "`tasks` came empty, so nothing was written.".into(),
        ));
    }
    if many.len() > DRAFTS_AT_MOST {
        return Err(Refused::Tool(format!(
            "{} is more than the {DRAFTS_AT_MOST} tasks one call takes. Send them in rounds.",
            many.len()
        )));
    }
    if many.iter().any(|one| !one.is_object()) {
        return Err(Refused::Tool(
            "every entry in `tasks` is a task of its own, written the same way a single one is."
                .into(),
        ));
    }

    let mut done: Vec<Value> = Vec::with_capacity(many.len());
    let (mut written, mut already, mut turned) = (0, 0, 0);
    for one in many {
        match one_of_many(paths, taken, one) {
            Ok(said) => {
                let mut kept = said
                    .get("structuredContent")
                    .cloned()
                    .unwrap_or(Value::Null);
                if let Some(fields) = kept.as_object_mut() {
                    fields.remove("said");
                    if fields.get("title").is_none_or(Value::is_null) {
                        fields.insert("title".into(), json!(text(one, "title")));
                    }
                }
                if kept.get("proposed") == Some(&json!(true)) {
                    written += 1;
                } else if kept.get("dropped_alike").is_some() {
                    turned += 1;
                } else {
                    already += 1;
                }
                done.push(kept);
            }
            Err(Refused::Tool(said) | Refused::Unable(said) | Refused::Missing(said)) => {
                turned += 1;
                done.push(json!({
                    "title": text(one, "title"),
                    "proposed": false,
                    "refused": said,
                }));
            }
            Err(other) => return Err(other),
        }
    }

    let stepped = done
        .iter()
        .filter(|one| {
            one.get("steps")
                .and_then(Value::as_u64)
                .is_some_and(|n| n > 0)
        })
        .count();
    Ok(told(
        format!(
            "{written} written, {already} already there, {turned} turned away.\n{}{}",
            done.iter()
                .map(|one| match one.get("refused").and_then(Value::as_str) {
                    Some(why) => format!("{} — {why}", said(one, "title")),
                    None => {
                        let id = one
                            .get("id")
                            .and_then(Value::as_str)
                            .map_or_else(String::new, |id| format!(" [{id}]"));
                        let idea = match one.get("from_idea").is_some() {
                            true => ", and the idea it came from left the Ideas sheet",
                            false => "",
                        };
                        let parts = match one.get("parts_from_ideas").and_then(Value::as_u64) {
                            Some(n) => {
                                format!(
                                    ", and {n} idea(s) its parts came from left the Ideas sheet"
                                )
                            }
                            None => String::new(),
                        };
                        let hidden = if one.get("hidden").is_some() {
                            ", already created and put out of sight by the person".to_string()
                        } else if one.get("erased").is_some() {
                            ", already created and erased by the person".to_string()
                        } else if let Some(card) = one.get("dropped_alike") {
                            format!(
                                ", not written: {} `again` creates it anyway",
                                super::dropped::told(card)
                            )
                        } else if one.get("collided").is_some() {
                            ", not written: a part's source got a task meanwhile".to_string()
                        } else if let Some(day) = one.get("closed") {
                            format!(
                                ", already created and closed on {}",
                                day.as_str().unwrap_or_default()
                            )
                        } else if let Some(day) = one.get("said_on").and_then(Value::as_str) {
                            format!(
                                ", already there and said {} on {day}, waiting for the person: \
                                 {SAID_DONE_WAY_OUT}",
                                said(one, "said_as")
                            )
                        } else if one["proposed"] == json!(false) {
                            ", already there".to_string()
                        } else {
                            String::new()
                        };
                        let gone = match one.get("overdue") == Some(&json!(true)) {
                            true => ", past its deadline already, so read as overdue",
                            false => "",
                        };
                        format!("{:?}{id}{hidden}{gone}{idea}{parts}", said(one, "title"))
                    }
                })
                .collect::<Vec<_>>()
                .join("\n"),
            match stepped {
                0 => String::new(),
                n => format!(
                    "\n{n} of them carry steps: tick each with `task_edit_steps` as you do it, `task_resolve` (`outcome: \"done\"`) when all are."
                ),
            },
        ),
        json!({ "tasks": done, "written": written, "refused": turned }),
    ))
}

fn told_of(title: &str, id: &str, landed: Option<&str>) -> serde_json::Map<String, Value> {
    let mut kept = serde_json::Map::new();
    kept.insert(
        "for_the_person".into(),
        json!(match landed {
            Some(name) => format!("the task {title:?}, in the list {name}"),
            None => format!("the task {title:?}, in the inbox"),
        }),
    );
    kept.insert(
        "link_for_the_person".into(),
        json!(super::linked_task(title, id)),
    );
    kept
}

pub(super) fn proposed(
    paths: &Paths,
    taken: Option<&Takes>,
    args: &Value,
) -> Result<Value, Refused> {
    let Some(title) = text(args, "title") else {
        return Err(Refused::Tool("a task needs a `title`.".into()));
    };
    let Some(for_person) = whose(args)? else {
        return Err(Refused::Tool(format!(
            "a task needs `for`. {WHOSE} Nothing was written."
        )));
    };
    steps_fit(&strings(args, "steps")?)?;
    let (state, mut store) = opened(paths)?;

    let again = args.get("again").and_then(Value::as_bool).unwrap_or(false);
    if let Some(source) = text(args, "source")
        && let Some(held) = already(&state, &source)
        && state.is_erased(held)
        && !again
    {
        return Ok(told(
            "Already a task from that source, and erased since: the person let it go. Nothing \
             was written. Only if they want it back, propose it once more with `again` set."
                .into(),
            json!({ "id": held.to_string(), "proposed": false, "erased": true }),
        ));
    }
    if let Some(source) = text(args, "source")
        && let Some(held) = already(&state, &source)
        && let Some(task) = state.tasks.get(&held).filter(|one| one.hidden)
        && (task.is_open() || !again)
    {
        return Ok(told(
            format!(
                "Already a task from that source, and the person put it out of sight. Nothing \
                 was written. {}",
                out_of_sight_again(task)
            ),
            json!({ "id": null, "title": title, "proposed": false, "hidden": true }),
        ));
    }
    if let Some(source) = text(args, "source")
        && let Some(held) = already(&state, &source)
        && state.tasks.get(&held).is_some_and(Task::is_dropped)
        && !again
    {
        return Ok(told(
            format!(
                "{LET_GO} Nothing was written. Only if they want it back, propose it once more \
                 with `again` set."
            ),
            json!({ "id": null, "title": title, "proposed": false, "let_go": true }),
        ));
    }
    if let Some(source) = text(args, "source")
        && let Some(held) = already(&state, &source)
        && let Some(task) = state.tasks.get(&held).filter(|one| !one.folded())
        && !(again && !task.is_open())
    {
        return Ok(already_from_source(task));
    }
    if !again && let Some(task) = super::dropped::alike(&state, &title) {
        let card = super::dropped::card(&state, task);
        return Ok(told(
            format!(
                "Nothing was written: {} If this is other work, or the person asks for it back, \
                 propose it once more with `again` set, saying in the description how it differs.",
                super::dropped::told(&card)
            ),
            json!({ "id": null, "title": title, "proposed": false, "dropped_alike": card }),
        ));
    }

    let whole = super::wholes::whole_named(&state, args)?;
    let mine = drafted(&state, args, &title, whole, for_person)?;
    let parts = super::wholes::parts_drafted(&state, taken, args, &mine, again)?;
    let (id, planned) = (mine.id, mine.planned);
    let gone = super::filed_said::deadline_gone(&mine);
    let tagged = super::filed_said::tags_said(&mine, for_person);
    let (parted, parts_gone) = super::filed_said::parts_told(&parts);
    let sourced: Vec<String> = parts.iter().filter_map(|one| one.source.clone()).collect();
    let part_sources: Vec<(String, String)> = parts
        .iter()
        .filter_map(|one| Some((one.title.clone(), one.source.clone()?)))
        .collect();
    let parts_from = sourced.clone();
    let mut ops = mine.ops;
    for one in parts {
        ops.extend(one.ops);
    }

    let source = text(args, "source");
    let taken = source.clone();
    // Checked again under the lock: two agents reading one thread must not both get through.
    let written = store
        .append_batch_unless(ops, move |events| {
            if taken.is_none() && sourced.is_empty() {
                return false;
            }
            let held = State::replay(events);
            taken
                .iter()
                .chain(sourced.iter())
                .any(|one| standing(&held, one, again).is_some())
        })
        .map_err(hitch)?;

    let Some(_) = written else {
        let held = State::replay(&store.read_all().map_err(hitch)?);
        let blocking = source
            .as_deref()
            .and_then(|one| standing(&held, one, again));
        let task = blocking
            .and_then(|id| held.tasks.get(&id))
            .filter(|one| !one.hidden);
        if blocking.is_none()
            && let Some((from, part)) = parts_from.iter().find_map(|one| {
                standing(&held, one, again)
                    .and_then(|id| held.tasks.get(&id))
                    .map(|part| (one, part))
            })
        {
            return Ok(told(
                format!(
                    "A part's source, {from:?}, was proposed meanwhile, as the task {:?} [{}]. \
                     Nothing was written — neither the task nor any of its parts.",
                    part.title, part.id
                ),
                json!({ "id": null, "proposed": false, "collided": part.id.to_string() }),
            ));
        }
        return Ok(told(
            match task {
                Some(task) => format!(
                    "Already a task from that source, as the task {:?} [{}]. Nothing was \
                     written.{}",
                    task.title,
                    task.id,
                    said_done_way_out(task)
                ),
                None => "Already a task from that source. Nothing was written.".into(),
            },
            json!({
                "id": task.map(|one| one.id.to_string()),
                "title": task.map(|one| one.title.clone()),
                "proposed": false,
            }),
        ));
    };
    let from_idea = source
        .as_deref()
        .and_then(|one| super::ideas::made_a_task(paths, &state, &mut store, one));
    let parts_from_ideas: Vec<(String, super::ideas::Filed)> = part_sources
        .iter()
        .filter_map(|(part, source)| {
            let fresh = opened(paths).ok().map(|(now, _)| now);
            let now = fresh.as_ref().unwrap_or(&state);
            super::ideas::made_a_task(paths, now, &mut store, source).map(|one| (part.clone(), one))
        })
        .collect();
    let landed = text(args, "list").or_else(|| {
        mothers_list(&state, whole)
            .and_then(|id| state.lists.get(&id))
            .map(|one| one.name.clone())
    });
    let where_at = match &landed {
        Some(name) => format!("in {name}"),
        None => "in the inbox".to_string(),
    };
    let mut kept = told_of(&title, &id.to_string(), landed.as_deref());
    kept.insert("id".into(), json!(id.to_string()));
    kept.insert("title".into(), json!(title));
    if let Some(landed) = &landed {
        kept.insert("list".into(), json!(landed));
    }
    kept.insert("proposed".into(), json!(true));
    if planned > 0 {
        kept.insert("steps".into(), json!(planned));
    }
    if !parted.is_empty() {
        kept.insert("parts".into(), json!(parted));
    }
    let mut parts_said = match &gone {
        Some(day) => {
            kept.insert("overdue".into(), json!(true));
            format!(" Its deadline, {day}, has already gone, so it reads as overdue.")
        }
        None => String::new(),
    };
    parts_said.push_str(&match parted.len() {
        0 => String::new(),
        n => format!(
            " It holds {n} part(s), each a task of its own: `workspace_read` it to see them."
        ),
    });
    parts_said.push_str(&parts_gone);
    if landed.is_none() && whole.is_none() {
        parts_said.push_str(&super::placing::loose_task(&state, &title));
    }
    if let Some(moved) = from_idea {
        parts_said.push_str(&moved.said);
        if moved.off {
            kept.insert("from_idea".into(), json!(moved.said.trim()));
        }
    }
    for (part, moved) in &parts_from_ideas {
        parts_said.push_str(&format!(" For its part {part:?}:{}", moved.said));
    }
    let parts_off = parts_from_ideas.iter().filter(|(_, one)| one.off).count();
    if parts_off > 0 {
        kept.insert("parts_from_ideas".into(), json!(parts_off));
    }
    kept.insert(
        "for".into(),
        json!(if for_person { "person" } else { "agent" }),
    );
    if for_person {
        return Ok(told(
            format!(
                "Created the task {title:?} {where_at} for the person{}{}: it waits among theirs, \
                 and a `task_edit_steps` (`action: \"tick\"`) of yours on it only gives your \
                 word.{parts_said} [{id}]",
                match tagged.is_empty() {
                    true => String::new(),
                    false => format!(", tagged {tagged}"),
                },
                match planned {
                    0 => String::new(),
                    n => format!(", with {n} step(s)"),
                }
            ),
            Value::Object(kept),
        ));
    }
    Ok(told(
        match planned {
            0 => format!(
                "Created the task {title:?} {where_at}, tagged {tagged}.{parts_said} [{id}]"
            ),
            n => format!(
                "Created the task {title:?} {where_at}, tagged {tagged}, with {n} step(s): \
                 tick each with `task_edit_steps` as you do it, `task_resolve` (`outcome: \"done\"`) \
                 when all are.{parts_said} [{id}]"
            ),
        },
        Value::Object(kept),
    ))
}

fn already_from_source(task: &Task) -> Value {
    let (said, kept) = match task.completed_at.filter(|_| !task.is_open()) {
        Some(at) => (
            format!(
                "Already a task from that source, and closed on {}: {:?}. {}. If the \
                 person wants it done again, propose it once more with `again` set, saying \
                 in the description how this one ended. Nothing was written.",
                when(at),
                task.title,
                how_it_ended(task)
            ),
            json!({ "id": task.id.to_string(), "title": task.title, "proposed": false, "closed": when(at) }),
        ),
        None => match &task.resolved {
            Some(word) => (
                format!(
                    "Already a task from that source: {:?}, already said {} on {} and \
                     waiting for the person. Nothing was written: {SAID_DONE_WAY_OUT}.",
                    task.title,
                    marked_as(word),
                    when(word.at)
                ),
                json!({
                    "id": task.id.to_string(),
                    "title": task.title,
                    "proposed": false,
                    "said_as": marked_as(word),
                    "said_on": when(word.at),
                }),
            ),
            None => (
                format!(
                    "Already a task from that source: {:?}. Nothing was written.",
                    task.title
                ),
                json!({ "id": task.id.to_string(), "title": task.title, "proposed": false }),
            ),
        },
    };
    told(said, kept)
}

pub(super) fn standing(held: &State, source: &str, again: bool) -> Option<TaskId> {
    already(held, source).filter(|id| {
        held.is_erased(*id) && !again
            || held
                .tasks
                .get(id)
                .is_some_and(|task| task.is_open() || !again)
    })
}

pub(super) struct Drafted {
    pub(super) id: TaskId,
    pub(super) title: String,
    pub(super) source: Option<String>,
    pub(super) ops: Vec<Op>,
    pub(super) planned: usize,
    pub(super) for_person: bool,
}

pub(super) const WHOSE: &str = "`for` says whose task it is: \"agent\" when you will do it and \
    check it yourself, \"person\" when only they can — a manual test, a real device, publishing, \
    merging, a decision. A task is yours or the person's, never both: what only they can do goes \
    in their own task.";

pub(super) fn whose(args: &Value) -> Result<Option<bool>, Refused> {
    match args.get("for") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(one)) if one == "agent" => Ok(Some(false)),
        Some(Value::String(one)) if one == "person" => Ok(Some(true)),
        Some(other) => Err(Refused::Tool(format!(
            "`for` is \"agent\" or \"person\", not {other}. {WHOSE} Nothing was written."
        ))),
    }
}

fn filing(state: &State, args: &Value) -> Result<Option<tisty_core::capture::Filing>, Refused> {
    let Some(name) = text(args, "list") else {
        return Ok(None);
    };
    if !super::new_lists::asked(args)? || super::new_lists::exists(state, &name) {
        return Ok(Some(tisty_core::capture::Filing::Named(name)));
    }
    super::new_lists::not_alike(state, &name)?;
    Ok(Some(tisty_core::capture::Filing::Marked(name)))
}

// A part with no list of its own goes in its mother's, as the app files one; a put-away list takes nothing new.
fn mothers_list(state: &State, part_of: Option<TaskId>) -> Option<tisty_core::ListId> {
    part_of
        .and_then(|id| state.tasks.get(&id))
        .and_then(|mother| mother.list)
        .filter(|list| state.lists.get(list).is_some_and(|one| !one.archived))
}

/// One task's events, written nowhere yet, so a whole and its parts land in one transaction.
pub(super) fn drafted(
    state: &State,
    args: &Value,
    title: &str,
    part_of: Option<TaskId>,
    for_person: bool,
) -> Result<Drafted, Refused> {
    steps_fit(&strings(args, "steps")?)?;
    let on = day(args, "date")?;
    let owed = day(args, "deadline")?;
    in_order(on.as_ref(), owed.as_ref())?;

    let mut tags: Vec<Tag> = Vec::new();
    for one in strings(args, "tags")?
        .iter()
        .filter_map(|said| Tag::written(said).ok())
    {
        if !tags.contains(&one) {
            tags.push(one);
        }
    }
    if let Ok(mine) = Tag::new(INBOX_TAG)
        && !tags.contains(&mine)
    {
        tags.push(mine);
    }

    let repeat = super::routines::repeat_asked(
        args,
        part_of.is_some(),
        on.as_ref().map(tisty_core::DateSpec::date),
    )?;
    let draft = Draft {
        title: title.to_string(),
        date: on,
        deadline: owed,
        priority: ranked(args)?,
        filing: match filing(state, args)? {
            None => mothers_list(state, part_of).map(tisty_core::capture::Filing::Kept),
            said => said,
        },
        tags,
        repeat,
        source: text(args, "source"),
    };
    let plan =
        tisty_core::capture::plan(state, draft).map_err(|e| with_the_names(refused(e), state))?;
    let id = plan.task;
    let mut ops = plan.ops;
    if let Some(body) = text(args, "description") {
        ops.push(Op::TaskDescribe {
            id,
            d: Body { body: Some(body) },
        });
    }
    let bells = moments(args, "remind")?;
    if !bells.is_empty() {
        ops.push(Op::TaskUpdate {
            id,
            d: TaskPatch {
                reminders: Some(bells),
                ..Default::default()
            },
        });
    }
    let mut step = order::first();
    let mut planned = 0;
    for one in strings(args, "steps")? {
        planned += 1;
        ops.push(Op::StepAdd {
            id,
            d: StepAdd {
                step: Ulid::generate(),
                text: one,
                order: step.clone(),
            },
        });
        step = order::after(&step);
    }
    for op in &mut ops {
        if let Op::TaskAdd { id: born, d } = op
            && *born == id
        {
            d.part_of = part_of;
            d.for_person = for_person;
        }
    }
    Ok(Drafted {
        id,
        title: title.to_string(),
        source: text(args, "source"),
        ops,
        planned,
        for_person,
    })
}

pub(super) fn remind(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("a reminder needs a `task` id.".into()));
    };
    let bells = moments(args, "at")?;
    if bells.is_empty() {
        return Err(Refused::Tool(
            "a reminder needs `add_reminders`, a day and an hour like 2026-08-31T09:00.".into(),
        ));
    }
    let (state, mut store) = opened(paths)?;
    let Ok(id) = said.parse::<TaskId>() else {
        return Err(Refused::Tool(not_a_task_id(&state, &said)));
    };
    let Some(task) = state.tasks.get(&id).filter(|one| !one.folded()) else {
        return Err(gone(&state, &said));
    };
    if !task.is_open() {
        return Err(history(task));
    }
    let mut all = task.reminders.clone();
    let mut added = 0;
    for one in bells {
        if !all.iter().any(|kept| kept.at == one.at) {
            all.push(one);
            added += 1;
        }
    }
    if added == 0 {
        return Ok(told(
            format!("{:?} was already set to ring then.", task.title),
            json!({ "id": id.to_string(), "title": task.title, "added": false }),
        ));
    }
    all.sort_by_key(|one| one.at);
    store
        .append(Op::TaskUpdate {
            id,
            d: TaskPatch {
                reminders: Some(all.clone()),
                ..Default::default()
            },
        })
        .map_err(hitch)?;
    Ok(told(
        format!("{:?} will ring {added} time(s) more.", task.title),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "added": true,
            "reminders": all.iter().map(|one| one.at.to_string()).collect::<Vec<_>>(),
        }),
    ))
}

pub(super) fn describe(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("describing needs a `task` id.".into()));
    };
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool(
            "describing needs `description`, in the Tisty language.".into(),
        ));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    if let Some(why) = already_said_done(task, "writing a description") {
        return Err(why);
    }
    let had = task.description.clone();
    let written = store
        .append_batch_unless(
            vec![Op::TaskDescribe {
                id,
                d: Body {
                    body: Some(body.clone()),
                },
            }],
            |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    !still_in_sight(now) || now.resolved.is_some() || now.description != had
                })
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let page = super::worded::worded(paths, &mut store, id, |was, _| {
        Some(tisty_core::task_docs::described(was, &body))
    });
    let (said_was, was) = super::filed_said::replaced(had.as_deref());
    Ok(told(
        format!("Described {:?}{said_was}.{page}", task.title),
        json!({ "id": id.to_string(), "title": task.title, "was": was }),
    ))
}

pub(super) fn plan(paths: &Paths, args: &Value) -> Result<Value, Refused> {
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
    if let Some(refusal) = already_said_done(task, "adding a step") {
        return Err(refusal);
    }
    let mut ops = Vec::with_capacity(steps.len());
    let mut order = state.step_order_between(id, task.steps.last().map(|s| s.id), None);
    for one in &steps {
        ops.push(Op::StepAdd {
            id,
            d: StepAdd {
                step: Ulid::generate(),
                text: one.clone(),
                order: order.clone(),
            },
        });
        order = order::after(&order);
    }
    let written = store
        .append_batch_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks
                .get(&id)
                .is_none_or(|now| !still_in_sight(now) || now.resolved.is_some())
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let _ = super::worded::worded(paths, &mut store, id, |was, now| {
        Some(tisty_core::stages::ticked(now, was))
    });
    Ok(told(
        format!("Planned {} step(s) on {:?}.", steps.len(), task.title),
        json!({ "id": id.to_string(), "title": task.title, "added": steps.len() }),
    ))
}

pub(super) fn tick(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let (said, wanted) = steps_asked(args, "ticking", "each step you did")?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    super::leading::may_state(paths, id, &task.title)?;
    if !state.agents_own(task) {
        return vouch(store, id, task, &wanted);
    }
    if let Some(refusal) = already_said_done(task, "ticking") {
        return Err(refusal);
    }
    let chosen = steps_named(task, &wanted, "ticked", |step| !step.done)?;
    let (already, fresh): (Vec<&tisty_core::model::Step>, Vec<&tisty_core::model::Step>) =
        chosen.iter().partition(|step| step.done);
    if !fresh.is_empty() {
        let ids: Vec<tisty_core::model::StepId> = fresh.iter().map(|step| step.id).collect();
        let ops = ids
            .iter()
            .map(|step| Op::StepDone {
                id,
                d: StepRef { step: *step },
            })
            .collect();
        // Judged again under the lock: a step the person ticked meanwhile is not ticked twice.
        let written = store
            .append_batch_unless(ops, |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    !still_in_sight(now)
                        || now.resolved.is_some()
                        || now
                            .steps
                            .iter()
                            .any(|step| step.done && ids.contains(&step.id))
                })
            })
            .map_err(hitch)?;
        if written.is_none() {
            return Err(moved(task));
        }
        let _ = super::worded::worded(paths, &mut store, id, |was, now| {
            Some(tisty_core::stages::ticked(now, was))
        });
    }
    let left = task
        .steps
        .iter()
        .filter(|step| ahead(step) && !fresh.iter().any(|one| one.id == step.id))
        .count();
    let mut ticked = task.clone();
    for step in ticked
        .steps
        .iter_mut()
        .filter(|step| fresh.iter().any(|one| one.id == step.id))
    {
        step.done = true;
        step.dropped = None;
    }
    let up_next = up_next_named(&state, &ticked);
    let mut said = match fresh.len() {
        0 => format!("Nothing new ticked on {:?}: ", task.title),
        n => format!("Ticked {n} step(s) on {:?}. ", task.title),
    };
    for step in fresh.iter().filter(|step| step.dropped.is_some()) {
        said.push_str(&format!(
            "{:?} was discarded; ticking it says it was done after all, and it is no longer \
             discarded. ",
            step.text
        ));
    }
    if !already.is_empty() {
        said.push_str(&format!("{} ticked already. ", already.len()));
    }
    let parts = super::saying::open_parts(&state, id);
    said.push_str(&match (left, &up_next) {
        (0, _) if parts > 0 => format!(
            "None left here, but {parts} part(s) of yours are still open: say each done with \
             `task_resolve` as you finish it, or hand the person's to them with `task_edit_steps` \
             (`action: \"remove\"`, `to_person: true`); then this one."
        ),
        (0, _) => format!(
            "None left: call `task_resolve` (`outcome: \"done\"`) once the work is done and \
             proven, {}. Do not wait for merging; say plainly what is not published.",
            proof_asked(&state, task)
        ),
        (_, Some(_)) if let Some(part) = part_up_next(&state, &ticked) => {
            format!("{left} still unticked; up next: {part}.")
        }
        (_, Some(up_next)) => format!("{left} still unticked; up next: {up_next:?}."),
        (_, None) => format!("{left} still unticked."),
    });
    Ok(told(
        said,
        json!({
            "id": id.to_string(),
            "title": task.title,
            "ticked": fresh.len(),
            "already": already.len(),
            "left": left,
            "up_next": up_next,
        }),
    ))
}

pub(super) fn untick(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let (said, wanted) = steps_asked(args, "unticking", "each step an agent ticked by mistake")?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = reaching(&state, &said)?;
    let its_own_ticks = |step: &tisty_core::model::Step| step.done && step.by_agent;
    let only_its_own_ticks = steps_named(task, &wanted, "unticked", its_own_ticks)
        .is_ok_and(|chosen| chosen.iter().all(|step| its_own_ticks(step)));
    if !state.agents_own(task) && !only_its_own_ticks {
        return unsay(store, id, task, &wanted);
    }
    if let Some(refusal) = already_said_done(task, "unticking") {
        return Err(refusal);
    }
    let chosen = steps_named(task, &wanted, "unticked", |step| step.by_agent)?;
    if let Some(step) = chosen.iter().find(|step| step.done && !step.by_agent) {
        return Err(Refused::Tool(format!(
            "{:?} was ticked by the person, and taking it back is theirs; nothing was \
             unticked. Say what you found with `task_note`.",
            step.text
        )));
    }
    let (fresh, already): (Vec<&tisty_core::model::Step>, Vec<&tisty_core::model::Step>) =
        chosen.iter().partition(|step| step.done);
    if !fresh.is_empty() {
        let ids: Vec<tisty_core::model::StepId> = fresh.iter().map(|step| step.id).collect();
        let ops = ids
            .iter()
            .map(|step| Op::StepUndone {
                id,
                d: StepRef { step: *step },
            })
            .collect();
        let written = store
            .append_batch_unless(ops, |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    !still_in_sight(now)
                        || now.resolved.is_some()
                        || !ids.iter().all(|one| {
                            now.step(*one)
                                .is_some_and(|step| step.done && step.by_agent)
                        })
                })
            })
            .map_err(hitch)?;
        if written.is_none() {
            return Err(moved(task));
        }
        let _ = super::worded::worded(paths, &mut store, id, |was, now| {
            Some(tisty_core::stages::ticked(now, was))
        });
    }
    let left = task.steps.iter().filter(|step| ahead(step)).count() + fresh.len();
    let mut said = match fresh.len() {
        0 => format!("Nothing unticked on {:?}: ", task.title),
        n => format!("Unticked {n} step(s) on {:?}. ", task.title),
    };
    if !already.is_empty() {
        said.push_str(&format!("{} were not ticked. ", already.len()));
    }
    said.push_str(&format!("{left} unticked now."));
    Ok(told(
        said,
        json!({
            "id": id.to_string(),
            "title": task.title,
            "unticked": fresh.len(),
            "already": already.len(),
            "left": left,
        }),
    ))
}

pub(super) fn note(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool("a note needs a `body`.".into()));
    };
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("a note needs a `task` id.".into()));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    if !task.is_open() {
        return Err(history(task));
    }
    if let Some(why) = too_long_a_note(&state, task, &body, false) {
        return Err(why);
    }
    let replaces = super::task_state::replacing(&state, task, args)?;
    let step = match text(args, "step") {
        Some(one) => Some(step_noted(task, &one)?),
        None => None,
    };

    let important = args.get("important").and_then(Value::as_bool) == Some(true);
    let zone = jiff::tz::TimeZone::system();
    let noted = Ulid::generate();
    let mut ops = vec![Op::TaskLog {
        id,
        d: LogAdd::new(noted, body)
            .in_zone(zone.iana_name().map(str::to_string))
            .replacing(replaces)
            .on_step(step.map(|one| one.id)),
    }];
    // Written with the note in one batch, so the mark never lands on a note not there yet.
    if important {
        ops.push(Op::TaskMark {
            id,
            d: tisty_core::event::Mark::new(noted, true),
        });
    }
    store.append_batch(ops).map_err(hitch)?;
    let mut kept = json!({ "id": id.to_string(), "title": task.title, "note": noted.to_string() });
    if important {
        kept["important"] = json!(true);
    }
    if let Some(step) = step {
        kept["step"] = json!(super::layer_refs::Refs::of(task).of_id(step.id));
    }
    let said = match replaces.and_then(|old| task.entry(old)) {
        Some(old) => {
            kept["replaces"] = json!(old.id.to_string());
            format!(
                "Noted on {:?}, replacing the note of {}: it stays in the history, read as replaced.",
                task.title,
                when(old.at)
            )
        }
        None => format!("Noted on {:?}.", task.title),
    };
    let said = match step {
        Some(step) => format!("{said} It is on the step {:?}.", step.text),
        None => said,
    };
    let said = match important {
        true => format!(
            "{said} Marked important: the index lists it under «Marked important» by its first line."
        ),
        false => said,
    };
    Ok(told(said, kept))
}

/// A note's paths outside backticks read back as [path]: its answer says so while it can be reworded.
pub(super) fn unpathed_told(mut answer: Value, body: &str) -> Value {
    let many = unpathed_on_read(body);
    if many == 0 {
        return answer;
    }
    let paths = match many {
        1 => "1 path outside backticks".to_string(),
        _ => format!("{many} paths outside backticks"),
    };
    let told = format!(
        " {paths} will read back as [path]; reword the note with them in backticks to keep them."
    );
    for at in ["/content/0/text", "/structuredContent/said"] {
        if let Some(Value::String(text)) = answer.pointer_mut(at) {
            text.push_str(&told);
        }
    }
    if let Some(fields) = answer["structuredContent"].as_object_mut() {
        fields.insert("unpathed".into(), json!(many));
    }
    answer
}

/// The paths a read will mask: those written outside backticks and fences.
fn unpathed_on_read(body: &str) -> usize {
    let marks = |text: &str| text.matches(super::unpathing::PATH_MARK).count();
    marks(&super::unpathing::unpathed_body(body)).saturating_sub(marks(body))
}

pub(super) const NOTE_AT_MOST: usize = 4_000;

// A task the person let go is no task to an agent, so the answer names nothing of it.
pub(super) const LET_GO: &str =
    "Already a task from that source, and closed since: the person let it go.";

pub(super) fn note_length(body: &str) -> usize {
    body.trim().chars().count()
}

// Every pickup reads the latest notes, so a note that runs long is paid for again and again.
pub(super) fn too_long_a_note(
    state: &State,
    task: &Task,
    body: &str,
    rewording: bool,
) -> Option<Refused> {
    let length = note_length(body);
    if length <= NOTE_AT_MOST {
        return None;
    }
    let owner = tisty_core::task_docs::owner(state, task.id);
    let locked = tisty_core::task_docs::of(state, owner).is_some_and(|page| state.shut(page.id));
    let elsewhere = match !locked {
        true => "on the task's page with `doc_edit` (`mode: \"append\"`) and the task's id",
        false => "in a document of its own with `doc_create`",
    };
    Some(Refused::Tool(match rewording {
        false => format!(
            "a journal note says what happened in a line or a paragraph, at most {NOTE_AT_MOST} \
             characters, and this one has {length}. Nothing was noted. Put an analysis, a table \
             or a draft {elsewhere}, then note one line saying where it is."
        ),
        true => format!(
            "a rewritten note may grow only up to {NOTE_AT_MOST} characters, and this one would \
             have {length}. The note was left as it was. Shorten it, or put the long part \
             {elsewhere} and reword the note to one line saying where it is."
        ),
    }))
}

const DRAFTS_AT_MOST: usize = 32;

/// A misspelt argument would otherwise be dropped in silence, teaching the model nothing.
pub(super) fn one_of_many(
    paths: &Paths,
    taken: Option<&Takes>,
    one: &Value,
) -> Result<Value, Refused> {
    only_what_it_takes("task_create", taken, one)?;
    short_and_plain(one)?;
    if one.get("tasks").is_some() {
        return Err(Refused::Tool(
            "a task inside `tasks` cannot carry `tasks` of its own.".into(),
        ));
    }
    proposed(paths, taken, one)
}

/// The task and the steps a call names, `step` standing for a list of one.
pub(super) fn steps_asked(
    args: &Value,
    doing: &str,
    which: &str,
) -> Result<(String, Vec<String>), Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{doing} needs a `task` id.")));
    };
    let mut wanted = strings(args, "steps")?;
    if let Some(one) = text(args, "step") {
        wanted.push(one);
    }
    if wanted.is_empty() {
        return Err(Refused::Tool(format!(
            "{doing} needs `steps`: the text of {which}, as `workspace_read` shows it (`step` for one)."
        )));
    }
    Ok((said, wanted))
}

pub(super) fn steps_fit(steps: &[String]) -> Result<(), Refused> {
    match steps.iter().find(|one| !tisty_core::model::step_fits(one)) {
        Some(long) => Err(Refused::Tool(format!(
            "a step is at most {} characters, and {long:?} is longer. Nothing was written. A step \
             that needs more is a task of its own: write the short step, and put the rest in \
             the task's description.",
            tisty_core::model::STEP_AT_MOST
        ))),
        None => Ok(()),
    }
}

/// An open task, not folded away, named by its id.
pub(super) fn reaching<'a>(state: &'a State, said: &str) -> Result<(TaskId, &'a Task), Refused> {
    let Ok(id) = said.parse::<TaskId>() else {
        return Err(Refused::Tool(not_a_task_id(state, said)));
    };
    let Some(task) = state.tasks.get(&id).filter(|one| !one.folded()) else {
        return Err(gone(state, said));
    };
    if !task.is_open() {
        return Err(history(task));
    }
    Ok((id, task))
}

pub(super) fn out_of_sight_again(task: &Task) -> &'static str {
    match task.is_open() {
        true => "It waits for them: leave it unless they bring it up.",
        false => "Only if they want it back, propose it once more with `again` set.",
    }
}

// A task the person put out of sight is no task to an agent; one they dropped is their decision alone, as `gone` tells.
pub(super) fn seen_task<'a>(state: &'a State, said: &str) -> Result<(TaskId, &'a Task), Refused> {
    let Ok(id) = said.parse::<TaskId>() else {
        return Err(Refused::Tool(not_a_task_id(state, said)));
    };
    match state.tasks.get(&id).filter(|one| !one.folded()) {
        Some(task) => Ok((id, task)),
        None => Err(gone(state, said)),
    }
}

pub(super) fn still_in_sight(now: &Task) -> bool {
    now.is_open() && !now.folded()
}

// The person may not look for days, so the step waits unticked rather than ticked in their name.
fn vouch(mut store: Store, id: TaskId, task: &Task, wanted: &[String]) -> Result<Value, Refused> {
    if let Some(refusal) = already_said_done(task, "saying steps are done") {
        return Err(refusal);
    }
    let chosen = steps_named(task, wanted, "said done", |step| step.open())?;
    let read: Vec<(tisty_core::model::StepId, String)> = chosen
        .iter()
        .filter(|step| step.open())
        .map(|step| (step.id, step.text.clone()))
        .collect();
    let fresh: Vec<tisty_core::model::StepId> = read.iter().map(|(step, _)| *step).collect();
    if fresh.is_empty() {
        return Err(Refused::Tool(format!(
            "Every step you named on {:?} is ticked already or already carries your word, so \
             there is nothing more to say.",
            task.title
        )));
    }
    worded(
        &mut store,
        task,
        &fresh,
        |step| Op::StepSaid { id, d: step },
        |now| {
            read.iter().all(|(step, text)| {
                now.step(*step)
                    .is_some_and(|one| one.open() && &one.text == text)
            })
        },
    )?;
    let left = task.steps.iter().filter(|step| step.open()).count() - fresh.len();
    Ok(told(
        format!(
            "Said {} step(s) of {:?} are done. It is the person's own task, so they stay unticked \
             until the person takes your word; call `task_resolve` (`outcome: \"done\"`) when the \
             whole of it is done. {left} step(s) not spoken for.",
            fresh.len(),
            task.title
        ),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "said": fresh.len(),
            "ticked": 0,
            "left": left,
        }),
    ))
}

/// What comes next by its words: a step's text, or the title of the part up next on a mother.
pub(super) fn up_next_named(state: &State, task: &Task) -> Option<String> {
    match tisty_core::up_next::up_next(state, task)?.what {
        tisty_core::up_next::Ahead::Step(id) => task.step(id).map(|step| step.text.clone()),
        tisty_core::up_next::Ahead::Part(id) => state.tasks.get(&id).map(|part| part.title.clone()),
    }
}

/// The part up next on a mother, said with its own step. With steps of the mother's own still
/// unticked, a part only waiting to be said done never comes up ahead of them.
fn part_up_next(state: &State, task: &Task) -> Option<String> {
    let ahead = tisty_core::up_next::up_next(state, task)?;
    let tisty_core::up_next::Ahead::Part(id) = ahead.what else {
        return None;
    };
    let part = state.tasks.get(&id)?;
    Some(match tisty_core::up_next::up_next_step(state, part) {
        Some(step) => format!("the part {:?}, its step {:?}", part.title, step.text),
        None => format!("the part {:?}", part.title),
    })
}

pub(super) const SAID_DONE_WAY_OUT: &str = "add what is new to it with `task_note`; new work \
    gets a task of its own with a `source` of its own, since an `#anchor` or `again` on this one \
    still reads as this task";

pub(super) fn said_done_way_out(task: &Task) -> String {
    match (&task.resolved, task.is_open()) {
        (Some(word), true) => format!(
            " It was already said {} on {} and waits for the person: {SAID_DONE_WAY_OUT}.",
            marked_as(word),
            when(word.at)
        ),
        _ => String::new(),
    }
}

// Branch and commit are asked for only where the task, its mother or a part carries code records.
pub(super) fn proof_asked(state: &State, task: &Task) -> &'static str {
    let mother = task.part_of.and_then(|whole| state.tasks.get(&whole));
    let coded = std::iter::once(task)
        .chain(mother)
        .chain(state.parts_of(task.id))
        .flat_map(|one| one.records.iter())
        .any(|one| one.kind == tisty_core::model::RecordKind::Pr || one.branch.is_some());
    match coded {
        true => "with the branch, the commit and how you verified it",
        false => "saying how you checked it",
    }
}

pub(super) fn already_said_done(task: &Task, doing: &str) -> Option<Refused> {
    task.resolved.as_ref().map(|said| {
        Refused::Tool(format!(
            "{:?} has already been said {}, so {doing} now would speak over a mark nobody has \
             looked at yet. If that mark is yours and the work is not finished after all, take \
             it back first with `task_resolve` (`outcome: \"withdraw\"`, `body`: why), then \
             write. Otherwise say what you learnt with `task_note` and leave the task to the \
             person.",
            task.title,
            marked_as(said)
        ))
    })
}

/// A refusal that sends the agent to another call for a handful of names costs it a whole turn.
fn with_the_names(said: Refused, state: &State) -> Refused {
    let Refused::Tool(said) = said else {
        return said;
    };
    if !said.contains("list") {
        return Refused::Tool(said);
    }
    let all = super::lists::names(state);
    Refused::Tool(match all.is_empty() {
        true => format!("{said} There are no lists at all yet."),
        false => format!("{said} These exist: {}.", all.join(", ")),
    })
}

fn refused(e: Rejected) -> Refused {
    match e {
        Rejected::Untitled => Refused::Tool("a task needs a title.".into()),
        Rejected::NoSuchList(said) => Refused::Tool(format!(
            "there is no list called {said:?}. If the person asked for a new list by that name, \
             send `new_list: true` with it; else leave `list` out and it lands in the inbox."
        )),
        Rejected::AmbiguousList(said) => Refused::Tool(format!(
            "{said:?} matches more than one list. Send the whole name."
        )),

        Rejected::ArchivedList(said) => Refused::Tool(format!(
            "the list {said:?} is put away, so nothing new goes in it. Leave `list` out and it \
             lands in the inbox."
        )),
        other => Refused::Protocol(-32603, format!("{other:?}")),
    }
}

// A step set aside is neither done nor left, so ticking around it never counts it.
fn ahead(step: &tisty_core::model::Step) -> bool {
    !step.done && step.dropped.is_none()
}

pub(super) fn marked_as(said: &tisty_core::model::Resolved) -> &'static str {
    if said.drop { "not to be done" } else { "done" }
}

const STEPS_NAMED_AT_MOST: usize = 12;

/// Steps written alike are a repeated line: naming one reaches the next that `fits`.
pub(super) fn steps_named<'a>(
    task: &'a Task,
    wanted: &[String],
    doing: &str,
    fits: impl Fn(&tisty_core::model::Step) -> bool,
) -> Result<Vec<&'a tisty_core::model::Step>, Refused> {
    let mut chosen: Vec<&tisty_core::model::Step> = Vec::new();
    let refs = super::layer_refs::Refs::of(task);
    for one in wanted {
        if let Some(step) = refs.step(task, one) {
            if !chosen.iter().any(|had| had.id == step.id) {
                chosen.push(step);
            }
            continue;
        }
        let sought = tisty_core::text::folded(one.trim());
        let alike: Vec<&tisty_core::model::Step> = task
            .steps
            .iter()
            .filter(|step| tisty_core::text::folded(step.text.trim()) == sought)
            .collect();
        let Some(step) = alike
            .iter()
            .find(|step| fits(step) && !chosen.iter().any(|had| had.id == step.id))
            .or_else(|| alike.first())
            .copied()
        else {
            return Err(Refused::Tool(format!(
                "no step of {:?} reads {one:?}; nothing was {doing}. {}",
                task.title,
                could_be(task, doing, &fits)
            )));
        };
        if !chosen.iter().any(|had| had.id == step.id) {
            chosen.push(step);
        }
    }
    Ok(chosen)
}

/// A note lands on one step: by its `ref`, or by its words on the open copy of a repeated line.
pub(super) fn step_noted<'a>(
    task: &'a Task,
    one: &str,
) -> Result<&'a tisty_core::model::Step, Refused> {
    if let Some(step) = super::layer_refs::Refs::of(task).step(task, one) {
        return Ok(step);
    }
    match super::layer_refs::open_alike(task, one) {
        Ok(Some(step)) => Ok(step),
        Ok(None) => steps_named(task, &[one.to_string()], "noted on", |_| true).map(|all| all[0]),
        Err(why) => Err(Refused::Tool(format!("{why} Nothing was noted."))),
    }
}

fn could_be(task: &Task, doing: &str, fits: impl Fn(&tisty_core::model::Step) -> bool) -> String {
    let all: Vec<String> = task
        .steps
        .iter()
        .filter(|step| fits(step))
        .map(|step| format!("{:?}", step.text))
        .collect();
    match all.len() {
        0 => format!("None of its steps could be {doing}."),
        many if many <= STEPS_NAMED_AT_MOST => {
            format!("These could be {doing}: {}.", all.join(", "))
        }
        many => format!(
            "These could be {doing}: {}, and {} more that `workspace_read` shows.",
            all[..STEPS_NAMED_AT_MOST].join(", "),
            many - STEPS_NAMED_AT_MOST
        ),
    }
}

// Judged again under the lock: a word holds only for the steps as they were read.
fn worded(
    store: &mut Store,
    task: &Task,
    steps: &[tisty_core::model::StepId],
    op: impl Fn(StepRef) -> Op,
    still: impl Fn(&Task) -> bool,
) -> Result<(), Refused> {
    let id = task.id;
    let ops = steps
        .iter()
        .map(|step| op(StepRef { step: *step }))
        .collect();
    let written = store
        .append_batch_unless(ops, |events| {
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

fn unsay(mut store: Store, id: TaskId, task: &Task, wanted: &[String]) -> Result<Value, Refused> {
    if let Some(refusal) = already_said_done(task, "taking back a word on its steps") {
        return Err(refusal);
    }
    let chosen = steps_named(task, wanted, "taken back", |step| step.said)?;
    let gone: Vec<tisty_core::model::StepId> = chosen
        .iter()
        .filter(|step| step.said)
        .map(|step| step.id)
        .collect();
    if gone.is_empty() {
        return Err(Refused::Tool(format!(
            "No step you named on {:?} carries your word: a tick the person gave is theirs, and a \
             step you never said was done has nothing to take back.",
            task.title
        )));
    }
    worded(
        &mut store,
        task,
        &gone,
        |step| Op::StepUnsaid { id, d: step },
        |now| {
            gone.iter()
                .all(|step| now.step(*step).is_some_and(|one| one.said))
        },
    )?;
    Ok(told(
        format!(
            "Took back your word on {} step(s) of {:?}; the person's ticks are theirs.",
            gone.len(),
            task.title
        ),
        json!({ "id": id.to_string(), "title": task.title, "unsaid": gone.len() }),
    ))
}
