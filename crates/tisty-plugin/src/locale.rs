use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::guide::TONGUES;
use crate::manifest::{Manifest, hidden_or_reordering};
use crate::package::Package;

// What Tisty itself shows of a plugin, in each language it speaks. The plugin's own words stay in its code.
pub const FOLDER: &str = "locales";
// The window falls back to this language, then to the manifest's own name and titles.
pub const FALLBACK: &str = "en";
const LONGEST_LOCALE: usize = 16 * 1024;
const LONGEST_NAME: usize = 60;
const LONGEST_DESCRIPTION: usize = 300;
const LONGEST_TITLE: usize = 60;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub commands: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub views: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bars: BTreeMap<String, String>,
    // A block has no id of its own: it is named by the language its fences are written in.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub blocks: BTreeMap<String, String>,
}

pub type Locales = BTreeMap<String, Said>;

pub fn file_of(tongue: &str) -> String {
    format!("{FOLDER}/{tongue}.json")
}

// Only a language Tisty speaks is read; any other file under locales/ stays the plugin's own.
pub fn is_locale(path: &str) -> bool {
    TONGUES.iter().any(|one| file_of(one) == path)
}

fn fits(said: &str, longest: usize) -> bool {
    !said.trim().is_empty()
        && said.trim() == said
        && said.chars().count() <= longest
        && !said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
}

fn titled<'a>(
    file: &str,
    said: &BTreeMap<String, String>,
    declared: impl Iterator<Item = &'a str> + Clone,
) -> Result<(), Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    for (id, title) in said {
        if !declared.clone().any(|one| one == id) {
            return Err(bad("it titles something the manifest does not add"));
        }
        if !fits(title, LONGEST_TITLE) {
            return Err(bad(
                "a title is empty, too long or carries control characters",
            ));
        }
    }
    Ok(())
}

fn one(file: &str, bytes: &[u8], manifest: &Manifest) -> Result<Said, Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    if bytes.len() > LONGEST_LOCALE {
        return Err(bad("too long"));
    }
    let said: Said = serde_json::from_slice(bytes).map_err(|_| bad("not the JSON Tisty reads"))?;
    if said
        .name
        .as_deref()
        .is_some_and(|one| !fits(one, LONGEST_NAME))
    {
        return Err(bad(
            "the name is empty, too long or carries control characters",
        ));
    }
    if said
        .description
        .as_deref()
        .is_some_and(|one| !fits(one, LONGEST_DESCRIPTION))
    {
        return Err(bad(
            "the description is empty, too long or carries control characters",
        ));
    }
    let adds = &manifest.contributes;
    titled(
        file,
        &said.commands,
        adds.commands.iter().map(|one| one.id.as_str()),
    )?;
    titled(
        file,
        &said.views,
        adds.views.iter().map(|one| one.id.as_str()),
    )?;
    titled(
        file,
        &said.bars,
        adds.bars.iter().map(|one| one.id.as_str()),
    )?;
    titled(
        file,
        &said.blocks,
        adds.blocks.iter().map(|one| one.language.as_str()),
    )?;
    Ok(said)
}

// Read with the package, so its words are signed with it: a review covers every file the print does.
pub fn read(manifest: &Manifest, package: &Package) -> Result<Locales, Refusal> {
    TONGUES
        .iter()
        .filter_map(|tongue| {
            let file = file_of(tongue);
            package
                .files()
                .contains_key(&file)
                .then_some((tongue, file))
        })
        .map(|(tongue, file)| {
            let bytes = package.locales().get(&file).ok_or(Refusal::BadLocale {
                file: file.clone(),
                why: "not read with the package",
            })?;
            Ok(((*tongue).to_owned(), one(&file, bytes, manifest)?))
        })
        .collect()
}

#[cfg(test)]
#[path = "locale_test.rs"]
mod tests;
