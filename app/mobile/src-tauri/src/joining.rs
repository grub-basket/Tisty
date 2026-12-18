use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tisty_carrier::Secrets;
use tisty_core::config::{CloudAt, GOOGLE, ONEDRIVE, Sync, WEBDAV};
use tisty_core::witness::{self, Fact, channel};
use tisty_session::Desk;
use tisty_session::knock::{self, Door};
use tisty_share_proto::cloud::CloudKey;
use tisty_share_proto::handing::{Ask, OneUse};
use tisty_share_proto::invite::Invite;

use crate::consenting::{self, OTHER_ACCOUNT};
use crate::holding::{Phone, Unsaved};
use crate::reaching;
use tisty_core::api::syncing::vouched;

// The computer spends its invite on the first good ask, so an answer later than this will not come.
const WAITED_AT_MOST: Duration = Duration::from_secs(10 * 60);
// A cloud that lists late could miss an ask just put up: only one missing past this was taken down.
const SETTLED_AFTER: Duration = Duration::from_secs(15);

#[derive(serde::Serialize)]
pub struct Scanned {
    pub provider: String,
    pub email: String,
    pub until: i64,
    pub name: String,
    /// False when this build has no client for the cloud the code names, so its button says so.
    pub offered: bool,
    /// False when the phone lacks what that cloud's sign-in needs: Google Play services, for Drive.
    pub ready: bool,
}

pub struct Joining {
    invite: Invite,
    at: CloudAt,
    ask: Ask,
    one_use: OneUse,
    door: Door,
    // The password lives only here until the computer lets this phone in.
    held: Arc<dyn Secrets>,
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

fn place_of(invite: &Invite) -> Result<(Option<tisty_webdav::DavAt>, CloudAt), String> {
    match invite.provider.as_str() {
        WEBDAV => {
            let dav =
                tisty_webdav::DavAt::of_account(&invite.account).map_err(|e| format!("{e:?}"))?;
            // Shown from the address the password goes to, never from the code's own word for it.
            let at = CloudAt {
                provider: WEBDAV.to_string(),
                account: dav.account(),
                email: dav.shown(),
            };
            Ok((Some(dav), at))
        }
        // The provider's own page takes the password, and the account it signs in to must be the code's.
        GOOGLE | ONEDRIVE => Ok((
            None,
            CloudAt {
                provider: invite.provider.clone(),
                account: invite.account.clone(),
                email: invite.email.clone(),
            },
        )),
        other => Err(format!("the phone does not reach {other}")),
    }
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
        let name =
            self.with(|ledger| Ok(knock::name_of(ledger.state(), &ledger.config().device_id)))?;
        let scanned = Scanned {
            provider: invite.provider.clone(),
            email: at.email.clone(),
            until: invite.until,
            name,
            offered: consenting::offers(&at.provider),
            ready: consenting::ready(&at.provider),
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

    fn scanned_now(&self) -> Result<Invite, String> {
        let invite = self
            .pending()
            .scanned
            .clone()
            .ok_or("scan the computer's code first")?;
        if invite.until < now() {
            return Err("this code has expired: show another on the computer".to_string());
        }
        Ok(invite)
    }

    pub fn join(&self, password: &str) -> Result<(), String> {
        let _alone = self.alone();
        let invite = self.scanned_now()?;
        let (Some(dav), at) = place_of(&invite)? else {
            return Err(format!("{} signs in on its own page", invite.provider));
        };
        self.already(&at)?;
        let paths = self.with(|ledger| Ok(ledger.paths().clone()))?;
        crate::platform::reach_ready()?;
        let held: Arc<dyn Secrets> = Arc::new(Unsaved::holding(password));
        crate::holding::tried(&paths, &at, dav, Arc::clone(&held))?;
        self.knocked(invite, at, held)
    }

    /// Signs in on the provider's page first, with no lock held, so a cancel lets go of the browser at once.
    pub fn join_signed(&self) -> Result<(), String> {
        let invite = self.scanned_now()?;
        let (None, at) = place_of(&invite)? else {
            return Err("a WebDAV code asks for its password".to_string());
        };
        self.already(&at)?;
        let aside = self.with(|ledger| Ok(ledger.paths().cache().to_path_buf()))?;
        crate::platform::reach_ready()?;
        let signed = consenting::signed_in(&self.consenting, &at.provider, &aside)?;
        if signed.at.account != at.account {
            return Err(format!("{OTHER_ACCOUNT}: {}", at.email));
        }
        let _alone = self.alone();
        // A cancel or a newer code while the browser was open leaves this grant with nothing to ask for.
        if self.scanned_now().ok().as_ref() != Some(&invite) {
            return Err(consenting::DROPPED.to_string());
        }
        self.knocked(invite, signed.at, signed.held)
    }

    fn knocked(&self, invite: Invite, at: CloudAt, held: Arc<dyn Secrets>) -> Result<(), String> {
        let paths = self.with(|ledger| Ok(ledger.paths().clone()))?;
        let (door, name) = self.with(|ledger| {
            let door = reaching::door(
                &paths,
                ledger.config(),
                &at,
                &invite.cloud,
                Arc::clone(&held),
            )?;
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
            held,
            asked: Instant::now(),
        });
        Ok(())
    }

    /// Only this phone's own ask comes down: the cloud keeps it under this phone's id alone.
    pub fn stop_joining(&self) {
        self.consenting.let_go();
        let _alone = self.alone();
        let was = {
            let mut pending = self.pending();
            pending.scanned = None;
            pending.joining.take()
        };
        if let Some(was) = was {
            knock::taken(&was.door);
        }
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
                if joining.asked.elapsed() > SETTLED_AFTER
                    && knock::turned_away(&joining.door).unwrap_or(false)
                {
                    knock::taken(&joining.door);
                    return Err(
                        "the computer turned this code away: show another code and scan it"
                            .to_string(),
                    );
                }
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
        let password = joining
            .held
            .read(reaching::KEPT_AS)
            .ok()
            .flatten()
            .ok_or("what lets this phone in went missing while the computer answered")?;
        self.with(|ledger| {
            let paths = ledger.paths().clone();
            reaching::keep_key(&paths, &cloud, key)?;
            let tokens = reaching::tokens_of(&paths, &joining.at).map_err(|e| format!("{e:?}"))?;
            password_kept_with(&*tokens, &password, || {
                let config = ledger.config_mut();
                let was = (config.sync.clone(), config.key_handed.clone());
                config.sync = Some(Sync::Cloud(joining.at.clone()));
                config.key_handed = Some(cloud.clone());
                if let Err(why) = config.save(&paths) {
                    (config.sync, config.key_handed) = was;
                    return Err(why.to_string());
                }
                Ok(())
            })?;
            trusted_giver(&paths, &joining.invite);
            Ok(())
        })
    }
}

// A join that falls through after the password went in puts back the one kept before, if any.
fn password_kept_with(
    tokens: &dyn Secrets,
    password: &str,
    then: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let before = tokens
        .read(reaching::KEPT_AS)
        .map_err(|e| format!("{e:?}"))?;
    tokens
        .write(reaching::KEPT_AS, password)
        .map_err(|e| format!("{e:?}"))?;
    let done = then();
    if done.is_err() {
        let put_back = match before {
            Some(before) => tokens.write(reaching::KEPT_AS, &before),
            None => tokens.forget(reaching::KEPT_AS),
        };
        if let Err(why) = put_back {
            witness::warn(
                channel::CLOUD,
                "a join fell through and the password kept before it did not come back",
                &[("why", Fact::Code(why.code()))],
            );
        }
    }
    done
}

// The code was read off the computer's own screen, so its key is the one that machine signs with.
fn trusted_giver(paths: &tisty_core::Paths, invite: &Invite) {
    let Some(giver) = invite.giver() else {
        return;
    };
    let by = tisty_core::DeviceId(invite.by.clone());
    let shown = tisty_core::signing::shown_of(&giver);
    if !vouched::confirm(paths.data(), &by, &shown) {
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
