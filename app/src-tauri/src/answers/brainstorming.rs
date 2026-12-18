use std::sync::Mutex;

use tisty_core::Op;
use tisty_core::witness::channel;

use crate::{Answer, Refusal, Session, blamed, held, signing};
use tisty_core::api::documents::docs;
use tisty_core::api::links::brainstorm;

#[derive(Debug, serde::Serialize)]
pub struct Jotted {
    pub file: String,
    pub made: bool,
}

#[tauri::command(async)]
pub fn jot(
    session: tauri::State<'_, Mutex<Session>>,
    idea: String,
    title: String,
) -> Answer<Jotted> {
    let (mut now, alone) = super::papers::held_alone(&session)?;
    jotting(
        &mut now,
        alone,
        &idea,
        &title,
        jiff::ZonedDateTime::now().datetime(),
        brainstorm::roll(),
    )
}

// Ideas stands in the library before any idea is written, so opening it is what makes the sheet.
#[tauri::command(async)]
pub fn brainstorm_begun(
    session: tauri::State<'_, Mutex<Session>>,
    title: String,
) -> Answer<String> {
    beginning(&mut held(&session), &title)
}

pub fn beginning(session: &mut Session, title: &str) -> Answer<String> {
    if let Some((file, _)) = found(session, true) {
        return Ok(file);
    }
    let file = made_anew(session, title)?;
    session.brainstorm = Some(file.clone());
    Ok(file)
}

#[derive(Debug, serde::Serialize)]
pub struct Pinned {
    pub file: String,
    pub ideas: usize,
    pub marked: usize,
}

#[tauri::command(async)]
pub fn brainstorm_of(session: tauri::State<'_, Mutex<Session>>) -> Option<Pinned> {
    pinned(&mut held(&session))
}

pub fn pinned(session: &mut Session) -> Option<Pinned> {
    let whole = !session.brainstorm_looked;
    session.brainstorm_looked = true;
    let (file, body) = found(session, whole)?;
    let marked = session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .map_or(0, |kept| brainstorm::marked(kept, &body).len());
    Some(Pinned {
        ideas: brainstorm::ideas(&body),
        marked,
        file,
    })
}

#[tauri::command(async)]
pub fn idea_unflag(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    heading: String,
    text: String,
) -> Answer<()> {
    unflagging(
        &mut held(&session),
        &file,
        tisty_core::event::Idea { heading, text },
    )
}

pub fn unflagging(session: &mut Session, file: &str, idea: tisty_core::event::Idea) -> Answer<()> {
    let Some(kept) = session.state.docs.values().find(|one| one.file == file) else {
        return Err(Refusal::of("noSuchDoc"));
    };
    if !kept.ideas_flagged.iter().any(|one| one.idea == idea) {
        return Ok(());
    }
    let id = kept.id;
    session.commit(Op::IdeaUnflag { id, idea })?;
    Ok(())
}

#[tauri::command(async)]
pub fn idea_to_doc(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    idea: String,
    heading: String,
) -> Answer<()> {
    let (mut now, alone) = super::papers::held_alone(&session)?;
    filing(&mut now, alone, &file, &idea, &heading)
}

pub fn filing(
    session: &mut Session,
    alone: docs::Alone,
    file: &str,
    idea: &str,
    heading: &str,
) -> Answer<()> {
    if idea.trim().is_empty() {
        return Err(Refusal::of("untitled"));
    }
    if !session.state.docs.values().any(|one| one.file == file) {
        return Err(Refusal::of("noSuchDoc"));
    }
    super::papers::writable(&session.state, file)?;
    let whole = docs::append(
        &alone,
        &session.writer(),
        file,
        &brainstorm::filed(idea, heading),
    )
    .map_err(super::papers::unwritten)?;
    drop(alone);
    session.corpus.forget(file);
    let hand = signing(&session.state);
    session.retell(file, &whole, hand);
    Ok(())
}

fn found(session: &mut Session, whole: bool) -> Option<(String, String)> {
    let kept = brainstorm::find(
        &session.paths.docs(),
        &session.state,
        session.brainstorm.as_deref(),
        whole,
    )
    .map(|(one, body)| (one.file.clone(), body));
    session.brainstorm = kept.as_ref().map(|(file, _)| file.clone());
    kept
}

pub fn jotting(
    session: &mut Session,
    alone: docs::Alone,
    idea: &str,
    title: &str,
    at: jiff::civil::DateTime,
    roll: u32,
) -> Answer<Jotted> {
    if idea.trim().is_empty() {
        return Err(Refusal::of("untitled"));
    }
    if idea.trim().chars().count() > brainstorm::IDEA_AT_MOST {
        return Err(Refusal::about(
            "ideaTooLong",
            brainstorm::IDEA_AT_MOST.to_string(),
        ));
    }
    let (file, was, made) = match found(session, true) {
        Some((file, body)) => (file, body, false),
        None => {
            let file = made_anew(session, title)?;
            (file, brainstorm::opening(title), true)
        }
    };
    super::papers::writable(&session.state, &file)?;
    session.brainstorm = Some(file.clone());
    let used = brainstorm::proposed_from(&session.state, &file);
    let whole = docs::append(
        &alone,
        &session.writer(),
        &file,
        &brainstorm::jotted_next(&was, &used, idea, at, roll),
    )
    .map_err(super::papers::unwritten)?;
    drop(alone);
    session.corpus.forget(&file);
    let hand = signing(&session.state);
    session.retell(&file, &whole, hand);
    Ok(Jotted { file, made })
}

fn made_anew(session: &mut Session, title: &str) -> Answer<String> {
    let body = brainstorm::opening(title);
    let made = docs::create_by(
        &session.paths.docs(),
        &session.writer(),
        &session.config.device_id,
        &body,
    )
    .map_err(|e| blamed(channel::WINDOW, "a brainstorm could not be made", e))?;
    let order = tisty_core::order::last_of(
        session
            .state
            .docs
            .values()
            .filter(|one| one.page_of.is_none() && one.folder.is_none())
            .map(|one| one.order.as_str()),
    );
    let by = signing(&session.state);
    session.commit(Op::DocAdd {
        id: ulid::Ulid::generate(),
        d: tisty_core::event::DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by,
            file: made.id.clone(),
            order,
            said: Some(tisty_core::event::Said::of(&body)),
            folder: None,
            page_of: None,
            task_of: None,
            edited: None,
        },
    })?;
    Ok(made.id)
}

#[cfg(test)]
#[path = "brainstorming_test.rs"]
mod tests;
