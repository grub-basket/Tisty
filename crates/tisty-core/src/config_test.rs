#[test]
fn the_same_machine_is_called_the_same_thing_on_every_machine_that_asks() {
    for (id, called) in [
        ("dev_a657da33", "carrasco 75"),
        ("dev_jtntzhbx", "acacia 1"),
        ("dev_ej8mf31b", "roble 60"),
    ] {
        assert_eq!(
            nicknamed(id),
            called,
            "dos maquinas dejarian de llamar igual a la misma"
        );
    }
}

#[test]
fn the_whole_dictionary_is_used_and_not_a_corner_of_it() {
    let said: std::collections::BTreeSet<String> = (0..60_000)
        .map(|n| nicknamed(&format!("dev_{n:08x}")))
        .collect();

    assert!(
        said.len() > 6_000,
        "solo {} nombres de los 6400 posibles",
        said.len()
    );
}

#[test]
fn a_handful_of_machines_can_be_told_apart_by_name_alone() {
    let mut twice = 0;
    for round in 0..500 {
        let names: std::collections::BTreeSet<String> = (0..5)
            .map(|n| nicknamed(&format!("dev_{round:04x}{n:04x}")))
            .collect();
        if names.len() < 5 {
            twice += 1;
        }
    }

    assert!(twice < 15, "{twice} de 500 flotas con dos nombres iguales");
}

#[test]
fn a_nickname_is_a_word_and_a_number_that_can_be_said_out_loud() {
    for n in 0..500 {
        let said = nicknamed(&format!("dev_{n:08x}"));
        let (word, number) = said.split_once(' ').expect("una palabra y un numero");
        assert!(TREES.contains(&word), "{word} no esta en el diccionario");
        let number: u16 = number.parse().expect("un numero");
        assert!((1..=100).contains(&number), "{number} fuera de rango");
        assert!(word.chars().all(|c| c.is_ascii_lowercase()));
    }
}

#[test]
fn the_nickname_never_carries_anything_of_the_identifier_it_came_from() {
    let said = nicknamed("dev_a657da33");

    assert!(!said.contains("a657"));
    assert!(!said.contains("da33"));
    assert!(!said.contains("dev"));
}
use super::*;

fn paths(tmp: &tempfile::TempDir) -> Paths {
    Paths::new(tmp.path().join("data"), tmp.path().join("config"))
}

#[test]
fn the_device_id_is_generated_once_and_reused() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);

    let first = Config::load_or_init(&p).unwrap();
    let second = Config::load_or_init(&p).unwrap();

    assert_eq!(first.device_id, second.device_id);
}

#[test]
fn the_guide_it_wrote_is_remembered_so_a_second_one_is_never_written() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);

    let mut first = Config::load_or_init(&p).unwrap();
    assert_eq!(first.guide, None, "no hay guia antes de escribirla");
    first.guide = Some("mac0-0001".into());
    first.save(&p).unwrap();

    let again = Config::load_or_init(&p).unwrap();

    assert_eq!(again.guide.as_deref(), Some("mac0-0001"));
}

#[test]
fn a_settings_file_written_before_the_guide_existed_still_reads() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);
    std::fs::create_dir_all(p.config()).unwrap();
    std::fs::write(p.config_file(), "device_id = \"dev_a3f10000\"\n").unwrap();

    let kept = Config::load(&p.config_file()).unwrap().unwrap();

    assert_eq!(kept.guide, None);
}

#[test]
fn a_machine_named_where_no_directory_can_be_is_said_once_a_session() {
    let _alone = crate::witness::ALONE
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);
    std::fs::create_dir_all(p.config()).unwrap();
    std::fs::write(
        p.config_file(),
        "device_id = \"Dev A\"
",
    )
    .unwrap();
    crate::witness::keeps(crate::witness::file(&p), false);

    for _ in 0..5 {
        Config::load(&p.config_file()).unwrap().unwrap();
    }
    let after_reads = std::fs::read_to_string(crate::witness::file(&p)).unwrap_or_default();

    for _ in 0..5 {
        Config::load_or_init(&p).unwrap();
    }
    let after_opening = std::fs::read_to_string(crate::witness::file(&p)).unwrap();
    crate::witness::stops();

    assert_eq!(
        after_reads.matches("travels nowhere").count(),
        0,
        "reading the settings is what a window refresh does, and it wrote a line each time"
    );
    assert_eq!(
        after_opening.matches("travels nowhere").count(),
        1,
        "the MCP server opens the settings once per request, and it said so each time"
    );
}

#[test]
fn two_installs_never_share_a_device_id() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();

    assert_ne!(
        Config::load_or_init(&paths(&a)).unwrap().device_id,
        Config::load_or_init(&paths(&b)).unwrap().device_id
    );
}

#[test]
fn the_config_file_is_written_outside_the_synced_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);
    Config::load_or_init(&p).unwrap();

    assert!(p.config_file().exists());
    assert!(!p.config_file().starts_with(p.data()));
}

#[test]
fn round_trips_through_toml() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);

    let mut config = Config::load_or_init(&p).unwrap();
    config.locale = Some("es".into());
    config.editor = Some("hx".into());
    config.save(&p).unwrap();

    assert_eq!(Config::load(&p.config_file()).unwrap().unwrap(), config);
}

#[test]
fn the_update_source_the_feeds_and_the_floor_survive_a_round_trip() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);

    let mut config = Config::load_or_init(&p).unwrap();
    config.update_look = Some(false);
    config.update_source = Some("https://own.example/update/".into());
    config.update_feeds = Some(vec![
        "https://a.example/u/".into(),
        "https://b.example/u/".into(),
    ]);
    config.update_published = Some("2026-12-01T00:00:00Z".parse().unwrap());
    config.save(&p).unwrap();

    assert_eq!(Config::load(&p.config_file()).unwrap().unwrap(), config);
}

#[test]
fn a_config_that_never_chose_an_update_source_writes_none_of_the_fields() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);

    Config::load_or_init(&p).unwrap().save(&p).unwrap();

    let written = std::fs::read_to_string(p.config_file()).unwrap();
    for key in [
        "update_look",
        "update_source",
        "update_feeds",
        "update_published",
    ] {
        assert!(!written.contains(key), "{key}: {written}");
    }
}

#[test]
fn a_missing_config_is_not_an_error() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(
        Config::load(&tmp.path().join("absent.toml"))
            .unwrap()
            .is_none()
    );
}
#[test]
fn a_table_valued_field_does_not_swallow_what_follows_it() {
    let config = Config {
        device_id: DeviceId("dev_a".into()),
        inst: None,
        agent_id: None,
        agent_vouched: None,
        called: None,
        candidates: None,
        auto_updates: None,
        auto_tried: None,
        update_look: None,
        update_source: None,
        update_feeds: None,
        update_published: None,
        locale: Some("es".into()),
        editor: None,
        opened_by: Some("0.1.0".into()),
        on_close: Some(Closing::Hide),
        theme: Some(Theme::Dark),
        backed_up_at: None,
        restored_at: None,
        shared_was: None,
        shared_was_later: None,
        sync: Some(Sync::Folder("G:/Mi unidad/Tisty".into())),
        synced_at: None,
        heard_at: None,
        quiet: None,
        plugins_community: None,
        checked_at: None,
        found_version: None,
        found_in_the_shop: Some(true),
        update_heard_at: None,
        attach_up_to: None,
        holds: None,
        guide: Some("mac0-0001".into()),
        sown: Some(true),
        here_since: Some(jiff::Timestamp::from_second(1_700_000_000).unwrap()),
        asked_for_a_star: Some(true),
        asked_to_wire: Some(true),
        asked_to_wake: Some(true),
        urgent: Some(true),
        calendar: Some(Calendar::OutlookWork),
        knock_heard: Some("2026-10-19T10:00:00Z".parse().unwrap()),
        door_chosen: Some(false),
        quick_keys: Some("Ctrl+Shift+T".into()),
        idea_keys: Some("Ctrl+Alt+I".into()),
        tags_read: Some(true),
        dressed: None,
        took_quietly: Some("a1b2".into()),
        phrase_confirmed: Some("4821 0937 5512 8806 3349".into()),
        key_handed: None,
        asks_open_task: Some(false),
        turn_hooks: Some(false),
        skill_use: None,
        relay: None,
        relay_wiped_by: None,
        history_days: Some(5),
        tips_seen: None,
        tip_shown_at: None,
        tips_ok: std::collections::BTreeMap::new(),
        homes: std::collections::BTreeMap::new(),
        rest: toml::Table::new(),
    };

    let written = toml::to_string_pretty(&config).unwrap();
    let read: Config = toml::from_str(&written).unwrap();
    assert_eq!(
        read, config,
        "round trip lost something:
{written}"
    );
}

#[test]
fn the_tips_seen_and_okd_survive_a_round_trip_with_what_follows_the_table() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);
    let mut config = Config::load_or_init(&p).unwrap();
    config.tips_seen = Some(vec!["palette".into(), "natural".into()]);
    config.tip_shown_at = Some("2026-11-20T10:00:00Z".parse().unwrap());
    config.tips_ok = std::collections::BTreeMap::from([
        (
            "earlier".to_string(),
            "2026-11-01T08:30:00Z".parse().unwrap(),
        ),
        (
            "skill-task".to_string(),
            "2026-11-10T09:15:00Z".parse().unwrap(),
        ),
    ]);
    config.history_days = Some(9);
    config.quick_keys = Some("Ctrl+Shift+T".into());
    config.save(&p).unwrap();

    let read = Config::load(&p.config_file()).unwrap().unwrap();
    let written = std::fs::read_to_string(p.config_file()).unwrap();

    assert_eq!(read, config, "{written}");
    assert_eq!(read.tips_ok.len(), 2);
    assert_eq!(
        read.tips_seen,
        Some(vec!["palette".to_string(), "natural".to_string()])
    );
    assert_eq!(read.tip_shown_at, config.tip_shown_at);
    assert_eq!(read.history_days, Some(9));
    assert!(
        written.find("[tips_ok]").unwrap() > written.find("history_days").unwrap(),
        "{written}"
    );
}

#[test]
fn a_config_without_tips_reads_back_with_none_of_them() {
    let before: Config = toml::from_str(r#"device_id = "dev_a""#).unwrap();

    assert_eq!(before.tips_seen, None);
    assert_eq!(before.tip_shown_at, None);
    assert!(before.tips_ok.is_empty());

    let written = toml::to_string_pretty(&before).unwrap();
    assert!(!written.contains("tips"), "{written}");
    assert!(!written.contains("tip_shown_at"), "{written}");
}

/// A file from before the choice existed follows the computer, and the word in the file
/// is the one settings shows, so a hand edit reads back.
#[test]
fn the_look_follows_the_computer_until_one_is_chosen() {
    let before: Config = toml::from_str(r#"device_id = "dev_a""#).unwrap();
    assert_eq!(before.theme, None);

    let chosen: Config = toml::from_str("device_id = \"dev_a\"\ntheme = \"light\"").unwrap();
    assert_eq!(chosen.theme, Some(Theme::Light));
    assert_eq!("dark".parse(), Ok(Theme::Dark));
    assert_eq!("system".parse::<Theme>(), Err(()));

    let written = toml::to_string_pretty(&chosen).unwrap();
    assert!(written.contains("theme = \"light\""), "{written}");
}

fn bare() -> Config {
    Config {
        device_id: DeviceId(new_device_id()),
        inst: None,
        agent_id: None,
        agent_vouched: None,
        called: None,
        candidates: None,
        auto_updates: None,
        auto_tried: None,
        update_look: None,
        update_source: None,
        update_feeds: None,
        update_published: None,
        sown: None,
        locale: None,
        editor: None,
        quiet: None,
        plugins_community: None,
        checked_at: None,
        found_version: None,
        found_in_the_shop: None,
        update_heard_at: None,
        attach_up_to: None,
        holds: None,
        opened_by: None,
        on_close: None,
        theme: None,
        backed_up_at: None,
        restored_at: None,
        shared_was: None,
        shared_was_later: None,
        sync: None,
        synced_at: None,
        heard_at: None,
        guide: None,
        here_since: None,
        asked_for_a_star: None,
        asked_to_wire: None,
        asked_to_wake: None,
        urgent: None,
        calendar: None,
        knock_heard: None,
        door_chosen: None,
        quick_keys: None,
        idea_keys: None,
        tags_read: None,
        dressed: None,
        took_quietly: None,
        phrase_confirmed: None,
        key_handed: None,
        asks_open_task: None,
        turn_hooks: None,
        skill_use: None,
        relay: None,
        relay_wiped_by: None,
        history_days: None,
        tips_seen: None,
        tip_shown_at: None,
        tips_ok: std::collections::BTreeMap::new(),
        homes: std::collections::BTreeMap::new(),
        rest: toml::Table::new(),
    }
}

mod ceilings {
    use super::*;

    #[test]
    fn a_task_holds_what_a_document_does_whatever_an_older_setting_asked_for() {
        let mut config = bare();
        config.attach_up_to = Some(5 * 1024 * 1024);

        assert_eq!(config.copies_up_to(), 650 * 1024 * 1024);
    }

    #[test]
    fn a_machine_starting_today_takes_the_same_fixed_ceiling() {
        let room = tempfile::tempdir().unwrap();
        let paths = Paths::new(room.path().join("data"), room.path().join("config"));

        let made = Config::load_or_init(&paths).unwrap();

        assert_eq!(made.copies_up_to(), crate::attach::COPIED_IN_DOC);
    }
}

mod sharing {
    use super::*;

    #[test]
    fn a_store_shares_only_where_a_folder_was_chosen() {
        let mut config = bare();
        assert!(!config.shares(), "nothing was chosen");

        config.sync = Some(Sync::Local);
        assert!(!config.shares(), "staying local is not sharing");

        config.sync = Some(Sync::Folder(std::path::PathBuf::from("G:/Drive/tisty")));
        assert!(config.shares());
    }
}

#[test]
fn one_run_of_an_older_build_does_not_erase_what_a_later_one_wrote() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);
    std::fs::create_dir_all(p.config()).unwrap();
    std::fs::write(
        p.config_file(),
        "device_id = \"dev_a\"
what_a_later_build_knows = 7
",
    )
    .unwrap();

    let mut read = Config::load(&p.config_file()).unwrap().unwrap();
    read.locale = Some("es".into());
    read.save(&p).unwrap();

    let again = std::fs::read_to_string(p.config_file()).unwrap();
    assert!(
        again.contains("what_a_later_build_knows = 7"),
        "opening an older build took a setting it did not know with it:
{again}"
    );
    assert!(again.contains("locale = \"es\""), "{again}");
}

#[test]
fn a_way_of_syncing_this_build_does_not_know_neither_stops_it_nor_is_thrown_away() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);
    std::fs::create_dir_all(p.config()).unwrap();
    std::fs::write(
        p.config_file(),
        "device_id = \"dev_a\"

[sync]
how = \"cloud\"
at = \"https://somewhere\"
",
    )
    .unwrap();

    let read = Config::load(&p.config_file())
        .expect("a way of syncing it does not know stopped it opening")
        .unwrap();

    assert!(!read.shares(), "it read an unknown way as a folder");
    read.save(&p).unwrap();

    let again = std::fs::read_to_string(p.config_file()).unwrap();
    assert!(
        again.contains("cloud") && again.contains("https://somewhere"),
        "the way this machine was set to sync was thrown away:
{again}"
    );
}

#[test]
fn a_way_of_syncing_it_does_know_and_cannot_make_sense_of_is_said_out_loud() {
    let said = ["device_id = \"dev_a\"", "[sync]", "how = \"folder\""].join("\n");
    let broken = toml::from_str::<Config>(&said);

    assert!(
        broken.is_err(),
        "a folder to sync with and no folder named read as a way this build never heard of, which turns syncing off without a word"
    );
}

#[test]
fn a_key_this_build_cannot_name_survives_a_sync_folder_being_set() {
    let tmp = tempfile::tempdir().unwrap();
    let p = paths(&tmp);
    std::fs::create_dir_all(p.config()).unwrap();
    let said = [
        "device_id = \"dev_a\"",
        "what_a_later_build_knows = 7",
        "and_a_word = \"kept\"",
        "[sync]",
        "how = \"folder\"",
        "at = \"G:/Mi unidad/Tisty\"",
    ]
    .join(
        "
",
    );
    std::fs::write(p.config_file(), &said).unwrap();

    let read = Config::load(&p.config_file()).unwrap().unwrap();
    assert!(
        read.shares(),
        "the folder it was set to sync with was lost on the way in"
    );
    read.save(&p).unwrap();

    let again = std::fs::read_to_string(p.config_file()).unwrap();
    let back = Config::load(&p.config_file())
        .expect("what it wrote itself it can no longer read")
        .unwrap();

    assert_eq!(
        back.rest
            .get("what_a_later_build_knows")
            .and_then(toml::Value::as_integer),
        Some(7),
        "a key of a later build ended up somewhere else:
{again}"
    );
    assert_eq!(
        back.rest.get("and_a_word").and_then(toml::Value::as_str),
        Some("kept"),
        "{again}"
    );
    assert!(
        back.shares(),
        "the folder to sync with did not survive:
{again}"
    );
}

fn later() -> toml::Value {
    toml::from_str("how = \"nube\"\nat = { cuenta = \"yo\" }").unwrap()
}

#[test]
fn a_folder_places_itself_and_a_way_nobody_here_reads_does_not() {
    let folder = Sync::folder("G:/Mi unidad/compartida");

    assert_eq!(folder.place(), Some(Path::new("G:/Mi unidad/compartida")));
    assert!(folder.shares());
    assert_eq!(folder.leaving(), Leaving::Place);
    for nobody in [Sync::alone(), Sync::Unknown(later())] {
        assert_eq!(nobody.place(), None);
        assert!(
            !nobody.shares(),
            "a way this build cannot read offered its settings"
        );
    }
    assert_eq!(Sync::alone().leaving(), Leaving::Free);
    assert_eq!(Sync::Unknown(later()).leaving(), Leaving::Later);
}

#[test]
fn only_a_folder_makes_the_holds_setting_count() {
    let mut config = Config::load_or_init(&paths(&tempfile::tempdir().unwrap())).unwrap();
    config.holds = Some(Holds::Mine);

    for sync in [None, Some(Sync::alone()), Some(Sync::Unknown(later()))] {
        config.sync = sync;
        assert_eq!(config.holds(), Holds::Everywhere);
        assert!(!config.shares());
    }
    config.sync = Some(Sync::folder("compartida"));
    assert_eq!(config.holds(), Holds::Mine);
    assert!(config.shares());
}

#[test]
fn a_way_put_away_by_a_restore_is_read_from_the_old_key_or_the_new_one() {
    let mut config = Config::load_or_init(&paths(&tempfile::tempdir().unwrap())).unwrap();
    assert_eq!(config.once_shared(), None);

    config.remember_shared(Some(Was::Folder("G:/compartida".into())));
    assert_eq!(
        config.once_shared(),
        Some(Was::Folder("G:/compartida".into()))
    );
    assert_eq!(config.shared_was_later, None);

    config.remember_shared(Some(Was::Later(later())));
    assert_eq!(config.once_shared(), Some(Was::Later(later())));
    assert_eq!(config.shared_was, None);

    config.remember_shared(None);
    assert_eq!(config.once_shared(), None);
}

#[test]
fn a_file_from_before_the_later_key_reads_and_writes_back_the_same() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let mut config = Config::load_or_init(&paths).unwrap();
    config.remember_shared(Some(Was::Folder("G:/compartida".into())));
    config.save(&paths).unwrap();

    let written: toml::Table = std::fs::read_to_string(paths.config_file())
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(
        written.get("shared_was").and_then(toml::Value::as_str),
        Some("G:/compartida")
    );
    assert!(!written.contains_key("shared_was_later"));

    let read = Config::load(&paths.config_file()).unwrap().unwrap();
    assert_eq!(
        read.once_shared(),
        Some(Was::Folder("G:/compartida".into()))
    );
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Before {
    device_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shared_was: Option<std::path::PathBuf>,
    #[serde(flatten)]
    rest: toml::Table,
}

#[test]
fn a_later_way_survives_a_trip_through_the_file_in_both_places() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let mut config = Config::load_or_init(&paths).unwrap();
    config.sync = Some(Sync::Unknown(later()));
    config.remember_shared(Some(Was::Later(later())));
    config
        .rest
        .insert("a_scalar_of_a_newer_build".into(), 7.into());
    config
        .rest
        .insert("a_table_of_a_newer_build".into(), later());
    config.save(&paths).unwrap();

    let said = std::fs::read_to_string(paths.config_file()).unwrap();
    let read = Config::load(&paths.config_file()).unwrap().unwrap();

    assert_eq!(read.sync, Some(Sync::Unknown(later())), "{said}");
    assert_eq!(read.once_shared(), Some(Was::Later(later())), "{said}");
    assert_eq!(
        read.rest
            .get("a_scalar_of_a_newer_build")
            .and_then(toml::Value::as_integer),
        Some(7),
        "a key of a newer build did not survive the file: {said}"
    );
    assert_eq!(
        read.rest.get("a_table_of_a_newer_build"),
        Some(&later()),
        "{said}"
    );
}

#[test]
fn a_build_from_before_the_later_key_keeps_it_and_the_way_it_puts_away() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let mut config = Config::load_or_init(&paths).unwrap();
    config.sync = Some(Sync::Unknown(later()));
    config.remember_shared(Some(Was::Later(later())));
    config.save(&paths).unwrap();
    let said = std::fs::read_to_string(paths.config_file()).unwrap();

    let before: Before = toml::from_str(&said).unwrap_or_else(|why| {
        panic!("a build from before the key cannot read the file: {why}\n{said}")
    });
    assert_eq!(before.shared_was, None, "{said}");
    assert!(before.rest.contains_key("shared_was_later"), "{said}");
    std::fs::write(paths.config_file(), toml::to_string(&before).unwrap()).unwrap();

    let back = Config::load(&paths.config_file()).unwrap().unwrap();
    assert_eq!(back.sync, Some(Sync::Unknown(later())));
    assert_eq!(back.once_shared(), Some(Was::Later(later())));
}

#[test]
fn a_folder_with_more_than_a_folder_in_it_is_kept_whole_as_a_way_nobody_here_reads() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    std::fs::create_dir_all(paths.config_file().parent().unwrap()).unwrap();
    std::fs::write(
        paths.config_file(),
        "device_id = \"dev_a\"\n\n[sync]\nhow = \"folder\"\nat = \"G:/compartida\"\nmirror = \"G:/espejo\"\n",
    )
    .unwrap();

    let read = Config::load(&paths.config_file()).unwrap().unwrap();

    assert_eq!(read.sync.as_ref().map(Sync::leaving), Some(Leaving::Later));
    assert!(!read.shares());
    read.save(&paths).unwrap();
    let written: toml::Table = std::fs::read_to_string(paths.config_file())
        .unwrap()
        .parse()
        .unwrap();
    let mirror = written
        .get("sync")
        .and_then(|sync| sync.get("mirror"))
        .and_then(toml::Value::as_str);
    assert_eq!(mirror, Some("G:/espejo"));
}

#[test]
fn a_plain_folder_is_still_a_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    std::fs::create_dir_all(paths.config_file().parent().unwrap()).unwrap();
    std::fs::write(
        paths.config_file(),
        "device_id = \"dev_a\"\n\n[sync]\nhow = \"folder\"\nat = \"G:/compartida\"\n",
    )
    .unwrap();

    let read = Config::load(&paths.config_file()).unwrap().unwrap();

    assert_eq!(read.sync, Some(Sync::folder("G:/compartida")));
}

#[test]
fn a_way_put_away_is_forgotten_once_another_restore_happened_without_knowing_it() {
    let mut config = Config::load_or_init(&paths(&tempfile::tempdir().unwrap())).unwrap();
    config.restored_at = Some("2026-10-01T10:00:00Z".parse().unwrap());
    config.remember_shared(Some(Was::Later(later())));
    assert_eq!(config.once_shared(), Some(Was::Later(later())));

    config.restored_at = Some("2026-10-05T10:00:00Z".parse().unwrap());

    assert_eq!(
        config.once_shared(),
        None,
        "a build that restored later and did not know the key left a stale memory standing"
    );
}

#[test]
fn a_way_put_away_keeps_the_stamp_of_the_restore_that_wrote_it_through_the_file() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let mut config = Config::load_or_init(&paths).unwrap();
    config.restored_at = Some("2026-10-01T10:00:00Z".parse().unwrap());
    config.remember_shared(Some(Was::Later(later())));
    config.save(&paths).unwrap();

    let read = Config::load(&paths.config_file()).unwrap().unwrap();

    assert_eq!(read.once_shared(), Some(Was::Later(later())));
    assert_eq!(
        read.shared_was_later.and_then(|put| put.restored_at),
        read.restored_at
    );
}

#[test]
fn a_file_written_by_hand_before_the_later_key_existed_still_reads() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    std::fs::create_dir_all(paths.config_file().parent().unwrap()).unwrap();
    std::fs::write(
        paths.config_file(),
        "device_id = \"dev_a\"\nshared_was = \"G:/compartida\"\n\n[sync]\nhow = \"folder\"\nat = \"G:/otra\"\n",
    )
    .unwrap();

    let read = Config::load(&paths.config_file()).unwrap().unwrap();

    assert_eq!(
        read.once_shared(),
        Some(Was::Folder("G:/compartida".into()))
    );
    assert_eq!(read.sync, Some(Sync::folder("G:/otra")));
    assert_eq!(read.shared_was_later, None);
}

fn drive_of_ana() -> CloudAt {
    CloudAt {
        provider: "google".into(),
        account: "0123".into(),
        email: "ana@example.com".into(),
    }
}

#[test]
fn a_cloud_survives_the_file_is_no_place_and_leaves_only_by_a_move() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let mut config = Config::load_or_init(&paths).unwrap();
    config.holds = Some(Holds::Mine);
    config.sync = Some(Sync::cloud(drive_of_ana()));
    config.save(&paths).unwrap();

    let said = std::fs::read_to_string(paths.config_file()).unwrap();
    let read = Config::load(&paths.config_file()).unwrap().unwrap();

    assert_eq!(read.sync, Some(Sync::cloud(drive_of_ana())), "{said}");
    assert!(said.contains("how = \"cloud\""), "{said}");
    let cloud = read.sync.unwrap();
    assert_eq!(cloud.place(), None);
    assert!(!cloud.shares());
    assert_eq!(cloud.leaving(), Leaving::Cloud);
    assert_eq!(
        read.holds,
        Some(Holds::Mine),
        "the setting itself is kept for a folder chosen later"
    );
    config.sync = Some(cloud);
    assert_eq!(
        config.holds(),
        Holds::Everywhere,
        "with the cloud every attachment stays here"
    );
}

#[test]
fn a_cloud_named_more_or_less_than_this_build_writes_is_kept_whole() {
    let more: toml::Value = toml::from_str(
        "how = \"cloud\"\nat = { provider = \"google\", account = \"0123\", email = \"a@b.c\", folder = \"x\" }",
    )
    .unwrap();
    let short: toml::Value =
        toml::from_str("how = \"cloud\"\nat = { provider = \"google\" }").unwrap();

    assert_eq!(
        more.clone().try_into::<Sync>().unwrap(),
        Sync::Unknown(more)
    );
    assert_eq!(
        short.clone().try_into::<Sync>().unwrap(),
        Sync::Unknown(short)
    );
}

#[test]
fn a_cloud_put_away_by_a_restore_comes_back_as_the_cloud_it_was() {
    let mut config = Config::load_or_init(&paths(&tempfile::tempdir().unwrap())).unwrap();

    config.remember_shared(Some(Was::Cloud(drive_of_ana())));

    assert_eq!(config.once_shared(), Some(Was::Cloud(drive_of_ana())));
    assert_eq!(config.shared_was, None);
}

#[test]
fn a_moved_word_names_google_as_1_30_reads_it_and_a_later_cloud_as_a_folder_named_after_it() {
    let at = |provider: &str| CloudAt {
        provider: provider.into(),
        account: "1".into(),
        email: "ana@example.com".into(),
    };

    assert_eq!(at(GOOGLE).word(), "cloud:ana@example.com");
    assert_eq!(at(ONEDRIVE).word(), "folder:OneDrive · ana@example.com");
    assert_eq!(
        bound(&at(GOOGLE).word()),
        Bound::Cloud {
            provider: GOOGLE,
            email: "ana@example.com"
        }
    );
    assert_eq!(
        bound(&at(ONEDRIVE).word()),
        Bound::Cloud {
            provider: ONEDRIVE,
            email: "ana@example.com"
        }
    );
    assert_eq!(bound("folder:Shared"), Bound::Folder("Shared"));
    assert_eq!(
        bound("folder:OneDrive · old notes"),
        Bound::Folder("OneDrive · old notes")
    );
    assert_eq!(bound("alone"), Bound::Alone);
    assert_eq!(at(ONEDRIVE).shown(), "OneDrive");
}

#[test]
fn a_webdav_server_is_told_as_a_folder_named_after_it_with_its_user_and_host() {
    let at = CloudAt {
        provider: WEBDAV.into(),
        account: "https://mario@cloud.example.com/remote.php/dav/files/mario/Tisty/".into(),
        email: "mario@cloud.example.com".into(),
    };

    assert_eq!(at.shown(), "WebDAV");
    assert_eq!(at.word(), "folder:WebDAV · mario@cloud.example.com");
    assert_eq!(
        bound(&at.word()),
        Bound::Cloud {
            provider: WEBDAV,
            email: "mario@cloud.example.com"
        }
    );
}

#[test]
fn a_later_cloud_whose_account_has_no_address_still_reads_as_that_cloud() {
    let at = |email: &str| CloudAt {
        provider: ONEDRIVE.into(),
        account: "1".into(),
        email: email.into(),
    };

    for email in ["", "+56 9 1234 5678"] {
        assert_eq!(at(email).word(), "folder:OneDrive · ");
        assert_eq!(
            bound(&at(email).word()),
            Bound::Cloud {
                provider: ONEDRIVE,
                email: ""
            }
        );
    }
}

#[test]
fn turn_hooks_stay_on_unless_the_person_turned_them_off_by_the_name_the_hook_reads() {
    assert!(bare().turn_hooks());
    let off: Config = toml::from_str(
        "device_id = \"dev_a\"
turn_hooks = false",
    )
    .unwrap();
    assert!(!off.turn_hooks());
    let written = toml::to_string_pretty(&off).unwrap();
    assert!(written.contains("turn_hooks = false"), "{written}");
}

#[test]
fn skill_use_stays_on_unless_the_person_turned_it_off_and_only_off_is_written() {
    assert!(bare().skill_use());
    let on: Config = toml::from_str(
        "device_id = \"dev_a\"
skill_use = true",
    )
    .unwrap();
    assert!(on.skill_use());
    assert!(
        !toml::to_string_pretty(&bare())
            .unwrap()
            .contains("skill_use")
    );

    let off: Config = toml::from_str(
        "device_id = \"dev_a\"
skill_use = false",
    )
    .unwrap();
    assert!(!off.skill_use());
    let written = toml::to_string_pretty(&off).unwrap();
    assert!(written.contains("skill_use = false"), "{written}");
    assert!(!written.contains("turn_hooks"), "{written}");
}
