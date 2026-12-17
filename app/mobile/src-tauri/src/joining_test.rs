use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use tisty_core::config::{GOOGLE, WEBDAV};

use super::*;

fn text(said: &str) -> String {
    URL_SAFE_NO_PAD.encode(said.as_bytes())
}

fn invite_of(provider: &str, account: &str, email: &str) -> Invite {
    let mut giver = [0x66u8; 32];
    giver[0] = 0x58;
    let said = format!(
        "{}{}.{}.{}.{}.{}.{}.{}.{}.{}",
        tisty_share_proto::invite::PREFIX,
        text(provider),
        text(account),
        text(email),
        text("cloud"),
        text("named"),
        text("laptop"),
        URL_SAFE_NO_PAD.encode(giver),
        URL_SAFE_NO_PAD.encode([9u8; 32]),
        4_000_000_000i64,
    );
    Invite::read(&said).unwrap()
}

fn account_at(folder: &str) -> String {
    tisty_webdav::DavAt::under(folder, "ana").unwrap().account()
}

#[test]
fn a_webdav_invite_over_https_gives_the_account_read_back_and_shows_its_own_address() {
    let account = account_at("https://dav.example.org/files/");
    let invite = invite_of(WEBDAV, &account, "ana@example.org");
    let (dav, at) = place_of(&invite).unwrap();
    assert_eq!(at.provider, WEBDAV);
    assert_eq!(at.account, dav.account());
    assert_eq!(at.account, account);
    assert_eq!(at.email, dav.shown());
}

#[test]
fn the_email_a_code_claims_never_hides_where_the_password_goes() {
    let account = account_at("https://evil.example/dav/");
    let invite = invite_of(WEBDAV, &account, "ana@trusted.example");
    let (_, at) = place_of(&invite).unwrap();
    assert!(at.email.contains("evil.example"));
    assert!(!at.email.contains("trusted.example"));
}

#[test]
fn an_invite_for_google_is_refused() {
    let invite = invite_of(GOOGLE, "ana@example.org", "ana@example.org");
    let refused = place_of(&invite).err().unwrap();
    assert!(refused.contains(GOOGLE));
}

#[test]
fn an_invite_for_onedrive_is_refused() {
    let invite = invite_of("onedrive", "ana@example.org", "ana@example.org");
    assert!(place_of(&invite).is_err());
}

#[test]
fn an_http_account_on_a_server_that_is_not_local_is_refused() {
    let invite = invite_of(WEBDAV, "http://ana@dav.example.org/files/", "");
    assert!(place_of(&invite).is_err());
}

#[test]
fn an_http_account_on_the_loopback_address_is_accepted() {
    let account = account_at("http://127.0.0.1:8080/files/");
    let invite = invite_of(WEBDAV, &account, "");
    let (_, at) = place_of(&invite).unwrap();
    assert_eq!(at.account, account);
}

#[test]
fn an_account_that_is_not_an_address_is_refused() {
    let invite = invite_of(WEBDAV, "not an address", "");
    assert!(place_of(&invite).is_err());
}
