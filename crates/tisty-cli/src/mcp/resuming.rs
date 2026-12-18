use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use tisty_core::event::Event;
use tisty_core::model::{Task, TaskId};
use tisty_core::{DeviceId, Op, Paths, State};
use ulid::Ulid;

use super::jsonrpc::speaking_through;
use super::looking::brief;
use super::when;
use tisty_core::api::mcp::agent;
use tisty_core::api::tasks::mother;
use tisty_core::api::tasks::task_docs;

pub(super) const MOVED_SHOWN: usize = 5;
/// Asked with `since`, a page lists this many of what moved, tasks and documents together.
pub(super) const MOVED_PAGE: usize = 25;
/// The open tasks an agent here worked on that a session without `since` names.
pub(super) const LEFT_NAMED: usize = 3;
const LOOKED: &str = "looked";
/// A retry, a subagent or a second window asking within this long hears the same news again.
const SAID_AGAIN_WITHIN: i64 = 60;

pub(super) type Seen = BTreeMap<String, (jiff::Timestamp, u64)>;

/// Items an earlier page already listed, each with how far the log was read when it was.
pub(super) type Heard = BTreeMap<String, Seen>;

#[derive(serde::Serialize, serde::Deserialize)]
struct Looked {
    seen: Seen,
    #[serde(default)]
    at: Option<jiff::Timestamp>,
    #[serde(default)]
    was: Option<Seen>,
    #[serde(default)]
    was_at: Option<jiff::Timestamp>,
    #[serde(default)]
    whole: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    heard: Heard,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    was_heard: Heard,
}

impl Looked {
    fn saying_again(&self, now: jiff::Timestamp) -> bool {
        self.whole
            && self.was.is_some()
            && self
                .at
                .is_some_and(|at| now.as_second() - at.as_second() < SAID_AGAIN_WITHIN)
    }
}

pub(super) enum Since {
    At(jiff::Timestamp),
    Seen(Seen),
    Asked(Window),
}

/// What `since` asked for: after `from`, up to `to` when it has one, the first `skip` already heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Window {
    pub(super) from: jiff::Timestamp,
    pub(super) to: Option<jiff::Timestamp>,
    pub(super) skip: usize,
    pub(super) day: Option<jiff::civil::Date>,
}

impl Window {
    /// A `cursor`, an instant with its offset, or a local day such as 2026-12-10.
    pub(super) fn read(said: &str, zone: &jiff::tz::TimeZone) -> Option<Window> {
        let said = said.trim();
        if let Some((from, rest)) = said.split_once('/') {
            let (to, skip) = rest.rsplit_once('+')?;
            return Some(Window {
                from: from.parse().ok()?,
                to: Some(to.parse().ok()?),
                skip: skip.parse().ok()?,
                day: None,
            });
        }
        if let Ok(from) = said.parse::<jiff::Timestamp>() {
            return Some(Window {
                from,
                to: None,
                skip: 0,
                day: None,
            });
        }
        let day = said.parse::<jiff::civil::Date>().ok()?;
        // The start of the day, not its midnight: a day the clocks skip midnight starts at one.
        let start = |on: jiff::civil::Date| {
            on.to_zoned_datetime(zone.clone())
                .ok()
                .map(|at| at.timestamp())
        };
        let before = |at: jiff::Timestamp| at.checked_sub(jiff::SignedDuration::from_nanos(1)).ok();
        Some(Window {
            from: before(start(day)?)?,
            to: Some(before(start(day.tomorrow().ok()?)?)?),
            skip: 0,
            day: Some(day),
        })
    }

    /// Where the page after this one starts, with the window held where it was.
    pub(super) fn next(&self, head: jiff::Timestamp, shown: usize) -> String {
        let to = self.to.unwrap_or(head);
        format!("{}/{}+{}", self.from, to, self.skip + shown)
    }
}

impl Since {
    fn passed(&self, event: &Event) -> bool {
        match self {
            Since::At(at) => event.timestamp > *at,
            Since::Seen(seen) => seen
                .get(&event.device.0)
                .is_none_or(|was| (event.timestamp, event.seq) > *was),
            Since::Asked(window) => {
                event.timestamp > window.from && window.to.is_none_or(|to| event.timestamp <= to)
            }
        }
    }

    pub(super) fn latest(&self) -> Option<jiff::Timestamp> {
        match self {
            Since::At(at) => Some(*at),
            Since::Seen(seen) => seen.values().map(|(at, _)| *at).max(),
            Since::Asked(window) => Some(window.from),
        }
    }
}

pub(super) struct LeftOff {
    pub(super) seen: Option<Seen>,
    pub(super) looked_at: Option<jiff::Timestamp>,
    pub(super) heard: Heard,
    pub(super) at: Option<jiff::Timestamp>,
    pub(super) task: Option<TaskId>,
    pub(super) task_at: Option<jiff::Timestamp>,
    pub(super) ended: Option<TaskId>,
    /// The open tasks this client worked on here, newest first, at most as many as asked.
    pub(super) open: Vec<(TaskId, jiff::Timestamp)>,
}

pub(super) fn hand(via: Option<&str>) -> Option<String> {
    via.map(|raw| agent::client_id(raw).map_or_else(|| raw.trim().to_lowercase(), str::to_string))
}

fn my_hand() -> Option<String> {
    hand(speaking_through().as_deref())
}

pub(super) fn own_events_newest_first(
    paths: &Paths,
    agent: &DeviceId,
) -> impl Iterator<Item = Event> {
    tisty_core::store::segments_in(&paths.store().join(&agent.0))
        .unwrap_or_default()
        .into_iter()
        .rev()
        .flat_map(|segment| {
            tisty_core::store::read_tail(&segment, 0)
                .unwrap_or_default()
                .into_iter()
                .rev()
        })
}

pub(super) fn left_off<E: std::borrow::Borrow<Event>>(
    paths: &Paths,
    state: &State,
    mine_newest_first: impl Iterator<Item = E>,
    wanted: usize,
) -> LeftOff {
    let me = my_hand();
    let owners = task_docs::behind(state);
    let mut at = None;
    let mut ended = None;
    let mut open: Vec<(TaskId, jiff::Timestamp)> = Vec::new();
    let mut first = true;
    let mut newest_gone = false;
    for one in mine_newest_first.take(LOOKED_BACK) {
        let one = one.borrow();
        if hand(one.via.as_deref()) != me {
            continue;
        }
        let Some((named, id)) = what_it_touched(one) else {
            continue;
        };
        if !["task.", "doc.", "folder."]
            .iter()
            .any(|kind| named.starts_with(kind))
        {
            continue;
        }
        at.get_or_insert(one.timestamp);
        let Some(touched) = touched_task(state, &owners, &named, &id) else {
            continue;
        };
        if !worked_on(&named, touched, one.timestamp) {
            continue;
        }
        let still = match state.tasks.get(&touched) {
            Some(kept) => kept.is_open() && !kept.folded() && kept.resolved.is_none(),
            None => {
                // A task deleted since was still the last one worked on: no older one stands in.
                newest_gone |= std::mem::take(&mut first);
                if wanted == 1 && newest_gone {
                    break;
                }
                continue;
            }
        };
        // Only the newest one worked on is the task left off; older ones are named beside it.
        if std::mem::take(&mut first) && !still {
            ended = Some(touched);
        }
        if still && open.iter().all(|(was, _)| *was != touched) {
            open.push((touched, one.timestamp));
        }
        // Asked only for the task left off, the newest one worked on settles it.
        if open.len() >= wanted || (wanted == 1 && ended.is_some()) {
            break;
        }
    }
    let (task, task_at) = match ended.is_some() || newest_gone {
        true => (None, None),
        false => open
            .first()
            .map_or((None, None), |(id, at)| (Some(*id), Some(*at))),
    };
    let looked = looked(paths);
    let now = jiff::Timestamp::now();
    let (seen, looked_at, heard) = match looked {
        Some(one) if one.saying_again(now) => (one.was, one.was_at, one.was_heard),
        Some(one) => (Some(one.seen), one.at, one.heard),
        None => (None, None, Heard::new()),
    };
    LeftOff {
        seen,
        looked_at,
        heard,
        at,
        task,
        task_at,
        ended,
        open,
    }
}

// Making a task, or writing what it is, is not working on it: a tick, a note, its state or a record is.
const WORKED: [&str; 8] = [
    "task.step.done",
    "task.step.said",
    "task.step.drop",
    "task.log",
    "task.log.edit",
    "task.record",
    "task.record.stage",
    "task.resolve",
];

// Its page written: its state, or a note appended under the assistant's notes.
const PAGE_WRITTEN: [&str; 2] = ["task.paged", "doc.said"];

/// How many of its own latest events an agent's last task is looked for in.
const LOOKED_BACK: usize = 2_000;

/// A page written within this long of its task's making is that task being made.
const MAKING_SECONDS: i64 = 5;

fn worked_on(named: &str, task: TaskId, at: jiff::Timestamp) -> bool {
    if WORKED.contains(&named) {
        return true;
    }
    let made = i64::try_from(task.timestamp_ms()).unwrap_or(i64::MAX);
    PAGE_WRITTEN.contains(&named) && at.as_millisecond() - made > MAKING_SECONDS * 1_000
}

pub(super) fn last_task<'a>(state: &'a State, left: &LeftOff) -> Option<&'a Task> {
    state.tasks.get(&left.task?)
}

pub(super) fn ended_task<'a>(state: &'a State, left: &LeftOff) -> Option<&'a Task> {
    state.tasks.get(&left.ended?)
}

fn looked_at(paths: &Paths) -> std::path::PathBuf {
    let named: String = my_hand()
        .unwrap_or_else(|| "unnamed".to_string())
        .chars()
        .map(
            |one| match one.is_ascii_alphanumeric() || one == '-' || one == '_' {
                true => one,
                false => '-',
            },
        )
        .take(64)
        .collect();
    paths.private().join(LOOKED).join(format!("{named}.json"))
}

fn looked(paths: &Paths) -> Option<Looked> {
    let raw = std::fs::read(looked_at(paths)).ok()?;
    serde_json::from_slice::<Looked>(&raw).ok().or_else(|| {
        serde_json::from_slice::<Seen>(&raw)
            .ok()
            .map(|seen| Looked {
                seen,
                at: None,
                was: None,
                was_at: None,
                whole: false,
                heard: Heard::new(),
                was_heard: Heard::new(),
            })
    })
}

pub(super) fn looks_now(paths: &Paths, seen: &Seen, heard: Heard, whole: bool) {
    let now = jiff::Timestamp::now();
    let next = match looked(paths) {
        Some(was) if was.saying_again(now) => Looked {
            seen: seen.clone(),
            at: was.at,
            was: was.was,
            was_at: was.was_at,
            whole,
            heard,
            was_heard: was.was_heard,
        },
        Some(was) => Looked {
            seen: seen.clone(),
            at: Some(now),
            was: Some(was.seen),
            was_at: was.at,
            whole,
            heard,
            was_heard: was.heard,
        },
        None => Looked {
            seen: seen.clone(),
            at: Some(now),
            was: None,
            was_at: None,
            whole,
            heard,
            was_heard: Heard::new(),
        },
    };
    let at = looked_at(paths);
    if let Some(folder) = at.parent()
        && std::fs::create_dir_all(folder).is_ok()
        && let Ok(said) = serde_json::to_vec(&next)
    {
        let _ = tisty_core::store::write_atomic(&at, &said);
    }
}

pub(super) fn seen_whole(log: &[Event]) -> Seen {
    let mut seen = Seen::new();
    for one in log {
        bump(&mut seen, one);
    }
    seen
}

fn bump(seen: &mut Seen, event: &Event) {
    let now = (event.timestamp, event.seq);
    seen.entry(event.device.0.clone())
        .and_modify(|was| *was = (*was).max(now))
        .or_insert(now);
}

/// `None` is "you", what this connection wrote; the same client elsewhere is "another session".
pub(super) fn whose(
    state: &State,
    by: &DeviceId,
    via: Option<&str>,
    at: jiff::Timestamp,
    me: &DeviceId,
) -> Option<String> {
    if by == me && tisty_core::store::written_here(by, at) {
        return None;
    }
    if by != me && !state.assistants.contains(by) {
        return Some("the person".to_string());
    }
    let named = via.map_or_else(|| "an assistant".to_string(), agent::client_named);
    Some(match by == me && hand(via) == my_hand() {
        true => format!("{named} ({ANOTHER_SESSION})"),
        false => named,
    })
}

pub(super) const ANOTHER_SESSION: &str = "another session";

// A body that came in shared is signed by whoever wrote it there, which is not the person here.
pub(super) fn signed_by_another(
    state: &State,
    by: &DeviceId,
    signed: Option<&str>,
) -> Option<String> {
    signed
        .filter(|hand| !state.assistants.contains(by) && !state.mine_to_write(hand))
        .map(str::to_string)
}

fn mover(state: &State, event: &Event, me: &DeviceId) -> Option<String> {
    let signed = match &event.op {
        Op::DocSaid { d, .. } => d.by.as_deref(),
        _ => None,
    };
    signed_by_another(state, &event.device, signed).or_else(|| {
        whose(
            state,
            &event.device,
            event.via.as_deref(),
            event.timestamp,
            me,
        )
    })
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Moving {
    Task(TaskId),
    Paper(Ulid),
}

impl Moving {
    fn is_task(self) -> bool {
        matches!(self, Moving::Task(_))
    }

    fn key(self) -> String {
        match self {
            Moving::Task(id) => format!("task {id}"),
            Moving::Paper(id) => format!("doc {id}"),
        }
    }
}

fn already_heard(heard: &Heard, item: Moving, event: &Event) -> bool {
    heard
        .get(&item.key())
        .and_then(|seen| seen.get(&event.device.0))
        .is_some_and(|up_to| (event.timestamp, event.seq) <= *up_to)
}

fn covered(by: &Seen, heard: &Seen) -> bool {
    heard
        .iter()
        .all(|(device, up_to)| by.get(device).is_some_and(|mark| mark >= up_to))
}

fn moving(state: &State, owners: &BTreeMap<String, TaskId>, event: &Event) -> Option<Moving> {
    // An agent's note leaves the document as it was.
    if matches!(event.op, Op::DocGist { .. }) {
        return None;
    }
    let (named, id) = what_it_touched(event)?;
    if let Some(task) = touched_task(state, owners, &named, &id) {
        return state
            .tasks
            .get(&task)
            .filter(|one| !one.folded())
            .map(|_| Moving::Task(task));
    }
    if !named.starts_with("doc.") {
        return None;
    }
    let id = id.parse::<Ulid>().ok()?;
    let kept = state.docs.get(&id)?;
    state.of_a_task(kept).is_none().then_some(Moving::Paper(id))
}

pub(super) struct Asked<'a> {
    pub(super) since: &'a Since,
    pub(super) mine_too: bool,
    pub(super) seen: Seen,
    pub(super) heard: Heard,
}

pub(super) struct Moved {
    pub(super) tasks: Vec<Value>,
    pub(super) tasks_all: usize,
    pub(super) docs: Vec<Value>,
    pub(super) docs_all: usize,
    /// Who else moved what is shown; this client is named on each line, never here.
    pub(super) by: BTreeSet<String>,
    pub(super) seen: Seen,
    /// What the next look without `since` skips: the items listed while a page was cut.
    pub(super) heard: Heard,
    /// One line for each shown, tasks and documents in the order they first moved.
    pub(super) lines: Vec<String>,
    /// Asked with `since`: how many were heard before this page, and how many come after it.
    pub(super) skipped: usize,
    pub(super) page: usize,
    pub(super) after: usize,
    pub(super) tasks_more: usize,
    pub(super) docs_more: usize,
}

impl Moved {
    pub(super) fn cut(&self) -> bool {
        self.skipped + self.page < self.tasks_all + self.docs_all
    }
}

/// What one item went through since, in the order it happened.
struct Went {
    item: Moving,
    others: BTreeSet<String>,
    hands: BTreeSet<String>,
    did: Vec<(Did, usize)>,
    last: jiff::Timestamp,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Did {
    one: &'static str,
    many: &'static str,
}

const fn did(one: &'static str, many: &'static str) -> Did {
    Did { one, many }
}

// A word that reads the same for one and for many is said once, uncounted; the rest are counted.
// A step taken off in the same write that adds steps to another task was handed on, not dropped:
// `dropped` stays for a step set aside.
fn what_it_did(event: &Event, handed: bool) -> Did {
    if let Op::TaskResolve { d, .. } = &event.op {
        return match d.drop {
            true => did("said not doing", "said not doing"),
            false => did("said done", "said done"),
        };
    }
    let named = what_it_touched(event).map(|(named, _)| named);
    match named.as_deref() {
        Some("task.add" | "doc.add") => did("created", "created"),
        Some("task.step.add") => did("step planned", "steps planned"),
        Some("task.step.done") => did("step ticked", "steps ticked"),
        Some("task.step.said") => did("step said done", "steps said done"),
        Some("task.step.undone" | "task.step.unsaid") => did("step unticked", "steps unticked"),
        Some("task.step.drop") => did("step dropped", "steps dropped"),
        Some("task.step.remove") if handed => did("step handed on", "steps handed on"),
        Some("task.step.remove") => did("step taken off", "steps taken off"),
        Some("task.log") => did("note", "notes"),
        Some("task.log.edit") => did("note reworded", "notes reworded"),
        Some("task.record" | "task.record.stage") => did("record", "records"),
        Some("task.paged" | "doc.said") => did("written", "written"),
        Some("task.done") => did("closed", "closed"),
        Some("task.reopen") => did("reopened", "reopened"),
        Some("task.drop") => did("dropped", "dropped"),
        Some("task.move" | "doc.move") => did("moved", "moved"),
        Some("doc.archive" | "task.hide") => did("put away", "put away"),
        Some("doc.flag") => did("flagged", "flagged"),
        _ => did("edited", "edited"),
    }
}

impl Went {
    fn new(item: Moving, at: jiff::Timestamp) -> Self {
        Went {
            item,
            others: BTreeSet::new(),
            hands: BTreeSet::new(),
            did: Vec::new(),
            last: at,
        }
    }

    fn heard(&mut self, event: &Event, handed: bool, other: Option<String>, hand: String) {
        self.others.extend(other);
        self.hands.insert(hand);
        self.last = self.last.max(event.timestamp);
        let done = what_it_did(event, handed);
        match self.did.iter_mut().find(|(was, _)| *was == done) {
            Some((_, times)) => *times += 1,
            None => self.did.push((done, 1)),
        }
    }

    fn said(&self) -> String {
        self.did
            .iter()
            .map(|(done, times)| match (done.one == done.many, *times) {
                (true, _) => done.one.to_string(),
                (false, 1) => format!("1 {}", done.one),
                (false, _) => format!("{times} {}", done.many),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

// Each line names the client, this session's too: a host that keeps only the text still sees who.
fn hand_named(state: &State, event: &Event, me: &DeviceId) -> (Option<String>, String) {
    let other = mover(state, event, me);
    let named = other.clone().unwrap_or_else(|| {
        event
            .via
            .as_deref()
            .map_or_else(|| "an assistant".to_string(), agent::client_named)
    });
    (other, named)
}

pub(super) fn moved_since(
    state: &State,
    log: &[Event],
    asked: Asked,
    me: &DeviceId,
    today: jiff::civil::Date,
) -> Moved {
    let owners = task_docs::behind(state);
    let touched = |one: &Event| -> Option<(Moving, Option<String>, String)> {
        if !asked.since.passed(one) {
            return None;
        }
        let (other, hand) = hand_named(state, one, me);
        if !asked.mine_too && other.is_none() {
            return None;
        }
        moving(state, &owners, one)
            .filter(|item| !already_heard(&asked.heard, *item, one))
            .map(|item| (item, other, hand))
    };
    let touches: Vec<Option<(Moving, Option<String>, String)>> = log.iter().map(touched).collect();
    // Every item in the order it first moved, with where in the log that was.
    let mut order: Vec<(Moving, usize)> = Vec::new();
    let mut known: BTreeSet<Moving> = BTreeSet::new();
    for (at, one) in touches.iter().enumerate() {
        if let Some((item, _, _)) = one
            && known.insert(*item)
        {
            order.push((*item, at));
        }
    }
    let (tasks_all, docs_all) = (
        order.iter().filter(|(one, _)| one.is_task()).count(),
        order.len() - order.iter().filter(|(one, _)| one.is_task()).count(),
    );
    // Asked with `since`, a page is a run of items; without it, the seen-mark stops before the first left out.
    let (skipped, page, heard_up_to) = match asked.since {
        Since::Asked(window) => {
            let skipped = window.skip.min(order.len());
            let page = &order[skipped..(skipped + MOVED_PAGE).min(order.len())];
            (skipped, page, log.len())
        }
        _ => {
            let mut kinds = [0usize; 2];
            let shown = order
                .iter()
                .position(|(item, _)| {
                    let kind = &mut kinds[usize::from(item.is_task())];
                    *kind += 1;
                    *kind > MOVED_SHOWN
                })
                .unwrap_or(order.len());
            let up_to = order.get(shown).map_or(log.len(), |(_, at)| *at);
            (0, &order[..shown], up_to)
        }
    };
    let mut went: Vec<Went> = page
        .iter()
        .map(|(item, at)| Went::new(*item, log[*at].timestamp))
        .collect();
    let landed = steps_landed(log);
    for (one, touch) in log.iter().zip(touches) {
        if let Some((item, other, hand)) = touch
            && let Some(at) = went.iter_mut().find(|was| was.item == item)
        {
            at.heard(one, handed_on(&landed, one), other, hand);
        }
    }
    let mut seen = asked.seen;
    for one in &log[..heard_up_to] {
        bump(&mut seen, one);
    }
    let read_whole = seen_whole(log);
    let mut heard: Heard = asked
        .heard
        .into_iter()
        .filter(|(_, up_to)| !covered(&seen, up_to))
        .collect();
    if heard_up_to < log.len() {
        for (item, _) in page {
            heard.insert(item.key(), read_whole.clone());
        }
    }
    let left = &order[skipped + page.len()..];
    let after = left.len();
    let tasks_more = left.iter().filter(|(one, _)| one.is_task()).count();
    let mut by = BTreeSet::new();
    let mut tasks = Vec::new();
    let mut docs = Vec::new();
    let mut lines = Vec::new();
    for one in went {
        let told = match one.item {
            Moving::Task(id) => state.tasks.get(&id).map(|task| brief(task, state, today)),
            Moving::Paper(id) => state
                .docs
                .get(&id)
                .map(|kept| json!({ "doc": kept.file, "title": kept.title })),
        };
        let Some(mut told) = told else {
            continue;
        };
        let mut moved = one.said();
        let left = match one.item {
            Moving::Task(id) => state
                .tasks
                .get(&id)
                .map(mother::Unpublished::said_done)
                .unwrap_or_default(),
            Moving::Paper(_) => Default::default(),
        };
        if left.any() {
            moved.push_str(&format!(
                "; said done, not published: {}",
                super::saying::not_published(left)
            ));
            told["not_published"] = super::saying::left_open(left);
        }
        let at = when(one.last);
        let hands: Vec<&String> = one.hands.iter().collect();
        lines.push(line(&told, &moved, &at, &hands));
        told["moved"] = json!(moved);
        told["at"] = json!(at);
        if !one.hands.is_empty() {
            told["by"] = json!(one.hands);
        }
        by.extend(one.others);
        match one.item.is_task() {
            true => tasks.push(told),
            false => docs.push(told),
        }
    }
    Moved {
        tasks,
        tasks_all,
        docs,
        docs_all,
        by,
        seen,
        heard,
        lines,
        skipped,
        page: page.len(),
        after,
        tasks_more,
        docs_more: after - tasks_more,
    }
}

// The same row the JSON carries, so a client that hands on only the text sees what it sees.
fn line(told: &Value, moved: &str, at: &str, hands: &[&String]) -> String {
    let title = told["title"].as_str().unwrap_or_default();
    let named = match told.get("doc").and_then(Value::as_str) {
        Some(file) => format!("doc {title:?} [{file}]"),
        None => {
            let id = told["id"].as_str().unwrap_or_default();
            let place = told
                .get("list")
                .and_then(Value::as_str)
                .map_or_else(|| "in the inbox".to_string(), |list| format!("in {list}"));
            format!("task {title:?} [{id}] {place}")
        }
    };
    let by = match hands.is_empty() {
        true => String::new(),
        false => format!(
            "; by {}",
            hands
                .iter()
                .map(|one| one.as_str())
                .collect::<Vec<_>>()
                .join(" and ")
        ),
    };
    format!("- {named} — {moved}; last moved {at}{by}")
}

fn touched_task(
    state: &State,
    owners: &BTreeMap<String, TaskId>,
    named: &str,
    id: &str,
) -> Option<TaskId> {
    if named.starts_with("task.") {
        return id.parse().ok();
    }
    if !named.starts_with("doc.") {
        return None;
    }
    // Writing a task's document is that task moving, never a document of its own.
    let kept = state.docs.get(&id.parse::<Ulid>().ok()?)?;
    owners.get(&kept.file).copied()
}

/// For each write, the tasks it added steps to.
fn steps_landed(log: &[Event]) -> BTreeMap<ulid::Ulid, BTreeSet<String>> {
    let mut landed: BTreeMap<ulid::Ulid, BTreeSet<String>> = BTreeMap::new();
    for one in log {
        if let Some(tx) = one.batch
            && let Some((named, id)) = what_it_touched(one)
            && named == "task.step.add"
        {
            landed.entry(tx).or_default().insert(id);
        }
    }
    landed
}

// Taken off a task in the write that added steps to another, the steps went on there.
fn handed_on(landed: &BTreeMap<ulid::Ulid, BTreeSet<String>>, event: &Event) -> bool {
    let Some(tx) = event.batch else {
        return false;
    };
    match what_it_touched(event) {
        Some((named, id)) if named == "task.step.remove" => landed
            .get(&tx)
            .is_some_and(|tasks| tasks.iter().any(|one| *one != id)),
        _ => false,
    }
}

fn what_it_touched(event: &Event) -> Option<(String, String)> {
    let said = serde_json::to_value(&event.op).ok()?;
    let named = said.get("op")?.as_str()?.to_string();
    let id = said.get("id")?.as_str()?.to_string();
    Some((named, id))
}

#[cfg(test)]
#[path = "resuming_test.rs"]
mod tests;
