use super::*;
use crate::loopback::challenge_of;

const BACK: &str = "dev.example.app://auth";

fn begun() -> Handed {
    Handed::begin(
        "Someone",
        "https://example.com/authorize",
        BACK,
        "client",
        "scope",
        &[],
    )
    .unwrap()
}

fn said(url: &str, name: &str) -> Option<String> {
    let query = url.split_once('?')?.1;
    url::form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

#[test]
fn the_page_carries_the_redirect_a_fresh_state_and_the_verifiers_challenge() {
    let handed = begun();
    assert_eq!(said(&handed.url, "redirect_uri").as_deref(), Some(BACK));
    assert_eq!(
        said(&handed.url, "code_challenge_method").as_deref(),
        Some("S256")
    );
    assert_eq!(
        said(&handed.url, "code_challenge"),
        Some(challenge_of(&handed.verifier))
    );
    assert_ne!(said(&handed.url, "state"), said(&begun().url, "state"));
}

#[test]
fn only_this_sign_ins_own_state_at_this_address_gives_its_code() {
    let handed = begun();
    let state = said(&handed.url, "state").unwrap();
    let heard = handed.heard(&format!("{BACK}?code=abc&state={state}"));
    assert_eq!(heard.unwrap().unwrap(), "abc");
    assert!(
        handed
            .heard(&format!("{BACK}?code=abc&state=other"))
            .is_none()
    );
    assert!(handed.heard(&format!("{BACK}?code=abc")).is_none());
    assert!(
        handed
            .heard(&format!("dev.example.other://auth?code=abc&state={state}"))
            .is_none()
    );
    assert!(
        handed
            .heard(&format!("{BACK}/more?code=abc&state={state}"))
            .is_none()
    );
}

#[test]
fn a_refusal_with_our_state_ends_the_sign_in_and_saying_no_is_told_apart() {
    let handed = begun();
    let state = said(&handed.url, "state").unwrap();
    let denied = handed.heard(&format!("{BACK}?error=access_denied&state={state}"));
    assert!(matches!(denied, Some(Err(Hitch::Lost))));
    let broke = handed.heard(&format!("{BACK}?error=server_error&state={state}"));
    assert!(matches!(broke, Some(Err(Hitch::Broke(_)))));
    let empty = handed.heard(&format!("{BACK}?state={state}"));
    assert!(matches!(empty, Some(Err(Hitch::Broke(_)))));
}

#[test]
fn a_fragment_after_the_query_is_not_read_into_the_code() {
    let handed = begun();
    let state = said(&handed.url, "state").unwrap();
    let heard = handed.heard(&format!("{BACK}?code=abc&state={state}#_=_"));
    assert_eq!(heard.unwrap().unwrap(), "abc");
}

#[test]
fn an_address_that_only_starts_like_the_redirect_is_not_this_sign_ins_answer() {
    let handed = begun();
    let state = said(&handed.url, "state").unwrap();
    assert!(
        handed
            .heard(&format!("{BACK}x?code=abc&state={state}"))
            .is_none()
    );
    assert!(
        handed
            .heard(&format!("{BACK}#?code=abc&state={state}"))
            .is_none()
    );
}

#[test]
fn a_state_hidden_in_the_fragment_is_not_read() {
    let handed = begun();
    let state = said(&handed.url, "state").unwrap();
    let heard = handed.heard(&format!("{BACK}?code=abc#state={state}"));
    assert!(matches!(heard, Some(Err(Hitch::Broke(_))) | None));
}

#[test]
fn the_address_handed_back_with_a_slash_after_it_still_gives_the_code() {
    let handed = begun();
    let state = said(&handed.url, "state").unwrap();
    let heard = handed.heard(&format!("{BACK}/?code=abc&state={state}"));
    assert_eq!(heard.unwrap().unwrap(), "abc");
    assert!(
        handed
            .heard(&format!("{BACK}//?code=abc&state={state}"))
            .is_none()
    );
}
