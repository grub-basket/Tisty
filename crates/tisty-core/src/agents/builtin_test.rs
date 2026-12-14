use super::*;
use crate::agents::rendered;

const EIGHT: [&str; 8] = [
    "tisty-bug",
    "tisty-consolidate",
    "tisty-daily",
    "tisty-define",
    "tisty-handoff",
    "tisty-idea",
    "tisty-report",
    "tisty-task",
];

#[test]
fn the_release_ships_the_eight_files_of_the_eight_skills_in_order() {
    let names: Vec<String> = shipped().into_iter().map(|one| one.name).collect();
    let expected: Vec<String> = EIGHT.iter().map(|one| format!("{one}/SKILL.md")).collect();
    assert_eq!(names, expected);
}

#[test]
fn every_shipped_file_sits_in_the_folder_of_its_skill() {
    for one in shipped() {
        assert_eq!(one.name, format!("{}/SKILL.md", one.skill));
        assert_eq!(one.skill, skill_of(&one.name));
    }
}

#[test]
fn the_shipped_skills_are_the_eight_names() {
    let expected: BTreeSet<String> = EIGHT.iter().map(|one| one.to_string()).collect();
    assert_eq!(shipped_skills(), expected);
    assert!(!shipped_skills().contains("tisty"));
    assert!(!shipped_skills().contains("tisty-catch-up"));
}

#[test]
fn each_embedded_text_opens_with_its_own_name_and_a_description() {
    for (name, text) in SHIPPED {
        let folder = skill_of(name);
        assert!(!text.contains('\r'), "{name}");
        assert!(
            text.starts_with(&format!("---\nname: {folder}\n")),
            "{name}"
        );
        assert!(text.contains("\ndescription:"), "{name}");
    }
}

#[test]
fn every_shipped_file_renders_back_to_the_embedded_bytes() {
    let found = shipped();
    assert_eq!(found.len(), SHIPPED.len());
    for (one, (name, text)) in found.iter().zip(SHIPPED) {
        assert_eq!(one.name, name);
        assert_eq!(rendered(&one.body).expect("it renders"), text.as_bytes());
        assert!(builtin(&one.file()));
    }
}

#[test]
fn only_the_consolidating_skill_is_kept_from_the_model() {
    for (name, text) in SHIPPED {
        let marked = text.contains("disable-model-invocation: true");
        assert_eq!(marked, skill_of(name) == "tisty-consolidate", "{name}");
    }
}

#[test]
fn no_key_of_tistys_own_skills_can_name_a_document() {
    for one in shipped() {
        let file = format!("{BUILTIN}{}", one.name);
        assert!(!crate::docs::well_formed(&file), "{file}");
        assert!(builtin(&file));
    }
    assert!(!crate::docs::well_formed("tisty:skill/x-1"));
    assert!(!builtin("dev_here-0001"));
}

const LANGUAGE_BULLET: &str = "- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.";

const SECRETS_BULLET: &str = "- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.";

const LINK_BULLET: &str = "- When you tell the person about a task or a document in Tisty, made, changed or only read, give each as a link to open it: the `link_for_the_person` its answer brought, as it came, `[Its title](tisty://task?id=…)`; when the answer brought none, build it from the id it gave, `[Its title](tisty://task?id=<id>)` or `[Its title](tisty://doc?id=<id>)`. Never a bare id, nor a title with no link.";

const UNLINKED_NOTICE: &str = "- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.";

const OFFLINE_HELP: &str = "Tisty's help tells how with no network (F1, or Help in the sidebar, page \"Agents and MCP\", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.";

#[test]
fn every_skill_carries_the_common_bullets_and_the_offline_help_once() {
    for (name, text) in SHIPPED {
        assert_eq!(text.matches(LANGUAGE_BULLET).count(), 1, "{name}");
        assert_eq!(text.matches(SECRETS_BULLET).count(), 1, "{name}");
        assert_eq!(text.matches(LINK_BULLET).count(), 1, "{name}");
        assert_eq!(text.matches(UNLINKED_NOTICE).count(), 1, "{name}");
        assert_eq!(text.matches(OFFLINE_HELP).count(), 1, "{name}");
    }
}

#[test]
fn a_skill_is_taught_without_its_frontmatter() {
    for skill in EIGHT {
        let body = taught(skill).unwrap_or_else(|| panic!("{skill}"));
        assert!(!body.starts_with("---"), "{skill}");
        assert!(body.starts_with("# Tisty "), "{skill}");
    }
    assert_eq!(taught("nope"), None);
}

const SAMPLE: &str =
    "---\nname: tisty-x\ndescription: one\n---\n\n# Tisty x\n\nline one\nline two\n";

#[test]
fn the_body_is_the_same_with_lf_and_with_crlf() {
    let crlf = SAMPLE.replace('\n', "\r\n");
    let lf_body = body_of(SAMPLE).expect("lf");
    let crlf_body = body_of(&crlf).expect("crlf");
    assert!(lf_body.starts_with("# Tisty x"));
    assert!(crlf_body.starts_with("# Tisty x"));
    assert_eq!(crlf_body.replace('\r', ""), lf_body);
}

#[test]
fn a_text_without_frontmatter_has_no_body() {
    assert_eq!(body_of("# Tisty x\n\nline\n"), None);
    assert_eq!(body_of("---\nname: x\nno closing line\n"), None);
    assert_eq!(body_of(""), None);
}

#[test]
fn a_dashed_line_inside_the_body_does_not_cut_it() {
    for text in [
        "---\nname: x\n---\n\n# Tisty x\n\nabove\n---\nbelow\n".to_string(),
        "---\r\nname: x\r\n---\r\n\r\n# Tisty x\r\n\r\nabove\r\n---\r\nbelow\r\n".to_string(),
    ] {
        let body = body_of(&text).expect("body");
        assert!(body.starts_with("# Tisty x"));
        assert!(body.contains("above"));
        assert!(body.contains("below"));
    }
}

#[test]
fn a_dashed_word_in_the_frontmatter_does_not_close_it() {
    let text = "---\nname: x\n---not-a-close\n---\n\n# Tisty x\n";
    assert_eq!(body_of(text), Some("# Tisty x\n"));
}

#[test]
fn the_daily_skill_keeps_its_limits() {
    let text = the_daily_text();
    for kept in [
        "10 lines",
        "The echo",
        "The jargon",
        "The wall",
        "The wrong day",
        "Only one part when they ask for one",
    ] {
        assert!(text.contains(kept), "{kept}");
    }
    assert!(!text.contains("cerrada ["), "a closed task is not linked");
}

fn the_daily_text() -> &'static str {
    the_text_of("tisty-daily")
}

#[test]
fn the_daily_templates_use_one_link_form() {
    let text = the_daily_text();
    let leaves = text
        .split("## What it leaves")
        .nth(1)
        .expect("the section it leaves")
        .split("## A short example")
        .next()
        .expect("the section ends");
    let (chat, diary) = leaves.split_once("### B.").expect("the diary part");
    for (part, forms, label) in [
        (
            chat,
            ["](tisty://task?id=<id>)", "](tisty://doc?id=<id>)"],
            "chat",
        ),
        (diary, ["](tisty:task/<id>)", "](tisty:doc/<id>)"], "diary"),
    ] {
        let links: Vec<&str> = part.split("](tisty").skip(1).collect();
        assert!(!links.is_empty(), "{label} has links");
        for link in links {
            let link = format!("](tisty{link}");
            assert!(
                forms.iter().any(|form| link.starts_with(form)),
                "{label}: {}",
                link.lines().next().unwrap_or_default()
            );
        }
        assert!(!part.contains("?id=…"), "{label} keeps a placeholder");
    }
}

#[test]
fn the_daily_skill_reads_the_day_by_its_date_and_sessions_only_when_asked() {
    let text = the_daily_text();
    for kept in [
        "`since` set to that day, `YYYY-MM-DD`",
        "Never the last visit",
        "Only when the person asks, read your own sessions",
    ] {
        assert!(text.contains(kept), "{kept}");
    }
    assert!(!text.contains("local midnight"));
}

#[test]
fn the_daily_skill_writes_a_named_past_day_into_that_day() {
    let text = the_daily_text();
    for kept in [
        "`under` set to it",
        "¿Ayer o hoy? Te recomiendo ayer.",
        "When the diary refuses the day",
        "The wrong day",
    ] {
        assert!(text.contains(kept), "{kept}");
    }
    for gone in [
        "only under today",
        "A past day written under today",
        "before the person chooses how",
    ] {
        assert!(!text.contains(gone), "{gone}");
    }
}

fn the_text_of(skill: &str) -> &'static str {
    SHIPPED
        .iter()
        .find(|(name, _)| skill_of(name) == skill)
        .unwrap_or_else(|| panic!("{skill}"))
        .1
}

#[test]
fn the_handoff_skill_keeps_paths_readable_and_writes_the_state_last() {
    let text = the_text_of("tisty-handoff");
    for kept in [
        "Put a path or a command in backticks",
        "On a task you lead, write it here, after the notes and records of step 2, finished or not",
    ] {
        assert!(text.contains(kept), "{kept}");
    }
}

#[test]
fn the_handoff_skill_reads_the_task_page_whole_before_compacting_it() {
    let text = the_text_of("tisty-handoff");
    for kept in [
        "On a task you lead, when `workspace_read` brings `document.notes_to_compact`",
        "read the page whole last, right before the digest (`workspace_read`, `doc` the task's `document.file`",
        "On one another session leads, leave them: compacting is the lead's.",
        "`topic: \"tasks/page\"`",
    ] {
        assert!(text.contains(kept), "{kept}");
    }
}

#[test]
fn the_idea_skill_links_the_sheet_without_reading_it() {
    let text = the_text_of("tisty-idea");
    assert!(text.contains(
        "the Ideas sheet by the `link_for_the_person` step 3's answer brought: no read is needed for it."
    ));
}

#[test]
fn the_daily_skill_says_both_reads_fit_read_only_work() {
    assert!(the_daily_text().contains("Both fit read-only work"));
}
