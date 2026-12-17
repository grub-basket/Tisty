use std::sync::Mutex;

use tauri::Emitter;

use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Current, Shop, Updates};
use crate::{Answer, HERE, Refusal, Session, Updating, held, shop, update};

#[tauri::command]
pub async fn update_ready(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    look: Option<update::Look>,
) -> Answer<Option<update::Ready>> {
    let ready = looked_now(&app, &session, look).await?;
    let alone = held(&session).config.auto_updates == Some(true);
    if let Some(offer) = ready.as_ref().filter(|one| alone && one.installs) {
        tauri::async_runtime::spawn(crate::awaiting::fetch_ahead(
            app.clone(),
            offer.version.clone(),
        ));
    }
    Ok(ready)
}

async fn looked_now(
    app: &tauri::AppHandle,
    session: &tauri::State<'_, Mutex<Session>>,
    look: Option<update::Look>,
) -> Answer<Option<update::Ready>> {
    let kept = update::route();
    let (last, found, the_shop_said, wants) = {
        let held = held(session);
        (
            held.config.checked_at,
            held.config.found_version.clone(),
            held.config.found_in_the_shop,
            held.config.candidates,
        )
    };
    let now = jiff::Timestamp::now();
    let pressed = look == Some(update::Look::Pressed);
    let asked = look.is_some();

    // A copy kept by the Store goes by what the Store has: a release it is still certifying is
    // out for everyone else, and being told of one this copy cannot take is a button that does
    // nothing. What the Store last said stands until it says otherwise.
    if kept.route == update::Route::Store {
        let was = shop::Memory {
            version: found,
            offered: the_shop_said,
        };
        let Some(window) = Current.owner(app) else {
            return Ok(shop::last_said(HERE, &was));
        };
        let settled = tauri::async_runtime::spawn_blocking(|| Current.settled())
            .await
            .ok()
            .flatten();
        let (shelf, ahead) = match settled {
            Some(shelf) => (shelf, update::Ahead::Unheard),
            None => {
                let ahead = tauri::async_runtime::spawn_blocking(move || {
                    update::ahead(HERE, wants, update::catalog(HERE), update::fetch)
                })
                .await
                .unwrap_or(update::Ahead::Unheard);
                let waits = shop::waits(pressed, &ahead);
                let shelf =
                    tauri::async_runtime::spawn_blocking(move || Current.asked(window, waits))
                        .await
                        .unwrap_or(shop::Shelf::Silent);
                (shelf, ahead)
            }
        };
        let heard = answered(&shelf, &ahead);
        let verdict = shop::verdict(shelf, ahead, HERE, was);
        held(session).keep(|c| {
            c.checked_at = Some(now);
            if heard {
                c.update_heard_at = Some(now);
            }
            c.found_version = verdict.memory.version.clone();
            c.found_in_the_shop = verdict.memory.offered;
        })?;
        if verdict.refused(pressed) {
            return Err(Refusal::of("updateUnanswered"));
        }
        return Ok(verdict.ready);
    }

    if !asked && !update::due(last, now) {
        return Ok(update::remembered(HERE, found.as_deref(), kept, wants));
    }

    let heard = tauri::async_runtime::spawn_blocking(update::fetch)
        .await
        .map_err(|_| Refusal::of("internal"))?;

    // An untrusted feed waits for tomorrow's look, and keeps only an offer still ahead of this copy.
    let manifest = match heard {
        update::Heard::Said(said) => said,
        update::Heard::Unsigned => {
            let ahead = found.filter(|version| update::later(HERE, version));
            held(session).keep(|c| {
                c.checked_at = Some(now);
                c.found_version = ahead.clone();
            })?;
            if asked {
                return Err(Refusal::of("updateUnconfirmed"));
            }
            return Ok(update::remembered(HERE, ahead.as_deref(), kept, wants));
        }
        update::Heard::Nothing => {
            if pressed {
                return Err(Refusal::of("updateNoAnswer"));
            }
            return Ok(update::remembered(HERE, found.as_deref(), kept, wants));
        }
    };

    let seen = update::newer(HERE, &manifest, kept, wants);
    let version = seen.as_ref().map(|one| one.version.clone());
    held(session).keep(|c| {
        c.checked_at = Some(now);
        c.update_heard_at = Some(now);
        c.found_version = version;
        c.found_in_the_shop = None;
    })?;
    Ok(seen)
}

fn answered(shelf: &shop::Shelf, ahead: &update::Ahead) -> bool {
    !matches!(shelf, shop::Shelf::Silent) || !matches!(ahead, update::Ahead::Unheard)
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Underway {
    stage: &'static str,
    far: u64,
}

#[tauri::command]
pub async fn update_install(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, Updating>,
) -> Answer<()> {
    let done = installing(app, session, alone).await;
    if let Err(refusal) = &done {
        let mut facts = vec![("code", Fact::Code(refusal.code))];
        if refusal.code == "updateFailed" {
            facts.extend(refusal.name.clone().map(|why| ("why", Fact::Why(why))));
        }
        witness::warn(channel::UPDATE, "an update could not be installed", &facts);
    }
    done
}

async fn installing(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, Updating>,
) -> Answer<()> {
    let _busy = alone
        .inner()
        .0
        .claim()
        .ok_or_else(|| Refusal::of("updateBusy"))?;

    let kept = update::route();
    if kept.route == update::Route::Store {
        return take_from_the_shop(app).await;
    }
    if !update::self_installs(kept.route) || update::from_a_mount() {
        return Err(Refusal::of("updateNotHere"));
    }

    let (found, wants) = {
        let held = held(&session);
        (held.config.found_version.clone(), held.config.candidates)
    };
    let Some(want) = update::remembered(HERE, found.as_deref(), kept, wants).map(|one| one.version)
    else {
        return Err(moved_on(&session, kept, wants).await);
    };

    let Some(mut update) = offered(&app, &want).await? else {
        return Err(moved_on(&session, kept, wants).await);
    };

    // The feed names the address the installer comes from, so it is checked against where our
    // releases actually live before a single byte is asked for.
    if !update::ours(update.download_url.as_str()) {
        return Err(Refusal::of("updateElsewhere"));
    }
    let read = update.raw_json.clone();
    let vouched =
        tauri::async_runtime::spawn_blocking(move || update::channel_vouched(&read, &want))
            .await
            .map_err(|_| Refusal::of("internal"))?;
    if !vouched {
        return Err(Refusal::of("updateUnconfirmed"));
    }
    // The plugin builds the download with no deadline of its own, and a server that dribbles
    // bytes forever would otherwise be waited on forever.
    update.timeout = Some(std::time::Duration::from_secs(600));

    witness::note(
        channel::UPDATE,
        "an update began to install",
        &[
            ("from", Fact::Id(HERE.to_string())),
            ("to", Fact::Id(update.version.clone())),
            ("route", Fact::Code(kept.route.code())),
        ],
    );
    let telling = app.clone();
    let done = app.clone();
    let mut carried: u64 = 0;
    let mut said = 0;
    update
        .download_and_install(
            move |chunk, whole| {
                // The callback hands over the length of one chunk, not how much has arrived.
                carried += chunk as u64;
                let far = whole.map_or(0, |all| carried * 100 / all.max(1));
                if far != said {
                    said = far;
                    let _ = telling.emit(
                        "updating",
                        Underway {
                            stage: "getting",
                            far,
                        },
                    );
                }
            },
            // The last thing anyone sees on Windows: the installer takes the process with it and
            // nothing after the await ever runs.
            move || {
                crate::runs::ended();
                let _ = done.emit(
                    "updating",
                    Underway {
                        stage: "installing",
                        far: 100,
                    },
                );
            },
        )
        .await
        .map_err(|why| {
            crate::runs::resumed();
            Refusal::about("updateFailed", why.to_string())
        })?;

    // Only macOS gets this far, and restarting has to happen where the app loop lives.
    let handle = app.clone();
    app.run_on_main_thread(move || handle.restart())
        .map_err(|why| Refusal::about("updateFailed", why.to_string()))?;
    Ok(())
}

pub(crate) async fn offered(
    app: &tauri::AppHandle,
    want: &str,
) -> Answer<Option<tauri_plugin_updater::Update>> {
    let Some(update) = looked(app, want, None).await? else {
        return Ok(None);
    };
    match update::updater_key(&update.signature) {
        None => Ok(Some(update)),
        Some(spare) => looked(app, want, Some(spare)).await,
    }
}

async fn looked(
    app: &tauri::AppHandle,
    want: &str,
    key: Option<&'static str>,
) -> Answer<Option<tauri_plugin_updater::Update>> {
    use tauri_plugin_updater::UpdaterExt;

    let asked = want.to_owned();
    let mut building = update::fenced(app.updater_builder());
    if let Some(platform) = update::platform(Current.translated()) {
        building = building.target(platform);
    }
    if let Some(key) = key {
        building = building.pubkey(key);
    }
    building
        .endpoints(
            update::feeds_for(want)
                .into_iter()
                .map(|one| one.parse())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| Refusal::of("internal"))?,
        )
        .map_err(|why| Refusal::about("updateFailed", why.to_string()))?
        // Pinned to what the person was shown, so a feed that moves in between cannot quietly
        // hand them a different version than the one they agreed to.
        .version_comparator(move |_, release| release.version.to_string() == asked)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|why| Refusal::about("updateFailed", why.to_string()))?
        .check()
        .await
        .map_err(|why| Refusal::about("updateFailed", why.to_string()))
}

/// The version the person was shown is not on the feed any more — a copy left closed for weeks
/// remembers an offer the feed has moved past. Looking again on the spot keeps what is offered
/// now and says so, rather than leaving them with a button that only ever fails.
async fn moved_on(
    session: &tauri::State<'_, Mutex<Session>>,
    kept: update::Kept,
    wants: Option<bool>,
) -> Refusal {
    let Ok(update::Heard::Said(manifest)) =
        tauri::async_runtime::spawn_blocking(update::fetch).await
    else {
        return Refusal::of("updateUnconfirmed");
    };
    let seen = update::newer(HERE, &manifest, kept, wants);
    let version = seen.map(|one| one.version);
    let _ = held(session).keep(|c| {
        c.found_version = version.clone();
        c.found_in_the_shop = None;
    });
    match version {
        Some(version) => Refusal::about("updateMoved", version),
        None => Refusal::of("updateGone"),
    }
}

/// Windows ends the process to put the new package in place, so the progress left behind is the
/// last thing anyone sees.
async fn take_from_the_shop(app: tauri::AppHandle) -> Answer<()> {
    let window = Current
        .owner(&app)
        .ok_or_else(|| Refusal::of("updateNotHere"))?;
    let telling = app.clone();
    let taken = tauri::async_runtime::spawn_blocking(move || {
        let mut said: (&'static str, u64) = ("", 0);
        Current.take(window, move |stage, far| {
            if said != (stage, far) {
                said = (stage, far);
                let _ = telling.emit("updating", Underway { stage, far });
            }
        })
    })
    .await
    .map_err(|_| Refusal::of("internal"))?;

    match taken {
        Ok(()) => Ok(()),
        Err(shop::Trouble::Gone) => Err(Refusal::of("updateGone")),
        Err(shop::Trouble::Stopped) => Err(Refusal::of("updateStopped")),
        Err(shop::Trouble::Failed(why)) => Err(Refusal::about("updateFailed", why)),
    }
}

/// A copy only ever reaches the candidates' track from here. Turning it off does not walk it back:
/// a candidate already installed stays one until a stable release passes it.
#[tauri::command]
pub fn update_candidates(session: tauri::State<'_, Mutex<Session>>, wants: bool) -> Answer<()> {
    held(&session).keep(|c| {
        c.candidates = Some(wants);
        // What was found under the old answer says nothing about the new one.
        c.checked_at = None;
        c.update_heard_at = None;
        c.found_version = None;
        c.found_in_the_shop = None;
    })?;
    Ok(())
}

#[tauri::command]
pub fn update_automatic(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    wants: bool,
) -> Answer<()> {
    let found = {
        let mut held = held(&session);
        held.keep(|c| c.auto_updates = Some(wants))?;
        if !wants {
            crate::awaiting::forget(&held.paths);
        }
        held.config.found_version.clone()
    };
    if let Some(version) = found.filter(|_| wants) {
        tauri::async_runtime::spawn(crate::awaiting::fetch_ahead(app, version));
    }
    Ok(())
}

#[tauri::command]
pub fn update_alone_due(
    session: tauri::State<'_, Mutex<Session>>,
    landed: tauri::State<'_, crate::Landed>,
) -> bool {
    landed.0.swap(false, std::sync::atomic::Ordering::SeqCst)
        && held(&session).config.auto_updates.is_none()
        && crate::refusing::takes_itself_there()
}

#[cfg(test)]
#[path = "updating_test.rs"]
mod tests;
