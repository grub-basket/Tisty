//! Sharing: what the core guarantees before anything leaves; Folio lives behind its gate in `tisty-carrier`.

pub mod secrets_out {
    pub use crate::secrets_out::{Cut, all_cut, links_cut};
}
