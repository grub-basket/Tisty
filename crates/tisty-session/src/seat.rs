use tisty_core::Op;
use tisty_core::witness::{self, Fact, channel};

use crate::Desk;

pub fn settled(desk: &mut impl Desk, told: Vec<Op>) {
    if told.is_empty() {
        return;
    }
    let many = told.len();
    if let Err(e) = desk.commit_all(told) {
        witness::warn(
            channel::SYNC,
            "where a document's pages sit could not be settled",
            &[("why", Fact::Why(e.to_string()))],
        );
        return;
    }
    witness::note(
        channel::SYNC,
        "a document that arrived names its pages in another order, and now the log agrees",
        &[("count", Fact::Count(many))],
    );
}

pub fn say_its_version(desk: &mut impl Desk) -> tisty_core::Result<()> {
    let who = desk.config().device_id.clone();
    match desk.state().runs_to_say(&who, tisty_core::VERSION) {
        Some(op) => desk.commit(op),
        None => Ok(()),
    }
}

pub fn take_a_seat(desk: &mut impl Desk) -> tisty_core::Result<()> {
    let who = desk.config().device_id.clone();
    let shown = tisty_core::signing::mine(desk.paths(), &who)
        .as_ref()
        .map(tisty_core::signing::shown);
    if let Some(shown) = &shown {
        tisty_core::vouched::confirm(desk.paths().data(), &who, shown);
        if tisty_core::vouched::confirmed(desk.paths().data(), &who)
            .is_some_and(|stood| &stood.key != shown)
        {
            witness::warn(
                channel::STORE,
                "this machine signs with a key other than the one it answered for, so the others will turn its history away",
                &[("at", Fact::Id(who.0.clone()))],
            );
        }
    }
    let starting = shown.is_some() && !desk.state().keys.contains_key(&who);
    if starting {
        tisty_core::vouched::confirm_each(desk.paths().data(), &desk.state().keys);
    }
    if desk.state().devices.contains(&who) {
        if let Some(shown) = shown.filter(|_| starting) {
            desk.commit(Op::DeviceKey {
                d: who.clone(),
                p: shown,
            })?;
        }
    } else if let Some(shown) = shown {
        desk.commit(Op::DeviceJoin {
            d: who.clone(),
            k: Some(tisty_core::DeviceKind::Machine),
            p: Some(shown),
        })?;
    } else {
        witness::warn(
            channel::STORE,
            "this machine has no key to say yet, so it takes its seat on a later sync",
            &[],
        );
    }
    say_name(desk)
}

pub fn say_name(desk: &mut impl Desk) -> tisty_core::Result<()> {
    let who = desk.config().device_id.clone();
    let now = tisty_core::called::chosen(desk.config().called.as_deref());
    let now = tisty_core::called::or_nicknamed(&who, now);
    match tisty_core::called::told(desk.state(), &who, Some(now)) {
        Some(named) => desk.commit(named),
        None => Ok(()),
    }
}

#[cfg(test)]
#[path = "seat_test.rs"]
mod tests;
