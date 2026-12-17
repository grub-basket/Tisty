use super::super::open_task::TURN_LEFT_UNWRITTEN;
use super::{CATCH_UP, PLAN, SHARED, TAUGHT_AS, TIDY, counted, named};
use tisty_core::agents::taught;

#[test]
fn each_topic_names_its_recipe() {
    assert_eq!(named("plan"), Some(PLAN));
    assert_eq!(named("catch-up"), Some(CATCH_UP));
    assert_eq!(named("tidy"), Some(TIDY));
    assert_eq!(TAUGHT_AS.len(), 8);
    for (topic, skill) in TAUGHT_AS {
        let text = taught(skill).unwrap_or_else(|| panic!("{skill} is not taught"));
        assert!(!text.is_empty(), "{skill}");
        assert!(text.starts_with("# Tisty "), "{skill}");
        assert_eq!(named(topic), Some(text), "{topic}");
        assert_eq!(named(skill), Some(text), "{skill}");
    }
}

#[test]
fn every_skill_and_listed_recipe_resolves_by_each_name_it_is_given() {
    for (alias, skill) in TAUGHT_AS {
        assert!(named(skill).is_some(), "{skill}");
        assert!(named(alias).is_some(), "{alias}");
        assert!(skill.starts_with("tisty-"), "{skill}");
    }
    let tools = super::super::tool_list::tools();
    let guide = tools
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "workspace_help")
        .unwrap();
    let topic = guide["inputSchema"]["properties"]["topic"]["description"]
        .as_str()
        .unwrap();
    let (_, listed) = topic.split_once("a recipe (").unwrap();
    let listed: Vec<&str> = listed.split(')').next().unwrap().split(", ").collect();

    assert_eq!(listed, ["plan", "catch-up", "tidy"], "{topic}");
    assert!(
        topic.contains("a `tisty-*` skill or its short name"),
        "{topic}"
    );
    for recipe in listed {
        assert!(named(recipe).is_some(), "{recipe}");
    }
}

#[test]
fn any_other_topic_names_none() {
    for topic in [
        "",
        "all",
        "tasks",
        "tidying",
        "Tidy",
        "catch_up",
        "hand-off",
        "Plan",
        "plan_task",
        "Idea",
        "ideas",
        "Grill",
        "kick-off",
        "Kickoff",
        "dailies",
        "Daily",
        "Compact",
        "compacting",
        "consolidate",
        "Bug",
        "bugs",
        "Report",
        "reports",
        "reporte",
        "tisty",
        "tisty-catch-up",
        "tisty-plan",
        "tisty-grill",
        "Tisty-bug",
    ] {
        assert_eq!(named(topic), None, "{topic}");
    }
}

#[test]
fn each_recipe_opens_with_its_own_heading() {
    assert!(PLAN.starts_with("## Plan"));
    assert!(CATCH_UP.starts_with("## Catch up"));
    assert!(TIDY.starts_with("## Tidy"));
    for (topic, heading) in [
        ("idea", "# Tisty idea"),
        ("grill", "# Tisty define"),
        ("kickoff", "# Tisty task"),
        ("daily", "# Tisty daily"),
        ("handoff", "# Tisty handoff"),
        ("compact", "# Tisty consolidate"),
        ("bug", "# Tisty bug"),
        ("report", "# Tisty report"),
    ] {
        let text = named(topic).unwrap();
        assert!(text.starts_with(&format!("{heading}\n")), "{topic}");
    }
}

#[test]
fn the_sentence_for_leaving_a_task_whole_lives_once_and_every_text_carries_it() {
    let sentence = left_whole!();

    for (name, text) in [
        ("TURN_LEFT_UNWRITTEN", TURN_LEFT_UNWRITTEN),
        ("PLAN", PLAN),
        ("handoff", named("handoff").unwrap()),
    ] {
        assert_eq!(text.matches(sentence).count(), 1, "{name}: {text}");
    }
}

#[test]
fn the_handoff_says_the_first_line_shows_on_the_card_and_names_blocked() {
    let handoff = named("handoff").unwrap();
    assert!(handoff.contains("Only the first line shows on the task's card"));
    assert!(handoff.contains("«Blocked:»"));
    assert!(handoff.contains("flag nothing"));
}

#[test]
fn the_idea_recipe_jots_only_when_asked_in_short_notes() {
    let idea = named("idea").unwrap();
    assert!(idea.contains("Jot an idea nobody asked you to keep"));
    assert!(idea.contains("140 characters at most"));
    assert!(idea.contains("Under 80 as a rule"));
    assert!(idea.contains("one list item per idea"));
    assert!(idea.contains("(`tisty-define`)"));
    assert!(idea.contains("(`tisty-task`)"));
}

#[test]
fn the_grill_recipe_asks_one_question_notes_each_answer_in_a_draft_and_closes_with_a_document() {
    let grill = named("grill").unwrap();
    assert!(grill.contains("One question per message"));
    assert!(grill.contains("Ask two questions at once"));
    assert!(grill.contains("The one-question interview"));
    assert!(grill.contains("The unrecommended question"));
    assert!(grill.contains("Facts are yours; decisions are theirs."));
    assert!(grill.contains("**Count, and check every five.**"));
    assert!(grill.contains("### The plan, «Construir X»"));
    assert!(grill.contains("`task_note`"));
    assert!(!grill.contains("`doc_edit_table`"));
    assert!(grill.contains("«X: definición»"));
    assert!(grill.contains("`page_of`"));
    assert!(grill.contains("is no page (`page_of`) of this one"));
    assert!(grill.contains("keep it in a loose file or only in the chat"));
}

#[test]
fn the_kickoff_recipe_files_parts_and_cites_each_task_card_in_the_whitepaper() {
    let kickoff = named("kickoff").unwrap();
    assert!(kickoff.contains("`parts`"));
    assert!(kickoff.contains("![<Its part's title>](tisty:task/<id>)"));
    assert!(kickoff.contains("```mermaid"));
    assert!(kickoff.contains("`source`"));
    assert!(kickoff.contains("`doc_annotate`"));
    assert!(kickoff.contains("never a second document"));
}

#[test]
fn the_daily_recipe_never_reads_transcripts_and_writes_in_the_diary_only_when_asked() {
    let daily = named("daily").unwrap();
    assert!(daily.contains("Read another harness's records"));
    assert!(daily.contains("Write anything unless the person asks for the diary"));
    assert!(daily.contains("Only when they ask, keep it in the diary"));
    assert!(daily.contains("`since`"));
    assert!(daily.contains("`workspace_resume`"));
}

#[test]
fn the_daily_recipe_groups_the_day_by_list_and_not_by_project() {
    let daily = named("daily").unwrap();
    assert!(daily.contains("One line per list"));
    assert!(daily.contains("The split list"));
    assert!(daily.contains("The invented list"));
    assert!(daily.contains("The ignored grouping"));
    assert!(!daily.contains("One line per project"));
}

#[test]
fn the_daily_recipe_reads_tisty_and_its_own_sessions_of_today_and_no_other_records() {
    let daily = named("daily").unwrap();
    assert!(daily.contains("your own sessions of today"));
    assert!(daily.contains("~/.claude/projects"));
    assert!(daily.contains("~/.codex/sessions"));
    assert!(daily.contains("another harness's records"));
}

#[test]
fn the_compact_recipe_asks_the_person_diagnoses_first_and_deletes_nothing() {
    let compact = named("compact").unwrap();
    assert!(compact.contains("`person_asked: true`"));
    assert!(compact.contains("`mode: \"compact\"`"));
    assert!(compact.contains("marked as moved, not deleted"));
    assert!(compact.contains("Change anything before they answer the diagnosis"));
    assert!(compact.contains("Give the diagnosis and wait"));
    assert!(compact.contains("Delete: what leaves is moved and marked"));
}

#[test]
fn the_bug_recipe_files_a_bug_unasked_never_and_never_fixes_it() {
    let bug = named("bug").unwrap();
    assert!(bug.contains("Wait for the ask"));
    assert!(bug.contains("never fixes"));
    assert!(bug.contains(
        "`workspace_search` the symptom's words and the error line; it covers the archive too when `scope` is left out"
    ));
    assert!(bug.contains("`again: true`"));
    assert!(bug.contains("no `bug` tag"));
    assert!(bug.contains("`priority` only when the person names one"));
    assert!(bug.contains("`[redacted]`"));
    assert!(bug.contains("a hypothesis"));
    assert!(bug.contains("`> [!WARNING]`"));
    assert!(bug.contains("«Blocked:»"));
    assert!(bug.contains("four backticks"));
    assert!(bug.contains("you publish nothing"));
}

#[test]
fn the_report_recipe_is_written_on_ask_from_tisty_alone_and_titled_by_subject() {
    let report = named("report").unwrap();
    assert!(report.contains("«Report back» is an answer in the chat"));
    assert!(report.contains("`page_of`"));
    assert!(report.contains("never by a date"));
    assert!(report.contains("| Hallazgo | Severidad | Evidencia | Qué se propone |"));
    assert!(report.contains("`:::details`"));
    assert!(report.contains("```mermaid"));
    assert!(report.contains("`task_note` with the report's card"));
    assert!(report.contains("`task_resolve`"));
    assert!(report.contains("`tisty-bug`"));
    assert!(report.contains("never read other agents' transcripts"));
    assert!(report.contains("Claim what was not checked"));
    assert!(report.contains("never «Auditoría: sincronización de adjuntos»"));
}

#[test]
fn every_taught_skill_is_a_shipped_skill_and_the_other_way_round() {
    let shipped = tisty_core::agents::shipped_skills();
    assert_eq!(shipped.len(), 8);
    assert_eq!(TAUGHT_AS.len(), 8);
    let taught_as: std::collections::BTreeSet<String> = TAUGHT_AS
        .iter()
        .map(|(_, skill)| skill.to_string())
        .collect();
    assert_eq!(taught_as, shipped);
    for skill in &shipped {
        assert_eq!(named(skill), taught(skill), "{skill}");
        assert!(named(skill).is_some(), "{skill}");
    }
}

fn notice_of(said: &str, tail: super::super::published::Tail) -> super::super::published::Notice {
    super::super::published::Notice {
        did: super::super::published::Did::Pushed,
        said: said.into(),
        tail,
        key: None,
        branch: None,
        recorded: false,
        asks: true,
    }
}

#[test]
fn the_sentence_for_leaving_a_task_whole_is_in_every_composed_message_exactly_once() {
    use super::super::published::{Tail, told_together};
    use tisty_core::model::TaskId;

    let sentence = left_whole!();
    let one = TaskId::from_parts(1, 1);
    let two = TaskId::from_parts(2, 2);
    let a = notice_of("A.", Tail::Leave(one, "\"One\"".into()));
    let b = notice_of("B.", Tail::Leave(two, "\"Two\"".into()));
    let c = notice_of("C.", Tail::Leave(one, "\"One\"".into()));
    let unknown = notice_of("U.", Tail::Unknown);

    for (name, said) in [
        ("one notice", told_together(&[&a], true, false)),
        (
            "three notices of two tasks",
            told_together(&[&a, &b, &c], true, false),
        ),
        ("unknown task", told_together(&[&unknown], true, false)),
        ("handed back", told_together(&[&a, &b], true, true)),
        ("handed back untailed", told_together(&[&a], false, true)),
    ] {
        let said = said.unwrap();
        assert_eq!(said.matches(sentence).count(), 1, "{name}: {said}");
    }
}

#[test]
fn an_untailed_message_without_a_hand_back_does_not_carry_the_sentence() {
    use super::super::published::{Tail, told_together};
    use tisty_core::model::TaskId;

    let a = notice_of(
        "A.",
        Tail::Leave(TaskId::from_parts(1, 1), "\"One\"".into()),
    );

    let said = told_together(&[&a], false, false).unwrap();

    assert_eq!(said.matches(left_whole!()).count(), 0);
}

fn homed(config: Option<&str>) -> (tempfile::TempDir, tisty_core::Paths) {
    let root = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(root.path().join("data"), root.path().join("config"));
    if let Some(text) = config {
        std::fs::create_dir_all(root.path().join("config")).unwrap();
        std::fs::write(paths.config_file(), text).unwrap();
    }
    (root, paths)
}

fn counted_runs(paths: &tisty_core::Paths) -> Vec<tisty_core::skill_runs::SkillRun> {
    tisty_core::skill_runs::read(
        paths.cache(),
        jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1),
    )
}

#[test]
fn reading_the_handoff_guide_counts_one_use_by_the_agent_under_either_name() {
    // The client is kept once per process; set before counting, another test cannot change it midway.
    super::super::jsonrpc::speaking_as("claude-code");
    for topic in ["tisty-handoff", "handoff", " handoff "] {
        let (_root, paths) = homed(None);
        counted(&paths, topic, jiff::Timestamp::now());
        let runs = counted_runs(&paths);
        assert_eq!(runs.len(), 1, "{topic}");
        assert_eq!(runs[0].skill, "tisty-handoff", "{topic}");
        assert_eq!(runs[0].by, tisty_core::skill_runs::By::Agent, "{topic}");
        let said = super::super::jsonrpc::speaking_through()
            .map(|said| tisty_core::agent::client_id(&said).map_or(said, str::to_string))
            .unwrap_or_else(|| "unknown".to_string());
        assert_eq!(runs[0].agent, said, "{topic}");
    }
}

#[test]
fn a_recipe_that_is_no_taught_skill_or_an_unknown_topic_counts_nothing() {
    let (_root, paths) = homed(None);
    for topic in ["plan", "catch-up", "tidy", "nope", "", "tisty", "Handoff"] {
        counted(&paths, topic, jiff::Timestamp::now());
    }
    assert!(counted_runs(&paths).is_empty());
    assert!(!paths.cache().join("skill-runs").exists());
}

#[test]
fn with_skill_use_off_the_handoff_guide_counts_nothing() {
    let (_root, paths) = homed(Some(
        "device_id = \"dev_a\"
skill_use = false
",
    ));
    counted(&paths, "tisty-handoff", jiff::Timestamp::now());
    assert!(!paths.cache().join("skill-runs").exists());
}

#[test]
fn with_skill_use_on_in_the_config_the_handoff_guide_counts() {
    let (_root, paths) = homed(Some(
        "device_id = \"dev_a\"
skill_use = true
",
    ));
    counted(&paths, "handoff", jiff::Timestamp::now());
    assert_eq!(counted_runs(&paths).len(), 1);
}

const SKILLS_THAT_SHARE: [&str; 7] = [
    "tisty-bug",
    "tisty-daily",
    "tisty-define",
    "tisty-handoff",
    "tisty-idea",
    "tisty-report",
    "tisty-task",
];

#[test]
fn the_three_shared_lines_are_in_each_skill_that_reads_the_conversation_first_byte_for_byte() {
    for skill in SKILLS_THAT_SHARE {
        let text = taught(skill).unwrap_or_else(|| panic!("{skill} is not taught"));
        assert!(text.contains("## Read the conversation first"), "{skill}");
        let lines: Vec<&str> = text.lines().collect();
        for line in SHARED {
            assert!(lines.contains(&line), "{skill} lacks: {line}");
        }
    }
}
