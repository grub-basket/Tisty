use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

pub use ed25519_dalek::{SigningKey, VerifyingKey};
use zeroize::Zeroizing;

use crate::event::DeviceId;
use crate::store::identity::{self, Kept};
use crate::store::kept_sealed;

pub const KEEP: &str = ".device-key";
pub const KEEP_SEALED: &str = ".device-key.sealed";
pub(crate) const NOT_ONE: &str = "what was kept as this machine's signing key is not one";

/// What keeps this machine's signing key under a key the system holds, as a phone's keystore does.
pub trait KeySeal: Send + Sync {
    fn sealed(&self, open: &[u8]) -> Option<Vec<u8>>;
    fn opened(&self, sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>>;
}

static SEAL: OnceLock<Arc<dyn KeySeal>> = OnceLock::new();

/// Set once, before any store opens; false when one was already set.
pub fn seal_keys_with(seal: Arc<dyn KeySeal>) -> bool {
    SEAL.set(seal).is_ok()
}

fn seal() -> Option<&'static dyn KeySeal> {
    SEAL.get().map(|seal| &**seal)
}

pub fn kept_at(paths: &crate::Paths, device: &DeviceId) -> Option<PathBuf> {
    identity::device_file(paths, device, KEEP)
}

pub fn sealed_at(paths: &crate::Paths, device: &DeviceId) -> Option<PathBuf> {
    identity::device_file(paths, device, KEEP_SEALED)
}

pub fn shown(key: &SigningKey) -> String {
    shown_of(&key.verifying_key())
}

pub fn shown_of(key: &VerifyingKey) -> String {
    hexed(key.as_bytes())
}

/// Only a machine's own word for its own key counts, and the first it publishes stands. False
/// when one already stood and differs, which is the door a rekey would otherwise walk through.
pub fn published(
    into: &mut std::collections::BTreeMap<DeviceId, String>,
    by: &DeviceId,
    whose: &DeviceId,
    said: &str,
) -> bool {
    if by != whose {
        return true;
    }
    let Some(key) = read(said) else {
        return true;
    };
    let shown = shown_of(&key);
    *into.entry(whose.clone()).or_insert(shown.clone()) == shown
}

/// Whether the old key sealed the batch that says it is a question for whoever checks the seals.
pub fn rotated(
    into: &mut std::collections::BTreeMap<DeviceId, String>,
    by: &DeviceId,
    whose: &DeviceId,
    said: &str,
) {
    if let (true, true, Some(key)) = (by == whose, into.contains_key(whose), read(said)) {
        into.insert(whose.clone(), shown_of(&key));
    }
}

pub fn read(said: &str) -> Option<VerifyingKey> {
    let bytes = unhexed::<32>(said)?;
    VerifyingKey::from_bytes(&bytes).ok()
}

/// What this machine already signs with, without minting one for the asking: a report that reads
/// the key must not be the thing that creates it.
pub fn shown_kept(paths: &crate::Paths, device: &DeviceId) -> Option<String> {
    shown_kept_with(paths, device, seal())
}

pub(crate) fn shown_kept_with(
    paths: &crate::Paths,
    device: &DeviceId,
    seal: Option<&dyn KeySeal>,
) -> Option<String> {
    if let Some(seal) = seal {
        match kept_sealed::opened(seal, &sealed_at(paths, device)?) {
            Kept::Good(one) => return Some(shown(&SigningKey::from_bytes(&one))),
            Kept::Blocked => return None,
            Kept::Gone => {}
        }
    }
    let held = std::fs::read(kept_at(paths, device)?).ok()?;
    let one = <[u8; 32]>::try_from(held.as_slice()).ok()?;
    Some(shown(&SigningKey::from_bytes(&one)))
}

pub fn mine(paths: &crate::Paths, device: &DeviceId) -> Option<SigningKey> {
    mine_with(paths, device, seal())
}

pub(crate) fn mine_with(
    paths: &crate::Paths,
    device: &DeviceId,
    seal: Option<&dyn KeySeal>,
) -> Option<SigningKey> {
    let at = kept_at(paths, device)?;
    let sealed = sealed_at(paths, device)?;
    let one = match seal {
        Some(seal) => kept_sealed::kept_or_minted(paths, seal, &sealed, &at)?,
        // A sealed key with nothing here to open it is still this machine's: minting a plain one would rekey it.
        None if sealed.exists() => return None,
        None => identity::kept_or_minted(paths, &at, NOT_ONE)?,
    };
    Some(SigningKey::from_bytes(&one))
}

pub fn handed_on(paths: &crate::Paths, from: &DeviceId, to: &DeviceId) -> bool {
    handed_on_with(paths, from, to, seal())
}

pub(crate) fn handed_on_with(
    paths: &crate::Paths,
    from: &DeviceId,
    to: &DeviceId,
    seal: Option<&dyn KeySeal>,
) -> bool {
    let (Some(was), Some(now)) = (kept_at(paths, from), kept_at(paths, to)) else {
        return false;
    };
    let Some(seal) = seal else {
        let Kept::Good(one) = identity::kept(paths, &was, NOT_ONE) else {
            return false;
        };
        return identity::written(paths, &now, one) == Some(one);
    };
    let (Some(sealed_was), Some(sealed_now)) = (sealed_at(paths, from), sealed_at(paths, to))
    else {
        return false;
    };
    let one = match kept_sealed::opened(seal, &sealed_was) {
        Kept::Good(one) => one,
        Kept::Blocked => return false,
        Kept::Gone => match identity::kept(paths, &was, NOT_ONE) {
            Kept::Good(one) => one,
            Kept::Gone | Kept::Blocked => return false,
        },
    };
    let one = Zeroizing::new(one);
    kept_sealed::placed(paths, seal, &sealed_now, &one).as_ref() == Some(&*one)
}

pub const NOTHING_BEFORE: [u8; 32] = [0u8; 32];

pub fn tip_of(before: [u8; 32], said: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut tip = before;
    for line in said.split_inclusive(|one| *one == b'\n') {
        let mut over = Sha256::new();
        over.update(tip);
        over.update(line);
        tip = over.finalize().into();
    }
    tip
}

pub const SIG: &str = "sig";

/// A tip alone says nothing about what it is a tip of, so an old signature would answer for a
/// segment rolled back to the bytes it covered, or for another segment holding the same lines.
fn over(about: &About, covers: &Covers) -> Vec<u8> {
    let mut said = format!(
        "tisty.sig\u{0}{}\u{0}{}\u{0}{}\u{0}",
        about.device, about.segment, covers.at
    )
    .into_bytes();
    said.extend_from_slice(&covers.tip);
    said
}

pub struct About<'a> {
    pub device: &'a str,
    pub segment: &'a str,
}

/// The count is signed with the tip, or a reader resuming from it could be told any number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Covers {
    pub tip: [u8; 32],
    pub at: u64,
}

pub fn signed(key: &SigningKey, about: &About, covers: &Covers) -> String {
    use ed25519_dalek::Signer;
    let said = Said {
        tip: hexed(&covers.tip),
        at: covers.at,
        sig: hexed(&key.sign(&over(about, covers)).to_bytes()),
    };
    serde_json::to_string(&said).unwrap_or_default()
}

/// A signature that will not parse may yet be a round that has not finished; one that parses and
/// does not answer is a hand. Telling them apart is what lets the first heal and the second not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holds {
    Covers(Covers),
    Refused,
    Unreadable,
}

impl Holds {
    pub fn covers(self) -> Option<Covers> {
        match self {
            Holds::Covers(covers) => Some(covers),
            Holds::Refused | Holds::Unreadable => None,
        }
    }
}

pub fn holds(by: &VerifyingKey, about: &About, said: &str) -> Holds {
    use ed25519_dalek::Verifier;
    let read = || {
        let said: Said = serde_json::from_str(said).ok()?;
        let covers = Covers {
            tip: unhexed::<32>(&said.tip)?,
            at: said.at,
        };
        let sig = ed25519_dalek::Signature::from_slice(&unhexed::<64>(&said.sig)?).ok()?;
        Some((covers, sig))
    };
    let Some((covers, sig)) = read() else {
        return Holds::Unreadable;
    };
    match by.verify(&over(about, &covers), &sig) {
        Ok(()) => Holds::Covers(covers),
        Err(_) => Holds::Refused,
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Said {
    tip: String,
    at: u64,
    sig: String,
}

pub(crate) fn hexed(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut said, one| {
            let _ = write!(said, "{one:02x}");
            said
        })
}

pub(crate) fn unhexed<const N: usize>(said: &str) -> Option<[u8; N]> {
    if said.len() != N * 2 || !said.chars().all(|one| one.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; N];
    for (at, one) in out.iter_mut().enumerate() {
        *one = u8::from_str_radix(said.get(at * 2..at * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

/// About 66 bits of the key, too many for anyone to mint another key that reads the same.
pub fn spoken(said: &str) -> Option<String> {
    use sha2::{Digest, Sha256};
    let key = read(said)?;
    let mut over = Sha256::new();
    over.update(b"tisty-code-v1\0");
    over.update(key.as_bytes());
    let digest: [u8; 32] = over.finalize().into();
    let mut wide = [0u8; 16];
    wide[7..].copy_from_slice(&digest[..9]);
    let digits = format!(
        "{:020}",
        u128::from_be_bytes(wide) % 100_000_000_000_000_000_000
    );
    Some(
        digits
            .as_bytes()
            .chunks(5)
            .map(|five| std::str::from_utf8(five).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(" "),
    )
}

#[cfg(test)]
#[path = "signing_test.rs"]
mod tests;
