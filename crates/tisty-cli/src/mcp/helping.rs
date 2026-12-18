use serde_json::Value;

use super::catalogue::{SECTIONED_PAST, size, weight};
use super::jsonrpc::said_alone;
use tisty_core::api::documents::docs;

fn page_of(lang: &str, topic: &str) -> Option<&'static tisty_help::Page> {
    let slug = if topic == "index" { "" } else { topic };
    tisty_help::found(lang, slug).or_else(|| {
        let other = tisty_help::TONGUES.iter().find_map(|(_, pages)| {
            pages
                .iter()
                .find(|one| one.slug().eq_ignore_ascii_case(slug.trim()))
        })?;
        tisty_help::pages(lang)
            .iter()
            .find(|one| one.order == other.order)
    })
}

fn indexed(lang: &str) -> String {
    let mut out = String::from(
        "How Tisty itself works, from the pages its own Help and tisty.app show: tasks, documents, \
         sync, encryption, assistants, shortcuts. Ask `workspace_help` (`kind: \"help\"`) with a \
         `topic` for one page; a page past 6,000 characters answers with its sections, each then \
         read alone as `page/<section>`. A link written help:<topic> names another page to ask for.\n",
    );
    let mut section = "";
    for one in tisty_help::pages(lang).iter().filter(|one| one.order > 0) {
        if one.section != section {
            section = one.section;
            out.push_str(&format!("\n{section}:\n"));
        }
        out.push_str(&format!("- {}: {}\n", one.slug(), one.title()));
    }
    out
}

/// A page as it is served, and the `##` sections it is cut into past `SECTIONED_PAST`.
struct Served {
    slug: String,
    title: &'static str,
    whole: String,
    opening: String,
    sections: Vec<(String, String, String)>,
}

impl Served {
    fn of(page: &'static tisty_help::Page, lang: &str) -> Self {
        let whole = format!("# {}\n{}", page.title(), page.readable(lang));
        let outline: Vec<_> = docs::outlined(&whole)
            .into_iter()
            .filter(|one| one.level == 2)
            .collect();
        let opening = match outline.first() {
            Some(first) => docs::lines_between(&whole, 1, first.line - 1),
            None => whole.clone(),
        };
        let sections = outline
            .into_iter()
            .map(|one| {
                let body = docs::lines_between(&whole, one.line, one.to);
                let slug = tisty_help::slugify(&one.title);
                (slug, one.title, body.trim_end().to_string())
            })
            .collect();
        Served {
            slug: page.slug(),
            title: page.title(),
            opening: opening.trim_end().to_string(),
            whole,
            sections,
        }
    }

    fn cut(&self) -> bool {
        self.sections.len() > 1 && self.whole.chars().count() > SECTIONED_PAST
    }

    fn index(&self) -> String {
        let lines: Vec<String> = self
            .sections
            .iter()
            .map(|(slug, title, body)| {
                format!("- `\"{}/{slug}\"` ({}): {title}", self.slug, size(body))
            })
            .collect();
        format!(
            "{}\n\n## {}, by section\n\n\
             Ask `workspace_help` (`kind: \"help\"`) for the one you need now, by its `topic`:\n{}\n\n\
             `\"{}/whole\"` brings the whole page at once: {}.",
            self.opening,
            self.title,
            lines.join("\n"),
            self.slug,
            weight(&self.whole)
        )
    }

    fn answer(self) -> String {
        match self.cut() {
            true => self.index(),
            false => self.whole,
        }
    }
}

// A section's name in the other language reads the section at the same place in this one.
fn section_at(page: &'static tisty_help::Page, asked: &str) -> Option<usize> {
    tisty_help::TONGUES.iter().find_map(|(lang, pages)| {
        let twin = pages.iter().find(|one| one.order == page.order)?;
        Served::of(twin, lang)
            .sections
            .iter()
            .position(|(slug, _, _)| slug.eq_ignore_ascii_case(asked))
    })
}

fn one_section(lang: &str, page: &'static tisty_help::Page, asked: &str) -> String {
    let served = Served::of(page, lang);
    if asked.eq_ignore_ascii_case("whole") {
        return served.whole;
    }
    let asked = &tisty_help::slugify(asked);
    let found = served
        .sections
        .iter()
        .position(|(slug, _, _)| slug.eq_ignore_ascii_case(asked))
        .or_else(|| section_at(page, asked));
    match found.and_then(|at| served.sections.get(at)) {
        Some((_, _, body)) => body.clone(),
        None => format!(
            "No section of {} is called {:?}.\n\n{}",
            served.slug,
            super::quoting::clip(asked),
            served.index()
        ),
    }
}

fn unknown(lang: &str, topic: &str) -> String {
    format!(
        "No topic is called {:?}.\n\n{}",
        super::quoting::clip(topic),
        indexed(lang)
    )
}

pub(super) fn help(args: &Value) -> Value {
    let lang = args["lang"].as_str().unwrap_or("en");
    let asked = args["topic"].as_str().map(str::trim);
    let said = match asked {
        None => indexed(lang),
        // A link in a page reads help:<page>#<anchor>, and its anchor names the section.
        Some(topic) => match (page_of(lang, topic), topic.split_once(['/', '#'])) {
            (Some(page), _) => Served::of(page, lang).answer(),
            (None, Some((name, section))) => match page_of(lang, name.trim()) {
                Some(page) => one_section(lang, page, section.trim()),
                None => unknown(lang, topic),
            },
            (None, None) => unknown(lang, topic),
        },
    };
    said_alone(said)
}

#[cfg(test)]
#[path = "helping_test.rs"]
mod tests;
