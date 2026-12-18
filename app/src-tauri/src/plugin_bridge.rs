use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, PoisonError, RwLock};

use serde::Serialize;
use serde_json::Value;
use tisty_core::Paths;
use tisty_core::api::links::brainsty;
use tisty_core::api::tasks::task_docs;
use tisty_core::model::{DocId, FolderId, Kept};
use tisty_core::{State, Status, Task, TaskId};
use tisty_plugin::api::SERVED;
use tisty_plugin::bridge::{Method, Target, reaches, unlocks};
use tisty_plugin::record::{Installed, Standing};

use crate::{Session, held};

const MOST_ITEMS: usize = 500;
const LONGEST_BODY: usize = 200_000;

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

    #[cfg(test)]
    pub fn close(&self, id: &str) {
        self.open
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
    }

    fn record(&self, id: &str) -> Option<Installed> {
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
}

impl Refused {
    fn code(self) -> String {
        match self {
            Self::Unknown => "unknown",
            Self::Denied => "denied",
            Self::Invalid => "invalid",
        }
        .to_owned()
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
}

// Decided under the session lock; the file itself is read once the lock is let go.
pub fn plan(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Planned, Refused> {
    match method {
        Method::TasksList => {
            let list = text_arg(args, "list")?;
            let cards: Vec<TaskCard> = state
                .tasks
                .values()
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
    }
}

pub fn finish(planned: Planned, paths: &Paths) -> Result<Value, Refused> {
    finished(planned, &paths.docs(), Some(paths))
}

fn drawn(asked: Drawn, brain: Option<&Paths>) -> Result<Value, Refused> {
    let Drawn { sight, near, dates } = asked;
    let network = brain.and_then(|paths| brainsty::network(paths, |id| sight.shows(id), &near));
    json(&network.map(|mut network| {
        network.dated(&dates);
        network
    }))
}

fn finished(planned: Planned, docs: &Path, brain: Option<&Paths>) -> Result<Value, Refused> {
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
        Planned::Network(asked) => drawn(asked, brain),
        Planned::Card(sight, id) => {
            let today = jiff::ZonedDateTime::now().date();
            let card = brain
                .and_then(|paths| brainsty::card_of(paths, &id, today, |one| sight.shows(one)));
            json(&card)
        }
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
    finished(plan(state, record, method, args)?, docs, None)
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

#[tauri::command(async)]
pub fn plugin_call(
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
    id: String,
    method: String,
    args: Value,
) -> Result<Value, String> {
    let record = approved.record(&id).ok_or_else(|| Refused::Denied.code())?;
    let method = Method::named(&method).ok_or_else(|| Refused::Unknown.code())?;
    let (planned, paths) = {
        let session = held(&session);
        let planned = plan(&session.state, &record, method, &args);
        (planned, session.paths.clone())
    };
    finish(planned.map_err(Refused::code)?, &paths).map_err(Refused::code)
}

#[cfg(test)]
#[path = "plugin_bridge_test.rs"]
mod tests;
