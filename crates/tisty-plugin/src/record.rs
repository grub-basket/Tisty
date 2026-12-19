use std::collections::BTreeMap;

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::manifest::{Permission, Reach};
use crate::permission::rule_of;
use crate::trust::Provenance;
use crate::{RESERVED_IDS, Refusal, api};

// Under the cache: each package in `addons/<id>/`, and what the person approved apart, in `addon-records/<id>.json`,
// so a package never brings its own approval.
pub const PACKAGES: &str = "addons";
pub const RECORDS: &str = "addon-records";
// One empty file per official the person removed, so the installer never brings it back.
pub const REMOVED: &str = "addon-removed";

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub id: String,
    pub required: bool,
    pub reach: Reach,
    /// The list or folder the person chose for a permission that can be narrowed, by its id, so renaming it keeps the grant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
}

impl Grant {
    pub fn of(permission: &Permission) -> Self {
        Self {
            id: permission.rule.id.to_owned(),
            required: permission.required,
            reach: permission.reach.clone(),
            within: None,
        }
    }

    pub fn same_reach(&self, other: &Self) -> bool {
        self.id == other.id && self.reach == other.reach
    }
}

// Kept as text, so a plugin whose api or permissions Tisty stopped knowing still has a name to warn with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Installed {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api: String,
    pub print: String,
    pub provenance: Provenance,
    pub declared: Vec<Grant>,
    pub granted: Vec<Grant>,
    #[serde(default)]
    pub guides: BTreeMap<String, String>,
    /// The files outside Tisty the person approved on this computer, each among those the manifest names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Ready,
    Disabled(Refusal),
}

impl Installed {
    pub fn is_official(&self) -> bool {
        RESERVED_IDS.contains(&self.id.as_str()) && self.provenance >= Provenance::Reviewed
    }

    pub fn standing(&self, served: &[(u64, u64)]) -> Standing {
        let Ok(api) = Version::parse(&self.api) else {
            return Standing::Disabled(Refusal::ApiUnreadable(self.api.clone()));
        };
        match api::serves(&api, served) {
            Ok(()) => Standing::Ready,
            Err(why) => Standing::Disabled(why),
        }
    }

    pub fn offers_guide(&self, served: &[(u64, u64)], community_on: bool) -> bool {
        self.standing(served) == Standing::Ready
            && (self.is_official() || community_on)
            && self
                .granted
                .iter()
                .any(|one| one.id == crate::guide::PERMISSION)
            && self.guides.contains_key(crate::guide::GUIDE)
    }

    pub fn has_granted(&self, grant: &Grant) -> bool {
        self.granted.iter().any(|one| one.same_reach(grant))
    }

    pub fn has_declared(&self, grant: &Grant) -> bool {
        self.declared.iter().any(|one| one.same_reach(grant))
    }

    pub fn off(&self) -> Vec<&Grant> {
        self.declared
            .iter()
            .filter(|one| !one.required && !self.has_granted(one) && self.within_ceiling(one))
            .collect()
    }

    pub fn within_ceiling(&self, grant: &Grant) -> bool {
        rule_of(&grant.id).is_some_and(|rule| self.provenance.allows(rule))
    }

    // Approved one by one when first needed, never at install, and only among what the manifest names.
    pub fn approve_linked(&mut self, named: &[String], asked: &[String]) -> Result<(), Refusal> {
        if let Some(one) = asked.iter().find(|one| !named.contains(one)) {
            return Err(Refusal::NotOffered(one.clone()));
        }
        for one in asked {
            if !self.linked.contains(one) {
                self.linked.push(one.clone());
            }
        }
        self.linked.sort();
        Ok(())
    }
}

#[cfg(test)]
#[path = "record_test.rs"]
mod tests;
