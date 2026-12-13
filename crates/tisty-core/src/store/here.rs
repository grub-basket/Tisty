use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use crate::event::{DeviceId, Event};

fn written() -> &'static Mutex<HashSet<(String, jiff::Timestamp)>> {
    static WRITTEN: OnceLock<Mutex<HashSet<(String, jiff::Timestamp)>>> = OnceLock::new();
    WRITTEN.get_or_init(|| Mutex::new(HashSet::new()))
}

pub(super) fn keep(event: &Event) {
    if let Ok(mut all) = written().lock() {
        all.insert((event.device.0.clone(), event.timestamp));
    }
}

/// Whether this process, one agent's connection, wrote what its machine stamped at `at`.
pub fn written_here(by: &DeviceId, at: jiff::Timestamp) -> bool {
    written()
        .lock()
        .is_ok_and(|all| all.contains(&(by.0.clone(), at)))
}

#[doc(hidden)]
pub fn as_if_written_here(event: &Event) {
    keep(event);
}
