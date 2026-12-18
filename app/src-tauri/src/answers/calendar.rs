use std::sync::Mutex;

use tisty_core::api::tasks::ics::{self, Kind, Odd, Taken, Unread};
use tisty_core::config::Calendar;
use tisty_core::model::Repeat;
use tisty_core::{DateSpec, Op};

use crate::platform::{Current, Links};
use crate::{Answer, Refusal, Session, held};
use tisty_core::api::tasks::calendar;
use tisty_core::api::tasks::capture;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    at: usize,
    kind: &'static str,
    title: String,
    date: Option<DateSpec>,
    deadline: Option<DateSpec>,
    repeat: Option<Repeat>,
    reminder: Option<DateSpec>,
    place: String,
    odd: Vec<Odd>,
    done: bool,
    already: bool,
    takeable: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Brought {
    found: Vec<Found>,
    invitation: bool,
    stamp: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Made {
    made: usize,
    missed: usize,
}

fn unread(why: Unread) -> Refusal {
    Refusal::of(match why {
        Unread::NotACalendar => "icsNotACalendar",
        Unread::TooBig => "icsTooBig",
        Unread::TooMany => "icsTooMany",
    })
}

// The same door every file from outside passes: a local calendar file, never a share or a climb.
fn calendar_at(path: &str) -> Result<(ics::Calendar, String), Refusal> {
    let at = crate::viewing::asked(path, None)
        .filter(|one| crate::viewing::calendar(one))
        .ok_or_else(|| Refusal::of("icsUnreadable"))?;
    let size = std::fs::metadata(&at)
        .map_err(|_| Refusal::of("icsUnreadable"))?
        .len();
    if size > ics::BYTES_AT_MOST as u64 {
        return Err(unread(Unread::TooBig));
    }
    let bytes = std::fs::read(&at).map_err(|_| Refusal::of("icsUnreadable"))?;
    let stamp = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, one| {
        (hash ^ u64::from(*one)).wrapping_mul(0x0100_0000_01b3)
    });
    Ok((
        ics::read_bytes(&bytes).map_err(unread)?,
        format!("{stamp:016x}"),
    ))
}

fn already(session: &Session, taken: &Taken) -> bool {
    taken
        .source
        .as_ref()
        .is_some_and(|source| session.state.sourced.contains_key(source))
}

#[tauri::command(async)]
pub fn ics_read(session: tauri::State<'_, Mutex<Session>>, path: String) -> Answer<Brought> {
    let (calendar, stamp) = calendar_at(&path)?;
    let mut session = held(&session);
    session.reload()?;
    let now = jiff::ZonedDateTime::now();
    let found = calendar
        .items
        .iter()
        .enumerate()
        .map(|(at, item)| {
            let taken = ics::taken(item, &now);
            let already = already(&session, &taken);
            Found {
                at,
                kind: match item.kind {
                    Kind::Event => "event",
                    Kind::Todo => "todo",
                },
                takeable: taken.takeable() && !already,
                title: taken.title,
                date: taken.date,
                deadline: taken.deadline,
                repeat: taken.repeat,
                reminder: taken.reminder,
                place: taken.place,
                odd: taken.odd,
                done: taken.done,
                already,
            }
        })
        .collect();
    Ok(Brought {
        found,
        invitation: calendar.method.as_deref() == Some("REQUEST"),
        stamp,
    })
}

fn drafted(taken: Taken, list: Option<tisty_core::ListId>) -> capture::Draft {
    capture::Draft {
        title: taken.title,
        date: taken.date,
        deadline: taken.deadline,
        priority: taken.priority,
        filing: list.map(capture::Filing::Kept),
        repeat: taken.repeat,
        source: taken.source,
        ..Default::default()
    }
}

/// Each task is its own write, so two entries sharing one identity in a file still make one task.
#[tauri::command(async)]
pub fn ics_take(
    session: tauri::State<'_, Mutex<Session>>,
    path: String,
    stamp: String,
    mut picked: Vec<usize>,
    list: Option<String>,
) -> Answer<Made> {
    picked.sort_unstable();
    picked.dedup();
    let list = list
        .map(|one| one.parse().map_err(|_| Refusal::of("notAListId")))
        .transpose()?;
    let (calendar, now_stamp) = calendar_at(&path)?;
    // The picks name entries by their place in the file that was shown, which a rewrite moves.
    if now_stamp != stamp {
        return Err(Refusal::of("icsChanged"));
    }
    let mut session = held(&session);
    session.reload()?;
    let now = jiff::ZonedDateTime::now();
    let wanted = picked.len();
    let mut made = 0;
    for item in picked.iter().filter_map(|at| calendar.items.get(*at)) {
        let taken = ics::taken(item, &now);
        if !taken.takeable() || already(&session, &taken) {
            continue;
        }
        let (reminder, described) = (taken.reminder.clone(), taken.described.clone());
        // One entry the core turns down leaves the others to be taken.
        let Ok(plan) = capture::plan(&session.state, drafted(taken, list)) else {
            continue;
        };
        let mut ops = plan.ops;
        for op in &mut ops {
            if let Op::TaskAdd { id, d } = op
                && *id == plan.task
            {
                d.reminders.extend(reminder.clone());
            }
        }
        if let Some(body) = described {
            ops.push(Op::TaskDescribe {
                id: plan.task,
                d: tisty_core::event::Body { body: Some(body) },
            });
        }
        // What was already made stays made: a write that fails partway says so only when nothing came in.
        if let Err(e) = session.commit_all(ops) {
            if made == 0 {
                return Err(e.into());
            }
            break;
        }
        made += 1;
    }
    Ok(Made {
        made,
        missed: wanted - made,
    })
}

// A calendar named here is used this once; only the settings keep one.
#[tauri::command(async)]
pub fn save_to_calendar(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    calendar: Option<String>,
) -> Answer<bool> {
    let id: tisty_core::TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let once = calendar.as_deref().map(chosen).transpose()?;
    let mut session = held(&session);
    session.reload()?;
    let Some(going) = going_to(once, session.config.calendar) else {
        return Ok(false);
    };
    let task = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    let now = jiff::ZonedDateTime::now();
    let link = crate::viewing::task_link(&id.to_string());
    let entry = calendar::entry(task, &link, &now).ok_or_else(|| Refusal::of("calendarUndated"))?;
    let kept_in = session.paths.cache().join("calendar");
    drop(session);
    match going {
        Calendar::Google => opened(&calendar::google(&entry)),
        Calendar::Outlook => opened(&calendar::outlook(&entry)),
        Calendar::OutlookWork => opened(&calendar::outlook_work(&entry)),
        Calendar::Apple => handed(&kept_in, &entry, now.timestamp()),
    }?;
    Ok(true)
}

pub(crate) fn going_to(once: Option<Calendar>, kept: Option<Calendar>) -> Option<Calendar> {
    once.or(kept.filter(|one| opens_here(*one)))
}

pub(crate) fn chosen(said: &str) -> Answer<Calendar> {
    said.parse::<Calendar>()
        .ok()
        .filter(|one| opens_here(*one))
        .ok_or_else(|| Refusal::of("notACalendar"))
}

pub(crate) fn opens_here(calendar: Calendar) -> bool {
    calendar != Calendar::Apple || Current::CALENDAR_APP.is_some()
}

fn opened(page: &str) -> Answer<()> {
    tauri_plugin_opener::open_url(page, None::<&str>)
        .map_err(|_| Refusal::about("cannotOpen", page.to_string()))
}

fn handed(
    kept_in: &std::path::Path,
    entry: &calendar::Entry,
    stamp: jiff::Timestamp,
) -> Answer<()> {
    let at = kept_in.join(format!("{}.ics", entry.id));
    std::fs::create_dir_all(kept_in)
        .and_then(|()| std::fs::write(&at, ics::written(entry, stamp)))
        .map_err(|_| Refusal::of("cannotWrite"))?;
    let _ = forget_read(kept_in, &at);
    tauri_plugin_opener::open_path(&at, Current::CALENDAR_APP)
        .map_err(|_| Refusal::about("cannotOpen", at.display().to_string()))
}

// Calendar reads a file after `open` returns, so only those it long finished with go.
fn forget_read(kept_in: &std::path::Path, kept: &std::path::Path) -> std::io::Result<()> {
    for one in std::fs::read_dir(kept_in)?.flatten() {
        let old = one
            .metadata()
            .and_then(|facts| facts.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age > READ_WITHIN));
        if old && one.path() != kept {
            std::fs::remove_file(one.path())?;
        }
    }
    Ok(())
}

const READ_WITHIN: std::time::Duration = std::time::Duration::from_secs(10 * 60);

#[cfg(test)]
#[path = "calendar_test.rs"]
mod tests;
