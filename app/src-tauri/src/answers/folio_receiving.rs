use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use tisty_carrier::folio_client::{self, Door, Fetched};
use tisty_carrier::{folio_domains, folio_limits, folio_reviewed};
use tisty_contracts::{EnvelopeKind, Opening, Review, Served, Verdict};
use tisty_core::Op;
use tisty_core::api::documents::attach::{self, Via};
use tisty_core::witness::{self, Fact, channel};
use tisty_envelope::Translation;
use tisty_envelope::reading::{self, Unopened};
use tisty_envelope::reviews::{self, Counted, Weighing};
use tisty_sharing::{Asked, Desk, Received, Remembered};

use super::folio::{ToFolio, said};
use super::folio_standing::{Party, print_of, standing_of};
use super::sharing::turned;
use crate::to_window::ToWindow;
use crate::viewing::{LinkQuestion, Views};
use crate::{Answer, Refusal, Session, held};
use tisty_core::api::documents::docs;
use tisty_core::api::documents::untouched;

pub(super) fn guest_page(
    session: &mut Session,
    body: &str,
    by: Option<String>,
    up: tisty_core::model::DocId,
) -> Answer<()> {
    let file = written(session, body)?;
    guest_added(session, file, body, by, Some(up)).map(|_| ())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub id: String,
    pub key: String,
    pub token: Option<String>,
}

pub fn link_of(web: &url::Url) -> Option<Link> {
    let id = web.path().trim_start_matches('/').to_owned();
    if id.len() != 8 || !id.chars().all(|one| one.is_ascii_alphanumeric()) {
        return None;
    }
    let fragment = web.fragment()?;
    let (key, token) = match fragment.split_once('.') {
        Some((key, token)) => (key, Some(token.to_owned())),
        None => (fragment, None),
    };
    (!key.is_empty()).then(|| Link {
        id,
        key: key.to_owned(),
        token,
    })
}

fn served_by(fetched: &Fetched) -> Served {
    let at = |ms| {
        jiff::Timestamp::from_millisecond(ms)
            .ok()
            .map(|at| at.to_string())
    };
    let revocations = fetched
        .revocations
        .as_deref()
        .and_then(|said| serde_json::from_str(said).ok());
    Served {
        received: at(fetched.arrived_ms),
        revocations,
        reviewed: fetched
            .reviewed
            .as_deref()
            .and_then(|said| serde_json::from_str(said).ok()),
        reviewed_received: fetched.reviewed_arrived_ms.and_then(at),
    }
}

fn unopened(wrong: &Unopened) -> Refusal {
    witness::warn(
        channel::WINDOW,
        "a shared document could not be opened",
        &[("why", Fact::Why(wrong.to_string()))],
    );
    match wrong {
        Unopened::Newer => Refusal::of("folioOutdated"),
        _ => Refusal::of("folioUnopened"),
    }
}

#[derive(Clone)]
pub(super) struct Opened {
    pub document: serde_json::Value,
    pub pictures: Vec<Vec<u8>>,
    pub files: Vec<Vec<u8>>,
    pub owner: Option<String>,
    pub owner_root: Option<String>,
    pub signer: String,
    pub version: u64,
    pub verdict: Verdict,
    pub contract: Option<String>,
    pub served: Served,
    pub print: Option<String>,
}

impl Opened {
    pub(super) fn doubtful(&self) -> bool {
        self.verdict != Verdict::Holds
    }
}

// A version another of one's machines sent tells this one too whether the owner's word still stands on it.
pub(super) fn opened_from(door: &dyn Door, id: &str, key: &str) -> Answer<Opened> {
    opened_with(door, id, key, true, |_| true)
}

fn opened_head(door: &dyn Door, id: &str, key: &str) -> Answer<Opened> {
    opened_with(door, id, key, false, |_| false)
}

pub(super) fn opened_printed(door: &dyn Door, id: &str, key: &str) -> Answer<Opened> {
    opened_with(door, id, key, false, |_| true)
}

// Only a language of another root than the anchor owner's is weighed against a review, so only it is printed.
fn opened_language(door: &dyn Door, id: &str, key: &str, owner: Option<&str>) -> Answer<Opened> {
    opened_with(door, id, key, true, |its| its != owner)
}

fn opened_with(
    door: &dyn Door,
    id: &str,
    key: &str,
    with_files: bool,
    printed: impl Fn(Option<&str>) -> bool,
) -> Answer<Opened> {
    let fetched = folio_client::fetch(door, id).map_err(|stopped| said(&stopped))?;
    let served = served_by(&fetched);
    let opening = |kind| Opening {
        id: id.to_owned(),
        kind,
        link_key: Some(key.to_owned()),
    };
    let main = opening(EnvelopeKind::Main);
    let sealed = reading::opened(&fetched.bytes, &main, &served).map_err(|e| unopened(&e))?;
    let owner = reading::owner_block(&sealed);
    let contract = reading::contract_of(&sealed);
    let read = reading::reading(&fetched.bytes, &main, &served).map_err(|e| unopened(&e))?;
    let files = match read.document["files_hash"].as_str().filter(|_| with_files) {
        Some(hash) => {
            let bytes =
                folio_client::fetch_files(door, id, hash).map_err(|stopped| said(&stopped))?;
            reading::files_for(
                &read.document,
                &bytes,
                &opening(EnvelopeKind::Files),
                &served,
            )
            .map_err(|e| unopened(&e))?
            .parts
        }
        None => Vec::new(),
    };
    Ok(Opened {
        document: read.document,
        pictures: read.pictures,
        files,
        owner,
        owner_root: read.owner.clone(),
        signer: read.signer,
        version: fetched.version,
        verdict: read.verdict,
        contract,
        print: printed(read.owner.as_deref()).then(|| reviews::print_of(&sealed.parts)),
        served,
    })
}

pub(super) fn kept_here(data: &std::path::Path, opened: &Opened) -> (Received, Vec<Op>) {
    let room = std::env::temp_dir().join(format!("tisty-received-{}", ulid::Ulid::generate()));
    let mut told = Vec::new();
    let received = tisty_sharing::received(
        &opened.document,
        &opened.pictures,
        &opened.files,
        &mut |name, bytes| {
            let leaf = std::path::Path::new(name).file_name()?;
            std::fs::create_dir_all(&room).ok()?;
            let beside = room.join(leaf);
            std::fs::write(&beside, bytes).ok()?;
            let kept = attach::keep(&beside, data, attach::COPIED_IN_DOC).ok()?;
            told.push(kept.told(Via::Window));
            Some(attach::leaf_of(&kept.at)?.to_owned())
        },
    );
    let _ = std::fs::remove_dir_all(&room);
    (received, told)
}

fn guest_added(
    session: &mut Session,
    file: String,
    body: &str,
    by: Option<String>,
    page_of: Option<tisty_core::model::DocId>,
) -> Answer<tisty_core::model::DocId> {
    // Only the guide Tisty sows speaks as Tisty; a name like it from Folio is kept as no name.
    let by = by.filter(|one| !tisty_core::state::same_name(one, untouched::SOWN_BY));
    let order = tisty_core::order::last_of(
        session
            .state
            .docs
            .values()
            .filter(|one| one.page_of == page_of && one.folder.is_none())
            .map(|one| one.order.as_str()),
    );
    let id = ulid::Ulid::generate();
    session.commit(Op::DocAdd {
        id,
        d: tisty_core::event::DocAdd {
            step_of: None,
            wrote: None,
            guest: true,
            sown: false,
            made: None,
            by,
            file,
            order,
            said: Some(tisty_core::event::Said::of(body)),
            folder: None,
            page_of,
            task_of: None,
            edited: None,
        },
    })?;
    Ok(id)
}

fn written(session: &Session, body: &str) -> Answer<String> {
    docs::create(&session.paths.docs(), &session.config.device_id, body)
        .map(|made| made.id)
        .map_err(|e| crate::or_behind(&e, Refusal::of("folioGarbled")))
}

// Pages are written first, so the document's words can point at them as this store does.
pub(super) fn guests_kept(
    session: &mut Session,
    received: &Received,
    by: Option<String>,
) -> Answer<(tisty_core::model::DocId, String)> {
    let files = received
        .pages
        .iter()
        .map(|page| written(session, page))
        .collect::<Answer<Vec<_>>>()?;
    let body = files
        .iter()
        .enumerate()
        .rev()
        .fold(received.body.clone(), |text, (at, file)| {
            text.replace(
                &format!("tisty:page/{}", at + 1),
                &format!("tisty:doc/{file}"),
            )
        });
    let file = written(session, &body)?;
    let doc = guest_added(session, file.clone(), &body, by.clone(), None)?;
    for (page, its) in received.pages.iter().zip(files) {
        guest_added(session, its, page, by.clone(), Some(doc))?;
    }
    Ok((doc, file))
}

fn entry_for(link: &Link, opened: &Opened, received: &Received) -> Remembered {
    let files_hash = opened.document["files_hash"].as_str().map(str::to_owned);
    Remembered {
        id: link.id.clone(),
        version: opened.version,
        link_key: Some(link.key.clone()),
        files_print: None,
        files_key: files_hash.as_ref().map(|_| link.key.clone()),
        files_hash,
        admin_token: None,
        edit_token: link.token.clone(),
        words_print: None,
        signed_as: None,
        owner: opened.owner.clone(),
        owner_name: received.owner_name.clone(),
        cited: Vec::new(),
        held_by: None,
        ttl_days: None,
        carried: received.carried.clone(),
        sealed_under: opened.contract.clone(),
        version_by: owner_apart(opened).and(received.signed_as.clone()),
        version_root: owner_apart(opened).map(|_| opened.signer.clone()),
        left_out: Vec::new(),
    }
}

// Reading a document whole takes a while, so it never holds the session, and it is read once for all its languages.
pub(super) fn with_their_prints(
    app: &AppHandle,
    doc: tisty_core::model::DocId,
    entries: Vec<(String, Remembered)>,
) {
    if entries.is_empty() {
        return;
    }
    let printed = printed(app, doc, entries, &[]);
    let _ = held(&app.state::<Mutex<Session>>()).commit_all(tisty_sharing::sent(&printed));
}

fn printed(
    app: &AppHandle,
    doc: tisty_core::model::DocId,
    entries: Vec<(String, Remembered)>,
    not_kept_yet: &[(String, Remembered)],
) -> Vec<(String, Remembered)> {
    let session = app.state::<Mutex<Session>>();
    let (paths, mut state, also, device) = {
        let session = held(&session);
        (
            session.paths.clone(),
            (*session.state).clone(),
            session.dest(),
            session.config.device_id.clone(),
        )
    };
    let now = jiff::Timestamp::now();
    for op in tisty_sharing::sent(not_kept_yet) {
        state.apply(&tisty_core::Event::new(device.clone(), now, op));
    }
    let desk = Desk {
        paths: &paths,
        state: &state,
        also: also.as_deref(),
        turned: &turned,
        maker: super::sharing::the_maker_here(&paths, &state, &device),
    };
    let asked = Asked {
        doc,
        public: false,
        cited: Vec::new(),
        signed_as: None,
        left_out: Vec::new(),
    };
    let gathered = tisty_sharing::gathered(&desk, &asked).ok();
    entries
        .into_iter()
        .map(|(file, mut entry)| {
            entry.words_print = gathered.as_ref().and_then(|one| one.print_of(&file));
            (file, entry)
        })
        .collect()
}

// A token the owner's block does not name is no edit link: it is turned away, never kept as one to read in silence.
fn editable(link: &Link, opened: &Opened) -> bool {
    link.token.as_deref().is_some_and(|token| {
        super::folio_editing::named_by_the_block(opened.owner.as_deref(), token)
    })
}

/// A document has at most twenty languages, its anchor among them (69 bis).
pub(super) const OTHER_LANGUAGES_AT_MOST: usize = 19;

/// Every language the anchor's map names that is not here yet and Folio still serves, read before anything is kept.
/// One its owner has not reviewed stays out: it is someone else's word in the owner's name (166).
// One language for each lang, the map's first: a kept one that says a lang already brought waits behind it.
fn languages_brought(
    door: &dyn Door,
    opened: &Opened,
    here: &std::collections::BTreeSet<String>,
    kept: &[Review],
) -> (Vec<(Translation, Opened)>, Vec<String>) {
    let map: Vec<Translation> =
        serde_json::from_value(opened.document["languages"].clone()).unwrap_or_default();
    let mut taken = here.clone();
    let mut left = Vec::new();
    let mut brought = Vec::new();
    for one in reached(map, kept) {
        if brought.len() == OTHER_LANGUAGES_AT_MOST {
            break;
        }
        let Some(key) = one.key.clone().filter(|_| !taken.contains(&one.lang)) else {
            continue;
        };
        match opened_language(door, &one.document, &key, opened.owner_root.as_deref()) {
            Ok(its) if belongs(opened, &its, kept) => {
                taken.insert(one.lang.clone());
                brought.push((one, its));
            }
            Ok(_) => witness::note(
                channel::SYNC,
                "a language that is not this anchor's, or that its owner has not reviewed, was left in Folio",
                &[],
            ),
            Err(refused) => {
                witness::warn(
                    channel::SYNC,
                    "a language of a document arrived without being read, so it was left behind",
                    &[("code", Fact::Code(refused.code))],
                );
                left.push(one.lang);
            }
        }
    }
    (brought, left)
}

fn kept_reviews(anchor: &Opened, anchor_key: &str, seen: u64) -> Option<Counted> {
    let (Some(owner), Some(id)) = (anchor.owner_root.as_deref(), anchor.document["id"].as_str())
    else {
        return None;
    };
    let reviews: Vec<Review> =
        serde_json::from_value(anchor.document["reviews"].clone()).unwrap_or_default();
    let weighing = Weighing {
        anchor: id,
        owner,
        anchor_key,
        served: &anchor.served,
        seen,
    };
    reviews::kept(&weighing, &reviews)
}

// The highest word seen here is remembered, so an older one served again later never counts (166).
fn kept_and_seen(home: &std::path::Path, anchor: &Opened, link: &Link) -> Vec<Review> {
    let counted = kept_reviews(anchor, &link.key, folio_reviewed::seen(home, &link.id));
    counted.map_or_else(Vec::new, |counted| {
        folio_reviewed::saw(home, &link.id, counted.seq);
        counted.reviews
    })
}

// Someone who edits can take an entry out of the map or change it, never what the owner signed (166).
fn reached(map: Vec<Translation>, kept: &[Review]) -> Vec<Translation> {
    let mut reached = map;
    for review in kept {
        let (Some(document), Some(lang)) = (&review.document, &review.lang) else {
            continue;
        };
        let signed = Translation {
            lang: lang.clone(),
            document: document.clone(),
            title: review.title.clone(),
            key: review.key.clone(),
            edit: None,
            pending: None,
        };
        match reached.iter_mut().find(|one| one.document == *document) {
            Some(one) => {
                *one = Translation {
                    edit: one.edit.take(),
                    ..signed
                }
            }
            None => reached.push(signed),
        }
    }
    reached
}

fn reviewed(anchor: &Opened, its: &Opened) -> bool {
    anchor.owner_root.is_some() && anchor.owner_root == its.owner_root
}

// A map could name any document of its owner, so a language counts only when it names this anchor itself.
fn belongs(anchor: &Opened, its: &Opened, kept: &[Review]) -> bool {
    let named = its.document["anchor"].as_str();
    let id = its.document["id"].as_str().unwrap_or_default();
    let lang = its.document["lang"].as_str();
    let kept_as_read = |print: &String| reviews::keeps(kept, id, lang, print);
    named.is_some()
        && named == anchor.document["id"].as_str()
        && (reviewed(anchor, its) || its.print.as_ref().is_some_and(kept_as_read))
}

// Only a language of the anchor owner's root is edited through the anchor's link: one of another root, sealed again here, would leave its review.
fn editable_language(
    link: &Link,
    anchor: &Opened,
    one: &Translation,
    its: &Opened,
) -> Option<Link> {
    (editable(link, anchor) && reviewed(anchor, its))
        .then(|| language_link(link, one, its))
        .flatten()
}

// Only the anchor's edit link opens a language's token, and only one the language's owner names (166).
fn language_link(link: &Link, one: &Translation, its: &Opened) -> Option<Link> {
    let anchor = link.token.as_deref()?;
    let key = one.key.clone()?;
    let token = tisty_envelope::tokens::opened_with(anchor, &one.document, one.edit.as_deref()?)?;
    super::folio_editing::named_by_the_block(its.owner.as_deref(), &token).then(|| Link {
        id: one.document.clone(),
        key,
        token: Some(token),
    })
}

// No version under its token is here yet, so the next Sync brings its newest one before anything goes up (166).
pub(super) fn granted_entry(
    anchor: &Remembered,
    one: &Translation,
    its: &Opened,
) -> Option<Remembered> {
    let owner = super::folio_editing::root_of_the_block(anchor.owner.as_deref())?;
    let names_it = its.document["anchor"].as_str() == Some(anchor.id.as_str());
    if !names_it || its.owner_root.as_deref() != Some(owner.as_str()) {
        return None;
    }
    let link = Link {
        id: anchor.id.clone(),
        key: anchor.link_key.clone()?,
        token: anchor.edit_token.clone(),
    };
    let its_link = language_link(&link, one, its)?;
    let received = tisty_sharing::received(&its.document, &[], &[], &mut |_, _| None);
    Some(Remembered {
        version: 0,
        files_hash: None,
        files_key: None,
        held_by: Some(anchor.id.clone()),
        ..entry_for(&its_link, its, &received)
    })
}

pub(super) fn languages_to_read(
    session: &Session,
    doc: tisty_core::model::DocId,
    anchor: &Remembered,
) -> Vec<(String, String)> {
    if !anchor.edited_through_a_link() || anchor.held_by.is_some() {
        return Vec::new();
    }
    let shelf = tisty_sharing::remembered(&session.state);
    session
        .state
        .tongues_of(doc)
        .into_iter()
        .filter(|one| one.id != doc && one.guest && !shelf.contains_key(&one.file))
        .filter_map(|one| Some((one.lang.clone()?, one.file.clone())))
        .collect()
}

pub(super) fn carried_map(anchor: &Remembered) -> Vec<Translation> {
    anchor
        .carried
        .as_deref()
        .and_then(|said| serde_json::from_str::<serde_json::Value>(said).ok())
        .and_then(|said| serde_json::from_value(said["languages"].clone()).ok())
        .unwrap_or_default()
}

pub(super) fn grantable(
    anchor: &Remembered,
    map: &[Translation],
    to_read: &[(String, String)],
) -> Vec<(String, Translation)> {
    let Some(token) = anchor.edit_token.as_deref() else {
        return Vec::new();
    };
    // Two copies here in one language could each be the one Folio sent, so neither is taken for it.
    let alone = |lang: &str| to_read.iter().filter(|(one, _)| one == lang).count() == 1;
    to_read
        .iter()
        .filter(|(lang, _)| alone(lang))
        .filter_map(|(lang, file)| {
            let one = map.iter().find(|one| one.lang == *lang)?;
            tisty_envelope::tokens::opened_with(token, &one.document, one.edit.as_deref()?)?;
            Some((file.clone(), one.clone()))
        })
        .collect()
}

pub(super) fn languages_granted(
    door: &dyn Door,
    anchor: &Remembered,
    map: &[Translation],
    to_read: &[(String, String)],
) -> Vec<(String, Remembered)> {
    grantable(anchor, map, to_read)
        .into_iter()
        .filter_map(|(file, one)| {
            let its = opened_head(door, &one.document, one.key.as_deref()?).ok()?;
            Some((file, granted_entry(anchor, &one, &its)?))
        })
        .collect()
}

type Entries = Vec<(String, Remembered)>;

pub(super) fn printed_apart(
    printed: Entries,
    granted: &[(String, Remembered)],
) -> (Entries, Entries) {
    printed.into_iter().partition(|(file, one)| {
        one.words_print.is_some() || granted.iter().all(|(was, _)| was != file)
    })
}

// A granted language goes in only with its print: without it its words count as changed, and would go up over the owner's newest version unasked.
pub(super) fn printed_and_kept(
    app: &AppHandle,
    doc: tisty_core::model::DocId,
    entries: Vec<(String, Remembered)>,
    granted: Vec<(String, Remembered)>,
) -> Answer<Vec<(String, Remembered)>> {
    if entries.is_empty() && granted.is_empty() {
        return Ok(Vec::new());
    }
    let all = entries.into_iter().chain(granted.iter().cloned()).collect();
    let (kept, left) = printed_apart(printed(app, doc, all, &granted), &granted);
    held(&app.state::<Mutex<Session>>()).commit_all(tisty_sharing::sent(&kept))?;
    Ok(left)
}

// A new edit link its owner's latest block names is the one whoever edits goes on with (148).
pub(super) fn moved_to(anchor: &Remembered, link: &Link, opened: &Opened) -> Option<Remembered> {
    let token = link.token.clone()?;
    let moves = anchor.edited_through_a_link()
        && anchor.edit_token.as_ref() != Some(&token)
        && editable(link, opened);
    moves.then(|| Remembered {
        edit_token: Some(token),
        owner: opened.owner.clone(),
        ..anchor.clone()
    })
}

fn anchor_on(app: &AppHandle, file: &str, link: &Link, opened: &Opened) -> Option<Remembered> {
    let session = app.state::<Mutex<Session>>();
    let mut session = held(&session);
    let anchor = tisty_sharing::remembered(&session.state)
        .get(file)
        .cloned()?;
    let Some(moved) = moved_to(&anchor, link, opened) else {
        return Some(anchor);
    };
    let entry = [(file.to_owned(), moved.clone())];
    session.commit_all(tisty_sharing::sent(&entry)).ok()?;
    Some(moved)
}

fn granted_since(
    app: &AppHandle,
    door: &dyn Door,
    link: &Link,
    file: &str,
    doc: tisty_core::model::DocId,
    opened: &Opened,
) -> Vec<(String, Remembered)> {
    let Some(anchor) = anchor_on(app, file, link, opened) else {
        return Vec::new();
    };
    let to_read = {
        let session = app.state::<Mutex<Session>>();
        languages_to_read(&held(&session), doc, &anchor)
    };
    let map: Vec<Translation> =
        serde_json::from_value(opened.document["languages"].clone()).unwrap_or_default();
    languages_granted(door, &anchor, &map, &to_read)
}

// Languages join by what each says it is, so one that arrived without saying it in its words says it now.
fn saying_its_language(mut arrived: Received, lang: Option<&str>) -> Received {
    if let Some(lang) = lang.filter(|_| tisty_markdown::front::lang(&arrived.body).is_none()) {
        arrived.body = tisty_markdown::front::with_field(&arrived.body, "lang", lang);
    }
    arrived
}

fn speaks(lang: Option<&str>, locale: Option<&str>) -> bool {
    let first = |said: &str| {
        said.split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    let locale = tisty_core::model::spoken(locale);
    match (lang, Some(locale.as_str())) {
        (Some(lang), Some(locale)) => first(lang) == first(locale),
        _ => false,
    }
}

struct Brought {
    shown: String,
    left: Vec<String>,
}

fn taken_in(app: &AppHandle, door: &dyn Door, link: &Link, opened: &Opened) -> Answer<Brought> {
    let session = app.state::<Mutex<Session>>();
    let data = held(&session).paths.data().to_path_buf();
    let home = held(&session).paths.private();
    let kept = kept_and_seen(&home, opened, link);
    let (languages, mut left) =
        languages_brought(door, opened, &std::collections::BTreeSet::new(), &kept);
    let (received, told) = kept_here(&data, opened);
    let received = match languages.is_empty() {
        true => received,
        false => saying_its_language(received, opened.document["lang"].as_str()),
    };
    let by = received.owner_name.clone().or(received.signed_as.clone());
    let editable = editable(link, opened);
    let (doc, file) = {
        let mut session = held(&session);
        session.commit_all(told)?;
        let (doc, file) = guests_kept(&mut session, &received, by)?;
        // A link to read only leaves a copy of one's own to change: nothing of it goes back (80).
        if editable {
            let entry = (file.clone(), entry_for(link, opened, &received));
            session.commit_all(tisty_sharing::sent(&[entry]))?;
        }
        (doc, file)
    };
    let mut printing = Vec::new();
    if editable {
        printing.push((file.clone(), entry_for(link, opened, &received)));
    }
    let kept = languages_kept(app, link, opened, doc, languages)?;
    printing.extend(kept.printing);
    left.extend(kept.left);
    with_their_prints(app, doc, printing);
    Ok(Brought {
        shown: kept.shown.unwrap_or(file),
        left,
    })
}

#[derive(Default)]
struct Kept {
    shown: Option<String>,
    printing: Vec<(String, Remembered)>,
    left: Vec<String>,
}

// A language of the anchor's own root goes under the anchor's name, so only another root's name differs and the view credits it (166).
pub(super) fn language_by(
    anchor_root: Option<&str>,
    its_root: Option<&str>,
    anchors_name: Option<String>,
    its_name: Option<String>,
) -> Option<String> {
    match anchor_root.is_some() && anchor_root == its_root {
        true => anchors_name,
        false => its_name,
    }
}

fn name_in(document: &serde_json::Value) -> Option<String> {
    document["owner_name"]
        .as_str()
        .or(document["signed_as"].as_str())
        .map(str::to_owned)
}

/// Keeps each language beside the anchor already here, and says which one Tisty speaks and which edit links it holds.
fn languages_kept(
    app: &AppHandle,
    link: &Link,
    opened: &Opened,
    doc: tisty_core::model::DocId,
    languages: Vec<(Translation, Opened)>,
) -> Answer<Kept> {
    let session = app.state::<Mutex<Session>>();
    let data = held(&session).paths.data().to_path_buf();
    let locale = held(&session).locale.clone();
    let mut said = Kept::default();
    for (one, its) in languages {
        // One language that cannot be kept leaves the others, and what was kept is still printed.
        let kept = (|| {
            let (arrived, told) = kept_here(&data, &its);
            let arrived = saying_its_language(arrived, Some(&one.lang));
            let by = language_by(
                opened.owner_root.as_deref(),
                its.owner_root.as_deref(),
                name_in(&opened.document),
                arrived.owner_name.clone().or(arrived.signed_as.clone()),
            );
            let mut session = held(&session);
            session.commit_all(told)?;
            let (its_doc, its_file) = guests_kept(&mut session, &arrived, by)?;
            let joined = session.state.joining(its_doc, doc);
            session.commit_all(joined)?;
            let entry = match editable_language(link, opened, &one, &its) {
                Some(its_link) => {
                    let mut entry = entry_for(&its_link, &its, &arrived);
                    entry.held_by = Some(link.id.clone());
                    session
                        .commit_all(tisty_sharing::sent(&[(its_file.clone(), entry.clone())]))?;
                    Some(entry)
                }
                None => None,
            };
            Answer::Ok((its_file, entry))
        })();
        let (its_file, entry) = match kept {
            Ok(kept) => kept,
            Err(refused) => {
                witness::warn(
                    channel::SYNC,
                    "a language of a document could not be kept here, and the others were",
                    &[("code", Fact::Code(refused.code))],
                );
                said.left.push(one.lang);
                continue;
            }
        };
        if let Some(entry) = entry {
            said.printing.push((its_file.clone(), entry));
        }
        if speaks(Some(&one.lang), locale.as_deref())
            && !speaks(opened.document["lang"].as_str(), locale.as_deref())
        {
            said.shown = Some(its_file);
        }
    }
    Ok(said)
}

// A link opened again asks before Folio hears of it, brings the languages added since and the tokens granted since, and keeps the copy here as it is.
fn languages_added_since(
    app: &AppHandle,
    door: &dyn Door,
    link: &Link,
    file: &str,
) -> Option<(Option<String>, Vec<String>)> {
    if !question(app, LinkQuestion::Look) {
        return None;
    }
    let (doc, here) = {
        let session = app.state::<Mutex<Session>>();
        let session = held(&session);
        let kept = session.state.docs.values().find(|one| one.file == file)?;
        let here: std::collections::BTreeSet<String> = session
            .state
            .tongues_of(kept.id)
            .into_iter()
            .filter_map(|one| one.lang.clone())
            .collect();
        (session.state.anchor_of(kept), here)
    };
    let opened = opened_head(door, &link.id, &link.key).ok()?;
    let granted = granted_since(app, door, link, file, doc, &opened);
    let home = held(&app.state::<Mutex<Session>>()).paths.private();
    let kept = kept_and_seen(&home, &opened, link);
    let (languages, mut left) = languages_brought(door, &opened, &here, &kept);
    let mut kept = Kept::default();
    if !languages.is_empty() {
        kept = languages_kept(app, link, &opened, doc, languages).ok()?;
        // The anchor's map gained them, so its print is taken again with theirs.
        let anchor_entry = {
            let session = app.state::<Mutex<Session>>();
            let session = held(&session);
            tisty_sharing::remembered(&session.state).get(file).cloned()
        };
        kept.printing
            .extend(anchor_entry.map(|one| (file.to_owned(), one)));
    }
    if let Err(refused) = printed_and_kept(app, doc, kept.printing, granted) {
        witness::warn(
            channel::SYNC,
            "what a link opened again brought could not be kept, so its languages stay to read",
            &[("code", Fact::Code(refused.code))],
        );
    }
    left.extend(kept.left);
    Some((kept.shown, left))
}

const DOMAIN_PATIENCE: std::time::Duration = std::time::Duration::from_secs(2);

type Checked = std::collections::BTreeSet<(String, String)>;

// A checked domain is a word added beside a name: every lookup shares one short deadline, so a slow network never holds the question up.
fn checked_within(home: &std::path::Path, wanted: &[(&str, Option<&str>)]) -> Checked {
    let (said, heard) = std::sync::mpsc::channel();
    for (root, alias) in wanted {
        let Some(domain) = alias.filter(|one| folio_domains::a_domain(one)) else {
            continue;
        };
        let (home, root, domain, said) = (
            home.to_path_buf(),
            root.to_string(),
            domain.to_owned(),
            said.clone(),
        );
        std::thread::spawn(move || {
            let held =
                folio_domains::checked(&home, &root, &domain, crate::reaching::brought_from_folio);
            let _ = said.send(held.then_some((root, domain)));
        });
    }
    drop(said);
    let deadline = std::time::Instant::now() + DOMAIN_PATIENCE;
    let mut checked = Checked::new();
    while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
        match heard.recv_timeout(left) {
            Ok(Some(found)) => {
                checked.insert(found);
            }
            Ok(None) => {}
            Err(_) => break,
        }
    }
    checked
}

// Owner and signer are told apart by their roots: two people can sign with one name.
pub(super) fn owner_apart(opened: &Opened) -> Option<&str> {
    opened
        .owner_root
        .as_deref()
        .filter(|root| *root != opened.signer)
}

// The owner's name speaks for a version only when the owner's root signed it.
pub(super) fn signer_alias<'a>(
    opened: &Opened,
    signed_as: Option<&'a str>,
    owner_name: Option<&'a str>,
) -> Option<&'a str> {
    signed_as.or(owner_name.filter(|_| owner_apart(opened).is_none()))
}

fn asked_to_keep(app: &AppHandle, opened: &Opened) -> bool {
    let said = |field: &str| opened.document[field].as_str();
    let home = held(&app.state::<Mutex<Session>>()).paths.private();
    let maker = folio_limits::maker(&home);
    let owner = owner_apart(opened);
    let signer_named = signer_alias(opened, said("signed_as"), said("owner_name"));
    let mut wanted = vec![(opened.signer.as_str(), signer_named)];
    wanted.extend(owner.map(|root| (root, said("owner_name"))));
    let checked = checked_within(&home, &wanted);
    let party = |root: &str, alias: Option<&str>| Party {
        name: alias.unwrap_or_default().to_owned(),
        print: print_of(root),
        standing: standing_of(
            root,
            opened.verdict,
            alias,
            maker.as_ref(),
            |root, domain| checked.contains(&(root.to_owned(), domain.to_owned())),
        ),
    };
    let owner = owner.map(|root| party(root, said("owner_name")));
    let signer = party(&opened.signer, signer_named);
    // A root with no fingerprint leaves nothing to compare, so it is no more trusted than a doubtful key.
    let unprinted = signer.print.is_none() || owner.as_ref().is_some_and(|one| one.print.is_none());
    question(
        app,
        LinkQuestion::Keep {
            title: said("title").unwrap_or_default().to_owned(),
            owner,
            signer,
            doubtful: opened.doubtful() || unprinted,
        },
    )
}

// It waits for the person, and the window is what asks: a link can arrive while Tisty is out of sight.
fn question(app: &AppHandle, asked: LinkQuestion) -> bool {
    if app.get_webview_window("main").is_none() {
        return false;
    }
    crate::tray::surface(app);
    let answer = app.state::<Views>().ask_of_a_link(asked);
    let _ = ToWindow::LinkQuestion.to(app, "main");
    answer.recv().unwrap_or(false)
}

// Any page can fire a link, and the request tells Folio this computer's network address, so nothing goes out unasked.
fn looked_for(
    door: &dyn Door,
    link: &Link,
    asked_first: impl FnOnce() -> bool,
) -> Answer<Option<Opened>> {
    if !asked_first() {
        return Ok(None);
    }
    opened_from(door, &link.id, &link.key).map(Some)
}

fn already_here(app: &AppHandle, id: &str) -> Option<String> {
    let session = app.try_state::<Mutex<Session>>()?;
    let session = held(&session);
    tisty_sharing::remembered(&session.state)
        .iter()
        .find(|(_, one)| one.id == id)
        .map(|(file, _)| file.clone())
}

fn brought(app: &AppHandle, web: &url::Url) -> Answer<Option<Brought>> {
    let link = link_of(web).ok_or_else(|| Refusal::of("folioUnopened"))?;
    let home = held(&app.state::<Mutex<Session>>()).paths.private();
    if let Some(file) = already_here(app, &link.id) {
        let (added, left) = ToFolio::new(&home)
            .ok()
            .and_then(|door| languages_added_since(app, &door, &link, &file))
            .unwrap_or_default();
        return Ok(Some(Brought {
            shown: added.unwrap_or(file),
            left,
        }));
    }
    let door = ToFolio::new(&home)?;
    let Some(opened) = looked_for(&door, &link, || question(app, LinkQuestion::Look))? else {
        return Ok(None);
    };
    if link.token.is_some() && !editable(&link, &opened) {
        return Err(Refusal::of("folioEditLinkMismatch"));
    }
    if !asked_to_keep(app, &opened) {
        return Ok(None);
    }
    taken_in(app, &door, &link, &opened).map(Some)
}

fn bring_one(app: &AppHandle, web: &url::Url) {
    match brought(app, web) {
        Ok(Some(Brought { shown, left })) => {
            let _ = ToWindow::ShowDoc(shown).to(app, "main");
            crate::tray::surface(app);
            if !left.is_empty() {
                question(app, LinkQuestion::LanguagesLeft { languages: left });
            }
        }
        Ok(None) => {}
        Err(refused) => {
            question(
                app,
                LinkQuestion::Failed {
                    code: refused.code.to_owned(),
                },
            );
        }
    }
}

pub fn bring_apart(app: &AppHandle, web: url::Url) {
    if !app.state::<Views>().link_arrived(web) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Views>()
            .go_through_links(|web| bring_one(&app, web));
    });
}

#[cfg(test)]
#[path = "folio_receiving_test.rs"]
mod tests;
