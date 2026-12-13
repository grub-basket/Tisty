use super::*;
use serde_json::json;

fn said(args: Value) -> String {
    help(&args)["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn left_alone_it_names_every_page_by_its_section() {
    let index = said(json!({}));
    assert!(index.contains("- sync-and-backup: "), "{index}");
    assert!(index.contains("- keyboard-shortcuts: "), "{index}");
}

#[test]
fn a_topic_brings_its_page_in_the_language_asked_for_whichever_name_it_came_by() {
    let english = said(json!({ "topic": "sync-and-backup" }));
    assert!(english.starts_with("# Sync and backup"), "{english}");
    let spanish = said(json!({ "topic": "sync-and-backup", "lang": "es" }));
    assert!(
        spanish.starts_with("# Sincronizar y respaldar"),
        "{spanish}"
    );
    let named = said(json!({ "topic": "sincronizar-y-respaldar" }));
    assert!(named.starts_with("# Sync and backup"), "{named}");
}

#[test]
fn an_unknown_topic_says_so_and_hands_the_index_back() {
    let read = said(json!({ "topic": "nowhere" }));
    assert!(read.starts_with("No topic is called \"nowhere\""), "{read}");
    assert!(read.contains("- installation: "), "{read}");
}

fn served_of(lang: &str, slug: &str) -> Served {
    Served::of(tisty_help::found(lang, slug).unwrap(), lang)
}

#[test]
fn a_long_page_answers_with_its_sections_not_its_body() {
    let index = said(json!({ "topic": "agents-and-mcp" }));
    let served = served_of("en", "agents-and-mcp");
    assert!(served.sections.len() > 1);
    assert!(index.starts_with("# "), "{index}");
    assert!(index.contains("## "), "{index}");
    assert!(index.contains(", by section"), "{index}");
    for (slug, title, body) in &served.sections {
        let line = format!(
            "- `\"agents-and-mcp/{slug}\"` ({} characters): {title}",
            super::super::catalogue::size(body).trim_end_matches(" characters")
        );
        assert!(index.contains(&line), "{line}\n{index}");
    }
    assert!(
        index.contains("`\"agents-and-mcp/whole\"` brings the whole page at once: "),
        "{index}"
    );
    let whole = said(json!({ "topic": "agents-and-mcp/whole" }));
    assert!(index.chars().count() * 2 < whole.chars().count(), "{index}");
}

#[test]
fn a_section_comes_alone_in_either_language_by_either_name() {
    let one = said(json!({ "topic": "agents-and-mcp/signed-by-name" }));
    assert!(one.starts_with("## "), "{one}");
    let title = one.lines().next().unwrap().to_string();
    let whole = said(json!({ "topic": "agents-and-mcp/whole" }));
    assert!(one.len() < whole.len());
    assert_eq!(whole.matches(&title).count(), 1);

    let english = served_of("en", "agents-and-mcp");
    let at = english
        .sections
        .iter()
        .position(|(slug, _, _)| slug == "signed-by-name")
        .unwrap();
    let spanish = served_of("es", "agentes-y-mcp");
    let (es_slug, es_title, _) = &spanish.sections[at];

    let es = said(json!({ "topic": "agents-and-mcp/signed-by-name", "lang": "es" }));
    assert!(es.starts_with(&format!("## {es_title}")), "{es}");
    assert_ne!(es, one);

    let crossed = said(json!({ "topic": format!("agents-and-mcp/{es_slug}") }));
    assert_eq!(crossed, one);
    let back = said(json!({ "topic": "agentes-y-mcp/signed-by-name", "lang": "es" }));
    assert_eq!(back, es);
}

#[test]
fn whole_brings_the_full_page() {
    let page = tisty_help::found("en", "agents-and-mcp").unwrap();
    let expected = format!("# {}\n{}", page.title(), page.readable("en"));
    let whole = said(json!({ "topic": "agents-and-mcp/whole" }));
    assert_eq!(whole, expected);
    assert!(whole.chars().count() > SECTIONED_PAST);
}

#[test]
fn an_unknown_section_names_itself_and_hands_the_index_back() {
    let read = said(json!({ "topic": "agents-and-mcp/nowhere" }));
    assert!(
        read.starts_with("No section of agents-and-mcp is called \"nowhere\"."),
        "{read}"
    );
    assert!(read.contains("agents-and-mcp/whole"), "{read}");
    assert!(read.contains("agents-and-mcp/signed-by-name"), "{read}");
    let page = said(json!({ "topic": "nowhere/whole" }));
    assert!(page.starts_with("No topic is called"), "{page}");
}

#[test]
fn a_short_page_comes_whole() {
    let short = tisty_help::pages("en")
        .iter()
        .filter(|one| one.order > 0)
        .find(|one| !Served::of(one, "en").cut())
        .expect("a short page");
    let expected = format!("# {}\n{}", short.title(), short.readable("en"));
    assert_eq!(said(json!({ "topic": short.slug() })), expected);
}

#[test]
fn every_section_has_a_name_of_its_own_and_none_is_whole() {
    for (lang, pages) in tisty_help::TONGUES {
        for page in pages.iter().filter(|one| one.order > 0) {
            let served = Served::of(page, lang);
            let mut seen = std::collections::HashSet::new();
            for (slug, title, _) in &served.sections {
                let at = format!("{lang}/{}: {title}", page.slug());
                assert!(!slug.is_empty(), "empty slug in {at}");
                assert_ne!(slug, "whole", "{at}");
                assert!(seen.insert(slug.clone()), "repeated slug {slug} in {at}");
            }
        }
    }
}

#[test]
fn the_twin_pages_have_the_same_number_of_sections() {
    let (base_lang, base) = tisty_help::TONGUES[0];
    let mut differ = Vec::new();
    for page in base.iter().filter(|one| one.order > 0) {
        let count = Served::of(page, base_lang).sections.len();
        for (lang, pages) in tisty_help::TONGUES.iter().skip(1) {
            if let Some(twin) = pages.iter().find(|one| one.order == page.order) {
                let other = Served::of(twin, lang).sections.len();
                if other != count {
                    differ.push(format!(
                        "{} ({base_lang} {count}) vs {} ({lang} {other})",
                        page.slug(),
                        twin.slug()
                    ));
                }
            }
        }
    }
    assert!(
        differ.is_empty(),
        "pages with different section counts: {differ:?}"
    );
}

#[test]
fn a_link_anchor_or_a_title_as_written_reaches_its_section() {
    let one = said(json!({ "topic": "agents-and-mcp/signed-by-name" }));
    assert_eq!(
        said(json!({ "topic": "agents-and-mcp#signed-by-name" })),
        one
    );
    assert_eq!(
        said(json!({ "topic": "agents-and-mcp/Signed by name" })),
        one
    );
    let (page, accented) = tisty_help::pages("es")
        .iter()
        .filter(|one| one.order > 0)
        .find_map(|page| {
            let title = Served::of(page, "es")
                .sections
                .into_iter()
                .map(|(_, title, _)| title)
                .find(|title| title.chars().any(|one| "áéíóúñ".contains(one)))?;
            Some((page.slug(), title.to_lowercase().replace(' ', "-")))
        })
        .expect("a section titled with an accent");
    let read = said(json!({ "topic": format!("{page}#{accented}"), "lang": "es" }));
    assert!(read.starts_with("## "), "{page}#{accented}: {read}");
}
