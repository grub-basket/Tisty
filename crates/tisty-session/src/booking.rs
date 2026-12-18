//! Which reminders the system holds while Tisty is closed, and keeping it in step with the store.
//! The window books them with its own system; the phone, with Android's alarms.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};
use tisty_core::api::tasks::herald;
use tisty_core::api::tasks::herald::{Due, Happening};
use tisty_core::witness::{self, Fact, channel};

// Windows lets a booked toast go once the machine was off five minutes past its hour.
pub const FRESH: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

// The system can drop what it held, so a settled plan is checked against it again after a while.
const RECHECK: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

pub const MARK: &str = "tisty-";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ring {
    pub task: String,
    pub at: jiff::Timestamp,
    pub heading: String,
    pub title: String,
    pub heard: bool,
    pub urgent: bool,
}

impl Ring {
    pub fn key(&self) -> String {
        use sha2::Digest;
        let digest = sha2::Sha256::new()
            .chain_update(self.at.as_second().to_le_bytes())
            .chain_update(self.heading.as_bytes())
            .chain_update([0])
            .chain_update(self.title.as_bytes())
            .chain_update([u8::from(self.heard), u8::from(self.urgent)])
            .finalize();
        let short: String = digest
            .iter()
            .take(12)
            .map(|byte| format!("{byte:02x}"))
            .collect();
        format!("{MARK}{short}-{}", self.task)
    }
}

pub fn ours(key: &str) -> bool {
    key.starts_with(MARK)
}

/// The rings still ahead for whoever books them with the system: the window, or the phone after a round.
pub fn ahead(
    state: &tisty_core::State,
    now: jiff::Timestamp,
    here: &jiff::tz::TimeZone,
    most: usize,
    heading: &str,
    heard: bool,
    urgent: bool,
) -> Vec<Ring> {
    rings(
        herald::coming(state, now, here, most),
        heading,
        heard,
        urgent,
    )
}

pub fn rings(coming: Vec<Due>, heading: &str, heard: bool, urgent: bool) -> Vec<Ring> {
    let mut seen = HashSet::new();
    coming
        .into_iter()
        .filter(|one| match &one.what {
            Happening::Due { task, .. } => seen.insert((task.clone(), one.at)),
            _ => true,
        })
        .filter_map(|one| match one.what {
            Happening::Due { title, task } => Some(Ring {
                task,
                at: one.at,
                heading: heading.to_string(),
                title,
                heard,
                urgent,
            }),
            _ => None,
        })
        .collect()
}

pub trait Book: Send + Sync {
    fn shows(&self) -> bool;

    fn pending(&self) -> Option<Vec<String>>;

    fn cancel(&self, keys: &[String]);

    fn add(&self, ring: &Ring) -> bool;
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reconciled {
    pub held: Vec<Ring>,
    pub whole: bool,
    pub refused: usize,
}

// Asking whether the system shows anything is what makes macOS ask the person, so it waits for a first reminder.
pub fn reconciled(book: &dyn Book, wanted: &[Ring]) -> Reconciled {
    if !wanted.is_empty() && !book.shows() {
        return Reconciled::default();
    }
    let Some(pending) = book.pending() else {
        return Reconciled::default();
    };
    let pending: HashSet<String> = pending.into_iter().filter(|key| ours(key)).collect();
    let keys: Vec<String> = wanted.iter().map(Ring::key).collect();
    let stale: Vec<String> = pending
        .iter()
        .filter(|key| !keys.contains(key))
        .cloned()
        .collect();
    if !stale.is_empty() {
        book.cancel(&stale);
    }
    let mut done = Reconciled {
        held: Vec::new(),
        whole: true,
        refused: 0,
    };
    for (ring, key) in wanted.iter().zip(&keys) {
        if pending.contains(key) || book.add(ring) {
            done.held.push(ring.clone());
        } else {
            done.whole = false;
            done.refused += 1;
        }
    }
    done
}

#[derive(Default)]
struct Held {
    settled: Option<(Vec<String>, jiff::Timestamp)>,
    warned: Option<Vec<String>>,
    rings: Vec<Ring>,
}

pub struct Booking {
    book: Option<Box<dyn Book>>,
    most: usize,
    urgent: bool,
    held: Mutex<Held>,
}

impl Booking {
    pub fn new(book: Option<Box<dyn Book>>, most: usize) -> Self {
        Self {
            book,
            most,
            urgent: false,
            held: Mutex::new(Held::default()),
        }
    }

    /// Only a system that can let a reminder through «Do not disturb» marks one urgent.
    #[must_use]
    pub fn letting_through(mut self, urgent: bool) -> Self {
        self.urgent = urgent;
        self
    }

    /// Whether this system can let a reminder through «Do not disturb» at all.
    pub fn urgent(&self) -> bool {
        self.urgent
    }

    pub fn marks_urgent(&self, wanted: bool) -> bool {
        wanted && self.urgent
    }

    pub fn books(&self) -> bool {
        self.book.is_some()
    }

    pub fn shows(&self) -> bool {
        self.book.as_deref().is_some_and(Book::shows)
    }

    pub fn most(&self) -> usize {
        self.most
    }

    pub fn keep(&self, wanted: &[Ring], now: jiff::Timestamp) {
        let Some(book) = self.book.as_deref() else {
            return;
        };
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let keys: Vec<String> = wanted.iter().map(Ring::key).collect();
        let fresh = |(settled, at): &(Vec<String>, jiff::Timestamp)| {
            *settled == keys && now.duration_since(*at) < RECHECK
        };
        if held.settled.as_ref().is_some_and(fresh) {
            return;
        }
        let done = reconciled(book, wanted);
        if done.refused > 0 && held.warned.as_ref() != Some(&keys) {
            witness::warn(
                channel::HERALD,
                "the system did not take every reminder, so the window rings the rest",
                &[
                    ("asked", Fact::Count(wanted.len())),
                    ("refused", Fact::Count(done.refused)),
                ],
            );
            held.warned = Some(keys.clone());
        }
        let mut rings: Vec<Ring> = std::mem::take(&mut held.rings)
            .into_iter()
            .filter(|one| one.at <= now && now.duration_since(one.at) <= FRESH)
            .collect();
        rings.extend(done.held);
        held.rings = rings;
        held.settled = done.whole.then_some((keys, now));
    }

    /// After `forget` emptied the system, nothing is held, and a Tisty still open books afresh.
    pub fn forgotten(&self) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.settled = None;
        held.rings.clear();
    }

    pub fn holds(&self, due: &Due, now: jiff::Timestamp) -> bool {
        let Happening::Due { task, .. } = &due.what else {
            return false;
        };
        if now.duration_since(due.at) > FRESH {
            return false;
        }
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .rings
            .iter()
            .any(|one| one.task == *task && one.at == due.at)
    }
}

#[cfg(test)]
#[path = "booking_test.rs"]
mod tests;
