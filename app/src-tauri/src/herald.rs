use tauri::Manager;
use tisty_core::api::tasks::herald::{Channel, Due, Happening, Heralds, Told, Trouble};
use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Chimes, Current, Notices};
use crate::surviving::survived;
use crate::to_window::ToWindow;
use tisty_core::api::documents::docs;
use tisty_core::api::syncing::stirring;
use tisty_core::api::tasks::herald;

pub struct Screen {
    app: tauri::AppHandle,
    words: Words,
    sounds: bool,
}

#[derive(Clone)]
pub struct Words {
    pub due: String,
    pub missed: String,
}

impl Channel for Screen {
    fn named(&self) -> &'static str {
        "screen"
    }

    fn wants(&self, what: &Happening) -> bool {
        on_screen(what)
    }

    fn tell(&self, what: &Happening) -> Result<(), Trouble> {
        use tauri_plugin_notification::NotificationExt;

        let body = match what {
            Happening::Missed { count } => self.words.missed.replace("{{n}}", &count.to_string()),
            _ => what.title().unwrap_or_default().to_string(),
        };
        let notice = self
            .app
            .notification()
            .builder()
            .title(&self.words.due)
            .body(body);
        let notice = match self.sounds && system_shows(&self.app) {
            true => notice.sound("Default"),
            false => notice,
        };
        notice.show().map_err(|why| Trouble {
            channel: "screen",
            why: why.to_string(),
        })
    }
}

pub struct Chime {
    app: tauri::AppHandle,
    noticed: bool,
}

impl Channel for Chime {
    fn named(&self) -> &'static str {
        "chime"
    }

    fn tell(&self, what: &Happening) -> Result<(), Trouble> {
        let noticed = self.noticed && on_screen(what) && system_shows(&self.app);
        let Some(tone) = chimed(what, noticed) else {
            return Ok(());
        };
        if Current.rang(tone) {
            return Ok(());
        }
        ToWindow::Chime(tone)
            .everywhere(&self.app)
            .map_err(|why| Trouble {
                channel: "chime",
                why: why.to_string(),
            })
    }
}

fn on_screen(what: &Happening) -> bool {
    matches!(what, Happening::Due { .. } | Happening::Missed { .. })
}

fn system_shows(app: &tauri::AppHandle) -> bool {
    app.try_state::<crate::booking::Booking>()
        .is_some_and(|booking| booking.shows())
}

fn chimed(what: &Happening, noticed: bool) -> Option<&'static str> {
    match noticed && on_screen(what) {
        true => None,
        false => tone_for(what),
    }
}

fn tone_for(what: &Happening) -> Option<&'static str> {
    match what {
        Happening::Filed { .. } => Some("filed"),
        Happening::Done { .. } => Some("done"),
        Happening::Due { .. } | Happening::Missed { .. } => Some("due"),
        Happening::Carried { .. } => None,
    }
}

#[derive(Clone, Default)]
pub struct Nudge(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl Nudge {
    pub fn give(&self) {
        self.0.store(true, std::sync::atomic::Ordering::Release);
    }

    pub(crate) fn taken(&self) -> bool {
        self.0.swap(false, std::sync::atomic::Ordering::AcqRel)
    }
}

/// What this app's own writes left behind, so the watch does not wake the window for its own echo.
#[derive(Clone, Default)]
pub struct Own(std::sync::Arc<std::sync::Mutex<Left>>);

#[derive(Default)]
struct Left {
    store: std::collections::VecDeque<Step>,
    papers: std::collections::VecDeque<(String, String)>,
}

struct Step {
    folder: std::path::PathBuf,
    before: String,
    after: String,
    fully: bool,
}

/// What the watch makes of a change: none of it this app's, all of it, or all of it but for the documents a write may have moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Echo {
    News,
    Whole,
    Tasks,
}

const LEFT_AT_MOST: usize = 32;

fn kept_last<T>(all: &mut std::collections::VecDeque<T>, one: T) {
    if all.len() >= LEFT_AT_MOST {
        all.pop_front();
    }
    all.push_back(one);
}

impl Own {
    fn left(&self) -> std::sync::MutexGuard<'_, Left> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn wrote(&self, folder: &std::path::Path, before: &str, after: &str, fully: bool) {
        let step = Step {
            folder: folder.to_path_buf(),
            before: before.to_string(),
            after: after.to_string(),
            fully,
        };
        kept_last(&mut self.left().store, step);
    }

    pub fn wrote_paper(&self, id: &str, told: String) {
        kept_last(&mut self.left().papers, (id.to_string(), told));
    }

    /// Only when every other folder stands as it was and this app's own folder went from what the
    /// watch last read to what it reads now by answered writes alone, one after the other.
    fn explains(&self, was: &str, now: &str) -> Echo {
        let parts = |print: &str| -> Vec<String> {
            print
                .split('|')
                .filter(|one| !one.is_empty())
                .map(str::to_string)
                .collect()
        };
        let (was, now) = (parts(was), parts(now));
        let left = self.left();
        let folders: std::collections::BTreeSet<&std::path::PathBuf> =
            left.store.iter().map(|step| &step.folder).collect();
        for folder in folders {
            let inside = |one: &String| {
                one.rsplit_once(':')
                    .is_some_and(|(at, _)| std::path::Path::new(at).parent() == Some(folder))
            };
            let mine = |all: &[String]| -> String {
                let mine: Vec<&str> = all
                    .iter()
                    .filter(|one| inside(one))
                    .map(String::as_str)
                    .collect();
                mine.join("|")
            };
            let elsewhere = |all: &[String]| -> Vec<String> {
                all.iter().filter(|one| !inside(one)).cloned().collect()
            };
            if elsewhere(&was) != elsewhere(&now) {
                continue;
            }
            let (mut at, to, mut fully) = (mine(&was), mine(&now), true);
            for step in left.store.iter().filter(|step| step.folder == *folder) {
                if step.before != at {
                    continue;
                }
                at.clone_from(&step.after);
                fully &= step.fully;
                if at == to {
                    return match fully {
                        true => Echo::Whole,
                        false => Echo::Tasks,
                    };
                }
            }
        }
        Echo::News
    }

    /// Only when no document went away and each one that moved moved to what this app wrote.
    fn explains_papers(&self, was: &str, now: &str) -> bool {
        let told = |print: &str| -> std::collections::BTreeMap<String, String> {
            print
                .split('|')
                .filter_map(|one| one.split_once(':'))
                .map(|(id, told)| (id.to_string(), told.to_string()))
                .collect()
        };
        let (was, now) = (told(was), told(now));
        let left = self.left();
        was.keys().all(|id| now.contains_key(id))
            && now
                .iter()
                .filter(|(id, told)| was.get(*id) != Some(*told))
                .all(|(id, told)| {
                    left.papers
                        .iter()
                        .any(|(mine, wrote)| mine == id && wrote == told)
                })
    }
}

pub struct Speaking {
    words: Words,
    now: std::sync::Mutex<Heralds>,
    urgent: std::sync::atomic::AtomicBool,
    nudge: Nudge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voices {
    pub shown: bool,
    pub heard: bool,
    pub urgent: bool,
}

impl Speaking {
    pub fn new(
        app: &tauri::AppHandle,
        words: Words,
        quiet: &[String],
        urgent: bool,
        nudge: Nudge,
    ) -> Self {
        Self {
            now: std::sync::Mutex::new(built(app, &words, quiet)),
            words,
            urgent: std::sync::atomic::AtomicBool::new(urgent),
            nudge,
        }
    }

    fn tell(&self, what: &Happening) -> Told {
        match self.now.lock() {
            Ok(heralds) => heralds.tell(what),
            Err(held) => held.into_inner().tell(what),
        }
    }

    fn voices(&self) -> Voices {
        let names = match self.now.lock() {
            Ok(heralds) => heralds.names(),
            Err(held) => held.into_inner().names(),
        };
        Voices {
            shown: names.contains(&"screen"),
            heard: names.contains(&"chime"),
            urgent: self.urgent.load(std::sync::atomic::Ordering::Acquire),
        }
    }
}

pub fn respeak(app: &tauri::AppHandle, quiet: &[String], urgent: bool) {
    let Some(speaking) = app.try_state::<Speaking>() else {
        return;
    };
    let fresh = built(app, &speaking.words, quiet);
    match speaking.now.lock() {
        Ok(mut now) => *now = fresh,
        Err(held) => *held.into_inner() = fresh,
    }
    speaking
        .urgent
        .store(urgent, std::sync::atomic::Ordering::Release);
    speaking.nudge.give();
}

fn built(app: &tauri::AppHandle, words: &Words, quiet: &[String]) -> Heralds {
    let mut heralds = Heralds::default();
    let (shown, heard) = (speaks("screen", quiet), speaks("chime", quiet));
    let screen = Screen {
        app: app.clone(),
        words: words.clone(),
        sounds: heard && Current::SOUNDS,
    };
    if shown {
        heralds = heralds.with(Box::new(screen));
    }
    let chime = Chime {
        app: app.clone(),
        noticed: shown && Current::SOUNDS,
    };
    if heard {
        Current.ready();
        heralds = heralds.with(Box::new(chime));
    }
    heralds
}

fn speaks(channel: &str, quiet: &[String]) -> bool {
    !quiet.iter().any(|one| one == channel)
}

const EVERY: std::time::Duration = std::time::Duration::from_secs(30);
// An agent's bell is a hint, so the round above still runs whether it rings or not.
#[cfg(tisty_flag = "relay")]
const RELAY_PUSHED_EVERY: std::time::Duration = std::time::Duration::from_secs(5 * 60);
const LISTENS: std::time::Duration = std::time::Duration::from_secs(1);

pub fn watch(
    app: tauri::AppHandle,
    paths: tisty_core::Paths,
    nudge: Nudge,
    moved: Nudge,
    own: Own,
) {
    std::thread::spawn(move || {
        let mut watching = Watching {
            own,
            ..Watching::default()
        };
        let mut since = jiff::Timestamp::now();
        let mut heard = stirring::rung(&paths);
        let mut round = std::time::Instant::now();
        rebooked(&app, &mut watching, &paths);
        loop {
            std::thread::sleep(LISTENS);
            if moved.taken() {
                let _ = ToWindow::Brain.everywhere(&app);
            }
            let bell = stirring::rung(&paths);
            let nudged = nudge.taken();
            #[cfg(tisty_flag = "plugins")]
            let plugins_hear = crate::plugin_events::wanted(&app);
            #[cfg(not(tisty_flag = "plugins"))]
            let plugins_hear = false;
            if bell == heard && round.elapsed() < EVERY && !(nudged && plugins_hear) {
                if nudged {
                    rebooked(&app, &mut watching, &paths);
                }
                continue;
            }
            if bell != heard {
                let _ = ToWindow::Rung.everywhere(&app);
            }
            heard = bell;
            round = std::time::Instant::now();
            let now = jiff::Timestamp::now();
            let mut kept: Option<jiff::Timestamp> = None;
            watching.alone = only_the_main_window_writes(&app);
            #[cfg(tisty_flag = "plugins")]
            let before = plugins_hear.then(|| (watching.print.clone(), watching.papers.clone()));

            let Some((owed, read, stirred)) = survived(
                || watching.owed(&paths, since, now),
                channel::HERALD,
                "the watch could not read what was owed",
                &[],
            ) else {
                continue;
            };
            #[cfg(tisty_flag = "plugins")]
            if let Some((print, papers)) = before {
                tell_plugins(&app, &watching, &print, &papers);
            }
            if read && watching.known {
                survived(
                    || booked(&app, &watching.state, now),
                    channel::HERALD,
                    "the watch could not book the coming reminders",
                    &[],
                );
            }
            if stirred {
                let _ = ToWindow::Stirred(None).everywhere(&app);
            } else if watching.glanced {
                // The window read its tasks back with the answer; its documents and what is new are read again here.
                let _ = ToWindow::Jotted.everywhere(&app);
            }
            #[cfg(tisty_flag = "relay")]
            for said in watching.relayed(&paths) {
                let _ = ToWindow::Relayed(said).everywhere(&app);
            }
            let booking = app.try_state::<crate::booking::Booking>();
            let owed = unheld(owed, booking.as_deref(), now);
            let oldest = owed.iter().map(|one| one.at).min();
            for what in herald::gathered(owed) {
                if told(&app, what).lost() {
                    kept = match (kept, oldest) {
                        (Some(had), Some(at)) => Some(had.min(at)),
                        (had, at) => had.or(at),
                    };
                }
            }
            since = if read { onward(now, kept) } else { since };
        }
    });
}

// A state that could not be read is empty, and booking from it would cancel what the system holds.
fn rebooked(app: &tauri::AppHandle, watching: &mut Watching, paths: &tisty_core::Paths) {
    survived(
        || {
            if watching.reread(paths) {
                booked(app, &watching.state, jiff::Timestamp::now());
            }
        },
        channel::HERALD,
        "the watch could not book the reminders it read",
        &[],
    );
}

#[cfg(tisty_flag = "plugins")]
fn tell_plugins(app: &tauri::AppHandle, watching: &Watching, print: &str, papers: &str) {
    // The first look reads the store as it stands, which no one just saved.
    if print.is_empty() {
        return;
    }
    let mut written = if print == watching.print {
        std::collections::BTreeSet::new()
    } else {
        tisty_core::event::written_between(print, &watching.print)
    };
    if !papers.is_empty() && papers != watching.papers {
        written.insert(tisty_core::event::Layer::Docs);
    }
    crate::plugin_events::tell(app, &written);
}

// A document window writes without telling the main one, which then hears of it only from the watch.
fn only_the_main_window_writes(app: &tauri::AppHandle) -> bool {
    app.webview_windows()
        .keys()
        .all(|label| matches!(label.as_str(), "main" | "quick"))
}

#[derive(Default)]
struct Watching {
    print: String,
    papers: String,
    state: tisty_core::State,
    looked: bool,
    known: bool,
    own: Own,
    alone: bool,
    /// The store moved by this window's own answered writes alone, which may still have moved its documents.
    glanced: bool,
    #[cfg(tisty_flag = "relay")]
    relayed: Option<std::time::SystemTime>,
    #[cfg(tisty_flag = "relay")]
    relayed_far: u64,
    #[cfg(tisty_flag = "relay")]
    relay_seen: bool,
    #[cfg(tisty_flag = "relay")]
    relay_told: Option<std::time::Instant>,
}

impl Watching {
    fn owed(
        &mut self,
        paths: &tisty_core::Paths,
        since: jiff::Timestamp,
        now: jiff::Timestamp,
    ) -> (Vec<Due>, bool, bool) {
        let print = tisty_core::cache::fingerprint(&paths.store());
        let mut read = true;
        let mut stirred = false;
        self.glanced = false;
        if print != self.print {
            // Reminders need titles and times, not bodies; the window keeps the cache current.
            match tisty_core::cache::summarised(&paths.store(), paths.cache()) {
                Ok(state) => {
                    self.state = state;
                    self.known = true;
                    let echo = match self.alone {
                        true => self.own.explains(&self.print, &print),
                        false => Echo::News,
                    };
                    stirred = self.looked && echo == Echo::News;
                    self.glanced = self.looked && echo == Echo::Tasks;
                    self.print = print;
                }
                Err(_) => read = false,
            }
        }
        let papers = docs::print(&paths.docs());
        if papers != self.papers {
            let echo = self.alone && self.own.explains_papers(&self.papers, &papers);
            stirred = stirred || (self.looked && !echo);
            self.papers = papers;
        }
        self.looked = true;
        let owed = herald::owed(&self.state, since, now, &jiff::tz::TimeZone::system());
        (owed, read, stirred)
    }

    #[cfg(tisty_flag = "relay")]
    fn relayed(&mut self, paths: &tisty_core::Paths) -> Vec<&'static str> {
        let mark = tisty_core::api::tasks::relay::record::stirred(paths);
        let far = tisty_core::api::tasks::relay::record::heard_far(paths);
        if !std::mem::replace(&mut self.relay_seen, true) {
            self.relayed = mark;
            self.relayed_far = far;
            return Vec::new();
        }
        let mut said = Vec::new();
        if far != self.relayed_far {
            self.relayed_far = far;
            said.push("far");
        }
        let rested = self
            .relay_told
            .is_none_or(|at| at.elapsed() >= RELAY_PUSHED_EVERY);
        if mark != self.relayed && rested {
            self.relayed = mark;
            self.relay_told = Some(std::time::Instant::now());
            said.push("here");
        }
        said
    }

    // The window's own write may leave the print where it was, so its reminders are read again without waking the window.
    fn reread(&mut self, paths: &tisty_core::Paths) -> bool {
        let opening = match self.looked {
            true => None,
            false => Some(self.opened(paths)),
        };
        let Ok(state) = tisty_core::cache::summarised(&paths.store(), paths.cache()) else {
            return false;
        };
        self.state = state;
        self.known = true;
        if let Some(print) = opening {
            self.print = print;
        }
        true
    }

    // The first reading is the window opening, so a first look left for the first bell would swallow that write.
    fn opened(&mut self, paths: &tisty_core::Paths) -> String {
        self.papers = docs::print(&paths.docs());
        self.looked = true;
        tisty_core::cache::fingerprint(&paths.store())
    }
}

fn booked<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    state: &tisty_core::State,
    now: jiff::Timestamp,
) {
    let Some(wanted) = planned(app, state, now) else {
        return;
    };
    if let Some(booking) = app.try_state::<crate::booking::Booking>() {
        booking.keep(&wanted, now);
    }
}

fn planned<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    state: &tisty_core::State,
    now: jiff::Timestamp,
) -> Option<Vec<crate::booking::Ring>> {
    let booking = app.try_state::<crate::booking::Booking>()?;
    let speaking = app.try_state::<Speaking>()?;
    if !booking.books() {
        return None;
    }
    let voices = speaking.voices();
    Some(match voices.shown {
        true => crate::booking::ahead(
            state,
            now,
            &jiff::tz::TimeZone::system(),
            booking.most(),
            &speaking.words.due,
            voices.heard,
            booking.marks_urgent(voices.urgent),
        ),
        false => Vec::new(),
    })
}

const LEAVING_WAITS: std::time::Duration = std::time::Duration::from_secs(3);

// Quitting runs on the window's thread, so the system is told from another and waited on for a short while only.
pub fn book_before_leaving<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    let now = jiff::Timestamp::now();
    let Some(session) = app.try_state::<std::sync::Mutex<crate::Session>>() else {
        return;
    };
    let Some(wanted) = planned(app, &crate::held(&session).state, now) else {
        return;
    };
    let (done, finished) = std::sync::mpsc::channel();
    let app = app.clone();
    std::thread::spawn(move || {
        survived(
            || {
                if let Some(booking) = app.try_state::<crate::booking::Booking>() {
                    booking.keep(&wanted, now);
                }
            },
            channel::HERALD,
            "the reminders could not be booked on the way out",
            &[],
        );
        let _ = done.send(());
    });
    let _ = finished.recv_timeout(LEAVING_WAITS);
}

fn unheld(
    owed: Vec<Due>,
    booking: Option<&crate::booking::Booking>,
    now: jiff::Timestamp,
) -> Vec<Due> {
    match booking {
        Some(booking) => owed
            .into_iter()
            .filter(|one| !booking.holds(one, now))
            .collect(),
        None => owed,
    }
}

fn onward(now: jiff::Timestamp, kept: Option<jiff::Timestamp>) -> jiff::Timestamp {
    kept.map_or(now, |at| at - jiff::SignedDuration::from_secs(1))
}

pub fn told(app: &tauri::AppHandle, what: Happening) -> Told {
    let Some(speaking) = app.try_state::<Speaking>() else {
        return Told::default();
    };
    let told = speaking.tell(&what);
    if told.lost() {
        let why: Vec<String> = told
            .trouble
            .iter()
            .map(|one| format!("{}: {}", one.channel, one.why))
            .collect();
        witness::warn(
            channel::HERALD,
            "no channel could deliver",
            &[
                ("asked", Fact::Count(told.asked)),
                ("why", Fact::Why(why.join("; "))),
            ],
        );
    }
    told
}

#[cfg(test)]
#[path = "herald_test.rs"]
mod tests;
