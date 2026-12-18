use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::event::{Handing, LogAdd, Op, Resolve};
use tisty_core::model::Task;
use tisty_core::{Paths, State};
use ulid::Ulid;

use super::asked::text;
use super::chores::seen_task;
use super::jsonrpc::told;
use super::{Refused, hitch, moved, opened, when};
use tisty_core::api::mcp::agent;

// Before the door's day every computer would let these go, so nothing is written.
pub(super) fn door_open(doing: &str) -> Result<(), Refused> {
    if jiff::Timestamp::now() >= tisty_core::AGENTS_WIDER_FROM {
        return Ok(());
    }
    Err(Refused::Tool(format!(
        "{doing} opens on {}; until then nothing is written.",
        when(tisty_core::AGENTS_WIDER_FROM)
    )))
}

// Dates, priority and tags of the person's own tasks land only past the door's day.
pub(super) fn plans_reach(state: &State, task: &Task) -> bool {
    state.filed_by_agents(task) || door_open("").is_ok()
}

pub(super) fn owner(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    match args.get("for").and_then(Value::as_str) {
        Some("person") => hand_over(paths, args),
        Some("agent") => ask_to_take(paths, args),
        _ => Err(Refused::Tool(
            "`for` is \"person\", to hand a task of yours over, or \"agent\", to ask for one of \
             theirs."
                .into(),
        )),
    }
}

fn why_body(args: &Value, doing: &str) -> Result<String, Refused> {
    text(args, "body").ok_or_else(|| {
        Refused::Tool(format!(
            "{doing} needs a `body`: why, in a line or two. The person reads it beside the task."
        ))
    })
}

fn logged(id: tisty_core::model::TaskId, entry: Ulid, body: String) -> Op {
    let zone = jiff::tz::TimeZone::system();
    Op::TaskLog {
        id,
        d: LogAdd::new(entry, body).in_zone(zone.iana_name().map(str::to_string)),
    }
}

fn not_to_hand(state: &State, task: &Task, me: &tisty_core::DeviceId) -> Option<String> {
    let title = &task.title;
    if !task.is_open() {
        return Some(format!(
            "{title:?} is closed: there is nothing left to hand over."
        ));
    }
    if !state.agents_own(task) {
        return Some(format!(
            "{title:?} is already the person's; nothing changed."
        ));
    }
    task.resolved.as_ref().map(|word| match own_word(word, me) {
        true => format!(
            "{title:?} waits on the person's confirmation of your word: handing it over now \
             would leave them a mark to confirm on their own task. Take the word back with \
             `task_resolve` (`outcome: \"withdraw\"`) first."
        ),
        false => format!(
            "{title:?} waits on the person's confirmation of a word given by {}: handing it \
             over now would leave them a mark to confirm on their own task, and only that agent \
             takes it back, so nothing changed. Say what you found with `task_note`; the person \
             confirms the mark or clears it.",
            word_giver(word, me)
        ),
    })
}

fn hand_over(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let doing = "handing a task to the person";
    door_open(doing)?;
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{doing} needs the `task` id.")));
    };
    let body = why_body(args, doing)?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    let me = store.device().clone();
    if let Some(why) = not_to_hand(&state, task, &me) {
        return Err(Refused::Tool(why));
    }
    let entry = Ulid::generate();
    let ops = vec![
        logged(id, entry, body),
        Op::TaskOwner {
            id,
            d: Handing::to(true).because(Some(entry)),
        },
    ];
    let written = store
        .write_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks
                .get(&id)
                .is_none_or(|now| not_to_hand(&held, now, &me).is_some())
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!(
            "Handed {:?} to the person: it is theirs now, and they see why beside it.",
            task.title
        ),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "link_for_the_person": super::linked_task(&task.title, &id.to_string()),
            "for": "person",
        }),
    ))
}

fn not_to_ask(state: &State, task: &Task) -> Option<String> {
    let title = &task.title;
    if !task.is_open() {
        return Some(format!("{title:?} is closed: there is nothing to take on."));
    }
    if state.agents_own(task) {
        return Some(format!("{title:?} is already yours; nothing to ask."));
    }
    if task.kept_mine {
        return Some(format!(
            "The person was asked for {title:?} and kept it: it stays theirs. Help with it \
             through `task_note`, or ask them in the chat."
        ));
    }
    task.owner_asked.as_ref().map(|asked| {
        format!(
            "Taking {title:?} on was asked on {} and waits for the person.",
            when(asked.at)
        )
    })
}

fn ask_to_take(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let doing = "asking to take a task on";
    door_open(doing)?;
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{doing} needs the `task` id.")));
    };
    let body = why_body(args, doing)?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    if let Some(why) = not_to_ask(&state, task) {
        return Err(Refused::Tool(why));
    }
    let entry = Ulid::generate();
    let ops = vec![
        logged(id, entry, body),
        Op::TaskOwnerAsk {
            id,
            d: Resolve::new(entry).said_by(jiff::Timestamp::now(), store.device().clone()),
        },
    ];
    let written = store
        .write_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks
                .get(&id)
                .is_none_or(|now| not_to_ask(&held, now).is_some())
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!(
            "Asked the person to let you take {:?} on. It stays theirs until they answer in the \
             window; `workspace_read` tells you when they have.",
            task.title
        ),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "link_for_the_person": super::linked_task(&task.title, &id.to_string()),
            "for": "person",
            "owner_asked": true,
        }),
    ))
}

pub(super) fn own_word_open(paths: &Paths, args: &Value) -> bool {
    let Some(said) = text(args, "task") else {
        return false;
    };
    let Ok((state, store)) = opened(paths) else {
        return false;
    };
    seen_task(&state, &said).is_ok_and(|(_, task)| {
        task.is_open()
            && task
                .resolved
                .as_ref()
                .is_some_and(|w| own_word(w, store.device()))
    })
}

// A word is this agent's only when this device gave it through this same client, aliases as one.
// A word kept with no client named says only its device, so that device's agents may take it back.
pub(super) fn own_word(word: &tisty_core::model::Resolved, me: &tisty_core::DeviceId) -> bool {
    let hand = super::resuming::hand;
    &word.by == me
        && (word.via.is_none()
            || hand(word.via.as_deref()) == hand(super::jsonrpc::speaking_through().as_deref()))
}

// Who gave a word that is not this agent's: the same device through another client, or another agent.
fn word_giver(word: &tisty_core::model::Resolved, me: &tisty_core::DeviceId) -> String {
    match &word.via {
        Some(via) if &word.by == me => {
            format!("{}, not through this connection", agent::client_named(via))
        }
        _ => "another agent".to_string(),
    }
}

pub(super) fn withdraw(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let doing = "taking your word back";
    door_open(doing)?;
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{doing} needs the `task` id.")));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    let me = store.device().clone();
    let title = &task.title;
    if !task.is_open() {
        return Err(Refused::Tool(format!(
            "{title:?} is closed: the person already answered. If it closed too soon, ask to \
             reopen it with `task_resolve` (`outcome: \"reopen\"`)."
        )));
    }
    // Only a word comes back: what an agent wants gone, the person confirms.
    let Some(word) = &task.resolved else {
        return Err(Refused::Tool(format!(
            "{title:?} carries no word of yours to take back, so nothing changed: `withdraw` \
             only takes back what you proposed. If it should not be done, propose that with \
             `task_resolve` (`outcome: \"not_doing\"`, `body`: why), and the person confirms it."
        )));
    };
    if !own_word(word, &me) {
        return Err(Refused::Tool(format!(
            "the word on {title:?} was given by {}: only it takes it back, and nothing \
             changed. Say what you found with `task_note`.",
            word_giver(word, &me)
        )));
    }
    let body = text(args, "body");
    let mut ops = Vec::new();
    if let Some(body) = &body {
        ops.push(logged(id, Ulid::generate(), body.clone()));
    }
    ops.push(Op::TaskUnresolve { id });
    let written = store
        .write_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks.get(&id).is_none_or(|now| {
                !now.is_open() || now.resolved.as_ref().is_none_or(|w| !own_word(w, &me))
            })
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let kept = match body {
        Some(_) => " Your `body` is kept as a note.",
        None => "",
    };
    Ok(told(
        format!("Took back your word on {title:?}: it is open as before, unmarked.{kept}"),
        json!({
            "id": id.to_string(),
            "title": title,
            "open": true,
            "said_done": false,
            "noted": body.is_some(),
        }),
    ))
}
