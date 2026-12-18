use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tisty_carrier::{Hitch, Reached, Secrets, Tokens, Way};
use tisty_core::config::{CloudAt, Config, Sync, WEBDAV};
use tisty_core::witness;
use tisty_core::{Paths, State};
use tisty_session::round::Settled;
use tisty_session::{Desk, Ledger, Refusal, phone};

use crate::consenting::Consenting;
use crate::joining::Pending;
use crate::reaching;
use tisty_core::api::syncing::vouched;

pub struct Phone {
    held: Mutex<Option<Ledger>>,
    rounding: Mutex<()>,
    pub(crate) pending: Mutex<Pending>,
    pub(crate) consenting: Consenting,
}

#[derive(serde::Serialize)]
pub struct Standing {
    pub device: String,
    pub cloud: Option<String>,
    pub synced_at: Option<jiff::Timestamp>,
    pub tasks: usize,
    pub docs: usize,
}

#[derive(serde::Serialize)]
pub struct Doc {
    pub id: String,
    pub title: Option<String>,
}

// The password is tried before it is kept, so a wrong one never takes the place of one that works.
pub(crate) struct Unsaved(Mutex<BTreeMap<String, String>>);

impl Unsaved {
    pub(crate) fn holding(password: &str) -> Self {
        Self(Mutex::new(BTreeMap::from([(
            reaching::KEPT_AS.to_string(),
            password.to_string(),
        )])))
    }

    fn held(&self) -> MutexGuard<'_, BTreeMap<String, String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Secrets for Unsaved {
    fn read(&self, key: &str) -> Result<Option<String>, Hitch> {
        Ok(self.held().get(key).cloned())
    }

    fn write(&self, key: &str, value: &str) -> Result<(), Hitch> {
        self.held().insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn forget(&self, key: &str) -> Result<(), Hitch> {
        self.held().remove(key);
        Ok(())
    }
}

/// The server took the password and refuses a write over another copy; nothing is kept on the phone yet.
pub(crate) fn tried(
    paths: &Paths,
    at: &CloudAt,
    dav: tisty_webdav::DavAt,
    held: Arc<dyn Secrets>,
) -> Result<(), String> {
    let trying = Tokens::new(
        held,
        Arc::new(tisty_webdav::Password),
        reaching::KEPT_AS,
        reaching::home_of(paths, at),
    );
    let guards = tisty_carrier::off::away(|| {
        tisty_webdav::WebDav::new(Arc::new(trying), dav)?.guards_writes()
    });
    if !matches!(guards, Ok(true)) {
        return Err(format!("the server does not guard its writes: {guards:?}"));
    }
    Ok(())
}

fn said(refusal: Refusal) -> String {
    match refusal.name {
        Some(name) => format!("{}: {name}", refusal.code),
        None => refusal.code.to_string(),
    }
}

fn opened() -> Result<Ledger, String> {
    let folders = crate::platform::folders()?;
    let paths = Paths::new(folders.files.join("data"), folders.files.join("config"));
    witness::opens(&paths, witness::mark::WINDOW);
    let ledger = Ledger::open(paths).map_err(|e| e.to_string())?;
    // A store held open without its signing key would write history the other machines disown.
    tisty_core::signing::mine(ledger.paths(), &ledger.config().device_id)
        .ok_or("this phone's signing key did not open")?;
    Ok(ledger)
}

// The log's word wins; before it names the cloud, the key a computer handed this phone opens it.
pub(crate) fn sealed_of(
    state: &State,
    config: &Config,
    paths: &Paths,
) -> Result<Option<(String, String)>, String> {
    if let Some((cloud, named)) = state.sealed_cloud() {
        return Ok(Some((cloud.to_string(), named.to_string())));
    }
    let Some(cloud) = config.key_handed.as_deref() else {
        return Ok(None);
    };
    let key = reaching::kept_key(paths, cloud)
        .ok_or("the key a computer handed this phone is no longer kept here")?;
    Ok(Some((cloud.to_string(), key.named_for(cloud))))
}

impl Phone {
    pub fn new() -> Self {
        Self {
            held: Mutex::new(None),
            rounding: Mutex::new(()),
            pending: Mutex::new(Pending::default()),
            consenting: Consenting::default(),
        }
    }

    pub(crate) fn alone(&self) -> MutexGuard<'_, ()> {
        self.rounding.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ledger(&self) -> Result<MutexGuard<'_, Option<Ledger>>, String> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if held.is_none() {
            *held = Some(opened()?);
        }
        Ok(held)
    }

    pub(crate) fn with<T>(
        &self,
        then: impl FnOnce(&mut Ledger) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut held = self.ledger()?;
        match held.as_mut() {
            Some(ledger) => then(ledger),
            None => Err("the store did not open".to_string()),
        }
    }

    pub fn standing(&self) -> Result<Standing, String> {
        self.with(|ledger| {
            let config = ledger.config();
            Ok(Standing {
                device: config.device_id.0.clone(),
                cloud: tisty_carrier::cloud_of(config.sync.as_ref()).map(|at| at.email.clone()),
                synced_at: config.synced_at,
                tasks: ledger.state().tasks.len(),
                docs: ledger.state().docs.len(),
            })
        })
    }

    /// Kept only once the server took the password and showed it refuses a write over another copy.
    pub fn connect(&self, address: &str, user: &str, password: &str) -> Result<String, String> {
        let _alone = self.alone();
        let dav = tisty_webdav::DavAt::under(address, user).map_err(|e| format!("{e:?}"))?;
        let at = CloudAt {
            provider: WEBDAV.to_string(),
            account: dav.account(),
            email: dav.shown(),
        };
        let paths =
            self.with(
                |ledger| match tisty_carrier::cloud_of(ledger.config().sync.as_ref()) {
                    Some(was) if !was.same_account(&at) => {
                        Err("this phone already syncs with another cloud".to_string())
                    }
                    _ => Ok(ledger.paths().clone()),
                },
            )?;
        crate::platform::reach_ready()?;
        self.kept_once_tried(&paths, &at, dav, password)?;
        self.with(|ledger| {
            ledger.config_mut().sync = Some(Sync::Cloud(at.clone()));
            ledger.config().save(&paths).map_err(|e| e.to_string())?;
            Ok(at.email.clone())
        })
    }

    pub(crate) fn kept_once_tried(
        &self,
        paths: &Paths,
        at: &CloudAt,
        dav: tisty_webdav::DavAt,
        password: &str,
    ) -> Result<(), String> {
        tried(paths, at, dav, Arc::new(Unsaved::holding(password)))?;
        reaching::tokens_of(paths, at)
            .and_then(|kept| kept.write(reaching::KEPT_AS, password))
            .map_err(|e| format!("{e:?}"))
    }

    pub fn round(&self) -> Result<Settled, String> {
        let _alone = self.alone();
        crate::platform::reach_ready()?;
        let (setting, home) = self.with(|ledger| {
            let paths = ledger.paths().clone();
            let at = tisty_carrier::cloud_of(ledger.config().sync.as_ref())
                .cloned()
                .ok_or("this phone has no cloud yet")?;
            let sealed = sealed_of(ledger.state(), ledger.config(), &paths)?;
            let carrier = reaching::carrier(
                &paths,
                &at,
                sealed
                    .as_ref()
                    .map(|(cloud, named)| (cloud.as_str(), named.as_str())),
            )?;
            let setting = phone::Setting::of(ledger, carrier).map_err(said)?;
            Ok((setting, reaching::home_of(&paths, &at)))
        })?;
        let began = jiff::Timestamp::now();
        log::info!("round began");
        let mut heard = 0_u64;
        let carried = setting.carry(Way::Both, &mut |reached: Reached| {
            heard += 1;
            log::info!("round {heard} {reached:?}");
        });
        match &carried.done {
            Ok(moved) => log::info!(
                "round carried: sent {} brought {} kept {}",
                moved.sent,
                moved.brought,
                carried.kept.len()
            ),
            Err(trouble) => log::warn!("round stopped while carrying: {trouble:?}"),
        }
        let done = self.with(|ledger| {
            Ok(phone::after(
                ledger,
                &setting,
                carried,
                jiff::Timestamp::now(),
            ))
        })?;
        let began_at = began.as_second().unsigned_abs();
        tisty_session::round::noted(&home, &done, began_at, jiff::Timestamp::now());
        let done = done.map_err(said);
        match &done {
            Ok(settled) => log::info!("round ended: {}", settled.carried),
            Err(why) => log::warn!("round ended refused: {why}"),
        }
        self.with(|ledger| {
            log::info!(
                "round holds {} tasks and {} documents",
                ledger.state().tasks.len(),
                ledger.state().docs.len()
            );
            Ok(())
        })?;
        done
    }

    #[cfg(debug_assertions)]
    pub fn trust_every_machine(&self) -> Result<usize, String> {
        self.with(|ledger| {
            Ok(vouched::confirm_each(
                ledger.paths().data(),
                &ledger.state().keys,
            ))
        })
    }

    pub fn task_titles(&self) -> Result<Vec<String>, String> {
        self.with(|ledger| {
            let today = jiff::ZonedDateTime::now().date();
            let snapshot = tisty_session::photo::taken(
                ledger.state(),
                ledger.paths(),
                ledger.config(),
                None,
                None,
                today,
            )
            .map_err(said)?;
            Ok(snapshot.tasks.iter().map(|one| one.title.clone()).collect())
        })
    }

    pub fn docs(&self) -> Result<Vec<Doc>, String> {
        self.with(|ledger| {
            Ok(ledger
                .state()
                .docs
                .values()
                .map(|one| Doc {
                    id: one.id.to_string(),
                    title: one.title.clone(),
                })
                .collect())
        })
    }

    pub fn read(&self, id: &str) -> Result<String, String> {
        self.with(|ledger| {
            tisty_session::reading::doc(&ledger.paths().docs(), id, || false).map_err(said)
        })
    }
}
