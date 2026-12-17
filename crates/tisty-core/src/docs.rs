use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use std::io::Read;

use crate::history::{Step, Writer};
use crate::{Error, Result, event::DeviceId, store::write_atomic};

mod cards;
mod carried;
mod highlighted;
mod prints;
mod relabel;
mod speaking;
mod text;
mod writing;

pub use cards::{Card, Gist, card_of, cards_of, forget_stray_cards, sighted};
pub use carried::{
    Carried, NotesBefore, carried_at, carried_print, forget_carried, forget_what_was_carried,
    keep_carried, keep_notes_before, keep_notes_left, keep_state_left, print_of, print_of_bytes,
    print_of_text, read_as_printed, read_carried, read_notes_before, read_notes_left,
    read_state_left, rewrite_if, whole_of,
};
pub use highlighted::{Entry, Highlight, Marked, PageMarks, highlighted, page_marks};
pub use prints::{Prints, Seen};
pub use relabel::{another_name, book_to_relabel, relabel_page, relabeled};
pub(crate) use speaking::{kept, markup, strays};
pub use speaking::{speaks, unknown_icons, widgets_hold};
use text::{Fencing, unspanned, wordless};
pub use text::{
    Heading, as_written, ends_fenced, fenced_between, fencing, headings, lines_between, marked,
    outlined, section_lines, sections_titled, settled, spelled, tags_on_their_line, titled,
};
pub use writing::{
    Change, Rewrite, amend, amend_unkept, append, edit, rewrite, rewrite_for_good, write, write_by,
    write_over,
};

const EXTENSION: &str = "md";
const DIGITS: usize = 4;
const MOST_DIGITS: u64 = 999_999_999_999;
// Room for the largest front matter that is still read, and the heading after it.
const TITLE_AT_MOST: u64 = 8 * 1024;
pub const BODY_AT_MOST: u64 = 500 * 1024;
// Reading keeps no copy and writes nothing, so it can take more than a document may hold.
pub const READ_AT_MOST: u64 = 1024 * 1024;
pub const BODY_ROOMY: u64 = 300 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Doc {
    pub id: String,
    pub title: String,
}

fn base(data: &Path) -> PathBuf {
    data.join("carried")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Nothing,
    Bring,
    Send,
    TheyDecide,
}

pub fn moved(base: Option<&str>, here: Option<&str>, there: Option<&str>) -> Move {
    match (here, there) {
        (None, None) => Move::Nothing,
        (Some(_), None) => Move::Send,
        (None, Some(_)) => Move::Bring,
        (Some(here), Some(there)) if here == there => Move::Nothing,
        (Some(here), Some(there)) => match base {
            Some(base) if base == here => Move::Bring,
            Some(base) if base == there => Move::Send,
            _ => Move::TheyDecide,
        },
    }
}

pub fn create(root: &Path, device: &DeviceId, body: &str) -> Result<Doc> {
    crate::crossing::may_write_documents(root)?;
    std::fs::create_dir_all(root)?;
    let _ = crate::paths::ours_alone(root);
    let mut number = next(root, device);
    loop {
        if number > MOST_DIGITS {
            return Err(Error::OutsideTheStore(format!("{}-{number}", stem(device))));
        }
        let id = format!("{}-{number:0width$}", stem(device), width = DIGITS);
        let at = resolve(root, &id)?;
        match std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&at)
        {
            Ok(file) => {
                // A shared or removable drive will not replace a file still open, so the empty one is closed first.
                drop(file);
                // `create_new` already won this name against everyone, and taking the lock here
                // would queue creations that never contend for the same body.
                if let Err(e) = written(root, &id, body) {
                    // The name was won before the body was weighed; an empty file must not outlive
                    // the refusal, and the number is spent anyway because it was handed out once.
                    let _ = std::fs::remove_file(&at);
                    spend(root, device, number);
                    return Err(e);
                }
                spend(root, device, number);
                return Ok(Doc {
                    title: titled(body),
                    id,
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => number += 1,
            Err(e) => return Err(Error::Io(e)),
        }
    }
}

/// A document somebody begins, so its first change is weighed against who began it and when.
pub fn create_by(root: &Path, by: &Writer, device: &DeviceId, body: &str) -> Result<Doc> {
    let made = create(root, device, body)?;
    by.begins(&made.id, body);
    Ok(made)
}

pub fn create_named_by(root: &Path, by: &Writer, id: &str, body: &str) -> Result<bool> {
    let made = create_named(root, id, body)?;
    if made {
        by.begins(id, body);
    }
    Ok(made)
}

pub fn create_named(root: &Path, id: &str, body: &str) -> Result<bool> {
    crate::crossing::may_write_documents(root)?;
    std::fs::create_dir_all(root)?;
    let _ = crate::paths::ours_alone(root);
    let at = resolve(root, id)?;
    match std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&at)
    {
        Ok(file) => {
            drop(file);
            match written(root, id, body) {
                Ok(()) => Ok(true),
                Err(e) => {
                    let _ = std::fs::remove_file(&at);
                    Err(e)
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(Error::Io(e)),
    }
}

/// The editor hands back what it loaded with its own line endings and without the last newline,
/// and neither is a change somebody made.
pub fn unchanged(was: &str, now: &str) -> bool {
    let plain = |said: &str| settled(&said.replace("\r\n", "\n"));
    plain(was) == plain(now)
}

fn written(root: &Path, id: &str, body: &str) -> Result<()> {
    let (at, whole) = to_write(root, id, body)?;
    write_atomic(&at, whole.as_bytes())
}

/// Lands only while the disk still holds the body that `print` names, checked again just before.
fn written_over(root: &Path, id: &str, body: &str, print: &str) -> Result<bool> {
    let (at, whole) = to_write(root, id, body)?;
    crate::store::write_atomic_if(&at, whole.as_bytes(), || {
        Ok(print_of(&at)?.as_deref() == Some(print))
    })
}

fn to_write(root: &Path, id: &str, body: &str) -> Result<(std::path::PathBuf, String)> {
    let whole = settled(body);
    let bytes = whole.len() as u64;
    if bytes > BODY_AT_MOST {
        return Err(Error::DocumentTooBig {
            bytes,
            limit: BODY_AT_MOST,
        });
    }
    let at = resolve(root, id)?;
    std::fs::create_dir_all(root)?;
    let _ = crate::paths::ours_alone(root);
    Ok((at, whole))
}

/// What happened when a book was asked to name pages at its end. One answer for every door, so
/// the window and the assistant cannot come to differ about when a line is written.
#[derive(Debug, PartialEq, Eq)]
pub enum Naming {
    Wrote { named: Vec<String>, whole: String },
    Fenced,
    WouldRename,
    Nothing,
}

pub fn name_at_end(
    door: &(impl Door + ?Sized),
    by: &Writer,
    parent: &str,
    which: &[&str],
) -> Result<Naming> {
    alone(door, |root| {
        let body = read(root, parent)?;
        let told: Vec<String> = crate::refs::paper_lines(&body)
            .into_iter()
            .map(|(one, _)| one)
            .collect();
        let mut cards: Vec<String> = Vec::new();
        let mut named: Vec<String> = Vec::new();
        for one in which {
            if told.iter().any(|said| said == one) || named.iter().any(|said| said == one) {
                continue;
            }
            // The lock is held over this and all that is wanted is a name: the opening few
            // thousand bytes hold it, and a chapter can run to half a megabyte.
            let title = resolve(root, one)
                .map(|at| opening(&at))
                .unwrap_or_default();
            cards.push(crate::refs::card(one, &title));
            named.push((*one).to_string());
        }
        if cards.is_empty() {
            return Ok(Naming::Nothing);
        }
        if ends_fenced(&body) {
            return Ok(Naming::Fenced);
        }
        let whole = named_after(&body, &cards);
        if titled(&body) != titled(&whole) {
            return Ok(Naming::WouldRename);
        }
        by.passes(parent, body.as_bytes(), &whole, Step::Follows);
        written(root, parent, &whole)?;
        Ok(Naming::Wrote {
            named,
            whole: settled(&whole),
        })
    })
}

fn named_after(body: &str, cards: &[String]) -> String {
    let ending = match body.contains("\r\n") {
        true => "\r\n",
        false => "\n",
    };
    let mut lines: Vec<String> = body.lines().map(str::to_string).collect();
    while lines.last().is_some_and(|one| one.trim().is_empty()) {
        lines.pop();
    }
    for card in cards {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push(card.clone());
    }
    let mut out = lines.join(ending);
    if !out.ends_with('\n') {
        out.push_str(ending);
    }
    out
}

pub const SUMMARY_AT_MOST: usize = 2_000;
pub const NOTES_AT_MOST: usize = 4_000;

const LOCK: &str = ".lock";
const TURN: &str = ".turn";
/// Waiting beats refusing: the writers that queue here are a saving editor, a sync round and an
/// agent, and every one of them holds it for a write, not for a session.
pub const LOCK_WAIT: Duration = Duration::from_millis(2_000);
const LOCK_POLL: Duration = Duration::from_millis(5);

pub struct Alone {
    file: std::fs::File,
    root: PathBuf,
}

impl Drop for Alone {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

pub trait Door {
    fn root(&self) -> &Path;
    fn taken(&self) -> Result<Option<Alone>>;
}

impl Door for Path {
    fn root(&self) -> &Path {
        self
    }

    fn taken(&self) -> Result<Option<Alone>> {
        hold(self).map(Some).ok_or(Error::AlreadyRunning)
    }
}

impl Door for PathBuf {
    fn root(&self) -> &Path {
        self
    }

    fn taken(&self) -> Result<Option<Alone>> {
        self.as_path().taken()
    }
}

impl Door for Alone {
    fn root(&self) -> &Path {
        &self.root
    }

    fn taken(&self) -> Result<Option<Alone>> {
        Ok(None)
    }
}

impl<D: Door + ?Sized> Door for &D {
    fn root(&self) -> &Path {
        (**self).root()
    }

    fn taken(&self) -> Result<Option<Alone>> {
        (**self).taken()
    }
}

/// For a writer that would rather carry on unheld than not write at all.
pub fn hold(root: &Path) -> Option<Alone> {
    hold_by(root, Instant::now() + LOCK_WAIT)
}

pub fn hold_by(root: &Path, until: Instant) -> Option<Alone> {
    held_by(root, LOCK, until)
}

/// One writer at a time on what `name` guards in `root`, across processes; `None` once the wait runs out.
pub fn hold_named(root: &Path, name: &str, wait_ms: u64) -> Option<Alone> {
    held_by(root, name, Instant::now() + Duration::from_millis(wait_ms))
}

pub fn a_lock(leaf: &str) -> bool {
    let named = leaf.strip_suffix(TURN).unwrap_or(leaf);
    named == LOCK || crate::attach::LOCKS.contains(&named)
}

fn held_by(root: &Path, name: &str, until: Instant) -> Option<Alone> {
    std::fs::create_dir_all(root).ok()?;
    let turn = taken(&root.join(format!("{name}{TURN}")), until)?;
    let file = taken(&root.join(name), until);
    drop(turn);
    file.map(|file| Alone {
        file,
        root: root.to_path_buf(),
    })
}

fn taken(at: &Path, until: Instant) -> Option<std::fs::File> {
    loop {
        let taken = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(at)
            .ok()
            .filter(|file| file.try_lock().is_ok());
        if taken.is_some() || Instant::now() >= until {
            return taken;
        }
        std::thread::sleep(LOCK_POLL);
    }
}

fn alone<T>(door: &(impl Door + ?Sized), work: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    crate::crossing::may_write_documents(door.root())?;
    let held = door.taken()?;
    let out = work(door.root());
    drop(held);
    out
}

/// What a watcher compares to tell that a body moved: a body writes no event to notice it by.
pub fn print(root: &Path) -> String {
    told_bodies(root)
        .iter()
        .map(|(id, told)| format!("{id}:{told}"))
        .collect::<Vec<_>>()
        .join("|")
}

pub fn told_bodies(root: &Path) -> std::collections::BTreeMap<String, String> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Default::default();
    };
    entries
        .filter_map(|one| one.ok())
        .filter(|one| one.file_type().map(|kind| kind.is_file()).unwrap_or(false))
        .filter_map(|one| {
            let id = named(&one.path())?;
            Some((id, told_as(&one.metadata().ok()?)?))
        })
        .collect()
}

/// One document's share of `print`, as `told_bodies` reads it.
pub fn told_of(root: &Path, id: &str) -> Option<String> {
    told_as(&std::fs::metadata(resolve(root, id).ok()?).ok()?)
}

fn told_as(told: &std::fs::Metadata) -> Option<String> {
    let when = told
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some(format!("{}:{}", told.len(), when.as_nanos()))
}

pub const IMPORTS: [&str; 3] = ["md", "markdown", "txt"];

pub fn importable(at: &Path) -> bool {
    match at.extension().and_then(|one| one.to_str()) {
        None => at.file_name().is_some(),
        Some(one) => IMPORTS.contains(&one.to_lowercase().as_str()),
    }
}

pub const WEB_PAGES: [&str; 2] = ["html", "htm"];

fn a_web_page(at: &Path) -> bool {
    at.extension()
        .and_then(|one| one.to_str())
        .is_some_and(|one| WEB_PAGES.contains(&one.to_lowercase().as_str()))
}

pub fn read_outside(at: &Path) -> Result<String> {
    outside_within(at, BODY_AT_MOST, importable)
}

/// A web page brought in to become a document: its styles and pictures weigh more than the words it leaves.
pub fn read_web_page_outside(at: &Path) -> Result<String> {
    outside_within(at, crate::arriving::WORD_AT_MOST, a_web_page)
}

pub fn read_to_show(at: &Path) -> Result<String> {
    outside_within(at, READ_AT_MOST, importable)
}

fn outside_within(at: &Path, ceiling: u64, takes: fn(&Path) -> bool) -> Result<String> {
    if !takes(at) {
        return Err(Error::OutsideTheStore(at.display().to_string()));
    }
    let file = std::fs::File::open(at)?;
    crate::counting::opened();
    if !file.metadata()?.is_file() {
        return Err(Error::OutsideTheStore(at.display().to_string()));
    }
    let weighs = file.metadata()?.len();
    if weighs > ceiling {
        return Err(Error::DocumentTooBig {
            bytes: weighs,
            limit: ceiling,
        });
    }
    let mut body = String::new();
    let read = file.take(ceiling + 1).read_to_string(&mut body)? as u64;
    if read > ceiling {
        return Err(Error::DocumentTooBig {
            bytes: read,
            limit: ceiling,
        });
    }
    Ok(body)
}

pub fn read(root: &Path, id: &str) -> Result<String> {
    read_waiting(root, id, |_| false)
}

pub fn read_patiently(root: &Path, id: &str) -> Result<String> {
    read_waiting(root, id, crate::store::for_a_moment)
}

fn read_waiting(root: &Path, id: &str, passing: fn(&std::io::Error) -> bool) -> Result<String> {
    let at = resolve(root, id)?;
    let file = crate::store::again(|| std::fs::File::open(&at), passing)?;
    crate::counting::opened();
    if !file.metadata()?.is_file() {
        return Err(Error::OutsideTheStore(id.to_string()));
    }
    let mut body = String::new();
    let read = file.take(BODY_AT_MOST + 1).read_to_string(&mut body)? as u64;
    if read > BODY_AT_MOST {
        return Err(Error::DocumentTooBig {
            bytes: read,
            limit: BODY_AT_MOST,
        });
    }
    Ok(body)
}

/// What came out, and what could not: a page missing from disk is left behind, and saying so
/// is the only way the person learns their book came out a chapter short.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Taken {
    pub files: usize,
    pub missed: usize,
    pub left: Vec<String>,
}

pub fn exported(data: &Path, id: &str, into: &Path) -> Result<Taken> {
    with_pages(data, id, &[], into, None)
}

/// The pages travel with the document: a book exported by its cover alone is not the book.
pub fn with_pages(
    data: &Path,
    id: &str,
    pages: &[String],
    into: &Path,
    also: Option<&Path>,
) -> Result<Taken> {
    laid_out_as(data, id, pages, into, None, also)
}

pub fn laid_out_as(
    data: &Path,
    id: &str,
    pages: &[String],
    into: &Path,
    called: Option<&str>,
    also: Option<&Path>,
) -> Result<Taken> {
    let body = read(&data.join("docs"), id)?;
    let out = TakenOut {
        called,
        also,
        shown: &|_| None,
    };
    laid_out_from(data, id, &body, pages, into, &out)
}

pub struct TakenOut<'a> {
    pub called: Option<&'a str>,
    pub also: Option<&'a Path>,
    pub shown: &'a dyn Fn(&str) -> Option<String>,
}

/// Taken out from words given here rather than read from the store, as a task's dressed page is.
pub fn laid_out_from(
    data: &Path,
    id: &str,
    body: &str,
    pages: &[String],
    into: &Path,
    out: &TakenOut,
) -> Result<Taken> {
    let (called, also) = (out.called, out.also);
    let body = (out.shown)(body).unwrap_or_else(|| body.to_string());

    let named = match called {
        Some(one) => one.to_string(),
        None => {
            let named = titled(&body);
            spelled(if named.is_empty() { id } else { &named })
        }
    };
    let folder = made_folder(data, into, &named)?;

    let wide = pages.len().to_string().len().max(2);
    let mut missed = 0;
    let mut written: Vec<(String, String, String)> = Vec::new();
    for (n, page) in pages.iter().enumerate() {
        let Ok(body) = read(&data.join("docs"), page) else {
            missed += 1;
            continue;
        };
        let body = (out.shown)(&body).unwrap_or(body);
        let title = titled(&body);
        let title = spelled(if title.is_empty() { page } else { &title });
        let at = format!("{:0wide$} {title}.{EXTENSION}", n + 1);
        written.push((page.clone(), at, body));
    }

    let toward = |to: tisty_markdown::Toward| {
        let found = written.iter().find(|(file, _, body)| match to {
            tisty_markdown::Toward::Doc(one) => file == one,
            tisty_markdown::Toward::Ref(name) => titled(body).eq_ignore_ascii_case(name),
        });
        found.map(|(_, at, _)| at.clone())
    };
    let beside = |body: &str| tisty_markdown::to_standard(body, &toward);

    let mut taken = laid_out(
        data,
        &beside(&body),
        &folder,
        &format!("{named}.{EXTENSION}"),
        also,
    )?;
    for (_, at, body) in &written {
        let more = laid_out(data, &beside(body), &folder, at, also)?;
        taken.files += more.files;
        for one in more.left {
            left_behind(&mut taken.left, one);
        }
    }
    Ok(Taken {
        files: taken.files,
        missed,
        left: taken.left,
    })
}

/// A new folder for an export, never one inside the store or one already there.
pub fn made_folder(data: &Path, into: &Path, named: &str) -> Result<PathBuf> {
    if into.starts_with(data) || data.starts_with(into) {
        return Err(Error::OutsideTheStore(into.display().to_string()));
    }
    let folder = into.join(named);
    std::fs::create_dir_all(into)?;
    if folder.exists() {
        return Err(Error::AlreadyTakenOut(named.to_string()));
    }
    std::fs::create_dir(&folder)?;
    Ok(folder)
}

fn left_behind(left: &mut Vec<String>, one: String) {
    if !left.contains(&one) {
        left.push(one);
    }
}

fn shelved<'a>(from: &'a Path, held: &Path, also: Option<&Path>) -> Option<&'a Path> {
    from.strip_prefix(held)
        .ok()
        .or_else(|| also.and_then(|beside| from.strip_prefix(beside.join("attachments")).ok()))
}

fn laid_out(
    data: &Path,
    body: &str,
    folder: &Path,
    named: &str,
    also: Option<&Path>,
) -> Result<Taken> {
    let references = crate::refs::extract(body).into_iter().map(|one| one.target);
    let (taken, copied) = carried(data, references, folder, also)?;
    write_atomic(&folder.join(named), beside(body, &copied).as_bytes())?;
    Ok(taken)
}

/// The files of a task's notes, beside its page in a folder an export already made.
pub fn files_out(
    data: &Path,
    references: &[String],
    folder: &Path,
    also: Option<&Path>,
) -> Result<Taken> {
    let named = references
        .iter()
        .filter_map(|one| crate::attach::canonical(one));
    carried(data, named, folder, also).map(|(taken, _)| taken)
}

fn carried(
    data: &Path,
    references: impl Iterator<Item = String>,
    folder: &Path,
    also: Option<&Path>,
) -> Result<(Taken, std::collections::BTreeSet<String>)> {
    let held = data.join("attachments");
    let mut taken = Taken::default();
    let mut copied = std::collections::BTreeSet::new();
    for one in references {
        if !one.starts_with("attachments/") {
            continue;
        }
        let Some(from) = crate::attach::found_within(&one, data, also) else {
            left_behind(&mut taken.left, one);
            continue;
        };
        let Some(rest) = shelved(&from, &held, also) else {
            continue;
        };
        let at = folder.join("attachments").join(rest);
        if let Some(under) = at.parent() {
            std::fs::create_dir_all(under)?;
        }
        if std::fs::copy(&from, &at).is_ok() {
            taken.files += 1;
            copied.extend(crate::attach::leaf_of(&one).map(str::to_string));
        } else {
            left_behind(&mut taken.left, one);
        }
    }
    Ok((taken, copied))
}

// Only a file that was copied is named where it now sits; a link that merely looks like one stays.
fn beside(body: &str, copied: &std::collections::BTreeSet<String>) -> String {
    let mut out = body.to_string();
    for leaf in copied {
        for lead in ["](", "](<", "]: ", "]: <", "=\"", "='", "="] {
            out = out.replace(
                &format!("{lead}{leaf}"),
                &format!("{lead}attachments/{leaf}"),
            );
        }
    }
    out
}

/// Fails with the id of a document that could not be read, so nothing is called loose on a guess.
pub fn referenced(root: &Path) -> std::result::Result<Vec<String>, String> {
    let mut named = Vec::new();
    for doc in all(root) {
        let body = read(root, &doc.id).map_err(|e| {
            crate::witness::warn(
                crate::witness::channel::ATTACH,
                "a document could not be read while counting what is still named",
                &[
                    ("id", crate::witness::Fact::Id(doc.id.clone())),
                    ("why", crate::witness::Fact::Why(e.to_string())),
                ],
            );
            doc.id.clone()
        })?;
        named.extend(
            crate::refs::extract(&body)
                .into_iter()
                .map(|one| one.target),
        );
    }
    Ok(named)
}

pub fn remove(root: &Path, id: &str) -> Result<()> {
    crate::crossing::may_write_documents(root)?;
    let at = resolve(root, id)?;
    match std::fs::remove_file(at) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Error::Io(e)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stray {
    pub file: String,
    pub title: String,
    pub bytes: u64,
    pub when: i64,
}

pub fn strayed(root: &Path, alive: &[String]) -> Vec<Stray> {
    loose(root, alive)
        .into_iter()
        .map(|one| {
            let at = resolve(root, &one.id).ok();
            let told = at.as_ref().and_then(|at| std::fs::metadata(at).ok());
            Stray {
                title: one.title,
                file: one.id,
                bytes: told.as_ref().map(|one| one.len()).unwrap_or(0),
                when: told
                    .and_then(|one| one.modified().ok())
                    .and_then(|one| one.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|one| one.as_secs() as i64)
                    .unwrap_or(0),
            }
        })
        .collect()
}

pub fn missing(root: &Path, alive: &[String]) -> Vec<String> {
    alive
        .iter()
        .filter(|id| !resolve(root, id).is_ok_and(|at| at.exists()))
        .cloned()
        .collect()
}

pub fn loose(root: &Path, alive: &[String]) -> Vec<Doc> {
    let held: std::collections::BTreeSet<&str> = alive.iter().map(String::as_str).collect();
    all(root)
        .into_iter()
        .filter(|one| !held.contains(one.id.as_str()))
        .collect()
}

pub fn sweep(root: &Path, shed: &std::collections::BTreeSet<String>) -> usize {
    let mut gone = 0;
    for id in shed {
        let Ok(at) = resolve(root, id) else {
            continue;
        };
        match std::fs::remove_file(&at) {
            Ok(()) => gone += 1,
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => {}
            Err(why) => crate::witness::warn(
                crate::witness::channel::STORE,
                "a deleted document kept its file, and it is swept again at the next opening",
                &[
                    ("at", crate::witness::Fact::Id(id.clone())),
                    ("why", crate::witness::Fact::Why(why.to_string())),
                ],
            ),
        }
        forget_carried(root.parent().unwrap_or(root), id);
    }
    if gone > 0 {
        crate::witness::note(
            crate::witness::channel::STORE,
            "documents deleted elsewhere had their files taken out here",
            &[("count", crate::witness::Fact::Count(gone))],
        );
    }
    gone
}

pub fn names(root: &Path) -> std::collections::BTreeSet<String> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return std::collections::BTreeSet::new();
    };
    entries
        .filter_map(|one| one.ok())
        .filter(|one| one.file_type().map(|kind| kind.is_file()).unwrap_or(false))
        .filter_map(|one| named(&one.path()))
        .collect()
}

pub fn title_of(root: &Path, id: &str) -> Option<String> {
    let at = resolve(root, id).ok()?;
    at.is_file().then(|| opening(&at))
}

pub fn all(root: &Path) -> Vec<Doc> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found: Vec<Doc> = entries
        .filter_map(|one| one.ok())
        .filter(|one| one.file_type().map(|kind| kind.is_file()).unwrap_or(false))
        .filter_map(|one| {
            let at = one.path();
            let id = named(&at)?;
            Some(Doc {
                title: opening(&at),
                id,
            })
        })
        .collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

pub fn resolve(root: &Path, id: &str) -> Result<PathBuf> {
    if !well_formed(id) {
        return Err(Error::OutsideTheStore(id.to_string()));
    }
    Ok(root.join(format!("{id}.{EXTENSION}")))
}

pub fn well_formed(id: &str) -> bool {
    let Some((device, number)) = id.rsplit_once('-') else {
        return false;
    };
    crate::store::is_device_name(device)
        && !number.is_empty()
        && number.len() <= 12
        && number.chars().all(|c| c.is_ascii_digit())
}

pub fn a_body(leaf: &str) -> bool {
    named(Path::new(leaf)).is_some()
}

fn named(at: &Path) -> Option<String> {
    if at.extension()? != EXTENSION {
        return None;
    }
    let id = at.file_stem()?.to_str()?.to_string();
    well_formed(&id).then_some(id)
}

fn spent(root: &Path, device: &DeviceId) -> PathBuf {
    root.join(format!(".spent-{}", stem(device)))
}

fn spend(root: &Path, device: &DeviceId, number: u64) {
    let at = spent(root, device);
    if let Err(e) = write_atomic(&at, number.to_string().as_bytes()) {
        crate::witness::warn(
            crate::witness::channel::STORE,
            "the highest document name given out could not be kept, so a deleted one could come back",
            &[("why", crate::witness::Fact::Why(e.to_string()))],
        );
    }
}

fn next(root: &Path, device: &DeviceId) -> u64 {
    let mine = format!("{}-", stem(device));
    // Only the names are weighed: opening every body for its title cost a big library a pause per new document.
    let on_disk = names(root)
        .iter()
        .filter_map(|id| id.strip_prefix(&mine))
        .filter_map(|number| number.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    let given = std::fs::read_to_string(spent(root, device))
        .ok()
        .and_then(|said| said.trim().parse::<u64>().ok())
        .unwrap_or(0);
    on_disk.max(given) + 1
}

fn stem(device: &DeviceId) -> String {
    let plain = device.0.strip_prefix("dev_").unwrap_or(&device.0);
    let kept: String = plain
        .chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    if kept.is_empty() {
        "device".to_string()
    } else {
        kept
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sighting {
    pub id: String,
    pub title: String,
    pub line: String,
}

pub const SAID_AT_MOST: usize = 160;

fn skipped(chars: &mut std::iter::Peekable<std::str::Chars>, opens: char, shuts: char) {
    let mut depth = 1;
    for one in chars.by_ref() {
        if one == opens {
            depth += 1;
        } else if one == shuts {
            depth -= 1;
            if depth == 0 {
                return;
            }
        }
    }
}

pub fn bare(line: &str) -> String {
    let line = &unspanned(line);
    let flat = line.trim();
    let quoted = flat.starts_with('>');
    let said = flat
        .trim_start_matches(['>', '#', ' '])
        .trim_start()
        .trim_start_matches(['-', '*', '+'])
        .trim_start();
    let said = said
        .strip_prefix("[ ] ")
        .or(said.strip_prefix("[x] "))
        .unwrap_or(said);
    let said = match quoted {
        true => crate::refs::alerted(said).unwrap_or(said),
        false => said,
    };

    let mut out = String::with_capacity(said.len());
    let mut chars = said.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            '`' | '*' => {}
            '~' if chars.peek() == Some(&'~') => {
                chars.next();
            }
            '!' if chars.peek() == Some(&'[') => {
                chars.next();
            }
            '[' => {}
            ']' => match chars.peek() {
                Some('(') => {
                    chars.next();
                    skipped(&mut chars, '(', ')');
                }
                Some('[') => {
                    chars.next();
                    skipped(&mut chars, '[', ']');
                }
                _ => {}
            },
            '|' => out.push(' '),
            _ => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn bared(body: &str) -> String {
    body.lines().map(bare).collect::<Vec<_>>().join("\n")
}

// A long line is cut around the words it was found by, or the match falls past the cut.
pub fn cut_around(said: String, terms: &[String], most: usize) -> String {
    let chars: Vec<char> = said.chars().collect();
    if chars.len() <= most {
        return said;
    }
    // Folding can drop or add characters, so each folded one keeps the place it came from.
    let mut flat = Vec::new();
    let mut from = Vec::new();
    for (at, one) in chars.iter().enumerate() {
        for folded in crate::text::folded(&one.to_string()).chars() {
            flat.push(folded);
            from.push(at);
        }
    }
    let found = terms
        .iter()
        .filter_map(|term| {
            let term: Vec<char> = term.chars().collect();
            flat.windows(term.len().max(1))
                .position(|one| one == term.as_slice())
        })
        .min()
        .and_then(|at| from.get(at).copied())
        .unwrap_or(0);
    let start = found.saturating_sub(most / 3).min(chars.len() - most);
    let end = start + most;
    let mut shown: Vec<char> = chars[start..end].to_vec();
    if start > 0 {
        shown[0] = '…';
    }
    if end < chars.len() {
        shown[most - 1] = '…';
    }
    shown.into_iter().collect()
}

fn line_saying(body: &str, terms: &[String]) -> Option<String> {
    let mut best: Option<(usize, String)> = None;
    let mut backup: Option<(usize, String)> = None;
    let mut fence = Fencing::default();
    let front = tisty_markdown::front::span(body).map_or(0, |at| body[..at.end].lines().count());

    for (at, line) in body.lines().enumerate() {
        if at < front && crate::task_docs::bookkept(line) {
            continue;
        }
        let drawn = fence.inside(line);
        let said = bare(line);
        let flat = crate::text::folded(&said);
        let held = terms.iter().filter(|term| flat.contains(*term)).count();
        if held == 0 {
            continue;
        }
        let slot = if drawn || wordless(&said) {
            &mut backup
        } else {
            &mut best
        };
        if slot.as_ref().is_none_or(|(had, _)| held > *had) {
            *slot = Some((held, said));
        }
        if best.as_ref().is_some_and(|(had, _)| *had == terms.len()) {
            break;
        }
    }
    best.or(backup).map(|(_, said)| said)
}

pub const CORPUS_AT_MOST: usize = 64 * 1024 * 1024;

struct Held {
    stamp: (u64, u64),
    flat: String,
}

pub struct Corpus {
    kept: std::collections::HashMap<String, Held>,
    bytes: usize,
    room: usize,
}

impl Default for Corpus {
    fn default() -> Self {
        Self::holding(CORPUS_AT_MOST)
    }
}

fn stamped(at: &Path) -> Option<(u64, u64)> {
    let told = std::fs::metadata(at).ok()?;
    let when = told
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some((told.len(), when.as_nanos() as u64))
}

impl Corpus {
    pub fn holding(room: usize) -> Self {
        Self {
            kept: std::collections::HashMap::new(),
            bytes: 0,
            room,
        }
    }

    pub fn forget(&mut self, id: &str) {
        if let Some(gone) = self.kept.remove(id) {
            self.bytes -= gone.flat.len();
        }
    }

    pub fn held(&self) -> usize {
        self.bytes
    }

    fn flattened(&mut self, root: &Path, id: &str) -> Option<&str> {
        let at = resolve(root, id).ok()?;
        let stamp = stamped(&at)?;
        if !self.kept.get(id).is_some_and(|one| one.stamp == stamp) {
            self.forget(id);
            let flat = crate::text::folded(&bared(&read(root, id).ok()?));
            if self.bytes + flat.len() > self.room {
                return None;
            }
            self.bytes += flat.len();
            self.kept.insert(id.to_string(), Held { stamp, flat });
        }
        self.kept.get(id).map(|one| one.flat.as_str())
    }

    pub fn searching(
        &mut self,
        root: &Path,
        query: &str,
        most: usize,
        wanted: impl Fn(&str) -> bool,
    ) -> Vec<Sighting> {
        let terms = crate::text::terms(query);
        if terms.is_empty() {
            return Vec::new();
        }

        let mut found = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for doc in all(root) {
            seen.insert(doc.id.clone());
            if found.len() >= most || !wanted(&doc.id) {
                continue;
            }
            let title = doc.title.clone();
            let flat = crate::text::folded(&title);
            let missing: Vec<&String> = terms
                .iter()
                .filter(|term| !flat.contains(term.as_str()))
                .collect();
            if missing.is_empty() {
                found.push(Sighting {
                    id: doc.id,
                    title,
                    line: String::new(),
                });
                continue;
            }
            let sighted = match self.flattened(root, &doc.id) {
                Some(flat) => missing.iter().all(|term| flat.contains(term.as_str())),
                None => read(root, &doc.id)
                    .map(|body| {
                        let flat = crate::text::folded(&bared(&body));
                        missing.iter().all(|term| flat.contains(term.as_str()))
                    })
                    .unwrap_or(false),
            };
            if !sighted {
                continue;
            }
            let Ok(body) = read(root, &doc.id) else {
                continue;
            };
            if let Some(line) = line_saying(&body, &terms) {
                found.push(Sighting {
                    id: doc.id,
                    title,
                    line,
                });
            }
        }
        self.kept.retain(|id, _| seen.contains(id));
        self.bytes = self.kept.values().map(|one| one.flat.len()).sum();
        found
    }
}

fn opening(at: &Path) -> String {
    let Ok(file) = std::fs::File::open(at) else {
        return String::new();
    };
    let mut head = Vec::new();
    let _ = (&file).take(TITLE_AT_MOST).read_to_end(&mut head);
    let mut said = String::from_utf8_lossy(&head).into_owned();
    // A front matter that does not close within the slice would hand its own lines over as the title.
    if tisty_markdown::front::opens(&said) && tisty_markdown::front::span(&said).is_none() {
        let mut rest = Vec::new();
        let _ = (&file).take(BODY_AT_MOST).read_to_end(&mut rest);
        said.push_str(&String::from_utf8_lossy(&rest));
    }
    titled(&said)
}

#[cfg(test)]
#[path = "docs_naming.rs"]
mod naming;

#[cfg(test)]
#[path = "docs_test.rs"]
mod tests;

#[cfg(test)]
#[path = "docs_speaks.rs"]
mod speaks_cases;
