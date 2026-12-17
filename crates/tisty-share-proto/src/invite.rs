use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::VerifyingKey;
use zeroize::Zeroizing;

use crate::cloud::CloudKey;
use crate::handing::{Ask, Handed, coded, decoded, framed};

pub const PREFIX: &str = "TISTYJOIN1.";
const KEYED: &[u8] = b"tisty.invite.key.v1\0";
const PROVED: &[u8] = b"tisty.invite.proof.v1\0";
const PARTS: usize = 9;
const AT_MOST: usize = 1024;
const TEXT_AT_MOST: usize = 256;

/// The QR a computer already in shows; the secret never goes up, only a proof made from it.
#[derive(Clone, PartialEq, Eq)]
pub struct Invite {
    pub provider: String,
    pub account: String,
    pub email: String,
    pub cloud: String,
    pub named: String,
    pub by: String,
    giver: [u8; 32],
    secret: Zeroizing<[u8; 32]>,
    pub until: i64,
}

impl std::fmt::Debug for Invite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Invite")
            .field("provider", &self.provider)
            .field("cloud", &self.cloud)
            .field("by", &self.by)
            .field("until", &self.until)
            .finish_non_exhaustive()
    }
}

pub struct Place<'a> {
    pub provider: &'a str,
    pub account: &'a str,
    pub email: &'a str,
}

fn text(said: &str) -> String {
    URL_SAFE_NO_PAD.encode(said.as_bytes())
}

fn untext(said: &str) -> Option<String> {
    let bytes = URL_SAFE_NO_PAD.decode(said).ok()?;
    (bytes.len() <= TEXT_AT_MOST)
        .then(|| String::from_utf8(bytes).ok())
        .flatten()
}

fn same(a: &[u8; 32], b: &[u8; 32]) -> bool {
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

impl Invite {
    #[cfg(feature = "mint")]
    pub fn minted(
        place: &Place<'_>,
        cloud: &str,
        key: &CloudKey,
        by: &str,
        giver: &VerifyingKey,
        until: i64,
    ) -> Option<Self> {
        Some(Self {
            provider: place.provider.to_string(),
            account: place.account.to_string(),
            email: place.email.to_string(),
            cloud: cloud.to_string(),
            named: key.named_for(cloud),
            by: by.to_string(),
            giver: giver.to_bytes(),
            secret: crate::minted()?,
            until,
        })
    }

    pub fn giver(&self) -> Option<VerifyingKey> {
        VerifyingKey::from_bytes(&self.giver).ok()
    }

    pub fn said(&self) -> Zeroizing<String> {
        Zeroizing::new(format!(
            "{PREFIX}{}.{}.{}.{}.{}.{}.{}.{}.{}",
            text(&self.provider),
            text(&self.account),
            text(&self.email),
            text(&self.cloud),
            text(&self.named),
            text(&self.by),
            coded(&self.giver),
            coded(self.secret.as_ref()),
            self.until,
        ))
    }

    pub fn read(said: &str) -> Option<Self> {
        if said.len() > AT_MOST {
            return None;
        }
        let parts: Vec<&str> = said.trim().strip_prefix(PREFIX)?.split('.').collect();
        let [
            provider,
            account,
            email,
            cloud,
            named,
            by,
            giver,
            secret,
            until,
        ] = <[&str; PARTS]>::try_from(parts).ok()?;
        let invite = Self {
            provider: untext(provider)?,
            account: untext(account)?,
            email: untext(email)?,
            cloud: untext(cloud)?,
            named: untext(named)?,
            by: untext(by)?,
            giver: decoded::<32>(giver)?,
            secret: Zeroizing::new(decoded::<32>(secret)?),
            until: until.parse().ok()?,
        };
        (!invite.cloud.is_empty() && invite.giver().is_some()).then_some(invite)
    }

    fn key(&self) -> Zeroizing<[u8; 32]> {
        crate::seed::mac(
            &self.secret,
            &[&framed(
                KEYED,
                &[
                    self.cloud.as_bytes(),
                    self.named.as_bytes(),
                    self.by.as_bytes(),
                    &self.giver,
                ],
            )],
        )
    }

    fn proof_of(&self, ask: &Ask) -> Zeroizing<[u8; 32]> {
        crate::seed::mac(&self.key(), &[&framed(PROVED, &[&ask.digest()])])
    }

    pub fn prove(&self, ask: &mut Ask) {
        ask.invited = Some(coded(self.proof_of(ask).as_ref()));
    }

    pub fn proves(&self, ask: &Ask) -> bool {
        let Some(said) = ask.invited.as_deref().and_then(decoded::<32>) else {
            return false;
        };
        ask.holds() && ask.cloud == self.cloud && same(&self.proof_of(ask), &said)
    }

    // The provider could put up an answer of its own, so only the computer that showed the QR may answer.
    pub fn answered_by(&self, answer: &Handed, ask: &Ask) -> bool {
        answer.by == self.by
            && answer.giver().as_ref() == self.giver().as_ref()
            && answer.signed_for(ask)
    }

    pub fn opened_by(&self, key: &CloudKey) -> bool {
        key.named_for(&self.cloud) == self.named
    }
}

#[cfg(test)]
#[path = "invite_test.rs"]
mod tests;
