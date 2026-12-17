use crate::Hitch;
use crate::loopback::{consent_url, random_text, said_in};

/// A sign-in whose answer the system hands back to the app at an address it owns, not to a port it listens on.
pub struct Handed {
    pub url: String,
    pub verifier: String,
    pub redirect: String,
    state: String,
    who: &'static str,
}

impl Handed {
    pub fn begin(
        who: &'static str,
        page: &str,
        redirect: &str,
        client: &str,
        scope: &str,
        more: &[(&str, &str)],
    ) -> Result<Self, Hitch> {
        let verifier = random_text(48)?;
        let state = random_text(24)?;
        Ok(Self {
            url: consent_url(page, client, redirect, scope, &verifier, &state, more),
            verifier,
            redirect: redirect.to_string(),
            state,
            who,
        })
    }

    /// `None` for an address that is not this sign-in's answer: another link, or one left from an older sign-in.
    pub fn heard(&self, returned: &str) -> Option<Result<String, Hitch>> {
        // A browser may hand the address back with a slash after it; nothing else past it is ours.
        let rest = returned.strip_prefix(&self.redirect)?;
        let query = rest.strip_prefix('?').or_else(|| rest.strip_prefix("/?"))?;
        let query = query.split('#').next().unwrap_or_default();
        said_in(query, &self.state, self.who)
    }
}

#[cfg(test)]
#[path = "handed_test.rs"]
mod tests;
