use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use serde::Serialize;
use serde_json::Value;
use tisty_core::Paths;
use tisty_core::api::links::brainsty;
use tisty_core::api::tasks::task_docs;
use tisty_core::model::{DocId, FolderId, Kept};
use tisty_core::{State, Status, Task, TaskId};
use tisty_plugin::api::SERVED;
use tisty_plugin::bridge::{Method, Target, holds, reaches, unlocks};
use tisty_plugin::record::{Installed, Standing};

use crate::{Session, held};

const MOST_ITEMS: usize = 500;
const LONGEST_BODY: usize = 200_000;
// Calls running at once, for one plugin and for all: past them a call is refused as busy, never queued.
// Provisional until measured on a VM with the five officials loaded.
pub const MOST_RUNNING_EACH: usize = 4;
pub const MOST_RUNNING: usize = 16;
const LONGEST_CALL: usize = 64;

#[derive(Default)]
pub struct Approved {
    open: RwLock<HashMap<String, Installed>>,
}

impl Approved {
    // What the window opened is all the bridge answers for: a plugin no longer listed is closed.
    pub fn keep(&self, records: impl IntoIterator<Item = Installed>) {
        let fresh = records
            .into_iter()
            .filter(|record| record.standing(SERVED) == Standing::Ready)
            .map(|record| (record.id.clone(), record))
            .collect();
        *self.open.write().unwrap_or_else(PoisonError::into_inner) = fresh;
    }

    #[cfg(test)]
    pub fn open(&self, record: Installed) -> bool {
        if record.standing(SERVED) != Standing::Ready {
            return false;
        }
        self.open
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(record.id.clone(), record);
        true
    }

    pub fn close(&self, id: &str) {
        self.open
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
    }

    pub fn record(&self, id: &str) -> Option<Installed> {
        self.open
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .cloned()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    Unknown,
    Denied,
    Invalid,
    Busy,
    Cancelled,
    Full,
    Failed,
}

impl Refused {
    fn code(self) -> String {
        match self {
            Self::Unknown => "unknown",
            Self::Denied => "denied",
            Self::Invalid => "invalid",
            Self::Busy => "busy",
            Self::Cancelled => "cancelled",
            Self::Full => "full",
            Self::Failed => "failed",
        }
        .to_owned()
    }
}

type Running = Arc<Mutex<HashMap<(String, String), Arc<AtomicBool>>>>;

// Each call running, by plugin and by the call's own token, so the window can stop one it stopped waiting for.
#[derive(Default)]
pub struct Calls {
    running: Running,
}

impl Calls {
    pub fn begin(&self, plugin: &str, call: &str) -> Result<Ticket, Refused> {
        if call.is_empty() || call.len() > LONGEST_CALL {
            return Err(Refused::Invalid);
        }
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (plugin.to_owned(), call.to_owned());
        if running.contains_key(&key) {
            return Err(Refused::Invalid);
        }
        let its = running.keys().filter(|(one, _)| one == plugin).count();
        if its >= MOST_RUNNING_EACH || running.len() >= MOST_RUNNING {
            return Err(Refused::Busy);
        }
        let stop = Arc::new(AtomicBool::new(false));
        running.insert(key.clone(), Arc::clone(&stop));
        Ok(Ticket {
            running: Arc::clone(&self.running),
            key,
            stop,
        })
    }

    pub fn cancel(&self, plugin: &str, call: &str) {
        let running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(stop) = running.get(&(plugin.to_owned(), call.to_owned())) {
            stop.store(true, Ordering::Relaxed);
        }
    }

    #[cfg(test)]
    pub fn running(&self) -> usize {
        self.running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }
}

// Holds a call's place until the work really ends, whichever way it ends.
pub struct Ticket {
    running: Running,
    key: (String, String),
    stop: Arc<AtomicBool>,
}

impl Ticket {
    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        self.running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.key);
    }
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TaskCard {
    id: String,
    title: String,
    done: bool,
    list: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StepCard {
    text: String,
    done: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TaskRead {
    #[serde(flatten)]
    card: TaskCard,
    description: Option<String>,
    steps: Vec<StepCard>,
    page: Option<Body>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DocCard {
    id: String,
    title: Option<String>,
    folder: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Body {
    text: String,
    cut: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DocRead {
    #[serde(flatten)]
    card: DocCard,
    body: Body,
}

fn task_card(task: &Task) -> TaskCard {
    TaskCard {
        id: task.id.to_string(),
        title: task.title.clone(),
        done: task.status == Status::Done,
        list: task.list.map(|list| list.to_string()),
    }
}

fn list_of(task: &Task) -> Option<String> {
    task.list.map(|list| list.to_string())
}

fn task_reached(record: &Installed, task: &Task) -> bool {
    let list = list_of(task);
    task.status != Status::Dropped
        && reaches(
            record,
            "tasks.read",
            Target::Task {
                list: list.as_deref(),
            },
        )
}

fn folders_up(state: &State, from: Option<FolderId>) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = from;
    while let Some(id) = at {
        if out.len() > state.folders.len() {
            break;
        }
        out.push(id.to_string());
        at = state.folders.get(&id).and_then(|folder| folder.parent);
    }
    out
}

// Judged on the marks alone, never on the file: a book whose body is not read yet still counts as the diary.
fn in_diary(state: &State, kept: &Kept) -> bool {
    let book = match kept.page_of {
        Some(up) => state.docs.get(&up),
        None => Some(kept),
    };
    book.is_some_and(|one| one.diary && one.page_of.is_none())
}

fn doc_reached(state: &State, record: &Installed, kept: &Kept) -> bool {
    let folders = folders_up(state, kept.folder);
    reaches(
        record,
        "docs.read",
        Target::Doc {
            folders: &folders,
            held_back: state.shut(kept.id) || state.held_away(kept),
            diary: in_diary(state, kept),
        },
    )
}

fn doc_card(kept: &Kept) -> DocCard {
    DocCard {
        id: kept.id.to_string(),
        title: kept.title.clone(),
        folder: kept.folder.map(|folder| folder.to_string()),
    }
}

fn cut(text: String) -> Body {
    match text.char_indices().nth(LONGEST_BODY) {
        Some((at, _)) => Body {
            text: text[..at].to_owned(),
            cut: true,
        },
        None => Body { text, cut: false },
    }
}

fn read_body(docs: &Path, file: &str) -> Option<Body> {
    tisty_session::reading::doc(docs, file, || false)
        .ok()
        .map(cut)
}

fn text_arg<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, Refused> {
    match &args[key] {
        Value::Null => Ok(None),
        Value::String(said) => Ok(Some(said)),
        _ => Err(Refused::Invalid),
    }
}

fn json<T: Serialize>(value: &T) -> Result<Value, Refused> {
    serde_json::to_value(value).map_err(|_| Refused::Invalid)
}

// A node is shown when the plugin reaches its task or document; a tag or a file only beside one.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sight {
    shown: HashSet<String>,
    known: HashSet<String>,
}

// An index a step behind may still hold a task or document gone from the state: only a tag or a file passes unknown.
impl Sight {
    fn shows(&self, id: &str) -> bool {
        self.shown.contains(id)
            || (!self.known.contains(id) && (id.starts_with('#') || id.contains('/')))
    }
}

fn page_reached(state: &State, record: &Installed, kept: &Kept, task: TaskId) -> bool {
    state
        .tasks
        .get(&task)
        .is_some_and(|task| task_reached(record, task))
        && (unlocks(record) || !state.shut(kept.id))
}

pub fn sight(state: &State, record: &Installed) -> Sight {
    let tasks = state.tasks.values().map(|task| {
        let shown = !task.folded() && task_reached(record, task);
        (task.id.to_string(), shown)
    });
    let docs = state.docs.values().map(|kept| {
        let shown = state.doc_in_sight(kept)
            && match state.of_a_task(kept) {
                Some(task) => page_reached(state, record, kept, task),
                None => doc_reached(state, record, kept),
            };
        (kept.file.clone(), shown)
    });
    let mut seen = Sight::default();
    for (id, shown) in tasks.chain(docs) {
        if shown {
            seen.shown.insert(id.clone());
        }
        seen.known.insert(id);
    }
    seen
}

#[derive(Debug)]
pub struct Drawn {
    sight: Sight,
    near: Vec<String>,
    dates: HashMap<String, String>,
}

#[derive(Debug)]
pub enum Planned {
    Ready(Value),
    Task(TaskRead, Option<String>),
    Doc(DocCard, String),
    Network(Drawn),
    Card(Sight, String),
    Own(String, crate::plugin_own::Asked),
    Distros,
}

#[cfg(test)]
pub fn plan(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Planned, Refused> {
    plan_until(state, record, method, args, &|| false)
}

// Decided on a snapshot of the state, never under the session lock; a stopped call gives up between items.
pub fn plan_until(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Planned, Refused> {
    let planned = planned(state, record, method, args, stopped)?;
    if stopped() {
        return Err(Refused::Cancelled);
    }
    Ok(planned)
}

fn planned(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Planned, Refused> {
    match method {
        Method::TasksList => {
            let list = text_arg(args, "list")?;
            let cards: Vec<TaskCard> = state
                .tasks
                .values()
                .take_while(|_| !stopped())
                .filter(|task| task.status == Status::Open && task_reached(record, task))
                .filter(|task| list.is_none_or(|asked| list_of(task).as_deref() == Some(asked)))
                .take(MOST_ITEMS)
                .map(task_card)
                .collect();
            json(&cards).map(Planned::Ready)
        }
        Method::TasksGet => {
            let id: TaskId = text_arg(args, "id")?
                .ok_or(Refused::Invalid)?
                .parse()
                .map_err(|_| Refused::Invalid)?;
            let task = state
                .tasks
                .get(&id)
                .filter(|task| task_reached(record, task))
                .ok_or(Refused::Denied)?;
            let page = task_docs::of(state, id)
                .filter(|kept| unlocks(record) || !state.shut(kept.id))
                .map(|kept| kept.file.clone());
            let read = TaskRead {
                card: task_card(task),
                description: task.description.clone(),
                steps: task
                    .steps
                    .iter()
                    .map(|step| StepCard {
                        text: step.text.clone(),
                        done: step.done,
                    })
                    .collect(),
                page: None,
            };
            Ok(Planned::Task(read, page))
        }
        Method::DocsList => {
            let folder = text_arg(args, "folder")?;
            let cards: Vec<DocCard> = state
                .papers()
                .take_while(|_| !stopped())
                .filter(|kept| doc_reached(state, record, kept))
                .filter(|kept| {
                    folder.is_none_or(|asked| {
                        folders_up(state, kept.folder)
                            .iter()
                            .any(|one| one == asked)
                    })
                })
                .take(MOST_ITEMS)
                .map(doc_card)
                .collect();
            json(&cards).map(Planned::Ready)
        }
        Method::DocsRead => {
            let id: DocId = text_arg(args, "id")?
                .ok_or(Refused::Invalid)?
                .parse()
                .map_err(|_| Refused::Invalid)?;
            let kept = state
                .papers()
                .find(|kept| kept.id == id)
                .filter(|kept| doc_reached(state, record, kept))
                .ok_or(Refused::Denied)?;
            Ok(Planned::Doc(doc_card(kept), kept.file.clone()))
        }
        Method::LinksNetwork => {
            let near = text_arg(args, "near")?.map(str::to_owned);
            Ok(Planned::Network(Drawn {
                sight: sight(state, record),
                near: near.into_iter().collect(),
                dates: brainsty::dates(state),
            }))
        }
        Method::LinksCard => {
            let id = text_arg(args, "id")?.ok_or(Refused::Invalid)?.to_owned();
            let sight = sight(state, record);
            if !sight.shows(&id) {
                return Err(Refused::Denied);
            }
            Ok(Planned::Card(sight, id))
        }
        Method::StoreGet | Method::StoreSet | Method::StoreDelete | Method::StoreKeys => {
            let asked = crate::plugin_own::asked(record, method, args)?;
            Ok(Planned::Own(record.id.clone(), asked))
        }
        Method::WslList => match holds(record, method.permission()) {
            true => Ok(Planned::Distros),
            false => Err(Refused::Denied),
        },
    }
}

#[cfg(test)]
pub fn finish(planned: Planned, paths: &Paths) -> Result<Value, Refused> {
    finished(planned, &paths.docs(), Some(paths), &|| false)
}

pub fn finish_until(
    planned: Planned,
    paths: &Paths,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    if stopped() {
        return Err(Refused::Cancelled);
    }
    let value = finished(planned, &paths.docs(), Some(paths), stopped)?;
    if stopped() {
        return Err(Refused::Cancelled);
    }
    Ok(value)
}

// The index is read in one query that cannot be broken off; a stop only cuts the walk over what it found.
fn drawn(
    asked: Drawn,
    brain: Option<&Paths>,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    let Drawn { sight, near, dates } = asked;
    let network =
        brain.and_then(|paths| brainsty::network(paths, |id| !stopped() && sight.shows(id), &near));
    json(&network.map(|mut network| {
        network.dated(&dates);
        network
    }))
}

fn finished(
    planned: Planned,
    docs: &Path,
    brain: Option<&Paths>,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    match planned {
        Planned::Ready(value) => Ok(value),
        Planned::Task(mut read, page) => {
            read.page = page.and_then(|file| read_body(docs, &file));
            json(&read)
        }
        Planned::Doc(card, file) => {
            let body = read_body(docs, &file).ok_or(Refused::Denied)?;
            json(&DocRead { card, body })
        }
        Planned::Network(asked) => drawn(asked, brain, stopped),
        Planned::Card(sight, id) => {
            let today = jiff::ZonedDateTime::now().date();
            let card = brain.and_then(|paths| {
                brainsty::card_of(paths, &id, today, |one| !stopped() && sight.shows(one))
            });
            json(&card)
        }
        // Its file is read and written only here, after the state's snapshot was let go.
        Planned::Own(id, asked) => {
            let paths = brain.ok_or(Refused::Failed)?;
            crate::plugin_own::answered(&paths.private(), &id, asked)
        }
        Planned::Distros => json(&crate::plugin_bridge_platform::distros()),
    }
}

#[cfg(test)]
pub fn answer(
    state: &State,
    docs: &Path,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    finished(plan(state, record, method, args)?, docs, None, &|| false)
}

#[cfg(test)]
pub fn answer_in(
    state: &State,
    paths: &Paths,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    finish(plan(state, record, method, args)?, paths)
}

pub fn call_now(
    session: &Mutex<Session>,
    record: &Installed,
    ticket: &Ticket,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    call_until(session, record, method, args, &|| ticket.stopped())
}

// The session lock is held only to take the state's snapshot; the snapshot is dropped before any file or index is read.
pub fn call_until(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    let (state, paths) = {
        let session = held(session);
        (Arc::clone(&session.state), session.paths.clone())
    };
    let planned = plan_until(&state, record, method, args, stopped);
    drop(state);
    finish_until(planned?, &paths, stopped)
}

#[tauri::command]
pub async fn plugin_call(
    app: tauri::AppHandle,
    approved: tauri::State<'_, Approved>,
    calls: tauri::State<'_, Calls>,
    id: String,
    call: String,
    method: String,
    args: Value,
) -> Result<Value, String> {
    use tauri::Manager;
    let record = approved.record(&id).ok_or_else(|| Refused::Denied.code())?;
    let method = Method::named(&method).ok_or_else(|| Refused::Unknown.code())?;
    let ticket = calls.begin(&id, &call).map_err(Refused::code)?;
    // Off the async runtime: a plugin keeping its calls busy never holds a thread the window needs.
    tauri::async_runtime::spawn_blocking(move || {
        let session = app.state::<Mutex<Session>>();
        call_now(&session, &record, &ticket, method, &args)
    })
    .await
    // A call that broke is a failure, never a stop: only a cancel the window asked for says cancelled.
    .map_err(|_| "failed".to_owned())?
    .map_err(Refused::code)
}

#[tauri::command]
pub fn plugin_cancel(calls: tauri::State<'_, Calls>, id: String, call: String) {
    calls.cancel(&id, &call);
}

#[cfg(test)]
#[path = "plugin_bridge_test.rs"]
mod tests;
