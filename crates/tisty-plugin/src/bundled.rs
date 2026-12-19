use semver::Version;
use tisty_share_proto::identity::Revocation;

use crate::install::{self, Path};
use crate::package::Package;
use crate::record::Installed;
use crate::trust::{Roots, SealFault};
use crate::update::{self, Update};
use crate::{Refusal, admit};

// The root a dev build or a test accepts beside the maker's, so the official copy installs before Mario signs it.
// Its seed is public: a release build has no such constant to accept it with.
#[cfg(any(test, debug_assertions))]
pub const TEST_ROOT: &str = "n0lDnp2wlbxBEe0l01eV2DG8VaBH9LHX9q7jd3u0EiA";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    Installed(Installed),
    Updated(Installed),
    Current,
    Paused(update::Paused),
    Declined,
    Refused(Refusal),
}

#[cfg(any(test, debug_assertions))]
pub fn makers(maker: &str) -> Vec<&str> {
    vec![maker, TEST_ROOT]
}

#[cfg(not(any(test, debug_assertions)))]
pub fn makers(maker: &str) -> Vec<&str> {
    vec![maker]
}

// The installer's copy of an official plugin: installed once, brought up to date, never back after the person removed it.
pub fn settle(
    package: &Package,
    current: Option<&Installed>,
    removed: bool,
    roots: Roots<'_>,
    revoked: &[Revocation],
) -> Settled {
    if removed {
        return Settled::Declined;
    }
    let admission = match admit(package, roots, revoked) {
        Ok(admission) => admission,
        Err(why) => return Settled::Refused(why),
    };
    if !admission.is_official() {
        return Settled::Refused(Refusal::ReservedId(admission.manifest().id.clone()));
    }
    match current {
        Some(was) if was.print == admission.print() => Settled::Current,
        Some(was) => match update::update(was, &admission) {
            Ok(Update::Ready(record)) => Settled::Updated(record),
            Ok(Update::Paused(paused)) => Settled::Paused(paused),
            // Other bytes under the same version is a bundle that forgot its bump: said, not kept quiet.
            Err(Refusal::NotNewer(version))
                if Version::parse(&was.version)
                    .is_ok_and(|one| one == admission.manifest().version) =>
            {
                Settled::Refused(Refusal::NotNewer(version))
            }
            Err(Refusal::NotNewer(_)) => Settled::Current,
            Err(why) => Settled::Refused(why),
        },
        None => match install::choose(&admission, Path::RequiredOnly, false, &[]) {
            Ok(Some(record)) => Settled::Installed(record),
            Ok(None) => Settled::Declined,
            Err(why) => Settled::Refused(why),
        },
    }
}

// Each root in turn, until one is the one that signed its review.
pub fn settle_by(
    package: &Package,
    current: Option<&Installed>,
    removed: bool,
    makers: &[&str],
    revoked: &[Revocation],
) -> Settled {
    let mut last = Settled::Refused(Refusal::Seal {
        file: crate::package::REVIEW,
        fault: SealFault::ForeignRoot,
    });
    for maker in makers {
        let roots = Roots {
            maker,
            directory: maker,
        };
        last = settle(package, current, removed, roots, revoked);
        let foreign = matches!(
            last,
            Settled::Refused(Refusal::Seal {
                fault: SealFault::ForeignRoot,
                ..
            })
        );
        if !foreign {
            return last;
        }
    }
    last
}

#[cfg(test)]
#[path = "bundled_test.rs"]
mod tests;
