//! What the window and the phone do alike with the store, without a window of their own.
//! Whoever holds it hands in the paths, the secrets and the time; nothing here looks for them.

// Every write goes through `tisty_core::Pen`; tests keep the store's own calls.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub mod booking;
pub mod finding;
pub mod knock;
pub mod ledger;
pub mod phone;
pub mod photo;
pub mod reach;
pub mod reading;
pub mod refusal;
pub mod round;
pub mod row;
pub mod seat;
pub mod summing;
pub mod tasks;
pub mod trouble;
pub mod view;

#[cfg(test)]
mod testing_cloud;

pub use ledger::{Desk, Ledger};
pub use photo::Whole;
pub use refusal::{Answer, Refusal};
pub use view::View;
