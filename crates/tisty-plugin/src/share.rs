use crate::manifest::Reach;
use crate::record::{Grant, Installed, Standing};

pub const PROVIDER: &str = "share.provider";
pub const NETWORK: &str = "network";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    pub id: String,
    pub hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Withheld {
    Disabled,
    NoProvider,
    NoNetwork,
}

pub fn provider(installed: &Installed, served: &[(u64, u64)]) -> Result<Provider, Withheld> {
    if installed.standing(served) != Standing::Ready {
        return Err(Withheld::Disabled);
    }
    if held(installed, PROVIDER).next().is_none() {
        return Err(Withheld::NoProvider);
    }
    let mut hosts: Vec<String> = held(installed, NETWORK)
        .flat_map(hosts_of)
        .cloned()
        .collect();
    hosts.sort();
    hosts.dedup();
    if hosts.is_empty() {
        return Err(Withheld::NoNetwork);
    }
    Ok(Provider {
        id: installed.id.clone(),
        hosts,
    })
}

fn held<'a>(installed: &'a Installed, id: &'static str) -> impl Iterator<Item = &'a Grant> {
    installed
        .granted
        .iter()
        .filter(move |one| one.id == id && installed.within_ceiling(one))
}

fn hosts_of(grant: &Grant) -> &[String] {
    match &grant.reach {
        Reach::Hosts(hosts) => hosts,
        _ => &[],
    }
}

#[cfg(test)]
#[path = "share_test.rs"]
mod tests;
