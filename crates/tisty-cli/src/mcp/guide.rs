use serde_json::Value;

use super::jsonrpc::said_alone;
use tisty_core::api::documents::docs;

// The reference's sections in reading order, named the same in both languages so one topic reads either.
const TOPICS: [&str; 25] = [
    "glance",
    "properties",
    "title",
    "headings",
    "paragraphs",
    "emphasis",
    "underline",
    "pens",
    "links",
    "lists",
    "callouts",
    "collapsible",
    "tags",
    "icons",
    "emoji",
    "documents",
    "attachments",
    "references",
    "footnotes",
    "code",
    "diagrams",
    "tables",
    "page-breaks",
    "comments",
    "outside",
];

// What Tisty adds to Markdown or reads its own way; the rest reads as Markdown does anywhere.
const ADDED: &[&str] = &[
    "properties",
    "paragraphs",
    "underline",
    "pens",
    "lists",
    "callouts",
    "collapsible",
    "tags",
    "icons",
    "documents",
    "attachments",
    "references",
    "diagrams",
    "tables",
    "page-breaks",
];

fn sections(reference: &str) -> Vec<(String, String)> {
    docs::outlined(reference)
        .into_iter()
        .filter(|one| one.level == 2)
        .map(|one| {
            let body = docs::lines_between(reference, one.line, one.to);
            (one.title, body.trim_end().to_string())
        })
        .collect()
}

pub(super) fn language(args: &Value) -> Value {
    let lang = args["lang"].as_str().unwrap_or("en");
    let drawn = tisty_core::i18n::t(lang, "guide.url");
    let reference = tisty_markdown::reference(lang).trim_end();
    let found = sections(reference);
    let asked = args["topic"].as_str();
    let said = match asked {
        Some("all") => reference.to_string(),
        Some(topic)
            if topic
                .get(..6)
                .is_some_and(|head| head.eq_ignore_ascii_case("icons/")) =>
        {
            icons_asked(&topic[6..])
        }
        Some(topic) => match TOPICS.iter().position(|one| *one == topic) {
            Some(at) if topic == "icons" && at < found.len() => {
                format!("{}\n\n{}", found[at].1, icon_families())
            }
            Some(at) if at < found.len() => found[at].1.clone(),
            _ => format!(
                "No topic is called {:?}.\n\n{}",
                super::quoting::clip(topic),
                indexed(&found)
            ),
        },
        None => indexed(&found),
    };
    said_alone(format!(
        "{said}\n\nThe guide for people, with every example drawn: {drawn}\n"
    ))
}

// A word that holds more names than this lists the first of them and says how many are left.
const ICONS_LISTED_AT_MOST: usize = 60;

fn family_line(family: &str, held: &[&str]) -> String {
    format!("- {family} ({}): {}", held.len(), held.join(", "))
}

fn every_icon() -> String {
    tisty_core::model::icon::families()
        .map(|(family, held)| family_line(family, held))
        .collect::<Vec<_>>()
        .join("\n")
}

fn icon_families() -> String {
    use tisty_core::model::icon;
    let named: Vec<String> = icon::families()
        .map(|(family, held)| format!("{family} ({})", held.len()))
        .collect();
    format!(
        "Tisty draws {} icon names, in English, in {} families: {}. A name outside them is \
         written as the word alone, and the answer names the nearest. Ask `workspace_help` \
         (`kind: \"markdown\"`) with `topic`:\n\
         - `\"icons/<family>\"` for one family's names, such as `\"icons/wild\"`;\n\
         - `\"icons/<word>\"` for the names that hold a word, such as `\"icons/dog\"`;\n\
         - `\"icons/all\"` for every name, a line per family: {}.",
        super::catalogue::counted(icon::ICONS.len()),
        named.len(),
        named.join(", "),
        super::catalogue::weight(&every_icon())
    )
}

fn icons_asked(asked: &str) -> String {
    use tisty_core::model::icon;
    let word = asked.trim().to_lowercase();
    if word == "all" {
        return format!("Every icon name, by family:\n{}", every_icon());
    }
    if let Some(held) = icon::family(&word) {
        return format!("The {word} family:\n{}", family_line(&word, held));
    }
    let holding: Vec<&str> = match word.is_empty() {
        true => Vec::new(),
        false => icon::ICONS
            .iter()
            .copied()
            .filter(|name| name.contains(word.as_str()))
            .collect(),
    };
    if !holding.is_empty() {
        let left = holding.len().saturating_sub(ICONS_LISTED_AT_MOST);
        let more = match left {
            0 => String::new(),
            left => format!(", and {left} more: a longer word narrows them"),
        };
        return format!(
            "Icon names that hold {:?} ({}): {}{more}.",
            super::quoting::clip(&word),
            holding.len(),
            holding[..holding.len() - left].join(", ")
        );
    }
    let near = icon::near(&word, icon::NEAR_AT_MOST);
    let near = match near.is_empty() {
        true => String::new(),
        false => format!(" Near it: {}.", near.join(", ")),
    };
    format!(
        "No icon name holds {:?}.{near} The names are English words for what they draw.\n\n{}",
        super::quoting::clip(&word),
        icon_families()
    )
}

fn indexed(found: &[(String, String)]) -> String {
    let row = |at: usize| -> Option<String> {
        let title = &found.get(at)?.0;
        Some(format!("- {}: {title}", TOPICS[at]))
    };
    let pick = |added: bool| -> String {
        (1..TOPICS.len())
            .filter(|at| ADDED.contains(&TOPICS[*at]) == added)
            .filter_map(row)
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "Plain Markdown — CommonMark with GitHub's additions — is taken as it is and turned into the \
         Tisty language on the way in, so none of this is needed to write. Ask `workspace_help` \
         (`kind: \"markdown\"`) with a `topic` for one of these when you want it, or «all» for the \
         whole guide.\n\n\
         What Tisty adds, or reads its own way:\n{}\n\nMarkdown as anywhere:\n{}",
        pick(true),
        pick(false)
    )
}

#[cfg(test)]
#[path = "guide_test.rs"]
mod tests;
