use tisty_core::Op;
use tisty_core::witness::{self, Fact, channel};

use crate::trouble::last_ok_said;
use crate::{Answer, Desk, Refusal};
use tisty_core::api::syncing::moved;

#[derive(Clone, serde::Serialize)]
pub struct Stuck {
    pub code: &'static str,
    pub name: Option<String>,
}

pub fn held_apart(done: &Answer<Settled>) -> (&'static str, Option<String>) {
    match done {
        Ok(Settled {
            refused: Some(stuck),
            ..
        }) => (stuck.code, stuck.name.clone()),
        Ok(_) => ("", None),
        Err(refusal) => (refusal.code, refusal.name.clone()),
    }
}

/// How a round with the cloud ended stays written beside its mirror, so Settings can say it later.
pub fn noted(
    home: &std::path::Path,
    done: &Answer<Settled>,
    began: u64,
    now: jiff::Timestamp,
) -> Option<tisty_carrier::LastRound> {
    let at = now.as_second().unsigned_abs();
    let round = match done {
        Ok(settled) if settled.carried == "busy" => return None,
        Ok(Settled {
            refused: Some(stuck),
            ..
        }) => tisty_carrier::LastRound {
            at,
            code: stuck.code.into(),
            name: stuck.name.clone(),
            since: began,
            ..Default::default()
        },
        Ok(settled) => match &settled.deferred {
            Some(waiting) => tisty_carrier::LastRound {
                at,
                code: format!("deferred-{}", waiting.reason),
                left: waiting.left,
                names: waiting.names.clone(),
                cause: waiting.cause.map(Into::into),
                since: began,
                ..Default::default()
            },
            None => tisty_carrier::LastRound {
                at,
                code: "ok".into(),
                since: began,
                ..Default::default()
            },
        },
        Err(refused) => tisty_carrier::LastRound {
            at,
            code: refused.code.into(),
            name: refused.name.clone(),
            since: began,
            ..Default::default()
        },
    };
    Some(tisty_carrier::round_noted(home, &round))
}

pub fn stuck_after(
    why: Option<&Refusal>,
    was: &Option<tisty_core::config::Sync>,
    now: &Option<tisty_core::config::Sync>,
) -> Option<Stuck> {
    why.filter(|one| {
        !matches!(
            one.code,
            "noRemote" | "syncLater" | "cloudNotOffered" | "cloudSealingHere"
        ) && was == now
    })
    .map(|why| Stuck {
        code: why.code,
        name: why.name.clone(),
    })
}

/// Measured in release: a folder round over 65 000 events takes about 0.9 s; a cloud round waits on the network.
pub const SLOW_FOLDER: std::time::Duration = std::time::Duration::from_secs(10);
pub const SLOW_CLOUD: std::time::Duration = std::time::Duration::from_secs(60);

pub fn way_worded(way: tisty_carrier::Way) -> &'static str {
    match way {
        tisty_carrier::Way::Both => "both",
        tisty_carrier::Way::Push => "push",
        tisty_carrier::Way::Pull => "pull",
        tisty_carrier::Way::Again => "again",
    }
}

pub fn slow_carry(took: std::time::Duration, way: &'static str, to: &'static str) {
    let slow = if to == "cloud" {
        SLOW_CLOUD
    } else {
        SLOW_FOLDER
    };
    if took >= slow {
        witness::note(
            channel::SYNC,
            "a carry was slow",
            &[
                ("way", Fact::Word(way)),
                ("to", Fact::Word(to)),
                ("ms", Fact::Count(tisty_core::opened::coarse(took))),
            ],
        );
    }
}

/// Says in the log how a round went, and answers how many things it carried.
pub fn told(done: &tisty_carrier::Moved, moved: bool, last_ok: Option<jiff::Timestamp>) -> usize {
    let unsettled = done.undecided.len()
        + done.unreadable.len()
        + done.disowned.len()
        + done.unconfirmed.len()
        + done.waiting.len()
        + done.astray.len();
    let mut facts = vec![
        ("moved", Fact::Word(if moved { "yes" } else { "no" })),
        ("sent", Fact::Count(done.sent)),
        ("brought", Fact::Count(done.brought)),
        ("arrived", Fact::Count(done.arrived.len())),
        ("undecided", Fact::Count(done.undecided.len())),
        ("unreadable", Fact::Count(done.unreadable.len())),
        ("disowned", Fact::Count(done.disowned.len())),
        ("unconfirmed", Fact::Count(done.unconfirmed.len())),
        ("waiting", Fact::Count(done.waiting.len())),
        ("coming", Fact::Count(done.coming.len())),
        ("astray", Fact::Count(done.astray.len())),
        ("joined", Fact::Count(done.joined.len())),
    ];
    if let Some(deferred) = &done.deferred {
        facts.push(("deferred", Fact::Code(deferred.reason.code())));
        facts.push(("left", Fact::Count(deferred.left)));
    }
    if let Some(refused) = &done.refused {
        facts.push(("refused", Fact::Code(refused.code())));
    }
    let carried = done.sent + done.brought + done.arrived.len() + done.joined.len();
    let put_off = done
        .deferred
        .as_ref()
        .is_some_and(|one| one.reason != tisty_carrier::Reason::Unsent);
    if unsettled > 0 || put_off || done.refused.is_some() {
        facts.push(("last_ok", last_ok_said(last_ok)));
    }
    if unsettled > 0 {
        witness::warn(
            channel::SYNC,
            "a carry finished, and left work behind",
            &facts,
        );
    } else if carried > done.sent || moved {
        witness::note(channel::SYNC, "a carry finished", &facts);
    } else if put_off || done.refused.is_some() || done.deferred.is_some() {
        witness::standing(channel::SYNC, "a carry finished", &facts);
    } else if carried > 0 && done.deferred.is_none() {
        witness::standing(
            channel::SYNC,
            "a carry finished",
            &[("moved", Fact::Word("no")), ("only", Fact::Word("sent"))],
        );
    }
    for one in done
        .unreadable
        .iter()
        .chain(done.disowned.iter())
        .chain(done.astray.iter())
    {
        witness::warn(
            channel::SYNC,
            "a carry could not settle a document",
            &[("at", Fact::Id(one.clone()))],
        );
    }
    carried
}

pub fn settled(
    done: tisty_carrier::Moved,
    moved: bool,
    owed: bool,
    refused: Option<Stuck>,
) -> Settled {
    Settled {
        running: 0,
        carried: match (done.sent > 0, moved || done.brought > 0) {
            (true, true) => "both",
            (true, false) => "sent",
            (false, true) => "came",
            (false, false) => "same",
        },
        undecided: done.undecided.into_iter().map(|one| one.id).collect(),
        unreadable: done.unreadable,
        disowned: done.disowned,
        unconfirmed: done.unconfirmed,
        waiting: done.waiting,
        astray: done.astray,
        unprojected: done.unprojected,
        joined: done.joined,
        deferred: done.deferred.map(|deferred| Waiting {
            reason: match deferred.reason {
                tisty_carrier::Reason::Budget => "budget",
                tisty_carrier::Reason::Limit => "limit",
                tisty_carrier::Reason::Offline => "offline",
                tisty_carrier::Reason::Busy => "busy",
                tisty_carrier::Reason::Paused => "paused",
                tisty_carrier::Reason::Changed => "changed",
                tisty_carrier::Reason::Troubled => "troubled",
                tisty_carrier::Reason::Unsent => "unsent",
            },
            left: deferred.left,
            names: deferred.names,
            cause: deferred.cause.map(tisty_carrier::Cause::code),
            rounds: 0,
            since: 0,
        }),
        refused,
        adopted: false,
        owed,
    }
}

pub fn sealing_here(refusal: Refusal, ours: Option<bool>) -> Refusal {
    let code = match (refusal.code, ours) {
        ("cloudSealing", Some(false)) => "cloudSealingHere",
        ("cloudSealing", Some(true)) => "cloudSealingStopped",
        _ => return refusal,
    };
    Refusal { code, ..refusal }
}

// A round left for later or stopped that moved nothing did not sync, so the window does not say it just did.
pub fn synced_now(
    deferred: Option<&tisty_carrier::Deferred>,
    refused: bool,
    carried: usize,
    moved: bool,
) -> bool {
    carried > 0
        || moved
        || (!refused && deferred.is_none_or(|one| one.reason == tisty_carrier::Reason::Unsent))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settled {
    pub carried: &'static str,
    /// Seconds the round this one was turned away by has run.
    #[serde(skip_serializing_if = "is_zero")]
    pub running: u64,
    pub undecided: Vec<String>,
    pub unreadable: Vec<String>,
    pub disowned: Vec<String>,
    pub unconfirmed: Vec<String>,
    pub waiting: Vec<String>,
    pub astray: Vec<String>,
    pub unprojected: bool,
    pub joined: Vec<String>,
    pub deferred: Option<Waiting>,
    /// What stopped the round after part of it went through, said as a refusal would be.
    pub refused: Option<Stuck>,
    /// This machine held only what it starts with and took the place's history without asking.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub adopted: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub owed: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Waiting {
    pub reason: &'static str,
    pub left: usize,
    pub names: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<&'static str>,
    pub rounds: u32,
    pub since: u64,
}

fn is_zero(secs: &u64) -> bool {
    *secs == 0
}

/// The way a round asked by name sets out; anything else carries both ways.
pub fn way_of(asked: Option<&str>) -> tisty_carrier::Way {
    match asked {
        Some("push") => tisty_carrier::Way::Push,
        Some("pull") => tisty_carrier::Way::Pull,
        Some("again") => tisty_carrier::Way::Again,
        _ => tisty_carrier::Way::Both,
    }
}

/// Only a round the person asked for by name counts as theirs; any other is Tisty's own.
pub fn by_of(asked: Option<&str>) -> tisty_carrier::Consumer {
    match asked {
        Some("person") => tisty_carrier::Consumer::Person,
        _ => tisty_carrier::Consumer::Tisty,
    }
}

pub fn said_no_longer_held(desk: &mut impl Desk, let_go: &[String]) {
    if let_go.is_empty() {
        return;
    }
    let said_so = let_go
        .iter()
        .map(|at| Op::AttachLetGo { d: at.clone() })
        .collect();
    if let Err(e) = desk.commit_all(said_so) {
        witness::warn(
            channel::SYNC,
            "copies were let go of and the log was not told",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
}

#[cfg(test)]
#[path = "round_test.rs"]
mod tests;

/// A machine the person confirmed here moved away from this place, so this one stops instead of syncing alone.
pub fn heeded(
    said: Option<&str>,
    data: &std::path::Path,
    me: &tisty_core::DeviceId,
    place: &str,
) -> Option<Refusal> {
    let word = moved::heeded(said, data, me, place)?;
    Some(match tisty_core::config::bound(&word.to) {
        tisty_core::config::Bound::Cloud { provider, email } => {
            let shown = tisty_core::config::shown_of(provider);
            Refusal::about("movedToCloud", format!("{shown} · {email}"))
        }
        tisty_core::config::Bound::Folder(named) => Refusal::about("movedAway", named.to_string()),
        tisty_core::config::Bound::Alone => Refusal::of("movedAlone"),
    })
}

pub fn went_back_on(
    restored: Option<&std::path::Path>,
    theirs: impl FnOnce() -> Option<String>,
) -> bool {
    restored.is_some_and(|store| {
        theirs().is_some_and(|theirs| {
            tisty_core::store::peek_identity(store).is_some_and(|ours| ours.trim() == theirs.trim())
        })
    })
}
