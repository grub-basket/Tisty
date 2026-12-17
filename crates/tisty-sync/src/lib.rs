mod attachments;
mod awaited;
mod bringing;
mod guarding;
mod held;
mod ledgered;
mod papers;
mod place;
mod quiet;
mod segments;
mod shape;
pub use tisty_core::turned;
mod verified;

pub use attachments::{Attachments, Beside, Given, Giving, Taken, Taking};
use bringing::{bring, seats};
use held::{copy_held, let_go_of};
pub use held::{left_behind, let_go_telling};
pub use papers::{carry_papers, carry_papers_holding, unclaimed};
use papers::{carry_papers_leaning_on, settled_body, unclaimed_leaning_on};
use place::{carried_here, keep_adopting, names_in, note_carried, still_adopting};
pub use place::{forget_carried_to, let_in, others_in};
use segments::{
    Alike, Grew, Toward, hand_on_leaving, one_grew_from_the_other, ours_went_missing, sweep,
};
pub use shape::{
    NAMED, NEEDS, OURS as SHAPE, SEALS, Sealing, TURNS, Turn, claim_in, claimed, claimed_by,
    closed, dropped, later, needs_later, phase, raise_place, raised, raised_told, refuses,
    seal_word, sealed_against, sealed_in, sealing_in, sealing_of, spoiled, stirred, stirred_in,
    switched, unseen as forget_shape,
};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use tisty_core::config::Holds;
use tisty_core::witness::{self, Fact, channel};

pub use tisty_core::store::MARKER;

pub const STORE: &str = "store";
pub const HELD: &str = "attachments";
const PAPERS: &str = "docs";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    NotThere(String),
    OtherStore {
        theirs: String,
    },
    Unreadable(String),
    Refused(String),
    Broke(String),
    WouldReset {
        theirs: String,
    },
    NotAllowed(String),
    SameName(String),
    Emptied(String),
    Newer(String),
    Shape(String),
    /// The place asks for this release or a later one, so this build neither reads nor writes there.
    Needs(String),
    Unshaped(String),
    CloudFull {
        provider: String,
    },
    /// The store up there was deleted whole, outside Tisty; sending it all again writes it back.
    CloudEmptied {
        provider: String,
    },
    CloudLost {
        provider: String,
    },
    CloudElsewhere {
        provider: String,
        found: String,
    },
    /// Today's budget for the cloud is spent, so what was asked by hand waits for the next day.
    CloudSpent {
        provider: String,
    },
    /// One file the provider would not take as sent holds back what comes after it.
    StuckOn {
        name: String,
        why: String,
    },
    /// The cloud could not be asked first (another round, no connection, a limit): try again later.
    NotNow(String),
    /// The document here changed or is being written since the person was asked about it.
    Moved(String),
    Sealed(String),
    Sealing(String),
    Unsealed(String),
    OtherPhrase(String),
    MarkDamaged(String),
    /// The place's history is another person's, and a store is only ever one person's.
    OtherPerson(String),
}

impl Trouble {
    pub fn code(&self) -> &'static str {
        match self {
            Trouble::NotThere(_) => "not-there",
            Trouble::OtherStore { .. } => "other-store",
            Trouble::Unreadable(_) => "unreadable",
            Trouble::Refused(_) => "refused",
            Trouble::Broke(_) => "broke",
            Trouble::WouldReset { .. } => "would-reset",
            Trouble::NotAllowed(_) => "not-allowed",
            Trouble::SameName(_) => "same-name",
            Trouble::Emptied(_) => "emptied",
            Trouble::Newer(_) => "newer",
            Trouble::Shape(_) => "shape",
            Trouble::Needs(_) => "needs",
            Trouble::Unshaped(_) => "unshaped",
            Trouble::CloudFull { .. } => "cloud-full",
            Trouble::CloudEmptied { .. } => "cloud-emptied",
            Trouble::CloudLost { .. } => "cloud-lost",
            Trouble::CloudElsewhere { .. } => "cloud-elsewhere",
            Trouble::CloudSpent { .. } => "cloud-spent",
            Trouble::StuckOn { .. } => "stuck-on",
            Trouble::NotNow(_) => "not-now",
            Trouble::Moved(_) => "moved",
            Trouble::Sealed(_) => "sealed",
            Trouble::Sealing(_) => "sealing",
            Trouble::Unsealed(_) => "unsealed",
            Trouble::OtherPhrase(_) => "other-phrase",
            Trouble::MarkDamaged(_) => "mark-damaged",
            Trouble::OtherPerson(_) => "other-person",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Both,
    Push,
    Pull,
    Again,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Undecided {
    pub id: String,
    pub theirs: String,
    pub mine: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Moved {
    pub sent: usize,
    pub brought: usize,
    pub freed: u64,
    pub undecided: Vec<Undecided>,
    pub unreadable: Vec<String>,
    /// Machines whose history carries a signature that does not answer to the key they published.
    pub disowned: Vec<String>,
    pub unconfirmed: Vec<String>,
    pub astray: Vec<String>,
    pub unprojected: bool,
    pub joined: Vec<String>,
    pub unanswered: Vec<String>,
    pub arrived: Vec<String>,
    pub let_go: Vec<String>,
    pub took_in: Vec<(String, String, u64)>,
    pub coming: Vec<String>,
    /// Taken in while adopting before it said its key, so adopting waits on it without saying so.
    pub unsaid: Vec<String>,
    /// Not undecided: confirming or removing the machine that answers for them settles them.
    pub waiting: Vec<String>,
    pub deferred: Option<Deferred>,
    pub refused: Option<Trouble>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Limit,
    Budget,
    Paused,
    Busy,
    Offline,
    Changed,
    /// The provider answered with a fault of its own and named no wait.
    Troubled,
    /// Attachments that could not go up, each kept here: unreadable, changed, refused or too big.
    Unsent,
}

impl Reason {
    pub fn code(self) -> &'static str {
        match self {
            Reason::Limit => "limit",
            Reason::Budget => "budget",
            Reason::Paused => "paused",
            Reason::Busy => "busy",
            Reason::Offline => "offline",
            Reason::Changed => "changed",
            Reason::Troubled => "troubled",
            Reason::Unsent => "unsent",
        }
    }
}

/// What stood between this machine and the provider, read off the failed request alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Blocked,
    /// Something on the way opens secure connections and signs them itself.
    Filtered,
    Slow,
}

impl Cause {
    pub fn code(self) -> &'static str {
        match self {
            Cause::Blocked => "blocked",
            Cause::Filtered => "filtered",
            Cause::Slow => "slow",
        }
    }
}

/// How many of what is left a round names; the rest is only counted.
pub const NAMED_AT_MOST: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deferred {
    pub reason: Reason,
    pub left: usize,
    pub retry_after: Option<std::time::Duration>,
    pub names: Vec<String>,
    pub cause: Option<Cause>,
}

impl Moved {
    pub fn to_answer(&self) -> Vec<String> {
        let mut all = self.joined.clone();
        all.extend(self.unanswered.iter().cloned());
        all.sort();
        all.dedup();
        all
    }

    pub fn undecided_ids(&self) -> Vec<String> {
        self.undecided.iter().map(|one| one.id.clone()).collect()
    }
}

const BROUGHT_WITHIN: std::time::Duration = std::time::Duration::from_secs(15);

pub fn been_here(aside: &Path, dest: &Path, device: &str) -> bool {
    carried_here(Some(aside), dest, Some(device), false)
}

pub fn carry(
    data: &Path,
    device: &str,
    dest: &Path,
    way: Way,
    alive: &[String],
) -> Result<Moved, Trouble> {
    carry_holding(data, None, device, dest, way, alive, Holds::Everywhere)
}

pub fn carry_leaning_on(
    data: &Path,
    aside: Option<&Path>,
    device: &str,
    dest: &Path,
    way: Way,
    alive: &[String],
) -> Result<Moved, Trouble> {
    carry_holding(data, aside, device, dest, way, alive, Holds::Everywhere)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reached {
    Log,
    Papers,
    Along {
        stage: Stage,
        done: usize,
        whole: usize,
    },
    Kept {
        at: String,
        sha256: String,
        bytes: u64,
    },
    /// What goes up to a cloud, told by each part of a round that sends: history, documents and attachments.
    Sending {
        part: u64,
        done: usize,
        whole: usize,
        sent: u64,
        weighs: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Log,
    Papers,
    Attachments,
}

pub fn carry_holding(
    data: &Path,
    aside: Option<&Path>,
    device: &str,
    dest: &Path,
    way: Way,
    alive: &[String],
    holds: Holds,
) -> Result<Moved, Trouble> {
    carry_telling(data, aside, device, dest, way, alive, holds, &mut |_| {})
}

#[allow(clippy::too_many_arguments)]
pub fn carry_telling(
    data: &Path,
    aside: Option<&Path>,
    device: &str,
    dest: &Path,
    way: Way,
    alive: &[String],
    holds: Holds,
    saying: &mut dyn FnMut(Reached),
) -> Result<Moved, Trouble> {
    carry_through(
        data,
        aside,
        device,
        dest,
        way,
        alive,
        holds,
        saying,
        &mut Beside { dest },
    )
}

#[allow(clippy::too_many_arguments)]
pub fn carry_through(
    data: &Path,
    aside: Option<&Path>,
    device: &str,
    dest: &Path,
    way: Way,
    alive: &[String],
    holds: Holds,
    saying: &mut dyn FnMut(Reached),
    attachments: &mut dyn Attachments,
) -> Result<Moved, Trouble> {
    let place_layered = guarding::before_carrying(data, dest, device)?;
    shape::before_reading(data, dest)?;
    let taking = matches!(way, Way::Both | Way::Pull | Way::Again);
    let giving = matches!(way, Way::Both | Way::Push | Way::Again);
    if giving && shape::raise_first(data, dest) && shape::shared_with_others(dest, device) {
        shape::mark_raised(data);
    }
    let store = data.join(STORE);
    let again = matches!(way, Way::Again);
    let holds_ours = holds_our_store(&store, dest);
    let been_here = carried_here(aside, dest, Some(device), holds_ours);
    let ours = settled(&store, dest, been_here && !again)?;

    let mut moved = Moved::default();
    let mut alike = Alike::default();
    let mut said = None;
    if taking {
        if place_layered {
            guarding::before_taking(data)?;
        }
        let mut adopting = still_adopting(data, aside, dest, holds_ours);
        if !been_here
            && tisty_core::vouched::all_confirmed(data)
                .iter()
                .all(|(who, one)| {
                    who.0.eq_ignore_ascii_case(device)
                        || one
                            .own
                            .as_ref()
                            .is_some_and(|own| own.0.eq_ignore_ascii_case(device))
                })
        {
            adopting.extend(names_in(dest));
        }
        keep_adopting(data, aside, dest, holds_ours, &adopting);
        moved.brought = bring(
            data, &store, device, dest, &adopting, &mut moved, &mut alike, saying,
        )?;
        adopting.retain(|one| moved.coming.contains(one) || moved.unsaid.contains(one));
        keep_adopting(data, aside, dest, holds_ours, &adopting);
        said = as_told(&store, aside);
        if moved.brought > 0 {
            saying(Reached::Log);
        }
    }
    let mut pushed = None;
    let mut behind = std::collections::BTreeSet::new();
    if giving {
        if said.is_none() {
            pushed = as_told(&store, aside);
        }
        let Some(given) = said.as_ref().or(pushed.as_ref()) else {
            return Err(Trouble::Unreadable(store.display().to_string()));
        };
        guarding::allowed_to_write(&store, device)?;
        shape::raised_to(dest, shape::floor(given))?;
        let marker = dest.join(STORE).join(MARKER);
        if std::fs::read_to_string(&marker).ok().as_deref() != Some(ours.as_str()) {
            write(&marker, ours.as_bytes())?;
        }
        let there = dest.join(STORE).join(device);
        plainly(&there)?;
        let mine = store.join(device);
        if ours_went_missing(&mine, &there, alike.of(device, &there, &mine)) {
            witness::warn(
                channel::SYNC,
                "the folder holds more of this machine's history than this machine does, so it was not written over",
                &[("at", Fact::Id(device.to_string()))],
            );
        } else {
            moved.sent =
                alike.carried(device, &there, &store.join(device), Toward::Folder, again)?;
        }
        let (handed, left) = hand_on_leaving(&store, device, dest, again, &mut alike)?;
        moved.sent += handed;
        behind = left;
    }
    let alive: Vec<String> = match &said {
        Some(one) => one.docs.values().map(|paper| paper.file.clone()).collect(),
        None => alive.to_vec(),
    };
    let told = said.or(pushed).or_else(|| as_told(&store, aside));
    let Some(told) = told else {
        witness::warn(
            channel::SYNC,
            "this store would not project, so neither document nor attachment was carried",
            &[],
        );
        moved.astray = alive;
        moved.unprojected = true;
        return Ok(moved);
    };
    let shut: Vec<String> = told
        .docs
        .values()
        .filter(|paper| told.shut(paper.id))
        .map(|paper| paper.file.clone())
        .collect();
    let empty: Vec<String> = told
        .docs
        .values()
        .filter(|paper| paper.bytes == Some(0))
        .map(|paper| paper.file.clone())
        .collect();
    let held_back: std::cell::OnceCell<
        std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    > = Default::default();
    let printed: std::collections::BTreeMap<String, papers::Answers> = told
        .docs
        .values()
        .map(|paper| {
            let others = paper
                .told
                .iter()
                .filter(|(who, _)| !who.eq_ignore_ascii_case(device))
                .map(|(_, print)| print.clone())
                .collect();
            let own = paper
                .told
                .iter()
                .find(|(who, _)| who.eq_ignore_ascii_case(device))
                .map(|(_, print)| print.clone());
            (
                paper.file.clone(),
                papers::Answers {
                    behind: paper.print.as_ref().is_some_and(|newest| {
                        let mut tellers = paper.told.iter().filter(|(_, print)| *print == newest);
                        tellers.clone().next().is_some()
                            && tellers.all(|(who, _)| behind.contains(who))
                    }),
                    newest: paper.print.clone(),
                    own,
                    others,
                    wrote: paper.wrote.map(|at| (at, paper.wrote_via.clone())),
                },
            )
        })
        .collect();
    let buried = buried_now(&told, data);
    let adrift = taking && matches!(unclaimed_leaning_on(dest, &told), Holding::Strays(_));
    if giving {
        let given = attachments.give(Giving {
            data,
            buried: &buried,
            avowed: &told.kept,
            again,
            holds,
            saying: &mut *saying,
        })?;
        moved.sent += given.sent;
        (moved.freed, moved.let_go) = (given.freed, given.let_go);
        moved.deferred = given.unsent;
    }
    // Signed history taken in this round means the machines are still landing theirs, so a body waiting on it waits on.
    let flowing = moved.brought > 0;
    if !alive.is_empty() {
        let papers = carry_papers_leaning_on(
            data,
            dest,
            &alive,
            &shut,
            Some(&empty),
            Some(&printed),
            &|file, print| {
                held_back
                    .get_or_init(|| {
                        papers::held_back_prints(&store, dest, &moved.unconfirmed, &told)
                    })
                    .get(file)
                    .is_some_and(|prints| prints.contains(print))
            },
            &|reference| attachments.reaches(reference),
            again,
            been_here,
            taking,
            flowing,
            saying,
        )?;
        moved.sent += papers.sent;
        moved.brought += papers.brought;
        moved.undecided = papers.undecided;
        moved.waiting = papers.waiting;
        moved.astray = papers.astray;
        moved.joined = papers.joined;
        moved.unanswered = papers.unanswered;
        moved.arrived = papers.arrived;
        moved.coming.extend(papers.coming);
        if papers.brought > 0 {
            saying(Reached::Papers);
        }
    }
    if taking && attachments.takes() {
        let reachable = adrift.then(|| named_now(&told, data)).flatten();
        let buried_again;
        let buried = match moved.arrived.is_empty() {
            true => &buried,
            false => {
                buried_again = buried_now(&told, data);
                &buried_again
            }
        };
        let taken = attachments.take(Taking {
            data,
            buried,
            avowed: &told.kept,
            reachable: reachable.as_ref(),
            holds,
            saying,
        })?;
        moved.brought += taken.brought;
        moved.took_in.extend(taken.took_in);
    }
    // Last of all, so finding it is finding a round that got to the end.
    if giving
        && shape::stamp(data, dest, shape::floor(&told))
        && shape::shared_with_others(dest, device)
    {
        shape::mark_raised(data);
    }
    note_carried(aside, dest, device);
    Ok(moved)
}

pub fn buried_now(told: &tisty_core::State, data: &Path) -> std::collections::BTreeSet<String> {
    if told.retired.is_empty() {
        return Default::default();
    }
    // A document that could not be read may name any of them, so none is buried this round.
    let Some(named) = named_now(told, data) else {
        return Default::default();
    };
    told.retired.difference(&named).cloned().collect()
}

fn named_now(told: &tisty_core::State, data: &Path) -> Option<std::collections::BTreeSet<String>> {
    let mut named: std::collections::BTreeSet<String> = told
        .tasks
        .values()
        .flat_map(|task| task.references())
        .map(|one| one.target)
        .collect();
    named.extend(tisty_core::docs::referenced(&data.join(PAPERS)).ok()?);
    Some(named)
}

fn as_told(store: &Path, aside: Option<&Path>) -> Option<tisty_core::State> {
    if let Some(at) = aside
        && let Ok(state) = tisty_core::cache::project(store, at)
    {
        return Some(state);
    }
    tisty_core::store::read_all(store)
        .ok()
        .map(|events| tisty_core::State::replay(&events))
}

fn settled(store: &Path, dest: &Path, carried_here: bool) -> Result<String, Trouble> {
    let ours = tisty_core::store::peek_identity(store);
    let theirs = theirs(dest);
    // Written when the store is made, so having a name of its own says nothing about
    // having a history: what makes a machine new is that it has never written anything.
    let we_are_new = !tisty_core::store::inhabited(store);
    let they_are_new = theirs.is_none() && !tisty_core::store::inhabited(dest.join(STORE));

    if let Some(theirs) = &theirs
        && we_are_new
    {
        write(&store.join(MARKER), theirs.as_bytes())?;
        return Ok(theirs.clone());
    }
    if let (Some(ours), Some(theirs)) = (&ours, &theirs) {
        claims(theirs, ours)?;
        return Ok(ours.clone());
    }
    match (&ours, &theirs) {
        (Some(ours), None) if they_are_new => {
            if carried_here {
                return Err(Trouble::Emptied(dest.display().to_string()));
            }
            return Ok(ours.clone());
        }
        (None, None) if they_are_new => {
            return tisty_core::store::identity(store)
                .map_err(|e| Trouble::Unreadable(e.to_string()));
        }
        _ => {}
    }

    Err(Trouble::WouldReset {
        theirs: theirs.unwrap_or_else(|| dest.display().to_string()),
    })
}

pub fn claims(theirs: &str, ours: &str) -> Result<(), Trouble> {
    let theirs = theirs.trim();
    if theirs.is_empty() || theirs == ours.trim() {
        Ok(())
    } else {
        Err(Trouble::OtherStore {
            theirs: theirs.to_string(),
        })
    }
}

pub fn theirs(dest: &Path) -> Option<String> {
    tisty_core::store::peek_identity(dest.join(STORE))
}

pub(crate) fn holds_our_store(store: &Path, dest: &Path) -> bool {
    tisty_core::store::peek_identity(store)
        .is_some_and(|ours| theirs(dest).as_deref() == Some(ours.trim()))
}

pub fn paper_waiting(dest: &Path, id: &str) -> bool {
    tisty_core::docs::resolve(&dest.join(PAPERS), id).is_ok_and(|at| at.is_file())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holding {
    Whole,
    Strays(usize),
    Unreadable,
}

pub fn signed_at(dest: &Path) -> Option<String> {
    signed_here(dest).alias
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Signed {
    pub alias: Option<String>,
    pub coming: bool,
}

pub fn signed_here(dest: &Path) -> Signed {
    let mut events = Vec::new();
    let mut away = Vec::new();
    let Ok(devices) = std::fs::read_dir(dest.join(STORE)) else {
        return Signed::default();
    };
    for device in devices.filter_map(|one| one.ok()) {
        let at = device.path();
        if !at.is_dir() {
            continue;
        }
        let pending =
            tisty_core::holes::brought_down(tisty_core::holes::still_away(&at), BROUGHT_WITHIN);
        if !pending.is_empty() {
            away.extend(pending);
            continue;
        }
        let Ok(segments) = tisty_core::store::segments_in(&at) else {
            continue;
        };
        for segment in segments {
            if let Ok(read) = tisty_core::store::read_tail(&segment, 0) {
                events.extend(read);
            }
        }
    }
    events.sort_by(|one, other| one.sort_key().cmp(&other.sort_key()));
    let alias = tisty_core::State::replay(&events).signed.alias;
    let coming = alias.is_none() && !away.is_empty();
    tisty_core::holes::ask_for(away);
    Signed { alias, coming }
}

/// Metadata only, so a window can ask often: nothing here reads a byte of what the folder holds.
pub fn stirring(dest: &Path) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut seen: Vec<(std::path::PathBuf, u64, u64, bool)> = Vec::new();
    let when = |at: &Path| {
        std::fs::metadata(at)
            .and_then(|one| Ok((one.len(), one.modified()?)))
            .ok()
            .map(|(len, when)| {
                (
                    len,
                    when.duration_since(std::time::UNIX_EPOCH)
                        .map(|since| since.as_secs())
                        .unwrap_or(0),
                )
            })
    };

    if let Ok(entries) = std::fs::read_dir(dest.join(STORE)) {
        for entry in entries.filter_map(|one| one.ok()) {
            let Ok(segments) = tisty_core::store::segments_in(&entry.path()) else {
                continue;
            };
            for at in segments {
                if let Some((len, stamped)) = when(&at) {
                    let away = tisty_core::holes::a_hole(&at);
                    seen.push((at, len, stamped, away));
                }
            }
        }
    }

    seen.sort();
    let mut told = std::collections::hash_map::DefaultHasher::new();
    seen.hash(&mut told);
    told.finish()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kin {
    Strangers,
    SameLineage,
    Clash(String),
    Unsure(String),
    /// Each history names a person, and not the same one.
    OtherPerson(String),
}

pub fn kinship(store: &Path, dest: &Path) -> Kin {
    let there = dest.join(STORE);
    let mut shared = false;

    let Ok(mine) = std::fs::read_dir(store) else {
        return Kin::Unsure(String::new());
    };
    for one in mine.filter_map(|e| e.ok()) {
        let named = one.file_name();
        let Some(named) = named.to_str() else {
            continue;
        };
        if !one.path().is_dir() {
            continue;
        }
        let theirs = there.join(named);
        if !theirs.is_dir() {
            continue;
        }
        match one_grew_from_the_other(&one.path(), &theirs) {
            Grew::Yes => shared = true,
            Grew::No => return Kin::Clash(named.to_string()),
            Grew::Unread => return Kin::Unsure(named.to_string()),
            Grew::Cannot => {}
        }
    }

    if shared {
        return Kin::SameLineage;
    }
    match (owner_of(store), owner_of(&there)) {
        (Err(why), _) | (_, Err(why)) => return Kin::Unsure(why),
        (Ok(Some(mine)), Ok(Some(theirs))) if mine != theirs => return Kin::OtherPerson(theirs),
        _ => {}
    }
    match named_on_both(store, &there).into_iter().next() {
        Some(named) => Kin::Clash(named),
        None => Kin::Strangers,
    }
}

// A history that cannot be read could be anyone's, so it is never taken for nobody's.
fn owner_of(store: &Path) -> Result<Option<String>, String> {
    let events = tisty_core::store::read_all(store).map_err(|_| unreadable_in(store))?;
    Ok(tisty_core::person::owner_in(&events).map(|one| one.shown()))
}

fn unreadable_in(store: &Path) -> String {
    std::fs::read_dir(store)
        .into_iter()
        .flatten()
        .filter_map(|one| one.ok())
        .filter(|one| one.path().is_dir())
        .find(|one| tisty_core::store::check_device(&one.path()).is_err())
        .and_then(|one| one.file_name().to_str().map(str::to_string))
        .unwrap_or_default()
}

fn every_name(store: &Path) -> std::collections::BTreeSet<String> {
    let mut said: std::collections::BTreeSet<String> = std::fs::read_dir(store)
        .into_iter()
        .flatten()
        .filter_map(|one| one.ok())
        .filter(|one| one.path().is_dir())
        .filter_map(|one| one.file_name().to_str().map(str::to_string))
        .collect();
    if let Ok(events) = tisty_core::store::read_all(store) {
        for one in events {
            match one.op {
                tisty_core::Op::DeviceJoin { d, .. } | tisty_core::Op::DeviceRemove { d } => {
                    said.insert(d.0);
                }
                _ => {}
            }
        }
    }
    said
}

fn named_on_both(store: &Path, there: &Path) -> std::collections::BTreeSet<String> {
    let mine = every_name(store);
    every_name(there)
        .into_iter()
        .filter(|one| mine.contains(one))
        .collect()
}

#[derive(Debug)]
pub struct Stitched {
    pub kin: Kin,
    pub stitch: Option<tisty_core::event::Stitch>,
}

pub fn stitch(
    data: &Path,
    device: &str,
    dest: &Path,
    key: Option<tisty_core::signing::SigningKey>,
) -> Result<Stitched, Trouble> {
    if !dest.is_dir() {
        return Err(Trouble::NotThere(dest.display().to_string()));
    }
    refuses(dest)?;
    for folder in [STORE, HELD, PAPERS] {
        straight(&dest.join(folder), dest)?;
    }
    let store = data.join(STORE);

    let kin = kinship(&store, dest);
    match &kin {
        Kin::Clash(named) => return Err(Trouble::SameName(named.clone())),
        Kin::Unsure(named) => return Err(Trouble::Unreadable(named.clone())),
        Kin::OtherPerson(theirs) => return Err(Trouble::OtherPerson(theirs.clone())),
        _ => {}
    }

    let who = tisty_core::event::DeviceId(device.to_string());
    let told = ledgered::ledger(&store).map_err(|e| Trouble::Unreadable(e.to_string()))?;
    if !told.may_write(&who) {
        return Err(Trouble::NotAllowed(device.to_string()));
    }

    let ours = tisty_core::store::peek_identity(&store)
        .ok_or_else(|| Trouble::Unreadable("this machine has no identity".into()))?;
    let theirs =
        theirs(dest).ok_or_else(|| Trouble::Unreadable("that folder has no identity".into()))?;
    if ours == theirs {
        return Ok(Stitched {
            kin: Kin::SameLineage,
            stitch: None,
        });
    }

    let mine = seats(&store);
    let yours = seats(&dest.join(STORE));

    if kin == Kin::SameLineage {
        write(&store.join(MARKER), theirs.as_bytes())?;
        return Ok(Stitched { kin, stitch: None });
    }

    let seam = tisty_core::event::Stitch {
        absorbed: ours,
        survivor: theirs.clone(),
        ours: mine,
        theirs: yours,
    };
    let mut held = tisty_core::Store::open(&store, tisty_core::DeviceId(device.to_string()))
        .map_err(|e| Trouble::Unreadable(e.to_string()))?
        .signing_with(key);
    held.append(tisty_core::Op::StoresJoined { d: seam.clone() })
        .map_err(|e| Trouble::Broke(e.to_string()))?;
    drop(held);

    write(&store.join(MARKER), theirs.as_bytes())?;
    Ok(Stitched {
        kin,
        stitch: Some(seam),
    })
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LetGo {
    pub gone: usize,
    pub freed: u64,
    pub kept: Vec<String>,
    pub let_go: Vec<String>,
}

static ROUND: AtomicU64 = AtomicU64::new(0);

pub(crate) fn write(at: &Path, body: &[u8]) -> Result<(), Trouble> {
    written(at, body)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    Mine,
    Theirs,
    Both,
}

pub fn held_there(dest: &Path, id: &str) -> Option<String> {
    let at = tisty_core::docs::resolve(&dest.join(PAPERS), id).ok()?;
    tisty_core::docs::print_of(&at).ok().flatten()
}

pub fn forget_paper(dest: &Path, id: &str) {
    let Ok(theirs) = tisty_core::docs::resolve(&dest.join(PAPERS), id) else {
        return;
    };
    match std::fs::remove_file(&theirs) {
        Ok(()) => {}
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => {}
        Err(why) => witness::warn(
            channel::SYNC,
            "a deleted document kept its file in the shared folder, where the next round will find it again",
            &[
                ("at", Fact::Id(id.to_string())),
                ("why", Fact::Why(why.to_string())),
            ],
        ),
    }
}

pub fn both_papers(data: &Path, dest: &Path, id: &str) -> Result<(String, String), Trouble> {
    refuses(dest)?;
    straight(&dest.join(PAPERS), dest)?;
    let mine = tisty_core::docs::resolve(&data.join(PAPERS), id)
        .map_err(|_| Trouble::Refused(id.to_string()))?;
    let theirs = tisty_core::docs::resolve(&dest.join(PAPERS), id)
        .map_err(|_| Trouble::Refused(id.to_string()))?;
    plainly(&theirs)?;
    plainly(&mine)?;

    let mine = tisty_core::docs::read(&data.join(PAPERS), id)
        .map_err(|e| Trouble::Unreadable(e.to_string()))?;
    let theirs = tisty_core::docs::read(&dest.join(PAPERS), id)
        .map_err(|e| Trouble::Unreadable(e.to_string()))?;
    Ok((mine, theirs))
}

/// `seen` is what this side printed as when the person was asked, so keeping theirs never covers a later write.
pub fn settle(
    data: &Path,
    dest: &Path,
    id: &str,
    keep: Keep,
    seen: Option<&str>,
) -> Result<Option<String>, Trouble> {
    use tisty_core::docs::{Carried, print_of};

    refuses(dest)?;
    straight(&dest.join(PAPERS), dest)?;
    let mine = tisty_core::docs::resolve(&data.join(PAPERS), id)
        .map_err(|_| Trouble::Refused(id.to_string()))?;
    let theirs = tisty_core::docs::resolve(&dest.join(PAPERS), id)
        .map_err(|_| Trouble::Refused(id.to_string()))?;
    let mut said = Carried::read(data);
    if said.facing(data, dest, false, holds_our_store(&data.join(STORE), dest)) {
        said.save(data)
            .map_err(|e| Trouble::Unreadable(e.to_string()))?;
    }
    plainly(&theirs)?;
    plainly(&mine)?;

    if keep == Keep::Both {
        let body = tisty_core::docs::read(&dest.join(PAPERS), id)
            .map_err(|e| Trouble::Unreadable(e.to_string()))?;
        witness::warn(
            channel::SYNC,
            "a document that two machines disagreed on was kept twice",
            &[("at", Fact::Id(id.to_string()))],
        );
        return Ok(Some(body));
    }

    let _alone = match keep {
        Keep::Theirs => Some(theirs_over_mine(data, dest, id, &mine, seen)?),
        _ => {
            let alone = tisty_core::docs::hold(&data.join(PAPERS))
                .ok_or_else(|| Trouble::Moved(id.to_string()))?;
            if let Some(body) = tisty_core::docs::whole_of(&theirs).map_err(io)? {
                keep_losing(data, id, &mine, &body)?;
            }
            std::fs::create_dir_all(dest.join(PAPERS)).map_err(io)?;
            copy_onto(&mine, &theirs)?;
            Some(alone)
        }
    };

    match print_of(&mine) {
        Ok(Some(print)) => {
            settled_body(data, id, &mine, &theirs);
            said.keep(id, &print);
        }
        Ok(None) => {
            tisty_core::docs::forget_carried(data, id);
            said.forget(id);
        }
        Err(e) => {
            witness::error(
                channel::SYNC,
                "a document was settled but its print could not be read, so the next round may ask again",
                &[
                    ("at", Fact::Id(id.to_string())),
                    ("why", Fact::Why(e.to_string())),
                ],
            );
            return Err(io(e));
        }
    }
    said.save(data)
        .map_err(|e| Trouble::Unreadable(e.to_string()))?;
    witness::warn(
        channel::SYNC,
        "a document that two machines disagreed on was settled by hand",
        &[
            ("at", Fact::Id(id.to_string())),
            (
                "kept",
                Fact::Word(match keep {
                    Keep::Mine => "mine",
                    Keep::Theirs => "theirs",
                    Keep::Both => "both",
                }),
            ),
        ],
    );
    Ok(None)
}

/// The version that loses is not lost: it is kept in this document's history, and `staying` stays its body.
pub(crate) fn keep_losing(
    data: &Path,
    id: &str,
    staying: &Path,
    losing: &[u8],
) -> Result<(), Trouble> {
    let same = tisty_core::docs::whole_of(staying)
        .ok()
        .flatten()
        .is_some_and(|body| body == losing);
    if same {
        return Ok(());
    }
    tisty_core::history::keep_aside(data, id, losing).map_err(|e| {
        witness::warn(
            channel::SYNC,
            "the version that lost could not be kept in the history, so neither was written over",
            &[
                ("at", Fact::Id(id.to_string())),
                ("why", Fact::Why(e.to_string())),
            ],
        );
        Trouble::Unreadable(e.to_string())
    })
}

fn theirs_over_mine(
    data: &Path,
    dest: &Path,
    id: &str,
    mine: &Path,
    seen: Option<&str>,
) -> Result<tisty_core::docs::Alone, Trouble> {
    let body = tisty_core::docs::read(&dest.join(PAPERS), id)
        .map_err(|e| Trouble::Unreadable(e.to_string()))?;
    let alone =
        tisty_core::docs::hold(&data.join(PAPERS)).ok_or_else(|| Trouble::Moved(id.to_string()))?;
    let now = tisty_core::docs::print_of(mine).ok().flatten();
    if seen.is_some_and(|seen| now.as_deref() != Some(seen)) {
        witness::warn(
            channel::SYNC,
            "a document changed here after the person was asked about it, so theirs was not kept over it",
            &[("at", Fact::Id(id.to_string()))],
        );
        return Err(Trouble::Moved(id.to_string()));
    }
    // The person chose the other side, and the log does not say who wrote it: this side is kept.
    if let Ok(Some(was)) = tisty_core::docs::whole_of(mine) {
        tisty_core::history::Writer::unanswered(data).passes(
            id,
            &was,
            &body,
            tisty_core::history::Step::Stays,
        );
    }
    written(mine, body.as_bytes())?;
    Ok(alone)
}

pub(crate) fn joined(
    data: &Path,
    id: &str,
    mine: &Path,
    yours: Option<&str>,
    stood: Option<&str>,
    reaches: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let gave_up = |why: &'static str| {
        witness::note(
            channel::SYNC,
            "two versions of a document could not be joined on their own, so the person is asked",
            &[("at", Fact::Id(id.to_string())), ("why", Fact::Word(why))],
        );
        None::<String>
    };
    let Some(base) = tisty_core::docs::read_carried(data, id) else {
        return gave_up("no version they both came from");
    };
    let printed = tisty_core::attach::printed(tisty_core::docs::settled(&base).as_bytes());
    if Some(printed.as_str()) != stood {
        return gave_up("the version kept beside it is not the one the ledger names");
    }
    let Ok(ours) = std::fs::read_to_string(mine) else {
        return gave_up("this side could not be read");
    };
    let Some(yours) = yours else {
        return gave_up("the other side could not be read");
    };
    let Some(whole) = tisty_core::merge::merged(&base, &ours, yours) else {
        return gave_up("both sides changed the same lines");
    };

    for one in tisty_core::refs::extract(&whole)
        .into_iter()
        .map(|one| one.target)
    {
        if !one.starts_with("attachments/") {
            continue;
        }
        // The shared folder counts: a machine that leaves the big ones there still has them.
        if !held_in(&one, data) && !reaches(&one) {
            witness::warn(
                channel::SYNC,
                "a joined document would name an attachment nobody here can reach",
                &[("at", Fact::Id(one))],
            );
            return None;
        }
    }
    witness::note(
        channel::SYNC,
        "two versions of a document were joined without asking",
        &[("at", Fact::Id(id.to_string()))],
    );
    Some(whole)
}

pub(crate) fn held_in(reference: &str, root: &Path) -> bool {
    let held = root.join(HELD);
    tisty_core::attach::resolve(reference, root)
        .is_ok_and(|at| at.starts_with(&held) && (at.is_file() || tisty_core::holes::a_hole(&at)))
}

/// Unheld beats unwritten: a round that skipped a document comes back for it.
pub(crate) fn docs_lock(here: &Path, id: &str) -> Option<tisty_core::docs::Alone> {
    let held = tisty_core::docs::hold(here);
    if held.is_none() {
        witness::warn(
            channel::SYNC,
            "a document was written while somebody else held it",
            &[("at", Fact::Id(id.to_string()))],
        );
    }
    held
}

fn copy_onto(from: &Path, at: &Path) -> Result<(), Trouble> {
    plainly(from)?;
    let mut source = std::fs::File::open(from).map_err(io)?;
    laid(at, |file| {
        std::io::copy(&mut source, &mut &*file).map(|_| ())
    })
}

/// A live segment is read without its writer's lock, so a line still being written stays behind.
fn copy_lines_onto(from: &Path, at: &Path) -> Result<(), Trouble> {
    use std::io::Write;

    plainly(from)?;
    let bytes = std::fs::read(from).map_err(io)?;
    let whole = bytes
        .iter()
        .rposition(|one| *one == b'\n')
        .map_or(0, |at| at + 1);
    laid(at, |file| (&mut &*file).write_all(&bytes[..whole]))
}

pub(crate) fn copy_unless_there(from: &Path, at: &Path) -> Result<bool, Trouble> {
    if std::fs::symlink_metadata(at).is_ok() {
        return Ok(false);
    }
    let part = beside(at);
    copy_onto(from, &part)?;
    let linked = std::fs::hard_link(&part, at);
    let _ = std::fs::remove_file(&part);
    match linked {
        Ok(()) => Ok(true),
        Err(_) if std::fs::symlink_metadata(at).is_ok() => Ok(false),
        Err(_) => created_where_nothing_stands(from, at),
    }
}

pub(crate) fn created_where_nothing_stands(from: &Path, at: &Path) -> Result<bool, Trouble> {
    plainly(from)?;
    let mut source = std::fs::File::open(from).map_err(io)?;
    let mut target = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(at)
    {
        Ok(target) => target,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Ok(false),
        Err(e) => return Err(io(e)),
    };
    match std::io::copy(&mut source, &mut target).and_then(|_| target.sync_all()) {
        Ok(()) => Ok(true),
        Err(e) => {
            drop(target);
            let _ = std::fs::remove_file(at);
            Err(io(e))
        }
    }
}

pub(crate) fn plainly(at: &Path) -> Result<(), Trouble> {
    tisty_core::counting::looked();
    if std::fs::symlink_metadata(at).is_ok_and(|one| one.file_type().is_symlink()) {
        pointed_away(at);
        return Err(Trouble::Refused(at.display().to_string()));
    }
    Ok(())
}

pub(crate) fn pointed_away(at: &Path) {
    witness::warn(
        channel::SYNC,
        "something in the meeting place points somewhere else, so it was left alone",
        &[("at", Fact::Path(at.to_path_buf()))],
    );
}

fn straight(at: &Path, under: &Path) -> Result<(), Trouble> {
    let mut walk = at;
    while walk != under {
        if std::fs::symlink_metadata(walk).is_ok_and(|one| one.file_type().is_symlink()) {
            witness::warn(
                channel::SYNC,
                "the meeting place points somewhere else, so nothing was written",
                &[("at", Fact::Path(walk.to_path_buf()))],
            );
            return Err(Trouble::Refused(walk.display().to_string()));
        }
        match walk.parent() {
            Some(up) => walk = up,
            None => break,
        }
    }
    Ok(())
}

/// Beside the file it will become, so the rename that finishes it never crosses a volume.
fn beside(at: &Path) -> std::path::PathBuf {
    if let Some(parent) = at.parent() {
        let _ = std::fs::create_dir_all(parent);
        let _ = tisty_core::paths::ours_alone(parent);
    }
    tisty_core::parting::beside(at, ROUND.fetch_add(1, Ordering::Relaxed))
}

pub(crate) fn written(at: &Path, body: &[u8]) -> Result<(), Trouble> {
    laid(at, |file| std::io::Write::write_all(&mut &*file, body))
}

/// The bytes go through a part file and a rename, so a reader in the shared folder never meets
/// half of anything — and never through memory, because an attachment is as big as it likes.
fn laid(
    at: &Path,
    fill: impl FnOnce(&std::fs::File) -> std::io::Result<()>,
) -> Result<(), Trouble> {
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
        let _ = tisty_core::paths::ours_alone(parent);
    }
    let tmp = tisty_core::parting::beside(at, ROUND.fetch_add(1, Ordering::Relaxed));

    let done = (|| {
        let file = std::fs::File::create(&tmp)?;
        fill(&file)?;
        file.sync_all()?;
        std::fs::rename(&tmp, at)
    })();

    if let Err(e) = done {
        let _ = std::fs::remove_file(&tmp);
        witness::warn(
            channel::SYNC,
            "file not carried",
            &[
                ("at", Fact::Path(at.to_path_buf())),
                ("why", Fact::Why(e.to_string())),
            ],
        );
        return Err(io(e));
    }
    Ok(())
}

fn io(e: std::io::Error) -> Trouble {
    match e.kind() {
        std::io::ErrorKind::NotFound => Trouble::NotThere(e.to_string()),
        std::io::ErrorKind::PermissionDenied => Trouble::Refused(e.to_string()),
        _ => Trouble::Broke(e.to_string()),
    }
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

#[cfg(test)]
#[path = "admitted_test.rs"]
mod admitted_tests;
