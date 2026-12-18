// The store's own writes, which `Pen` is the one door to.
#![allow(clippy::disallowed_methods)]
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use tisty_platform::{Current, Facts};

use crate::{
    Error, Result,
    event::{DeviceId, Event, KNOWN_OPS, Op, RETIRED_OPS, SCHEMA_VERSION},
    witness::{self, Fact, channel},
};

pub mod before;
mod here;
pub use here::{as_if_written_here, written_here};
pub(crate) mod identity;
pub(crate) mod kept_sealed;
pub use identity::guarded as keys_guarded;
pub mod introduced;
mod sealing;
mod torn;
pub use torn::{
    TORN_KEPT_DAYS, Tended, emptied, forget_old_tail, forget_old_tails, tend, tend_each, tend_own,
};
use torn::{ends_whole, mend, mended};

pub use identity::{
    KEEP, MARKER, brought_home, displaced, identity, kept_at, kept_before_the_store_goes,
    peek_identity, secret, secret_kept,
};

const ACTIVE: &str = "active.tisty";
const LOCK: &str = ".lock";
// `docs::a_lock` knows this name, so backups and moves leave it out and sync never carries it.
const TURN: &str = ".lock.turn";
pub(crate) const TORN: &str = "torn";
const NEWLINE: u8 = 0x0a;
const RETURN: u8 = 0x0d;
const LOCK_WAIT: std::time::Duration = std::time::Duration::from_millis(500);
const LOCK_YIELDS: u32 = 3;
const LOCK_POLL: std::time::Duration = std::time::Duration::from_micros(250);
// Long enough for a waiter asleep in `LOCK_POLL` to wake and take the turn first.
const LOCK_COURTESY: std::time::Duration = std::time::Duration::from_millis(2);
pub(crate) const SEGMENT_MAX_EVENTS: usize = 5_000;

#[derive(Debug)]
pub struct Store {
    root: PathBuf,
    dir: PathBuf,
    device: DeviceId,
    active_events: usize,
    head: jiff::Timestamp,
    seq: u64,
    seen: Mark,
    overtaken: bool,
    lock: Option<File>,
    turn: Option<File>,
    crowded: Option<std::time::Instant>,
    via: Option<String>,
    signs: Option<ed25519_dalek::SigningKey>,
    covers: Option<crate::signing::Covers>,
    seg: u32,
    closing: Option<u32>,
    newest: u32,
    crossed: bool,
    left: Option<(String, String)>,
}

impl Store {
    pub fn open(store_root: impl AsRef<Path>, device: DeviceId) -> Result<Self> {
        let root = store_root.as_ref().to_path_buf();
        let dir = root.join(&device.0);
        std::fs::create_dir_all(&dir)?;
        if let Err(e) = crate::paths::ours_alone(&dir) {
            witness::warn(
                channel::STORE,
                "store not made private",
                &[
                    ("at", Fact::Path(dir.clone())),
                    ("why", Fact::Why(e.to_string())),
                ],
            );
        }
        if let Some(parent) = dir.parent() {
            let _ = crate::paths::ours_alone(parent);
        }

        if let Err(e) = identity(&root) {
            witness::warn(
                channel::STORE,
                "the store could not be given a name of its own",
                &[("why", Fact::Why(e.to_string()))],
            );
        }

        mend(&dir);
        let mut tail = tail_of(&dir.join(ACTIVE))?;
        // A clock set back after a rotation would otherwise stamp new events before the ones just closed.
        if tail.events == 0
            && let Some(closed) = segments_in(&dir)?.into_iter().rfind(|at| closed_at(at))
            && let Some(stamp) = last_stamp(&closed)
        {
            (tail.head, tail.seq) = stamp;
        }
        let seen = active_mark(&dir.join(ACTIVE));

        Ok(Self {
            active_events: tail.events,
            head: tail.head,
            seq: tail.seq,
            seg: next_segment_number(&dir)?,
            closing: tail.closing,
            newest: tail.newest,
            crossed: false,
            left: None,
            seen,
            overtaken: false,
            root,
            dir,
            device,
            via: None,
            lock: None,
            turn: None,
            crowded: None,
            signs: None,
            covers: None,
        })
    }

    /// The key lives outside the store, so whoever knows where hands it over.
    pub fn signing_with(mut self, key: Option<ed25519_dalek::SigningKey>) -> Self {
        self.signs = key;
        self
    }

    pub fn signs(&self) -> Option<ed25519_dalek::SigningKey> {
        self.signs.clone()
    }

    /// Reading a history through to work out where its chain stands is the price of writing, not
    /// of opening: a command that only reads never pays it.
    fn knows_where_it_stands(&mut self) -> Result<()> {
        if self.signs.is_none() || self.covers.is_some() {
            return Ok(());
        }
        // A reading that failed once is asked again on the next write instead of giving up the key for the session.
        self.covers = self.tip_now();
        Ok(())
    }

    /// Only what our own key answers for is a base: a seal or a `.sig` that came with a carry is not.
    fn tip_now(&self) -> Option<crate::signing::Covers> {
        let by = self.signs.as_ref()?.verifying_key();
        let found = segments_in(&self.dir).ok()?;
        let (start, from, mut tip) = found
            .iter()
            .enumerate()
            .rev()
            .find_map(|(at, one)| {
                let (from, tip) = sealing::answered_at(one, &self.device, &by)?;
                Some((at, from, tip))
            })
            .unwrap_or((0, 0, crate::signing::NOTHING_BEFORE));
        let mut at = 0;
        for (index, one) in found.iter().enumerate().skip(start) {
            let skip = if index == start { from } else { 0 };
            // Skipping one would sign a chain over bytes that are there, leaving every
            // reader that can read them to see a tip nobody can reach.
            let Ok(rest) = read_from(one, skip) else {
                witness::warn(
                    channel::STORE,
                    "a segment of this machine's own could not be read, so nothing it writes now is signed",
                    &[("at", Fact::Path(one.clone()))],
                );
                return None;
            };
            tip = crate::signing::tip_of(tip, &rest);
            at = skip + rest.len() as u64;
        }
        let live = found
            .last()
            .is_some_and(|one| one.file_name().is_some_and(|n| n == ACTIVE));
        Some(crate::signing::Covers {
            tip,
            at: if live { at } else { 0 },
        })
    }

    fn acquire(&mut self) -> Result<()> {
        if self.lock.is_some() {
            return Ok(());
        }
        if let Some(let_go) = self.crowded.take()
            && let Some(left) = LOCK_COURTESY.checked_sub(let_go.elapsed())
        {
            std::thread::sleep(left);
        }
        let Some(held) = in_turn(&self.dir)? else {
            return Err(Error::AlreadyRunning);
        };

        self.lock = Some(held.lock);
        self.turn = held.turn;
        let active = self.dir.join(ACTIVE);
        if !ends_whole(&active) {
            let _ = mended(&active);
        }
        if !ends_whole(&active) {
            self.let_go();
            return Err(Error::Io(std::io::Error::other(
                "the log ends in a half line that could not be set aside",
            )));
        }
        self.catch_up().inspect_err(|_| self.let_go())
    }

    fn catch_up(&mut self) -> Result<()> {
        let active = self.dir.join(ACTIVE);
        let mark = active_mark(&active);
        self.overtaken = mark != self.seen;
        if !self.overtaken {
            return self.knows_where_it_stands();
        }

        // Another writer appended to the same segment, so a tip folded onto ours would skip
        // their lines and sign a chain nobody can recompute.
        self.covers = None;
        self.knows_where_it_stands()?;
        let tail = tail_of(&active)?;
        self.active_events = tail.events;
        self.closing = tail.closing;
        self.newest = tail.newest;
        self.seg = next_segment_number(&self.dir)?;
        if (tail.head, tail.seq) > (self.head, self.seq) {
            self.head = tail.head;
            self.seq = tail.seq;
        }
        self.seen = mark;
        Ok(())
    }

    fn locked<T>(&mut self, write: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.acquire()?;
        let out = write(self);
        self.crowded = queued_behind(self.turn.as_ref()).then(std::time::Instant::now);
        self.let_go();
        out
    }

    // Windows frees a lock left to the handle's close only "depending upon available system resources".
    fn let_go(&mut self) {
        // Kept for one hold only: a store moved in between would leave a handle on a file nobody locks.
        self.turn = None;
        if let Some(lock) = self.lock.take() {
            let _ = lock.unlock();
        }
    }

    /// For lines this process wrote through another store: taken in before the state is read again, they are not another hand's.
    pub fn look_again(&mut self) -> Result<()> {
        self.locked(|_| Ok(()))
    }

    pub fn device(&self) -> &DeviceId {
        &self.device
    }

    /// Of the last write only: a state read again since then already holds the other writer's lines.
    pub fn overtaken(&self) -> bool {
        self.overtaken
    }

    pub fn append(&mut self, op: Op) -> Result<Event> {
        self.locked(|s| {
            let event = s.minted(op);
            s.write(&event)?;
            Ok(event)
        })
    }

    /// The client this store writes on behalf of, sealed into every event from here on.
    pub fn speaking_through(mut self, via: Option<String>) -> Self {
        self.via = via;
        self
    }

    pub fn via(&self) -> Option<String> {
        self.via.clone()
    }

    fn minted(&mut self, op: Op) -> Event {
        let (timestamp, seq) = self.stamp();
        let optional = op.is_optional();
        let mut event = Event::new(self.device.clone(), timestamp, op);
        event.seq = seq;
        event.optional = optional;
        event.via = self.via.clone();
        here::keep(&event);
        // Read per write, not once at open: the window keeps a Store alive for the whole session
        // and a laptop that travels would keep stamping the zone it started in.
        event.zone = jiff::tz::TimeZone::system()
            .iana_name()
            .map(ToString::to_string);
        event
    }

    fn stamp(&mut self) -> (jiff::Timestamp, u64) {
        let now = jiff::Timestamp::now();
        if now > self.head {
            self.head = now;
            self.seq = 0;
        } else {
            self.seq += 1;
        }
        (self.head, self.seq)
    }

    pub fn append_batch(&mut self, ops: Vec<Op>) -> Result<Vec<Event>> {
        self.append_batch_marked(ops, false)
    }

    pub fn append_batch_marked(&mut self, ops: Vec<Op>, undo: bool) -> Result<Vec<Event>> {
        self.append_batch_tagged(ops, undo, false)
    }

    pub fn append_batch_tagged(
        &mut self,
        ops: Vec<Op>,
        undo: bool,
        redo: bool,
    ) -> Result<Vec<Event>> {
        let batch = (ops.len() > 1).then(ulid::Ulid::generate);

        self.locked(|s| {
            let mut written = Vec::with_capacity(ops.len());
            for op in ops {
                let mut event = s.minted(op);
                event.batch = batch;
                event.undo = undo;
                event.redo = redo;
                written.push(event);
            }
            s.write_all(&written)?;
            Ok(written)
        })
    }

    /// Writes only if `settled` still agrees once the lock is held. Reading the store, deciding,
    /// and then writing lets two callers both decide yes on the same absent thing.
    pub fn append_batch_unless(
        &mut self,
        ops: Vec<Op>,
        settled: impl FnOnce(&[Event]) -> bool,
    ) -> Result<Option<Vec<Event>>> {
        let batch = (ops.len() > 1).then(ulid::Ulid::generate);
        let root = self.root.clone();

        self.locked(|s| {
            let held = read_all(&root)?;
            if settled(&held) {
                return Ok(None);
            }
            // Judged against the whole log, written after the whole log: a clock behind another
            // machine's would otherwise stamp this before the event that let it through, and
            // the replay — sorted by stamp — would let it go everywhere.
            if let Some(newest) = held.iter().map(|one| one.timestamp).max() {
                s.after(newest);
            }
            let mut written = Vec::with_capacity(ops.len());
            for op in ops {
                let mut event = s.minted(op);
                event.batch = batch;
                written.push(event);
            }
            s.write_all(&written)?;
            Ok(Some(written))
        })
    }

    fn after(&mut self, newest: jiff::Timestamp) {
        if newest >= self.head {
            self.head = newest
                .checked_add(jiff::SignedDuration::from_micros(1))
                .unwrap_or(newest);
            self.seq = 0;
        }
    }

    pub fn append_event(&mut self, event: &Event) -> Result<()> {
        self.locked(|s| s.write(event))
    }

    fn write(&mut self, event: &Event) -> Result<()> {
        self.write_all(std::slice::from_ref(event))
    }

    /// One open and one `fsync` for the whole lot: a batch is durable before this returns, but a
    /// pasted list of two hundred does not pay the wait two hundred times over.
    fn write_all(&mut self, events: &[Event]) -> Result<()> {
        let mut written = 0;
        self.left = None;
        let before = (!self.overtaken).then(|| crate::cache::folder_print(&self.dir).join("|"));
        let outcome = self.write_lots(events, &mut written);
        if outcome.is_ok() {
            self.seen = active_mark(&self.dir.join(ACTIVE));
            self.left =
                before.map(|before| (before, crate::cache::folder_print(&self.dir).join("|")));
        }
        outcome
    }

    /// This store's own folder just before and just after its last write, both read with the
    /// lock held; none when another writer had added to that folder first.
    pub fn left(&self) -> Option<(&Path, &str, &str)> {
        self.left
            .as_ref()
            .map(|(before, after)| (self.dir.as_path(), before.as_str(), after.as_str()))
    }

    fn write_lots(&mut self, events: &[Event], written: &mut usize) -> Result<()> {
        if self.newest > SCHEMA_VERSION {
            return Err(Error::UnsupportedVersion {
                version: self.newest,
                device: self.device.0.clone(),
            });
        }
        crate::crossing::before_writing(
            &self.root,
            self.newest,
            &mut self.crossed,
            &events[*written..],
        )?;
        for event in &events[*written..] {
            serde_json::from_str::<Event>(&serde_json::to_string(event)?)?;
        }
        self.finish_a_cut_rotation()?;
        while *written < events.len() {
            let room = self.room(events.len() - *written)?;
            let lot = &events[*written..*written + room];

            let mut said = String::new();
            for event in lot {
                said.push_str(&serde_json::to_string(event)?);
                said.push('\n');
            }
            let n = self.active_events + lot.len();
            self.sealed(&mut said, n, false);
            self.appended(&said)?;
            self.active_events = n;
            *written += lot.len();
        }
        Ok(())
    }

    /// The seal goes in the same append and the same `fsync` as what it answers for.
    fn sealed(&self, said: &mut String, n: usize, closed: bool) {
        let (Some(key), Some(covers)) = (&self.signs, self.covers) else {
            return;
        };
        let seal = crate::seal::Seal {
            seg: self.seg,
            at: covers.at + said.len() as u64,
            tip: crate::signing::tip_of(covers.tip, said.as_bytes()),
            n: n as u64,
            closed,
        };
        said.push_str(&crate::seal::line(key, &self.device.0, &seal));
    }

    /// Opened to write: on Windows a handle that only appends cannot cut a failed write back.
    fn appended(&mut self, said: &str) -> Result<()> {
        use std::io::Seek;

        let active = self.dir.join(ACTIVE);
        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&active)?;
        let before = file.seek(std::io::SeekFrom::End(0))?;
        if let Err(e) = file
            .write_all(said.as_bytes())
            .and_then(|()| file.sync_all())
        {
            if let Err(cut) = file.set_len(before).and_then(|()| file.sync_all()) {
                witness::error(
                    channel::STORE,
                    "a write that failed could not be taken back, so the next one sets its half line aside first",
                    &[
                        ("at", Fact::Path(active)),
                        ("why", Fact::Why(cut.to_string())),
                    ],
                );
            }
            return Err(e.into());
        }
        if let Some(covers) = self.covers {
            self.covers = Some(crate::signing::Covers {
                tip: crate::signing::tip_of(covers.tip, said.as_bytes()),
                at: covers.at + said.len() as u64,
            });
        }
        Ok(())
    }

    fn room(&mut self, wanted: usize) -> Result<usize> {
        if self.active_events >= SEGMENT_MAX_EVENTS && !self.rotate()? {
            return Ok(wanted);
        }
        Ok(wanted.min(SEGMENT_MAX_EVENTS - self.active_events))
    }

    /// A segment nobody sealed would be disowned for good once closed, so without a key it stays open.
    pub(crate) fn rotate(&mut self) -> Result<bool> {
        self.knows_where_it_stands()?;
        if self.signs.is_none() || self.covers.is_none() {
            return Ok(false);
        }
        let active = self.dir.join(ACTIVE);
        if !active.try_exists()? {
            self.start_over()?;
            return Ok(true);
        }
        let stale = active.with_extension(crate::signing::SIG);
        match std::fs::remove_file(&stale) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                witness::warn(
                    channel::STORE,
                    "the signature beside the live segment could not be taken away, so it stays open",
                    &[("at", Fact::Path(stale)), ("why", Fact::Why(e.to_string()))],
                );
                return Ok(false);
            }
        }
        let mut closing = String::new();
        self.sealed(&mut closing, self.active_events, true);
        self.appended(&closing)?;
        self.closed_as(self.seg)
    }

    fn finish_a_cut_rotation(&mut self) -> Result<()> {
        match self.closing {
            Some(seg) => self.closed_as(seg).map(|_| ()),
            None => Ok(()),
        }
    }

    fn closed_as(&mut self, seg: u32) -> Result<bool> {
        let active = self.dir.join(ACTIVE);
        let closed = self.dir.join(format!("{seg:06}.tisty"));
        match closed.try_exists()? {
            true if std::fs::read(&closed)? == std::fs::read(&active)? => {
                std::fs::remove_file(&active)?;
            }
            true => {
                return Err(Error::Io(std::io::Error::new(
                    std::io::ErrorKind::AlreadyExists,
                    format!("segment {seg:06} is already closed with other bytes"),
                )));
            }
            false => renamed(&active, &closed)?,
        }
        self.take_away_the_signature_of(&active);
        self.start_over()?;
        Ok(true)
    }

    fn start_over(&mut self) -> Result<()> {
        self.active_events = 0;
        self.seen = Mark::default();
        self.closing = None;
        self.seg = next_segment_number(&self.dir)?;
        if let Some(covers) = self.covers {
            self.covers = Some(crate::signing::Covers { at: 0, ..covers });
        }
        Ok(())
    }

    fn take_away_the_signature_of(&mut self, active: &Path) {
        let stale = active.with_extension(crate::signing::SIG);
        match std::fs::remove_file(&stale) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                // Left standing it would answer for whatever takes the old segment's place,
                // and nothing this machine writes after that could be recomputed.
                self.signs = None;
                witness::warn(
                    channel::STORE,
                    "a signature for the segment just closed could not be taken away, so this machine stopped signing",
                    &[("at", Fact::Path(stale)), ("why", Fact::Why(e.to_string()))],
                );
            }
        }
    }

    pub fn read_all(&self) -> Result<Vec<Event>> {
        read_all(&self.root)
    }
}

pub fn read_all(store_root: impl AsRef<Path>) -> Result<Vec<Event>> {
    let root = store_root.as_ref();
    let mut events = Vec::new();

    let devices = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(events),
        Err(e) => return Err(Error::Io(e)),
    };

    for device in devices {
        let device = device?;
        if !device.file_type()?.is_dir() {
            continue;
        }

        let segments = segments_in(&device.path())?;
        contiguous(&segments)?;

        for segment in segments {
            let read = read_segment(&segment, &mut events)?;
            whole(&segment, &read)?;
        }
    }

    events.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    events.dedup_by(|a, b| a.sort_key() == b.sort_key());
    Ok(events)
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Ledger {
    pub allowed: std::collections::BTreeSet<DeviceId>,
    pub named: std::collections::BTreeSet<DeviceId>,
    /// What each machine said it signs with, read in the same pass that says who may write.
    pub keys: std::collections::BTreeMap<DeviceId, String>,
    /// An agent's key as its host wrote it in the host's own history: agent to (host, key).
    pub vouched: std::collections::BTreeMap<DeviceId, (DeviceId, String)>,
}

impl Ledger {
    pub fn may_write(&self, who: &DeviceId) -> bool {
        self.allowed.is_empty() || self.allowed.contains(who) || !self.named.contains(who)
    }

    pub fn was_removed(&self, who: &DeviceId) -> bool {
        self.named.contains(who) && !self.allowed.contains(who)
    }
}

pub fn ledger(store_root: impl AsRef<Path>) -> Result<Ledger> {
    let events = read_all(store_root)?;
    let mut assistants: std::collections::BTreeSet<&DeviceId> = std::collections::BTreeSet::new();
    let mut told: Vec<&Event> = Vec::new();
    for one in &events {
        if let Op::DeviceJoin {
            d,
            k: Some(crate::event::DeviceKind::Agent),
            ..
        } = &one.op
            && d == &one.device
        {
            assistants.insert(d);
        }
        if !(one.op.destroys() && assistants.contains(&one.device)) {
            told.push(one);
        }
    }
    // Known as whole machines by their own join, so no host's word can seat one.
    let machines: std::collections::BTreeSet<&DeviceId> = told
        .iter()
        .filter_map(|one| match &one.op {
            Op::DeviceJoin { d, k, .. }
                if d == &one.device && k != &Some(crate::event::DeviceKind::Agent) =>
            {
                Some(d)
            }
            _ => None,
        })
        .collect();
    let gone: std::collections::BTreeSet<&DeviceId> = told
        .iter()
        .filter_map(|one| match &one.op {
            Op::DeviceRemove { d } => Some(d),
            _ => None,
        })
        .collect();

    let mut said = Ledger::default();
    for event in &told {
        match &event.op {
            Op::DeviceJoin { d, p, .. } => {
                said.named.insert(d.clone());
                if !gone.contains(d) {
                    said.allowed.insert(d.clone());
                }
                if let Some(shown) = p {
                    crate::signing::published(&mut said.keys, &event.device, d, shown);
                }
            }
            Op::DeviceKey { d, p } => {
                crate::signing::published(&mut said.keys, &event.device, d, p);
            }
            Op::DeviceRotate { d, p } => {
                crate::signing::rotated(&mut said.keys, &event.device, d, p);
            }
            Op::DeviceRemove { d } => {
                said.named.insert(d.clone());
                said.allowed.remove(d);
            }
            Op::DeviceHost { d, of, p: Some(p) }
                if &event.device == of
                    && !machines.contains(d)
                    && !assistants.contains(of)
                    && !gone.contains(of) =>
            {
                said.vouched
                    .entry(d.clone())
                    .or_insert_with(|| (of.clone(), p.clone()));
            }
            _ => {}
        }
    }
    Ok(said)
}

pub fn is_store_name(name: &str) -> bool {
    name.len() == 26
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

fn written_by(segment: &Path) -> String {
    segment
        .parent()
        .and_then(|dir| dir.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| segment.display().to_string())
}

pub fn is_device_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 48
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub fn is_segment(name: &str) -> bool {
    name == ACTIVE
        || name.strip_suffix(".tisty").is_some_and(|stem| {
            (6..=10).contains(&stem.len()) && stem.bytes().all(|b| b.is_ascii_digit())
        })
}

pub fn is_closed(name: &str) -> bool {
    is_segment(name) && name != ACTIVE
}

/// What sits beside a segment and belongs to this machine alone. Everything else travels,
/// whether this build has a name for it or not: a later one may write a sibling we cannot
/// read, and leaving it behind loses it as surely as deleting it.
pub fn beside_a_segment(named: &str) -> Option<(&str, &str)> {
    let mut apart = named.split('.');
    let (Some(stem), Some(kind), None) = (apart.next(), apart.next(), apart.next()) else {
        return None;
    };
    let stays_here = kind.is_empty() || kind == TORN;
    let a_segment = kind == "tisty";
    (!stem.is_empty() && !stays_here && !a_segment).then_some((stem, kind))
}

pub fn segments_in(device_dir: &Path) -> Result<Vec<PathBuf>> {
    // An entry dropped for being unreadable is a segment missing from a history that reads as
    // whole, so the listing fails rather than shortens.
    let mut found: Vec<PathBuf> = std::fs::read_dir(device_dir)?
        .map(|one| one.map(|one| one.path()))
        .collect::<std::io::Result<Vec<PathBuf>>>()?
        .into_iter()
        .filter(|at| {
            at.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(is_segment)
        })
        .collect();
    found.sort_by_key(|at| {
        at.file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".tisty"))
            .and_then(|stem| stem.parse::<u64>().ok())
            .map_or((true, 0), |seg| (false, seg))
    });
    Ok(found)
}

pub fn inhabited(store_root: impl AsRef<Path>) -> bool {
    std::fs::read_dir(store_root.as_ref()).is_ok_and(|entries| {
        entries.filter_map(|e| e.ok()).any(|e| {
            e.file_type().is_ok_and(|kind| kind.is_dir())
                && segments_in(&e.path()).is_ok_and(|found| !found.is_empty())
        })
    })
}

pub struct KeysSaid {
    pub readable: Option<String>,
    pub any: bool,
}

pub fn keys_said_in(device_dir: &Path, who: &DeviceId) -> KeysSaid {
    let events = introduced::events_of(device_dir, who, false);
    KeysSaid {
        readable: introduced::key_of(&events, who),
        any: introduced::says_a_key(&events, who),
    }
}

pub fn key_said_in(device_dir: &Path, who: &DeviceId) -> Option<String> {
    keys_said_in(device_dir, who).readable
}

pub fn says_a_key_in(device_dir: &Path, who: &DeviceId) -> bool {
    keys_said_in(device_dir, who).any
}

pub fn distinct_in(device_dir: &Path) -> Result<usize> {
    let segments = segments_in(device_dir)?;
    let mut events = Vec::new();
    for segment in &segments {
        read_segment(segment, &mut events)?;
    }
    events.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    events.dedup_by(|a, b| a.sort_key() == b.sort_key());
    Ok(events.len())
}

/// Read from the newest two segments: a live one cut short may not end in a seal yet.
pub fn sealed_in(device_dir: &Path) -> bool {
    segments_in(device_dir).is_ok_and(|found| {
        found
            .iter()
            .rev()
            .take(2)
            .any(|one| sealing::holds_a_seal(one))
    })
}

pub fn newest_schema(device_dir: &Path) -> Result<u32> {
    for segment in segments_in(device_dir)?.iter().rev() {
        let Some(line) = last_line(segment)? else {
            continue;
        };
        if let Ok(one) = serde_json::from_str::<Stamped>(&line) {
            return Ok(one.v);
        }
        if written_twice_by_1_34_0(line.as_bytes()) {
            return Ok(WRITTEN_TWICE_AT);
        }
    }
    Ok(0)
}

#[derive(serde::Deserialize)]
struct Written {
    v: u32,
}

pub fn written_since(device_dir: &Path, schema: u32) -> Result<bool> {
    use std::io::BufRead;

    for segment in segments_in(device_dir)?.iter().rev() {
        let file = File::open(segment)?;
        crate::counting::opened();
        for line in std::io::BufReader::new(file).split(b'\n') {
            let line = line?;
            let v = serde_json::from_slice::<Written>(&line)
                .ok()
                .map(|one| one.v)
                .or_else(|| written_twice_by_1_34_0(&line).then_some(WRITTEN_TWICE_AT));
            if v.is_some_and(|v| v >= schema) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn last_line(path: &Path) -> Result<Option<String>> {
    use std::io::{Read, Seek};

    let mut file = File::open(path)?;
    crate::counting::opened();
    let weighs = file.metadata()?.len();
    if weighs == 0 {
        return Ok(None);
    }
    let window = weighs.min(64 * 1024);
    file.seek(std::io::SeekFrom::Start(weighs - window))?;
    let mut read = Vec::new();
    file.read_to_end(&mut read)?;

    let text = String::from_utf8_lossy(&read);
    let whole = match window == weighs {
        true => text.as_ref(),
        false => match text.find('\n') {
            Some(at) => &text[at + 1..],
            None => return Ok(None),
        },
    };
    Ok(whole
        .lines()
        .rfind(|one| !one.trim().is_empty())
        .map(str::to_owned))
}

pub fn check_device(device_dir: &Path) -> Result<usize> {
    let segments = segments_in(device_dir)?;
    contiguous(&segments)?;

    let mut events = Vec::new();
    for segment in &segments {
        let read = read_segment(segment, &mut events)?;
        whole(segment, &read)?;
    }
    Ok(events.len())
}

/// A closed segment counts itself in its closing seal; one that does not end in it is still arriving.
fn whole(segment: &Path, read: &Lines) -> Result<()> {
    if segment.file_name().is_none_or(|n| n == ACTIVE) {
        return Ok(());
    }
    let found = read.events;
    let declared = match read.sealed {
        true => read.closing.map(|n| n as usize),
        false => declared_count(segment),
    };
    let short = match read.sealed {
        true => declared != Some(found),
        false => declared.is_some_and(|n| n != found),
    };
    if found == 0 || short {
        return Err(Error::TruncatedSegment {
            file: segment.display().to_string(),
            found,
            declared,
        });
    }
    Ok(())
}

fn contiguous(segments: &[PathBuf]) -> Result<()> {
    let mut numbers: Vec<usize> = segments
        .iter()
        .filter_map(|p| p.file_stem()?.to_str()?.parse().ok())
        .collect();
    numbers.sort_unstable();

    for (i, found) in numbers.iter().enumerate() {
        let expected = i + 1;
        if *found != expected {
            return Err(Error::MissingSegment {
                number: expected,
                device: segments
                    .first()
                    .and_then(|p| p.parent()?.file_name()?.to_str())
                    .unwrap_or("?")
                    .to_string(),
            });
        }
    }
    Ok(())
}

fn declared_count(segment: &Path) -> Option<usize> {
    let at = segment.with_extension("count");
    match std::fs::read_to_string(&at).ok()?.trim().parse() {
        Ok(found) => Some(found),
        Err(_) => {
            witness::warn(
                channel::STORE,
                "segment tally unreadable",
                &[("at", Fact::Path(at))],
            );
            None
        }
    }
}

#[derive(serde::Deserialize)]
struct Stamped {
    v: u32,
    #[serde(default)]
    opt: bool,
    #[serde(default)]
    op: String,
}

impl Stamped {
    fn retired(&self) -> bool {
        self.opt && RETIRED_OPS.contains(&self.op.as_str())
    }
}

#[derive(Debug)]
struct Lines {
    events: usize,
    sealed: bool,
    closing: Option<u64>,
}

/// A closed segment declares lines, not events, so a skipped one must still be counted or the
/// count check reads it as a truncated download.
fn read_segment(path: &Path, out: &mut Vec<Event>) -> Result<Lines> {
    read_segment_from(path, 0, out)
}

/// A segment only ever grows, so what sits past a known length is the whole of what is new.
pub fn read_tail(path: &Path, from: u64) -> Result<Vec<Event>> {
    let mut out = Vec::new();
    read_segment_from(path, from, &mut out)?;
    Ok(out)
}

fn read_segment_from(path: &Path, from: u64, out: &mut Vec<Event>) -> Result<Lines> {
    let mut file = File::open(path)?;
    crate::counting::opened();
    if from > 0 {
        use std::io::Seek;
        file.seek(std::io::SeekFrom::Start(from))?;
    }
    let mut lines = Lines {
        events: 0,
        sealed: false,
        closing: None,
    };
    let mut read = BufReader::new(file).split(NEWLINE).enumerate().peekable();
    while let Some((i, raw)) = read.next() {
        let mut raw = raw?;
        if raw.last() == Some(&RETURN) {
            raw.pop();
        }
        let last = read.peek().is_none();
        let malformed = |source| match last && still_arriving(path) {
            true => Error::TornTail {
                file: path.display().to_string(),
            },
            false => Error::MalformedEvent {
                file: path.display().to_string(),
                line: i + 1,
                source,
            },
        };
        let line = match String::from_utf8(raw) {
            Ok(line) => line,
            Err(not_text) => return Err(malformed(not_json(not_text.as_bytes()))),
        };
        if line.trim().is_empty() {
            continue;
        }

        let stamp: Stamped = match serde_json::from_str(&line) {
            Ok(stamp) => stamp,
            Err(_) if written_twice_by_1_34_0(line.as_bytes()) => {
                lines.events += 1;
                lines.closing = None;
                witness::trace(
                    channel::STORE,
                    "a version 1.34.0 said in a line no reader takes was skipped",
                    &[
                        ("at", Fact::Path(path.to_path_buf())),
                        ("line", Fact::Count(i + 1)),
                    ],
                );
                continue;
            }
            Err(source) => return Err(malformed(source)),
        };

        let skipped = |why: String| {
            witness::warn(
                channel::STORE,
                "an optional event this build does not understand was skipped",
                &[
                    ("at", Fact::Path(path.to_path_buf())),
                    ("line", Fact::Count(i + 1)),
                    ("op", Fact::Id(stamp.op.clone())),
                    ("why", Fact::Why(why)),
                ],
            );
        };

        let strange = !KNOWN_OPS.contains(&stamp.op.as_str());
        if stamp.v > SCHEMA_VERSION {
            if !stamp.opt || !strange {
                return Err(Error::UnsupportedVersion {
                    version: stamp.v,
                    device: written_by(path),
                });
            }
            lines.events += 1;
            lines.closing = None;
            skipped(format!("schema {}", stamp.v));
            continue;
        }
        if crate::seal::is_seal(stamp.v, &stamp.op) {
            lines.sealed = true;
            lines.closing = match crate::seal::read(line.as_bytes()) {
                crate::seal::Line::Seal(read) => read.seal.closed.then_some(read.seal.n),
                _ => None,
            };
            continue;
        }
        lines.events += 1;
        lines.closing = None;
        if stamp.retired() {
            continue;
        }

        // Only an operation this build has never heard of is forgiven, whatever schema it came
        // under; a known one that fails to parse is corruption, and waving it through would
        // erase what it said.
        match serde_json::from_str::<Event>(&line) {
            Ok(event) if !signed_by_its_directory(path, &event) => witness::warn(
                channel::STORE,
                "an event claims a device other than the one whose segment holds it, and was let go",
                &[
                    ("at", Fact::Path(path.to_path_buf())),
                    ("line", Fact::Count(i + 1)),
                    ("by", Fact::Id(event.device.0.clone())),
                ],
            ),
            Ok(event) => out.push(event),
            Err(source) if stamp.opt && strange => skipped(source.to_string()),
            Err(source) => return Err(malformed(source)),
        }
    }
    Ok(lines)
}

/// A line without its newline is only still arriving while a writer holds the segment's lock.
fn still_arriving(path: &Path) -> bool {
    path.file_name().is_some_and(|n| n == ACTIVE)
        && !ends_whole(path)
        && path
            .parent()
            .and_then(|dir| File::open(dir.join(LOCK)).ok())
            .is_some_and(|lock| match lock.try_lock() {
                Ok(()) => {
                    let _ = lock.unlock();
                    false
                }
                Err(_) => true,
            })
}

fn not_json(bytes: &[u8]) -> serde_json::Error {
    serde_json::from_slice::<serde_json::Value>(bytes)
        .err()
        .unwrap_or_else(|| serde_json::from_slice::<serde_json::Value>(b"").unwrap_err())
}

pub(crate) const WRITTEN_TWICE_AT: u32 = 18;

// 1.34.0 said its version as `v`, the name the line's own schema already takes, so no reader parses it.
pub(crate) fn written_twice_by_1_34_0(line: &[u8]) -> bool {
    line.starts_with(br#"{"v":18,"#)
        && serde_json::from_slice::<serde_json::Value>(line).is_ok_and(|said| {
            said["op"] == "device.runs" && said["opt"] == true && said["v"] == "1.34.0"
        })
}

/// A device writes only into its own directory and sync copies directories whole, so the name
/// on the event and the name of the directory agree on everything Tisty ever wrote. One that
/// disagrees was written by a hand outside Tisty in another device's name, and every rule that
/// keys off the device — what an assistant may do — would take that name at its word.
fn signed_by_its_directory(path: &Path, event: &Event) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .is_none_or(|dir| dir == std::ffi::OsStr::new(&event.device.0))
}

pub fn write_atomic(path: &Path, contents: &[u8]) -> Result<()> {
    write_atomic_if(path, contents, || Ok(true)).map(|_| ())
}

/// Checked again once the new bytes are on the disk, just before they take the old file's place:
/// a writer outside Tisty that landed meanwhile is noticed, not written over.
pub fn write_atomic_if(
    path: &Path,
    contents: &[u8],
    still: impl FnOnce() -> Result<bool>,
) -> Result<bool> {
    static TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let turn = TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_extension(format!("{}.{turn}.tmp", std::process::id()));
    let wrote = poured(&tmp, contents).and_then(|()| match still()? {
        true => Ok(renamed(&tmp, path).map(|()| true)?),
        false => Ok(false),
    });
    if !matches!(wrote, Ok(true)) {
        let _ = std::fs::remove_file(&tmp);
    }
    wrote
}

pub fn write_in_place(path: &Path, contents: &[u8]) -> Result<()> {
    Ok(again(|| std::fs::write(path, contents), for_a_moment)?)
}

fn renamed(tmp: &Path, path: &Path) -> std::io::Result<()> {
    again(|| std::fs::rename(tmp, path), for_a_moment)
}

pub(crate) fn again<T>(
    mut act: impl FnMut() -> std::io::Result<T>,
    passing: fn(&std::io::Error) -> bool,
) -> std::io::Result<T> {
    let mut wait = 10;
    for _ in 0..6 {
        match act() {
            Err(e) if passing(&e) => std::thread::sleep(std::time::Duration::from_millis(wait)),
            done => return done,
        }
        wait *= 2;
    }
    act()
}

/// The two Windows raises for a file somebody else has open; every other refusal is final.
pub(crate) fn for_a_moment(e: &std::io::Error) -> bool {
    Current::LOCKS_OPEN_FILES && matches!(e.raw_os_error(), Some(5) | Some(32))
}

fn poured(tmp: &Path, contents: &[u8]) -> Result<()> {
    let mut file = File::create(tmp)?;
    let _ = crate::paths::ours_alone(tmp);
    file.write_all(contents)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
#[path = "store_atomic_tests.rs"]
mod atomic_tests;

#[cfg(test)]
#[path = "store/turn_test.rs"]
mod turn_tests;

/// A length alone cannot tell a rotation from a quiet moment: the segment another writer closed
/// and refilled to the same size would read as untouched, and the chain would fork from there.
/// The stamp narrows that to one tick of whatever the filesystem keeps, not to nothing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Mark(u64, Option<std::time::SystemTime>);

fn read_from(path: &Path, from: u64) -> std::io::Result<Vec<u8>> {
    use std::io::{Read, Seek};
    let mut file = File::open(path)?;
    crate::counting::opened();
    file.seek(std::io::SeekFrom::Start(from))?;
    let mut rest = Vec::new();
    file.read_to_end(&mut rest)?;
    Ok(rest)
}

fn active_mark(path: &Path) -> Mark {
    std::fs::metadata(path)
        .map(|m| Mark(m.len(), m.modified().ok()))
        .unwrap_or_default()
}

pub struct Alone(File);

impl Drop for Alone {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

pub fn alone(device_dir: &Path) -> Option<Alone> {
    std::fs::create_dir_all(device_dir).ok()?;
    in_turn(device_dir)
        .ok()
        .flatten()
        .map(|held| Alone(held.lock))
}

struct Held {
    lock: File,
    turn: Option<File>,
}

/// Only the turn's holder goes for the lock, so a writer that just let go queues instead of cutting in.
fn in_turn(device_dir: &Path) -> std::io::Result<Option<Held>> {
    let until = std::time::Instant::now() + LOCK_WAIT;
    let lock = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(device_dir.join(LOCK))?;
    let turn = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(device_dir.join(TURN))
        .ok();
    let queued = match turn.as_ref().map(|turn| waited(turn, until)) {
        Some(Ok(false)) => return Ok(None),
        Some(Ok(true)) => true,
        Some(Err(_)) | None => false,
    };
    let got = waited(&lock, until);
    // A handle whose lock would not let go reads as queued behind on Windows, so it is not kept.
    let turn = match queued {
        true => turn.filter(|turn| turn.unlock().is_ok()),
        false => turn,
    };
    Ok(got?.then_some(Held { lock, turn }))
}

/// Asked while the lock is still held: once let go, the one waiting drops the turn and it reads as free.
fn queued_behind(turn: Option<&File>) -> bool {
    let Some(turn) = turn else {
        return false;
    };
    match turn.try_lock() {
        Ok(()) => {
            let _ = turn.unlock();
            false
        }
        Err(std::fs::TryLockError::WouldBlock) => true,
        Err(std::fs::TryLockError::Error(_)) => false,
    }
}

fn waited(file: &File, until: std::time::Instant) -> std::io::Result<bool> {
    let mut tries = 0;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(true),
            Err(std::fs::TryLockError::Error(why)) => return Err(why),
            Err(std::fs::TryLockError::WouldBlock) => {}
        }
        if std::time::Instant::now() >= until {
            return Ok(false);
        }
        match tries < LOCK_YIELDS {
            true => std::thread::yield_now(),
            false => std::thread::sleep(LOCK_POLL),
        }
        tries += 1;
    }
}

struct Tail {
    events: usize,
    head: jiff::Timestamp,
    seq: u64,
    closing: Option<u32>,
    newest: u32,
}

fn last_stamp(segment: &Path) -> Option<(jiff::Timestamp, u64)> {
    use std::io::{Read, Seek};

    let mut file = File::open(segment).ok()?;
    let weighs = file.metadata().ok()?.len();
    let window = weighs.min(64 * 1024);
    file.seek(std::io::SeekFrom::Start(weighs - window)).ok()?;
    let mut read = Vec::new();
    file.read_to_end(&mut read).ok()?;
    String::from_utf8_lossy(&read)
        .lines()
        .filter_map(|line| serde_json::from_str::<Event>(line).ok())
        .map(|event| (event.timestamp, event.seq))
        .max()
}

fn tail_of(path: &Path) -> Result<Tail> {
    let mut tail = Tail {
        events: 0,
        head: jiff::Timestamp::UNIX_EPOCH,
        seq: 0,
        closing: None,
        newest: 0,
    };
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(tail),
        Err(e) => return Err(Error::Io(e)),
    };

    for raw in BufReader::new(file).split(NEWLINE) {
        let raw = raw?;
        let line = String::from_utf8_lossy(&raw);
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(one) = serde_json::from_str::<Written>(&line) {
            tail.newest = tail.newest.max(one.v);
        }
        match crate::seal::read(line.as_bytes()) {
            crate::seal::Line::Seal(read) => {
                tail.closing = read.seal.closed.then_some(read.seal.seg);
                continue;
            }
            crate::seal::Line::Broken => continue,
            crate::seal::Line::Other => tail.closing = None,
        }
        tail.events += 1;
        match serde_json::from_str::<Event>(&line) {
            Ok(event) if (event.timestamp, event.seq) > (tail.head, tail.seq) => {
                tail.head = event.timestamp;
                tail.seq = event.seq;
            }
            Ok(_) => {}
            Err(_) if written_twice_by_1_34_0(line.as_bytes()) => {
                let said = serde_json::from_str::<serde_json::Value>(&line).ok();
                let at = said
                    .as_ref()
                    .and_then(|said| said["ts"].as_str())
                    .and_then(|ts| ts.parse::<jiff::Timestamp>().ok());
                if let Some(at) = at.filter(|at| (*at, 0) > (tail.head, tail.seq)) {
                    tail.head = at;
                    tail.seq = 0;
                }
            }
            Err(_) if serde_json::from_str::<Stamped>(&line).is_ok_and(|one| one.retired()) => {}
            Err(_) => witness::warn(
                channel::STORE,
                "segment line unreadable",
                &[
                    ("at", Fact::Path(path.to_path_buf())),
                    ("line", Fact::Count(tail.events)),
                ],
            ),
        }
    }
    Ok(tail)
}

pub fn left_over(segments: &[PathBuf], live: &Path, bytes: &[u8]) -> bool {
    !bytes.is_empty()
        && !closed_at(live)
        && segments
            .iter()
            .filter(|at| closed_at(at))
            .any(|at| opens_with(at, bytes))
}

fn closed_at(at: &Path) -> bool {
    at.file_name()
        .and_then(|one| one.to_str())
        .is_some_and(is_closed)
}

fn opens_with(at: &Path, bytes: &[u8]) -> bool {
    use std::io::Read;

    let Ok(mut file) = File::open(at) else {
        return false;
    };
    let mut chunk = [0u8; 8 * 1024];
    bytes.chunks(chunk.len()).all(|expected| {
        let read = &mut chunk[..expected.len()];
        file.read_exact(read).is_ok() && read == expected
    })
}

/// Segments alone decide the next number. What sits beside one is written before the rename that
/// makes the segment, so counting those would have an orphan sidecar skip a number, and a gap in
/// the sequence refuses the whole store to every machine in it.
fn next_segment_number(dir: &Path) -> Result<u32> {
    let highest = segments_in(dir)?
        .iter()
        .filter_map(|at| at.file_stem()?.to_str()?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    Ok(highest + 1)
}

#[cfg(test)]
#[path = "store_test.rs"]
mod tests;
