use super::*;

#[test]
fn a_look_counts_as_heard_only_when_the_store_or_the_catalog_answered() {
    assert!(!answered(&shop::Shelf::Silent, &update::Ahead::Unheard));
    assert!(answered(&shop::Shelf::Current, &update::Ahead::Unheard));
    assert!(answered(&shop::Shelf::Silent, &update::Ahead::Nothing));
    assert!(answered(
        &shop::Shelf::Queued,
        &update::Ahead::Is("1.50.0".into())
    ));
}

fn fresh() -> (tempfile::TempDir, tisty_core::config::Config) {
    let kept = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(kept.path().join("data"), kept.path().join("config"));
    let config = tisty_core::config::Config::load_or_init(&paths).unwrap();
    (kept, config)
}

fn accepted(published: Option<&str>, feeds: Option<Vec<String>>) -> update::Accepted {
    update::Accepted {
        said: String::new(),
        published: published.map(|at| at.parse().unwrap()),
        feeds,
    }
}

fn stamp(at: &str) -> Option<jiff::Timestamp> {
    Some(at.parse().unwrap())
}

#[test]
fn the_standing_is_read_from_what_the_config_remembers() {
    let (_kept, mut config) = fresh();
    assert_eq!(standing(&config), update::Standing::default());

    config.update_source = Some("https://own.example/u/".into());
    config.update_feeds = Some(vec!["https://a.example/u/".into()]);
    config.update_published = stamp("2026-06-01T00:00:00Z");

    assert_eq!(
        standing(&config),
        update::Standing {
            own: Some("https://own.example/u/".into()),
            announced: vec!["https://a.example/u/".into()],
            newest: stamp("2026-06-01T00:00:00Z"),
        }
    );
}

#[test]
fn an_undated_answer_moves_nothing() {
    let (_kept, mut config) = fresh();
    config.update_feeds = Some(vec!["https://a.example/u/".into()]);

    floor(&mut config, &accepted(None, Some(vec![])));

    assert_eq!(config.update_published, None);
    assert_eq!(
        config.update_feeds,
        Some(vec!["https://a.example/u/".into()])
    );
}

#[test]
fn a_dated_answer_moves_the_floor_forward_and_never_back() {
    let (_kept, mut config) = fresh();

    floor(&mut config, &accepted(Some("2026-06-01T00:00:00Z"), None));
    assert_eq!(config.update_published, stamp("2026-06-01T00:00:00Z"));

    floor(&mut config, &accepted(Some("2026-12-01T00:00:00Z"), None));
    assert_eq!(config.update_published, stamp("2026-12-01T00:00:00Z"));

    floor(
        &mut config,
        &accepted(
            Some("2026-03-01T00:00:00Z"),
            Some(vec!["https://x.example/".into()]),
        ),
    );
    assert_eq!(config.update_published, stamp("2026-12-01T00:00:00Z"));
    assert_eq!(
        config.update_feeds, None,
        "an older answer does not rewrite the feeds either"
    );
}

#[test]
fn the_announced_feeds_are_replaced_when_the_answer_names_them_and_kept_when_it_does_not() {
    let (_kept, mut config) = fresh();
    let first = Some(vec!["https://a.example/u/".to_string()]);

    floor(
        &mut config,
        &accepted(Some("2026-06-01T00:00:00Z"), first.clone()),
    );
    assert_eq!(config.update_feeds, first);

    floor(&mut config, &accepted(Some("2026-07-01T00:00:00Z"), None));
    assert_eq!(config.update_feeds, first, "no field, no change");

    let second = Some(vec!["https://b.example/u/".to_string()]);
    floor(
        &mut config,
        &accepted(Some("2026-07-01T00:00:00Z"), second.clone()),
    );
    assert_eq!(config.update_feeds, second, "an equal date still counts");
}

#[test]
fn an_empty_list_of_announced_feeds_clears_them() {
    let (_kept, mut config) = fresh();
    config.update_feeds = Some(vec!["https://a.example/u/".into()]);

    floor(
        &mut config,
        &accepted(Some("2026-06-01T00:00:00Z"), Some(vec![])),
    );

    assert_eq!(config.update_feeds, None);
}
