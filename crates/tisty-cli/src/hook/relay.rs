use std::path::{Path, PathBuf};

use jiff::{SignedDuration, Timestamp};
use tisty_core::Paths;
use tisty_core::api::mcp::local_git::origin;
use tisty_core::api::tasks::relay::record::{self, Consent, Git, Local, Pace, Row, Upstream};

use super::places;
use super::tree::{self, Tree};

const GIT_EVERY_SECONDS: i64 = 60;
const STALLED_MINUTES: i64 = 10;

pub enum Moment<'a> {
    Start(Option<&'a Tree>),
    Edit,
    Wrote(String),
    Shell(bool),
    Stop,
}

pub struct Seat<'a> {
    pub consent: &'a Consent,
    pub device: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relayed {
    pub by: String,
    pub row: Row,
    pub more: usize,
    pub here_has: Option<bool>,
    pub here_branch: Option<String>,
    pub here_commit: Option<String>,
}

pub fn root(at: &str) -> Option<PathBuf> {
    let at = at.trim();
    if at.is_empty() {
        return None;
    }
    let at = Path::new(at);
    let from = match at.is_file() {
        true => at.parent()?,
        false => at,
    };
    places::root_of(from)
}

pub fn noted(paths: &Paths, seat: &Seat, session: &str, client: &str, root: &Path, moment: Moment) {
    let now = Timestamp::now();
    let cache = paths.cache();
    if record::wiped_elsewhere(paths, seat.device, seat.consent.since, now).is_some() {
        record::forget_locals(cache);
        record::lay_down(paths, seat.device, None, now);
        return;
    }
    let session = super::marks::Session::file_name(session);
    let folder = root.to_string_lossy().to_string();
    let mut local =
        record::held(cache, &session, &folder).unwrap_or_else(|| Local::fresh(&folder, now));
    local.last = now;
    local.client = Some(client.to_string());
    if local.origin.is_none() {
        local.origin = origin::of(root);
    }
    match moment {
        Moment::Start(Some(tree)) => took(&mut local, tree, now),
        Moment::Start(None) => {
            local.stalled_until = Some(now + SignedDuration::from_mins(STALLED_MINUTES));
        }
        Moment::Edit if due(&local, now) => looked(&mut local, root, now),
        Moment::Wrote(task) => local.task = Some(task),
        Moment::Shell(true) | Moment::Stop => {
            if matches!(moment, Moment::Stop) {
                local.ended = Some(now);
            }
            looked(&mut local, root, now);
        }
        Moment::Edit | Moment::Shell(false) => {}
    }
    if record::keep(cache, &session, &local) {
        record::rebuild(paths, seat.device, seat.consent, now, Pace::Hooks);
    }
}

pub fn last_folder(paths: &Paths, session: &str) -> Option<PathBuf> {
    let session = super::marks::Session::file_name(session);
    record::latest(paths.cache(), &session).map(|one| PathBuf::from(one.folder))
}

pub fn elsewhere(paths: &Paths, seat: &Seat, root: &Path, live: Option<&Tree>) -> Option<Relayed> {
    let now = Timestamp::now();
    let store = tisty_core::store::peek_identity(paths.store())?;
    let origin = origin::of(root)?;
    let key = record::key(&store, &origin)?;
    let others = record::others(paths, seat.device, now);
    let wiped = others.iter().filter_map(|(_, one)| one.wiped_all).max();
    if wiped.is_some_and(|at| at > seat.consent.since) {
        return None;
    }
    let mut rows: Vec<(String, Row)> = others
        .into_iter()
        .filter(|(_, one)| !one.is_tombstone() && wiped.is_none_or(|at| one.written > at))
        .flat_map(|(by, one)| one.rows.into_iter().map(move |row| (by.clone(), row)))
        .filter(|(_, row)| row.repo == key)
        .collect();
    if rows.is_empty() {
        return None;
    }
    rows.sort_by_key(|one| std::cmp::Reverse(one.1.last));
    let branch = live.and_then(|tree| tree.branch.clone());
    let chosen = rows
        .iter()
        .position(|(_, row)| branch.is_some() && row.branch == branch)
        .unwrap_or(0);
    let more = rows.len() - 1;
    let (by, row) = rows.swap_remove(chosen);
    let here_commit = live.and_then(|tree| tree.commit.clone());
    let here_has = live.and_then(|tree| match (&row.commit, &tree.commit) {
        (Some(theirs), Some(ours)) if theirs == ours => Some(true),
        (Some(theirs), _) => tree::has_commit(&root.to_string_lossy(), theirs),
        (None, _) => None,
    });
    Some(Relayed {
        by,
        row,
        more,
        here_has,
        here_branch: branch,
        here_commit,
    })
}

fn due(local: &Local, now: Timestamp) -> bool {
    local
        .checked
        .is_none_or(|at| now.duration_since(at) >= SignedDuration::from_secs(GIT_EVERY_SECONDS))
}

fn looked(local: &mut Local, root: &Path, now: Timestamp) {
    if local.stalled_until.is_some_and(|until| until > now) {
        return;
    }
    match tree::here(&root.to_string_lossy()) {
        Some(tree) => took(local, &tree, now),
        None => local.stalled_until = Some(now + SignedDuration::from_mins(STALLED_MINUTES)),
    }
}

fn took(local: &mut Local, tree: &Tree, now: Timestamp) {
    let upstream = match (&tree.upstream, tree.tracked) {
        (None, _) => Upstream::None,
        (Some(_), false) => Upstream::Gone,
        (Some(_), true) => Upstream::Set,
    };
    local.git = Some(Git {
        branch: tree.branch.clone(),
        commit: tree.commit.clone(),
        uncommitted: u32::try_from(tree.uncommitted).unwrap_or(u32::MAX),
        ahead: u32::try_from(tree.ahead).unwrap_or(u32::MAX),
        behind: u32::try_from(tree.behind).unwrap_or(u32::MAX),
        upstream,
    });
    local.checked = Some(now);
    local.stalled_until = None;
}
