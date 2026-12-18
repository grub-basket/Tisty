//! Sharing: what the core guarantees before anything leaves, and the way it leaves; Folio lives behind its gate in `tisty-carrier`.

pub mod secrets_out {
    pub use crate::secrets_out::{Cut, all_cut, links_cut};
}

pub mod share_ways {
    pub use crate::share_ways::{Chosen, Offered, Route, Way, Ways};
}
