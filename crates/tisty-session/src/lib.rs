//! What the window and the phone do alike with the store, without a window of their own.
//! Whoever holds it hands in the paths, the secrets and the time; nothing here looks for them.

pub mod finding;
pub mod ledger;
pub mod photo;
pub mod reading;
pub mod refusal;
pub mod summing;
pub mod tasks;
pub mod trouble;
pub mod view;

pub use ledger::{Desk, Ledger};
pub use photo::Whole;
pub use refusal::{Answer, Refusal};
pub use view::View;
