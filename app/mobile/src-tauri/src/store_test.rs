// The rule of A12: what the desktop may write never asks for a phone the store has not let out.

const APPROVED: &str = include_str!("../../store-approved.toml");

fn approved() -> Option<String> {
    APPROVED.lines().find_map(|line| {
        let (key, said) = line.split_once('=')?;
        (key.trim() == "approved").then(|| said.trim().trim_matches('"').to_string())
    })
}

fn released(said: &str) -> (u64, u64, u64, bool) {
    tisty_core::released(said).unwrap_or_else(|| panic!("{said} is not a release"))
}

// Every reader the desktop can ask a store for, as the round itself counts them.
fn asked_for() -> [&'static str; 4] {
    [
        tisty_carrier::NEEDS,
        tisty_carrier::SEALS,
        tisty_carrier::TURNS,
        tisty_core::diary::SINCE,
    ]
}

// The crates say 0.1.0 until a release stamps them, so the file is checked only for its shape.
#[test]
fn the_approved_phone_is_named_in_the_file_as_a_release_or_left_empty() {
    let approved = approved().expect("store-approved.toml names `approved`");
    if !approved.is_empty() {
        released(&approved);
    }
}

#[test]
fn the_desktop_never_asks_for_a_newer_reader_than_the_phone_the_store_approved() {
    let approved = approved().unwrap_or_default();
    // Before the first phone is out no one is left behind; from then on the phone goes out first.
    if approved.is_empty() {
        return;
    }
    for asked in asked_for() {
        assert!(
            released(asked) <= released(&approved),
            "the desktop asks stores for {asked} but the store approved the phone at {approved}: \
             ship the phone first, then raise it"
        );
    }
}
