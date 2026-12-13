use super::*;
use tisty_core::standing::DUE_SOON_DAYS;

#[test]
fn the_rules_say_the_same_threshold_the_core_uses() {
    let days = DUE_SOON_DAYS;

    assert!(
        TAUGHT.contains(&format!("more than {days} days before")),
        "underway"
    );
    assert!(
        TAUGHT.contains(&format!("({days} days or less")),
        "due soon"
    );
}

#[test]
fn each_tool_says_the_hints_its_effect_gives() {
    let all = tools();
    let all = all.as_array().expect("the tools come back as a list");
    assert_eq!(
        all.len(),
        EFFECTS.len(),
        "EFFECTS and the tools differ in count"
    );
    for (name, effect) in EFFECTS {
        let one = all
            .iter()
            .find(|one| one["name"] == name)
            .unwrap_or_else(|| panic!("{name} is in EFFECTS but not listed"));
        assert_eq!(
            one["annotations"],
            effect.annotations(),
            "{name}'s hints in tool_list.rs differ from its effect in EFFECTS"
        );
    }
}

#[test]
fn a_tool_that_only_looks_never_says_it_writes() {
    let all = tools();
    let all = all.as_array().expect("the tools come back as a list");
    let mut looked = 0;
    for (name, effect) in EFFECTS {
        if !matches!(effect, Effect::Looks) {
            continue;
        }
        looked += 1;
        let one = all
            .iter()
            .find(|one| one["name"] == name)
            .unwrap_or_else(|| panic!("{name} is in EFFECTS but not listed"));
        let said = one["description"].as_str().unwrap_or_default();
        assert!(
            !said.to_lowercase().contains("writes"),
            "{name} only looks, yet its description says it writes: {said}"
        );
    }
    assert!(looked > 0, "no tool is marked as one that only looks");
}

#[test]
fn the_old_names_of_resume_and_help_are_tools_that_only_read() {
    for old in ["workspace_catch_up", "workspace_guide"] {
        assert!(is_tool(old), "{old}");
        assert!(!writes(old), "{old}");
    }
    assert_eq!(known("workspace_catch_up"), Some("workspace_resume"));
    assert_eq!(known("workspace_guide"), Some("workspace_help"));
}

fn texts_of(answer: &Value) -> String {
    answer["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("no text in {answer}"))
        .to_string()
}

fn skill_files(dir: &std::path::Path, found: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).expect("the skills folder reads") {
        let path = entry.expect("an entry reads").path();
        match path.is_dir() {
            true => skill_files(&path, found),
            false => found.push((
                path.display().to_string(),
                std::fs::read_to_string(&path).unwrap_or_default(),
            )),
        }
    }
}

// An agent that reads an old name in what Tisty hands it calls a tool that is only an alias, and
// the alias goes away (see `FORMERLY`). The alias table and its tests are the only places for them.
#[test]
fn nothing_tisty_hands_an_agent_names_a_tool_by_its_old_name() {
    let today = jiff::civil::date(2026, 12, 11);
    let mut texts = vec![
        ("the instructions".to_string(), instructions(today)),
        ("the tool list".to_string(), tools().to_string()),
        (
            "the rules".to_string(),
            texts_of(&rules(&serde_json::json!({ "topic": "all/whole" }))),
        ),
        (
            "the rules index".to_string(),
            texts_of(&rules(&serde_json::json!({}))),
        ),
    ];
    for topic in ["plan", "catch-up", "tidy"] {
        let recipe =
            crate::mcp::recipes::named(topic).unwrap_or_else(|| panic!("no recipe {topic}"));
        texts.push((format!("the {topic} recipe"), recipe.to_string()));
    }
    let skills =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tisty-core/src/agents/skills");
    let before = texts.len();
    skill_files(&skills, &mut texts);
    assert!(texts.len() > before, "no skill was found in {skills:?}");

    for (was, now) in FORMERLY {
        for (place, text) in &texts {
            assert!(
                !text.contains(was),
                "{place} still names `{was}`: say `{now}`"
            );
        }
    }
}

const RULES_LINE: &str =
    "The rules come in English only; `lang` picks the language of `markdown` and `help`.";

#[test]
fn a_language_other_than_english_is_told_the_rules_come_in_english_and_gets_the_same_text() {
    for topic in [None, Some("ideas")] {
        let mut plain = serde_json::Map::new();
        if let Some(one) = topic {
            plain.insert("topic".into(), serde_json::json!(one));
        }
        let without = texts_of(&rules(&serde_json::Value::Object(plain.clone())));
        assert!(!without.contains(RULES_LINE), "{topic:?}");
        plain.insert("lang".into(), serde_json::json!("es"));
        let with = texts_of(&rules(&serde_json::Value::Object(plain)));
        assert_eq!(with, format!("{RULES_LINE}\n\n{without}"), "{topic:?}");
    }
}

#[test]
fn english_in_any_spelling_or_no_language_gets_no_such_line() {
    for lang in ["en", "en-GB", "EN", "en_US", "", " en "] {
        let said = texts_of(&rules(
            &serde_json::json!({ "topic": "ideas", "lang": lang }),
        ));
        assert!(!said.contains(RULES_LINE), "lang {lang:?}");
    }
    let said = texts_of(&rules(&serde_json::json!({ "topic": "ideas" })));
    assert!(!said.contains(RULES_LINE));
}
