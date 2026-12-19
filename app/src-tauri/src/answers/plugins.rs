use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tisty_plugin::install::{self, Path as Way};
use tisty_plugin::manifest::{Permission, Reach};
use tisty_plugin::package::Package;
use tisty_plugin::permission::{Class, Narrowing, rule_of};
use tisty_plugin::record::{Grant, Installed, PACKAGES, RECORDS};
use tisty_plugin::safe::{LAUNCHES, Launches};
use tisty_plugin::trust::{Provenance, Roots};
use tisty_plugin::{Admission, Refusal as Refused, admit, api::SERVED};

use crate::platform::{Current, PluginFrames};
use crate::{Answer, Refusal, Session, elsewhere, held};

const MOST_FILES: usize = 2_000;
const MOST_BYTES: u64 = 64 * 1024 * 1024;

/// The package last looked at, so installing takes exactly what the dialog judged.
#[derive(Default)]
pub struct Looking(Mutex<Option<Judged>>);

pub struct Judged {
    admission: Admission,
    package: Package,
    folder: PathBuf,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    key: String,
    id: String,
    required: bool,
    class: &'static str,
    changes_tisty: bool,
    reach: Reach,
    chosen: Option<&'static str>,
    within: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Warning {
    class: &'static str,
    ids: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub print: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub provenance: &'static str,
    pub official: bool,
    pub required: Vec<Asked>,
    pub optional: Vec<Asked>,
    pub withheld: Vec<Asked>,
    pub warned_all: Option<Warning>,
    pub warned_required: Option<Warning>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Looked {
    Card(Box<Card>),
    Refused {
        code: &'static str,
        about: Option<String>,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    id: String,
    name: String,
    version: String,
    provenance: &'static str,
    official: bool,
    standing: &'static str,
    why: Option<&'static str>,
    failed: bool,
    granted: Vec<Asked>,
    off: Vec<Asked>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    community: bool,
    plugins: Vec<Row>,
}

/// Every refusal of the core lands on a word the window has a text for: a new one does not build until it does.
pub fn code(refused: &Refused) -> (&'static str, Option<String>) {
    match refused {
        Refused::NoManifest
        | Refused::BadPath(_)
        | Refused::SamePath(_)
        | Refused::BadHash(_)
        | Refused::Unreadable(_)
        | Refused::BadId(_)
        | Refused::BadName(_)
        | Refused::BadDescription
        | Refused::BadVersion(_)
        | Refused::ApiUnreadable(_)
        | Refused::MustBeOptional(_)
        | Refused::Unfitting { .. }
        | Refused::BadHost(_)
        | Refused::BadTarget(_)
        | Refused::TooManyTargets(_)
        | Refused::Repeated(_)
        | Refused::EmptyTheme
        | Refused::UnknownToken(_)
        | Refused::BadColor { .. }
        | Refused::PartPalette(_)
        | Refused::LowContrast { .. }
        | Refused::GuideMissing
        | Refused::GuideUnasked
        | Refused::BadGuide { .. }
        | Refused::ContributionUnasked { .. }
        | Refused::TooManyContributions { .. }
        | Refused::BadContribution { .. }
        | Refused::BadLocale { .. }
        | Refused::EntryMissing(_) => ("malformed", None),
        Refused::ArchiveUnreadable(_) => ("unreadable", None),
        Refused::ArchiveLink(_) | Refused::ArchiveTooBig(_) => ("tooMuch", None),
        Refused::ApiMajor(version) => ("apiOther", Some(version.to_string())),
        Refused::ApiAhead(version) => ("apiAhead", Some(version.to_string())),
        Refused::UnknownPermission(id) | Refused::WrongClass { id, .. } => {
            ("unknownPermission", Some(id.clone()))
        }
        Refused::ReservedId(id) => ("reserved", Some(id.clone())),
        Refused::WarningUnread(id) => ("warningUnread", Some(id.clone())),
        Refused::AlreadyInstalled(id) => ("alreadyInstalled", Some(id.clone())),
        Refused::NotOffered(id) => ("notOffered", Some(id.clone())),
        Refused::OtherPlugin(_) | Refused::NotNewer(_) | Refused::LowerProvenance { .. } => {
            ("notAnUpdate", None)
        }
        Refused::Seal { .. } => ("seal", None),
        Refused::OverCeiling { id, .. } => ("overCeiling", Some(id.clone())),
    }
}

fn told(refused: &Refused) -> Refusal {
    let (code, about) = code(refused);
    Refusal::told(code, about)
}

const fn class_name(class: Class) -> &'static str {
    match class {
        Class::Minimal => "minimal",
        Class::Medium => "medium",
        Class::Risky => "risky",
        Class::Critical => "critical",
    }
}

const fn provenance_name(provenance: Provenance) -> &'static str {
    match provenance {
        Provenance::Loose => "loose",
        Provenance::Listed => "listed",
        Provenance::Reviewed => "reviewed",
        Provenance::ReviewedToChangeTisty => "reviewedToChangeTisty",
    }
}

// The diary is a reach of its own, never a folder the person picks.
fn chosen_as(id: &str, reach: &Reach) -> Option<&'static str> {
    if *reach == Reach::Diary {
        return None;
    }
    match rule_of(id)?.narrowing {
        Narrowing::OptionalList => Some("list"),
        Narrowing::OptionalFolder => Some("folder"),
        Narrowing::Nothing | Narrowing::RequiredHosts | Narrowing::RequiredEvent => None,
    }
}

// A manifest may ask one permission twice with another reach, so the window names each by both.
pub fn key_of(id: &str, reach: &Reach) -> String {
    format!("{id} {}", serde_json::to_string(reach).unwrap_or_default())
}

fn asked(permission: &Permission) -> Asked {
    Asked {
        key: key_of(permission.rule.id, &permission.reach),
        id: permission.rule.id.to_owned(),
        required: permission.required,
        class: class_name(permission.rule.class),
        changes_tisty: permission.rule.changes_tisty,
        reach: permission.reach.clone(),
        chosen: chosen_as(permission.rule.id, &permission.reach),
        within: None,
    }
}

fn granted(grant: &Grant) -> Asked {
    let rule = rule_of(&grant.id);
    Asked {
        key: key_of(&grant.id, &grant.reach),
        id: grant.id.clone(),
        required: grant.required,
        class: rule.map_or("critical", |rule| class_name(rule.class)),
        changes_tisty: rule.is_some_and(|rule| rule.changes_tisty),
        reach: grant.reach.clone(),
        chosen: chosen_as(&grant.id, &grant.reach),
        within: grant.within.clone(),
    }
}

fn warning<'a>(
    official: bool,
    permissions: impl Iterator<Item = &'a Permission>,
) -> Option<Warning> {
    if official {
        return None;
    }
    let warned: Vec<&Permission> = permissions
        .filter(|one| one.rule.class >= Class::Risky)
        .collect();
    let class = warned.iter().map(|one| one.rule.class).max()?;
    Some(Warning {
        class: class_name(class),
        ids: warned.iter().map(|one| one.rule.id.to_owned()).collect(),
    })
}

fn refused(refusal: &Refused) -> Looked {
    let (code, about) = code(refusal);
    Looked::Refused { code, about }
}

fn spoken(code: &'static str) -> Looked {
    Looked::Refused { code, about: None }
}

fn read_folder(root: &Path) -> std::io::Result<Option<BTreeMap<String, Vec<u8>>>> {
    let mut found = BTreeMap::new();
    let mut weighed = 0u64;
    let mut waiting = vec![root.to_path_buf()];
    while let Some(folder) = waiting.pop() {
        for entry in std::fs::read_dir(&folder)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                return Ok(None);
            }
            let path = entry.path();
            if kind.is_dir() {
                waiting.push(path);
                continue;
            }
            if found.len() >= MOST_FILES {
                return Ok(None);
            }
            let Ok(inside) = path.strip_prefix(root) else {
                return Ok(None);
            };
            let named: Vec<&str> = inside
                .components()
                .filter_map(|part| part.as_os_str().to_str())
                .collect();
            if named.len() != inside.components().count() {
                return Ok(None);
            }
            let room = MOST_BYTES - weighed;
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(
                &mut std::io::Read::take(std::fs::File::open(&path)?, room + 1),
                &mut bytes,
            )?;
            weighed += bytes.len() as u64;
            if weighed > MOST_BYTES {
                return Ok(None);
            }
            found.insert(named.join("/"), bytes);
        }
    }
    Ok(Some(found))
}

fn records_at(cache: &Path) -> PathBuf {
    cache.join(RECORDS)
}

fn installed(cache: &Path) -> Vec<Installed> {
    let Ok(entries) = std::fs::read_dir(records_at(cache)) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let stem = path.file_stem()?.to_str()?.to_owned();
            let record: Installed = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
            (path.extension()? == "json"
                && record.id == stem
                && tisty_plugin::manifest::id_well_formed(&record.id))
            .then_some(record)
        })
        .collect()
}

fn community_on(session: &Session) -> bool {
    session.config.plugins_community.unwrap_or(false)
}

fn looked_at(folder: &Path, community: bool, cache: &Path) -> (Looked, Option<Judged>) {
    let mut judged = None;
    let looked = judging(folder, community, cache, &mut judged);
    (looked, judged)
}

fn judging(folder: &Path, community: bool, cache: &Path, judged: &mut Option<Judged>) -> Looked {
    let contents = match read_folder(folder) {
        Ok(Some(contents)) => contents,
        Ok(None) => return spoken("tooMuch"),
        Err(_) => return spoken("unreadable"),
    };
    let package = match Package::from_contents(contents) {
        Ok(package) => package,
        Err(why) => return refused(&why),
    };
    let roots = Roots {
        maker: tisty_core::api::documents::guide_seal::MAKER_ROOT,
        directory: "",
    };
    let admission = match admit(&package, roots, &[]) {
        Ok(admission) => admission,
        Err(why) => return refused(&why),
    };
    let manifest = admission.manifest();
    if installed(cache).iter().any(|one| one.id == manifest.id) {
        return refused(&Refused::AlreadyInstalled(manifest.id.clone()));
    }
    if !admission.is_official() && !community {
        return spoken("communityOff");
    }
    let official = admission.is_official();
    let card = Looked::Card(Box::new(Card {
        print: admission.print().to_owned(),
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        version: manifest.version.to_string(),
        description: manifest.description.clone(),
        provenance: provenance_name(admission.provenance()),
        official,
        required: admission.required().map(asked).collect(),
        optional: admission.optional().map(asked).collect(),
        withheld: admission.withheld().iter().map(asked).collect(),
        warned_all: warning(official, admission.offered().iter()),
        warned_required: warning(official, admission.required()),
    }));
    *judged = Some(Judged {
        admission,
        package,
        folder: folder.to_path_buf(),
    });
    card
}

#[tauri::command]
pub async fn plugin_look(
    folder: String,
    session: tauri::State<'_, Mutex<Session>>,
    looking: tauri::State<'_, Looking>,
) -> Answer<Looked> {
    if !Current.frames_held_apart() {
        return Ok(spoken("unsupported"));
    }
    let (community, cache) = {
        let now = held(&session);
        (community_on(&now), now.paths.cache().to_path_buf())
    };
    let at = PathBuf::from(folder);
    let (looked, judged) = elsewhere(move || looked_at(&at, community, &cache)).await?;
    *looking
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = judged;
    Ok(looked)
}

fn way(said: &str) -> Answer<Way> {
    match said {
        "all" => Ok(Way::All),
        "required" => Ok(Way::RequiredOnly),
        _ => Err(Refusal::of("invalid")),
    }
}

fn narrow(grant: &mut Grant, picked: Option<&String>, state: &tisty_core::State) -> Answer<()> {
    let Some(kind) = chosen_as(&grant.id, &grant.reach) else {
        return Ok(());
    };
    let exists = |id: &str| match kind {
        "list" => id
            .parse()
            .is_ok_and(|id| state.lists.get(&id).is_some_and(|list| !list.archived)),
        _ => id.parse().is_ok_and(|id| {
            state
                .folders
                .get(&id)
                .is_some_and(|folder| !folder.archived)
        }),
    };
    match (picked, &grant.reach) {
        (Some(id), _) if exists(id) => grant.within = Some(id.clone()),
        (Some(_), _) => return Err(Refusal::of("scopeGone")),
        (None, Reach::Everything) => {}
        (None, _) => return Err(Refusal::of("scopeMissing")),
    }
    Ok(())
}

fn narrowed(
    record: &mut Installed,
    within: &BTreeMap<String, String>,
    state: &tisty_core::State,
) -> Answer<()> {
    record
        .granted
        .iter_mut()
        .try_for_each(|grant| narrow(grant, within.get(&key_of(&grant.id, &grant.reach)), state))
}

fn changed() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "the folder changed since it was looked at",
    )
}

// Each file is read again and held to the hash the dialog judged, so a folder changed since installs nothing.
fn copied(part: &Path, judged: &Judged) -> std::io::Result<()> {
    for (file, hash) in judged.package.files() {
        let bytes = std::fs::read(judged.folder.join(file)).map_err(|why| {
            if why.kind() == std::io::ErrorKind::NotFound {
                changed()
            } else {
                why
            }
        })?;
        if tisty_plugin::package::sha256(&bytes) != *hash {
            return Err(changed());
        }
        let to = part.join(file);
        if let Some(up) = to.parent() {
            std::fs::create_dir_all(up)?;
        }
        std::fs::write(&to, bytes)?;
    }
    Ok(())
}

fn written(cache: &Path, record: &Installed, judged: &Judged) -> std::io::Result<()> {
    let home = cache.join(PACKAGES);
    let part = home.join(format!("{}.part", record.id));
    let _ = std::fs::remove_dir_all(&part);
    if let Err(why) = copied(&part, judged) {
        let _ = std::fs::remove_dir_all(&part);
        return Err(why);
    }
    let at = home.join(&record.id);
    let _ = std::fs::remove_dir_all(&at);
    std::fs::rename(&part, &at)?;
    let records = records_at(cache);
    std::fs::create_dir_all(&records)?;
    std::fs::write(
        records.join(format!("{}.json", record.id)),
        serde_json::to_vec_pretty(record)?,
    )
}

/// Closing the dialog without installing lets go of what it judged.
#[tauri::command]
pub fn plugin_forget(looking: tauri::State<'_, Looking>) {
    *looking
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

#[tauri::command]
pub async fn plugin_install(
    print: String,
    path: String,
    warning_read: bool,
    within: BTreeMap<String, String>,
    session: tauri::State<'_, Mutex<Session>>,
    looking: tauri::State<'_, Looking>,
) -> Answer<String> {
    let judged = looking
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .filter(|kept| kept.admission.print() == print)
        .ok_or_else(|| Refusal::of("lookAgain"))?;
    let (cache, chosen) = {
        let now = held(&session);
        let cache = now.paths.cache().to_path_buf();
        let chosen = chosen_record(
            &judged,
            &path,
            warning_read,
            &within,
            community_on(&now),
            &cache,
            &now.state,
        );
        (cache, chosen)
    };
    let record = match chosen {
        Ok(record) => record,
        Err(refusal) => {
            *looking
                .0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(judged);
            return Err(refusal);
        }
    };
    let id = record.id.clone();
    elsewhere(move || written(&cache, &record, &judged))
        .await?
        .map_err(|why| {
            Refusal::of(if why.kind() == std::io::ErrorKind::InvalidData {
                "lookAgain"
            } else {
                "unwritable"
            })
        })?;
    Ok(id)
}

// A refusal here leaves the judged package in place, so the dialog can fix its choice without looking again.
fn chosen_record(
    judged: &Judged,
    path: &str,
    warning_read: bool,
    within: &BTreeMap<String, String>,
    community: bool,
    cache: &Path,
    state: &tisty_core::State,
) -> Answer<Installed> {
    let admission = &judged.admission;
    if !admission.is_official() && !community {
        return Err(Refusal::of("communityOff"));
    }
    let record = install::choose(admission, way(path)?, warning_read, &installed(cache))
        .map_err(|why| told(&why))?;
    let Some(mut record) = record else {
        return Err(Refusal::of("invalid"));
    };
    narrowed(&mut record, within, state)?;
    Ok(record)
}

fn standing(record: &Installed, community: bool) -> (&'static str, Option<&'static str>) {
    if let tisty_plugin::record::Standing::Disabled(why) = record.standing(SERVED) {
        return ("disabled", Some(code(&why).0));
    }
    if !record.is_official() && !community {
        return ("off", Some("communityOff"));
    }
    ("ready", None)
}

#[tauri::command]
pub fn plugins_listed(session: tauri::State<'_, Mutex<Session>>) -> Answer<Listed> {
    let now = held(&session);
    let community = community_on(&now);
    let launches = std::fs::read(now.paths.cache().join(LAUNCHES))
        .map(|bytes| Launches::read(&bytes))
        .unwrap_or_default();
    let mut plugins: Vec<Row> = installed(now.paths.cache())
        .iter()
        .map(|record| {
            let (standing, why) = standing(record, community);
            Row {
                id: record.id.clone(),
                name: record.name.clone(),
                version: record.version.clone(),
                provenance: provenance_name(record.provenance),
                official: record.is_official(),
                standing,
                why,
                failed: launches.failed(&record.id),
                granted: record.granted.iter().map(granted).collect(),
                off: record.off().into_iter().map(granted).collect(),
            }
        })
        .collect();
    plugins.sort_by(|a, b| b.official.cmp(&a.official).then(a.name.cmp(&b.name)));
    Ok(Listed { community, plugins })
}

fn record_of(cache: &Path, id: &str) -> Answer<Installed> {
    if !tisty_plugin::manifest::id_well_formed(id) {
        return Err(Refusal::of("invalid"));
    }
    std::fs::read(records_at(cache).join(format!("{id}.json")))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .ok_or_else(|| Refusal::of("gone"))
}

#[tauri::command]
pub fn plugin_remove(id: String, session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    let cache = held(&session).paths.cache().to_path_buf();
    let record = record_of(&cache, &id)?;
    let _ = std::fs::remove_dir_all(cache.join(PACKAGES).join(&record.id));
    std::fs::remove_file(records_at(&cache).join(format!("{}.json", record.id)))
        .map_err(|_| Refusal::of("unwritable"))
}

#[tauri::command]
pub fn plugin_grant(
    id: String,
    permission: String,
    on: bool,
    warning_read: bool,
    within: Option<String>,
    session: tauri::State<'_, Mutex<Session>>,
) -> Answer<()> {
    let now = held(&session);
    let cache = now.paths.cache().to_path_buf();
    let record = record_of(&cache, &id)?;
    let changed = if on {
        let grant = record
            .off()
            .into_iter()
            .find(|one| key_of(&one.id, &one.reach) == permission)
            .cloned()
            .ok_or_else(|| Refusal::of("notOffered"))?;
        let mut record =
            tisty_plugin::update::allow(record, &grant, warning_read).map_err(|why| told(&why))?;
        if let Some(taken) = record.granted.last_mut() {
            narrow(taken, within.as_ref(), &now.state)?;
        }
        record
    } else {
        let mut record = record;
        let before = record.granted.len();
        record
            .granted
            .retain(|one| one.required || key_of(&one.id, &one.reach) != permission);
        if record.granted.len() == before {
            return Err(Refusal::of("notOffered"));
        }
        record
    };
    std::fs::write(
        records_at(&cache).join(format!("{}.json", changed.id)),
        serde_json::to_vec_pretty(&changed).map_err(|_| Refusal::of("unwritable"))?,
    )
    .map_err(|_| Refusal::of("unwritable"))
}

#[derive(Serialize)]
pub struct Place {
    id: String,
    name: String,
}

#[derive(Serialize)]
pub struct Places {
    lists: Vec<Place>,
    folders: Vec<Place>,
}

// Two folders may share a name under different parents, so each is shown by its path.
fn path_of(state: &tisty_core::State, from: tisty_core::model::FolderId) -> String {
    let mut names = Vec::new();
    let mut at = Some(from);
    while let Some(id) = at {
        let Some(folder) = state.folders.get(&id) else {
            break;
        };
        if names.len() > state.folders.len() {
            break;
        }
        names.push(folder.name.as_str());
        at = folder.parent;
    }
    names.reverse();
    names.join(" / ")
}

/// The lists and folders a permission can be narrowed to, by their names now and their ids for keeps.
#[tauri::command]
pub fn plugin_places(session: tauri::State<'_, Mutex<Session>>) -> Answer<Places> {
    let now = held(&session);
    let mut lists: Vec<Place> = now
        .state
        .lists
        .iter()
        .filter(|(_, list)| !list.archived)
        .map(|(id, list)| Place {
            id: id.to_string(),
            name: list.name.clone(),
        })
        .collect();
    let mut folders: Vec<Place> = now
        .state
        .folders
        .iter()
        .filter(|(_, folder)| !folder.archived)
        .map(|(id, _)| Place {
            id: id.to_string(),
            name: path_of(&now.state, *id),
        })
        .collect();
    lists.sort_by(|a, b| a.name.cmp(&b.name));
    folders.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Places { lists, folders })
}

#[tauri::command]
pub fn plugins_community(on: bool, session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    held(&session).keep(|config| config.plugins_community = Some(on))
}

#[cfg(test)]
#[path = "plugins_test.rs"]
mod tests;
