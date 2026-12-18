use std::path::Path;

use serde::Deserialize;

use crate::folio_client::{self, Door, Refused, Start, Stopped, Stored, Version};
use crate::folio_limits::{self, FolioLimits};
use crate::share_provider::{Admission, Pass, ShareProvider};
use crate::{folio_pace, folio_today};

const MARK: &[u8] = b"TENV";
const MANIFEST_AT_MOST: usize = 16_384;
const MS: u64 = 1000;

pub struct Folio<'a> {
    door: &'a dyn Door,
    home: &'a Path,
}

impl<'a> Folio<'a> {
    pub fn new(door: &'a dyn Door, home: &'a Path) -> Self {
        Self { door, home }
    }
}

#[derive(Deserialize)]
struct Part {
    name: String,
    #[serde(default)]
    sealed_size: u64,
    #[serde(default)]
    open_size: u64,
}

#[derive(Deserialize)]
struct Manifest {
    parts: Vec<Part>,
}

fn parts_of(envelope: &[u8]) -> Option<Vec<Part>> {
    if envelope.get(..MARK.len())? != MARK {
        return None;
    }
    let size = u32::from_be_bytes(envelope.get(4..8)?.try_into().ok()?) as usize;
    if size > MANIFEST_AT_MOST {
        return None;
    }
    let manifest = envelope.get(8..8 + size)?;
    serde_json::from_slice::<Manifest>(manifest)
        .ok()
        .map(|one| one.parts)
}

fn past(carried: u64, most: Option<u64>) -> bool {
    most.is_some_and(|most| carried > most)
}

fn gated(refused: Refused) -> Stopped {
    Stopped::Gated(refused)
}

fn biggest(parts: &[Part], name: &str) -> u64 {
    parts
        .iter()
        .filter(|one| one.name == name)
        .map(|one| one.sealed_size.max(one.open_size))
        .max()
        .unwrap_or(0)
}

fn sealed_sum<'a>(parts: impl Iterator<Item = &'a Part>) -> u64 {
    parts.map(|one| one.sealed_size).sum()
}

// The tops of withinTops and filesWithinTops in Folio's upload.ts; a manifest this Tisty cannot read is Folio's to judge.
fn main_fits(limits: &FolioLimits, envelope: &[u8]) -> Result<(), Stopped> {
    if past(envelope.len() as u64, limits.envelope_bytes_at_most) {
        return Err(gated(Refused::TooBig));
    }
    let Some(parts) = parts_of(envelope) else {
        return Ok(());
    };
    let pictures = || parts.iter().filter(|one| one.name == "picture");
    let over = past(pictures().count() as u64, limits.pictures_at_most)
        || past(biggest(&parts, "picture"), limits.picture_bytes_at_most)
        || past(sealed_sum(pictures()), limits.pictures_bytes_at_most)
        || past(biggest(&parts, "first"), limits.first_bytes_at_most)
        || past(biggest(&parts, "rest"), limits.rest_bytes_at_most);
    if over {
        return Err(gated(Refused::TooBig));
    }
    Ok(())
}

fn files_fit(limits: &FolioLimits, envelope: &[u8]) -> Result<(), Stopped> {
    let Some(parts) = parts_of(envelope) else {
        return Ok(());
    };
    let opened: u64 = parts.iter().map(|one| one.open_size).sum();
    let over = past(parts.len() as u64, limits.files_at_most)
        || past(sealed_sum(parts.iter()), limits.files_bytes_at_most)
        || past(opened, limits.files_bytes_at_most);
    if over {
        return Err(gated(Refused::TooBig));
    }
    Ok(())
}

fn day_has_room(home: &Path, limits: &FolioLimits, asked: &Admission<'_>) -> Result<(), Stopped> {
    if asked.new_shares == 0 {
        return Ok(());
    }
    if let Some(until) = folio_today::full_till(home, asked.now) {
        return Err(gated(Refused::SharesToday { until: until * MS }));
    }
    let today = folio_today::shared_today(home, asked.now) + asked.new_shares as u64;
    if past(today, limits.new_shares_a_day) {
        let until = folio_today::next_day(asked.now) * MS;
        return Err(gated(Refused::SharesToday { until }));
    }
    Ok(())
}

fn admitted(home: &Path, asked: &Admission<'_>) -> Result<Pass, Stopped> {
    let limits = folio_limits::in_force(home);
    let now = asked.now;
    if let Some(until) = folio_pace::held_until(home, folio_pace::NETWORK, now) {
        return Err(gated(Refused::Quota { until: until * MS }));
    }
    day_has_room(home, &limits, asked)?;
    if let (Some(held), Some(most)) = (asked.shares_held, limits.shares_at_most)
        && held >= most
    {
        return Err(gated(Refused::SharesFull));
    }
    if let (Some(days), Some(offered)) = (asked.ttl_days, limits.ttl_days.as_deref())
        && !offered.contains(&days)
    {
        return Err(gated(Refused::BadUpload));
    }
    let pressed = match asked.pressed {
        Some(id) => {
            folio_pace::press(home, id, now, Some(&limits))
                .map_err(|free| gated(Refused::Slow { until: free * MS }))?;
            Some((id.to_owned(), now))
        }
        None => None,
    };
    Ok(Pass { limits, pressed })
}

// Held at the write alone, so a halt never changes what a Sync brings in.
fn still_open(home: &Path) -> Result<(), Stopped> {
    let limits = folio_limits::in_force(home);
    if folio_limits::uploads_halted(Some(&limits), crate::policy::now()) {
        return Err(gated(Refused::UploadsOff));
    }
    Ok(())
}

impl ShareProvider for Folio<'_> {
    fn admit(&self, asked: &Admission<'_>) -> Result<Pass, Stopped> {
        admitted(self.home, asked)
    }

    fn fits(&self, pass: &Pass, envelope: &[u8], files: Option<&[u8]>) -> Result<(), Stopped> {
        let weighed = main_fits(&pass.limits, envelope)
            .and_then(|()| files.map_or(Ok(()), |one| files_fit(&pass.limits, one)));
        if weighed.is_err()
            && let Some((id, at)) = &pass.pressed
        {
            folio_pace::take_back(self.home, id, *at);
        }
        weighed
    }

    fn start(&self, _pass: &Pass) -> Result<Start, Stopped> {
        still_open(self.home)?;
        folio_client::start(self.door)
    }

    fn send_version(&self, pass: &Pass, version: &Version<'_>) -> Result<Stored, Stopped> {
        still_open(self.home)?;
        main_fits(&pass.limits, version.envelope)?;
        folio_client::send_version(self.door, version)
    }

    fn send_files(&self, pass: &Pass, id: &str, envelope: &[u8]) -> Result<(), Stopped> {
        still_open(self.home)?;
        files_fit(&pass.limits, envelope)?;
        folio_client::send_files(self.door, id, envelope)
    }

    fn renew(
        &self,
        _pass: &Pass,
        id: &str,
        admin: &str,
        permit: Option<&str>,
    ) -> Result<(), Stopped> {
        folio_client::permit(self.door, id, admin, permit)
    }
}

#[cfg(test)]
#[path = "folio_gate_test.rs"]
mod tests;
