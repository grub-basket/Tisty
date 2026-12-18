use super::*;

#[test]
fn the_newest_minor_of_a_served_major_is_served() {
    assert_eq!(served("1.0.0"), Ok(Version::new(1, 0, 0)));
}

#[test]
fn a_patch_above_zero_is_served() {
    assert_eq!(served("1.0.7"), Ok(Version::new(1, 0, 7)));
}

#[test]
fn a_major_tisty_does_not_serve_is_refused() {
    assert_eq!(
        served("2.0.0"),
        Err(Refusal::ApiMajor(Version::new(2, 0, 0)))
    );
    assert_eq!(
        served("0.9.0"),
        Err(Refusal::ApiMajor(Version::new(0, 9, 0)))
    );
}

#[test]
fn a_minor_newer_than_tisty_knows_is_ahead() {
    assert_eq!(
        served("1.1.0"),
        Err(Refusal::ApiAhead(Version::new(1, 1, 0)))
    );
}

#[test]
fn anything_but_a_plain_semver_is_unreadable() {
    for said in ["1.0", "^1.0", "1.0.0-beta", "1.0.0+x", "", "one"] {
        assert_eq!(
            served(said),
            Err(Refusal::ApiUnreadable(said.to_owned())),
            "{said}"
        );
    }
}
