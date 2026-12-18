use std::path::Path;

use crate::{Here, Moved, Round, Shared, Trouble, Watch};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Consumer {
    Person,
    Tisty,
}

impl Consumer {
    pub fn may_wait(self) -> bool {
        matches!(self, Consumer::Person)
    }
}

pub struct Syncing {
    carrier: Shared,
    by: Consumer,
}

impl Syncing {
    pub fn by(carrier: Shared, by: Consumer) -> Self {
        Self { carrier, by }
    }

    pub fn consumer(&self) -> Consumer {
        self.by
    }

    /// A round keeps the wait the provider asked for, whoever asks; only the person's own asks outside a round go past it.
    pub fn round(&self, here: &Here, round: Round) -> Result<Moved, Trouble> {
        self.carrier.carry_by(here, round, self.by)
    }

    pub fn stirring(&self) -> u64 {
        self.carrier.stirring()
    }

    pub fn hears(&self) -> Option<Box<dyn Watch>> {
        self.carrier.hears()
    }
}

pub fn spent_by(home: &Path, by: Consumer) -> crate::Tally {
    crate::cloud::spent_by(home, by)
}
