use std::sync::Arc;

use tisty_carrier::{Hitch, Remote, knock};
use tisty_core::event::DeviceId;
use tisty_core::witness::{self, Fact, channel};
use tisty_core::{Config, Paths, State};
use tisty_share_proto::cloud::CloudKey;
use tisty_share_proto::handing::{Ask, Handed, OneUse, SigningKey};
use tisty_share_proto::invite::Invite;

use crate::Refusal;

/// A sealed cloud as the machine that asks for its key sees it.
pub struct Door {
    pub paths: Paths,
    pub device: DeviceId,
    pub cloud: String,
    pub plain: Arc<dyn Remote>,
    pub home: std::path::PathBuf,
}

/// Told apart from what stood in the way on this computer, so a door shut for good is never read as one to try later.
#[derive(Debug)]
pub enum Unreached {
    Cloud(Hitch),
    Here(String),
}

impl From<Hitch> for Unreached {
    fn from(hitch: Hitch) -> Self {
        Self::Cloud(hitch)
    }
}

impl From<String> for Unreached {
    fn from(why: String) -> Self {
        Self::Here(why)
    }
}

impl From<&str> for Unreached {
    fn from(why: &str) -> Self {
        Self::Here(why.to_string())
    }
}

impl std::fmt::Display for Unreached {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cloud(hitch) => f.write_str(hitch.code()),
            Self::Here(why) => f.write_str(why),
        }
    }
}

impl Unreached {
    pub fn refused(self, otherwise: &'static str) -> Refusal {
        match self {
            Self::Cloud(Hitch::Lost) => Refusal::of("cloudLost"),
            Self::Cloud(Hitch::Elsewhere { found }) => Refusal::about("cloudElsewhere", found),
            _ => Refusal::of(otherwise),
        }
    }
}

pub fn signer(door: &Door) -> Result<SigningKey, String> {
    tisty_core::signing::mine(&door.paths, &door.device)
        .ok_or_else(|| "this machine has no signing key".to_string())
}

pub fn name_of(state: &State, device: &DeviceId) -> String {
    state
        .named
        .get(device)
        .map(|one| one.name.clone())
        .unwrap_or_else(|| tisty_core::config::nicknamed(&device.0))
}

/// The one-use key stays with the caller only: a restart asks again rather than leaving a secret on disk.
pub fn ask(door: &Door, name: &str, now: i64) -> Result<(Ask, OneUse), Unreached> {
    let one_use = OneUse::minted().ok_or("no randomness for a one-use key")?;
    let ask = Ask::signed(
        &door.device.0,
        name,
        &signer(door)?,
        &one_use,
        &door.cloud,
        now,
    );
    knock::knocked(&*door.plain, &door.home, &ask)?;
    Ok((ask, one_use))
}

pub fn ask_invited(
    door: &Door,
    name: &str,
    now: i64,
    invite: &Invite,
) -> Result<(Ask, OneUse), Unreached> {
    if invite.cloud != door.cloud {
        return Err("the invite is for another cloud".into());
    }
    let one_use = OneUse::minted().ok_or("no randomness for a one-use key")?;
    let mut ask = Ask::signed(
        &door.device.0,
        name,
        &signer(door)?,
        &one_use,
        &door.cloud,
        now,
    );
    invite.prove(&mut ask);
    knock::knocked(&*door.plain, &door.home, &ask)?;
    Ok((ask, one_use))
}

pub fn judged_invited(
    door: &Door,
    ask: &Ask,
    one_use: &OneUse,
    invite: &Invite,
) -> Result<Option<CloudKey>, Unreached> {
    let judged = judged(door, ask, one_use, |answer| {
        Some(invite.answered_by(answer, ask))
    })?;
    match judged {
        Some(key) if !invite.opened_by(&key) => {
            knock::unanswered(&*door.plain, &door.home, &door.device.0)?;
            Ok(None)
        }
        judged => Ok(judged),
    }
}

/// Taken down up there with no answer: the computer turned this ask away, and none will come.
pub fn turned_away(door: &Door) -> Result<bool, Hitch> {
    Ok(knock::ask_of(&*door.plain, &door.home, &door.device.0)?.is_none())
}

pub fn opens(door: &Door, key: &CloudKey) -> Result<bool, Hitch> {
    knock::opens(&*door.plain, &door.home, key, &door.cloud)
}

/// `vouches` answers `None` while the person has not yet said whom to trust, and the answer waits.
pub fn judged(
    door: &Door,
    ask: &Ask,
    one_use: &OneUse,
    vouches: impl FnOnce(&Handed) -> Option<bool>,
) -> Result<Option<CloudKey>, Unreached> {
    let Some(answer) = knock::answered(&*door.plain, &door.home, &door.device.0)? else {
        return Ok(None);
    };
    let Some(vouched) = vouches(&answer) else {
        return Ok(None);
    };
    let opened = answer.opened(ask, one_use).filter(|_| vouched);
    let opened = match opened {
        Some(key) => opens(door, &key)?.then_some(key),
        None => None,
    };
    if opened.is_none() {
        // An answer that does not open, stale or forged, would keep every machine from answering again.
        knock::unanswered(&*door.plain, &door.home, &door.device.0)?;
    }
    Ok(opened)
}

/// The ask comes down once its key is kept; one left up there is taken away on the next round.
pub fn taken(door: &Door) {
    if let Err(why) = knock::withdrawn(&*door.plain, &door.home, &door.device.0) {
        witness::note(
            channel::CLOUD,
            "the cloud's key came, and the ask for it stays up there until the next round",
            &[("why", Fact::Code(why.code()))],
        );
    }
}

pub fn seated(state: &State, device: &str) -> bool {
    let device = DeviceId(device.to_string());
    state.devices.contains(&device) && !state.assistants.contains(&device)
}

// The mark sits with the provider, who could seal a mark of its own, so only a machine the log knows may hand a key.
pub fn from_ours(state: &State, answer: &Handed) -> bool {
    seated(state, &answer.by)
        && answer.giver().is_some_and(|key| {
            state.keys.get(&DeviceId(answer.by.clone()))
                == Some(&tisty_core::signing::shown_of(&key))
        })
}

pub fn ours_vouched(state: &State, config: &Config, answer: &Handed, ask: &Ask) -> bool {
    let persons = &state.persons;
    matches!(
        answer.vouched_for(ask, &persons.revocations),
        tisty_share_proto::identity::Verdict::Holds { person, .. }
            if persons.names(&person, &config.device_id)
    )
}

#[cfg(test)]
#[path = "knock_test.rs"]
mod tests;
