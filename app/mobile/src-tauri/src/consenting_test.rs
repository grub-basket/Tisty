use super::*;

const NOW: Duration = Duration::ZERO;

#[test]
fn only_the_link_this_sign_in_names_ends_the_wait() {
    let dropping = AtomicBool::new(false);
    let mut links = vec![Some("ours".to_string()), None, Some("stale".to_string())];
    let code = handed_back(
        &dropping,
        || Ok(links.pop().flatten()),
        |link| (link == "ours").then(|| Ok("code".to_string())),
        Duration::from_secs(5),
        NOW,
    );
    assert_eq!(code.unwrap(), "code");
}

#[test]
fn a_cancel_lets_go_of_the_wait() {
    let consenting = Consenting::default();
    let dropping = consenting.waits();
    consenting.let_go();
    let ended = handed_back(
        &dropping,
        || Ok(None),
        |_| None,
        Duration::from_secs(5),
        NOW,
    );
    assert_eq!(ended.unwrap_err(), DROPPED);
}

fn handed_ours(link: &str) -> Option<Result<String, Hitch>> {
    match link {
        "ours" => Some(Ok("code".to_string())),
        "denied" => Some(Err(Hitch::Lost)),
        "broke" => Some(Err(Hitch::Broke("no".to_string()))),
        _ => None,
    }
}

#[test]
fn saying_no_in_the_browser_is_told_apart_from_a_sign_in_that_broke() {
    let dropping = AtomicBool::new(false);
    let denied = handed_back(
        &dropping,
        || Ok(Some("denied".to_string())),
        handed_ours,
        Duration::from_secs(5),
        NOW,
    );
    assert_eq!(denied.unwrap_err(), DENIED);
    let broke = handed_back(
        &dropping,
        || Ok(Some("broke".to_string())),
        handed_ours,
        Duration::from_secs(5),
        NOW,
    );
    assert_eq!(broke.unwrap_err(), format!("{FAILED}: broke"));
}

#[test]
fn a_browser_that_never_answers_ends_the_wait_with_no_answer() {
    let dropping = AtomicBool::new(false);
    let ended = handed_back(
        &dropping,
        || Ok(Some("unrelated".to_string())),
        handed_ours,
        Duration::from_millis(1),
        Duration::from_millis(1),
    );
    assert_eq!(ended.unwrap_err(), NO_ANSWER);
}

#[test]
fn an_error_reading_the_returned_link_ends_the_wait_with_that_error() {
    let dropping = AtomicBool::new(false);
    let ended = handed_back(
        &dropping,
        || Err("the intent was lost".to_string()),
        handed_ours,
        Duration::from_secs(5),
        NOW,
    );
    assert_eq!(ended.unwrap_err(), "the intent was lost");
}

#[test]
fn a_newer_wait_lets_go_of_the_older_one() {
    let consenting = Consenting::default();
    let older = consenting.waits();
    let newer = consenting.waits();
    assert!(older.load(Ordering::Relaxed));
    assert!(!newer.load(Ordering::Relaxed));
    consenting.let_go();
    assert!(newer.load(Ordering::Relaxed));
}

#[test]
fn an_older_wait_finishing_does_not_clear_the_newer_one() {
    let consenting = Consenting::default();
    let older = consenting.waits();
    let newer = consenting.waits();

    consenting.done_with(&older);
    consenting.let_go();

    assert!(newer.load(Ordering::Relaxed), "the newer wait was cleared");
}

#[test]
fn a_wait_that_finishes_leaves_nothing_for_a_cancel_to_drop() {
    let consenting = Consenting::default();
    let only = consenting.waits();

    consenting.done_with(&only);
    consenting.let_go();

    assert!(!only.load(Ordering::Relaxed));
}

struct Hands(Option<String>);

impl Renew for Hands {
    fn renew(&self, refresh: &str) -> Result<tisty_carrier::Renewed, Hitch> {
        assert_eq!(refresh, "first");
        Ok(tisty_carrier::Renewed {
            access: "access".to_string(),
            lasts: Duration::from_secs(3600),
            refresh: self.0.clone(),
        })
    }
}

#[test]
fn the_refresh_a_renew_hands_back_while_learning_the_account_is_what_is_kept() {
    let aside = tempfile::tempdir().unwrap();
    let signed = learned(
        ONEDRIVE,
        "first",
        Arc::new(Hands(Some("second".to_string()))),
        aside.path(),
        |tokens| {
            assert_eq!(tokens.access().unwrap(), "access");
            Ok(("account-1".to_string(), "ana@example.org".to_string()))
        },
    )
    .unwrap();

    assert_eq!(signed.at.provider, ONEDRIVE);
    assert_eq!(signed.at.account, "account-1");
    assert_eq!(signed.at.email, "ana@example.org");
    let kept = signed.held.read(reaching::KEPT_AS).unwrap();
    assert_eq!(kept.as_deref(), Some("second"));
}

#[test]
fn a_renew_that_hands_no_new_refresh_leaves_the_first_one_kept() {
    let aside = tempfile::tempdir().unwrap();
    let signed = learned(
        ONEDRIVE,
        "first",
        Arc::new(Hands(None)),
        aside.path(),
        |tokens| {
            tokens.access()?;
            Ok(("a".to_string(), "e".to_string()))
        },
    )
    .unwrap();

    let kept = signed.held.read(reaching::KEPT_AS).unwrap();
    assert_eq!(kept.as_deref(), Some("first"));
}

#[test]
fn an_error_asking_whose_account_it_is_maps_through_refused() {
    let aside = tempfile::tempdir().unwrap();
    let lost = learned(
        ONEDRIVE,
        "first",
        Arc::new(Hands(None)),
        aside.path(),
        |_| Err(Hitch::Lost),
    );
    assert_eq!(lost.unwrap_err(), DENIED);
    let broke = learned(
        ONEDRIVE,
        "first",
        Arc::new(Hands(None)),
        aside.path(),
        |_| Err(Hitch::Broke("x".to_string())),
    );
    assert_eq!(broke.unwrap_err(), format!("{FAILED}: broke"));
}

#[test]
fn a_page_closed_without_an_answer_ends_the_wait_as_closed() {
    let dropping = AtomicBool::new(false);
    let ended = handed_back(
        &dropping,
        || Err(CLOSED.to_string()),
        |_| None,
        Duration::from_secs(5),
        NOW,
    );
    assert_eq!(ended.unwrap_err(), CLOSED);
}

#[test]
fn a_build_google_does_not_know_is_told_as_not_offered() {
    let said = refused(Hitch::Missing(crate::platform::NOT_OFFERED.into()));
    assert_eq!(said, NOT_OFFERED);
    assert!(refused(Hitch::Missing("else".into())).starts_with(FAILED));
}

#[test]
fn a_phone_without_play_services_is_told_so_for_google_drive_alone() {
    assert_eq!(
        refused(Hitch::Missing(crate::platform::NO_SERVICES.into())),
        NO_SERVICES
    );
    // Off a phone there are no Play services, which only Google Drive needs.
    assert!(!ready(GOOGLE));
    assert!(ready(ONEDRIVE));
    assert!(ready(WEBDAV));
}
