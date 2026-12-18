use tisty_carrier::{Moved, Reached, Shared, Trouble, Way};
use tisty_core::config::Holds;
use tisty_core::witness::{self, Fact, channel};

use crate::round::{Settled, Stuck, settled, synced_now, told};
use crate::{Answer, Desk, Ledger, seat, trouble};
use tisty_core::api::documents::tidy;
use tisty_core::api::syncing::moved;

/// What a round sets out with, read under the lock and carried without it.
pub struct Setting {
    pub carrier: Shared,
    pub home: tisty_carrier::Here,
    pub alive: Vec<String>,
    pub print: String,
    pub last_ok: Option<jiff::Timestamp>,
}

impl Setting {
    /// Refused as the window refuses: a place left for another, or one holding the store this one was restored from.
    pub fn of(ledger: &Ledger, carrier: Shared) -> Answer<Self> {
        let config = ledger.config();
        let place = config
            .sync
            .as_ref()
            .map(moved::place_of)
            .unwrap_or_default();
        let restored = config.restored_at.is_some().then(|| ledger.paths().store());
        if crate::round::went_back_on(restored.as_deref(), || carrier.theirs()) {
            let named = carrier.place().map(|at| at.display().to_string());
            return Err(crate::Refusal::about(
                "restoredApart",
                named.unwrap_or_default(),
            ));
        }
        if let Some(refusal) = crate::round::heeded(
            carrier.word_left().as_deref(),
            ledger.paths().data(),
            &config.device_id,
            &place,
        ) {
            return Err(refusal);
        }
        Ok(Self {
            carrier,
            home: tisty_carrier::Here::of(ledger.paths(), ledger.config()),
            alive: ledger
                .state()
                .docs
                .values()
                .map(|one| one.file.clone())
                .collect(),
            print: tisty_core::cache::fingerprint(&ledger.paths().store()),
            last_ok: ledger.config().synced_at,
        })
    }

    /// The phone holds its own attachments and brings one home only when it is opened.
    pub fn carry(&self, way: Way, saying: &mut dyn FnMut(Reached)) -> Carried {
        let mut kept = Vec::new();
        let mut hearing = |far: Reached| match far {
            Reached::Kept { at, sha256, bytes } => kept.push((at, sha256, bytes)),
            other => saying(other),
        };
        let done = self.carrier.carry(
            &self.home,
            tisty_carrier::Round {
                way,
                alive: &self.alive,
                holds: Holds::Mine,
                saying: &mut hearing,
            },
        );
        Carried { done, kept }
    }
}

/// A round's outcome, with the bodies it took in that the log must be told this machine now holds.
pub struct Carried {
    pub done: Result<Moved, Trouble>,
    pub kept: Vec<(String, String, u64)>,
}

fn said_now_held(ledger: &mut Ledger, kept: Vec<(String, String, u64)>) {
    if kept.is_empty() {
        return;
    }
    ledger.fell_behind();
    let said_so = kept
        .into_iter()
        .map(|(at, sha256, bytes)| tisty_core::Op::AttachKept {
            d: tisty_core::event::Held::of(at, sha256, bytes),
        })
        .collect();
    if let Err(e) = ledger.commit_all(said_so) {
        witness::warn(
            channel::SYNC,
            "bodies came in and the log was not told this machine now holds them",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
}

/// What the window does after its own carry, in the same order, without what only a window has.
pub fn after(
    ledger: &mut Ledger,
    setting: &Setting,
    carried: Carried,
    now: jiff::Timestamp,
) -> Answer<Settled> {
    let Carried { done, kept } = carried;
    said_now_held(ledger, kept);
    let paths = ledger.paths().clone();
    let done = done.map_err(|trouble| trouble::said_carrying(&paths, trouble, setting.last_ok))?;
    let moved = tisty_core::cache::fingerprint(&paths.store()) != setting.print;
    crate::round::said_no_longer_held(ledger, &done.let_go);
    if moved {
        caught_up(ledger)?;
    }
    let books = ledger.state().books_among(&done.arrived);
    let since = ledger.writes();
    let read = tidy::bodies_of(&paths, &books);
    if ledger.writes() == since {
        let came = tidy::settling_what_came(ledger.state(), &read);
        seat::settled(ledger, came);
    }
    if let Err(e) = seat::take_a_seat(ledger) {
        witness::warn(
            channel::SYNC,
            "this machine could not put itself on the list",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
    if let Err(e) = seat::say_its_version(ledger) {
        witness::warn(
            channel::SYNC,
            "this machine could not say which version it runs",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
    let owed = ledger.writes() != since;
    let carried = told(&done, moved, setting.last_ok);
    if synced_now(
        done.deferred.as_ref(),
        done.refused.is_some(),
        carried,
        moved,
    ) {
        let heard = done.brought > 0;
        let config = ledger.config_mut();
        config.synced_at = Some(now);
        if heard {
            config.heard_at = config.synced_at;
        }
        let kept = ledger.config().save(&paths);
        if let Err(why) = kept {
            witness::warn(
                channel::CONFIG,
                "the time of the last good round could not be kept",
                &[("why", Fact::Why(why.to_string()))],
            );
        }
    }
    let refused = done.refused.clone().map(|trouble| {
        let refusal = trouble::said_carrying(&paths, trouble, setting.last_ok);
        Stuck {
            code: refusal.code,
            name: refusal.name,
        }
    });
    Ok(settled(done, moved, owed, refused))
}

fn caught_up(ledger: &mut Ledger) -> Answer<()> {
    for _ in 0..2 {
        ledger.reproject().map_err(|e| {
            crate::refusal::blamed(
                channel::SYNC,
                "the store would not project after syncing",
                e,
            )
        })?;
        if !ledger.behind() {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "phone_test.rs"]
mod tests;
