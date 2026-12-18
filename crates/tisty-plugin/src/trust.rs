use serde::{Deserialize, Serialize};
use tisty_share_proto::identity::{
    Certificate, Person, Revocation, ShareKey, Signed, Verdict, check,
};

use crate::Refusal;
use crate::manifest::Manifest;
use crate::package::{LISTING, Package, REVIEW};
use crate::permission::{Class, Rule};

const LISTED: &str = "tisty.plugin.listed.v1";
const REVIEWED: &str = "tisty.plugin.reviewed.v1";
const REVIEWED_TO_CHANGE_TISTY: &str = "tisty.plugin.reviewed-to-change-tisty.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Reviewed,
    ReviewedToChangeTisty,
}

impl Level {
    fn about(self) -> &'static str {
        match self {
            Self::Reviewed => REVIEWED,
            Self::ReviewedToChangeTisty => REVIEWED_TO_CHANGE_TISTY,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub level: Level,
    pub signed: Signed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    pub signed: Signed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roots<'a> {
    pub maker: &'a str,
    pub directory: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Provenance {
    Loose,
    Listed,
    Reviewed,
    ReviewedToChangeTisty,
}

impl Provenance {
    pub fn allows(self, rule: &Rule) -> bool {
        match self {
            Self::Loose => rule.class <= Class::Medium,
            Self::Listed => rule.class <= Class::Risky,
            Self::Reviewed => !rule.changes_tisty,
            Self::ReviewedToChangeTisty => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealFault {
    Unreadable,
    Broken,
    ForeignRoot,
    Revoked,
}

fn said(manifest: &Manifest, package: &Package) -> Vec<u8> {
    serde_json::to_vec(&(&manifest.id, manifest.version.to_string(), package.print()))
        .unwrap_or_default()
}

pub fn listed(
    key: &ShareKey,
    certificate: &Certificate,
    manifest: &Manifest,
    package: &Package,
) -> Option<Listing> {
    let signed = key.sign(certificate, LISTED, &said(manifest, package))?;
    Some(Listing { signed })
}

pub fn reviewed(
    key: &ShareKey,
    certificate: &Certificate,
    level: Level,
    manifest: &Manifest,
    package: &Package,
) -> Option<Review> {
    let signed = key.sign(certificate, level.about(), &said(manifest, package))?;
    Some(Review { level, signed })
}

// A seal that is there and does not hold refuses the plugin: falling back to a loose `.zip` would hide a tampering.
pub fn vouched(
    manifest: &Manifest,
    package: &Package,
    roots: Roots<'_>,
    revoked: &[Revocation],
) -> Result<Provenance, Refusal> {
    let said = said(manifest, package);
    let mut provenance = Provenance::Loose;
    if let Some(bytes) = package.listing() {
        let listing: Listing = serde_json::from_slice(bytes).map_err(|_| Refusal::Seal {
            file: LISTING,
            fault: SealFault::Unreadable,
        })?;
        holds(&listing.signed, LISTED, &said, roots.directory, revoked).map_err(|fault| {
            Refusal::Seal {
                file: LISTING,
                fault,
            }
        })?;
        provenance = Provenance::Listed;
    }
    if let Some(bytes) = package.review() {
        let review: Review = serde_json::from_slice(bytes).map_err(|_| Refusal::Seal {
            file: REVIEW,
            fault: SealFault::Unreadable,
        })?;
        holds(
            &review.signed,
            review.level.about(),
            &said,
            roots.maker,
            revoked,
        )
        .map_err(|fault| Refusal::Seal {
            file: REVIEW,
            fault,
        })?;
        provenance = match review.level {
            Level::Reviewed => Provenance::Reviewed,
            Level::ReviewedToChangeTisty => Provenance::ReviewedToChangeTisty,
        };
    }
    Ok(provenance)
}

fn holds(
    signed: &Signed,
    about: &str,
    said: &[u8],
    root: &str,
    revoked: &[Revocation],
) -> Result<(), SealFault> {
    let root = Person::read(root);
    match check(signed, about, said, revoked) {
        Verdict::Holds { person, .. } if Some(person) == root => Ok(()),
        Verdict::Revoked { person, .. } if Some(person) == root => Err(SealFault::Revoked),
        Verdict::Holds { .. } | Verdict::Revoked { .. } => Err(SealFault::ForeignRoot),
        Verdict::Refused => Err(SealFault::Broken),
        Verdict::Unreadable => Err(SealFault::Unreadable),
    }
}

#[cfg(test)]
#[path = "trust_test.rs"]
mod tests;
