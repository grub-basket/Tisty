use super::*;

#[test]
fn a_while_ago_is_said_in_the_largest_whole_unit() {
    let now = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    let back = |seconds: i64| jiff::Timestamp::from_second(1_700_000_000 - seconds).unwrap();
    assert_eq!(ago(back(30), now), "less than a minute ago");
    assert_eq!(ago(back(60), now), "1 minute ago");
    assert_eq!(ago(back(25 * 60), now), "25 minutes ago");
    assert_eq!(ago(back(3600), now), "1 hour ago");
    assert_eq!(ago(back(3 * 3600), now), "3 hours ago");
    assert_eq!(ago(back(86_400), now), "1 day ago");
    assert_eq!(ago(back(2 * 86_400), now), "2 days ago");
    assert_eq!(ago(back(-600), now), "less than a minute ago");
}

#[test]
fn a_lead_idles_at_sixty_minutes_and_not_a_second_before() {
    let now = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    let lead = |minutes: i64, seconds: i64| Lead {
        seat: "0123456789abcdef".into(),
        parent: None,
        at: jiff::Timestamp::from_second(1_700_000_000 - minutes * 60 - seconds).unwrap(),
    };
    assert!(!idle(&lead(59, 59), now));
    assert!(idle(&lead(60, 0), now));
    assert!(idle(&lead(61, 0), now));
    assert!(!idle(&lead(0, 0), now));
}
