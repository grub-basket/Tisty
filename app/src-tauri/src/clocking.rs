use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tisty_core::witness::{self, Fact, channel};

use crate::Session;

const SLOW: Duration = Duration::from_millis(250);

/// A long wait blames whoever held the session; a long work blames the command itself.
pub(crate) struct Clock {
    what: &'static str,
    began: Instant,
    waited: Duration,
}

impl Clock {
    pub(crate) fn start(what: &'static str) -> Self {
        Self {
            what,
            began: Instant::now(),
            waited: Duration::ZERO,
        }
    }

    pub(crate) fn held<'a>(&mut self, session: &'a Mutex<Session>) -> MutexGuard<'a, Session> {
        self.waiting(|| crate::held(session))
    }

    pub(crate) fn waiting<T>(&mut self, wait: impl FnOnce() -> T) -> T {
        let asked = Instant::now();
        let got = wait();
        self.waited += asked.elapsed();
        got
    }

    pub(crate) fn waited(&self) -> Duration {
        self.waited
    }

    pub(crate) fn worked(&self) -> Duration {
        self.began.elapsed().saturating_sub(self.waited)
    }
}

impl Drop for Clock {
    fn drop(&mut self) {
        let (waited, worked) = (self.waited(), self.worked());
        let facts = [
            ("command", Fact::Word(self.what)),
            ("waited_us", Fact::Count(waited.as_micros() as usize)),
            ("worked_us", Fact::Count(worked.as_micros() as usize)),
        ];
        match waited + worked >= SLOW {
            true => witness::note(channel::WINDOW, "a command was slow", &facts),
            false => witness::trace(channel::WINDOW, "a command answered", &facts),
        }
    }
}

#[cfg(test)]
#[path = "clocking_test.rs"]
mod tests;
