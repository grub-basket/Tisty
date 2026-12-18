use std::path::Path;
use tisty_core::api::documents::attach;
use tisty_core::api::syncing::backup;
use tisty_core::api::syncing::vouched;

pub fn installed(route: crate::update::Route, mounted: bool) -> &'static str {
    match route {
        _ if mounted => "disk",
        crate::update::Route::Store => "store",
        crate::update::Route::Brew => "brew",
        crate::update::Route::Download => "download",
    }
}

pub fn also_weighed(data: &Path, also: Option<&Path>) -> u64 {
    let Some(also) = also else {
        return 0;
    };
    fn missing(from: &Path, at: &Path, data: &Path) -> u64 {
        let Ok(entries) = std::fs::read_dir(at) else {
            return 0;
        };
        entries
            .filter_map(|one| one.ok())
            .map(|one| match one.file_type() {
                Ok(kind) if kind.is_dir() => missing(from, &one.path(), data),
                Ok(kind) if kind.is_file() => one
                    .path()
                    .strip_prefix(from)
                    .ok()
                    .filter(|rest| !data.join(rest).exists())
                    .filter(|rest| backup::carried_alone(from, &from.join(rest)))
                    .and_then(|_| one.metadata().ok())
                    .map(|m| m.len())
                    .unwrap_or(0),
                _ => 0,
            })
            .sum()
    }
    missing(also, &also.join("attachments"), data)
}

pub fn weighed(root: &Path) -> u64 {
    weighed_if(root, &|_| true)
}

fn weighed_if(root: &Path, keep: &dyn Fn(&Path) -> bool) -> u64 {
    let Ok(entries) = std::fs::read_dir(root) else {
        return 0;
    };
    entries
        .filter_map(|one| one.ok())
        .map(|one| match one.file_type() {
            Ok(kind) if kind.is_dir() => weighed_if(&one.path(), keep),
            Ok(_) if keep(&one.path()) => one.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

// What is weighed is what a move or a backup carries, never whatever else shares the folder.
pub fn carried(data: &Path) -> u64 {
    backup::CARRIED
        .iter()
        .map(|one| match *one {
            "docs" | "attachments" => {
                weighed_if(&data.join(one), &|at| backup::carried_alone(data, at))
            }
            _ => weighed(&data.join(one)),
        })
        .sum()
}

pub struct Held {
    pub files: usize,
    pub bytes: u64,
}

pub fn attachments(root: &Path) -> Held {
    let mut held = Held { files: 0, bytes: 0 };
    let Ok(files) = std::fs::read_dir(root.join(attach::SHED)) else {
        return held;
    };
    for file in files.filter_map(|one| one.ok()) {
        let Ok(told) = file.metadata() else {
            continue;
        };
        if told.is_file() {
            held.files += 1;
            held.bytes += told.len();
        }
    }
    held
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Machine {
    pub id: String,
    pub called: String,
    /// What the computer calls itself, said by that machine; the tree nickname stands in otherwise.
    pub name: Option<String>,
    pub os: Option<String>,
    pub when: i64,
    pub since: i64,
    pub mine: bool,
    pub signs: Option<String>,
    pub code: Option<String>,
    pub confirmed: Option<String>,
    pub confirmed_when: u64,
    pub carried: bool,
    pub rotated: bool,
    /// The computer an assistant runs on, so a person knows where to read its code.
    pub host: Option<String>,
    /// What the last round did with its history. Only the round knows this; the two keys above
    /// can agree while the folder is being refused.
    pub turned_away: Option<String>,
}

pub struct Known<'a> {
    pub gone: &'a std::collections::BTreeSet<tisty_core::DeviceId>,
    pub assistants: &'a std::collections::BTreeSet<tisty_core::DeviceId>,
    pub keys: &'a std::collections::BTreeMap<tisty_core::DeviceId, String>,
    pub named: &'a std::collections::BTreeMap<tisty_core::DeviceId, tisty_core::Named>,
    pub hosts: &'a std::collections::BTreeMap<tisty_core::DeviceId, tisty_core::DeviceId>,
}

impl<'a> Known<'a> {
    pub fn of(state: &'a tisty_core::State) -> Self {
        Self {
            gone: &state.dropped,
            assistants: &state.assistants,
            keys: &state.keys,
            named: &state.named,
            hosts: &state.hosts,
        }
    }
}

pub fn machines(
    told: &[tisty_core::event::Event],
    mine: &str,
    known: &Known,
    paths: &tisty_core::Paths,
    dest: Option<&std::path::Path>,
) -> Vec<Machine> {
    let data = paths.data();
    let stood = vouched::all_confirmed(data);
    let away = tisty_carrier::turned::of(data);
    // The log keeps the first key a machine published and never another, so for this machine the
    // claim can be years stale while the key on disk is what it actually signs with.
    let ours = tisty_core::signing::shown_kept(paths, &tisty_core::DeviceId(mine.to_string()));
    // What a waiting machine says of itself sits in the very history that waits, never in the state.
    let waiting = |who: &tisty_core::DeviceId| {
        away.get(&who.0) == Some(&tisty_carrier::turned::Away::Unconfirmed)
    };
    let introduced = |who: &tisty_core::DeviceId| match (waiting(who), dest) {
        (true, Some(at)) => tisty_core::store::introduced::introduced_in(
            &at.join(tisty_carrier::STORE).join(&who.0),
            who,
        ),
        _ => Default::default(),
    };
    let mut span: std::collections::BTreeMap<&tisty_core::DeviceId, (i64, i64)> =
        Default::default();
    for one in told {
        let when = one.timestamp.as_second();
        span.entry(&one.device)
            .and_modify(|(first, last)| {
                *first = (*first).min(when);
                *last = (*last).max(when);
            })
            .or_insert((when, when));
    }
    let seen = |who: &tisty_core::DeviceId, when: i64, since: i64| {
        let said = introduced(who);
        let signs = match who.0 == mine {
            true => ours.clone().or_else(|| known.keys.get(who).cloned()),
            false => known.keys.get(who).cloned().or(said.key),
        };
        let named = known.named.get(who).cloned().or(said.named);
        let host = said
            .host
            .or_else(|| known.hosts.get(who).cloned())
            .map(|of| called(&of, known.named));
        Machine {
            id: who.0.clone(),
            called: tisty_core::config::nicknamed(&who.0),
            name: named.as_ref().map(|one| one.name.clone()),
            os: named.and_then(|one| one.os),
            when,
            since: said.since.map_or(since, |at| at.as_second()),
            mine: who.0 == mine,
            code: signs.as_deref().and_then(tisty_core::signing::spoken),
            signs,
            confirmed: stood.get(who).map(|one| one.key.clone()),
            confirmed_when: stood.get(who).map_or(0, |one| one.when),
            carried: stood.get(who).is_some_and(|one| one.carried),
            rotated: stood.get(who).is_some_and(|one| one.was.is_some()),
            host,
            turned_away: away.get(&who.0).map(|one| match one {
                tisty_carrier::turned::Away::Disowned => "disowned".to_string(),
                tisty_carrier::turned::Away::Unreadable => "unreadable".to_string(),
                tisty_carrier::turned::Away::Unconfirmed => "unconfirmed".to_string(),
            }),
        }
    };

    let mut all: Vec<Machine> = span
        .iter()
        .filter(|(who, _)| {
            !known.gone.contains(**who) && (!known.assistants.contains(**who) || waiting(who))
        })
        .map(|(who, (first, last))| seen(who, *last, *first))
        .collect();
    for (whose, away) in &away {
        let who = tisty_core::DeviceId(whose.clone());
        if *away != tisty_carrier::turned::Away::Unconfirmed
            || all.iter().any(|one| &one.id == whose)
            || !tisty_core::store::is_device_name(whose)
            || known.gone.contains(&who)
        {
            continue;
        }
        all.push(seen(&who, 0, 0));
    }
    all.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| a.id.cmp(&b.id)));
    all
}

pub fn devices(store: &Path) -> usize {
    std::fs::read_dir(store)
        .map(|entries| {
            entries
                .filter_map(|one| one.ok())
                .filter(|one| one.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
                .count()
        })
        .unwrap_or(0)
}

// The computer a person knows: an assistant writes as a device of its own, so it is named by where it runs.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Came {
    how: Option<String>,
    machine: String,
    mine: bool,
    when: i64,
}

pub fn came_of(
    arrived: &std::collections::BTreeMap<String, attach::Arrival>,
    at: &str,
    known: &Known,
    mine: &str,
) -> Option<Came> {
    let one = arrived.get(at)?;
    let host = known.hosts.get(&one.by).unwrap_or(&one.by);
    Some(Came {
        how: one.came.clone(),
        machine: called(host, known.named),
        mine: host.0 == mine,
        when: one.when.as_second(),
    })
}

fn called(
    who: &tisty_core::DeviceId,
    named: &std::collections::BTreeMap<tisty_core::DeviceId, tisty_core::Named>,
) -> String {
    match named.get(who) {
        Some(one) => one.name.clone(),
        None => tisty_core::config::nicknamed(&who.0),
    }
}

#[cfg(test)]
#[path = "report_test.rs"]
mod tests;
