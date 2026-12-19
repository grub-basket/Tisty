use super::*;

fn root(name: &str) -> PathBuf {
    std::env::temp_dir().join("tisty-targets").join(name)
}

fn said(list: &[&str]) -> Vec<String> {
    list.iter().map(|one| (*one).to_owned()).collect()
}

fn reached(patterns: &[&str], at: &Path, case: Case) -> bool {
    let home = root("home");
    let wsl = vec![root("wsl-a"), root("wsl-b")];
    let codex = root("codex");
    let env = |name: &str| match name {
        "CODEX_HOME" => Some(codex.clone()),
        "COPILOT_HOME" => Some(PathBuf::from("relative/dir")),
        _ => None,
    };
    let bases = Bases {
        home: Some(&home),
        wsl: &wsl,
        env: &env,
        case,
    };
    allows(&said(patterns), at, &bases)
}

fn reached_with(patterns: &[&str], at: &Path, home: &Path, vars: &[(&str, PathBuf)]) -> bool {
    let env = |name: &str| {
        vars.iter()
            .find(|(one, _)| *one == name)
            .map(|(_, value)| value.clone())
    };
    let bases = Bases {
        home: Some(home),
        wsl: &[],
        env: &env,
        case: Case::Kept,
    };
    allows(&said(patterns), at, &bases)
}

fn at_home(patterns: &[&str], rest: &str) -> bool {
    reached(patterns, &root("home").join(rest), Case::Kept)
}

#[test]
fn a_pattern_under_home_with_a_wildcard_parses() {
    let pattern = parse("{home}/.claude/skills/**").unwrap();

    assert_eq!(pattern.base, Base::Home);
}

#[test]
fn a_pattern_under_wsl_parses() {
    assert_eq!(parse("{wsl}/.codex/skills/*").unwrap().base, Base::Wsl);
}

#[test]
fn a_pattern_under_an_environment_folder_parses_with_one_literal() {
    let pattern = parse("{env:CODEX_HOME}/skills/**").unwrap();

    assert_eq!(pattern.base, Base::Env("CODEX_HOME".to_owned()));
    assert!(parse("{env:CODEX_HOME}/*/x").is_none());
    assert!(parse("{env:CODEX_HOME}/skills/**").is_some());
}

#[test]
fn a_literal_file_without_wildcards_parses() {
    assert!(parse("{home}/.claude/CLAUDE.md").is_some());
}

#[test]
fn a_whole_home_folder_is_never_a_target() {
    assert!(parse("{home}/.claude/**").is_none());
    assert!(parse("{home}/*/x").is_none());
    assert!(parse("{home}/**").is_none());
    assert!(parse("{wsl}/.claude/**").is_none());
}

#[test]
fn a_pattern_without_steps_is_refused() {
    assert!(parse("{home}").is_none());
    assert!(parse("{wsl}").is_none());
    assert!(parse("{env:CODEX_HOME}").is_none());
}

#[test]
fn a_pattern_that_does_not_start_with_a_base_is_refused() {
    assert!(parse("/home/ana/.claude/skills/x.md").is_none());
    assert!(parse("~/.claude/skills/x.md").is_none());
    assert!(parse("C:/Users/ana/x/y.md").is_none());
    assert!(parse("").is_none());
    assert!(parse("{HOME}/.claude/skills/x.md").is_none());
}

#[test]
fn an_environment_name_outside_tistys_table_is_refused_whatever_its_shape() {
    for name in [
        "USERPROFILE",
        "HOME",
        "APPDATA",
        "codex_home",
        "Codex_Home",
        "1CODEX",
        "CODEX-HOME",
        "CODEX_HOME2",
        "",
        &"A".repeat(65),
    ] {
        assert!(
            parse(&format!("{{env:{name}}}/skills/x.md")).is_none(),
            "{name}"
        );
    }
}

#[test]
fn every_environment_name_in_the_table_parses_with_its_literals() {
    for (name, literals) in APP_HOMES {
        let steps = vec!["a"; *literals].join("/");

        assert!(
            parse(&format!("{{env:{name}}}/{steps}/**")).is_some(),
            "{name}"
        );
    }
}

#[test]
fn the_gemini_folder_needs_two_literals_before_a_wildcard() {
    assert!(parse("{env:GEMINI_CLI_HOME}/.gemini/skills/**").is_some());
    assert!(parse("{env:GEMINI_CLI_HOME}/.gemini/*/x").is_none());
    assert!(parse("{env:GEMINI_CLI_HOME}/.gemini/**").is_none());
    assert!(parse("{env:GEMINI_CLI_HOME}/skills/**").is_none());
    assert!(parse("{env:GEMINI_CLI_HOME}/.gemini/GEMINI.md").is_some());
}

#[test]
fn a_double_wildcard_is_only_allowed_last() {
    assert!(parse("{home}/.claude/skills/**/x.md").is_none());
    assert!(parse("{home}/.claude/skills/**").is_some());
    assert!(parse("{home}/.claude/skills/*/SKILL.md").is_some());
}

#[test]
fn a_segment_that_is_not_a_plain_name_is_refused() {
    for bad in [
        "{home}/.claude//skills",
        "{home}/.claude/./skills",
        "{home}/.claude/../skills",
        "{home}/.claude/skills.",
        "{home}/.claude/skills ",
        "{home}/.claude/a\\b",
        "{home}/.claude/c:",
        "{home}/.claude/~x",
        "{home}/.claude/a*b",
        "{home}/.claude/a?b",
        "{home}/.claude/a\"b",
        "{home}/.claude/a<b",
        "{home}/.claude/a>b",
        "{home}/.claude/a|b",
        "{home}/.claude/{x}",
        "{home}/.claude/skills/",
    ] {
        assert!(parse(bad).is_none(), "{bad}");
    }
}

#[test]
fn a_pattern_with_control_or_hidden_characters_is_refused() {
    assert!(parse("{home}/.claude/skills/a\nb").is_none());
    assert!(parse("{home}/.claude/skills/a\u{0}b").is_none());
    assert!(parse("{home}/.claude/skills/a\u{200b}b").is_none());
    assert!(parse("{home}/.claude/skills/a\u{202e}b").is_none());
}

#[test]
fn a_pattern_over_two_hundred_forty_characters_is_refused() {
    let room = 240 - "{home}/.claude/".len();
    let longest = format!("{{home}}/.claude/{}", "a".repeat(room));
    let too_long = format!("{{home}}/.claude/{}", "a".repeat(room + 1));

    assert_eq!(longest.chars().count(), 240);
    assert!(parse(&longest).is_some());
    assert!(parse(&too_long).is_none());
}

#[test]
fn a_pattern_ending_in_a_denied_file_is_refused() {
    for name in [
        ".netrc",
        ".git-credentials",
        ".npmrc",
        ".pypirc",
        "id_rsa",
        "id_dsa",
        "id_ecdsa",
        "id_ed25519",
        "ID_RSA",
        "settings.json",
        "SETTINGS.JSON",
        "mcp.json",
        ".bashrc",
        ".Zshrc",
        ".env",
        "credentials",
    ] {
        assert!(
            parse(&format!("{{home}}/.claude/{name}")).is_none(),
            "{name}"
        );
    }
    assert!(parse("{home}/.claude/settings.json/x").is_some());
    assert!(parse("{home}/.claude/notes.json").is_some());
}

#[test]
fn denied_follows_the_case_it_is_given() {
    assert!(denied("settings.json", Case::Kept));
    assert!(!denied("Settings.json", Case::Kept));
    assert!(denied("Settings.json", Case::Folded));
    assert!(!denied("notes.md", Case::Folded));
}

#[test]
fn reading_keeps_every_good_pattern_in_order() {
    let list = said(&["{home}/.claude/skills/**", "{wsl}/.codex/skills/*"]);

    assert_eq!(read(&list).unwrap(), list);
}

#[test]
fn reading_nothing_gives_nothing() {
    assert_eq!(read(&[]).unwrap(), Vec::<String>::new());
}

#[test]
fn reading_refuses_a_bad_pattern_naming_it() {
    let list = said(&["{home}/.claude/skills/**", "{home}/.claude/**"]);

    assert_eq!(
        read(&list),
        Err(Refusal::BadTarget("{home}/.claude/**".to_owned()))
    );
}

#[test]
fn reading_refuses_a_repeat_even_when_only_the_case_differs() {
    let list = said(&["{home}/.claude/skills/**", "{HOME}/.claude/skills/**"]);

    assert!(read(&list).is_err());
    let list = said(&["{home}/.claude/skills/**", "{home}/.Claude/Skills/**"]);
    assert_eq!(
        read(&list),
        Err(Refusal::BadTarget("{home}/.Claude/Skills/**".to_owned()))
    );
}

#[test]
fn reading_takes_the_most_and_refuses_one_more() {
    let many = |count: usize| {
        (0..count)
            .map(|n| format!("{{home}}/.claude/skills/n{n}"))
            .collect::<Vec<_>>()
    };

    assert_eq!(read(&many(MOST)).unwrap().len(), MOST);
    assert_eq!(read(&many(MOST + 1)), Err(Refusal::TooManyTargets(MOST)));
}

#[test]
fn a_file_under_a_wildcard_of_home_is_allowed() {
    assert!(at_home(
        &["{home}/.claude/skills/**"],
        ".claude/skills/a/SKILL.md"
    ));
    assert!(at_home(
        &["{home}/.claude/skills/**"],
        ".claude/skills/a.md"
    ));
}

#[test]
fn a_double_wildcard_needs_at_least_one_more_segment() {
    assert!(!at_home(&["{home}/.claude/skills/**"], ".claude/skills"));
}

#[test]
fn a_single_wildcard_is_exactly_one_segment() {
    let patterns = ["{home}/.claude/skills/*/SKILL.md"];

    assert!(at_home(&patterns, ".claude/skills/a/SKILL.md"));
    assert!(!at_home(&patterns, ".claude/skills/SKILL.md"));
    assert!(!at_home(&patterns, ".claude/skills/a/b/SKILL.md"));
}

#[test]
fn a_literal_pattern_matches_only_that_file() {
    let patterns = ["{home}/.claude/CLAUDE.md"];

    assert!(at_home(&patterns, ".claude/CLAUDE.md"));
    assert!(!at_home(&patterns, ".claude/OTHER.md"));
    assert!(!at_home(&patterns, ".claude/CLAUDE.md/x"));
}

#[test]
fn a_path_outside_every_root_is_not_allowed() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!reached(
        &patterns,
        &root("elsewhere").join(".claude/skills/a.md"),
        Case::Kept
    ));
    assert!(!reached(
        &patterns,
        &root("home-other").join(".claude/skills/a.md"),
        Case::Kept
    ));
}

#[test]
fn a_denied_file_is_not_allowed_even_under_a_double_wildcard() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!at_home(&patterns, ".claude/skills/settings.json"));
    assert!(!at_home(&patterns, ".claude/skills/a/.env"));
    assert!(!at_home(&patterns, ".claude/skills/a/SETTINGS.JSON"));
    assert!(!at_home(&patterns, ".claude/skills/a/.Bashrc"));
}

#[test]
fn a_relative_path_is_not_allowed() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!reached(
        &patterns,
        Path::new(".claude/skills/a.md"),
        Case::Kept
    ));
    assert!(!reached(&patterns, Path::new("a.md"), Case::Folded));
}

#[test]
fn a_path_without_a_file_name_is_not_allowed() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!reached(&patterns, Path::new(""), Case::Kept));
    assert!(!reached(
        &patterns,
        &root("home").join(".claude/skills/.."),
        Case::Kept
    ));
}

#[test]
fn a_parent_step_never_matches() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!at_home(&patterns, ".claude/skills/../../other/a.md"));
    assert!(!at_home(&patterns, ".claude/skills/a/../b.md"));
}

#[test]
fn a_current_folder_step_does_not_help() {
    let patterns = ["{home}/.claude/skills/*/SKILL.md"];

    assert!(at_home(&patterns, ".claude/skills/./a/SKILL.md"));
    assert!(!at_home(&patterns, ".claude/skills/../skills/SKILL.md"));
}

#[test]
fn kept_case_compares_exactly_and_folded_case_does_not() {
    let patterns = ["{home}/.claude/skills/**"];
    let loud = root("home").join(".CLAUDE/Skills/a.md");

    assert!(!reached(&patterns, &loud, Case::Kept));
    assert!(reached(&patterns, &loud, Case::Folded));
}

#[test]
fn folded_case_folds_the_root_too() {
    let patterns = ["{home}/.claude/skills/**"];
    let shouted =
        PathBuf::from(root("home").to_string_lossy().to_uppercase()).join(".claude/skills/a.md");

    assert!(reached(&patterns, &shouted, Case::Folded));
    assert!(!reached(&patterns, &shouted, Case::Kept));
}

#[test]
fn every_wsl_root_is_tried() {
    let patterns = ["{wsl}/.codex/skills/**"];

    assert!(reached(
        &patterns,
        &root("wsl-a").join(".codex/skills/x.md"),
        Case::Kept
    ));
    assert!(reached(
        &patterns,
        &root("wsl-b").join(".codex/skills/x.md"),
        Case::Kept
    ));
    assert!(!reached(
        &patterns,
        &root("wsl-c").join(".codex/skills/x.md"),
        Case::Kept
    ));
    assert!(!reached(
        &patterns,
        &root("home").join(".codex/skills/x.md"),
        Case::Kept
    ));
}

#[test]
fn an_environment_folder_is_read_from_the_variable() {
    let patterns = ["{env:CODEX_HOME}/skills/**"];

    assert!(reached(
        &patterns,
        &root("codex").join("skills/a/SKILL.md"),
        Case::Kept
    ));
    assert!(!reached(
        &patterns,
        &root("home").join("skills/a/SKILL.md"),
        Case::Kept
    ));
}

#[test]
fn an_environment_variable_that_is_unset_or_relative_reaches_nothing() {
    assert!(!reached(
        &["{env:DSH_HOME}/skills/**"],
        &root("codex").join("skills/a.md"),
        Case::Kept
    ));
    assert!(!reached(
        &["{env:COPILOT_HOME}/skills/**"],
        Path::new("relative/dir/skills/a.md"),
        Case::Kept
    ));
}

#[test]
fn without_a_home_a_home_pattern_reaches_nothing() {
    let env = |_: &str| None;
    let bases = Bases {
        home: None,
        wsl: &[],
        env: &env,
        case: Case::Kept,
    };
    let at = root("home").join(".claude/skills/a.md");

    assert!(!allows(&said(&["{home}/.claude/skills/**"]), &at, &bases));
}

#[test]
fn a_pattern_that_does_not_parse_reaches_nothing() {
    assert!(!at_home(&["{home}/.claude/**"], ".claude/anything.md"));
}

#[test]
fn any_one_matching_pattern_is_enough() {
    let patterns = ["{home}/.claude/skills/**", "{home}/.codex/prompts/*"];

    assert!(at_home(&patterns, ".codex/prompts/a.md"));
    assert!(!at_home(&patterns, ".codex/prompts/a/b.md"));
}

#[test]
fn a_new_denied_file_is_not_allowed_even_under_a_double_wildcard() {
    let patterns = ["{home}/.claude/skills/**"];

    for name in [
        ".netrc",
        ".git-credentials",
        ".npmrc",
        ".pypirc",
        "id_rsa",
        "ID_ED25519",
    ] {
        assert!(
            !at_home(&patterns, &format!(".claude/skills/a/{name}")),
            "{name}"
        );
    }
}

#[test]
fn a_pattern_naming_a_denied_folder_is_refused() {
    for folder in DENIED_FOLDERS {
        assert!(
            parse(&format!("{{home}}/.claude/{folder}/x.md")).is_none(),
            "{folder}"
        );
        assert!(
            parse(&format!("{{home}}/.claude/{folder}/*")).is_none(),
            "{folder}"
        );
    }
    assert!(parse("{home}/.claude/.SSH/x.md").is_none());
    assert!(parse("{home}/.claude/skills/GCloud/x.md").is_none());
    assert!(parse("{env:CODEX_HOME}/.aws/x.md").is_none());
    assert!(parse("{home}/.claude/ssh/x.md").is_some());
}

#[test]
fn a_denied_folder_is_not_reached_under_a_wildcard() {
    let deep = ["{home}/.claude/skills/**"];
    let one = ["{home}/.claude/skills/*/a"];

    assert!(at_home(&deep, ".claude/skills/x/ok/a"));
    assert!(!at_home(&deep, ".claude/skills/x/.ssh/a"));
    assert!(!at_home(&deep, ".claude/skills/.aws/a"));
    assert!(!at_home(&deep, ".claude/skills/x/.GnuPG/a/b"));
    assert!(!at_home(&one, ".claude/skills/.kube/a"));
    assert!(!at_home(&one, ".claude/skills/gcloud/a"));
    assert!(at_home(&one, ".claude/skills/other/a"));
}

#[test]
fn an_environment_folder_below_home_is_read_from_the_variable() {
    let home = root("home");
    let app = home.join(".claude");
    let at = app.join("skills/a.md");

    assert!(reached_with(
        &["{env:CLAUDE_CONFIG_DIR}/skills/**"],
        &at,
        &home,
        &[("CLAUDE_CONFIG_DIR", app)]
    ));
}

#[test]
fn a_one_literal_variable_naming_the_home_folder_reaches_nothing() {
    let home = root("home");

    assert!(!reached_with(
        &["{env:CLAUDE_CONFIG_DIR}/skills/**"],
        &home.join("skills/a.md"),
        &home,
        &[("CLAUDE_CONFIG_DIR", home.clone())]
    ));
}

#[test]
fn a_one_literal_variable_naming_the_parent_of_home_reaches_nothing() {
    let home = root("home");
    let above = home.parent().unwrap().to_path_buf();

    assert!(!reached_with(
        &["{env:CLAUDE_CONFIG_DIR}/skills/**"],
        &above.join("skills/a.md"),
        &home,
        &[("CLAUDE_CONFIG_DIR", above)]
    ));
}

#[test]
fn a_one_literal_variable_naming_a_filesystem_root_reaches_nothing() {
    let home = root("home");
    let top = std::env::temp_dir()
        .ancestors()
        .last()
        .unwrap()
        .to_path_buf();

    assert!(!reached_with(
        &["{env:CLAUDE_CONFIG_DIR}/skills/**"],
        &top.join("skills/a.md"),
        &home,
        &[("CLAUDE_CONFIG_DIR", top)]
    ));
}

#[test]
fn a_variable_naming_a_folder_beside_home_still_works() {
    let home = root("home");
    let beside = root("beside");

    assert!(reached_with(
        &["{env:CODEX_HOME}/skills/**"],
        &beside.join("skills/a.md"),
        &home,
        &[("CODEX_HOME", beside)]
    ));
}

#[test]
fn the_gemini_variable_equal_to_home_still_works() {
    let home = root("home");

    assert!(reached_with(
        &["{env:GEMINI_CLI_HOME}/.gemini/skills/**"],
        &home.join(".gemini/skills/a.md"),
        &home,
        &[("GEMINI_CLI_HOME", home.clone())]
    ));
    assert!(!reached_with(
        &["{env:GEMINI_CLI_HOME}/.gemini/skills/**"],
        &home.join(".gemini/other/a.md"),
        &home,
        &[("GEMINI_CLI_HOME", home.clone())]
    ));
}
