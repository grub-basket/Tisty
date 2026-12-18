use std::sync::Mutex;

use tisty_core::api::tasks::view::{Filter, Scope};
use tisty_core::bug_report;
use tisty_core::witness::{self, Fact, channel};
use tisty_platform::{Folders, Identity};

use crate::platform::Current;
use crate::quick_keys::Bound;
use crate::{Answer, Refusal, Session, blamed, held, report, today};
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::documents::history;
use tisty_core::api::documents::trash;

#[tauri::command(async)]
pub fn rebuild(session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    let mut session = held(&session);
    tisty_core::cache::discard(session.paths.cache())
        .map_err(|e| blamed(channel::CACHE, "the cache could not be thrown away", e))?;
    session.cache = tisty_core::cache::Cache::open(session.paths.cache())
        .map_err(|e| blamed(channel::CACHE, "the cache could not be opened", e))?;
    session
        .reproject()
        .map_err(|e| blamed(channel::CACHE, "the store would not project", e))?;
    Ok(())
}

#[tauri::command(async)]
pub fn checked(session: tauri::State<'_, Mutex<Session>>) -> Answer<Reviewed> {
    let mut session = held(&session);
    let _ = session.reload();
    let audit =
        tisty_core::cache::audit(&session.paths.store(), session.paths.cache()).map_err(|e| {
            witness::error(
                channel::CACHE,
                "the cache could not be audited",
                &[("why", Fact::Why(e.to_string()))],
            );
            Refusal::of("internal")
        })?;

    let (adrift, unread) = session.checked_adrift();

    let kept = report::attachments(session.paths.data());
    let told = tisty_core::store::read_all(session.paths.store()).unwrap_or_default();
    let arrived = attach::arrivals(&told);
    let known = report::Known::of(&session.state);
    let mine = session.config.device_id.0.clone();
    let came = adrift
        .items
        .iter()
        .filter_map(|one| {
            report::came_of(&arrived, &one.at, &known, &mine).map(|came| (one.at.clone(), came))
        })
        .collect();
    let alive: Vec<String> = session
        .state
        .docs
        .values()
        .map(|one| one.file.clone())
        .collect();

    Ok(Reviewed {
        tasks: session.state.tasks.len(),
        lists: session.state.lists.len(),
        agrees: matches!(audit, tisty_core::cache::Audit::Agrees { .. }),
        loose: adrift.files(),
        loose_bytes: adrift.bytes,
        astray: adrift.items,
        came,
        unread,
        stranded: docs::strayed(
            &session.paths.docs(),
            &alive
                .iter()
                .cloned()
                .chain(trash::files(&session.state).map(str::to_owned))
                .collect::<Vec<_>>(),
        ),
        missing: docs::missing(&session.paths.docs(), &alive)
            .into_iter()
            .filter_map(|file| {
                let kept = session.state.docs.values().find(|one| one.file == file)?;
                let title = history::back(session.paths.data(), &file)
                    .map(|was| docs::titled(&was.body))
                    .unwrap_or_default();
                Some(Gone {
                    file,
                    title,
                    id: kept.id.to_string(),
                })
            })
            .collect(),
        events: told.len(),
        machines: report::machines(
            &told,
            session.config.device_id.0.as_str(),
            &known,
            &session.paths,
            session.histories().as_deref(),
        ),
        log_bytes: report::weighed(&session.paths.store()),
        docs_bytes: report::weighed(&session.paths.docs()),
        held_bytes: kept.bytes,
        held_files: kept.files,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gone {
    id: String,
    file: String,
    title: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reviewed {
    tasks: usize,
    lists: usize,
    agrees: bool,
    loose: usize,
    loose_bytes: u64,
    astray: Vec<attach::Astray>,
    came: std::collections::BTreeMap<String, report::Came>,
    unread: Option<String>,
    stranded: Vec<docs::Stray>,
    missing: Vec<Gone>,
    events: usize,
    machines: Vec<report::Machine>,
    log_bytes: u64,
    docs_bytes: u64,
    held_bytes: u64,
    held_files: usize,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paper {
    text: String,
    name: String,
}

/// The one text shown, copied and saved, so what a person reads is what they send.
#[tauri::command(async)]
pub fn report(
    session: tauri::State<'_, Mutex<Session>>,
    bound: tauri::State<'_, Bound>,
) -> Answer<Paper> {
    let (head, hidden, logs) = {
        let session = held(&session);
        (
            headed(&session, &bound),
            hiding(&session),
            witness::kept_files(&session.paths),
        )
    };
    let read: String = logs
        .iter()
        .filter_map(|one| std::fs::read(one).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let now = jiff::ZonedDateTime::now();
    Ok(Paper {
        text: bug_report::composed(&head, &read, &now, &hidden),
        name: named(&now),
    })
}

pub fn named(now: &jiff::ZonedDateTime) -> String {
    format!("tisty-report-{}.txt", now.strftime("%Y-%m-%d"))
}

fn hiding(session: &Session) -> bug_report::Hidden {
    let shown = |at: &std::path::Path| at.display().to_string();
    let mut hidden = bug_report::Hidden::default()
        .root(&shown(session.paths.data()), "<data>")
        .root(&shown(session.paths.config()), "<config>")
        .root(&shown(session.paths.cache()), "<cache>")
        .machine(&session.config.device_id.0)
        .user(Current.user_name());
    if let Some(at) = session.config.sync.as_ref().and_then(|one| one.place()) {
        hidden = hidden.root(&shown(at), "<folder>");
    }
    if let Some(home) = Current.home() {
        hidden = hidden.root(&shown(&home), "~");
    }
    hidden
}

fn headed(session: &Session, bound: &Bound) -> bug_report::Head {
    let store = session.paths.store();
    let audit = tisty_core::cache::audit(&store, session.paths.cache());
    let (adrift, unread) = session.checked_adrift();
    let kept = report::attachments(session.paths.data());
    let archived = session
        .state
        .matching(
            &Filter {
                scope: Scope::Archived,
                ..Default::default()
            },
            today(),
        )
        .len();
    let mut channel = vec![report::installed(
        crate::update::route().route,
        crate::update::from_a_mount(),
    )];
    if cfg!(debug_assertions) {
        channel.push("dev");
    }
    if tisty_core::paths::profile().is_some() {
        channel.push("sandbox");
    }
    let runs = crate::runs::kept();
    let loose = match unread {
        Some(_) => "loose files unchecked".to_string(),
        None => format!("{} loose ({})", adrift.files(), megabytes(adrift.bytes)),
    };
    let quiet = session.config.muted();
    let notices: Vec<&str> = ["screen", "chime"]
        .into_iter()
        .filter(|one| !quiet.iter().any(|q| q == one))
        .collect();

    bug_report::Head {
        app: format!(
            "{} · {} · {} · build {}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH,
            channel.join(" · "),
            env!("TISTY_BUILD"),
        ),
        system: Current.os_version(),
        runtime: format!(
            "Tauri {} · WebView {} · schema {}",
            tauri::VERSION,
            tauri::webview_version().unwrap_or_else(|_| "unknown".into()),
            tisty_core::event::SCHEMA_VERSION,
        ),
        up: crate::runs::up().map(|up| bug_report::span(up.as_secs())),
        last_update: runs
            .as_ref()
            .and_then(|runs| {
                let when = jiff::Timestamp::from_second(runs.updated?).ok()?;
                Some(format!(
                    "{} from {}",
                    when.to_zoned_datetime(jiff::tz::TimeZone::system())
                        .strftime("%Y-%m-%d %H:%M"),
                    runs.updated_from.as_deref()?
                ))
            })
            .unwrap_or_else(|| "none recorded".into()),
        data: format!(
            "{} · {} open tasks · {} archived · {} docs · {} lists · {} tags · {} attachments ({}) · {loose} · {} events from {} machines · cache {}",
            if session.paths.the_persons_own() {
                "usual folder"
            } else {
                "own folder"
            },
            session.state.matching(&Filter::default(), today()).len(),
            archived,
            session.state.docs.len(),
            session.state.ordered_lists().len(),
            session.state.tags().len(),
            kept.files,
            megabytes(kept.bytes),
            tisty_core::store::read_all(&store).map_or(0, |all| all.len()),
            report::devices(&store),
            match audit {
                Ok(tisty_core::cache::Audit::Agrees { .. }) => "agrees",
                Ok(tisty_core::cache::Audit::Stale { .. }) => "stale",
                Ok(tisty_core::cache::Audit::Diverged { .. }) => "diverged",
                _ => "none",
            },
        ),
        sync: synced(session.config.sync.as_ref()),
        settings: format!(
            "notices {} · assistant door {} · shortcut {} · last backup {} · language {} · zone {} · log {}",
            if notices.is_empty() {
                "none".to_string()
            } else {
                notices.join(", ")
            },
            if session.seated_agent().is_some() {
                "open"
            } else {
                "shut"
            },
            bound
                .held(crate::quick_keys::Door::Task)
                .unwrap_or_else(|| "none".into()),
            session.config.backed_up_at.map_or_else(
                || "never".to_string(),
                |at| at
                    .to_zoned_datetime(jiff::tz::TimeZone::system())
                    .strftime("%Y-%m-%d")
                    .to_string()
            ),
            session
                .locale
                .clone()
                .or_else(sys_locale::get_locale)
                .unwrap_or_else(|| "?".into()),
            jiff::tz::TimeZone::system().iana_name().unwrap_or("?"),
            if witness::keeping_all() {
                "all"
            } else {
                "usual"
            },
        ),
    }
}

/// How a machine syncs, by kind alone: a folder, an account and an address stay out.
pub fn synced(sync: Option<&tisty_core::config::Sync>) -> String {
    sync.map_or_else(|| "none".into(), tisty_core::config::Sync::kind_said)
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

#[tauri::command(async)]
pub fn keep_report(at: String, text: String) -> Answer<()> {
    // Some dialogs hand back the name as typed, without the kind the filter offered.
    let path = match std::path::Path::new(&at).extension() {
        Some(kind) if kind.eq_ignore_ascii_case("txt") => std::path::PathBuf::from(&at),
        _ => std::path::PathBuf::from(format!("{at}.txt")),
    };
    std::fs::write(&path, text.as_bytes()).map_err(|e| {
        blamed(
            channel::WINDOW,
            "the report would not be written",
            tisty_core::Error::Io(e),
        )
    })?;
    let _ = tisty_core::paths::ours_alone(&path);
    Ok(())
}

#[cfg(test)]
#[path = "reporting_test.rs"]
mod tests;
