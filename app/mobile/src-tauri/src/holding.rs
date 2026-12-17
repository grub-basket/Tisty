use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tisty_carrier::{Hitch, Reached, Secrets, Tokens, Way};
use tisty_core::Paths;
use tisty_core::config::{CloudAt, Sync, WEBDAV};
use tisty_core::witness;
use tisty_session::round::Settled;
use tisty_session::{Desk, Ledger, Refusal, phone};

use crate::reaching;

pub struct Phone {
    held: Mutex<Option<Ledger>>,
    rounding: Mutex<()>,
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
struct Unsaved(Mutex<BTreeMap<String, String>>);

impl Unsaved {
    fn holding(password: &str) -> Self {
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
    Ledger::open(paths).map_err(|e| e.to_string())
}

impl Phone {
    pub fn new() -> Self {
        Self {
            held: Mutex::new(None),
            rounding: Mutex::new(()),
        }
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
        let _alone = self.rounding.lock().unwrap_or_else(PoisonError::into_inner);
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
        let trying = Tokens::new(
            Arc::new(Unsaved::holding(password)),
            Arc::new(tisty_webdav::Password),
            reaching::KEPT_AS,
            reaching::home_of(&paths, &at),
        );
        let guards = tisty_carrier::off::away(|| {
            tisty_webdav::WebDav::new(Arc::new(trying), dav)?.guards_writes()
        });
        if !matches!(guards, Ok(true)) {
            return Err(format!("the server does not guard its writes: {guards:?}"));
        }
        reaching::tokens_of(&paths, &at)
            .and_then(|kept| kept.write(reaching::KEPT_AS, password))
            .map_err(|e| format!("{e:?}"))?;
        self.with(|ledger| {
            ledger.config_mut().sync = Some(Sync::Cloud(at.clone()));
            ledger.config().save(&paths).map_err(|e| e.to_string())?;
            Ok(at.email.clone())
        })
    }

    pub fn round(&self) -> Result<Settled, String> {
        let _alone = self.rounding.lock().unwrap_or_else(PoisonError::into_inner);
        crate::platform::reach_ready()?;
        let (setting, home) = self.with(|ledger| {
            let paths = ledger.paths().clone();
            let at = tisty_carrier::cloud_of(ledger.config().sync.as_ref())
                .cloned()
                .ok_or("this phone has no cloud yet")?;
            let sealed = ledger
                .state()
                .sealed_cloud()
                .map(|(cloud, named)| (cloud.to_string(), named.to_string()));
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
            Ok(tisty_core::vouched::confirm_each(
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
            Ok(snapshot.tasks.into_iter().map(|task| task.title).collect())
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
