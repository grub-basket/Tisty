use std::sync::Mutex;

use tauri::{Emitter, Manager};
use tisty_core::witness::{self, Fact, channel};

use super::choosing::{choose, restored_store, went_back_on};
use crate::{
    Answer, Carrying, Filter, OneAtATime, Refusal, Scope, Session, Settling, blamed, elsewhere,
    glimpse, held, report, room, said, said_carrying, session, show, today, within,
};

fn said_now_held(session: &tauri::State<'_, Mutex<Session>>, took_in: &[(String, String, u64)]) {
    if took_in.is_empty() {
        return;
    }
    let said_so = took_in
        .iter()
        .map(|(at, sha256, bytes)| tisty_core::Op::AttachKept {
            d: tisty_core::event::Held::of(at.clone(), sha256.clone(), *bytes),
        })
        .collect();
    if let Err(e) = held(session).commit_all(said_so) {
        witness::warn(
            channel::SYNC,
            "bodies came in and the log was not told this machine now holds them",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
}

const SAID_EVERY: std::time::Duration = std::time::Duration::from_millis(250);
const KEPT_EVERY: std::time::Duration = std::time::Duration::from_secs(2);
const KEPT_AT_MOST: usize = 64;

#[derive(Clone, serde::Serialize)]
struct Stuck {
    code: &'static str,
    name: Option<String>,
}

#[derive(Clone, serde::Serialize)]
struct Bringing {
    stage: &'static str,
    done: usize,
    whole: usize,
    joining: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    up: Option<Up>,
}

#[derive(Clone, serde::Serialize)]
struct Up {
    part: u64,
    sent: u64,
    weighs: u64,
}

/// What landed is told in handfuls, so a round cut short still owns what it already brought.
pub(crate) struct Telling {
    app: tauri::AppHandle,
    kept: Vec<(String, String, u64)>,
    kept_at: std::time::Instant,
    pacing: Pacing,
    joining: bool,
}

#[derive(Default)]
struct Pacing {
    said: Option<(&'static str, std::time::Instant)>,
    unsaid: Option<Bringing>,
}

impl Pacing {
    fn told(&mut self, step: Bringing, now: std::time::Instant) -> Option<Bringing> {
        let quiet = self.said.is_some_and(|(was, at)| {
            was == step.stage && now.saturating_duration_since(at) < SAID_EVERY
        });
        // Held rather than dropped: a round paused right after it is otherwise left a step behind.
        if quiet && step.done < step.whole {
            self.unsaid = Some(step);
            return None;
        }
        self.said = Some((step.stage, now));
        self.unsaid = None;
        Some(step)
    }

    fn flushed(&mut self) -> Option<Bringing> {
        self.unsaid.take()
    }
}

impl Telling {
    pub(crate) fn new(app: tauri::AppHandle, joining: bool) -> Self {
        Self {
            app,
            kept: Vec::new(),
            kept_at: std::time::Instant::now(),
            pacing: Pacing::default(),
            joining,
        }
    }

    pub(crate) fn hear(&mut self, far: tisty_carrier::Reached) {
        match far {
            tisty_carrier::Reached::Log => {
                let _ = self.app.emit("carried", "log");
            }
            tisty_carrier::Reached::Papers => {
                let _ = self.app.emit("carried", "papers");
            }
            tisty_carrier::Reached::Along { stage, done, whole } => {
                let stage = match stage {
                    tisty_carrier::Stage::Log => "log",
                    tisty_carrier::Stage::Papers => "papers",
                    tisty_carrier::Stage::Attachments => "attachments",
                };
                self.told(stage, done, whole, None);
            }
            tisty_carrier::Reached::Sending {
                part,
                done,
                whole,
                sent,
                weighs,
            } => self.told("uploading", done, whole, Some(Up { part, sent, weighs })),
            tisty_carrier::Reached::Kept { at, sha256, bytes } => {
                self.kept.push((at, sha256, bytes));
                if self.kept.len() >= KEPT_AT_MOST || self.kept_at.elapsed() >= KEPT_EVERY {
                    self.flush();
                }
            }
        }
    }

    fn told(&mut self, stage: &'static str, done: usize, whole: usize, up: Option<Up>) {
        let step = Bringing {
            stage,
            done,
            whole,
            joining: self.joining,
            up,
        };
        if let Some(step) = self.pacing.told(step, std::time::Instant::now()) {
            let _ = self.app.emit("bringing", step);
        }
    }

    pub(crate) fn flush(&mut self) {
        if let Some(last) = self.pacing.flushed() {
            let _ = self.app.emit("bringing", last);
        }
        self.kept_at = std::time::Instant::now();
        if self.kept.is_empty() {
            return;
        }
        let session = self.app.state::<Mutex<Session>>();
        held(&session).fell_behind();
        said_now_held(&session, &std::mem::take(&mut self.kept));
    }
}

pub(crate) fn said_no_longer_held(session: &tauri::State<'_, Mutex<Session>>, let_go: &[String]) {
    if let_go.is_empty() {
        return;
    }
    let said_so = let_go
        .iter()
        .map(|at| tisty_core::Op::AttachLetGo { d: at.clone() })
        .collect();
    if let Err(e) = held(session).commit_all(said_so) {
        witness::warn(
            channel::SYNC,
            "copies were let go of and the log was not told",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
}

pub(crate) async fn catching_up(
    session: &tauri::State<'_, Mutex<Session>>,
    paths: &tisty_core::Paths,
    said: &'static str,
    channel: &'static str,
) -> Answer<()> {
    for _ in 0..2 {
        let at = paths.clone();
        let writes = held(session).writes();
        let fresh = elsewhere(move || session::projected(&at, writes))
            .await?
            .map_err(|e| blamed(channel, said, e))?;
        let mut session = held(session);
        session.adopt(fresh);
        if !session.behind() {
            break;
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn settle_in(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, OneAtATime>,
) -> Answer<Settling> {
    let here = env!("CARGO_PKG_VERSION");
    let speaking = held(&session).paths.clone();
    super::spoken::spoken(&session, &speaking).await?;
    crate::identity::seal_the_cloud(&session).await;
    crate::sealing::drive(app.clone());
    let (was, mut keeping, paths, home, store, alive, holds, owing, place) = {
        let session = held(&session);
        let was = session.config.opened_by.clone();
        if was.as_deref() == Some(here) {
            return Ok(Settling {
                ran: false,
                brought: false,
                agrees: true,
                was,
                stuck: None,
            });
        }
        (
            was,
            session.keeping(),
            session.paths.clone(),
            session.here(),
            session.paths.store(),
            session.alive(),
            session.config.holds(),
            crate::leaving::owing(&session.paths, &session.reach, session.config.sync.as_ref()),
            place_now(&session),
        )
    };

    let mut brought = false;
    let mut stuck = None;
    if let Some(carrier) = keeping.carrier.as_ref()
        && let Err(refusal) = heeded_first(carrier, &home, owing, place).await
    {
        stuck = Some(refusal);
        keeping.carrier = None;
    }
    let mut arrived = Vec::new();
    if keeping.chosen == tisty_carrier::Chosen::Later {
        stuck = Some(Refusal::of("syncLater"));
    }
    if stuck.is_none()
        && keeping.chosen == tisty_carrier::Chosen::Cloud
        && keeping.carrier.is_none()
    {
        stuck = held(&session).carrying().err();
    }
    let mut carried = keeping.carrier.is_none()
        && keeping.chosen != tisty_carrier::Chosen::Cloud
        && stuck.is_none();
    if let Some(carrier) = keeping.carrier
        && let Some(_done) = alone.inner().claim_round()
    {
        carried = true;
        let before = tisty_core::cache::fingerprint(&store);
        let pushing = (home.clone(), carrier.clone(), alive.clone());
        let mut telling = Telling::new(app.clone(), !carrier.been_here(&home));
        let carried = tauri::async_runtime::spawn_blocking(move || {
            let mut saying = |far| telling.hear(far);
            let done = carrier.carry(
                &home,
                tisty_carrier::Round {
                    way: tisty_carrier::Way::Both,
                    alive: &alive,
                    holds,
                    saying: &mut saying,
                },
            );
            telling.flush();
            done
        })
        .await;
        if let Ok(Ok(done)) = &carried {
            answering(&session, &done.to_answer(), pushing, holds).await;
        }
        brought = tisty_core::cache::fingerprint(&store) != before;
        match carried {
            Ok(Err(why)) => {
                let refusal = said(why);
                witness::warn(
                    channel::SYNC,
                    "the carry on opening did not finish",
                    &[("code", Fact::Code(refusal.code))],
                );
                // The next round takes the place's history on its own, and says so if it cannot.
                let quiet =
                    super::joining::will_adopt(&session, None, refusal.code, refusal.name.clone())
                        .await
                        .is_some();
                stuck = (!quiet).then_some(refusal);
            }
            Err(_) => witness::warn(channel::SYNC, "the carry on opening never ran", &[]),
            Ok(Ok(done)) => {
                said_no_longer_held(&session, &done.let_go);
                still_asked(&session, &done.undecided);
                arrived = done.arrived;
            }
        }
        let _ = app.emit("brought", ());
    }

    if brought {
        catching_up(
            &session,
            &paths,
            "the store would not project after carrying",
            channel::SYNC,
        )
        .await?;
    }
    let (books, since) = {
        let session = held(&session);
        (session.books_among(&arrived), session.writes())
    };
    let at = paths.clone();
    let read = elsewhere(move || tisty_core::tidy::bodies_of(&at, &books)).await?;
    held(&session).settle_what_came(&read, since);

    let at = paths.clone();
    let audit = elsewhere(move || tisty_core::cache::audit(&at.store(), at.cache()))
        .await?
        .map_err(|e| {
            witness::error(
                channel::CACHE,
                "the cache could not be audited on settling in",
                &[("why", Fact::Why(e.to_string()))],
            );
            match e {
                tisty_core::Error::UnsupportedVersion { .. } => Refusal::of("storeNewer"),
                _ => Refusal::of("internal"),
            }
        })?;
    let agrees = matches!(audit, tisty_core::cache::Audit::Agrees { .. });
    if !agrees {
        let _done = alone.inner().claim();
        let at = paths.clone();
        let writes = {
            let mut session = held(&session);
            if let Some(cache) = session.cache.as_mut() {
                cache.invalidate();
            }
            session.writes()
        };
        let fresh = elsewhere(move || session::projected(&at, writes))
            .await?
            .map_err(|e| {
                blamed(
                    channel::CACHE,
                    "the store would not project without a cache",
                    e,
                )
            })?;
        held(&session).adopt(fresh);
        if held(&session).behind() {
            catching_up(
                &session,
                &paths,
                "the store would not project without a cache",
                channel::CACHE,
            )
            .await?;
        }
    }

    if carried {
        held(&session).keep(|c| c.opened_by = Some(here.to_string()))?;
    }
    Ok(Settling {
        ran: true,
        brought,
        agrees,
        was,
        stuck,
    })
}

#[tauri::command(async)]
pub fn sync_state(session: tauri::State<'_, Mutex<Session>>) -> Answer<Carrying> {
    let (config, paths, open, archived, lists, let_go, keeping) = {
        let session = held(&session);
        (
            session.config.clone(),
            session.paths.clone(),
            session.state.matching(&Filter::default(), today()).len(),
            session
                .state
                .matching(
                    &Filter {
                        scope: Scope::Archived,
                        ..Default::default()
                    },
                    today(),
                )
                .len(),
            session.state.lists.len(),
            let_go_to(&session),
            session.keeping(),
        )
    };
    let held_at = tisty_carrier::place_of(config.sync.as_ref());
    let said = held_at.as_deref().map(told);

    Ok(Carrying {
        chosen: held_at.as_deref().map(|at| at.display().to_string()),
        keeper: said.as_ref().map(|one| one.keeper.clone()),
        kept_by: said.and_then(|one| one.named),
        asked: config.sync.is_some(),
        last: config.synced_at.map(|at| at.to_string()),
        heard: config.heard_at.map(|at| at.to_string()),
        open,
        archived,
        lists,
        attachments: report::attachments(paths.data()).files,
        weight: report::carried(paths.data())
            + report::also_weighed(paths.data(), let_go.as_deref()),
        carries: tisty_core::backup::AT_MOST,
        shared_was: config
            .once_shared()
            .and_then(|was| was.folder().map(|at| at.display().to_string())),
        shared_was_later: config.once_shared().is_some_and(|was| was.is_later()),
        later: keeping.chosen == tisty_carrier::Chosen::Later,
        mode: keeping.chosen.mode(),
        cloud: tisty_carrier::cloud_of(config.sync.as_ref()).map(|at| at.email.clone()),
        cloud_provider: tisty_carrier::cloud_of(config.sync.as_ref()).map(|at| at.provider.clone()),
        cloud_offered: crate::reaching::offered(),
        clouds: crate::reaching::clouds(),
        backed_up_at: config.backed_up_at.map(|at| at.to_string()),
        frees_space: keeping.carrier.is_some_and(|carrier| carrier.frees_space()),
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offering {
    key: String,
    named: String,
    at: Option<String>,
    into: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Told {
    keeper: String,
    named: Option<String>,
    into: String,
}

#[tauri::command(async)]
pub fn keepers() -> Vec<Offering> {
    tisty_core::keepers::offers()
        .into_iter()
        .map(|one| Offering {
            key: one.key.to_string(),
            named: one.named.to_string(),
            into: one.at.as_deref().map(|at| room(at).display().to_string()),
            at: one.at.map(|at| at.display().to_string()),
        })
        .collect()
}

#[tauri::command(async)]
pub fn keeper_of(at: String) -> Told {
    told(&std::path::PathBuf::from(at))
}

#[tauri::command(async)]
pub fn strays_at(at: String) -> Strays {
    match tisty_carrier::considering(at).unclaimed() {
        tisty_carrier::Holding::Whole => Strays::default(),
        tisty_carrier::Holding::Strays(adrift) => Strays {
            adrift,
            unreadable: false,
        },
        tisty_carrier::Holding::Unreadable => Strays {
            adrift: 0,
            unreadable: true,
        },
    }
}

#[derive(Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Strays {
    adrift: usize,
    unreadable: bool,
}

#[tauri::command(async)]
pub fn glimpse_kept(
    session: tauri::State<'_, Mutex<Session>>,
    at: String,
) -> Option<glimpse::Glimpse> {
    let cache = held(&session).paths.cache().to_path_buf();
    glimpse::kept(&cache, &at)
}

/// Only ever from a press of somebody's: the card draws itself out of the address until then.
#[tauri::command(async)]
pub async fn glimpse_fetch(
    session: tauri::State<'_, Mutex<Session>>,
    at: String,
) -> Answer<Option<glimpse::Glimpse>> {
    let cache = held(&session).paths.cache().to_path_buf();
    let asked = at.clone();
    let found = tauri::async_runtime::spawn_blocking(move || glimpse::fetch(&asked))
        .await
        .map_err(|_| Refusal::of("internal"))?;
    if let Some(one) = &found {
        glimpse::keep(&cache, &at, one);
    }
    Ok(found)
}

#[tauri::command(async)]
pub fn make_room(at: String) -> Answer<()> {
    std::fs::create_dir_all(&at).map_err(|e| Refusal::about("cannotWrite", e.to_string()))
}

pub(crate) fn let_go_to(session: &Session) -> Option<std::path::PathBuf> {
    session
        .dest()
        .filter(|_| session.config.holds() == tisty_core::config::Holds::Shared)
}

/// A cloud this machine never carried into holds nothing of its own, so it can be left like no way at all.
pub(crate) fn cloud_joined(session: &Session) -> bool {
    joined_on(session, session.config.sync.as_ref())
}

pub(crate) fn joined_on(session: &Session, way: Option<&tisty_core::config::Sync>) -> bool {
    tisty_carrier::cloud_of(way)
        .is_none_or(|at| tisty_carrier::cloud_joined(&session.reach.home_of(at), &session.here()))
}

#[tauri::command(async)]
pub fn choose_sync(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, OneAtATime>,
    dest: Option<String>,
) -> Answer<()> {
    {
        let _changing = alone.changing();
        let _turn = alone.claim();
        let after = choose(&session, dest)?;
        after.done();
    }
    let _ = app.emit("unstuck", ());
    Ok(())
}

/// Tasks and documents are kept first, the place left behind is told, and a place chosen again is the person's.
pub(crate) fn changed_to<F>(
    session: &mut Session,
    chosen: tisty_core::config::Sync,
    choosing: impl Fn(tisty_core::config::Sync) -> F,
) -> Answer<After>
where
    F: FnOnce(&mut tisty_core::Config) -> Option<Refusal>,
{
    let joins = Joins {
        rejoined: joined_on(session, Some(&chosen)),
        left: joined_on(session, session.config.sync.as_ref()),
    };
    changed_with(session, chosen, choosing, joins)
}

#[derive(Clone, Copy)]
pub(crate) struct Joins {
    pub(crate) rejoined: bool,
    pub(crate) left: bool,
}

/// What the change still owes its places, which may be across the network, so it is done once the session is let go of.
#[must_use]
pub(crate) struct After {
    paths: tisty_core::Paths,
    pub(crate) word: Option<(
        tisty_core::config::Sync,
        String,
        Option<tisty_carrier::Shared>,
    )>,
    pub(crate) owes_word: bool,
    pub(crate) unword: Option<tisty_carrier::Shared>,
}

impl After {
    pub(crate) fn done(self) {
        if let Some((left, said, old)) = self.word {
            crate::leaving::left_said(&self.paths, &left, &said, old);
        }
        if let Some(now) = self.unword {
            forget_word_in(&now);
        }
    }
}

pub(crate) fn forget_word_in(now: &tisty_carrier::Shared) {
    if let Err(why) = now.forget_word() {
        witness::warn(
            channel::SYNC,
            "a word that other machines moved away stayed in the place chosen again",
            &[("why", Fact::Why(format!("{why:?}")))],
        );
    }
}

pub(crate) fn changed_with<F>(
    session: &mut Session,
    chosen: tisty_core::config::Sync,
    choosing: impl Fn(tisty_core::config::Sync) -> F,
    joins: Joins,
) -> Answer<After>
where
    F: FnOnce(&mut tisty_core::Config) -> Option<Refusal>,
{
    let was = session
        .config
        .sync
        .clone()
        .filter(|was| !crate::leaving::same_place(was, &chosen));
    let changing = was.is_some() || session.config.sync.is_none();
    // Asked first on what is on disk, so a change that would be refused keeps no copy and pushes out no real one.
    let Some(on_disk) = session.settings_on_disk() else {
        return Err(Refusal::of("settingsUnreadable"));
    };
    if let Some(refused) = choosing(chosen.clone())(&mut on_disk.clone()) {
        session.config = on_disk;
        return Err(refused);
    }
    if changing {
        crate::leaving::backed_up(&session.paths)?;
    }
    let old = session.carrier();
    let told = |left: &tisty_core::config::Sync| match left.leaving() {
        tisty_core::config::Leaving::Free => false,
        tisty_core::config::Leaving::Cloud => joins.left,
        _ => true,
    };
    let owes_word = was.as_ref().is_some_and(told);
    let word = was.clone().filter(told).and_then(|left| {
        crate::leaving::word_for(&session.paths, &session.config, &left, &chosen)
            .map(|said| (left, said, old))
    });
    // Owed before the settings change, so a window closed right after still tells the place it left.
    if let Some((left, said, _)) = &word {
        crate::leaving::owe(&session.paths, left, said);
    }
    if let Err(refused) = session.keep_unless(choosing(chosen.clone())) {
        if let Some((left, _, _)) = &word {
            crate::leaving::owed_no_more(&session.paths, left);
        }
        return Err(refused);
    }
    super::relocating::pending_kept(&session.paths, None);
    if let Some(at) = tisty_carrier::cloud_of(was.as_ref()).filter(|_| !joins.left) {
        crate::answers::clouding::let_go_of(at);
    }
    crate::leaving::owed_no_more(&session.paths, &chosen);
    let a_place = chosen.place().is_some() || tisty_carrier::cloud_of(Some(&chosen)).is_some();
    let unword = (a_place && joins.rejoined)
        .then(|| session.carrier())
        .flatten();
    Ok(After {
        paths: session.paths.clone(),
        word,
        owes_word,
        unword,
    })
}

#[tauri::command]
pub async fn sync_now(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, OneAtATime>,
    way: Option<String>,
) -> Answer<Settled> {
    let Some(_done) = alone.inner().claim_round() else {
        return Ok(Settled {
            running: alone.inner().round_held_for(),
            carried: "busy",
            undecided: Vec::new(),
            unreadable: Vec::new(),
            disowned: Vec::new(),
            unconfirmed: Vec::new(),
            waiting: Vec::new(),
            astray: Vec::new(),
            unprojected: false,
            joined: Vec::new(),
            deferred: None,
            refused: None,
            adopted: false,
            owed: false,
        });
    };
    let began = jiff::Timestamp::now().as_second().unsigned_abs();
    let (was, home) = {
        let session = held(&session);
        let home = tisty_carrier::cloud_of(session.config.sync.as_ref())
            .map(|at| session.reach.home_of(at));
        (session.config.sync.clone(), home)
    };
    let mut done = carried_round(&app, &session, way.clone()).await;
    let (code, theirs) = held_apart(&done);
    if let Some(theirs) = super::joining::will_adopt(&session, None, code, theirs).await
        && super::joining::adopted_quietly(&session, theirs).await
    {
        done = carried_round(&app, &session, way).await;
        if let Ok(settled) = done.as_mut() {
            settled.adopted = true;
        }
    }
    if let Some(home) = home
        && let Some(kept) = noted(&home, &done, began)
        && let Ok(Settled {
            deferred: Some(waiting),
            ..
        }) = done.as_mut()
    {
        waiting.rounds = kept.rounds;
        waiting.since = kept.since;
    }
    let now = held(&session);
    let _ = app.emit(
        "brought",
        stuck_after(done.as_ref().err(), &was, &now.config.sync),
    );
    drop(now);
    done
}

fn held_apart(done: &Answer<Settled>) -> (&'static str, Option<String>) {
    match done {
        Ok(Settled {
            refused: Some(stuck),
            ..
        }) => (stuck.code, stuck.name.clone()),
        Ok(_) => ("", None),
        Err(refusal) => (refusal.code, refusal.name.clone()),
    }
}

/// This copy raised a place the builds before 1.30 no longer write in, and the person has not been told yet.
#[tauri::command(async)]
pub fn place_raised(session: tauri::State<'_, Mutex<Session>>) -> Option<&'static str> {
    tisty_carrier::raised(held(&session).paths.data()).then_some(tisty_carrier::NEEDS)
}

#[tauri::command]
pub fn place_raised_told(session: tauri::State<'_, Mutex<Session>>) {
    tisty_carrier::raised_told(held(&session).paths.data());
}

/// How a round with the cloud ended stays written beside its mirror, so Settings can say it later.
fn noted(
    home: &std::path::Path,
    done: &Answer<Settled>,
    began: u64,
) -> Option<tisty_carrier::LastRound> {
    let at = jiff::Timestamp::now().as_second().unsigned_abs();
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

// The place left behind is told first, and a place others left stops this machine before it writes there alone.
async fn heeded_first(
    carrier: &tisty_carrier::Shared,
    home: &tisty_carrier::Here,
    owing: Vec<crate::leaving::Owing>,
    place: String,
) -> Answer<()> {
    let (carrier, home) = (carrier.clone(), home.clone());
    tauri::async_runtime::spawn_blocking(move || {
        for owed in owing {
            owed.delivered();
        }
        let me = tisty_core::DeviceId(home.device.clone());
        match crate::leaving::heeded(carrier.word_left().as_deref(), &home.data, &me, &place) {
            Some(refusal) => Err(refusal),
            None => Ok(()),
        }
    })
    .await
    .map_err(|_| Refusal::of("internal"))?
}

fn place_now(session: &Session) -> String {
    session
        .config
        .sync
        .as_ref()
        .map(tisty_core::moved::place_of)
        .unwrap_or_default()
}

fn stuck_after(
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

struct Setting {
    carrier: tisty_carrier::Shared,
    paths: tisty_core::Paths,
    home: tisty_carrier::Here,
    store: std::path::PathBuf,
    alive: Vec<String>,
    holds: tisty_core::config::Holds,
    owing: Vec<crate::leaving::Owing>,
    place: String,
}

impl Setting {
    fn of(session: &Session, carrier: tisty_carrier::Shared) -> Self {
        Self {
            carrier,
            paths: session.paths.clone(),
            home: session.here(),
            store: session.paths.store(),
            alive: session.alive(),
            holds: session.config.holds(),
            owing: crate::leaving::owing(
                &session.paths,
                &session.reach,
                session.config.sync.as_ref(),
            ),
            place: place_now(session),
        }
    }
}

// The carrier that answered is the one the round sets out with; a place chosen meanwhile is asked in its turn.
fn setting_out(session: &Mutex<Session>) -> Answer<Setting> {
    let mut asked: Option<(Option<tisty_core::config::Sync>, tisty_carrier::Shared)> = None;
    loop {
        let (carrier, restored) = {
            let session = held(session);
            let carrier = session.carrying()?;
            let Some(restored) = restored_store(&session) else {
                return Ok(Setting::of(&session, carrier));
            };
            let way = session.config.sync.clone();
            if let Some((_, answered)) = asked.take_if(|(there, _)| *there == way) {
                return Ok(Setting::of(&session, answered));
            }
            asked = Some((way, carrier.clone()));
            (carrier, restored)
        };
        if went_back_on(Some(&restored), || carrier.theirs()) {
            let named = carrier.place().map(|at| at.display().to_string());
            return Err(Refusal::about("restoredApart", named.unwrap_or_default()));
        }
    }
}

/// Measured in release: a folder round over 65 000 events takes about 0.9 s; a cloud round waits on the network.
const SLOW_FOLDER: std::time::Duration = std::time::Duration::from_secs(10);
const SLOW_CLOUD: std::time::Duration = std::time::Duration::from_secs(60);

fn way_worded(way: tisty_carrier::Way) -> &'static str {
    match way {
        tisty_carrier::Way::Both => "both",
        tisty_carrier::Way::Push => "push",
        tisty_carrier::Way::Pull => "pull",
        tisty_carrier::Way::Again => "again",
    }
}

fn slow_carry(took: std::time::Duration, way: &'static str, to: &'static str) {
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

/// The minute of the last good round stays the same through a run of failures, so their lines still fold.
pub(crate) fn last_ok_said(at: Option<jiff::Timestamp>) -> Fact {
    match at {
        Some(at) => Fact::Id(at.strftime("%Y-%m-%dT%H:%MZ").to_string()),
        None => Fact::Word("never"),
    }
}

pub(crate) async fn carried_round(
    app: &tauri::AppHandle,
    session: &tauri::State<'_, Mutex<Session>>,
    way: Option<String>,
) -> Answer<Settled> {
    crate::identity::seal_the_cloud(session).await;
    crate::handed::tend(app.clone());
    let Setting {
        carrier,
        paths,
        home,
        store,
        alive,
        holds,
        owing,
        place,
    } = {
        let app = app.clone();
        elsewhere(move || setting_out(&app.state::<Mutex<Session>>())).await??
    };
    heeded_first(&carrier, &home, owing, place).await?;

    let before = tisty_core::cache::fingerprint(&store);
    let way = match way.as_deref() {
        Some("push") => tisty_carrier::Way::Push,
        Some("pull") => tisty_carrier::Way::Pull,
        Some("again") => tisty_carrier::Way::Again,
        _ => tisty_carrier::Way::Both,
    };

    let worded = way_worded(way);
    let last_ok = held(session).config.synced_at;
    let joining = !carrier.been_here(&home);
    let mut telling = Telling::new(app.clone(), joining);
    let pushing = (home.clone(), carrier.clone(), alive.clone());
    let heeding = {
        let session = held(session);
        tisty_carrier::cloud_of(session.config.sync.as_ref())
            .map(|at| (session.reach.home_of(at), at.provider.clone()))
    };
    let ours = heeding
        .as_ref()
        .and_then(|(cloud, _)| crate::sealing::stopped_here(app, cloud));
    // A slow or unreachable GitHub must not hold back the round it rides along with.
    let to = if heeding.is_some() { "cloud" } else { "folder" };
    if let Some((cloud, provider)) = heeding {
        std::thread::spawn(move || crate::reaching::heed(&cloud, &provider));
    }
    let began = std::time::Instant::now();
    let done = tauri::async_runtime::spawn_blocking(move || {
        let mut saying = |far| telling.hear(far);
        let done = carrier.carry(
            &home,
            tisty_carrier::Round {
                way,
                alive: &alive,
                holds,
                saying: &mut saying,
            },
        );
        telling.flush();
        done
    })
    .await;
    slow_carry(began.elapsed(), worded, to);
    let done = done
        .map_err(|_| Refusal::of("internal"))?
        .map_err(|trouble| sealing_here(said_carrying(&paths, trouble, last_ok), ours))?;
    answering(session, &done.to_answer(), pushing, holds).await;

    let moved = tisty_core::cache::fingerprint(&store) != before;
    said_no_longer_held(session, &done.let_go);
    still_asked(session, &done.undecided);
    if moved {
        catching_up(
            session,
            &paths,
            "the store would not project after syncing",
            channel::SYNC,
        )
        .await?;
    }
    #[cfg(tisty_flag = "relay")]
    super::relaying_record::tend(&mut held(session), tisty_core::relay::record::Pace::Hooks);
    let (job, was_swept) = {
        let session = held(session);
        let job = session.sweeping(false);
        let was = job.already();
        (job, was)
    };
    let at = paths.clone();
    let walked = elsewhere(move || {
        tisty_core::parcel::swept(at.data());
        tisty_core::attach::swept(at.data());
        job.walk()
    })
    .await?;

    let (books, since) = {
        let session = held(session);
        (session.books_among(&done.arrived), session.writes())
    };
    let at = paths.clone();
    let read = elsewhere(move || tisty_core::tidy::bodies_of(&at, &books)).await?;

    let seed = crate::identity::for_a_round(session).await;
    let mut session = held(session);
    session.settle_what_came(&read, since);
    session.swept(&was_swept, walked);
    if let Err(e) = session.take_a_seat() {
        witness::warn(
            channel::SYNC,
            "this machine could not put itself on the list",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
    if let Err(e) = session.say_its_version() {
        witness::warn(
            channel::SYNC,
            "this machine could not say which version it runs",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
    session.purge_due(jiff::Timestamp::now());
    crate::identity::after_a_round(&mut session, seed.as_ref());
    let owed = session.writes() != since;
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
    let heard = done.brought > 0;
    if synced_now(
        done.deferred.as_ref(),
        done.refused.is_some(),
        carried,
        moved,
    ) {
        let _ = session.keep(|c| {
            c.synced_at = Some(jiff::Timestamp::now());
            if heard {
                c.heard_at = c.synced_at;
            }
        });
    }
    let refused = done.refused.clone().map(|trouble| {
        let refusal = sealing_here(said_carrying(&paths, trouble, last_ok), ours);
        Stuck {
            code: refusal.code,
            name: refusal.name,
        }
    });
    Ok(Settled {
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
    })
}

fn sealing_here(refusal: Refusal, ours: Option<bool>) -> Refusal {
    let code = match (refusal.code, ours) {
        ("cloudSealing", Some(false)) => "cloudSealingHere",
        ("cloudSealing", Some(true)) => "cloudSealingStopped",
        _ => return refusal,
    };
    Refusal { code, ..refusal }
}

// A round left for later or stopped that moved nothing did not sync, so the window does not say it just did.
pub(crate) fn synced_now(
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
    carried: &'static str,
    /// Seconds the round this one was turned away by has run.
    #[serde(skip_serializing_if = "is_zero")]
    running: u64,
    undecided: Vec<String>,
    unreadable: Vec<String>,
    disowned: Vec<String>,
    unconfirmed: Vec<String>,
    waiting: Vec<String>,
    astray: Vec<String>,
    unprojected: bool,
    joined: Vec<String>,
    deferred: Option<Waiting>,
    /// What stopped the round after part of it went through, said as a refusal would be.
    refused: Option<Stuck>,
    /// This machine held only what it starts with and took the place's history without asking.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    adopted: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    owed: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Waiting {
    reason: &'static str,
    left: usize,
    names: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cause: Option<&'static str>,
    rounds: u32,
    since: u64,
}

fn is_zero(secs: &u64) -> bool {
    *secs == 0
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackedUp {
    pub bytes: u64,
    pub left_out: usize,
    pub left_out_bytes: u64,
}

#[tauri::command]
pub async fn back_up(
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, OneAtATime>,
    into: String,
) -> Answer<BackedUp> {
    let _done = alone.inner().waited(crate::ROUND_WAITED_OUT).await?;
    let (data, aside, also) = {
        let session = held(&session);
        (
            session.paths.data().to_path_buf(),
            session.paths.cache().to_path_buf(),
            let_go_to(&session),
        )
    };

    let at = std::path::PathBuf::from(&into);
    let made = tauri::async_runtime::spawn_blocking(move || {
        tisty_core::backup::write(&data, &at, &aside, also.as_deref())
    })
    .await
    .map_err(|_| Refusal::of("internal"))?
    .map_err(|e| {
        witness::error(
            channel::BACKUP,
            "the backup could not be written",
            &[("why", Fact::Why(e.to_string()))],
        );
        match e {
            tisty_core::Error::UnsupportedVersion { .. } => Refusal::of("storeNewer"),
            tisty_core::Error::TooBig => Refusal::of("tooBig"),
            _ => Refusal::about("cannotWrite", into),
        }
    })?;

    let now = jiff::Timestamp::now();
    let _ = held(&session).keep(|config| config.backed_up_at = Some(now));
    Ok(BackedUp {
        bytes: made.bytes,
        left_out: made.left_out,
        left_out_bytes: made.left_out_bytes,
    })
}

#[tauri::command(async)]
pub fn retire_attachment(
    session: tauri::State<'_, Mutex<Session>>,
    reference: String,
) -> Answer<()> {
    held(&session)
        .retire(&[reference], tisty_core::attach::Retired::Unused)
        .map(|_| ())
}

#[tauri::command(async)]
pub fn retire_attachments(
    session: tauri::State<'_, Mutex<Session>>,
    references: Vec<String>,
) -> Answer<usize> {
    held(&session).retire(&references, tisty_core::attach::Retired::Unused)
}

#[tauri::command]
pub async fn restore(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, OneAtATime>,
    from: String,
) -> Answer<usize> {
    let _done = alone.inner().waited(crate::ROUND_WAITED_OUT).await?;
    let paths = {
        let session = held(&session);
        // Attachments freed here live only in the cloud, and a backup laid over them would lose them.
        if session
            .carrier()
            .is_some_and(|carrier| carrier.frees_space())
        {
            return Err(Refusal::of("restoreCloudOff"));
        }
        session.paths.clone()
    };
    if super::relaying_retire::retire(&held(&session)) {
        let _ = carried_round(&app, &session, Some("push".to_string())).await;
    }

    let at = std::path::PathBuf::from(&from);
    let done = tauri::async_runtime::spawn_blocking(move || tisty_core::backup::read(&paths, &at))
        .await
        .map_err(|_| Refusal::of("internal"))?
        .map_err(|e| match e {
            tisty_core::Error::OtherStore { theirs } => Refusal::about("otherStore", theirs),
            tisty_core::Error::Io(why) => Refusal::about("restoreFailed", why.to_string()),
            tisty_core::Error::UnsupportedVersion { .. } => Refusal::of("storeNewer"),
            tisty_core::Error::TooBig => Refusal::of("tooBig"),
            other => crate::or_behind(&other, Refusal::about("cannotRead", from.clone())),
        })?;

    let fresh = elsewhere(Session::open).await?.map_err(|e| {
        blamed(
            channel::BACKUP,
            "the session would not reopen after a restore",
            e,
        )
    })?;
    *held(&session) = fresh;
    let _ = held(&session).keep(|config| config.tags_read = None);
    Ok(done.files)
}

#[tauri::command]
pub fn revealed(session: tauri::State<'_, Mutex<Session>>, path: String) -> Answer<()> {
    let at = std::path::Path::new(&path);

    let plain = at.components().next().is_none_or(|first| {
        !matches!(first, std::path::Component::Prefix(at) if !matches!(at.kind(), std::path::Prefix::Disk(_)))
    });
    if !plain || !at.is_absolute() {
        return Err(Refusal::about("cannotOpen", path));
    }

    let (data, config, shared) = {
        let session = held(&session);
        (
            session.paths.data().to_path_buf(),
            session.paths.config().to_path_buf(),
            session.place(),
        )
    };
    let ours: Vec<std::path::PathBuf> = [Some(data), Some(config), shared]
        .into_iter()
        .flatten()
        .collect();
    if !within(at, &ours) {
        return Err(Refusal::about("cannotOpen", path));
    }
    show(at, &path)
}

fn told(at: &std::path::Path) -> Told {
    let into = room(at).display().to_string();
    match tisty_core::keepers::keeper(at) {
        tisty_core::keepers::Keeper::Cloud(key) => Told {
            keeper: "cloud".into(),
            named: tisty_core::keepers::offers()
                .into_iter()
                .find(|one| one.key == key)
                .map(|one| one.named.to_string()),
            into,
        },
        tisty_core::keepers::Keeper::Away => Told {
            keeper: "away".into(),
            named: None,
            into,
        },
        tisty_core::keepers::Keeper::Plain => Told {
            keeper: "plain".into(),
            named: None,
            into,
        },
    }
}

#[path = "storing_arrived.rs"]
mod arrived;
use arrived::{read_stamped, retold};

type Pushing = (tisty_carrier::Here, tisty_carrier::Shared, Vec<String>);

async fn answering(
    session: &tauri::State<'_, Mutex<Session>>,
    files: &[String],
    (home, pusher, alive): Pushing,
    holds: tisty_core::config::Holds,
) {
    if files.is_empty() {
        return;
    }
    let docs = held(session).paths.docs();
    let asked = files.to_vec();
    let Ok(read) = elsewhere(move || read_stamped(&docs, &asked)).await else {
        return;
    };
    if retold(&mut held(session), read) == 0 {
        return;
    }
    let pushed = tauri::async_runtime::spawn_blocking(move || {
        let mut quiet = |_: tisty_carrier::Reached| {};
        pusher.carry(
            &home,
            tisty_carrier::Round {
                way: tisty_carrier::Way::Push,
                alive: &alive,
                holds,
                saying: &mut quiet,
            },
        )
    })
    .await;
    if !matches!(pushed, Ok(Ok(_))) {
        witness::warn(
            channel::SYNC,
            "a document was written down but not handed on yet",
            &[],
        );
    }
}

fn still_asked(session: &tauri::State<'_, Mutex<Session>>, undecided: &[tisty_carrier::Undecided]) {
    held(session).asked.extend(
        undecided
            .iter()
            .map(|one| (one.id.clone(), (one.theirs.clone(), one.mine.clone()))),
    );
}

#[cfg(test)]
#[path = "storing_test.rs"]
mod tests;
