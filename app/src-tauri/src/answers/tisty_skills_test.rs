use std::path::Path;

use super::*;
use crate::answers::agents_sync::{
    brought_home, consented_here, found_here, gated, loose_in, read_chosen, rounded,
};
use tisty_core::Paths;
use tisty_core::agents::{GLOBAL, Kind, doc_of};

const HERE: &str = "this-computer";
const PLUGIN: &str = r#"{"plugins":{"tisty@rgdevment":[{"scope":"user"}]}}"#;

struct Room {
    home: PathBuf,
    homes: Homes,
    session: Session,
    _tmp: tempfile::TempDir,
}

fn put(at: &Path, said: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, said).unwrap();
}

fn shipped() -> Vec<Bundled> {
    [
        ("tisty", "---\nname: tisty\n---\n\nWork with Tisty.\n"),
        (
            "tisty-catch-up",
            "---\nname: tisty-catch-up\n---\n\nWhere things stand.\n",
        ),
    ]
    .into_iter()
    .map(|(skill, said)| {
        let name = format!("{skill}/SKILL.md");
        Bundled {
            skill: skill.into(),
            body: doc_of(GLOBAL, Kind::Skill, &name, said.as_bytes()).unwrap(),
            name,
        }
    })
    .collect()
}

fn room_of(folders: &[&str]) -> Room {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    for one in folders {
        std::fs::create_dir_all(home.join(one)).unwrap();
    }
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    Room {
        homes: Homes::with(&home, &[]),
        session: Session::at(paths).unwrap(),
        home,
        _tmp: tmp,
    }
}

fn room() -> Room {
    let room = room_of(&[]);
    put(
        &room.home.join(".claude/CLAUDE.md"),
        "# Claude
",
    );
    put(
        &room.home.join(".codex/AGENTS.md"),
        "Codex rules.
",
    );
    room
}

impl Room {
    fn yes(&mut self) {
        let (ledger, _, _) = consented_here(&self.session, &self.homes, HERE, Some(true)).unwrap();
        brought_home(&mut self.session, &self.homes, ledger, &[], Vec::new()).unwrap();
        assert!(agents::root_of(&self.session.state).is_some());
    }

    fn ledger(&self) -> Ledger {
        Ledger::open(self.session.paths.data(), HERE)
    }

    fn written_with_the_switch_on(&self) -> Ledger {
        let data = self.session.paths.data();
        let mut ledger = self.ledger();
        ledger.take_tisty_skills(true);
        ledger.keep(data).unwrap();
        let gate = gated_with(&self.session, &ledger, shipped);
        let placed = places::targets(&self.homes, &gate, &ledger);
        rounded(data, &mut ledger, &placed);
        ledger
    }

    fn at(&self, at: &str) -> PathBuf {
        at.split('/')
            .fold(self.home.clone(), |at, step| at.join(step))
    }

    fn summed(&self) -> TistySkills {
        summed_from(&self.session, &self.homes, &self.ledger(), &shipped())
    }
}

fn landed(said: &TistySkills) -> Vec<(String, &'static str)> {
    let mut all: Vec<(String, &'static str)> = said
        .landing
        .iter()
        .map(|one| (one.assistant.clone(), one.standing))
        .collect();
    all.sort();
    all
}

impl Room {
    fn skills_yes(&self) -> TistySkills {
        taken_from(&self.session, &self.homes, HERE, true, &shipped()).unwrap()
    }

    fn files_of(&self, folder: &str) -> Vec<String> {
        let at = self.at(folder);
        let mut all: Vec<String> = std::fs::read_dir(&at)
            .map(|all| {
                all.flatten()
                    .map(|one| one.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        all.sort();
        all
    }
}

#[test]
fn before_either_yes_the_card_names_where_they_go_and_reads_nothing_of_the_agents() {
    let room = room();
    put(&room.at(".claude/plugins/installed_plugins.json"), PLUGIN);
    put(
        &room.at(".claude/skills/tisty/SKILL.md"),
        "Someone else's.\n",
    );
    let said = room.summed();
    assert!(!said.on);
    assert_eq!(
        landed(&said),
        [
            ("claude".to_string(), "write"),
            ("claude".to_string(), "write"),
            ("codex".to_string(), "write"),
            ("codex".to_string(), "write"),
        ],
        "only the folders found, never what they hold"
    );
    let names: Vec<&str> = said.skills.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["tisty", "tisty-catch-up"]);
    assert!(said.leftover.is_empty());

    let mut ledger = room.ledger();
    ledger.take_tisty_skills(true);
    let looked = summed_from(&room.session, &room.homes, &ledger, &shipped());
    assert!(looked.landing.iter().any(|one| one.assistant == "claude"));
}

#[test]
fn their_own_yes_writes_them_with_agents_off_and_the_plugin_changes_nothing() {
    let room = room();
    let said = room.skills_yes();
    assert!(said.on);
    assert!(
        agents::root_of(&room.session.state).is_none(),
        "Agents stays off"
    );
    assert!(!room.ledger().consented());
    for folder in [".claude/skills/tisty", ".agents/skills/tisty-catch-up"] {
        assert_eq!(room.files_of(folder), ["SKILL.md"], "{folder}");
    }
    assert!(
        landed(&said)
            .iter()
            .all(|(_, standing)| *standing == "upToDate")
    );

    put(&room.at(".claude/plugins/installed_plugins.json"), PLUGIN);
    put(
        &room.at(".claude/settings.json"),
        r#"{"enabledPlugins":{"tisty@rgdevment":true}}"#,
    );
    let said = room.summed();
    assert!(said.on);
    assert!(said.leftover.is_empty());
    assert_eq!(
        said.landing
            .iter()
            .filter(|one| one.assistant == "claude")
            .count(),
        2
    );
    assert!(
        landed(&said)
            .iter()
            .all(|(_, standing)| *standing == "upToDate")
    );
    for skill in ["tisty", "tisty-catch-up"] {
        assert!(
            room.at(&format!(".claude/skills/{skill}/SKILL.md"))
                .is_file()
        );
    }
}

#[test]
fn with_the_claude_plugin_installed_and_on_tistys_skills_still_land_in_its_folder() {
    let room = room();
    put(&room.at(".claude/plugins/installed_plugins.json"), PLUGIN);
    put(
        &room.at(".claude/settings.json"),
        r#"{"enabledPlugins":{"tisty@rgdevment":true}}"#,
    );
    let said = room.skills_yes();
    assert!(said.on);
    assert_eq!(
        landed(&said),
        [
            ("claude".to_string(), "upToDate"),
            ("claude".to_string(), "upToDate"),
            ("codex".to_string(), "upToDate"),
            ("codex".to_string(), "upToDate"),
        ]
    );
    for skill in ["tisty", "tisty-catch-up"] {
        let at = room.at(&format!(".claude/skills/{skill}/SKILL.md"));
        assert!(at.is_file(), "{skill}");
        assert!(
            std::fs::read_to_string(at)
                .unwrap()
                .starts_with(&format!("---\nname: {skill}\n"))
        );
    }
}

#[test]
fn a_copy_left_over_goes_only_by_its_own_button_with_a_backup_and_only_one_the_ledger_names() {
    let room = room();
    room.skills_yes();
    let tisty = room.at(".claude/skills/tisty/SKILL.md");
    put(&tisty, "My own lines now.\n");
    taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    let at = tisty.to_string_lossy().into_owned();

    let stranger = room.at(".claude/CLAUDE.md").to_string_lossy().into_owned();
    assert!(left_out(&room.session, &room.homes, HERE, &stranger, &shipped()).is_err());
    assert!(room.at(".claude/CLAUDE.md").is_file());

    let said = left_out(&room.session, &room.homes, HERE, &at, &shipped()).unwrap();
    assert!(!tisty.exists());
    assert!(said.leftover.is_empty());
    assert_eq!(
        agents::read_kept(room.session.paths.data(), &tisty, 1).unwrap(),
        b"My own lines now.\n"
    );
    assert!(left_out(&room.session, &room.homes, HERE, &at, &shipped()).is_err());
}

#[test]
fn turning_them_off_takes_the_intact_copies_away_and_keeps_the_changed_one_in_the_card() {
    let mut room = room();
    room.yes();
    let ledger = room.written_with_the_switch_on();
    let mine = room.at(".claude/skills/tisty/SKILL.md");
    let intact = room.at(".agents/skills/tisty/SKILL.md");
    assert!(intact.is_file());
    assert_eq!(
        landed(&summed_from(
            &room.session,
            &room.homes,
            &ledger,
            &shipped()
        ))[0]
            .1,
        "upToDate"
    );
    put(&mine, "My own lines now.\n");

    let said = taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    assert!(!said.on);
    assert!(!intact.exists());
    assert!(!room.at(".claude/skills/tisty-catch-up/SKILL.md").exists());
    assert_eq!(
        std::fs::read_to_string(&mine).unwrap(),
        "My own lines now.\n"
    );
    let over: Vec<(String, Option<bool>)> = said
        .leftover
        .iter()
        .map(|one| (one.at.clone(), one.changed))
        .collect();
    assert_eq!(over, [(mine.to_string_lossy().into_owned(), Some(true))]);

    let ledger = room.ledger();
    let gate = gated(&room.session, &ledger);
    assert!(
        loose_in(&room.homes, &gate, &ledger, &[], true).is_empty(),
        "Agents never asks about Tisty's own copies"
    );
}

#[test]
fn agents_turned_on_after_them_brings_none_of_tistys_copies_in_and_withdrawing_it_keeps_them() {
    let mut room = room();
    room.skills_yes();
    let (ledger, known, writes) =
        consented_here(&room.session, &room.homes, HERE, Some(true)).unwrap();
    let found = found_here(&room.homes);
    let chosen: std::collections::BTreeSet<String> = found
        .iter()
        .map(|one| one.at.to_string_lossy().into_owned())
        .collect();
    let (read, refused) = read_chosen(&ledger, &found, &chosen, &known, &writes, &shipped());
    let tistys = |at: &str| at.contains("SKILL.md");
    assert!(
        read.iter()
            .all(|(one, _)| !tistys(&one.at.to_string_lossy()))
    );
    assert!(
        refused
            .iter()
            .filter(|one| tistys(&one.at))
            .all(|one| one.reason == "skip_tisty")
    );
    brought_home(&mut room.session, &room.homes, ledger, &read, refused).unwrap();
    assert!(
        room.session.state.docs.values().all(|kept| {
            let body =
                tisty_core::docs::read(&room.session.paths.docs(), &kept.file).unwrap_or_default();
            !body.contains("Work with Tisty.") && !body.contains("Where things stand.")
        }),
        "no document holds Tisty's words"
    );
    assert!(room.summed().on);

    // «Stop syncing and hide» pauses every agent; it is the way Agents goes quiet, and it never reaches the skills.
    let mut ledger = room.ledger();
    ledger.turn_all(false);
    ledger.keep(room.session.paths.data()).unwrap();
    let newer: Vec<Bundled> = shipped()
        .into_iter()
        .map(|one| Bundled {
            body: one
                .body
                .replace("Work with Tisty.", "Work with Tisty, 1.51."),
            ..one
        })
        .collect();
    let mut ledger = room.ledger();
    shipped_round(&room.session, &room.homes, &mut ledger, &newer);
    assert!(summed_from(&room.session, &room.homes, &ledger, &newer).on);
    assert!(
        std::fs::read_to_string(room.at(".claude/skills/tisty/SKILL.md"))
            .unwrap()
            .contains("1.51"),
        "Agents paused, the skills still update"
    );
    let said = taken_from(&room.session, &room.homes, HERE, false, &newer).unwrap();
    assert!(!room.at(".claude/skills/tisty/SKILL.md").exists());
    assert!(said.leftover.is_empty());
}

#[test]
fn a_ledger_copied_from_another_computer_turns_none_of_them_on() {
    let room = room();
    room.skills_yes();
    let other = Ledger::open(room.session.paths.data(), "another-computer");
    assert!(!other.tisty_skills());
    let said = summed_from(&room.session, &room.homes, &other, &shipped());
    assert!(!said.on);
}

#[test]
fn a_computer_that_cannot_name_itself_cannot_turn_them_on() {
    let room = room();
    assert!(taken_from(&room.session, &room.homes, "", true, &shipped()).is_err());
    let mut ledger = Ledger::open(room.session.paths.data(), HERE);
    assert!(
        shipped_round(&room.session, &room.homes, &mut ledger, &shipped())
            .told
            .is_empty()
    );
}

#[test]
fn with_neither_yes_a_copy_left_over_is_still_listed_and_said_nothing_of() {
    let mut room = room();
    room.yes();
    let ledger = room.written_with_the_switch_on();
    let mine = room.at(".claude/skills/tisty/SKILL.md");
    put(&mine, "My own lines now.\n");
    taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    let mut ledger_now = room.ledger();
    ledger_now.consent(false);
    ledger_now.keep(room.session.paths.data()).unwrap();
    drop(ledger);
    let said = room.summed();
    let over: Vec<(String, Option<bool>)> = said
        .leftover
        .iter()
        .map(|one| (one.at.clone(), one.changed))
        .collect();
    assert_eq!(
        over,
        [(mine.to_string_lossy().into_owned(), None)],
        "not opened, so neither changed nor untouched"
    );
    std::fs::remove_file(&mine).unwrap();
    assert!(room.summed().leftover.is_empty());
}

#[test]
fn turning_them_off_takes_them_from_a_paused_agent_too_and_hides_nothing() {
    let mut room = room();
    room.yes();
    room.written_with_the_switch_on();
    let mut ledger = room.ledger();
    ledger.turn("codex", false);
    ledger.keep(room.session.paths.data()).unwrap();
    let said = taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    assert!(!room.at(".agents/skills/tisty/SKILL.md").exists());
    assert!(said.leftover.is_empty());
}

#[test]
fn the_first_look_says_tistys_copies_are_its_own_never_already_in_agents() {
    let room = room();
    room.skills_yes();
    let look = crate::answers::agents_sync::looked(
        &crate::answers::agents_sync::gathered(&room.session, HERE),
        &room.homes,
        &found_here(&room.homes),
    );
    let tistys: Vec<_> = look
        .assistants
        .iter()
        .flat_map(|one| &one.files)
        .filter(|one| one.at.ends_with("SKILL.md"))
        .collect();
    assert!(!tistys.is_empty());
    assert!(
        tistys
            .iter()
            .all(|one| one.skip == Some("tisty".to_string()) && !one.held),
        "{tistys:?}"
    );
}

#[test]
fn a_copy_whose_agent_left_this_computer_is_still_taken_away_and_listed() {
    let room = room();
    room.skills_yes();
    let shared = room.at(".agents/skills/tisty/SKILL.md");
    assert!(shared.is_file());
    std::fs::remove_dir_all(room.at(".codex")).unwrap();
    let said = room.summed();
    assert!(
        said.leftover
            .iter()
            .any(|one| one.at == shared.to_string_lossy()),
        "no agent reads it now, so it is left over"
    );
    let said = taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    assert!(!shared.exists(), "turning off takes it away all the same");
    assert!(said.leftover.is_empty());
}

#[test]
fn turning_off_keeps_a_whole_skill_when_one_of_its_files_changed() {
    let room = room();
    let two = |skill: &str, said: &str| {
        let name = skill.to_string();
        Bundled {
            skill: agents::skill_of(&name).to_string(),
            body: doc_of(GLOBAL, Kind::Skill, &name, said.as_bytes()).unwrap(),
            name,
        }
    };
    let next = [
        two("next/LICENSE", "MIT.\n"),
        two("next/SKILL.md", "---\nname: next\n---\n\nNext.\n"),
    ];
    taken_from(&room.session, &room.homes, HERE, true, &next).unwrap();
    let licence = room.at(".claude/skills/next/LICENSE");
    let skill = room.at(".claude/skills/next/SKILL.md");
    assert!(licence.is_file() && skill.is_file());
    put(&skill, "Mine now.\n");
    let said = taken_from(&room.session, &room.homes, HERE, false, &next).unwrap();
    assert!(
        licence.is_file(),
        "the licence stays with its changed skill"
    );
    assert_eq!(std::fs::read_to_string(&skill).unwrap(), "Mine now.\n");
    assert!(
        said.leftover
            .iter()
            .any(|one| one.at == licence.to_string_lossy())
    );
    assert!(
        !room.at(".agents/skills/next/LICENSE").exists(),
        "an untouched skill goes whole"
    );
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn a_skill_of_the_persons_named_with_other_capitals_is_never_offered_as_left_over() {
    let mut room = room();
    room.yes();
    room.written_with_the_switch_on();
    let (ledger, _, _) = consented_here(&room.session, &room.homes, HERE, Some(true)).unwrap();
    let at = room.at(".claude/skills/Tisty/SKILL.md");
    let found = agents::Found {
        assistant: "claude".into(),
        kind: Kind::Skill,
        at: at.clone(),
        name: "Tisty/SKILL.md".into(),
        skip: None,
    };
    let body = doc_of("claude", Kind::Skill, "Tisty/SKILL.md", b"Mine.\n").unwrap();
    brought_home(
        &mut room.session,
        &room.homes,
        ledger,
        &[(found, body)],
        Vec::new(),
    )
    .unwrap();
    let said = room.summed();
    assert!(
        said.skills
            .iter()
            .any(|one| one.name == "tisty" && one.yours),
        "{said:?}"
    );
    let tistys = room.at(".claude/skills/tisty/SKILL.md");
    assert!(
        said.leftover
            .iter()
            .all(|one| !one.at.eq_ignore_ascii_case(&tistys.to_string_lossy())),
        "the person's document places that file: {:?}",
        said.leftover
    );
    let refused = left_out(
        &room.session,
        &room.homes,
        HERE,
        &tistys.to_string_lossy(),
        &shipped(),
    );
    assert!(refused.is_err());
    assert!(at.is_file());
}

#[test]
fn with_the_ledger_gone_a_file_with_tistys_very_bytes_is_still_never_brought_in() {
    let mut room = room();
    let said = shipped()
        .into_iter()
        .find(|one| one.skill == "tisty")
        .unwrap();
    let raw = agents::rendered(&said.body).unwrap();
    let at = room.at(".claude/skills/tisty/SKILL.md");
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, &raw).unwrap();
    let theirs = room.at(".claude/skills/mine/SKILL.md");
    put(&theirs, "My own.\n");

    let look = crate::answers::agents_sync::looked_with(
        &crate::answers::agents_sync::gathered(&room.session, HERE),
        &room.homes,
        &found_here(&room.homes),
        &shipped(),
    );
    let files: Vec<_> = look.assistants.iter().flat_map(|one| &one.files).collect();
    let seen = |path: &std::path::Path| {
        files
            .iter()
            .find(|one| one.at == path.to_string_lossy())
            .unwrap()
    };
    assert_eq!(seen(&at).skip, Some("tisty".to_string()));
    assert_eq!(seen(&theirs).skip, None);

    let (ledger, known, writes) =
        consented_here(&room.session, &room.homes, HERE, Some(true)).unwrap();
    let found = found_here(&room.homes);
    let chosen: std::collections::BTreeSet<String> = [&at, &theirs]
        .iter()
        .map(|one| one.to_string_lossy().into_owned())
        .collect();
    let (read, refused) = read_chosen(&ledger, &found, &chosen, &known, &writes, &shipped());
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].0.at, theirs);
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].reason, "skip_tisty");
    brought_home(&mut room.session, &room.homes, ledger, &read, refused).unwrap();
    assert!(!room.summed().skills.iter().any(|one| one.yours));
}

#[test]
fn with_the_ledger_begun_anew_their_own_copies_are_claimed_back_and_turned_off_again() {
    let room = room();
    room.skills_yes();
    let tisty = room.at(".claude/skills/tisty/SKILL.md");
    let theirs = room.at(".cursor/skills/tisty-catch-up/SKILL.md");
    put(&theirs, "Mine, named alike.\n");
    std::fs::remove_file(agents::folder(room.session.paths.data()).join("ledger.json")).unwrap();
    let mut ledger = room.ledger();
    ledger.take_tisty_skills(true);
    ledger.keep(room.session.paths.data()).unwrap();

    let mut ledger = room.ledger();
    shipped_round(&room.session, &room.homes, &mut ledger, &shipped());
    assert!(
        agents::shipped_copy(&ledger, &tisty),
        "the very bytes are Tisty's again"
    );
    assert!(
        !agents::shipped_copy(&ledger, &theirs),
        "other bytes stay the person's"
    );

    taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    assert!(
        !tisty.exists(),
        "claimed back, it goes when they are turned off"
    );
    assert_eq!(
        std::fs::read_to_string(&theirs).unwrap(),
        "Mine, named alike.\n"
    );
}

#[test]
fn a_new_release_reaches_the_copies_it_knows_on_opening_and_leaves_the_rest_said_not_written() {
    let room = room();
    room.skills_yes();
    let tisty = room.at(".claude/skills/tisty/SKILL.md");
    let theirs = room.at(".cursor/skills/tisty-catch-up/SKILL.md");
    put(&theirs, "Mine, named alike.\n");
    let newer: Vec<Bundled> = shipped()
        .into_iter()
        .map(|one| Bundled {
            body: doc_of(
                GLOBAL,
                Kind::Skill,
                &one.name,
                format!("---\nname: {}\n---\n\nNewer words.\n", one.skill).as_bytes(),
            )
            .unwrap(),
            ..one
        })
        .collect();

    let mut ledger = room.ledger();
    let before = summed_from(&room.session, &room.homes, &ledger, &newer);
    assert!(landed(&before).contains(&("claude".into(), "write")));

    shipped_round(&room.session, &room.homes, &mut ledger, &newer);

    assert!(
        std::fs::read_to_string(&tisty)
            .unwrap()
            .contains("Newer words.")
    );
    let after = summed_from(&room.session, &room.homes, &room.ledger(), &newer);
    assert!(
        landed(&after)
            .iter()
            .all(|(_, standing)| *standing != "write"),
        "only what a round writes is ever left to write: {:?}",
        landed(&after)
    );
}

#[test]
fn copies_of_an_earlier_release_the_ledger_lost_are_left_as_they_are_and_the_card_says_so() {
    let room = room();
    put(
        &room.at(".claude/skills/tisty/SKILL.md"),
        "---\nname: tisty\n---\n\nAn earlier release.\n",
    );
    let said = room.skills_yes();

    assert!(
        landed(&said)
            .iter()
            .any(|(one, standing)| one == "claude" && *standing == "foreign"),
        "{:?}",
        landed(&said)
    );
}

fn twice(id: &str, standing: &'static str) -> Vec<(String, &'static str)> {
    vec![(id.to_string(), standing), (id.to_string(), standing)]
}

fn readers_by_folder(said: &TistySkills) -> Vec<(String, Vec<String>)> {
    let mut all: Vec<(String, Vec<String>)> = said
        .landing
        .iter()
        .map(|one| (one.at.clone(), one.readers.clone()))
        .collect();
    all.sort();
    all
}

#[test]
fn only_opencode_gets_tistys_skills_in_the_shared_folder_and_the_card_names_it() {
    let room = room_of(&[".config/opencode"]);
    let before = room.summed();
    assert_eq!(landed(&before), twice("opencode", "write"));
    let said = room.skills_yes();
    for skill in ["tisty", "tisty-catch-up"] {
        assert_eq!(
            room.files_of(&format!(".agents/skills/{skill}")),
            ["SKILL.md"]
        );
    }
    assert!(!room.at(".config/opencode/skills").exists());
    assert_eq!(landed(&said), twice("opencode", "upToDate"));
    assert!(said.landing.iter().all(|one| one.readers == ["opencode"]));
}

#[test]
fn only_kiro_or_only_cline_gets_a_folder_of_its_own() {
    for (folder, id) in [(".kiro", "kiro"), (".cline", "cline")] {
        let room = room_of(&[folder]);
        let said = room.skills_yes();
        assert_eq!(
            room.files_of(&format!("{folder}/skills/tisty")),
            ["SKILL.md"],
            "{folder}"
        );
        assert!(!room.at(".agents").exists(), "{folder}");
        assert_eq!(landed(&said), twice(id, "upToDate"), "{folder}");
        assert!(said.landing.iter().all(|one| one.readers == [id]));
    }
}

#[test]
fn antigravity_lands_in_its_config_folder_beside_gemini_and_both_are_taken_away() {
    let room = room_of(&[".gemini/config"]);
    let said = room.skills_yes();
    assert_eq!(room.files_of(".gemini/config/skills/tisty"), ["SKILL.md"]);
    assert_eq!(room.files_of(".agents/skills/tisty"), ["SKILL.md"]);
    let mut who: Vec<&str> = said
        .landing
        .iter()
        .map(|one| one.assistant.as_str())
        .collect();
    who.sort();
    assert_eq!(who, ["antigravity", "antigravity", "gemini", "gemini"]);

    let said = taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    assert!(!room.at(".gemini/config/skills/tisty").exists());
    assert!(!room.at(".agents/skills/tisty").exists());
    assert!(said.leftover.is_empty());
}

#[test]
fn a_shared_folder_lists_every_reader_found_and_a_dedicated_one_only_itself() {
    let room = room_of(&[".codex", ".config/opencode", ".roo", ".kiro"]);
    let said = room.skills_yes();
    let by = readers_by_folder(&said);
    let shared = room
        .at(".agents/skills/tisty")
        .to_string_lossy()
        .into_owned();
    let own = room.at(".kiro/skills/tisty").to_string_lossy().into_owned();
    let of = |at: &str| {
        by.iter()
            .find(|(one, _)| one.starts_with(at))
            .map(|(_, readers)| readers.clone())
            .unwrap()
    };
    let readers = of(&shared);
    for id in ["codex", "opencode", "roo"] {
        assert!(readers.iter().any(|one| one == id), "{id}: {readers:?}");
    }
    assert_eq!(of(&own), ["kiro"]);
    assert_eq!(room.files_of(".agents/skills"), ["tisty", "tisty-catch-up"]);
    assert!(
        said.landing
            .iter()
            .filter(|one| one.assistant == "codex")
            .count()
            == 2
    );
}

#[test]
fn turning_them_off_takes_every_reader_copy_away_even_after_the_readers_folders_went() {
    let room = room_of(&[".config/opencode", ".kiro", ".cline", ".gemini/config"]);
    room.skills_yes();
    for folder in [
        ".agents/skills",
        ".kiro/skills",
        ".cline/skills",
        ".gemini/config/skills",
    ] {
        assert_eq!(
            room.files_of(folder),
            ["tisty", "tisty-catch-up"],
            "{folder}"
        );
    }
    std::fs::remove_dir_all(room.at(".config/opencode")).unwrap();

    let said = taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    assert!(!said.on);
    for folder in [
        ".agents/skills",
        ".kiro/skills",
        ".cline/skills",
        ".gemini/config/skills",
    ] {
        assert!(room.files_of(folder).is_empty(), "{folder}");
    }
    assert!(said.leftover.is_empty(), "{:?}", said.leftover);
}

#[test]
fn a_persons_copy_in_a_readers_folder_is_never_taken_with_tistys() {
    let room = room_of(&[".config/opencode", ".kiro"]);
    room.skills_yes();
    put(
        &room.at(".agents/skills/mine/SKILL.md"),
        "Mine.
",
    );
    put(
        &room.at(".kiro/skills/mine/SKILL.md"),
        "Mine too.
",
    );
    taken_from(&room.session, &room.homes, HERE, false, &shipped()).unwrap();
    assert!(room.at(".agents/skills/mine/SKILL.md").is_file());
    assert!(room.at(".kiro/skills/mine/SKILL.md").is_file());
    assert!(!room.at(".agents/skills/tisty").exists());
    assert!(!room.at(".kiro/skills/tisty-catch-up").exists());
}

fn earlier_release() -> Vec<Bundled> {
    let two = |name: &str, said: &str| {
        let name = name.to_string();
        Bundled {
            skill: agents::skill_of(&name).to_string(),
            body: doc_of(GLOBAL, Kind::Skill, &name, said.as_bytes()).unwrap(),
            name,
        }
    };
    let mut all = shipped();
    all.extend([
        two(
            "consolidate/SKILL.md",
            "---\nname: consolidate\n---\n\nOld.\n",
        ),
        two(
            "tisty-plan/SKILL.md",
            "---\nname: tisty-plan\n---\n\nOld plan.\n",
        ),
        two("next-agent/LICENSE", "MIT.\n"),
        two(
            "next-agent/SKILL.md",
            "---\nname: next-agent\n---\n\nOld.\n",
        ),
    ]);
    all
}

fn kept_shipping() -> BTreeSet<String> {
    ["tisty", "tisty-catch-up"].map(String::from).into()
}

impl Room {
    fn written_by_an_earlier_release(&self) -> Ledger {
        let data = self.session.paths.data();
        let mut ledger = self.ledger();
        ledger.take_tisty_skills(true);
        ledger.keep(data).unwrap();
        let gate = gated_with(&self.session, &ledger, earlier_release);
        let placed = places::targets(&self.homes, &gate, &ledger);
        rounded(data, &mut ledger, &placed);
        ledger
    }

    fn retire(&self, placed: &[Placed], shipping: &BTreeSet<String>) -> Ledger {
        let mut ledger = self.ledger();
        retired(
            self.session.paths.data(),
            &self.homes,
            &mut ledger,
            |_| placed.to_vec(),
            shipping,
        );
        ledger
    }
}

const RETIRED_FILES: [&str; 4] = [
    "consolidate/SKILL.md",
    "next-agent/LICENSE",
    "next-agent/SKILL.md",
    "tisty-plan/SKILL.md",
];

#[test]
fn the_helper_writes_an_earlier_releases_skills_in_both_folders_or_the_retiring_tests_prove_nothing()
 {
    let room = room();
    room.written_by_an_earlier_release();
    for folder in [".claude/skills", ".agents/skills"] {
        for file in RETIRED_FILES {
            assert!(
                room.at(&format!("{folder}/{file}")).is_file(),
                "{folder}/{file}"
            );
        }
    }
}

#[test]
fn shipping_is_the_eight_skills_of_this_release_and_none_of_the_old_ones() {
    let eight: BTreeSet<String> = [
        "tisty-bug",
        "tisty-consolidate",
        "tisty-daily",
        "tisty-define",
        "tisty-handoff",
        "tisty-idea",
        "tisty-report",
        "tisty-task",
    ]
    .map(String::from)
    .into();
    assert_eq!(shipping(), eight);
    assert!(!shipping().contains("tisty"));
    assert!(!shipping().contains("tisty-catch-up"));
    assert!(!shipping().contains("tisty-plan"));
}

#[test]
fn bundled_here_is_what_the_release_embeds() {
    let names: Vec<String> = bundled_here().into_iter().map(|one| one.name).collect();
    assert_eq!(names.len(), 8);
    assert!(names.iter().all(|one| one.ends_with("/SKILL.md")));
}

#[test]
fn with_nothing_shipping_nothing_is_retired() {
    let room = room();
    room.written_by_an_earlier_release();

    room.retire(&[], &BTreeSet::new());

    for folder in [".claude/skills", ".agents/skills"] {
        for file in RETIRED_FILES {
            assert!(
                room.at(&format!("{folder}/{file}")).is_file(),
                "{folder}/{file}"
            );
        }
    }
}

#[test]
fn an_unchanged_retired_skill_goes_whole_with_a_backup_and_the_skills_folder_stays() {
    let room = room();
    room.written_by_an_earlier_release();
    let consolidate = room.at(".claude/skills/consolidate/SKILL.md");
    let licence = room.at(".agents/skills/next-agent/LICENSE");
    let bytes = std::fs::read(&consolidate).unwrap();

    let ledger = room.retire(&[], &kept_shipping());

    for folder in [".claude/skills", ".agents/skills"] {
        for skill in ["consolidate", "next-agent", "tisty-plan"] {
            assert!(
                !room.at(&format!("{folder}/{skill}")).exists(),
                "{folder}/{skill}"
            );
        }
        assert!(room.at(folder).is_dir(), "{folder} stays");
        assert!(room.at(&format!("{folder}/tisty/SKILL.md")).is_file());
    }
    let data = room.session.paths.data();
    assert_eq!(agents::read_kept(data, &consolidate, 1).unwrap(), bytes);
    assert_eq!(agents::read_kept(data, &licence, 1).unwrap(), b"MIT.\n");
    let reopened = room.ledger();
    for folder in [".claude/skills", ".agents/skills"] {
        for file in RETIRED_FILES {
            let at = room.at(&format!("{folder}/{file}"));
            assert!(ledger.written(&at).is_none(), "{folder}/{file}");
            assert!(!agents::shipped_copy(&reopened, &at), "{folder}/{file}");
        }
    }
    assert!(room.summed().leftover.is_empty());
}

#[test]
fn one_changed_file_keeps_the_whole_retired_skill_and_the_card_lists_both_files() {
    let room = room();
    room.written_by_an_earlier_release();
    let skill = room.at(".claude/skills/next-agent/SKILL.md");
    let licence = room.at(".claude/skills/next-agent/LICENSE");
    put(&skill, "Mine now.\n");

    room.retire(&[], &kept_shipping());

    assert_eq!(std::fs::read_to_string(&skill).unwrap(), "Mine now.\n");
    assert_eq!(std::fs::read_to_string(&licence).unwrap(), "MIT.\n");
    let over: Vec<String> = room
        .summed()
        .leftover
        .into_iter()
        .map(|one| one.at)
        .collect();
    for at in [&skill, &licence] {
        assert!(
            over.contains(&at.to_string_lossy().into_owned()),
            "{over:?}"
        );
    }
    assert!(!room.at(".claude/skills/consolidate").exists());
    assert!(!room.at(".agents/skills/next-agent").exists());
}

#[test]
fn a_persons_extra_file_in_a_retired_skills_folder_survives_and_so_does_the_folder() {
    let room = room();
    room.written_by_an_earlier_release();
    let notes = room.at(".claude/skills/next-agent/NOTES.md");
    put(&notes, "My notes.\n");

    room.retire(&[], &kept_shipping());

    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "My notes.\n");
    assert_eq!(room.files_of(".claude/skills/next-agent"), ["NOTES.md"]);
    assert!(!room.at(".agents/skills/next-agent").exists());
}

#[test]
fn a_skill_still_shipped_is_never_retired_even_when_nothing_places_it() {
    let room = room();
    room.written_by_an_earlier_release();
    let mut ledger = room.ledger();
    ledger.turn("codex", false);
    ledger.keep(room.session.paths.data()).unwrap();

    room.retire(&[], &kept_shipping());

    for folder in [".claude/skills", ".agents/skills"] {
        for skill in ["tisty", "tisty-catch-up"] {
            assert!(
                room.at(&format!("{folder}/{skill}/SKILL.md")).is_file(),
                "{folder}/{skill}"
            );
        }
    }
    assert!(!room.at(".claude/skills/consolidate").exists());
}

#[test]
fn nothing_is_retired_while_every_skill_the_ledger_names_is_still_shipped() {
    let room = room();
    room.written_by_an_earlier_release();
    let all: BTreeSet<String> = [
        "tisty",
        "tisty-catch-up",
        "consolidate",
        "next-agent",
        "tisty-plan",
    ]
    .map(String::from)
    .into();

    room.retire(&[], &all);

    for folder in [".claude/skills", ".agents/skills"] {
        for file in RETIRED_FILES {
            assert!(
                room.at(&format!("{folder}/{file}")).is_file(),
                "{folder}/{file}"
            );
        }
    }
}

#[test]
fn with_the_plugin_the_retired_copy_goes_and_the_shipped_one_stays_where_it_is() {
    let room = room();
    room.written_by_an_earlier_release();
    put(&room.at(".claude/plugins/installed_plugins.json"), PLUGIN);

    room.retire(&[], &kept_shipping());

    assert!(!room.at(".claude/skills/consolidate").exists());
    assert!(!room.at(".claude/skills/next-agent").exists());
    assert!(room.at(".claude/skills/tisty/SKILL.md").is_file());
    assert!(room.summed().leftover.is_empty());
}

#[test]
fn with_the_skills_switch_off_or_the_ledger_unnamed_nothing_is_retired() {
    let room = room();
    room.written_by_an_earlier_release();
    let data = room.session.paths.data();

    let mut off = room.ledger();
    off.take_tisty_skills(false);
    retired(
        data,
        &room.homes,
        &mut off,
        |_| Vec::new(),
        &kept_shipping(),
    );

    let mut unnamed = Ledger::open(data, "");
    unnamed.take_tisty_skills(true);
    assert!(!unnamed.tisty_skills());
    retired(
        data,
        &room.homes,
        &mut unnamed,
        |_| Vec::new(),
        &kept_shipping(),
    );

    for folder in [".claude/skills", ".agents/skills"] {
        for file in RETIRED_FILES {
            assert!(
                room.at(&format!("{folder}/{file}")).is_file(),
                "{folder}/{file}"
            );
        }
    }
    let at = room.at(".claude/skills/consolidate/SKILL.md");
    assert!(agents::shipped_copy(&room.ledger(), &at));
}

#[test]
fn a_record_whose_file_is_missing_is_not_forgotten_by_the_ledger() {
    let room = room();
    room.written_by_an_earlier_release();
    let missing = room.at(".claude/skills/consolidate/SKILL.md");
    std::fs::remove_file(&missing).unwrap();
    let there = room.at(".agents/skills/consolidate/SKILL.md");

    let ledger = room.retire(&[], &kept_shipping());

    assert!(agents::shipped_copy(&ledger, &missing));
    assert!(agents::shipped_copy(&room.ledger(), &missing));
    assert!(!there.exists());
    assert!(!agents::shipped_copy(&room.ledger(), &there));
}

#[test]
fn a_path_something_places_keeps_its_retired_skill_whole_where_it_is_placed() {
    let room = room();
    room.written_by_an_earlier_release();
    let ledger = room.ledger();
    let gate = gated_with(&room.session, &ledger, earlier_release);
    let claude_next = room.at(".claude/skills/next-agent");
    let placed: Vec<Placed> = places::targets(&room.homes, &gate, &ledger)
        .into_iter()
        .filter(|one| one.target.at.starts_with(&claude_next))
        .collect();
    assert_eq!(placed.len(), 2, "{placed:?}");

    room.retire(&placed, &kept_shipping());

    assert_eq!(
        room.files_of(".claude/skills/next-agent"),
        ["LICENSE", "SKILL.md"]
    );
    assert!(!room.at(".agents/skills/next-agent").exists());
    assert!(!room.at(".claude/skills/consolidate").exists());
}

#[test]
fn a_round_at_opening_writes_the_current_skills_and_takes_a_retired_copy_of_an_earlier_release() {
    let room = room();
    let name = "no-longer-shipped/SKILL.md";
    let said = "---\nname: no-longer-shipped\n---\n\nOld.\n";
    let old = Bundled {
        skill: "no-longer-shipped".into(),
        name: name.into(),
        body: doc_of(GLOBAL, Kind::Skill, name, said.as_bytes()).unwrap(),
    };
    let mut ledger = room.ledger();
    ledger.take_tisty_skills(true);
    ledger.keep(room.session.paths.data()).unwrap();
    let gate = gated_with(&room.session, &ledger, || vec![old]);
    let placed = places::targets(&room.homes, &gate, &ledger);
    rounded(room.session.paths.data(), &mut ledger, &placed);
    let at = room.at(".claude/skills/no-longer-shipped/SKILL.md");
    assert!(at.is_file());

    let current: Vec<Bundled> = shipped().into_iter().take(1).collect();
    shipped_round(&room.session, &room.homes, &mut ledger, &current);

    assert!(!room.at(".claude/skills/no-longer-shipped").exists());
    assert!(!room.at(".agents/skills/no-longer-shipped").exists());
    assert_eq!(
        agents::read_kept(room.session.paths.data(), &at, 1).unwrap(),
        said.as_bytes()
    );
    assert!(room.at(".claude/skills/tisty/SKILL.md").is_file());
    assert!(room.at(".agents/skills/tisty/SKILL.md").is_file());
    assert!(!agents::shipped_copy(&room.ledger(), &at));
}

#[test]
fn when_no_copy_is_retired_the_placed_documents_are_never_read() {
    let room = room();
    room.written_by_an_earlier_release();
    let data = room.session.paths.data();
    let read = std::cell::Cell::new(false);

    let mut still_shipped = room.ledger();
    let everything: BTreeSet<String> = [
        "tisty",
        "tisty-catch-up",
        "consolidate",
        "next-agent",
        "tisty-plan",
    ]
    .map(String::from)
    .into();
    retired(
        data,
        &room.homes,
        &mut still_shipped,
        |_| {
            read.set(true);
            Vec::new()
        },
        &everything,
    );
    assert!(!read.get());

    for folder in [".claude/skills", ".agents/skills"] {
        for skill in ["consolidate", "next-agent", "tisty-plan"] {
            std::fs::remove_dir_all(room.at(&format!("{folder}/{skill}"))).unwrap();
        }
    }
    let mut gone = room.ledger();
    retired(
        data,
        &room.homes,
        &mut gone,
        |_| {
            read.set(true);
            Vec::new()
        },
        &kept_shipping(),
    );
    assert!(!read.get());
}
