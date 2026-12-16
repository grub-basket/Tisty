use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::Instant;

use tisty_core::witness::{self, Fact, channel};
use tisty_core::{Op, Reading, State};

use crate::{
    Answer, Refusal, Session, Task, blamed, caught, doc_out, elsewhere, folder_open, held, placed,
    reading_as, said, signing, stop, weighed,
};

#[tauri::command]
pub fn doc_file(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    folder: Option<String>,
    before: Option<String>,
) -> Answer<()> {
    let folder = folder
        .map(|at| at.parse().map_err(|_| Refusal::of("noSuchFolder")))
        .transpose()?;
    let mut session = held(&session);

    let id = id.parse().map_err(|_| Refusal::of("noSuchDoc"))?;
    let before: Option<tisty_core::model::DocId> = before
        .map(|at| at.parse().map_err(|_| Refusal::of("noSuchDoc")))
        .transpose()?;
    match session.state.docs.get(&id) {
        None => return Err(Refusal::of("noSuchDoc")),
        Some(one) if one.page_of.is_some() => return Err(Refusal::of("pageStaysPut")),
        Some(_) => {}
    }
    doc_out(&session.state, id)?;
    super::placing::may_file(&session, id)?;
    super::placing::may_lodge(&session, id, folder)?;
    if let Some(at) = folder {
        if !session.state.folders.contains_key(&at) {
            return Err(Refusal::of("noSuchFolder"));
        }
        folder_open(&session.state, at, true)?;
    }

    if before.is_some_and(|at| at == id) {
        return Err(Refusal::of("intoItself"));
    }
    super::agents_homes::resolved(&session.state, id, folder)?;
    let (folder, before, mut ops) = match super::agents_homes::into_room(&session, id, folder) {
        Some((room, made)) => (Some(room), None, made),
        None => (folder, before, Vec::new()),
    };
    ops.extend(beside_docs(&session.state, id, folder, before));
    ops.extend(super::tongues::following(&session.state, id, folder));
    session.commit_all(ops)?;
    let went: Vec<String> = std::iter::once(id)
        .chain(session.state.kin(id))
        .filter_map(|one| session.state.docs.get(&one))
        .map(|one| one.file.clone())
        .collect();
    super::agents_homes::moved_here(&mut session, &went)
}

pub fn beside_docs(
    state: &State,
    id: tisty_core::model::DocId,
    folder: Option<tisty_core::model::FolderId>,
    before: Option<tisty_core::model::DocId>,
) -> Vec<Op> {
    let mut sitting: Vec<&tisty_core::model::Kept> = state
        .docs
        .values()
        .filter(|one| {
            one.page_of.is_none() && !state.held_away(one) && one.folder == folder && one.id != id
        })
        .collect();
    sitting.sort_by(|a, b| a.order.cmp(&b.order).then(a.id.cmp(&b.id)));
    let keys: Vec<&str> = sitting.iter().map(|one| one.order.as_str()).collect();
    let (mine, fresh) = tisty_core::order::dealt(
        &keys,
        stop(before.map(|at| sitting.iter().position(|one| one.id == at))),
    );
    let mut ops: Vec<Op> = sitting
        .iter()
        .zip(fresh)
        .filter_map(|(one, order)| {
            order.map(|order| Op::DocMove {
                id: one.id,
                d: tisty_core::event::Filed {
                    folder: None,
                    page_of: None,
                    order: Some(order),
                },
            })
        })
        .collect();
    ops.push(Op::DocMove {
        id,
        d: tisty_core::event::Filed {
            folder: Some(folder),
            page_of: None,
            order: Some(mine),
        },
    });
    ops
}

#[tauri::command(async)]
pub fn doc_read(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<String> {
    caught("doc_read", || read_minded(&session, id))?
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opened {
    body: String,
    print: String,
}

/// The print rides back with the save, so only the words the window actually holds are written over.
#[tauri::command(async)]
pub fn doc_opened(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    turn: Option<super::turns::Turn>,
) -> Answer<Opened> {
    caught("doc_opened", || {
        if let Some(turn) = &turn {
            held(&session).turns.opened(&id, turn);
        }
        let began = Instant::now();
        let body = read_minded(&session, id.clone())?;
        tisty_core::opened::slow_document(began.elapsed(), body.len());
        let opened_file = held(&session).paths.opened_file();
        tisty_core::forgotten::opened(&opened_file, &id);
        let print = tisty_core::docs::print_of_text(&body);
        Ok(Opened { body, print })
    })?
}

fn read_minded(session: &Mutex<Session>, id: String) -> Answer<String> {
    let root = held(session).paths.docs();
    let read = tisty_core::docs::read_patiently(&root, &id);
    if let Ok(body) = &read {
        let mut session = held(session);
        session.mind_body(&id, body);
        noted(&mut session, &id, body);
    }
    read.map_err(|e| match e {
        tisty_core::Error::DocumentTooBig { bytes, limit } => {
            witness::warn(
                channel::WINDOW,
                "a document too big to hold was not opened",
                &[
                    ("id", witness::Fact::Id(id)),
                    ("bytes", witness::Fact::Bytes(bytes)),
                ],
            );
            Refusal::about("documentTooBig", weighed(limit))
        }
        e if unreadable(&e) => cannot_read(&e, id),
        _ if !root.join(format!("{id}.md")).exists() && still_coming(session, &id) => {
            Refusal::about("docComing", id)
        }
        _ => Refusal::about("noSuchDoc", id),
    })
}

fn still_coming(session: &Mutex<Session>, id: &str) -> bool {
    let carrier = held(session).carrier();
    carrier.is_some_and(|carrier| carrier.paper_waiting(id))
}

pub(crate) fn unreadable(e: &tisty_core::Error) -> bool {
    matches!(e, tisty_core::Error::Io(why) if why.kind() != std::io::ErrorKind::NotFound)
}

pub(crate) fn cannot_read(e: &tisty_core::Error, id: impl Into<String>) -> Refusal {
    witness::warn(
        channel::WINDOW,
        "a document is there and could not be read",
        &e.told(),
    );
    Refusal::about("cannotRead", id)
}

#[derive(Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    made: Option<i64>,
    /// When its first language was made: the day each of its languages says by default.
    tongue_made: Option<i64>,
    wrote: Option<i64>,
    bytes: u64,
    pages: usize,
    author: Option<String>,
    editor: Option<String>,
    born: Option<String>,
    signed_as: Option<String>,
    edited_as: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    edited: Option<Edited>,
}

#[derive(Debug, serde::Serialize)]
pub struct Edited {
    by: super::folio_editing::Named,
    editors: Vec<super::folio_editing::Named>,
}

// The log keeps what a parcel said; each entry is checked again here, against the Folio document it names.
pub(crate) fn edited_facts(
    edited: &tisty_core::event::Edited,
    maker: Option<&tisty_carrier::folio_limits::FolioMaker>,
) -> Option<Edited> {
    let named = super::folio_editing::named;
    let entries: Vec<tisty_envelope::Editor> =
        serde_json::from_value(edited.editors.clone()).ok()?;
    let editors: Vec<_> = entries
        .iter()
        .filter(|one| one.r#in == edited.folio && tisty_envelope::editors::holds(one))
        .map(|one| named(one.name.clone(), Some(&one.root), maker))
        .collect();
    (!editors.is_empty()).then(|| Edited {
        by: named(
            edited.by.clone().unwrap_or_default(),
            Some(&edited.root),
            maker,
        ),
        editors,
    })
}

/// A file from outside Tisty tells only what the disk knows of it; no log names its author.
pub(crate) fn outside_facts(at: &std::path::Path) -> Answer<Facts> {
    let about =
        std::fs::metadata(at).map_err(|_| Refusal::about("noSuchDoc", at.display().to_string()))?;
    Ok(Facts {
        made: seconds(about.created()),
        wrote: seconds(about.modified()),
        bytes: about.len(),
        ..Facts::default()
    })
}

fn seconds(at: std::io::Result<std::time::SystemTime>) -> Option<i64> {
    at.ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|gone| gone.as_secs() as i64)
}

#[tauri::command(async)]
pub fn keep_file(at: String, bytes: Vec<u8>) -> Answer<()> {
    std::fs::write(&at, bytes).map_err(|e| {
        blamed(
            channel::WINDOW,
            "a file the window made could not be written",
            tisty_core::Error::Io(e),
        )
    })
}

// On paper my own documents carry the name I sign with, or else the alias I use now.
fn signed_on_paper(state: &State, kept: &tisty_core::model::Kept) -> Option<String> {
    let mine = !kept.guest && state.mine(kept);
    let me = || {
        state
            .signed
            .name
            .clone()
            .or_else(|| state.signed.alias.clone())
    };
    mine.then(me)
        .flatten()
        .or_else(|| state.author_of(kept).map(str::to_string))
}

// My hand on another person's document reads as my name too; on a guest's it stays as written.
fn edited_on_paper(state: &State, kept: &tisty_core::model::Kept, hand: &str) -> String {
    match &state.signed.name {
        Some(name) if !kept.guest && state.mine_to_write(hand) => name.clone(),
        _ => hand.to_string(),
    }
}

#[tauri::command(async)]
pub fn doc_facts(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Facts> {
    let session = held(&session);
    let root = session.paths.docs();
    let kept = session.state.docs.values().find(|one| one.file == id);
    let made = kept.map(super::tongues::made_at);
    let tongue_made = kept.and_then(|one| super::tongues::first_made(&session.state, one));
    let pages = kept.map_or(0, |one| session.state.pages_of(one.id).len());
    let author = kept
        .and_then(|one| session.state.author_of(one))
        .map(str::to_string);
    let editor = kept
        .and_then(|one| session.state.editor_of(one))
        .map(str::to_string);
    let born = kept
        .and_then(|one| session.state.born_of(one))
        .map(str::to_string);
    let at = tisty_core::docs::resolve(&root, &id)
        .map_err(|_| Refusal::about("noSuchDoc", id.clone()))?;
    let about = std::fs::metadata(&at).map_err(|_| Refusal::about("noSuchDoc", id))?;
    let wrote = kept
        .and_then(|one| one.wrote)
        .map(|at| at.as_second())
        .or_else(|| seconds(about.modified()));
    let signed_as = kept.and_then(|one| signed_on_paper(&session.state, one));
    // One person who both wrote and edited it is said once on paper.
    let edited_as = kept
        .and_then(|one| {
            editor
                .as_deref()
                .map(|hand| edited_on_paper(&session.state, one, hand))
        })
        .filter(|hand| {
            !signed_as
                .as_deref()
                .is_some_and(|by| tisty_core::state::same_name(by, hand))
        });
    let edited = kept.and_then(|one| one.edited.as_ref()).and_then(|one| {
        let maker = tisty_carrier::folio_limits::maker(&session.paths.private());
        edited_facts(one, maker.as_ref())
    });
    Ok(Facts {
        made,
        tongue_made,
        wrote,
        bytes: about.len(),
        pages,
        author,
        editor,
        born,
        signed_as,
        edited_as,
        edited,
    })
}

#[tauri::command]
pub fn doc_lock(session: tauri::State<'_, Mutex<Session>>, id: String, shut: bool) -> Answer<()> {
    let id = id.parse().map_err(|_| Refusal::of("noSuchDoc"))?;
    let mut session = held(&session);
    match session.state.docs.get(&id) {
        None => return Err(Refusal::of("noSuchDoc")),
        Some(one) if shut && one.page_of.is_some() => return Err(Refusal::of("lockIsTheDocs")),
        Some(_) => {}
    }
    doc_out(&session.state, id)?;
    let ops = super::tongues::with_kin(&session.state, id)
        .map(|id| match shut {
            true => Op::DocLock { id },
            false => Op::DocUnlock { id },
        })
        .collect();
    session.commit_all(ops)?;
    Ok(())
}

#[tauri::command]
pub fn doc_away(session: tauri::State<'_, Mutex<Session>>, id: String, away: bool) -> Answer<()> {
    let id = id.parse().map_err(|_| Refusal::of("noSuchDoc"))?;
    let mut session = held(&session);
    if !session.state.docs.contains_key(&id) {
        return Err(Refusal::of("noSuchDoc"));
    }
    doc_out(&session.state, id)?;
    // Bringing back is always allowed, so a sheet an older version archived can come home.
    if away {
        super::placing::may_go(&session, id)?;
    }
    let ops = super::tongues::with_kin(&session.state, id)
        .map(|id| match away {
            true => Op::DocArchive { id },
            false => Op::DocUnarchive { id },
        })
        .collect();
    session.commit_all(ops)?;
    Ok(())
}

#[tauri::command]
pub fn doc_unflag(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<()> {
    unmarked(
        &session,
        &id,
        |one| one.flagged.is_some(),
        |id| Op::DocUnflag { id },
    )
}

#[tauri::command]
pub fn doc_keep_compacted(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<()> {
    unmarked(
        &session,
        &id,
        |one| one.compacted.is_some(),
        |id| Op::DocUncompacted { id },
    )
}

#[tauri::command(async)]
pub fn doc_compacted_last(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<bool> {
    Ok(compacted_last(&held(&session), &id))
}

pub fn compacted_last(session: &Session, id: &str) -> bool {
    session
        .state
        .docs
        .values()
        .find(|one| one.file == id)
        .and_then(|one| one.compacted.as_ref())
        .is_some_and(|done| {
            tisty_core::docs::read(&session.paths.docs(), id).is_ok_and(|now| done.still_last(&now))
        })
}

fn unmarked(
    session: &tauri::State<'_, Mutex<Session>>,
    id: &str,
    marked: impl Fn(&tisty_core::model::Kept) -> bool,
    settle: impl Fn(tisty_core::model::DocId) -> Op,
) -> Answer<()> {
    let id = id.parse().map_err(|_| Refusal::of("noSuchDoc"))?;
    let mut session = held(session);
    match session.state.docs.get(&id) {
        None => Err(Refusal::of("noSuchDoc")),
        Some(one) if !marked(one) => Ok(()),
        Some(_) => {
            session.commit(settle(id))?;
            Ok(())
        }
    }
}

#[tauri::command]
pub fn spelled(said: String) -> String {
    tisty_core::docs::spelled(&said)
}

#[tauri::command]
pub fn doc_adopt(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
) -> Answer<tisty_core::docs::Doc> {
    held(&session).take_in(&file)
}

#[tauri::command]
pub fn doc_let_go(session: tauri::State<'_, Mutex<Session>>, file: String) -> Answer<()> {
    held(&session).let_go_of(&file)
}

pub(crate) fn doc_made(
    session: &mut Session,
    folder: Option<tisty_core::model::FolderId>,
    page_of: Option<tisty_core::model::DocId>,
    existing: bool,
) -> Answer<tisty_core::docs::Doc> {
    if let Some(at) = folder {
        if !session.state.folders.contains_key(&at) {
            return Err(Refusal::of("noSuchFolder"));
        }
        folder_open(&session.state, at, true)?;
    }
    let under = match page_of {
        Some(up) => match session.state.docs.get(&up) {
            None => return Err(Refusal::of("noSuchDoc")),
            Some(one) if one.page_of.is_some() => return Err(Refusal::of("pageOfPage")),
            Some(one) if session.state.held_away(one) => {
                return Err(Refusal::of("pageOfAway"));
            }
            Some(one) if one.locked => return Err(Refusal::of("pageOfLocked")),
            Some(one) => Some(one.folder),
        },
        None => None,
    };
    let folder = under.unwrap_or(folder);
    super::placing::may_make(session, folder, page_of, tisty_core::places::Making::Doc)?;
    if existing
        && page_of.is_none()
        && let Some(kept) = super::agents_sync::one_rules_file(session, folder)
    {
        return Ok(kept);
    }
    let seed = match page_of {
        Some(_) => String::new(),
        None => super::agents_sync::seeded(session, folder),
    };
    made_with(session, folder, page_of, &seed)
}

/// A new document holding `seed`, approved as it is written, last in its place.
pub(crate) fn made_with(
    session: &mut Session,
    folder: Option<tisty_core::model::FolderId>,
    page_of: Option<tisty_core::model::DocId>,
    seed: &str,
) -> Answer<tisty_core::docs::Doc> {
    let made = tisty_core::docs::create_by(
        &session.paths.docs(),
        &session.writer(),
        &session.config.device_id,
        seed,
    )
    .map_err(|e| blamed(channel::WINDOW, "a document could not be made", e))?;

    let order = tisty_core::order::last_of(
        session
            .state
            .docs
            .values()
            .filter(|one| one.page_of == page_of && (page_of.is_some() || one.folder == folder))
            .map(|one| one.order.as_str()),
    );
    let signed_as = signing(&session.state);
    session.commit(Op::DocAdd {
        id: ulid::Ulid::generate(),
        d: tisty_core::event::DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: signed_as.clone(),
            file: made.id.clone(),
            order,
            said: Some(tisty_core::event::Said::of(seed).agreed()),
            folder,
            page_of,
            task_of: None,
            edited: None,
        },
    })?;
    Ok(made)
}

#[tauri::command]
pub fn doc_page(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    page_of: Option<String>,
) -> Answer<()> {
    let id: tisty_core::model::DocId = id.parse().map_err(|_| Refusal::of("noSuchDoc"))?;
    let page_of = page_of
        .map(|up| up.parse().map_err(|_| Refusal::of("noSuchDoc")))
        .transpose()?;
    let mut session = held(&session);

    match session.state.docs.get(&id) {
        None => return Err(Refusal::of("noSuchDoc")),
        Some(one) if one.page_of == page_of => return Ok(()),
        Some(_) => {}
    }
    if session.state.shut(id) {
        return Err(Refusal::of("lockedStaysPut"));
    }
    doc_out(&session.state, id)?;
    super::placing::may_hang(&session, id, page_of)?;
    if let Some(up) = page_of {
        if up == id {
            return Err(Refusal::of("pageOfPage"));
        }
        doc_out(&session.state, up)?;
        match session.state.docs.get(&up) {
            None => return Err(Refusal::of("noSuchDoc")),
            Some(one) if one.page_of.is_some() => return Err(Refusal::of("pageOfPage")),
            Some(one) if session.state.held_away(one) => {
                return Err(Refusal::of("pageOfAway"));
            }
            Some(one) if one.locked => return Err(Refusal::of("pageOfLocked")),
            Some(_) => {}
        }
        if let (Some(page), Some(over)) = (session.state.docs.get(&id), session.state.docs.get(&up))
            && !tisty_core::State::may_hang_under(page, over)
        {
            return Err(Refusal::of("pageOfAnother"));
        }
        // Hanging carries the parent's archived state over, and the inverse cannot carry it back.
        if session.state.docs.get(&id).is_some_and(|one| one.archived) {
            return Err(Refusal::of("awayStaysAway"));
        }
        if session
            .state
            .docs
            .values()
            .any(|one| one.page_of == Some(id))
        {
            return Err(Refusal::of("holdsPages"));
        }
    }

    let d = match page_of {
        Some(_) => tisty_core::event::Filed {
            folder: None,
            page_of: Some(page_of),
            order: None,
        },
        None => session
            .unhang(id)
            .map_err(|e| blamed(channel::WINDOW, "the log would not be read back", e))?,
    };
    let over = page_of
        .and_then(|up| session.state.docs.get(&up))
        .map(|up| up.file.clone());
    session.commit(Op::DocMove { id, d })?;
    // The page takes a key of its own on the way in, and where it is read comes from the text, so
    // a book that already names it has to be settled from what it says or the two drift apart.
    if let Some(up) = over
        && let Ok(body) = tisty_core::docs::read(&session.paths.docs(), &up)
    {
        session.retell(&up, &body, None);
    }
    Ok(())
}

#[tauri::command]
pub fn doc_drop(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<()> {
    let dropped = held(&session).drop_doc(&id);
    if dropped.is_ok() {
        super::folio::stops_what_lost_its_document(&app);
    }
    dropped
}

#[tauri::command]
pub async fn settle_paper(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    keep: String,
    marked: Option<String>,
) -> Answer<Option<String>> {
    let (carrier, here, shown) = {
        let session = held(&session);
        // Settling what two machines already wrote is not writing into it, so being archived is no
        // reason to leave the rift with no way out. Only a lock guards the text itself.
        if session.state.shut_tight(&id) {
            return Err(Refusal::of("documentLocked"));
        }
        (
            session.carrying()?,
            session.here(),
            session.asked.get(&id).cloned(),
        )
    };
    let (keep, kept) = match keep.as_str() {
        "mine" => (tisty_carrier::Keep::Mine, "mine"),
        "theirs" => (tisty_carrier::Keep::Theirs, "theirs"),
        _ => (tisty_carrier::Keep::Both, "both"),
    };
    witness::note(
        channel::SYNC,
        "a document two machines wrote was settled",
        &[("at", Fact::Id(id.clone())), ("kept", Fact::Word(kept))],
    );
    let (asking, there, at) = (carrier.clone(), here.clone(), id.clone());
    let brought = elsewhere(move || {
        if !matches!(keep, tisty_carrier::Keep::Theirs)
            && let Some((theirs, _)) = &shown
            && asking.paper_print(&at).as_ref() != Some(theirs)
        {
            return Err(Refusal::of("movedUnderfoot"));
        }
        let seen = shown.as_ref().and_then(|(_, mine)| mine.as_deref());
        asking.settle(&there, &at, keep, seen).map_err(said)
    })
    .await??;

    let answer = {
        let mut session = held(&session);
        session.mind(&id);
        session.asked.remove(&id);
        let Some(body) = brought else {
            told_as_settled(&mut session, &id);
            return Ok(None);
        };
        other_version_kept(&mut session, &id, body, marked.as_deref(), Arrived::Here)?
    };

    let at = id.clone();
    elsewhere(move || {
        carrier
            .settle(&here, &at, tisty_carrier::Keep::Mine, None)
            .map_err(said)
    })
    .await??;
    let mut session = held(&session);
    session.mind(&id);
    told_as_settled(&mut session, &id);
    Ok(answer)
}

/// Where the other version came from: one of the person's own machines, or Folio, signed by a root under a name.
#[derive(Clone, Copy)]
pub(super) enum Arrived<'a> {
    Here,
    Folio {
        root: &'a str,
        name: Option<&'a str>,
    },
}

// Asked again about the same arrival, keeping both must not leave one more copy each time.
pub(super) fn other_version_kept(
    session: &mut Session,
    id: &str,
    body: String,
    marked: Option<&str>,
    arrived: Arrived,
) -> Answer<Option<String>> {
    let paged = session
        .state
        .docs
        .values()
        .any(|one| one.file == id && one.task_of.is_some());
    if paged {
        return kept_on_the_page(session, id, &body, marked).map(|()| None);
    }
    let beside = session
        .state
        .docs
        .values()
        .find(|one| one.file == id)
        .map(|one| (one.folder, one.page_of, one.order.clone()));
    let same_as_mine = tisty_core::docs::read(&session.paths.docs(), id)
        .is_ok_and(|mine| tisty_core::docs::unchanged(&mine, &body));
    let body = match marked {
        Some(said) => tisty_core::docs::marked(&body, said),
        None => body,
    };
    let twin = match same_as_mine {
        true => Some(None),
        false => twin_of(session, beside.as_ref(), &body).map(Some),
    };
    if let Some(twin) = twin {
        return Ok(twin);
    }
    let made = tisty_core::docs::create_by(
        &session.paths.docs(),
        &session.writer(),
        &session.config.device_id,
        &body,
    )
    .map_err(|e| blamed(channel::SYNC, "the other version could not be kept", e))?;
    let file = made.id.clone();
    let (folder, page_of, order) = placed(beside, &made.id);
    // The other version of someone else's document is still theirs, as a duplicate of it is.
    let me = session.state.persons.person(&session.config.device_id);
    let theirs = session
        .state
        .docs
        .values()
        .find(|one| one.file == id)
        .filter(|kept| session.state.theirs(kept, me.as_ref()));
    let (guest, by) = match (theirs, arrived) {
        (Some(kept), _) => (true, kept.by.clone()),
        // The name is whatever its signer chose, so only the root says the version is mine.
        (None, Arrived::Folio { root, name }) if me.is_none_or(|me| me.shown() != root) => {
            (true, name.map(str::to_owned))
        }
        _ => (false, signing(&session.state)),
    };
    session
        .commit(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                step_of: None,
                wrote: None,
                guest,
                sown: false,
                made: None,
                by,
                file: file.clone(),
                folder,
                order,
                said: Some(tisty_core::event::Said::of(&body)),
                page_of,
                task_of: None,
                edited: None,
            },
        })
        .map_err(|e| blamed(channel::SYNC, "the other version was not written down", e))?;
    Ok(Some(file))
}

// A task's page is the task's alone, so the other version waits on it rather than as a loose document.
fn kept_on_the_page(
    session: &mut Session,
    id: &str,
    theirs: &str,
    marked: Option<&str>,
) -> Answer<()> {
    let root = session.paths.docs();
    let mine = tisty_core::docs::read(&root, id)
        .map_err(|e| blamed(channel::SYNC, "a task's page could not be read", e))?;
    let heading = marked
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .map_or_else(
            || "Other version".to_string(),
            |said| {
                let mut letters = said.chars();
                letters
                    .next()
                    .map(|first| first.to_uppercase().chain(letters).collect())
                    .unwrap_or_default()
            },
        );
    let both = tisty_core::task_docs::kept_beside(&mine, theirs, &heading);
    if both == mine {
        return Ok(());
    }
    tisty_core::docs::write_by(&root, &session.writer(), id, &both)
        .map_err(|e| blamed(channel::SYNC, "the other version could not be kept", e))?;
    witness::note(
        channel::SYNC,
        "the other version was kept on the task's page",
        &[("at", Fact::Id(id.to_string()))],
    );
    session.mind_body(id, &tisty_core::docs::settled(&both));
    session.corpus.forget(id);
    let hand = signing(&session.state);
    session.retell(id, &both, hand);
    Ok(())
}

// Unsigned, as settling writes nothing new, yet another machine asks about a body no history answers for.
fn told_as_settled(session: &mut Session, id: &str) {
    if let Ok(body) = tisty_core::docs::read(&session.paths.docs(), id) {
        session.retell(id, &body, None);
    }
}

fn twin_of(session: &Session, beside: Option<&crate::Placing>, body: &str) -> Option<String> {
    let (folder, page_of, _) = beside?;
    let docs = session.paths.docs();
    let weighs = tisty_core::docs::settled(body).len() as u64;
    // The size is read before any body, so a crowded folder costs one look per document.
    let alike = |file: &str| {
        tisty_core::docs::resolve(&docs, file)
            .ok()
            .and_then(|at| std::fs::metadata(at).ok())
            .is_some_and(|told| told.len() == weighs)
    };
    session
        .state
        .docs
        .values()
        .filter(|one| !one.archived && one.folder == *folder && one.page_of == *page_of)
        .map(|one| one.file.clone())
        .filter(|file| alike(file))
        .find(|file| {
            tisty_core::docs::read(&docs, file)
                .is_ok_and(|kept| tisty_core::docs::unchanged(&kept, body))
        })
}

/// The person's reading of a closed task, story or trace; a routine reads as a routine and
/// an open task is not read yet.
#[tauri::command]
pub fn read_as(session: tauri::State<'_, Mutex<Session>>, id: String, how: String) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let how = match how.as_str() {
        "story" => Reading::Story,
        "trace" => Reading::Trace,
        _ => return Err(Refusal::of("notAReading")),
    };
    reading_as(&mut held(&session), id, how)
}

const CATCHING_UP_AT_ONCE: usize = 500;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Papers {
    folders: Vec<Folded>,
    docs: Vec<Filed>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folded {
    id: String,
    name: String,
    parent: Option<String>,
    icon: Option<String>,
    color: Option<String>,
    holds: usize,
    /// The folder's own mark, so only the one that was shelved offers to come back.
    archived: bool,
    /// What the archive holds, the folders above it counted in.
    away: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    agents: Option<super::agents_homes::Shown>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Filed {
    id: String,
    file: String,
    tags: Vec<String>,
    title: String,
    told: bool,
    bytes: Option<u64>,
    wrote: Option<String>,
    folder: Option<String>,
    /// The document's own mark, so the menu offers what the document itself can answer for.
    archived: bool,
    /// What the archive holds, the folder above it counted in.
    away: bool,
    locked: bool,
    gone: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    guest: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    editing: bool,
    page_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    flagged: Option<Marked>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    ideas_flagged: Vec<IdeaMarked>,
    #[serde(skip_serializing_if = "Option::is_none")]
    compacted: Option<Compaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    folder_was: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lang: Option<String>,
    /// The anchor of the languages it is one of, and where it stands among them.
    #[serde(skip_serializing_if = "Option::is_none")]
    tongue: Option<(String, usize)>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    tongue_apart: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    diary: bool,
    #[serde(flatten)]
    mothered: super::mothers::Mothered,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Compaction {
    at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Marked {
    at: String,
    said: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    instead: Option<String>,
}

impl Marked {
    fn of(mark: &tisty_core::model::Flagged) -> Self {
        Self {
            at: mark.at.to_string(),
            said: mark.body.clone(),
            via: mark.via.clone(),
            reason: mark.reason.clone(),
            instead: mark.instead.clone(),
        }
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdeaMarked {
    heading: String,
    text: String,
    mark: Marked,
}

#[tauri::command(async)]
pub fn docs_catch_up(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<Filed>> {
    let (root, owing) = {
        let held = held(&session);
        let owing: std::collections::BTreeSet<String> = held
            .state
            .docs
            .values()
            .filter(|one| one.title.is_none())
            .map(|one| one.file.clone())
            .collect();
        (held.paths.docs(), owing)
    };

    let found: Vec<tisty_core::docs::Doc> = match owing.is_empty() {
        true => Vec::new(),
        false => tisty_core::docs::all(&root)
            .into_iter()
            .filter(|one| owing.contains(&one.id))
            .collect(),
    };

    for some in found.chunks(CATCHING_UP_AT_ONCE) {
        // Read the bodies before taking the session: five hundred files off a synced folder is a
        // second of disk, and nothing else can be asked of Tisty while the guard is held.
        let read: Vec<(&tisty_core::docs::Doc, Option<tisty_core::event::Said>)> = some
            .iter()
            .map(|one| {
                let said = tisty_core::docs::read(&root, &one.id)
                    .ok()
                    .map(|body| tisty_core::event::Said::of(&body));
                (one, said)
            })
            .collect();

        let mut held = held(&session);
        let ops: Vec<Op> = read
            .into_iter()
            .filter_map(|(one, said)| {
                let kept = held.state.docs.values().find(|kept| kept.file == one.id)?;
                let said = said
                    .unwrap_or_else(|| tisty_core::event::Said {
                        title: one.title.clone(),
                        tags: Some(kept.tags.clone()),
                        ..tisty_core::event::Said::default()
                    })
                    .by(None);
                said.news_for(kept).then_some(Op::DocSaid {
                    id: kept.id,
                    d: said,
                })
            })
            .collect();
        if !ops.is_empty() {
            held.commit_all(ops)
                .map_err(|e| blamed(channel::WINDOW, "the titles could not be written down", e))?;
        }
    }
    Ok(gathered(&held(&session)))
}

#[tauri::command(async)]
pub fn docs(session: tauri::State<'_, Mutex<Session>>) -> Answer<Papers> {
    let mut session = held(&session);
    session.reload()?;
    Ok(Papers {
        folders: hanging(&session.state, session.store.device(), None),
        docs: gathered(&session),
    })
}

fn gathered(session: &Session) -> Vec<Filed> {
    let on_disk = tisty_core::docs::names(&session.paths.docs());
    let mut kept_in_order: Vec<&tisty_core::model::Kept> = session.state.papers().collect();
    kept_in_order.sort_by(|a, b| a.order.cmp(&b.order).then(a.id.cmp(&b.id)));
    let tongues = super::tongues::standing(&session.state);
    let diaries = tisty_core::diary::books(&session.paths.docs(), &session.state);
    let apart = session.state.apart();
    let shelf = tisty_sharing::remembered(&session.state);

    kept_in_order
        .into_iter()
        .map(|kept| Filed {
            id: kept.id.to_string(),
            file: kept.file.clone(),
            title: kept.title.clone().unwrap_or_default(),
            told: kept.title.is_some(),
            bytes: kept.bytes,
            wrote: kept.wrote.map(|at| at.to_string()),
            folder: kept.folder.map(|at| at.to_string()),
            archived: kept.archived,
            away: session.state.held_away(kept),
            locked: session.state.shut(kept.id),
            gone: !on_disk.contains(&kept.file),
            // Empty means it came from elsewhere under nobody's name: the list still has to
            // say so before anybody signs it as their own.
            guest: kept.guest.then(|| kept.by.clone().unwrap_or_default()),
            editing: shelf
                .get(&kept.file)
                .is_some_and(tisty_core::event::Remembered::edited_through_a_link),
            page_of: kept.page_of.map(|up| up.to_string()),
            tags: kept.tags.iter().map(|one| one.to_string()).collect(),
            flagged: kept.flagged.as_ref().map(Marked::of),
            ideas_flagged: kept
                .ideas_flagged
                .iter()
                .map(|one| IdeaMarked {
                    heading: one.idea.heading.clone(),
                    text: one.idea.text.clone(),
                    mark: Marked::of(&one.mark),
                })
                .collect(),
            compacted: kept.compacted.as_ref().map(|done| Compaction {
                at: done.at.to_string(),
                via: done.via.clone(),
            }),
            folder_was: kept.folder_was.clone(),
            lang: kept.lang.clone(),
            tongue: tongues.get(&kept.id).cloned(),
            tongue_apart: apart.contains(&kept.id),
            diary: tisty_core::diary::within(&diaries, kept),
            mothered: super::mothers::mothered(&session.state, kept),
        })
        .collect()
}

fn hanging(
    state: &State,
    me: &tisty_core::event::DeviceId,
    parent: Option<tisty_core::model::FolderId>,
) -> Vec<Folded> {
    state
        .under(parent)
        .into_iter()
        .flat_map(|one| {
            let mut branch = vec![Folded {
                id: one.id.to_string(),
                name: one.name.clone(),
                parent: one.parent.map(|at| at.to_string()),
                icon: one.icon.clone(),
                color: one.color.clone(),
                holds: state.held_by(one.id),
                archived: one.archived,
                away: state.folder_away(one.id),
                agents: super::agents_homes::shown(state, me, one),
            }];
            branch.append(&mut hanging(state, me, Some(one.id)));
            branch
        })
        .collect()
}

pub fn one_step_back(session: &Session, id: &str) -> Option<String> {
    let back = tisty_core::history::back(session.paths.data(), id)?;
    let now = tisty_core::docs::read(&session.paths.docs(), id).ok()?;
    if tisty_core::docs::unchanged(&now, &back.body) {
        return None;
    }
    let print = tisty_core::attach::printed(now.as_bytes());
    (back.left.as_deref() == Some(print.as_str())).then_some(back.body)
}

pub(crate) fn writable(state: &State, id: &str) -> Result<(), Refusal> {
    if state.shed.contains(id) && !state.docs.values().any(|one| one.file == id) {
        return Err(Refusal::of("noSuchDoc"));
    }
    match (state.bolted(id), state.away(id)) {
        (false, _) => Ok(()),
        (true, true) => Err(Refusal::of("documentAway")),
        (true, false) => Err(Refusal::of("documentLocked")),
    }
}

#[tauri::command(async)]
pub fn doc_backable(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<bool> {
    let session = held(&session);
    Ok(!session.state.bolted(&id) && one_step_back(&session, &id).is_some())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    id: String,
    title: String,
    print: String,
}

#[tauri::command(async)]
pub fn doc_write(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    body: String,
    anyway: Option<bool>,
    since: Option<String>,
    turn: Option<super::turns::Turn>,
) -> Answer<Kept> {
    caught("doc_write", || {
        saved(&session, id, body, anyway, since, turn)
    })?
}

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
    super::turns::in_turn(
        &mut now,
        &file,
        turn,
        |session| {
            writable(&session.state, &id)?;
            written_open(session, alone, id, body, anyway, since)
        },
        |_| true,
    )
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
    super::agents_homes::read_here(session, &id)?;
    // Written anyway, the words came from what the page was opened on, not from what the disk holds now.
    let built_on = since.clone();
    let since = since.filter(|_| !anyway.unwrap_or(false));
    if since.is_none() && !anyway.unwrap_or(false) && session.moved(&id) {
        return Err(Refusal::about("documentMoved", id));
    }
    let root = session.paths.docs();
    let title = tisty_core::docs::titled(&body);
    let was = tisty_core::docs::read(&root, &id).ok();
    if let Some(was) = &was
        && tisty_core::docs::unchanged(was, &body)
    {
        let print = tisty_core::docs::print_of_text(was);
        return Ok(Kept { id, title, print });
    }
    let replaced = match anyway.unwrap_or(false) {
        true => built_on,
        false => was.as_deref().map(tisty_core::docs::print_of_text),
    };
    let print = tisty_core::docs::print_of_text(&body);
    let by = session.writer();
    let wrote = match &since {
        Some(seen) => tisty_core::docs::write_over(&alone, &by, &id, &body, seen),
        None => tisty_core::docs::write_by(&alone, &by, &id, &body).map(|()| true),
    };
    if !wrote.map_err(unwritten)? {
        return Err(Refusal::about("documentMoved", id));
    }
    session.mind_body(&id, &tisty_core::docs::settled(&body));
    session.corpus.forget(&id);
    let book = book_of(session, &id, &title);
    let renaming = renaming(alone, &book);
    let hand = signing(&session.state);
    session.retell_over(&id, &body, hand, replaced.as_deref());
    if let Some(alone) = renaming {
        named_anew(session, &alone, book, &id, &title);
    }
    Ok(Kept { id, title, print })
}

// Asked before the page's new heading is told, while the state still knows its old one.
pub(crate) fn book_of(session: &Session, page: &str, title: &str) -> Option<String> {
    tisty_core::docs::book_to_relabel(&session.state, page, title).map(|up| up.file.clone())
}

pub(crate) fn renaming(
    alone: tisty_core::docs::Alone,
    book: &Option<String>,
) -> Option<tisty_core::docs::Alone> {
    book.is_some().then_some(alone)
}

// Left unminded on purpose: an editor holding the book's old body is then told it moved.
pub(crate) fn named_anew(
    session: &mut Session,
    door: &(impl tisty_core::docs::Door + ?Sized),
    book: Option<String>,
    page: &str,
    title: &str,
) {
    let Some(up) = book else {
        return;
    };
    if let Ok(Some(now)) = tisty_core::docs::relabel_page(door, &session.writer(), &up, page, title)
    {
        session.corpus.forget(&up);
        let hand = signing(&session.state);
        session.retell(&up, &now, hand);
    }
}

pub(crate) fn unwritten(e: tisty_core::Error) -> Refusal {
    match e {
        tisty_core::Error::DocumentTooBig { limit, .. } => {
            Refusal::about("documentTooLong", weighed(limit))
        }
        tisty_core::Error::AlreadyRunning => Refusal::of("documentBeingWritten"),
        e if e.held_open() => Refusal::of("documentHeldOpen"),
        _ => blamed(channel::WINDOW, "a document could not be written", e),
    }
}

/// What reading a body catches up with: the title and the tags both come out of it, and neither
/// is worth a line in the log unless it changed. Size alone is not news — it moves with every
/// keystroke — but where there is news anyway, the note carries the size it was read at.
fn noted(session: &mut Session, file: &str, body: &str) {
    let Some(kept) = session.state.docs.values().find(|one| one.file == file) else {
        return;
    };
    let told = tisty_core::event::Said {
        bytes: kept.bytes,
        by: None,
        ..tisty_core::event::Said::of(body)
    };
    if !told.news_for(kept) {
        return;
    }
    let id = kept.id;
    let said = tisty_core::event::Said {
        bytes: Some(tisty_core::docs::settled(body).len() as u64),
        // Reading a document is not writing into it, whoever happens to be signing.
        by: None,
        ..told
    };
    if let Err(e) = session.commit(Op::DocSaid { id, d: said }) {
        witness::warn(
            channel::STORE,
            "what a document says of itself could not be written down",
            &[
                ("at", Fact::Id(id.to_string())),
                ("why", Fact::Why(e.to_string())),
            ],
        );
    }
}

/// Read as a file, ordered from the log: a body that arrived from elsewhere may say otherwise.
#[tauri::command(async)]
pub fn doc_order(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    body: String,
) -> Answer<bool> {
    Ok(held(&session).retell(&id, &body, None))
}

#[cfg(test)]
#[path = "papers_test.rs"]
mod tests;

#[cfg(test)]
#[path = "papers_freeze_test.rs"]
mod freeze;

type Seen = (Option<String>, Vec<tisty_core::model::Tag>);

fn seen(kept: &tisty_core::model::Kept) -> Seen {
    (kept.title.clone(), kept.tags.clone())
}

/// Front matter tags only count since 1.31, so what an older build filed learns them once, off the window's way.
pub fn tags_once(app: tauri::AppHandle) {
    use tauri::{Emitter, Manager};
    std::thread::spawn(move || {
        let session = app.state::<Mutex<Session>>();
        let (root, owing) = {
            let held = held(&session);
            if held.config.tags_read == Some(true) {
                return;
            }
            let owing: Vec<(tisty_core::model::DocId, String, Seen)> = held
                .state
                .docs
                .values()
                .map(|one| (one.id, one.file.clone(), seen(one)))
                .collect();
            (held.paths.docs(), owing)
        };
        for some in owing.chunks(CATCHING_UP_AT_ONCE) {
            if !tags_read_in(&session, &root, some) {
                return;
            }
        }
        let _ = held(&session).keep(|config| config.tags_read = Some(true));
        let _ = app.emit("stirred", ());
    });
}

// A file the folder has not brought down is left for when it is opened, never pulled down here.
fn tags_read_in(
    session: &tauri::State<'_, Mutex<Session>>,
    root: &std::path::Path,
    some: &[(tisty_core::model::DocId, String, Seen)],
) -> bool {
    let read: Vec<_> = some
        .iter()
        .filter_map(|(id, file, was)| {
            let at = tisty_core::docs::resolve(root, file).ok()?;
            if tisty_core::holes::a_hole(&at) {
                return None;
            }
            let body = tisty_core::docs::read(root, file).ok()?;
            Some((*id, was, tisty_core::event::Said::of(&body).by(None)))
        })
        .collect();
    let mut held = held(session);
    if held.paths.docs() != root {
        return false;
    }
    // A document saved while this read it already holds what it says now.
    let ops: Vec<Op> = read
        .into_iter()
        .filter(|(id, was, said)| {
            held.state
                .docs
                .get(id)
                .is_some_and(|kept| seen(kept) == **was && said.news_for(kept))
        })
        .map(|(id, _, said)| Op::DocSaid { id, d: said })
        .collect();
    if ops.is_empty() {
        return true;
    }
    if let Err(e) = held.commit_all(ops) {
        witness::warn(
            channel::WINDOW,
            "the tags of older documents could not be written down",
            &[("why", Fact::Why(e.to_string()))],
        );
        return false;
    }
    true
}
