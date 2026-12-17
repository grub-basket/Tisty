use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tisty_carrier::{Hitch, Renew, Secrets, Tokens};
use tisty_core::config::{CloudAt, GOOGLE, ONEDRIVE, WEBDAV};

use crate::holding::Unsaved;
use crate::reaching;

/// Where a provider hands the answer back: the app's own link, which the manifest gives to the main activity.
pub const REDIRECT: &str = "dev.rgdevment.tisty://auth";
const WAITED: Duration = Duration::from_secs(5 * 60);
const LOOKED_EVERY: Duration = Duration::from_millis(250);

// The screen words each of these; anything else is a sign-in that failed.
pub const NOT_OFFERED: &str = "cloudNotOffered";
pub const DROPPED: &str = "cloudDropped";
pub const NO_ANSWER: &str = "cloudNoAnswer";
// Only Android's plugin can tell the page was closed.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub const CLOSED: &str = "cloudClosed";
pub const DENIED: &str = "cloudDenied";
pub const FAILED: &str = "cloudFailed";
pub const OTHER_ACCOUNT: &str = "cloudOtherAccount";
pub const NO_SERVICES: &str = "cloudNoServices";

/// Whether the phone has what the cloud's sign-in needs beyond the build: Google Drive needs Play services.
pub fn ready(provider: &str) -> bool {
    provider != GOOGLE || crate::platform::google_services()
}

/// A cloud this build can sign in to; the button of one it cannot says so instead of opening a page.
pub fn offers(provider: &str) -> bool {
    match provider {
        GOOGLE => reaching::google_offered(),
        ONEDRIVE => tisty_onedrive::client().is_some(),
        WEBDAV => true,
        _ => false,
    }
}

/// The one sign-in waiting on the browser; a newer one or a cancel lets go of it.
#[derive(Default)]
pub struct Consenting(Mutex<Option<Arc<AtomicBool>>>);

impl Consenting {
    fn waits(&self) -> Arc<AtomicBool> {
        let dropping = Arc::new(AtomicBool::new(false));
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(older) = held.replace(Arc::clone(&dropping)) {
            older.store(true, Ordering::Relaxed);
        }
        dropping
    }

    fn done_with(&self, dropping: &Arc<AtomicBool>) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if held.as_ref().is_some_and(|now| Arc::ptr_eq(now, dropping)) {
            *held = None;
        }
    }

    pub fn let_go(&self) {
        let waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(waiting) = waiting {
            waiting.store(true, Ordering::Relaxed);
        }
    }
}

/// A grant held in memory under the account it named, kept on the phone only once it is let in.
pub struct Signed {
    pub at: CloudAt,
    pub held: Arc<dyn Secrets>,
}

impl std::fmt::Debug for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Signed")
            .field("provider", &self.at.provider)
            .finish_non_exhaustive()
    }
}

pub fn refused(hitch: Hitch) -> String {
    match hitch {
        Hitch::Lost => DENIED.to_string(),
        Hitch::Missing(what) if what == crate::platform::NOT_OFFERED => NOT_OFFERED.to_string(),
        Hitch::Missing(what) if what == crate::platform::NO_SERVICES => NO_SERVICES.to_string(),
        other => format!("{FAILED}: {}", other.code()),
    }
}

/// Signs in to a provider in the browser and learns whose account it is; nothing is kept on the phone yet.
pub fn signed_in(consenting: &Consenting, provider: &str, aside: &Path) -> Result<Signed, String> {
    match provider {
        ONEDRIVE => onedrive(consenting, aside),
        GOOGLE => reaching::google_signed_in(consenting, aside),
        _ => Err(NOT_OFFERED.to_string()),
    }
}

fn onedrive(consenting: &Consenting, aside: &Path) -> Result<Signed, String> {
    let client = tisty_onedrive::client().ok_or(NOT_OFFERED)?;
    let consent = tisty_onedrive::HandedConsent::begin(client, REDIRECT).map_err(refused)?;
    let code = waited_out(consenting, &consent.url, |returned| consent.heard(returned))?;
    let at = tisty_onedrive::Endpoints::microsoft();
    let granted = consent.traded(&code, &at).map_err(refused)?;
    let renew = tisty_onedrive::MicrosoftRenew::new(client, at).map_err(refused)?;
    learned(
        ONEDRIVE,
        &granted.refresh,
        Arc::new(renew),
        aside,
        |tokens| {
            let account =
                tisty_onedrive::OneDrive::new(tokens, tisty_onedrive::GraphAt::microsoft())?
                    .account()?;
            Ok((account.id, account.email))
        },
    )
}

pub(crate) fn waited_out(
    consenting: &Consenting,
    url: &str,
    heard: impl Fn(&str) -> Option<Result<String, Hitch>>,
) -> Result<String, String> {
    let dropping = consenting.waits();
    let code = crate::platform::browse(url).and_then(|()| {
        handed_back(
            &dropping,
            crate::platform::returned,
            heard,
            WAITED,
            LOOKED_EVERY,
        )
    });
    consenting.done_with(&dropping);
    code
}

/// Waits for the browser's link that carries this sign-in's own state; any other link is passed over.
pub(crate) fn handed_back(
    dropping: &AtomicBool,
    mut returned: impl FnMut() -> Result<Option<String>, String>,
    heard: impl Fn(&str) -> Option<Result<String, Hitch>>,
    waited: Duration,
    every: Duration,
) -> Result<String, String> {
    let until = Instant::now().checked_add(waited);
    loop {
        if dropping.load(Ordering::Relaxed) {
            return Err(DROPPED.to_string());
        }
        if let Some(link) = returned()? {
            match heard(&link) {
                Some(Ok(code)) => return Ok(code),
                Some(Err(hitch)) => return Err(refused(hitch)),
                None => log::info!("a link came back that was not this sign-in's answer"),
            }
        }
        if until.is_some_and(|until| Instant::now() >= until) {
            return Err(NO_ANSWER.to_string());
        }
        std::thread::sleep(every);
    }
}

/// Asks whose account the grant is for; a provider that hands back a new token then has it kept in place.
pub(crate) fn learned(
    provider: &str,
    refresh: &str,
    renew: Arc<dyn Renew>,
    aside: &Path,
    account_of: impl FnOnce(Arc<Tokens>) -> Result<(String, String), Hitch>,
) -> Result<Signed, String> {
    let held: Arc<dyn Secrets> = Arc::new(Unsaved::holding(refresh));
    let tokens = Tokens::new(Arc::clone(&held), renew, reaching::KEPT_AS, aside);
    let (account, email) = account_of(Arc::new(tokens)).map_err(refused)?;
    Ok(Signed {
        at: CloudAt {
            provider: provider.to_string(),
            account,
            email,
        },
        held,
    })
}

#[cfg(test)]
#[path = "consenting_test.rs"]
mod tests;
