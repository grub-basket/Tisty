use serde_json::Value;

use super::Refused;
use tisty_core::api::documents::docs;

const LISTED_AT_MOST: usize = 40;

pub(super) struct Section {
    pub(super) at: usize,
    pub(super) title: String,
    pub(super) by_title: bool,
}

/// Every tool that takes `section` reads it here: the `at` a card gives, or a heading's title.
pub(super) fn asked(body: &str, args: &Value) -> Result<Option<Section>, Refused> {
    let Some(sent) = args.get("section") else {
        return Ok(None);
    };
    let all = docs::headings(body);
    let numbered = |at: usize| match all.get(at) {
        Some((_, _, title)) => Ok(Some(Section {
            at,
            title: title.clone(),
            by_title: false,
        })),
        None => Err(Refused::Tool(format!(
            "this document has no section {at}. Its card from `workspace_read` (`view: \"card\"`) \
             numbers them from 0, and a heading's title names it too."
        ))),
    };
    if let Some(at) = sent.as_u64() {
        return numbered(at as usize);
    }
    let Some(said) = sent.as_str() else {
        return Err(Refused::Tool(
            "`section` takes a heading's `at` from the document's card, or its title.".into(),
        ));
    };
    match docs::sections_titled(body, said).as_slice() {
        [at] => Ok(Some(Section {
            at: *at,
            title: all[*at].2.clone(),
            by_title: true,
        })),
        [] => match said.trim().parse::<usize>() {
            Ok(at) => numbered(at),
            Err(_) => Err(Refused::Tool(match all.is_empty() {
                true => format!(
                    "no heading reads {said:?}: this document has no headings at all. Name the \
                     passage with `old`, or with `from` and `to`."
                ),
                false => format!(
                    "no heading reads {said:?}. These do, with their `at`:\n\n{}",
                    listed(&all)
                ),
            })),
        },
        many => Err(Refused::Tool(format!(
            "{} headings read {said:?}, and Tisty will not choose for you: {}. Send the `at` of \
             the one you mean.",
            many.len(),
            many.iter()
                .map(|at| format!("`at` {at} on line {}", all[*at].0))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

fn listed(all: &[(usize, usize, String)]) -> String {
    let mut out: Vec<String> = all
        .iter()
        .take(LISTED_AT_MOST)
        .enumerate()
        .map(|(at, (line, level, title))| {
            format!("{}{at}  {title}  ·  line {line}", "  ".repeat(level - 1))
        })
        .collect();
    if all.len() > LISTED_AT_MOST {
        out.push(format!(
            "…and {} more on its card (`workspace_read`, `view: \"card\"`).",
            all.len() - LISTED_AT_MOST
        ));
    }
    out.join("\n")
}

/// The headings under a section's own, lines `from` to `to`, that `new` does not bring back.
pub(super) fn taken_out(body: &str, from: usize, to: usize, new: &str) -> Vec<String> {
    let mut brought = titles(new.lines());
    let held = titles(body.lines().skip(from).take(to.saturating_sub(from)));
    held.into_iter()
        .filter(|title| {
            let kept = brought.iter().position(|one| same(one, title));
            kept.map(|at| brought.remove(at)).is_none()
        })
        .collect()
}

fn titles<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut fence = docs::fencing();
    lines
        .filter(|line| !fence(line))
        .filter_map(|line| {
            let bare = line.trim_start();
            let marks = bare.chars().take_while(|one| *one == '#').count();
            let titled = (1..=6).contains(&marks) && bare[marks..].starts_with([' ', '\t']);
            titled.then(|| bare[marks..].trim().to_string())
        })
        .collect()
}

fn same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

pub(super) fn takes_them_out(named: &str, section: &Section, gone: &[String]) -> Refused {
    let them = match gone.len() {
        1 => "it",
        _ => "them",
    };
    Refused::Tool(format!(
        "section {} \"{}\" of {named} holds {}, and this `content` does not bring {them}, so \
         nothing was changed: a section's patch replaces everything under it, sub-headings too. \
         Patch the sub-section you mean by its own `section`, send {them} in `content`, or set \
         `even_if_shorter: true` to take {them} out.",
        section.at,
        section.title,
        quoted(gone),
    ))
}

fn quoted(all: &[String]) -> String {
    let said: Vec<String> = all.iter().map(|one| format!("\"{one}\"")).collect();
    match said.as_slice() {
        [one] => one.clone(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
        [] => String::new(),
    }
}

pub(super) fn moved_under_you(named: &str, section: &Section) -> Refused {
    Refused::Tool(format!(
        "your last write in {named} added, moved or took out headings, so section {} may not be \
         the one you read: it is now \"{}\". Nothing was changed. Name the section by its title \
         (`section: \"{}\"`), or read the card (`workspace_read`, `view: \"card\"`) and send the \
         number it gives now.",
        section.at, section.title, section.title
    ))
}
