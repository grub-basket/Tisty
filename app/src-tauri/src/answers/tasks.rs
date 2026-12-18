use std::sync::Mutex;

use tisty_core::event::TaskPatch;
use tisty_core::witness::{self, Fact, channel};
use tisty_core::{Config, Op, Tag, Task};

use crate::clocking::Clock;
use crate::{
    Answer, Asking, Change, DoorDue, Filter, Refusal, Scope, Session, Snapshot, View, ahead,
    asking, dated_field, erasing, finding, held, herald, knocking, language, offering, recalled,
    refusal_code, repeated, tagged, tags_in_use, today, weighed, wiring, zone,
};
use tisty_core::api::documents::address;
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::links::refs;
use tisty_core::api::mcp::agent;
use tisty_core::api::tasks::series;
use tisty_core::api::tasks::shape;
use tisty_core::api::tasks::story;

#[tauri::command(async)]
pub fn task_left(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Vec<Left>> {
    let id: tisty_core::TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    session.reload()?;
    left_by(&session, id)
}

pub(crate) fn left_by(session: &Session, id: tisty_core::TaskId) -> Answer<Vec<Left>> {
    let Some(task) = session.state.tasks.get(&id) else {
        return Err(Refusal::of("notATaskId"));
    };

    let root = session.paths.data().to_path_buf();
    let shared = session.shared_now();
    let frees = session
        .carrier()
        .is_some_and(|carrier| carrier.frees_space());
    let docs = session.paths.docs();

    let left = task
        .references()
        .into_iter()
        .map(|one| match one.kind {
            // The window writes a document as `[title](tisty:doc/ID)`, which parses as a link.
            _ if one.target.starts_with("tisty:doc/") => {
                // A reference names the document by its file or by its id, depending on who wrote it.
                let named = refs::doc_aimed(&one.target).map(|(file, _)| file);
                let held = named.and_then(|raw| named_doc(&session.state, raw));
                let on_paper = held.and_then(|doc| docs::title_of(&docs, &doc.file));
                Left {
                    kind: "doc",
                    label: on_paper
                        .as_ref()
                        .filter(|title| !title.is_empty())
                        .cloned()
                        .or_else(|| one.label.clone()),
                    away: held.is_some_and(|doc| session.state.held_away(doc)),
                    gone: held.is_none() || on_paper.is_none(),
                    target: one.target,
                    bytes: None,
                }
            }
            // A task is named by its id, so it reads with the title it has now and opens in place.
            _ if one.target.starts_with(tisty_markdown::refs::TASK) => {
                let held = aimed_task(&one.target).and_then(|id| session.state.tasks.get(&id));
                Left {
                    kind: "task",
                    label: held
                        .map(|task| task.title.clone())
                        .or_else(|| one.label.clone()),
                    away: false,
                    gone: held.is_none(),
                    target: one.target,
                    bytes: None,
                }
            }
            refs::Kind::Doc => Left {
                kind: "named",
                label: one.label.clone(),
                away: false,
                gone: false,
                target: one.target,
                bytes: None,
            },
            refs::Kind::Link if attach::names_an_attachment(&one.target) => {
                let away = frees
                    .then(|| session.state.kept.get(finding::plain(&one.target)))
                    .flatten()
                    .map(|(_, bytes)| *bytes);
                let bytes = finding::weight_of(&one.target, &root, shared.as_deref(), away);
                Left {
                    kind: "file",
                    label: one.label.clone(),
                    away: false,
                    gone: bytes.is_none(),
                    target: one.target,
                    bytes,
                }
            }
            refs::Kind::Link => Left {
                kind: if one.target.starts_with("http") || address::doc_asked(&one.target).is_some()
                {
                    "link"
                } else {
                    "named"
                },
                label: one.label.clone(),
                away: false,
                gone: false,
                target: one.target,
                bytes: None,
            },
        })
        .collect();
    Ok(left)
}

fn aimed_task(target: &str) -> Option<tisty_core::TaskId> {
    let named = target.strip_prefix(tisty_markdown::refs::TASK)?;
    named.split('#').next()?.trim().parse().ok()
}

fn named_doc<'a>(state: &'a tisty_core::State, raw: &str) -> Option<&'a tisty_core::model::Kept> {
    raw.parse()
        .ok()
        .and_then(|id| state.docs.get(&id))
        .or_else(|| state.docs.values().find(|doc| doc.file == raw))
}

#[tauri::command]
pub fn task_refer(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    target: String,
    label: Option<String>,
) -> Answer<()> {
    let id: tisty_core::TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    session.reload()?;
    referred(&mut session, id, &target, label.as_deref())
}

pub(crate) fn referred(
    session: &mut Session,
    id: tisty_core::TaskId,
    target: &str,
    label: Option<&str>,
) -> Answer<()> {
    let task = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    if !task.is_open() {
        return Err(Refusal::of("taskClosed"));
    }
    let target = target.trim();
    let label = label
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .map(str::to_string);
    let held_refs = task.references();

    let (target, label, already) = if let Some(raw) = target.strip_prefix(refs::DOC) {
        let raw = raw.split('#').next().unwrap_or_default().trim();
        let doc = named_doc(&session.state, raw).ok_or_else(|| Refusal::of("noSuchDoc"))?;
        let label = label
            .or_else(|| docs::title_of(&session.paths.docs(), &doc.file))
            .filter(|one| !one.is_empty());
        // A document can be named by its id or by its file, so the same one is found either way.
        let already = held_refs.iter().any(|one| {
            refs::doc_aimed(&one.target)
                .and_then(|(file, _)| named_doc(&session.state, file))
                .is_some_and(|held| held.id == doc.id)
        });
        (format!("{}{}", refs::DOC, doc.file), label, already)
    } else if target.starts_with(tisty_markdown::refs::TASK) {
        let other = aimed_task(target).ok_or_else(|| Refusal::of("notATaskId"))?;
        if other == id {
            return Err(Refusal::of("referItself"));
        }
        let held = session
            .state
            .tasks
            .get(&other)
            .ok_or_else(|| Refusal::of("notATaskId"))?;
        let already = held_refs
            .iter()
            .any(|one| aimed_task(&one.target) == Some(other));
        (
            format!("{}{other}", tisty_markdown::refs::TASK),
            label.or_else(|| Some(held.title.clone())),
            already,
        )
    } else {
        let web = url::Url::parse(target).map_err(|_| Refusal::of("referNotALink"))?;
        if !matches!(web.scheme(), "http" | "https") || web.host_str().is_none() {
            return Err(Refusal::of("referNotALink"));
        }
        let already = held_refs.iter().any(|one| one.target == target);
        (target.to_string(), label, already)
    };
    if already {
        return Ok(());
    }

    let reads_back =
        |body: &str| matches!(refs::extract(body).as_slice(), [one] if one.target == target);
    let words = tisty_markdown::refs::labelled(label.as_deref().unwrap_or(&target));
    let body = [
        label.is_none().then(|| format!("<{target}>")),
        Some(format!("[{words}]({target})")),
        Some(format!("[{words}](<{target}>)")),
    ]
    .into_iter()
    .flatten()
    .find(|body| reads_back(body))
    .ok_or_else(|| Refusal::of("referNotALink"))?;
    short_enough(&body)?;

    let zone = jiff::tz::TimeZone::system().iana_name().map(str::to_string);
    let d = tisty_core::event::LogAdd::new(ulid::Ulid::generate(), body).in_zone(zone);
    session.commit(Op::TaskLog { id, d })?;
    Ok(())
}

#[tauri::command(async)]
pub fn task_story(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<story::Story> {
    let id: tisty_core::TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let (log, ()) = unheld_log(&session, |_| ())?;
    Ok(story::story(&log, id))
}

// The whole log takes tens of milliseconds to read, and the page being opened waits on the lock meanwhile.
pub(crate) fn unheld_log<T>(
    session: &Mutex<Session>,
    take: impl FnOnce(&Session) -> T,
) -> Answer<(Vec<tisty_core::Event>, T)> {
    let (store, taken) = {
        let mut session = held(session);
        session.reload()?;
        (session.paths.store(), take(&session))
    };
    // A segment this window closes mid-read fails the read, so the second one waits for its writes to end.
    let log = match tisty_core::store::read_all(&store) {
        Ok(log) => log,
        Err(_) => held(session).log()?,
    };
    Ok((log, taken))
}

#[tauri::command(async)]
pub fn task_series(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Option<series::Series>> {
    let id: tisty_core::TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    session.reload()?;
    Ok(series::series(&session.state, id))
}

#[tauri::command]
pub fn routines(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<series::Series>> {
    let mut session = held(&session);
    session.reload()?;
    Ok(series::routines(&session.state))
}

#[tauri::command]
pub fn archive_shape(session: tauri::State<'_, Mutex<Session>>) -> Answer<shape::Shape> {
    let mut session = held(&session);
    session.reload()?;
    let now = jiff::ZonedDateTime::now();
    Ok(shape::shape(
        &session.state,
        18,
        &now.time_zone().clone(),
        now.date(),
    ))
}

#[tauri::command]
pub async fn snapshot(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    view: Option<View>,
) -> Answer<Snapshot> {
    let mut clock = Clock::start("snapshot");
    let (stale, paths) = {
        let session = clock.held(&session);
        (session.stale(), session.paths.clone())
    };
    if stale {
        crate::answers::storing::catching_up(
            &session,
            &paths,
            "the store could not be read",
            witness::channel::WINDOW,
        )
        .await?;
    }
    let (photo, spoken) = photographed(&session, &mut clock, view)?;
    if let Some(spoken) = spoken {
        language(&app, &spoken);
    }
    Ok(photo)
}

/// The snapshot, and the language the settings now speak when it changed since the last one.
pub(crate) fn photographed(
    session: &Mutex<Session>,
    clock: &mut Clock,
    view: Option<View>,
) -> Answer<(Snapshot, Option<Option<String>>)> {
    // One at a time: a snapshot read before a write must never answer after one read since.
    let _turn = clock.waiting(|| {
        PHOTOGRAPHING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    });
    let (state, paths, config, locale) = {
        let mut session = clock.held(session);
        session.reload()?;
        (
            session.state.clone(),
            session.paths.clone(),
            session.config.clone(),
            session.locale.clone(),
        )
    };
    // A file caught mid-write by another hand keeps the language the window already speaks.
    let spoken = match Config::load(&paths.config_file()) {
        Ok(config) => config.and_then(|c| c.locale),
        Err(_) => locale.clone(),
    };
    let changed = match spoken == locale {
        true => None,
        false => {
            let mut session = clock.held(session);
            let changed = session.locale != spoken;
            session.locale = spoken.clone();
            changed.then(|| spoken.clone())
        }
    };
    let photo = tisty_session::photo::taken(&state, &paths, &config, spoken, view, today())?;
    Ok((photo, changed))
}

static PHOTOGRAPHING: Mutex<()> = Mutex::new(());

#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Edits {
    #[serde(default)]
    pub no_date: bool,
    #[serde(default)]
    pub no_deadline: bool,
    #[serde(default)]
    pub no_list: bool,
    #[serde(default)]
    pub no_priority: bool,
    #[serde(default)]
    pub no_repeat: bool,
    #[serde(default)]
    pub no_tags: Vec<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub deadline: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub take_offer: bool,
}

pub fn named_priority(raw: &str) -> Answer<tisty_core::Priority> {
    raw.parse().map_err(|_| Refusal::of("notAPriority"))
}

pub fn dated(
    raw: &str,
    now: &jiff::ZonedDateTime,
    spoken: &str,
) -> Result<tisty_core::DateSpec, Refusal> {
    if let Ok(day) = raw.parse::<jiff::civil::Date>() {
        return Ok(tisty_core::DateSpec::all_day(day, zone()));
    }
    if let Ok(when) = raw.parse::<jiff::civil::DateTime>() {
        return Ok(tisty_core::DateSpec::floating(when, zone()));
    }
    tisty_nl::parse_date(raw, now, spoken).ok_or_else(|| Refusal::about("notADate", raw))
}

#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Carried {
    described: Option<String>,
    verbatim: Option<bool>,
}

fn short_enough(body: &str) -> Result<(), Refusal> {
    tisty_core::state::short_enough(body).map_err(|e| match e {
        tisty_core::Error::TextTooLong { limit, .. } => {
            Refusal::about("textTooLong", weighed(limit))
        }
        _ => Refusal::of("internal"),
    })
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn capture(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    text: String,
    locale: String,
    view: Option<View>,
    edits: Option<Edits>,
    born: Option<super::born::Born>,
    carried: Option<Carried>,
) -> Answer<Task> {
    let task = {
        let mut session = held(&session);
        let began = session.writes();
        let spoken = session.locale.clone().unwrap_or(locale);
        let task = filed(&mut session, &text, &spoken, view, edits, born, carried)?;
        session.answered(began);
        task
    };
    let _ = herald::told(
        &app,
        tisty_core::api::tasks::herald::Happening::Filed {
            title: task.title.clone(),
        },
    );
    Ok(task)
}

pub(crate) fn filed(
    session: &mut Session,
    text: &str,
    spoken: &str,
    view: Option<View>,
    edits: Option<Edits>,
    born: Option<super::born::Born>,
    carried: Option<Carried>,
) -> Answer<Task> {
    let carried = carried.unwrap_or_default();
    let verbatim = carried.verbatim == Some(true);
    let described = carried
        .described
        .as_deref()
        .map(str::trim)
        .filter(|body| !body.is_empty())
        .map(str::to_string);
    if let Some(body) = &described {
        short_enough(body)?;
    }
    let now = jiff::ZonedDateTime::now();
    let read = tisty_nl::parse(if verbatim { "" } else { text }, &now, spoken);
    let mut draft: tisty_core::api::tasks::capture::Draft = read.clone().into();
    if verbatim {
        draft.title = text.trim().to_string();
    }

    if let Some(view) = view {
        if draft.filing.is_none()
            && let Some(list) = &view.list
        {
            let id = list.parse().map_err(|_| Refusal::of("notAListId"))?;
            draft.filing = Some(tisty_core::api::tasks::capture::Filing::Kept(id));
        }
        for name in &view.tags {
            if let Ok(tag) = Tag::written(name)
                && !draft.tags.contains(&tag)
            {
                draft.tags.push(tag);
            }
        }
        if draft.date.is_none() && view.window.as_deref() == Some("today") {
            draft.date = Some(tisty_core::DateSpec::all_day(today(), zone()));
        }
    }

    let edits = edits.unwrap_or_default();
    edits.apply(&mut draft, &now, spoken)?;
    if let Some(spec) = &draft.deadline {
        ahead(spec, &now, "pastDeadline")?;
    }
    if !verbatim && let Some(title) = edits.retitled(text, &read, spoken) {
        draft.title = title;
    }
    let whole = born
        .unwrap_or_default()
        .rooted(&session.state, &mut draft)?;

    let plan = tisty_core::api::tasks::capture::plan(&session.state, draft)?;
    let mut ops = match whole {
        Some(whole) => super::parts::with_whole(plan.ops, plan.task, whole),
        None => plan.ops,
    };
    if let Some(body) = described {
        ops.push(Op::TaskDescribe {
            id: plan.task,
            d: tisty_core::event::Body { body: Some(body) },
        });
    }
    session.commit_all(ops)?;
    session
        .state
        .tasks
        .get(&plan.task)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))
}

#[tauri::command]
pub fn read(
    session: tauri::State<'_, Mutex<Session>>,
    text: String,
    locale: String,
) -> Answer<tisty_nl::Parsed> {
    let spoken = held(&session).locale.clone().unwrap_or(locale);
    Ok(tisty_nl::parse(&text, &jiff::ZonedDateTime::now(), &spoken))
}

#[derive(serde::Serialize)]
pub struct Known {
    lists: Vec<tisty_core::List>,
    tags: Vec<crate::Counted>,
}

#[tauri::command(async)]
pub fn capture_known(session: tauri::State<'_, Mutex<Session>>) -> Answer<Known> {
    let mut session = held(&session);
    session.reload()?;
    Ok(Known {
        lists: session.state.ordered_lists().into_iter().cloned().collect(),
        tags: tags_in_use(&session.state),
    })
}

#[tauri::command]
pub fn patch(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    change: Change,
    locale: String,
) -> Answer<Task> {
    patched(&session, &mut Clock::start("patch"), id, change, locale)
}

pub(crate) fn patched(
    session: &Mutex<Session>,
    clock: &mut Clock,
    id: String,
    change: Change,
    locale: String,
) -> Answer<Task> {
    let id: tisty_core::TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = clock.held(session);
    let began = session.writes();
    let spoken = session.locale.clone().unwrap_or(locale);
    let now = jiff::ZonedDateTime::now();
    let task = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?
        .clone();

    let d = TaskPatch {
        title: change
            .title
            .as_deref()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty()),
        date: dated_field(change.date.as_deref(), change.no_date, &now, &spoken)?,
        deadline: {
            let field = dated_field(
                change.deadline.as_deref(),
                change.no_deadline,
                &now,
                &spoken,
            )?;
            if let Some(Some(spec)) = &field {
                ahead(spec, &now, "pastDeadline")?;
            }
            field
        },
        priority: change.priority.as_deref().map(named_priority).transpose()?,
        tags: tagged(&task, &change)?,
        reminders: recalled(&task, &change, &now)?,
        repeat: repeated(&change, &now)?,
        // Converting and opening to agents are verbs of their own, never part of an edit.
        ..Default::default()
    };
    if matches!(d.repeat, Some(Some(_)))
        && let Some(why) = session.state.repeat_refused(id)
    {
        return Err(Refusal::of(why));
    }

    let mut ops = Vec::new();
    let named = match change.list_named.as_deref().map(str::trim) {
        Some(name) if !name.is_empty() => Some(match session.state.list_called(name).as_slice() {
            [one] if one.archived => return Err(Refusal::about("archivedList", name)),
            [one] => one.id,
            [_, _, ..] => return Err(Refusal::about("manyLists", name)),
            [] => {
                let made = ulid::Ulid::generate();
                ops.push(Op::ListAdd {
                    id: made,
                    d: tisty_core::event::ListAdd {
                        name: name.to_string(),
                        order: session.state.next_list_order(),
                        color: None,
                    },
                });
                made
            }
        }),
        _ => None,
    };

    let filed = match (named, &change.list, change.inbox) {
        (Some(id), _, _) => Some(Some(id)),
        (None, Some(raw), _) => Some(Some(raw.parse().map_err(|_| Refusal::of("notAListId"))?)),
        (None, None, true) => Some(None),
        _ => None,
    };

    if d != TaskPatch::default() {
        ops.push(Op::TaskUpdate { id, d });
    }
    if let Some(body) = &change.description {
        let kept = body.trim().to_string();
        short_enough(&kept)?;
        ops.push(Op::TaskDescribe {
            id,
            d: tisty_core::event::Body {
                body: (!kept.is_empty()).then_some(kept),
            },
        });
    }
    if let Some(list) = filed {
        ops.push(Op::TaskMove {
            id,
            d: tisty_core::event::TaskMove {
                part_of: None,
                list: Some(list),
                order: None,
            },
        });
    }
    if !ops.is_empty() {
        session.commit_all(ops)?;
    }
    let task = session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    session.answered(began);
    Ok(task)
}

#[tauri::command]
pub fn discard(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    staying: Option<Vec<String>>,
) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let began = session.writes();
    super::mothers::kept_back(&mut session, id, staying)?;
    session.commit(Op::TaskDrop { id })?;
    let task = session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    session.answered(began);
    Ok(task)
}

#[tauri::command]
pub fn fold(session: tauri::State<'_, Mutex<Session>>, id: String, away: bool) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let began = session.writes();
    session.commit(if away {
        Op::TaskHide { id }
    } else {
        Op::TaskShow { id }
    })?;
    let task = session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    session.answered(began);
    Ok(task)
}

#[tauri::command]
pub fn steps_said(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    steps: Vec<String>,
    keep: bool,
) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let began = session.writes();
    let said: Vec<tisty_core::model::StepId> = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?
        .steps
        .iter()
        // Only the steps the person was shown: a word that arrived meanwhile waits for its own answer.
        .filter(|one| one.said && !one.done && steps.contains(&one.id.to_string()))
        .map(|one| one.id)
        .collect();
    // Turned down, a step was never ticked, so the trail must not read it as unticked.
    let answered: Vec<Op> = said
        .into_iter()
        .map(|step| {
            let d = tisty_core::event::StepRef { step };
            match keep {
                true => Op::StepDone { id, d },
                false => Op::StepUnsaid { id, d },
            }
        })
        .collect();
    if !answered.is_empty() {
        session.commit_all(answered)?;
    }
    let task = session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    session.answered(began);
    Ok(task)
}

/// The person takes an agent's important mark off a note, a step or a record; one gone already is left so.
#[tauri::command]
pub fn unmark(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    target: String,
) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let target: ulid::Ulid = target.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let began = session.writes();
    let marked = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?
        .important(target)
        .is_some();
    if marked {
        session.commit(Op::TaskMark {
            id,
            d: tisty_core::event::Mark::new(target, false),
        })?;
    }
    let task = session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    session.answered(began);
    Ok(task)
}

#[tauri::command]
pub fn still_open(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let marked = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?
        .resolved
        .is_some();
    if marked {
        session.commit(Op::TaskUnresolve { id })?;
    }
    session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))
}

/// The person answers an agent's asking to reopen by leaving the task closed.
#[tauri::command]
pub fn leave_closed(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let asked = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?
        .reopen_asked
        .is_some();
    if asked {
        session.commit(Op::TaskReopenUnask { id })?;
    }
    session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))
}

#[tauri::command]
pub fn give_to_agent(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let task = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    if task.is_open() && !session.state.agents_own(task) {
        session.commit(Op::TaskOwner {
            id,
            d: tisty_core::event::Handing::to(false),
        })?;
    }
    session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))
}

#[tauri::command]
pub fn owner_seen(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let task = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    if task.owner_asked.is_some() || task.handed.is_some() {
        session.commit(Op::TaskOwnerUnask { id })?;
    }
    session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))
}

#[tauri::command]
pub fn note_break(kind: String, said: Option<String>, frames: String, stopped: bool) {
    let cut = |text: String, most: usize| text.chars().take(most).collect::<String>();
    let facts = [
        ("kind", Fact::Why(cut(kind, 40))),
        // Only what the engine words itself is written: anything else may repeat what it was given.
        (
            "said",
            Fact::Why(match said.map(|said| cut(said, 200)) {
                Some(said) if tisty_core::bug_report::engine_said(&said) => said,
                None => String::new(),
                Some(_) => "<withheld>".to_string(),
            }),
        ),
        ("frames", Fact::Why(cut(frames, 400))),
    ];
    if stopped {
        witness::error(
            channel::WINDOW,
            "the window broke and stopped drawing",
            &facts,
        );
    } else {
        witness::warn(
            channel::WINDOW,
            "the window met an error and kept drawing",
            &facts,
        );
    }
}

#[tauri::command]
pub fn note_trouble(code: String, name: Option<String>) {
    let Some(code) = refusal_code(&code) else {
        return;
    };
    let mut facts = vec![("code", Fact::Code(code))];
    if let Some(name) = name.filter(|one| opaque(one)) {
        facts.push(("at", Fact::Path(std::path::PathBuf::from(name))));
    }
    witness::warn(channel::WINDOW, "the window showed a refusal", &facts);
}

/// The log is meant to be shared, so only names that say nothing the person wrote go in.
fn opaque(name: &str) -> bool {
    let a_doc = name.split_once('-').is_some_and(|(stem, n)| {
        stem.len() == 8
            && stem
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            && n.len() == 4
            && n.bytes().all(|b| b.is_ascii_digit())
    });
    let a_ulid = name.parse::<ulid::Ulid>().is_ok();
    let inside = name.starts_with("attachments/") || name.starts_with("docs/");
    a_doc || a_ulid || inside
}

#[tauri::command]
pub fn star_due(session: tauri::State<'_, Mutex<Session>>) -> Answer<bool> {
    let mut session = held(&session);
    let now = jiff::Timestamp::now();
    let asked = session.config.asked_for_a_star;
    let since = session.config.here_since;
    let papers = session
        .state
        .docs
        .values()
        .filter(|one| one.page_of.is_none())
        .count();
    let counted = || {
        let filter = Filter {
            scope: Scope::Archived,
            ..Default::default()
        };
        let today = today();
        session
            .state
            .archived_tasks()
            .filter(|task| filter.matches(task, today))
            .count()
    };
    let decided = asking(asked, since, now, papers, counted);
    match decided {
        Asking::Start => {
            session.keep(|c| c.here_since = Some(now))?;
            Ok(false)
        }
        Asking::Wait => Ok(false),
        Asking::Now => Ok(true),
    }
}

#[tauri::command]
pub fn star_done(session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    held(&session).keep(|c| c.asked_for_a_star = Some(true))
}

/// Once: whether a change cut short was set aside since the window last asked.
#[tauri::command]
pub fn torn_told(session: tauri::State<'_, Mutex<Session>>) -> Answer<bool> {
    Ok(std::mem::take(&mut held(&session).set_aside))
}

#[tauri::command(async)]
pub fn door_due(session: tauri::State<'_, Mutex<Session>>) -> Answer<Option<DoorDue>> {
    let (open, asked) = {
        let session = held(&session);
        let open = session.seated_agent().is_some();
        let knock = agent::knocked(&session.paths);
        if let Some(due) = knocking(open, knock, session.config.knock_heard) {
            return Ok(Some(due));
        }
        (open, session.config.asked_to_wire.unwrap_or(false))
    };
    if asked {
        return Ok(None);
    }
    let seen = wiring::seen();
    Ok(offering(
        seen.len(),
        seen.iter().filter(|one| one.wired).count(),
        open,
    ))
}

#[tauri::command]
pub fn door_heard(session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    held(&session).keep(|c| c.knock_heard = Some(jiff::Timestamp::now()))
}

#[tauri::command]
pub fn door_done(session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    held(&session).keep(|c| c.asked_to_wire = Some(true))
}

#[tauri::command]
pub fn erase(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<()> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    erasing(&mut held(&session), id)
}

#[tauri::command]
pub fn reopen(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    let began = session.writes();
    let task = tisty_session::tasks::reopen(&mut *session, id)?;
    session.answered(began);
    Ok(task)
}

#[derive(serde::Serialize)]
pub struct Left {
    kind: &'static str,
    target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    away: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    gone: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    bytes: Option<u64>,
}

impl Edits {
    pub(crate) fn apply(
        &self,
        draft: &mut tisty_core::api::tasks::capture::Draft,
        now: &jiff::ZonedDateTime,
        spoken: &str,
    ) -> Result<(), Refusal> {
        if self.no_date {
            draft.date = None;
        }
        if self.no_deadline {
            draft.deadline = None;
        }
        if self.no_list {
            draft.filing = None;
        }
        if self.no_priority {
            draft.priority = None;
        }
        if self.no_repeat {
            draft.repeat = None;
        }
        for name in &self.no_tags {
            if let Ok(tag) = Tag::new(name) {
                draft.tags.retain(|kept| *kept != tag);
            }
        }
        if let Some(raw) = &self.date {
            draft.date = Some(dated(raw, now, spoken)?);
        }
        if let Some(raw) = &self.deadline {
            draft.deadline = Some(dated(raw, now, spoken)?);
        }
        if let Some(name) = &self.priority {
            draft.priority = Some(named_priority(name)?);
        }
        Ok(())
    }

    pub(crate) fn retitled(
        &self,
        text: &str,
        read: &tisty_nl::Parsed,
        spoken: &str,
    ) -> Option<String> {
        let undone = self.no_date
            || self.no_deadline
            || self.no_list
            || self.no_priority
            || self.no_repeat
            || !self.no_tags.is_empty();
        if !undone && !self.take_offer {
            return None;
        }

        let letters: Vec<char> = text.chars().collect();
        let mut kept: Vec<tisty_nl::Span> = read
            .spans
            .iter()
            .copied()
            .filter(|span| !self.unmarked(span, &letters))
            .collect();

        if self.take_offer
            && let Some(offer) = read.offers.first()
        {
            kept.extend(offer.spans.iter().copied());
        }
        Some(tisty_nl::title_without(text, &kept, spoken))
    }

    fn unmarked(&self, span: &tisty_nl::Span, letters: &[char]) -> bool {
        match span.mark {
            tisty_nl::Mark::Date => self.no_date,
            tisty_nl::Mark::Repeat => self.no_repeat,
            tisty_nl::Mark::Deadline => self.no_deadline,
            tisty_nl::Mark::List => self.no_list,
            tisty_nl::Mark::Priority => self.no_priority,
            tisty_nl::Mark::Tag => {
                let written: String = letters[span.from..span.to].iter().collect();
                Tag::new(written.trim_start_matches('#')).is_ok_and(|tag| {
                    self.no_tags
                        .iter()
                        .any(|name| Tag::new(name) == Ok(tag.clone()))
                })
            }
        }
    }
}

#[tauri::command(async)]
pub fn task_step_dates(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Vec<tisty_core::api::tasks::dated::Dated>> {
    let id = super::parts::task_id(&id)?;
    let (log, task) = unheld_log(&session, |session| session.state.tasks.get(&id).cloned())?;
    Ok(task.map_or_else(Vec::new, |task| {
        tisty_core::api::tasks::dated::dated(&log, &task)
    }))
}

#[cfg(test)]
#[path = "tasks_test.rs"]
mod tests;
