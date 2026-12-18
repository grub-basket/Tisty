use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tisty_carrier::knock;
use tisty_core::event::DeviceId;
use tisty_core::witness::{self, Fact, channel};
use tisty_share_proto::cloud::CloudKey;
use tisty_share_proto::handing::{Ask, Giver};
use tisty_share_proto::invite::{Invite, Place};

use crate::handed::{
    Here, Knocking, NEW_FOR, Unreached, fits, here_now, named, now, seated, signer,
};
use crate::{Answer, Refusal, Session, elsewhere, held};
use tisty_core::api::syncing::vouched;

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Admitted {
    pub step: &'static str,
    pub code: Option<String>,
    pub by: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Newcomer {
    pub device: String,
    pub name: String,
    pub at: i64,
    pub taken: bool,
}

type Worked<T> = Result<T, Refusal>;

fn trouble(why: impl Into<Unreached>) -> Refusal {
    let why = why.into();
    tisty_core::witness::note(
        tisty_core::witness::channel::CLOUD,
        "a new computer could not be let into the sealed cloud",
        &[("why", tisty_core::witness::Fact::Why(why.to_string()))],
    );
    why.refused("admitNotNow")
}

fn up(hitch: tisty_carrier::Hitch) -> Refusal {
    trouble(hitch)
}

async fn off_the_lock<T: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce(&Mutex<Session>, &Knocking, &Here, Option<CloudKey>) -> Worked<T> + Send + 'static,
) -> Answer<T> {
    let app = app.clone();
    elsewhere(move || {
        let (session, knocking) = (app.state::<Mutex<Session>>(), app.state::<Knocking>());
        here_now(&session, &knocking)
            .map_err(trouble)
            .and_then(|(here, key)| work(&session, &knocking, &here, key))
            .map_err(|refusal| named(&session, refusal))
    })
    .await?
}

async fn place_off_the_lock<T: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce(&Knocking, &Here) -> Worked<T> + Send + 'static,
) -> Answer<T> {
    let app = app.clone();
    elsewhere(move || {
        let (session, knocking) = (app.state::<Mutex<Session>>(), app.state::<Knocking>());
        crate::handed::place_now(&session, &knocking)
            .map_err(trouble)
            .and_then(|(here, _)| work(&knocking, &here))
            .map_err(|refusal| named(&session, refusal))
    })
    .await?
}

fn trusted_now(knocking: &Knocking) -> Option<String> {
    knocking
        .trusted
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

fn trust(knocking: &Knocking, giver: Option<String>) {
    *knocking
        .trusted
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = giver;
}

fn asked_now(knocking: &Knocking, here: &Here) -> Option<(Ask, String)> {
    let asked = knocking
        .asked
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    asked
        .as_ref()
        .filter(|(ask, _)| ask.cloud == here.cloud)
        .map(|(ask, one_use)| (ask.clone(), one_use.revealed()))
}

fn ask_again(session: &Mutex<Session>, knocking: &Knocking, here: &Here) -> Worked<()> {
    trust(knocking, None);
    let mut asked = knocking
        .asked
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    crate::handed::ask_now(session, &mut asked, here).map_err(trouble)
}

fn ask(
    session: &Mutex<Session>,
    knocking: &Knocking,
    here: &Here,
    key: Option<CloudKey>,
) -> Worked<()> {
    if key.is_some() {
        return Err(Refusal::of("admitAlreadyIn"));
    }
    // One on the list is handed the key on its own, and asking again would take away an answer on its way.
    if crate::handed::joined_here(&held(session), &here.home) {
        return Err(Refusal::of("admitOnList"));
    }
    ask_again(session, knocking, here)
}

fn shown(
    session: &Mutex<Session>,
    knocking: &Knocking,
    here: &Here,
    key: Option<CloudKey>,
) -> Worked<Admitted> {
    let said = |step: &'static str, giver: Option<&Giver>, code: Option<String>| Admitted {
        step,
        code,
        by: giver.map(|one| one.name.clone()),
    };
    if key.is_some() {
        return Ok(said("done", None, None));
    }
    let Some((ask, reveal)) = asked_now(knocking, here) else {
        return Ok(said("idle", None, None));
    };
    let giver = knock::giver_of(&*here.plain, &here.home, &here.device.0).map_err(up)?;
    // Past its hour, an ask no computer took goes up again; one taken may already carry its answer.
    let Some(giver) = giver else {
        if now() - ask.at > NEW_FOR {
            ask_again(session, knocking, here)?;
        }
        return Ok(said("waiting", None, None));
    };
    reveal_once(knocking, here, &ask, &reveal)?;
    if trusted_now(knocking).as_deref() != Some(giver.key.as_str()) {
        let code = code_of(knocking, &ask, &giver, &reveal);
        return Ok(said("compare", Some(&giver), code));
    }
    match crate::handed::asking(session, knocking, here).map_err(trouble)? {
        true => Ok(said("done", Some(&giver), None)),
        false => Ok(said("trusted", Some(&giver), None)),
    }
}

// Put up once an ask, so a window looking every few seconds does not fetch it each time.
fn reveal_once(knocking: &Knocking, here: &Here, ask: &Ask, reveal: &str) -> Worked<()> {
    let mut revealed = knocking
        .revealed
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if revealed.as_deref() == Some(ask.sig.as_str()) {
        return Ok(());
    }
    if let Err(hitch) = knock::revealed(&*here.plain, &here.home, &here.device.0, reveal) {
        tisty_core::witness::warn(
            tisty_core::witness::channel::CLOUD,
            "this computer could not put up its reveal for the computer letting it in",
            &[("why", tisty_core::witness::Fact::Code(hitch.code()))],
        );
        return Err(up(hitch));
    }
    tisty_core::witness::note(
        tisty_core::witness::channel::CLOUD,
        "this computer put up its reveal for the computer letting it in",
        &[],
    );
    *revealed = Some(ask.sig.clone());
    Ok(())
}

// Ground once an ask and giver, since the window asks every few seconds and scrypt takes its time and memory.
fn code_of(knocking: &Knocking, ask: &Ask, giver: &Giver, reveal: &str) -> Option<String> {
    let mut coded = knocking
        .coded
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if let Some((sig, key, code)) = coded.as_ref()
        && *sig == ask.sig
        && *key == giver.key
    {
        return Some(code.clone());
    }
    let code = ask.code(&giver.key()?, reveal)?;
    *coded = Some((ask.sig.clone(), giver.key.clone(), code.clone()));
    Some(code)
}

// The code travels back from the window, so a giver that changed since it was shown is never trusted.
fn trusted(knocking: &Knocking, here: &Here, code: &str) -> Worked<()> {
    let (ask, reveal) = asked_now(knocking, here).ok_or_else(|| Refusal::of("admitGone"))?;
    let giver = knock::giver_of(&*here.plain, &here.home, &here.device.0)
        .map_err(up)?
        .ok_or_else(|| Refusal::of("admitGone"))?;
    if code_of(knocking, &ask, &giver, &reveal).as_deref() != Some(code) {
        return Err(Refusal::of("admitChanged"));
    }
    trust(knocking, Some(giver.key));
    Ok(())
}

fn cancelled(knocking: &Knocking, here: &Here) -> Worked<()> {
    *knocking
        .asked
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = None;
    trust(knocking, None);
    knock::withdrawn(&*here.plain, &here.home, &here.device.0).map_err(up)
}

fn fresh(session: &Mutex<Session>, ask: &Ask, here: &Here) -> bool {
    !seated(session, &ask.device)
        && fits(ask, here)
        && (-NEW_FOR..=NEW_FOR).contains(&(now() - ask.at))
}

fn looked(session: &Mutex<Session>, here: &Here, key: Option<CloudKey>) -> Worked<Vec<Newcomer>> {
    key.ok_or_else(|| Refusal::of("admitNoKey"))?;
    let mine = signer(here).map_err(trouble)?.verifying_key();
    let mut found = Vec::new();
    for one in knock::knocks(&*here.plain, &here.home).map_err(up)? {
        if one
            .ask
            .as_ref()
            .is_some_and(|ask| ask.invited.is_some() && now() - ask.at > NEW_FOR)
        {
            // Past the hour no computer takes it as fresh, so an ask that carried a QR's proof can never get in.
            turned_away(here, &one.device);
            continue;
        }
        let Some(ask) = one
            .ask
            .filter(|ask| ask.invited.is_none() && fresh(session, ask, here))
        else {
            continue;
        };
        let taken = one.offered && !ours(here, &one.device, &mine)?;
        found.push(Newcomer {
            device: one.device,
            name: ask.name,
            at: ask.at,
            taken,
        });
    }
    Ok(found)
}

fn turned_away(here: &Here, device: &str) {
    if let Err(why) = knock::withdrawn(&*here.plain, &here.home, device) {
        witness::note(
            channel::CLOUD,
            "an ask a spent code cannot let in stays up there until the next look",
            &[("why", Fact::Code(why.code()))],
        );
    }
}

fn standing_ask(session: &Mutex<Session>, here: &Here, device: &str) -> Worked<Ask> {
    knock::ask_of(&*here.plain, &here.home, device)
        .map_err(up)?
        .filter(|ask| fresh(session, ask, here) && ask.holds())
        .ok_or_else(|| Refusal::of("admitGone"))
}

fn ours(here: &Here, device: &str, mine: &tisty_share_proto::VerifyingKey) -> Worked<bool> {
    Ok(knock::giver_of(&*here.plain, &here.home, device)
        .map_err(up)?
        .is_some_and(|one| one.key().as_ref() == Some(mine)))
}

// Read back after the put: on Drive the first writer is not sure to stand, so only the copy read tells who took it.
fn offer(session: &Mutex<Session>, here: &Here, key: Option<CloudKey>, device: &str) -> Worked<()> {
    key.ok_or_else(|| Refusal::of("admitNoKey"))?;
    standing_ask(session, here, device)?;
    let mine = signer(here).map_err(trouble)?.verifying_key();
    let giver = Giver::of(
        &here.device.0,
        &crate::handed::name_here(session, &here.device),
        &mine,
    );
    knock::offered(&*here.plain, &here.home, device, &giver).map_err(up)?;
    match ours(here, device, &mine)? {
        true => Ok(()),
        false => Err(Refusal::of("admitTaken")),
    }
}

// Its signing key came with an ask the person checked, so its history is let through without a second code.
fn vouch_for(session: &Mutex<Session>, ask: &Ask) -> Worked<()> {
    let key = ask.key().ok_or_else(|| Refusal::of("admitGone"))?;
    let who = DeviceId(ask.device.clone());
    // Under the lock, as when a machine is confirmed by hand, so a round never rewrites the waiting list meanwhile.
    let session = held(session);
    let data = session.paths.data();
    if !vouched::asked(data, &who, &tisty_core::signing::shown_of(&key)) {
        return Err(trouble("the new computer's key could not be confirmed"));
    }
    tisty_carrier::turned::let_through(data, &ask.device);
    Ok(())
}

fn digits(said: &str) -> String {
    said.chars().filter(char::is_ascii_digit).collect()
}

// The person types what the new computer shows: an ask made up up there leaves nothing to type, and gets nothing.
fn granted(
    session: &Mutex<Session>,
    here: &Here,
    key: Option<CloudKey>,
    device: &str,
    typed: &str,
) -> Worked<()> {
    let key = key.ok_or_else(|| Refusal::of("admitNoKey"))?;
    let ask = standing_ask(session, here, device)?;
    let signer = signer(here).map_err(trouble)?;
    let mine = signer.verifying_key();
    if !ours(here, device, &mine)? {
        return Err(Refusal::of("admitTaken"));
    }
    let Some(reveal) = knock::reveal_of(&*here.plain, &here.home, device).map_err(up)? else {
        tisty_core::witness::note(
            tisty_core::witness::channel::CLOUD,
            "a code was typed before the new computer's reveal could be read",
            &[("at", tisty_core::witness::Fact::Id(device.to_string()))],
        );
        return Err(Refusal::of("admitNotYet"));
    };
    let expected = ask.code(&mine, &reveal).map(|code| digits(&code));
    if expected.is_none_or(|code| code != digits(typed)) {
        return Err(Refusal::of("admitWrongCode"));
    }
    hand_over(session, here, &key, &ask, &signer)
}

fn hand_over(
    session: &Mutex<Session>,
    here: &Here,
    key: &CloudKey,
    ask: &Ask,
    signer: &tisty_share_proto::handing::SigningKey,
) -> Worked<()> {
    let device = ask.device.as_str();
    let mine = signer.verifying_key();
    vouch_for(session, ask)?;
    // An answer this machine already signed for this very ask stands; any other, forged or stale, goes.
    let signed_by_me = |one: &tisty_share_proto::handing::Handed| {
        one.giver().as_ref() == Some(&mine) && one.signed_for(ask)
    };
    match knock::answered(&*here.plain, &here.home, device).map_err(up)? {
        Some(one) if signed_by_me(&one) => return Ok(()),
        Some(_) => knock::unanswered(&*here.plain, &here.home, device).map_err(up)?,
        None => {}
    }
    let voucher = crate::handed::voucher(session, here);
    let answer =
        crate::handed::sealed_for(here, ask, key, signer, voucher.as_ref()).map_err(trouble)?;
    knock::answer(&*here.plain, &here.home, device, &answer).map_err(up)?;
    match knock::answered(&*here.plain, &here.home, device).map_err(up)? {
        Some(one) if signed_by_me(&one) => Ok(()),
        _ => Err(trouble("another answer stands where this one was put")),
    }
}

pub(crate) const INVITED_FOR: Duration = Duration::from_secs(5 * 60);
const RETRIED_FOR: Duration = Duration::from_secs(10 * 60);
const QUIET: usize = 4;

/// Held in memory only and dropped with the window, so a QR outlives neither.
pub(crate) struct Inviting {
    invite: Invite,
    made: Instant,
    spent: Option<String>,
    joined: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Invitation {
    pub qr: String,
    pub until: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Invited {
    pub step: &'static str,
    pub name: Option<String>,
}

fn drawn(said: &str) -> Option<String> {
    use std::fmt::Write;
    let code =
        qrcode::QrCode::with_error_correction_level(said.as_bytes(), qrcode::EcLevel::M).ok()?;
    let width = code.width();
    let side = width + 2 * QUIET;
    let mut path = String::new();
    for (at, color) in code.to_colors().iter().enumerate() {
        if *color == qrcode::Color::Dark {
            let _ = write!(
                path,
                "M{} {}h1v1h-1z",
                at % width + QUIET,
                at / width + QUIET
            );
        }
    }
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {side} {side}\" shape-rendering=\"crispEdges\"><rect width=\"{side}\" height=\"{side}\" fill=\"#fff\"/><path d=\"{path}\" fill=\"#000\"/></svg>"
    ))
}

fn invite(
    session: &Mutex<Session>,
    knocking: &Knocking,
    here: &Here,
    key: Option<CloudKey>,
) -> Worked<Invitation> {
    let key = key.ok_or_else(|| Refusal::of("admitNoKey"))?;
    let at = tisty_carrier::cloud_of(held(session).config.sync.as_ref())
        .cloned()
        .ok_or_else(|| trouble("this computer syncs with no cloud"))?;
    let giver = signer(here).map_err(trouble)?.verifying_key();
    let until = now() + INVITED_FOR.as_secs() as i64;
    let place = Place {
        provider: &at.provider,
        account: &at.account,
        email: &at.email,
    };
    let invite = Invite::minted(&place, &here.cloud, &key, &here.device.0, &giver, until)
        .ok_or_else(|| trouble("no randomness for an invite"))?;
    let qr = drawn(&invite.said()).ok_or_else(|| trouble("the invite does not fit in a QR"))?;
    *invited_now(knocking) = Some(Inviting {
        invite,
        made: Instant::now(),
        spent: None,
        joined: None,
    });
    Ok(Invitation { qr, until })
}

fn invited_now(knocking: &Knocking) -> std::sync::MutexGuard<'_, Option<Inviting>> {
    knocking
        .invited
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

// The first ask with a good proof spends the invite; only that same ask may come back after a failed answer.
fn claimed(knocking: &Knocking, invite: &Invite, ask: &Ask) -> bool {
    let mut invited = invited_now(knocking);
    let Some(one) = invited.as_mut().filter(|one| one.invite == *invite) else {
        return false;
    };
    match &one.spent {
        Some(sig) => *sig == ask.sig && one.made.elapsed() <= RETRIED_FOR,
        None if one.made.elapsed() > INVITED_FOR || now() > one.invite.until => false,
        None => {
            one.spent = Some(ask.sig.clone());
            true
        }
    }
}

fn invited(
    session: &Mutex<Session>,
    knocking: &Knocking,
    here: &Here,
    key: Option<CloudKey>,
) -> Worked<Invited> {
    let said = |step: &'static str, name: Option<String>| Invited { step, name };
    let key = key.ok_or_else(|| Refusal::of("admitNoKey"))?;
    let invite = {
        let mut invited = invited_now(knocking);
        let Some(one) = invited.as_ref() else {
            return Ok(said("none", None));
        };
        if one.joined.is_some() {
            return Ok(said("joined", one.joined.clone()));
        }
        let lasts = match one.spent {
            Some(_) => RETRIED_FOR,
            None => INVITED_FOR,
        };
        // A clock that slept with the machine would let a QR outlive its shown time.
        let unslept = one.invite.until - INVITED_FOR.as_secs() as i64 + lasts.as_secs() as i64;
        if one.made.elapsed() > lasts || now() > unslept {
            *invited = None;
            return Ok(said("expired", None));
        }
        (one.invite.clone(), one.spent.clone())
    };
    let (invite, spent) = invite;
    for one in knock::knocks(&*here.plain, &here.home).map_err(up)? {
        if one.ask.is_none()
            && let Some(sig) = spent.as_deref()
            && let Some(name) = answered_for(here, &one.device, sig)?
        {
            return Ok(said("joined", Some(joined(knocking, &invite, name))));
        }
        let Some(ask) = one
            .ask
            .filter(|ask| fresh(session, ask, here) && invite.proves(ask))
        else {
            continue;
        };
        if !claimed(knocking, &invite, &ask) {
            // This code was already spent on another ask: turned away now, the phone says so instead of waiting.
            turned_away(here, &ask.device);
            continue;
        }
        let_in_invited(session, here, &key, &ask)?;
        return Ok(said("joined", Some(joined(knocking, &invite, ask.name))));
    }
    Ok(said("showing", None))
}

fn joined(knocking: &Knocking, invite: &Invite, name: String) -> String {
    if let Some(one) = invited_now(knocking)
        .as_mut()
        .filter(|one| one.invite == *invite)
    {
        one.joined = Some(name.clone());
    }
    name
}

// An answer put up but not read back still let the device in, and its ask no longer shows.
fn answered_for(here: &Here, device: &str, sig: &str) -> Worked<Option<String>> {
    let Some(ask) = knock::ask_of(&*here.plain, &here.home, device)
        .map_err(up)?
        .filter(|ask| ask.sig == sig)
    else {
        return Ok(None);
    };
    let mine = signer(here).map_err(trouble)?.verifying_key();
    let answered = knock::answered(&*here.plain, &here.home, device).map_err(up)?;
    Ok(answered
        .filter(|one| one.giver().as_ref() == Some(&mine) && one.signed_for(&ask))
        .map(|_| ask.name))
}

fn let_in_invited(session: &Mutex<Session>, here: &Here, key: &CloudKey, ask: &Ask) -> Worked<()> {
    let signer = signer(here).map_err(trouble)?;
    let mine = signer.verifying_key();
    let giver = Giver::of(
        &here.device.0,
        &crate::handed::name_here(session, &here.device),
        &mine,
    );
    knock::offered(&*here.plain, &here.home, &ask.device, &giver).map_err(up)?;
    if !ours(here, &ask.device, &mine)? {
        return Err(Refusal::of("admitTaken"));
    }
    hand_over(session, here, key, ask, &signer)
}

fn uninvited(knocking: &Knocking) {
    *invited_now(knocking) = None;
}

#[tauri::command(async)]
pub async fn admitting_ask(app: AppHandle) -> Answer<()> {
    off_the_lock(&app, ask).await
}

/// Asked again and again by the window while a new computer waits, since the person stands by both.
#[tauri::command(async)]
pub async fn admitting_shown(app: AppHandle) -> Answer<Admitted> {
    off_the_lock(&app, shown).await
}

#[tauri::command(async)]
pub async fn admitting_trust(app: AppHandle, code: String) -> Answer<()> {
    off_the_lock(&app, move |_, knocking, here, _| {
        trusted(knocking, here, &code)
    })
    .await
}

#[tauri::command(async)]
pub async fn admitting_cancel(app: AppHandle) -> Answer<()> {
    place_off_the_lock(&app, cancelled).await
}

#[tauri::command(async)]
pub async fn admitting_look(app: AppHandle) -> Answer<Vec<Newcomer>> {
    off_the_lock(&app, |session, _, here, key| looked(session, here, key)).await
}

#[tauri::command(async)]
pub async fn admitting_offer(app: AppHandle, device: String) -> Answer<()> {
    off_the_lock(&app, move |session, _, here, key| {
        offer(session, here, key, &device)
    })
    .await
}

#[tauri::command(async)]
pub async fn admitting_grant(app: AppHandle, device: String, code: String) -> Answer<()> {
    off_the_lock(&app, move |session, _, here, key| {
        granted(session, here, key, &device, &code)
    })
    .await
}

#[tauri::command(async)]
pub async fn admitting_refuse(app: AppHandle, device: String) -> Answer<()> {
    place_off_the_lock(&app, move |_, here| {
        knock::withdrawn(&*here.plain, &here.home, &device).map_err(up)
    })
    .await
}

// `phone` in `features.toml` stays off until the phone app is out: with no QR minted, no proof can let a phone in.
fn phones_join() -> Worked<()> {
    if cfg!(tisty_flag = "phone") {
        Ok(())
    } else {
        Err(Refusal::of("admitNotNow"))
    }
}

#[tauri::command(async)]
pub async fn admitting_invite(app: AppHandle) -> Answer<Invitation> {
    phones_join()?;
    off_the_lock(&app, invite).await
}

/// Asked every few seconds by the window while its QR is shown.
#[tauri::command(async)]
pub async fn admitting_invited(app: AppHandle) -> Answer<Invited> {
    off_the_lock(&app, invited).await
}

#[tauri::command]
pub fn admitting_uninvite(knocking: tauri::State<'_, Knocking>) {
    uninvited(&knocking);
}

#[cfg(test)]
#[path = "admitting_test.rs"]
mod tests;
