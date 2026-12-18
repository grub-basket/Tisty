use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tisty_core::api::syncing::agents::{self, GLOBAL, Kind, Ledger};

use super::agents_sync::{gated, here, homes, joined_here, refused, round_now};
use crate::wiring::agents::{self as places, Homes};
use crate::wiring::skill_readers;
use crate::{Answer, Refusal, Session, held};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderSaid {
    pub id: String,
    pub named: String,
    pub folder: String,
    pub said: &'static str,
    pub clashes: Vec<String>,
}

pub(crate) fn readers_said(session: &Session, homes: &Homes, here: &str) -> Vec<ReaderSaid> {
    let ledger = Ledger::open(session.paths.data(), here);
    if !ledger.consented() {
        return Vec::new();
    }
    let gate = gated(session, &ledger);
    let given = gate.admitted().iter().any(|one| {
        !agents::builtin(one.file()) && one.card().level == GLOBAL && one.card().kind == Kind::Skill
    });
    if !given {
        return Vec::new();
    }
    skill_readers::detected_dedicated(homes)
        .into_iter()
        .map(|(id, _, skills)| ReaderSaid {
            id: id.to_string(),
            named: skill_readers::reader_name(id).unwrap_or(id).to_string(),
            folder: skills.to_string_lossy().into_owned(),
            said: match ledger.reader_said(id) {
                None => "unasked",
                Some(true) => "yes",
                Some(false) => "notNow",
            },
            clashes: places::theirs_in(homes, &gate, &ledger, id),
        })
        .collect()
}

#[tauri::command(async)]
pub fn agents_skill_readers(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<ReaderSaid>> {
    let homes = homes()?;
    let session = held(&session);
    Ok(readers_said(&session, &homes, &here()))
}

pub(crate) fn reader_let(
    session: &Session,
    homes: &Homes,
    here: &str,
    id: &str,
    yes: bool,
) -> Answer<Vec<ReaderSaid>> {
    let id = skill_readers::dedicated_id(id)
        .ok_or_else(|| Refusal::about("cannotWrite", id.to_string()))?;
    let mut ledger = Ledger::open(session.paths.data(), here);
    ledger.let_read(id, yes);
    ledger.keep(session.paths.data()).map_err(refused)?;
    if yes {
        round_now(session, homes, &mut ledger);
    }
    Ok(readers_said(session, homes, here))
}

#[tauri::command(async)]
pub fn agents_skill_reader_let(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    yes: bool,
) -> Answer<Vec<ReaderSaid>> {
    let homes = homes()?;
    let mut session = held(&session);
    joined_here(&mut session)?;
    reader_let(&session, &homes, &here(), &id, yes)
}

fn files_in(folder: &Path) -> Option<Vec<PathBuf>> {
    let mut out = Vec::new();
    for one in std::fs::read_dir(folder).ok()?.flatten() {
        let kind = one.file_type().ok()?;
        if kind.is_symlink() {
            return None;
        }
        match kind.is_dir() {
            true => out.extend(files_in(&one.path())?),
            false => out.push(one.path()),
        }
    }
    Some(out)
}

pub(crate) fn theirs_chosen(
    session: &Session,
    homes: &Homes,
    here: &str,
    at: &Path,
    keep: bool,
) -> Answer<()> {
    let data = session.paths.data();
    let mut ledger = Ledger::open(data, here);
    let gate = gated(session, &ledger);
    let unheld = || Refusal::about("cannotWrite", at.to_string_lossy().into_owned());
    let (folder, assistant, root) = places::targets(homes, &gate, &ledger)
        .into_iter()
        .filter(|one| agents::same_file(&one.target.at, at))
        .find_map(|one| {
            let card = one.target.pieces.first()?.card().clone();
            let (folder, _) =
                places::theirs_of(&ledger, &card, &one.target.at, &one.target.assistant)?;
            Some((folder, one.target.assistant, one.target.root))
        })
        .ok_or_else(unheld)?;
    ledger.keep_theirs(&folder, keep);
    if keep {
        return ledger.keep(data).map_err(refused);
    }
    if !ledger.syncs(&assistant) {
        return Err(refused(agents::Refused::Off));
    }
    let gate = gated(session, &ledger);
    let ours: Vec<agents::Target> = places::targets(homes, &gate, &ledger)
        .into_iter()
        .map(|one| one.target)
        .filter(|target| target.at.starts_with(&folder))
        .collect();
    if ours.is_empty() || ours.iter().any(agents::Target::held) {
        return Err(refused(agents::Refused::Held));
    }
    let extra: Vec<PathBuf> = files_in(&folder)
        .ok_or_else(|| refused(agents::Refused::Linked))?
        .into_iter()
        .filter(|file| !ours.iter().any(|one| agents::same_file(&one.at, file)))
        .collect();
    for target in &ours {
        agents::overwrite(data, &mut ledger, target).map_err(refused)?;
    }
    for file in extra {
        let target = gate.target(&ledger, root.clone(), file, &assistant);
        agents::removed(data, &mut ledger, &target).map_err(refused)?;
    }
    round_now(session, homes, &mut ledger);
    Ok(())
}

#[tauri::command(async)]
pub fn agents_skill_theirs(
    session: tauri::State<'_, Mutex<Session>>,
    at: String,
    keep: bool,
) -> Answer<()> {
    let homes = homes()?;
    let mut session = held(&session);
    joined_here(&mut session)?;
    theirs_chosen(&session, &homes, &here(), Path::new(&at), keep)
}
