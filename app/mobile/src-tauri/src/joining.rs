use std::sync::{MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tisty_core::config::{CloudAt, Sync, WEBDAV};
use tisty_core::witness::{self, Fact, channel};
use tisty_session::Desk;
use tisty_session::knock::{self, Door};
use tisty_share_proto::cloud::CloudKey;
use tisty_share_proto::handing::{Ask, OneUse};
use tisty_share_proto::invite::Invite;

use crate::holding::Phone;
use crate::reaching;

// The computer spends its invite on the first good ask, so an answer later than this will not come.
const WAITED_AT_MOST: Duration = Duration::from_secs(10 * 60);

#[derive(serde::Serialize)]
pub struct Scanned {
    pub provider: String,
    pub email: String,
    pub until: i64,
}

pub struct Joining {
    invite: Invite,
    at: CloudAt,
    ask: Ask,
    one_use: OneUse,
    door: Door,
    asked: Instant,
}

#[derive(Default)]
pub struct Pending {
    scanned: Option<Invite>,
    joining: Option<Joining>,
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

fn place_of(invite: &Invite) -> Result<(tisty_webdav::DavAt, CloudAt), String> {
    if invite.provider != WEBDAV {
        return Err(format!("the phone does not reach {} yet", invite.provider));
    }
    let dav = tisty_webdav::DavAt::of_account(&invite.account).map_err(|e| format!("{e:?}"))?;
    // Shown from the address the password goes to, never from the code's own word for it.
    let at = CloudAt {
        provider: WEBDAV.to_string(),
        account: dav.account(),
        email: dav.shown(),
    };
    Ok((dav, at))
}

impl Phone {
    fn pending(&self) -> MutexGuard<'_, Pending> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Only where the code leads is shown, so the person sees whose server the password would go to.
    pub fn scan(&self, said: &str) -> Result<Scanned, String> {
        let invite = Invite::read(said).ok_or("this is not a Tisty code to join with")?;
        if invite.until < now() {
            return Err("this code has expired: show another on the computer".to_string());
        }
        let (_, at) = place_of(&invite)?;
        self.already(&at)?;
        let scanned = Scanned {
            provider: invite.provider.clone(),
            email: at.email.clone(),
            until: invite.until,
        };
        self.pending().scanned = Some(invite);
        Ok(scanned)
    }

    fn already(&self, at: &CloudAt) -> Result<(), String> {
        self.with(
            |ledger| match tisty_carrier::cloud_of(ledger.config().sync.as_ref()) {
                Some(was) if !was.same_account(at) => {
                    Err("this phone already syncs with another cloud".to_string())
                }
                _ => Ok(()),
            },
        )
    }

    pub fn join(&self, password: &str) -> Result<(), String> {
        let _alone = self.alone();
        let invite = self
            .pending()
            .scanned
            .clone()
            .ok_or("scan the computer's code first")?;
        if invite.until < now() {
            return Err("this code has expired: show another on the computer".to_string());
        }
        let (dav, at) = place_of(&invite)?;
        self.already(&at)?;
        let paths = self.with(|ledger| Ok(ledger.paths().clone()))?;
        crate::platform::reach_ready()?;
        self.kept_once_tried(&paths, &at, dav, password)?;
        let (door, name) = self.with(|ledger| {
            let door = reaching::door(&paths, ledger.config(), &at, &invite.cloud)?;
            let name = knock::name_of(ledger.state(), &ledger.config().device_id);
            Ok((door, name))
        })?;
        if let Some(was) = self.pending().joining.take() {
            knock::taken(&was.door);
        }
        let (ask, one_use) =
            knock::ask_invited(&door, &name, now(), &invite).map_err(|e| format!("{e:?}"))?;
        let mut pending = self.pending();
        pending.scanned = None;
        pending.joining = Some(Joining {
            invite,
            at,
            ask,
            one_use,
            door,
            asked: Instant::now(),
        });
        Ok(())
    }

    /// True once the key came and is kept; false while the computer has not answered yet.
    pub fn joined(&self) -> Result<bool, String> {
        let _alone = self.alone();
        let Some(joining) = self.pending().joining.take() else {
            return Err("this phone is not asking to join".to_string());
        };
        if joining.asked.elapsed() > WAITED_AT_MOST {
            knock::taken(&joining.door);
            return Err("the computer never answered: show another code and scan it".to_string());
        }
        let judged = knock::judged_invited(
            &joining.door,
            &joining.ask,
            &joining.one_use,
            &joining.invite,
        );
        let key = match judged {
            Ok(Some(key)) => key,
            Ok(None) => {
                self.pending().joining = Some(joining);
                return Ok(false);
            }
            Err(why) => {
                let said = format!("{why:?}");
                self.pending().joining = Some(joining);
                return Err(said);
            }
        };
        // The computer spent its code on this ask, so a key that came and could not be kept is fetched again.
        if let Err(why) = self.kept_handed(&joining, &key) {
            self.pending().joining = Some(joining);
            return Err(why);
        }
        knock::taken(&joining.door);
        Ok(true)
    }

    fn kept_handed(&self, joining: &Joining, key: &CloudKey) -> Result<(), String> {
        self.already(&joining.at)?;
        let cloud = joining.door.cloud.clone();
        self.with(|ledger| {
            let paths = ledger.paths().clone();
            reaching::keep_key(&paths, &cloud, key)?;
            ledger.config_mut().sync = Some(Sync::Cloud(joining.at.clone()));
            ledger.config_mut().key_handed = Some(cloud.clone());
            ledger.config().save(&paths).map_err(|e| e.to_string())?;
            trusted_giver(&paths, &joining.invite);
            Ok(())
        })
    }
}

// The code was read off the computer's own screen, so its key is the one that machine signs with.
fn trusted_giver(paths: &tisty_core::Paths, invite: &Invite) {
    let Some(giver) = invite.giver() else {
        return;
    };
    let by = tisty_core::DeviceId(invite.by.clone());
    let shown = tisty_core::signing::shown_of(&giver);
    if !tisty_core::vouched::confirm(paths.data(), &by, &shown) {
        witness::warn(
            channel::CLOUD,
            "the computer that let this phone in signs with a key other than the one already trusted for it",
            &[("at", Fact::Id(invite.by.clone()))],
        );
    }
}

#[cfg(test)]
#[path = "joining_test.rs"]
mod tests;
