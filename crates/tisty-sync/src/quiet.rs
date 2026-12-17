use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tisty_core::docs::Carried;

use crate::PAPERS;
use crate::papers::Answers;

const MEMO: &str = "pages-quiet";
const SHAPE: &str = "quiet 1";
// FAT keeps two seconds and many clouds one: a time this close to the listing may hide a second write.
const RACY: Duration = Duration::from_secs(3);
// On Windows a listing lags a write through a handle still open, so even a quiet document is read now and then.
const TRUSTED_FOR: Duration = Duration::from_secs(10 * 60);

type Listing = BTreeMap<String, String>;

#[derive(Default)]
pub(crate) struct Quiet {
    place: String,
    at: u64,
    seen: BTreeMap<String, String>,
    kept: BTreeMap<String, String>,
    stood: BTreeMap<String, String>,
    trusted: bool,
    looked: bool,
}

pub(crate) fn looked(
    data: &Path,
    dest: &Path,
    alive: &[String],
    said: &Carried,
    told: Option<&BTreeMap<String, Answers>>,
) -> Quiet {
    told.and_then(|told| seen(data, dest, alive, said, told))
        .unwrap_or_default()
}

fn seen(
    data: &Path,
    dest: &Path,
    alive: &[String],
    said: &Carried,
    told: &BTreeMap<String, Answers>,
) -> Option<Quiet> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    let bases = alive
        .iter()
        .find_map(|id| tisty_core::docs::carried_at(data, id))?
        .parent()?
        .to_path_buf();
    let here = listed(&data.join(PAPERS))?;
    let there = listed(&dest.join(PAPERS))?;
    let bases = listed(&bases)?;
    let mut seen = BTreeMap::new();
    for id in alive {
        let Ok(leaf) = tisty_core::docs::resolve(Path::new(""), id) else {
            continue;
        };
        let leaf = leaf.to_string_lossy().into_owned();
        let stamps = [
            here.get(&leaf),
            there.get(&leaf),
            there.get(&format!(".{leaf}.icloud")),
            bases.get(&leaf),
        ];
        // A body the listing misses may be there under another case, where no stamp would ever tell it changed.
        let unlisted = stamps[0].is_none() || stamps[1].is_none() || stamps[3].is_none();
        if unlisted || stamps.iter().flatten().any(|one| racy(one, now)) {
            continue;
        }
        let newest = told.get(id).and_then(|one| one.newest.as_deref());
        let line = format!("{stamps:?}\t{:?}\t{newest:?}", said.of(id));
        seen.insert(id.clone(), tisty_core::attach::printed(line.as_bytes()));
    }
    let mut quiet = Quiet {
        place: tisty_core::paths::told_of(dest).replace('\n', "\t"),
        at: now.as_secs(),
        seen,
        looked: true,
        ..Quiet::default()
    };
    quiet.read(data, now.as_secs());
    Some(quiet)
}

fn racy(stamp: &str, now: Duration) -> bool {
    let written = stamp
        .split(':')
        .nth(1)
        .and_then(|nanos| nanos.parse::<u128>().ok());
    written.is_none_or(|nanos| nanos + RACY.as_nanos() > now.as_nanos())
}

fn listed(dir: &Path) -> Option<Listing> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Listing::new()),
        Err(_) => return None,
    };
    let mut listing = Listing::new();
    for entry in entries {
        let entry = entry.ok()?;
        let told = entry.metadata().ok()?;
        let written = told
            .modified()
            .ok()
            .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
            .map_or(String::new(), |at| at.as_nanos().to_string());
        listing.insert(
            entry.file_name().to_string_lossy().into_owned(),
            format!("{}:{written}:{}", told.len(), kind(&told)),
        );
    }
    Some(listing)
}

fn kind(told: &std::fs::Metadata) -> char {
    let kind = told.file_type();
    match () {
        _ if kind.is_symlink() => 'l',
        _ if kind.is_dir() => 'd',
        _ if kind.is_file() => 'f',
        _ => 'o',
    }
}

impl Quiet {
    fn read(&mut self, data: &Path, now: u64) {
        let Ok(said) = std::fs::read_to_string(data.join(MEMO)) else {
            return;
        };
        let mut lines = said.lines();
        let (Some(SHAPE), Some(place), Some(at)) = (lines.next(), lines.next(), lines.next())
        else {
            return;
        };
        let Ok(at) = at.parse::<u64>() else {
            return;
        };
        if place != self.place || at > now || now - at >= TRUSTED_FOR.as_secs() {
            return;
        }
        self.kept = lines
            .filter_map(|line| line.split_once('\t'))
            .map(|(id, print)| (id.to_string(), print.to_string()))
            .collect();
        self.at = at;
        self.trusted = true;
    }

    /// Seen just as when it was last found settled on both sides, so reading it would settle it again.
    pub(crate) fn still(&mut self, id: &str) -> bool {
        let still = self.trusted
            && self
                .seen
                .get(id)
                .is_some_and(|print| self.kept.get(id) == Some(print));
        if still {
            self.stood(id);
        }
        still
    }

    pub(crate) fn stood(&mut self, id: &str) {
        if let Some(print) = self.seen.get(id) {
            self.stood.insert(id.to_string(), print.clone());
        }
    }

    pub(crate) fn keep(self, data: &Path) {
        if !self.looked || self.stood.is_empty() {
            return forget(data);
        }
        if self.trusted && self.stood == self.kept {
            return;
        }
        let mut said = format!("{SHAPE}\n{}\n{}\n", self.place, self.at);
        for (id, print) in &self.stood {
            said.push_str(&format!("{id}\t{print}\n"));
        }
        match tisty_core::store::write_atomic(&data.join(MEMO), said.as_bytes()) {
            Ok(()) => {
                let _ = tisty_core::paths::ours_alone(&data.join(MEMO));
            }
            Err(_) => forget(data),
        }
    }
}

fn forget(data: &Path) {
    let _ = std::fs::remove_file(data.join(MEMO));
}

#[cfg(test)]
#[path = "quiet_test.rs"]
mod tests;
