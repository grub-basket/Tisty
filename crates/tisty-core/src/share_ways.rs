use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const FILE: &str = "share-ways.json";
const FOLIO: &str = "folio";
const PLUGIN: &str = "plugin:";
const LONGEST_ID: usize = 40;

// A plugin's id is spelled apart from Folio's, so a plugin called «folio» never passes for it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Way {
    Folio,
    Plugin(String),
}

impl Way {
    pub fn named(said: &str) -> Option<Self> {
        if said == FOLIO {
            return Some(Self::Folio);
        }
        said.strip_prefix(PLUGIN)
            .filter(|id| id_well_formed(id))
            .map(|id| Self::Plugin(id.to_owned()))
    }

    pub fn name(&self) -> String {
        match self {
            Self::Folio => FOLIO.to_owned(),
            Self::Plugin(id) => format!("{PLUGIN}{id}"),
        }
    }
}

impl Serialize for Way {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&self.name())
    }
}

impl<'de> Deserialize<'de> for Way {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = String::deserialize(from)?;
        Self::named(&said)
            .ok_or_else(|| serde::de::Error::custom(format!("no way called {said:?}")))
    }
}

fn id_well_formed(id: &str) -> bool {
    (3..=LONGEST_ID).contains(&id.len())
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered {
    pub id: String,
    pub hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route<'a> {
    Folio,
    Plugin(&'a Offered),
    // The person chose this plugin, not Folio: while it cannot share, nothing leaves.
    Denied(Way),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ways {
    offered: Vec<Offered>,
}

impl Ways {
    pub fn folio_only() -> Self {
        Self::default()
    }

    pub fn with(offered: impl IntoIterator<Item = Offered>) -> Self {
        let mut kept: Vec<Offered> = Vec::new();
        for one in offered {
            let fits = id_well_formed(&one.id) && !one.hosts.is_empty();
            if fits && !kept.iter().any(|other| other.id == one.id) {
                kept.push(one);
            }
        }
        Self { offered: kept }
    }

    pub fn listed(&self) -> Vec<Way> {
        std::iter::once(Way::Folio)
            .chain(self.offered.iter().map(|one| Way::Plugin(one.id.clone())))
            .collect()
    }

    pub fn route(&self, way: &Way) -> Route<'_> {
        match way {
            Way::Folio => Route::Folio,
            Way::Plugin(id) => self
                .offered
                .iter()
                .find(|one| one.id == *id)
                .map_or_else(|| Route::Denied(way.clone()), Route::Plugin),
        }
    }

    pub fn route_for(&self, chosen: &Chosen, file: &str, folio_holds: bool) -> Route<'_> {
        if folio_holds {
            return Route::Folio;
        }
        self.route(&chosen.way_for(file))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chosen {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    usual: Option<Way>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    docs: BTreeMap<String, Way>,
}

impl Chosen {
    pub fn read(home: &Path) -> Self {
        std::fs::read(home.join(FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn write(&self, home: &Path) -> crate::Result<()> {
        std::fs::create_dir_all(home)?;
        let bytes = serde_json::to_vec_pretty(self)?;
        crate::store::write_atomic(&home.join(FILE), &bytes)
    }

    pub fn usual(&self) -> Way {
        self.usual.clone().unwrap_or(Way::Folio)
    }

    pub fn way_for(&self, file: &str) -> Way {
        self.docs.get(file).cloned().unwrap_or_else(|| self.usual())
    }

    pub fn choose(&mut self, way: Way) {
        self.usual = (way != Way::Folio).then_some(way);
    }

    pub fn sent(&mut self, file: &str, way: Way) {
        match way {
            Way::Folio => self.docs.remove(file),
            plugin => self.docs.insert(file.to_owned(), plugin),
        };
    }

    pub fn stopped(&mut self, file: &str) {
        self.docs.remove(file);
    }
}

#[cfg(test)]
#[path = "share_ways_test.rs"]
mod tests;
