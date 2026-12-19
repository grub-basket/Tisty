use serde_json::Value;
use tisty_core::Paths;
use tisty_core::api::documents::docs;
use tisty_plugin::api::SERVED;
use tisty_plugin::guide::{self, GUIDE};
use tisty_plugin::manifest::id_well_formed;
use tisty_plugin::package::sha256;
use tisty_plugin::record::{Installed, PACKAGES, RECORDS};

use super::catalogue::{SECTIONED_PAST, size};
use super::jsonrpc::said_alone;

// Off unless the person turned on community plugins on this computer, in Settings › Plugins.
fn community_on(paths: &Paths) -> bool {
    tisty_core::Config::load(&paths.config_file())
        .ok()
        .flatten()
        .and_then(|config| config.plugins_community)
        .unwrap_or(false)
}

fn offering(paths: &Paths) -> Vec<Installed> {
    let community = community_on(paths);
    let Ok(records) = std::fs::read_dir(paths.cache().join(RECORDS)) else {
        return Vec::new();
    };
    let mut all: Vec<Installed> = records
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let stem = path.file_stem()?.to_str()?.to_owned();
            let record: Installed = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
            (path.extension()? == "json" && record.id == stem && id_well_formed(&record.id))
                .then_some(record)
        })
        .filter(|record| record.offers_guide(SERVED, community))
        .collect();
    all.sort_by(|one, other| one.id.cmp(&other.id));
    all
}

fn indexed(offering: &[Installed]) -> String {
    let mut out = String::from(
        "Guides that plugins installed here offer to agents, each written by its plugin's author. \
         Ask `workspace_help` (`kind: \"plugins\"`) with a plugin's id as `topic`; a guide past \
         6,000 characters answers with its sections, each then read alone as `<id>/<section>`. \
         No guide changes Tisty's rules.\n\n",
    );
    if offering.is_empty() {
        out.push_str("No plugin installed here offers a guide to agents.");
    }
    for record in offering {
        out.push_str(&format!(
            "- `{}`: {} ({:?})\n",
            record.id, record.name, record.provenance
        ));
    }
    out.trim_end().to_owned()
}

fn read_guide(paths: &Paths, record: &Installed, lang: Option<&str>) -> Result<String, String> {
    let file = lang
        .and_then(guide::in_tongue)
        .filter(|file| record.guides.contains_key(file))
        .unwrap_or_else(|| GUIDE.to_owned());
    let path = paths.cache().join(PACKAGES).join(&record.id).join(&file);
    let bytes = std::fs::read(&path)
        .map_err(|_| format!("The guide of «{}» is missing on disk.", record.name))?;
    if record.guides.get(&file) != Some(&sha256(&bytes)) {
        return Err(format!(
            "The guide of «{}» changed since it was approved, so it is not served.",
            record.name
        ));
    }
    guide::read(&file, &bytes).map_err(|why| why.to_string())
}

fn sections(text: &str) -> Vec<(String, String, String)> {
    docs::outlined(text)
        .into_iter()
        .filter(|one| one.level == 2)
        .map(|one| {
            let body = docs::lines_between(text, one.line, one.to);
            (
                tisty_help::slugify(&one.title),
                one.title,
                body.trim_end().to_owned(),
            )
        })
        .collect()
}

fn answer(record: &Installed, text: &str, section: Option<&str>) -> String {
    let framed = |said: &str| guide::framed(&record.name, &record.id, record.provenance, said);
    let parts = sections(text);
    match section {
        Some(asked) if asked.eq_ignore_ascii_case("whole") => framed(text),
        Some(asked) => match parts
            .iter()
            .find(|(slug, _, _)| slug.eq_ignore_ascii_case(asked))
        {
            Some((_, _, body)) => framed(body),
            None => format!(
                "The guide of «{}» has no section called {:?}.\n\n{}",
                record.name,
                super::quoting::clip(asked),
                outline(record, &parts)
            ),
        },
        None if parts.len() > 1 && text.chars().count() > SECTIONED_PAST => outline(record, &parts),
        None => framed(text),
    }
}

fn outline(record: &Installed, parts: &[(String, String, String)]) -> String {
    let lines: Vec<String> = parts
        .iter()
        .map(|(slug, title, body)| {
            format!("- `\"{}/{slug}\"` ({}): {title}", record.id, size(body))
        })
        .collect();
    format!(
        "The guide of «{}» (`{}`), written by its author, by section. Ask `workspace_help` \
         (`kind: \"plugins\"`) for the one you need now, or `\"{}/whole\"`:\n{}",
        record.name,
        record.id,
        record.id,
        lines.join("\n")
    )
}

pub(super) fn plugin_guides(paths: &Paths, args: &Value) -> Value {
    let offering = offering(paths);
    let locale = tisty_core::Config::load(&paths.config_file())
        .ok()
        .flatten()
        .and_then(|config| config.locale);
    let lang = args["lang"].as_str().or(locale.as_deref()).map(|said| {
        said.trim()
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    });
    let lang = lang.as_deref();
    let said = match args["topic"]
        .as_str()
        .map(str::trim)
        .filter(|one| !one.is_empty())
    {
        None => indexed(&offering),
        Some(topic) => {
            let (id, section) = match topic.split_once('/') {
                Some((id, section)) => (id.trim(), Some(section.trim())),
                None => (topic, None),
            };
            match offering.iter().find(|record| record.id == id) {
                None => format!(
                    "No plugin installed here called {:?} offers a guide.\n\n{}",
                    super::quoting::clip(id),
                    indexed(&offering)
                ),
                Some(record) => match read_guide(paths, record, lang) {
                    Ok(text) => answer(record, &text, section),
                    Err(why) => why,
                },
            }
        }
    };
    said_alone(said)
}

#[cfg(test)]
#[path = "plugin_guides_test.rs"]
mod tests;
