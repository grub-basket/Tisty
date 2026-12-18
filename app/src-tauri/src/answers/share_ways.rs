use std::path::Path;

use tisty_core::api::sharing::share_ways::{Chosen, Route, Ways};

use crate::{Answer, Refusal};

pub(super) const ELSEWHERE: &str = "shareWayElsewhere";
pub(super) const UNAVAILABLE: &str = "shareWayUnavailable";

// No plugin loads in the window yet, so Folio is the only way offered.
pub(super) fn ways_here() -> Ways {
    Ways::folio_only()
}

pub(super) fn through_folio(ways: &Ways, home: &Path, file: &str, folio_holds: bool) -> Answer<()> {
    match ways.route_for(&Chosen::read(home), file, folio_holds) {
        Route::Folio => Ok(()),
        Route::Plugin(_) => Err(Refusal::of(ELSEWHERE)),
        Route::Denied(_) => Err(Refusal::of(UNAVAILABLE)),
    }
}

#[cfg(test)]
#[path = "share_ways_test.rs"]
mod tests;
