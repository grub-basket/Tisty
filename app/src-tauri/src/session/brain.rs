use std::time::{Duration, Instant};

use tisty_core::Paths;
use tisty_core::api::links::links::{self, Refreshed, Round};
use tisty_core::witness::{self, channel};

use crate::herald::Nudge;
use crate::platform::{CommandReach, Current, Lifecycle};
use tisty_core::api::syncing::stirring;

const EVERY: Duration = Duration::from_secs(30);
const LISTENS: Duration = Duration::from_secs(1);
// Typing writes about once a second, and each round reads the whole state again.
const SETTLES: Duration = Duration::from_secs(5);
const WEIGHS_EVERY: Duration = Duration::from_secs(30);
const DICTIONARY: &str = "resources/brain/dictionary.tsv";

pub(super) fn keep(paths: Paths, nudge: Nudge, moved: Nudge) {
    let weighing = paths.clone();
    std::thread::spawn(move || weigh(&weighing));
    std::thread::spawn(move || {
        let mut heard = stirring::rung(&paths);
        let mut written = false;
        let mut last = Instant::now();
        kept(&paths, Round::Starting, &moved);
        loop {
            std::thread::sleep(LISTENS);
            let bell = stirring::rung(&paths);
            written |= nudge.taken() || bell != heard;
            heard = bell;
            if let Some(round) = due(written, last.elapsed()) {
                kept(&paths, round, &moved);
                written = false;
                last = Instant::now();
            }
        }
    });
}

fn due(written: bool, since: Duration) -> Option<Round> {
    match (written, since) {
        (true, since) if since >= SETTLES => Some(Round::Nudged),
        (_, since) if since >= EVERY => Some(Round::Looking),
        _ => None,
    }
}

fn kept(paths: &Paths, round: Round, moved: &Nudge) {
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        links::kept_up(paths, round)
    }));
    match done {
        Ok(Some(Refreshed::Moved { .. })) => moved.give(),
        Ok(_) => {}
        Err(_) => witness::error(channel::BRAIN, "the brain could not be kept up", &[]),
    }
}

fn weigh(paths: &Paths) {
    Current.lowered();
    let mut weighing = links::Weighing::default();
    let dictionary = std::env::current_exe()
        .ok()
        .map(|exe| Current.resource(&exe, DICTIONARY));
    loop {
        std::thread::sleep(WEIGHS_EVERY);
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            weighing.kept(paths, dictionary.as_deref())
        }));
        if done.is_err() {
            witness::error(
                channel::BRAIN,
                "the brain could not weigh what is alike",
                &[],
            );
        }
    }
}

#[cfg(test)]
#[path = "brain_test.rs"]
mod tests;
