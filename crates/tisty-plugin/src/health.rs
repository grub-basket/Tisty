use crate::RESERVED_IDS;

// Pending Mario's word: stop at the first failure, as «Si falla» says, or after three, as in CoPanda.
pub const FAILURES_BEFORE_STOP: u8 = 3;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Health {
    failures_in_a_row: u8,
    bundled_back: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failed {
    Again,
    Stopped,
    BundledBack,
}

impl Health {
    pub fn failed(&mut self, id: &str) -> Failed {
        self.failures_in_a_row = self.failures_in_a_row.saturating_add(1);
        if self.failures_in_a_row < FAILURES_BEFORE_STOP {
            Failed::Again
        } else if RESERVED_IDS.contains(&id) && !self.bundled_back {
            self.bundled_back = true;
            self.failures_in_a_row = 0;
            Failed::BundledBack
        } else {
            Failed::Stopped
        }
    }

    pub fn worked(&mut self) {
        self.failures_in_a_row = 0;
    }
}

#[cfg(test)]
#[path = "health_test.rs"]
mod tests;
