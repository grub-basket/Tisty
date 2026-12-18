use std::sync::Mutex;

use jiff::civil::{Date, DateTime};
use tisty_core::Op;
use tisty_core::api::documents::diary::{self, Words};
use tisty_core::api::documents::diary_day::{self, DayAt};
use tisty_core::witness::channel;

use crate::{Answer, Refusal, Session, blamed, caught, held, signing};
use tisty_core::api::documents::diary_page;
use tisty_core::api::documents::docs;
use tisty_core::api::links::brainstorm;

#[derive(Debug, serde::Serialize)]
pub struct Kept {
    pub book: Option<String>,
    pub page: Option<String>,
    pub day: String,
    pub open: bool,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Today {
    pub book: String,
    pub page: String,
}

fn words(session: &Session) -> &'static Words {
    diary::words_for(&tisty_core::model::spoken(session.locale.as_deref()))
}

fn now() -> DateTime {
    jiff::ZonedDateTime::now().datetime()
}

#[tauri::command(async)]
pub fn diary_of(session: tauri::State<'_, Mutex<Session>>) -> Kept {
    kept(&held(&session), now().date())
}

pub fn kept(session: &Session, today: Date) -> Kept {
    let book = diary::book_of(&session.paths.docs(), &session.state, today.year());
    Kept {
        page: book
            .and_then(|one| diary::page_of(&session.state, one.id, today.month()))
            .map(|one| one.file.clone()),
        book: book.map(|one| one.file.clone()),
        day: diary::day_title(today, words(session)),
        open: session.state.diary_open,
    }
}

#[tauri::command(async)]
pub fn diary_today(session: tauri::State<'_, Mutex<Session>>) -> Answer<Today> {
    let mut session = held(&session);
    let root = session.paths.docs();
    opening(&mut session, &root, now().date())
}

pub fn opening(
    session: &mut Session,
    door: &(impl docs::Door + ?Sized),
    today: Date,
) -> Answer<Today> {
    let root = session.paths.docs();
    let writer = session.writer();
    let maker = diary::Maker {
        root: &root,
        device: &session.config.device_id,
        by: signing(&session.state),
        writer: &writer,
    };
    let opened = diary::opened(&maker, &session.state, today, words(session))
        .map_err(|e| blamed(channel::WINDOW, "the diary could not be opened", e))?;
    let opening = match opened {
        diary::Opened::Ready(opening) => opening,
        diary::Opened::Locked { .. } => return Err(Refusal::of("documentLocked")),
        diary::Opened::Waiting { behind } => {
            let named: Vec<String> = behind
                .iter()
                .map(|device| format!("«{}»", session.state.called(device)))
                .collect();
            return Err(Refusal::about("diaryBehind", named.join(", ")));
        }
    };
    let made = !opening.ops.is_empty();
    if made {
        session.commit_all(opening.ops.clone())?;
    }
    let named = diary::named(door, &session.writer(), &opening).map_err(|e| {
        blamed(
            channel::WINDOW,
            "the diary's book could not name its month",
            e,
        )
    })?;
    if let Some(whole) = named {
        let hand = signing(&session.state);
        session.retell(&opening.book, &whole, hand);
    }
    Ok(Today {
        book: opening.book,
        page: opening.page,
    })
}

#[tauri::command(async)]
pub fn diary_write(session: tauri::State<'_, Mutex<Session>>, text: String) -> Answer<Today> {
    let (mut session, alone) = super::papers::held_alone(&session)?;
    writing(&mut session, alone, &text, now().date())
}

pub fn writing(
    session: &mut Session,
    alone: docs::Alone,
    text: &str,
    today: Date,
) -> Answer<Today> {
    if text.trim().is_empty() {
        return Err(Refusal::of("untitled"));
    }
    written_today(session, alone, today, |_| text.to_string())
}

#[tauri::command(async)]
pub fn diary_stick(session: tauri::State<'_, Mutex<Session>>, note: String) -> Answer<Today> {
    let (mut session, alone) = super::papers::held_alone(&session)?;
    sticking(&mut session, alone, &note, now(), brainstorm::roll())
}

pub fn sticking(
    session: &mut Session,
    alone: docs::Alone,
    note: &str,
    at: DateTime,
    roll: u32,
) -> Answer<Today> {
    if note.trim().is_empty() {
        return Err(Refusal::of("untitled"));
    }
    if note.trim().chars().count() > brainstorm::IDEA_AT_MOST {
        return Err(Refusal::about(
            "ideaTooLong",
            brainstorm::IDEA_AT_MOST.to_string(),
        ));
    }
    written_today(session, alone, at.date(), |was| {
        brainstorm::stuck_beside(was, note, at, roll)
    })
}

#[tauri::command(async)]
pub fn diary_file_idea(
    session: tauri::State<'_, Mutex<Session>>,
    idea: String,
    heading: String,
) -> Answer<Today> {
    let (mut session, alone) = super::papers::held_alone(&session)?;
    filing(&mut session, alone, &idea, &heading, now().date())
}

pub fn filing(
    session: &mut Session,
    alone: docs::Alone,
    idea: &str,
    heading: &str,
    today: Date,
) -> Answer<Today> {
    if idea.trim().is_empty() {
        return Err(Refusal::of("untitled"));
    }
    written_today(session, alone, today, |_| brainstorm::filed(idea, heading))
}

fn written_today(
    session: &mut Session,
    alone: docs::Alone,
    today: Date,
    said: impl FnOnce(&str) -> String,
) -> Answer<Today> {
    let opened = opening(session, &alone, today)?;
    super::papers::writable(&session.state, &opened.page)?;
    let words = words(session);
    let whole = docs::amend_unkept(&alone, &session.writer(), &opened.page, |was| {
        Some(diary::written_on(was, today, words, &said(was)))
    })
    .map_err(super::papers::unwritten)?
    .unwrap_or_default();
    drop(alone);
    session.corpus.forget(&opened.page);
    let hand = signing(&session.state);
    session.retell(&opened.page, &whole, hand);
    Ok(opened)
}

#[tauri::command(async)]
pub fn diary_agents(session: tauri::State<'_, Mutex<Session>>, open: bool) -> Answer<()> {
    let mut session = held(&session);
    if session.state.diary_open != open {
        session.commit(Op::DiaryAgents { open })?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
pub struct Opened {
    day: i8,
    nth: usize,
}

impl From<Opened> for DayAt {
    fn from(open: Opened) -> Self {
        DayAt {
            day: open.day,
            nth: open.nth,
        }
    }
}

#[tauri::command(async)]
pub fn diary_laid(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    body: String,
    said: Labels,
    open: Option<Opened>,
) -> Answer<tauri::ipc::Response> {
    caught("diary_laid", || {
        tauri::ipc::Response::new(laid_page(&session, &file, &body, &said, open).into_bytes())
    })
}

fn laid_page(
    session: &Mutex<Session>,
    file: &str,
    body: &str,
    said: &Labels,
    open: Option<Opened>,
) -> String {
    let days = diary_page::days(body);
    let (strips, words) = {
        let session = held(session);
        let strips = seen(&session, file, |page| diary_page::strips(&days, page));
        (strips.unwrap_or_default(), words(&session))
    };
    let said = diary_page::Said {
        one: &said.one,
        many: &said.many,
        empty: &said.empty,
        writing: &said.writing,
        keep: &said.keep,
        cancel: &said.cancel,
    };
    diary_page::laid(&days, &strips, words, &said, open.map(DayAt::from))
}

#[tauri::command(async)]
pub fn diary_day_words(body: String, at: Opened) -> Answer<Option<String>> {
    caught("diary_day_words", || diary_day::words(&body, at.into()))
}

#[tauri::command(async)]
pub fn diary_rewrite(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    at: Opened,
    was: String,
    words: String,
) -> Answer<Today> {
    caught("diary_rewrite", || {
        let (mut session, alone) = super::papers::held_alone(&session)?;
        rewriting(&mut session, alone, &file, at.into(), &was, &words)
    })?
}

pub fn rewriting(
    session: &mut Session,
    alone: docs::Alone,
    file: &str,
    at: DayAt,
    was: &str,
    words: &str,
) -> Answer<Today> {
    day_amended(session, alone, file, |body| {
        diary_day::rewritten(body, at, was, words)
    })
}

#[tauri::command(async)]
pub fn diary_unstick(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    at: Opened,
    note: usize,
    shown: String,
) -> Answer<Today> {
    caught("diary_unstick", || {
        let (mut session, alone) = super::papers::held_alone(&session)?;
        unsticking(&mut session, alone, &file, at.into(), note, &shown)
    })?
}

pub fn unsticking(
    session: &mut Session,
    alone: docs::Alone,
    file: &str,
    at: DayAt,
    note: usize,
    shown: &str,
) -> Answer<Today> {
    day_amended(session, alone, file, |body| {
        diary_day::unstuck(body, at, shown, note)
    })
}

#[tauri::command(async)]
pub fn diary_strike(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    at: Opened,
    entry: usize,
    shown: String,
) -> Answer<Today> {
    caught("diary_strike", || {
        let (mut session, alone) = super::papers::held_alone(&session)?;
        striking(&mut session, alone, &file, at.into(), entry, &shown)
    })?
}

pub fn striking(
    session: &mut Session,
    alone: docs::Alone,
    file: &str,
    at: DayAt,
    entry: usize,
    shown: &str,
) -> Answer<Today> {
    day_amended(session, alone, file, |body| {
        diary_day::struck(body, at, shown, entry)
    })
}

fn day_amended(
    session: &mut Session,
    alone: docs::Alone,
    file: &str,
    change: impl FnOnce(&str) -> Option<String>,
) -> Answer<Today> {
    let root = session.paths.docs();
    let page = session.state.docs.values().find(|one| one.file == file);
    let book = page
        .filter(|one| diary::holds(&root, &session.state, one))
        .and_then(|one| session.state.docs.get(&one.page_of?))
        .map(|one| one.file.clone())
        .ok_or_else(|| Refusal::of("diaryPageGone"))?;
    super::papers::writable(&session.state, file)?;
    let whole = docs::amend_unkept(&alone, &session.writer(), file, change)
        .map_err(super::papers::unwritten)?
        .ok_or_else(|| Refusal::of("diaryDayChanged"))?;
    drop(alone);
    session.corpus.forget(file);
    let hand = signing(&session.state);
    session.retell(file, &whole, hand);
    Ok(Today {
        book,
        page: file.to_string(),
    })
}

#[tauri::command(async)]
pub fn diary_newest(session: tauri::State<'_, Mutex<Session>>, file: String) -> Option<String> {
    newest(&held(&session), &file)
}

pub fn newest(session: &Session, file: &str) -> Option<String> {
    let book = session
        .state
        .docs
        .values()
        .find(|one| one.file == file && one.diary && one.page_of.is_none())?;
    diary::newest_page(&session.state, book.id).map(|one| one.file.clone())
}

#[derive(Debug, serde::Deserialize)]
pub struct Labels {
    one: String,
    many: String,
    empty: String,
    writing: String,
    keep: String,
    cancel: String,
}

#[tauri::command(async)]
pub fn diary_closed(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    body: String,
) -> String {
    let days = diary_page::days(&body);
    seen(&held(&session), &file, |page| {
        diary_page::print(&diary_page::strips(&days, page))
    })
    .unwrap_or_default()
}

fn seen<T>(session: &Session, file: &str, look: impl FnOnce(&diary_page::Page) -> T) -> Option<T> {
    let kept = session.state.docs.values().find(|one| one.file == file)?;
    let root = session.paths.docs();
    let zone = jiff::tz::TimeZone::system();
    Some(look(&diary_page::Page {
        root: &root,
        state: &session.state,
        kept,
        today: now().date(),
        zone: &zone,
    }))
}

#[cfg(test)]
#[path = "diary_test.rs"]
mod tests;
