use semver::Version;

use crate::Refusal;

// Each major Tisty still serves, with the newest minor it knows: v1 stays one major after v2 arrives.
pub const SERVED: &[(u64, u64)] = &[(1, 0)];

pub fn served(said: &str) -> Result<Version, Refusal> {
    let api = Version::parse(said).map_err(|_| Refusal::ApiUnreadable(said.to_owned()))?;
    if !api.pre.is_empty() || !api.build.is_empty() {
        return Err(Refusal::ApiUnreadable(said.to_owned()));
    }
    serves(&api, SERVED)?;
    Ok(api)
}

pub fn serves(api: &Version, served: &[(u64, u64)]) -> Result<(), Refusal> {
    let Some(&(_, newest_minor)) = served.iter().find(|(major, _)| *major == api.major) else {
        return Err(Refusal::ApiMajor(api.clone()));
    };
    if api.minor > newest_minor {
        return Err(Refusal::ApiAhead(api.clone()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "api_test.rs"]
mod tests;
