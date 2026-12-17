use std::sync::Mutex;

#[cfg(test)]
pub use tisty_session::finding::Sought;
pub use tisty_session::finding::{Where, plain, weight_of, where_it_lies};

use crate::{Answer, Session, elsewhere, held, vouching};

/// Taken and let go of at once: what follows can wait on a cloud, and holding the session while it
/// does would freeze the window.
pub fn where_to(session: &tauri::State<'_, Mutex<Session>>, reference: &str) -> Where {
    let session = held(session);
    let cloud = session
        .carrier()
        .filter(|carrier| carrier.frees_space())
        .map(|carrier| (carrier, session.here()));
    Where::looking(
        &session.paths,
        &session.state,
        session.shared_now(),
        cloud,
        reference,
    )
}

/// Runs the work away from the window; what a cloud brought that no history answers for stays unvouched.
pub async fn fetched<T: Send + 'static>(
    session: &tauri::State<'_, Mutex<Session>>,
    reference: String,
    work: impl FnOnce(String, Where) -> Answer<T> + Send + 'static,
) -> Answer<T> {
    let at = where_to(session, &reference);
    elsewhere(move || work(reference, at)).await?
}

pub fn handed_over(reference: &str, at: &Where) -> Answer<std::path::PathBuf> {
    tisty_session::finding::handed_over_with(reference, at, &vouching::vouches)
}

#[cfg(test)]
pub fn found_in(
    reference: &str,
    data: &std::path::Path,
    shared: Option<&std::path::Path>,
    avowed: Option<&str>,
) -> Sought {
    tisty_session::finding::found_in_with(reference, data, shared, avowed, &vouching::vouches)
}

#[cfg(test)]
#[path = "finding_test.rs"]
mod tests;
