use super::*;
use crate::handing::{OneUse, SigningKey, handed};
use crate::seed::Seed;

const CLOUD: &str = "01JSTORE";

fn machine(n: u8) -> SigningKey {
    SigningKey::from_bytes(&[n; 32])
}

fn cloud_key(n: u8) -> CloudKey {
    CloudKey::of(&Seed::from_bytes(&[n; 32]))
}

fn invite() -> Invite {
    invite_for(CLOUD, "dev_a", &cloud_key(9))
}

fn invite_for(cloud: &str, by: &str, key: &CloudKey) -> Invite {
    Invite::minted(
        &Place {
            provider: "google",
            account: "acc-1",
            email: "ana@example.com",
        },
        cloud,
        key,
        by,
        &machine(1).verifying_key(),
        1_761_400_300,
    )
    .unwrap()
}

fn ask_with(cloud: &str, at: i64) -> Ask {
    Ask::signed(
        "dev_b",
        "Pixel",
        &machine(2),
        &OneUse::minted().unwrap(),
        cloud,
        at,
    )
}

fn ask() -> Ask {
    ask_with(CLOUD, 1_761_400_000)
}

fn proved(invite: &Invite, mut ask: Ask) -> Ask {
    invite.prove(&mut ask);
    ask
}

fn secret_part(invite: &Invite) -> String {
    invite.said().split('.').nth(8).unwrap().to_string()
}

#[test]
fn an_invite_read_back_from_its_text_keeps_every_field_and_still_proves() {
    let invite = invite();
    let read = Invite::read(&invite.said()).unwrap();

    assert_eq!(read.provider, "google");
    assert_eq!(read.account, "acc-1");
    assert_eq!(read.email, "ana@example.com");
    assert_eq!(read.cloud, CLOUD);
    assert_eq!(read.named, invite.named);
    assert_eq!(read.by, "dev_a");
    assert_eq!(read.giver(), Some(machine(1).verifying_key()));
    assert_eq!(read.until, 1_761_400_300);
    assert!(read == invite);
    assert_eq!(*read.said(), *invite.said());

    let ask = proved(&read, ask());
    assert!(invite.proves(&ask));
    assert!(read.proves(&ask));
}

#[test]
fn an_invite_text_with_surrounding_spaces_is_still_read() {
    let invite = invite();
    let said = format!("  {}\n", invite.said().as_str());
    assert!(Invite::read(&said).is_some());
}

#[test]
fn an_invite_text_with_the_wrong_prefix_is_refused() {
    let said = invite().said().replacen("TISTYJOIN1.", "TISTYJOIN2.", 1);
    assert!(Invite::read(&said).is_none());
    let bare = invite().said().replacen("TISTYJOIN1.", "", 1);
    assert!(Invite::read(&bare).is_none());
    assert!(Invite::read("").is_none());
}

#[test]
fn an_invite_text_with_the_wrong_number_of_parts_is_refused() {
    let said = invite().said().to_string();
    let fewer = said.rsplit_once('.').unwrap().0.to_string();
    assert!(Invite::read(&fewer).is_none());
    assert!(Invite::read(&format!("{said}.AAAA")).is_none());
}

#[test]
fn an_invite_text_with_a_part_that_is_not_base64_is_refused() {
    let said = invite().said().to_string();
    let mut parts: Vec<String> = said.split('.').map(String::from).collect();
    parts[0] = "TISTYJOIN1".into();
    for slot in [1, 4, 7, 8] {
        let mut broken = parts.clone();
        broken[slot] = "!!not base64!!".into();
        assert!(Invite::read(&broken.join(".")).is_none());
    }
}

#[test]
fn an_invite_text_with_a_non_numeric_expiry_is_refused() {
    let said = invite().said().to_string();
    let (head, _) = said.rsplit_once('.').unwrap();
    assert!(Invite::read(&format!("{head}.soon")).is_none());
}

#[test]
fn an_invite_text_with_a_giver_that_is_not_a_key_is_refused() {
    let not_a_key = (0..=255u8)
        .map(|n| [n; 32])
        .find(|bytes| VerifyingKey::from_bytes(bytes).is_err())
        .unwrap();
    let said = invite().said().to_string();
    let mut parts: Vec<String> = said.split('.').map(String::from).collect();
    parts[7] = crate::handing::coded(&not_a_key);
    assert!(Invite::read(&parts.join(".")).is_none());
    parts[7] = crate::handing::coded(&[1; 8]);
    assert!(Invite::read(&parts.join(".")).is_none());
}

#[test]
fn an_invite_text_that_is_too_long_is_refused() {
    let mut invite = invite();
    invite.email = "a".repeat(900);
    assert!(invite.said().len() > 1024);
    assert!(Invite::read(&invite.said()).is_none());
}

#[test]
fn an_invite_text_with_an_empty_cloud_is_refused() {
    let mut invite = invite();
    invite.cloud = String::new();
    assert!(Invite::read(&invite.said()).is_none());
}

#[test]
fn the_debug_output_of_an_invite_never_shows_its_secret() {
    let invite = invite();
    let secret = secret_part(&invite);
    assert!(!secret.is_empty());
    let shown = format!("{invite:?}");
    assert!(!shown.contains(&secret));
    assert!(!shown.contains(invite.said().as_str()));
}

#[test]
fn a_proof_made_by_the_invite_verifies() {
    let invite = invite();
    assert!(invite.proves(&proved(&invite, ask())));
}

#[test]
fn a_proof_made_by_another_invite_is_refused() {
    let invite = invite();
    let other = invite_for(CLOUD, "dev_a", &cloud_key(9));
    assert!(!invite.proves(&proved(&other, ask())));
}

#[test]
fn a_proof_made_for_another_cloud_is_refused() {
    let invite = invite();
    let other = invite_for("01JOTHER", "dev_a", &cloud_key(8));
    assert!(!invite.proves(&proved(&other, ask())));
    assert!(!invite.proves(&proved(&invite, ask_with("01JOTHER", 1_761_400_000))));
}

#[test]
fn a_proof_made_with_another_by_is_refused() {
    let invite = invite();
    let mut other = invite.clone();
    other.by = "dev_z".into();
    assert!(!invite.proves(&proved(&other, ask())));
}

#[test]
fn an_ask_changed_after_it_was_proved_is_refused() {
    let invite = invite();
    let proved = proved(&invite, ask());
    let changed = Ask {
        at: proved.at + 1,
        ..proved.clone()
    };
    assert!(!invite.proves(&changed));
    let renamed = Ask {
        name: "Other".into(),
        ..proved
    };
    assert!(!invite.proves(&renamed));
}

#[test]
fn a_proof_copied_onto_another_ask_is_refused() {
    let invite = invite();
    let first = proved(&invite, ask());
    let second = Ask {
        invited: first.invited.clone(),
        ..ask_with(CLOUD, 1_761_400_050)
    };
    assert!(second.holds());
    assert!(!invite.proves(&second));
}

#[test]
fn an_ask_without_a_proof_is_refused() {
    let invite = invite();
    assert!(!invite.proves(&ask()));
    let garbage = Ask {
        invited: Some("not a proof".into()),
        ..ask()
    };
    assert!(!invite.proves(&garbage));
}

#[test]
fn an_ask_that_does_not_hold_is_refused_even_with_a_proof() {
    let invite = invite();
    let mut broken = ask();
    broken.sig = crate::handing::coded(&[0; 64]);
    invite.prove(&mut broken);
    assert!(!broken.holds());
    assert!(!invite.proves(&broken));
}

#[test]
fn an_answer_from_the_computer_that_showed_the_invite_is_accepted() {
    let invite = invite();
    let ask = proved(&invite, ask());
    let answer = handed(&ask, &cloud_key(9), "dev_a", &machine(1)).unwrap();
    assert!(invite.answered_by(&answer, &ask));
}

#[test]
fn an_answer_from_another_signer_or_another_by_is_refused() {
    let invite = invite();
    let ask = proved(&invite, ask());
    let key = cloud_key(9);
    let other_signer = handed(&ask, &key, "dev_a", &machine(5)).unwrap();
    assert!(!invite.answered_by(&other_signer, &ask));
    let other_by = handed(&ask, &key, "dev_z", &machine(1)).unwrap();
    assert!(!invite.answered_by(&other_by, &ask));
}

#[test]
fn an_answer_made_for_another_ask_is_refused() {
    let invite = invite();
    let ask = proved(&invite, ask());
    let elsewhere = ask_with(CLOUD, 1_761_400_077);
    let answer = handed(&elsewhere, &cloud_key(9), "dev_a", &machine(1)).unwrap();
    assert!(!invite.answered_by(&answer, &ask));
}

#[test]
fn the_invite_is_opened_only_by_the_key_it_was_minted_with() {
    let invite = invite();
    assert!(invite.opened_by(&cloud_key(9)));
    assert!(!invite.opened_by(&cloud_key(8)));
}

#[test]
fn an_ask_without_a_proof_leaves_no_invited_key_in_its_json() {
    let ask = ask();
    let json = serde_json::to_value(&ask).unwrap();
    assert!(json.get("invited").is_none());
    let back: Ask = serde_json::from_value(json).unwrap();
    assert_eq!(back, ask);
}

#[test]
fn an_ask_with_a_proof_keeps_it_through_json() {
    let invite = invite();
    let ask = proved(&invite, ask());
    let json = serde_json::to_string(&ask).unwrap();
    assert!(json.contains("\"invited\""));
    let back: Ask = serde_json::from_str(&json).unwrap();
    assert_eq!(back, ask);
    assert!(back.holds());
    assert!(invite.proves(&back));
}

#[test]
fn an_old_ask_json_without_the_field_still_reads() {
    let mut json = serde_json::to_value(ask()).unwrap();
    json.as_object_mut().unwrap().remove("invited");
    let back: Ask = serde_json::from_value(json).unwrap();
    assert!(back.invited.is_none());
    assert!(back.holds());
}

#[test]
fn a_proof_does_not_change_what_the_ask_signed() {
    let invite = invite();
    let plain = ask();
    let proved = proved(&invite, plain.clone());
    assert!(proved.holds());
    assert_eq!(proved.sig, plain.sig);
}
