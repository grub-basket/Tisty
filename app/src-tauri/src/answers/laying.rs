use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::Instant;

use super::papers::{Kept, book_of, named_anew, renaming, unwritten, writable};
use crate::{Answer, Refusal, Session, held, signing};

pub(crate) fn saved(
    session: &Mutex<Session>,
    id: String,
    body: String,
    anyway: Option<bool>,
    since: Option<String>,
    turn: Option<super::turns::Turn>,
) -> Answer<Kept> {
    let (mut now, alone) = held_alone(session)?;
    let file = id.clone();
    let turn = turn.as_ref();
    super::turns::begun(&mut now, &file, turn)?;
    let ready = writable(&now.state, &id).and_then(|()| ready_to_write(&now, &id, anyway, since));
    let ready = match ready {
        Ok(ready) => ready,
        Err(refused) => return super::turns::ended(&mut now, &file, turn, Err(refused), |_| true),
    };
    let (root, data) = (now.paths.docs(), now.paths.data().to_path_buf());
    // The disk is written with the session free: only the commit that tells of it needs the session.
    drop(now);
    let laid = laid_down(&alone, &root, &data, &id, &body, ready);
    let (mut now, alone) = taken_back(session, alone);
    let began = now.writes();
    let out = laid.map(|laid| {
        let told = laid.told();
        let alone = match alone {
            Back::Held(alone) => Some(alone),
            Back::Again(alone) if still_as_laid(&root, &id, &laid) => alone,
            Back::Again(_) => return laid.kept(id, &body),
        };
        // Thrown away or locked while the page was being written: the page holds the words, the log tells nothing of them.
        if writable(&now.state, &id).is_err() {
            return laid.kept(id, &body);
        }
        if let Some(told) = told {
            now.own.wrote_paper(&id, told);
        }
        let kept = settled_in(&mut now, alone, id, &body, laid);
        now.answered_fully(began);
        kept
    });
    super::turns::ended(&mut now, &file, turn, out, |_| true)
}

enum Back {
    Held(tisty_core::docs::Alone),
    Again(Option<tisty_core::docs::Alone>),
}

// Never waited for with the documents' lock in hand: whoever holds the session may be waiting on that lock.
fn taken_back(
    session: &Mutex<Session>,
    alone: tisty_core::docs::Alone,
) -> (MutexGuard<'_, Session>, Back) {
    match session.try_lock() {
        Ok(now) => (now, Back::Held(alone)),
        Err(TryLockError::Poisoned(now)) => (now.into_inner(), Back::Held(alone)),
        Err(TryLockError::WouldBlock) => {
            drop(alone);
            match held_alone(session) {
                Ok((now, alone)) => (now, Back::Again(Some(alone))),
                Err(_) => (held(session), Back::Again(None)),
            }
        }
    }
}

// The lock was let go between the write and its commit, so a write that came after it owns the telling.
fn still_as_laid(root: &std::path::Path, id: &str, laid: &Laid) -> bool {
    match laid {
        Laid::Unchanged { .. } => true,
        Laid::Written { told, .. } => {
            told.is_some() && tisty_core::docs::told_of(root, id).as_ref() == told.as_ref()
        }
    }
}

// The lock is waited for with the session free, and the session is never waited for with the lock in hand.
pub(crate) fn held_alone(
    session: &Mutex<Session>,
) -> Answer<(MutexGuard<'_, Session>, tisty_core::docs::Alone)> {
    let root = held(session).paths.docs();
    let until = Instant::now() + tisty_core::docs::LOCK_WAIT;
    loop {
        let alone = tisty_core::docs::hold_by(&root, until)
            .ok_or_else(|| unwritten(tisty_core::Error::AlreadyRunning))?;
        match session.try_lock() {
            Ok(now) => return Ok((now, alone)),
            Err(TryLockError::Poisoned(now)) => return Ok((now.into_inner(), alone)),
            Err(TryLockError::WouldBlock) => drop(alone),
        }
        let now = held(session);
        if let Some(alone) = tisty_core::docs::hold_by(&root, Instant::now()) {
            return Ok((now, alone));
        }
    }
}

pub(crate) fn written_by_hand(
    session: &mut Session,
    id: String,
    body: String,
    anyway: Option<bool>,
    since: Option<String>,
) -> Answer<Kept> {
    let alone = tisty_core::docs::hold(&session.paths.docs())
        .ok_or_else(|| unwritten(tisty_core::Error::AlreadyRunning))?;
    writable(&session.state, &id)?;
    written_open(session, alone, id, body, anyway, since)
}

/// Written past a lock or an archive: only for a line Tisty itself takes out of a document.
pub(crate) fn written_open(
    session: &mut Session,
    alone: tisty_core::docs::Alone,
    id: String,
    body: String,
    anyway: Option<bool>,
    since: Option<String>,
) -> Answer<Kept> {
    let ready = ready_to_write(session, &id, anyway, since)?;
    let (root, data) = (session.paths.docs(), session.paths.data().to_path_buf());
    let laid = laid_down(&alone, &root, &data, &id, &body, ready)?;
    Ok(settled_in(session, Some(alone), id, &body, laid))
}

pub(crate) struct Ready {
    built_on: Option<String>,
    since: Option<String>,
    anyway: bool,
}

fn ready_to_write(
    session: &Session,
    id: &str,
    anyway: Option<bool>,
    since: Option<String>,
) -> Answer<Ready> {
    super::agents_homes::read_here(session, id)?;
    let anyway = anyway.unwrap_or(false);
    // Written anyway, the words came from what the page was opened on, not from what the disk holds now.
    let built_on = since.clone();
    let since = since.filter(|_| !anyway);
    if since.is_none() && !anyway && session.moved(id) {
        return Err(Refusal::about("documentMoved", id));
    }
    Ok(Ready {
        built_on,
        since,
        anyway,
    })
}

pub(crate) enum Laid {
    Unchanged {
        print: String,
    },
    Written {
        replaced: Option<String>,
        print: String,
        told: Option<String>,
    },
}

impl Laid {
    fn told(&self) -> Option<String> {
        match self {
            Laid::Unchanged { .. } => None,
            Laid::Written { told, .. } => told.clone(),
        }
    }

    fn kept(self, id: String, body: &str) -> Kept {
        let title = tisty_core::docs::titled(body);
        match self {
            Laid::Unchanged { print } | Laid::Written { print, .. } => Kept { id, title, print },
        }
    }
}

fn laid_down(
    alone: &tisty_core::docs::Alone,
    root: &std::path::Path,
    data: &std::path::Path,
    id: &str,
    body: &str,
    ready: Ready,
) -> Answer<Laid> {
    let was = tisty_core::docs::read(root, id).ok();
    if let Some(was) = &was
        && tisty_core::docs::unchanged(was, body)
    {
        let print = tisty_core::docs::print_of_text(was);
        return Ok(Laid::Unchanged { print });
    }
    let replaced = match ready.anyway {
        true => ready.built_on,
        false => was.as_deref().map(tisty_core::docs::print_of_text),
    };
    let print = tisty_core::docs::print_of_text(body);
    let by = tisty_core::history::Writer::now(data, None);
    let wrote = match &ready.since {
        Some(seen) => tisty_core::docs::write_over(alone, &by, id, body, seen),
        None => tisty_core::docs::write_by(alone, &by, id, body).map(|()| true),
    };
    if !wrote.map_err(unwritten)? {
        return Err(Refusal::about("documentMoved", id));
    }
    // Read with the documents' lock still held, so nobody else's write can be taken for this one.
    let told = tisty_core::docs::told_of(root, id);
    Ok(Laid::Written {
        replaced,
        print,
        told,
    })
}

fn settled_in(
    session: &mut Session,
    alone: Option<tisty_core::docs::Alone>,
    id: String,
    body: &str,
    laid: Laid,
) -> Kept {
    let Laid::Written { replaced, .. } = &laid else {
        return laid.kept(id, body);
    };
    session.mind_body(&id, &tisty_core::docs::settled(body));
    session.corpus.forget(&id);
    let title = tisty_core::docs::titled(body);
    let book = book_of(session, &id, &title);
    let renaming = alone.and_then(|alone| renaming(alone, &book));
    let hand = signing(&session.state);
    session.retell_over(&id, body, hand, replaced.as_deref());
    if let Some(alone) = renaming {
        named_anew(session, &alone, book, &id, &title);
    }
    laid.kept(id, body)
}
