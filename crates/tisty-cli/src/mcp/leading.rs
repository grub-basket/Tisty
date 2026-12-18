use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock};
use tisty_core::Pen;

use serde_json::{Value, json};

use tisty_core::Paths;
use tisty_core::api::tasks::seats::{self, Lead, Seat};
use tisty_core::model::TaskId;
use tisty_platform::{Current, Processes};

use super::Refused;

static SEAT: OnceLock<Option<Seat>> = OnceLock::new();
static PARENT: OnceLock<Option<u32>> = OnceLock::new();
static READ: Mutex<BTreeMap<TaskId, jiff::Timestamp>> = Mutex::new(BTreeMap::new());
static STOPPED: Mutex<BTreeMap<TaskId, jiff::Timestamp>> = Mutex::new(BTreeMap::new());
static TOLD_TAKEN: Mutex<BTreeSet<TaskId>> = Mutex::new(BTreeSet::new());

/// A lead that wrote no state for this long has stopped leading, though its session stays open.
pub(super) const LEAD_IDLE_MINUTES: i64 = 60;

thread_local! {
    static TAKEN: RefCell<BTreeMap<TaskId, String>> = const { RefCell::new(BTreeMap::new()) };
}

pub(super) fn seated(paths: &Paths) {
    seats::sweep(paths.cache(), std::time::SystemTime::now());
    tisty_core::store::forget_old_tails(paths, std::time::SystemTime::now());
    let _ = SEAT.set(Seat::take(paths.cache()));
    let _ = PARENT.set(Current.parent_id());
}

fn parent() -> Option<u32> {
    PARENT.get().copied().flatten()
}

// The one place that says who is writing, so a session named by the hooks can take its place.
fn writer() -> Option<&'static str> {
    SEAT.get()?.as_ref().map(Seat::id)
}

pub(super) fn read(task: TaskId) {
    if let Ok(mut read) = READ.lock() {
        read.insert(task, jiff::Timestamp::now());
    }
}

fn at(kept: &Mutex<BTreeMap<TaskId, jiff::Timestamp>>, task: TaskId) -> Option<jiff::Timestamp> {
    kept.lock().ok().and_then(|kept| kept.get(&task).copied())
}

// Agents read a task before writing anyway, so only a read after being stopped takes it over.
fn taken_over(task: TaskId, lead: jiff::Timestamp) -> bool {
    let (Some(stopped), Some(read)) = (at(&STOPPED, task), at(&READ, task)) else {
        return false;
    };
    stopped > lead && read > stopped
}

// A client that opens a second connection for the same session starts it from the same process.
fn ours(lead: &Lead, me: &str) -> bool {
    lead.seat == me || lead.parent.is_some_and(|one| Some(one) == parent())
}

fn idle(lead: &Lead, now: jiff::Timestamp) -> bool {
    now.as_second() - lead.at.as_second() >= LEAD_IDLE_MINUTES * 60
}

// Leading still: open, and its state written within the hour.
fn leading(paths: &Paths, lead: &Lead) -> bool {
    seats::open(paths.cache(), &lead.seat) && !idle(lead, jiff::Timestamp::now())
}

pub(super) fn may_state(paths: &Paths, task: TaskId, title: &str) -> Result<(), Refused> {
    let Some(me) = writer() else {
        return Ok(());
    };
    let Some(lead) = seats::lead_of(paths.cache(), &task.to_string()) else {
        return Ok(());
    };
    if ours(&lead, me) {
        return Ok(());
    }
    let open = seats::open(paths.cache(), &lead.seat);
    if !open || idle(&lead, jiff::Timestamp::now()) || taken_over(task, lead.at) {
        taken(task, title, &lead, open);
        return Ok(());
    }
    if let Ok(mut stopped) = STOPPED.lock() {
        stopped.insert(task, jiff::Timestamp::now());
    }
    Err(Refused::Tool(format!(
        "another session on this computer leads {title:?}: it wrote its state {} and is still \
         open, so nothing was ticked or written. If it gave you a step, leave a `task_note` with \
         `step` instead; ticks, the state and saying it done are the lead's. If the person moved \
         this task to you, `task_update` (`lead: true`) takes it, or `workspace_read` it now and \
         write the state with what it says.",
        ago(lead.at, jiff::Timestamp::now()),
    )))
}

fn held_by(lead: &Lead, open: bool) -> String {
    format!(
        "another session on this computer, which wrote its state {} and {}",
        ago(lead.at, jiff::Timestamp::now()),
        match open {
            true => "is still open",
            false => "has since closed",
        }
    )
}

fn taken(task: TaskId, title: &str, lead: &Lead, open: bool) {
    let said = format!(
        "{title:?} was led by {}: its ticks, state and done are yours from here.",
        held_by(lead, open)
    );
    TAKEN.with(|taken| taken.borrow_mut().insert(task, said));
}

pub(super) fn afresh() {
    TAKEN.with(|taken| taken.borrow_mut().clear());
}

/// Told once a session per task, and only with an answer that went through.
pub(super) fn taken_onto(mut answer: Value) -> Value {
    let taken = TAKEN.with(|taken| std::mem::take(&mut *taken.borrow_mut()));
    let Ok(mut told) = TOLD_TAKEN.lock() else {
        return answer;
    };
    let said: Vec<String> = taken
        .into_iter()
        .filter(|(task, _)| told.insert(*task))
        .map(|(_, said)| said)
        .collect();
    if said.is_empty() {
        return answer;
    }
    if let Some(text) = answer["content"][0]["text"].as_str() {
        answer["content"][0]["text"] = json!(format!("{text} {}", said.join(" ")));
    }
    if let Some(fields) = answer["structuredContent"].as_object_mut() {
        fields.insert("lead_taken".into(), json!(said.join(" ")));
    }
    answer
}

pub(super) fn lead_said(paths: &Paths, task: TaskId) -> Option<String> {
    let lead = seats::lead_of(paths.cache(), &task.to_string())?;
    if writer().is_some_and(|me| ours(&lead, me)) {
        return Some("this session".into());
    }
    leading(paths, &lead).then(|| held_by(&lead, true))
}

pub(super) const LED_ELSEWHERE: &str = "Leave notes with `step`; if the person moved the work to \
                                         you, `task_update` (`lead: true`) takes it.";

/// Saying a task done or not done is the lead's, as its state is; a task not found is told later.
pub(super) fn may_resolve(paths: &Paths, args: &serde_json::Value) -> Result<(), Refused> {
    let Some(said) = super::asked::text(args, "task") else {
        return Ok(());
    };
    let (state, _) = super::opened(paths)?;
    match super::chores::reaching(&state, &said) {
        Ok((id, task)) => may_state(paths, id, &task.title),
        Err(_) => Ok(()),
    }
}

pub(super) fn stated(paths: &Paths, task: TaskId) {
    if let Some(me) = writer() {
        let lead = Lead {
            seat: me.to_string(),
            parent: parent(),
            at: jiff::Timestamp::now(),
        };
        seats::led(paths.cache(), &task.to_string(), &lead);
    }
}

pub(super) fn handed(paths: &Paths, task: TaskId, lead: bool) -> Result<String, Refused> {
    let Some(me) = writer() else {
        return Err(Refused::Tool(
            "this connection has no session of its own on this computer, so there is no lead to \
             take or let go; nothing changed."
                .into(),
        ));
    };
    let before = seats::lead_of(paths.cache(), &task.to_string());
    let held = before.as_ref().is_some_and(|one| one.seat == me);
    let from = before
        .filter(|one| !ours(one, me) && leading(paths, one))
        .map(|one| held_by(&one, true));
    let changed = match lead {
        true if held => false,
        true => {
            stated(paths, task);
            true
        }
        false => seats::let_go(paths.cache(), &task.to_string(), me),
    };
    if changed {
        let (_, mut store) = super::opened(paths)?;
        store
            .write_one(super::tending::lead_noted(
                task,
                lead,
                from.is_some() && lead,
            ))
            .map_err(super::hitch)?;
    }
    Ok(match (lead, changed) {
        (true, true) => match from {
            Some(from) => format!("this session leads it now, taken from {from}"),
            None => "this session leads it now".into(),
        },
        (true, false) => "this session already led it".into(),
        (false, true) => "this session let go of it".into(),
        (false, false) => match from {
            Some(from) => format!("this session was not leading it; {from} does"),
            None => "this session was not leading it, and no session leads it now".into(),
        },
    })
}

pub(super) fn ago(at: jiff::Timestamp, now: jiff::Timestamp) -> String {
    let minutes = (now.as_second() - at.as_second()).max(0) / 60;
    match minutes {
        0 => "less than a minute ago".to_string(),
        1 => "1 minute ago".to_string(),
        2..60 => format!("{minutes} minutes ago"),
        60..120 => "1 hour ago".to_string(),
        120..1440 => format!("{} hours ago", minutes / 60),
        1440..2880 => "1 day ago".to_string(),
        _ => format!("{} days ago", minutes / 1440),
    }
}

#[cfg(test)]
#[path = "leading_test.rs"]
mod tests;
