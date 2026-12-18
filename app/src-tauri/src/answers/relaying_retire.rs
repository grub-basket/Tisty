use jiff::Timestamp;
use tisty_core::api::tasks::relay::record;

use crate::Session;

// Compiled with or without the `relay` feature: a build that sent a record still clears it when the store is joined or restored.
pub(crate) fn device(session: &Session) -> String {
    session.config.device_id.0.clone()
}

pub(crate) fn retire(session: &Session) -> bool {
    let device = device(session);
    let now = Timestamp::now();
    let standing = record::own(&session.paths, &device, now).is_some_and(|one| !one.is_tombstone());
    record::forget_locals(session.paths.cache());
    standing && record::lay_down(&session.paths, &device, None, now)
}

#[cfg(test)]
#[path = "relaying_retire_test.rs"]
mod tests;
