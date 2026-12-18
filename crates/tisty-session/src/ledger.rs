use std::path::Path;
use tisty_core::Pen;

use tisty_core::cache::Cache;
use tisty_core::model::TaskId;
use tisty_core::{Config, Event, Op, Paths, State, Store};

pub trait Desk {
    fn paths(&self) -> &Paths;
    fn state(&self) -> &State;
    fn config(&self) -> &Config;
    fn page_and_store(&mut self) -> (&Paths, &mut Store, &State);
    fn reload(&mut self) -> tisty_core::Result<bool>;
    fn commit(&mut self, op: Op) -> tisty_core::Result<()>;
    fn commit_all(&mut self, ops: Vec<Op>) -> tisty_core::Result<()>;
    fn page_settled(&mut self, _task: TaskId) {
        let _ = self.reload();
    }
}

pub struct Projected {
    pub state: State,
    pub print: String,
    pub writes: u64,
    pub set_aside: bool,
}

pub fn set_aside_here(paths: &Paths) -> bool {
    tisty_core::store::tend_each(paths).contains(&tisty_core::store::Tended::SetAside)
}

/// The fingerprint goes first, so a store written meanwhile reads as older and projects again.
pub fn projected(paths: &Paths, writes: u64) -> tisty_core::Result<Projected> {
    let set_aside = set_aside_here(paths);
    let print = tisty_core::cache::fingerprint(&paths.store());
    let state = tisty_core::cache::project(&paths.store(), paths.cache())?;
    Ok(Projected {
        state,
        print,
        writes,
        set_aside,
    })
}

/// A state behind the store must not stamp the cache as current, or the gap loads back.
pub fn advanced(
    store: &Store,
    cache: Option<&mut Cache>,
    state: &State,
    events: &[Event],
    at: &Path,
    behind: &mut bool,
) -> String {
    let overtaken = store.overtaken();
    let cache = match *behind {
        true => None,
        false => cache,
    };
    let print = tisty_core::cache::advance(cache, state, events, at, overtaken);
    *behind |= overtaken;
    print
}

pub struct Ledger {
    paths: Paths,
    config: Config,
    state: State,
    store: Store,
    cache: Option<Cache>,
    print: String,
    writes: u64,
    behind: bool,
    set_aside: bool,
}

impl Ledger {
    pub fn open(paths: Paths) -> tisty_core::Result<Self> {
        let config = Config::load_or_init(&paths)?;
        tisty_core::store::brought_home(&paths);
        let set_aside = set_aside_here(&paths);
        let store = Store::open(paths.store(), config.device_id.clone())?
            .signing_with(tisty_core::signing::mine(&paths, &config.device_id));
        let Projected {
            state,
            print,
            set_aside: set_aside_now,
            ..
        } = projected(&paths, 0)?;
        let cache = Cache::open(paths.cache())?;
        Ok(Self {
            paths,
            config,
            state,
            store,
            cache,
            print,
            writes: 0,
            behind: false,
            set_aside: set_aside || set_aside_now,
        })
    }

    pub fn config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    pub fn behind(&self) -> bool {
        self.behind
    }

    pub fn writes(&self) -> u64 {
        self.writes
    }

    fn written(&mut self, events: &[Event]) {
        self.writes += 1;
        for event in events {
            self.state.apply(event);
        }
        self.print = advanced(
            &self.store,
            self.cache.as_mut(),
            &self.state,
            events,
            &self.paths.store(),
            &mut self.behind,
        );
    }

    pub fn stale(&self) -> bool {
        self.behind || tisty_core::cache::fingerprint(&self.paths.store()) != self.print
    }

    pub fn reproject(&mut self) -> tisty_core::Result<()> {
        let fresh = projected(&self.paths, self.writes)?;
        self.behind = self.writes != fresh.writes
            || tisty_core::cache::fingerprint(&self.paths.store()) != fresh.print;
        self.state = fresh.state;
        self.print = fresh.print;
        self.set_aside |= fresh.set_aside;
        Ok(())
    }

    /// A torn tail was set aside since the person was last told; telling them clears it.
    pub fn set_aside_told(&mut self) -> bool {
        std::mem::take(&mut self.set_aside)
    }

    pub fn fell_behind(&mut self) {
        self.behind = true;
    }
}

impl Desk for Ledger {
    fn paths(&self) -> &Paths {
        &self.paths
    }

    fn state(&self) -> &State {
        &self.state
    }

    fn config(&self) -> &Config {
        &self.config
    }

    fn page_and_store(&mut self) -> (&Paths, &mut Store, &State) {
        (&self.paths, &mut self.store, &self.state)
    }

    fn reload(&mut self) -> tisty_core::Result<bool> {
        let print = tisty_core::cache::fingerprint(&self.paths.store());
        if !self.behind && print == self.print {
            return Ok(false);
        }
        self.reproject()?;
        Ok(true)
    }

    fn commit(&mut self, op: Op) -> tisty_core::Result<()> {
        self.behind |= self.stale();
        let event = self.store.write_one(op)?;
        self.written(std::slice::from_ref(&event));
        Ok(())
    }

    fn commit_all(&mut self, ops: Vec<Op>) -> tisty_core::Result<()> {
        self.behind |= self.stale();
        let events = self.store.write_batch(ops)?;
        self.written(&events);
        Ok(())
    }
}

#[cfg(test)]
#[path = "ledger_test.rs"]
mod tests;
