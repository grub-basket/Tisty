pub use tisty_session::summing::*;

#[cfg(test)]
pub fn asked_about() -> Vec<(&'static str, tisty_core::api::tasks::view::Filter)> {
    tisty_session::summing::asked_about(crate::today())
}

#[cfg(test)]
pub fn tally(state: &tisty_core::State) -> std::collections::BTreeMap<String, usize> {
    tisty_session::summing::tally(state, crate::today())
}

#[cfg(test)]
#[path = "summing_test.rs"]
mod tests;
