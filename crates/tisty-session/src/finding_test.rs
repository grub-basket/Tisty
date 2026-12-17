use tisty_core::Paths;

use super::*;

fn paths_in(room: &tempfile::TempDir) -> Paths {
    Paths::new(room.path().join("data"), room.path().join("config"))
}

fn state_keeping(reference: &str, bytes: u64) -> tisty_core::State {
    let mut state = tisty_core::State::default();
    let key = tisty_core::attach::canonical(reference).unwrap();
    state.kept.insert(key, ("abc123".to_string(), bytes));
    state
}

fn a_cloud(room: &tempfile::TempDir) -> (tisty_carrier::Shared, tisty_carrier::Here) {
    let data = room.path().join("data");
    (
        std::sync::Arc::new(tisty_carrier::Cloud::over(
            std::sync::Arc::new(Nowhere),
            room.path().join("cloud"),
        )),
        tisty_carrier::Here {
            data,
            aside: room.path().join("cache"),
            device: "dev_a".into(),
        },
    )
}

struct Nowhere;

impl tisty_carrier::Remote for Nowhere {
    fn limits(&self) -> tisty_carrier::Limits {
        unreachable!()
    }
    fn list(&self, _: &str) -> Result<Vec<tisty_carrier::Seen>, tisty_carrier::Hitch> {
        unreachable!()
    }
    fn fetch(
        &self,
        _: &str,
        _: u64,
        _: &mut dyn std::io::Write,
    ) -> Result<tisty_carrier::Seen, tisty_carrier::Hitch> {
        unreachable!()
    }
    fn put(
        &self,
        _: &str,
        _: &std::path::Path,
        _: tisty_carrier::Expect,
    ) -> Result<tisty_carrier::Seen, tisty_carrier::Hitch> {
        unreachable!()
    }
    fn delete(&self, _: &str, _: Option<&str>) -> Result<(), tisty_carrier::Hitch> {
        unreachable!()
    }
    fn hash_of(&self, _: &std::path::Path) -> std::io::Result<String> {
        unreachable!()
    }
}

const REFERENCE: &str = "attachments/foto-0123456789.png";

#[test]
fn the_weight_is_known_with_a_cloud_and_a_logged_attachment() {
    let room = tempfile::tempdir().unwrap();
    let state = state_keeping(REFERENCE, 4_096);

    let at = Where::looking(
        &paths_in(&room),
        &state,
        None,
        Some(a_cloud(&room)),
        REFERENCE,
    );

    assert_eq!(at.weight, Some(4_096));
    assert_eq!(at.avowed.as_deref(), Some("abc123"));
}

#[test]
fn the_weight_is_unknown_without_a_cloud_even_when_the_log_keeps_the_attachment() {
    let room = tempfile::tempdir().unwrap();
    let state = state_keeping(REFERENCE, 4_096);

    let at = Where::looking(&paths_in(&room), &state, None, None, REFERENCE);

    assert_eq!(at.weight, None);
    assert_eq!(at.avowed.as_deref(), Some("abc123"));
}

#[test]
fn the_weight_is_unknown_when_the_log_does_not_keep_the_attachment() {
    let room = tempfile::tempdir().unwrap();

    let at = Where::looking(
        &paths_in(&room),
        &tisty_core::State::default(),
        None,
        Some(a_cloud(&room)),
        REFERENCE,
    );

    assert_eq!(at.weight, None);
    assert_eq!(at.avowed, None);
}

#[test]
fn a_reference_with_a_page_or_a_moment_is_looked_up_by_the_attachment_alone() {
    let room = tempfile::tempdir().unwrap();
    let state = state_keeping(REFERENCE, 7);

    let at = Where::looking(
        &paths_in(&room),
        &state,
        None,
        Some(a_cloud(&room)),
        &format!("{REFERENCE}#page=3"),
    );

    assert_eq!(at.weight, Some(7));
}
