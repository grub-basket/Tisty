use std::io::Write;
use std::path::Path;

use tisty_platform::Permissions;
use zeroize::Zeroizing;

use crate::signing::KeySeal;
use crate::witness::{self, Fact, channel};

use super::identity::{self, Kept};

// Never minted over: a sealed key that will not open is still this machine's, and a new one would be disowned.
pub(crate) fn opened(seal: &dyn KeySeal, at: &Path) -> Kept {
    let held = match std::fs::read(at) {
        Ok(held) => held,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Kept::Gone,
        Err(e) => {
            unopened(at, &e.to_string());
            return Kept::Blocked;
        }
    };
    match seal
        .opened(&held)
        .map(|one| <[u8; 32]>::try_from(one.as_slice()))
    {
        Some(Ok(one)) => Kept::Good(one),
        Some(Err(_)) => {
            unopened(at, "what the seal gave back is not a key");
            Kept::Blocked
        }
        None => {
            unopened(at, "the seal would not open it");
            Kept::Blocked
        }
    }
}

fn unopened(at: &Path, why: &str) {
    witness::error(
        channel::STORE,
        "this machine's signing key is sealed and could not be opened, so nothing signs until it opens",
        &[
            ("at", Fact::Path(at.to_path_buf())),
            ("why", Fact::Why(why.to_string())),
        ],
    );
}

pub(crate) fn kept_or_minted(
    paths: &crate::Paths,
    seal: &dyn KeySeal,
    at: &Path,
    plain: &Path,
) -> Option<[u8; 32]> {
    match opened(seal, at) {
        Kept::Good(one) => {
            swept_plain(plain, &one);
            return Some(one);
        }
        Kept::Blocked => return None,
        Kept::Gone => {}
    }
    let one = match identity::kept(paths, plain, crate::signing::NOT_ONE) {
        Kept::Good(one) => Zeroizing::new(one),
        Kept::Blocked => return None,
        Kept::Gone => {
            let mut fresh = Zeroizing::new([0u8; 32]);
            getrandom::fill(fresh.as_mut()).ok()?;
            fresh
        }
    };
    let placed = placed(paths, seal, at, &one)?;
    swept_plain(plain, &placed);
    Some(placed)
}

pub(crate) fn placed(
    paths: &crate::Paths,
    seal: &dyn KeySeal,
    at: &Path,
    one: &[u8; 32],
) -> Option<[u8; 32]> {
    let sealed = seal.sealed(one)?;
    std::fs::create_dir_all(paths.private()).ok()?;
    let _ = crate::paths::ours_alone(&paths.private());
    match tisty_platform::Current.made_private(at) {
        Ok(mut file) => {
            if file
                .write_all(&sealed)
                .and_then(|()| file.sync_all())
                .is_err()
            {
                let _ = std::fs::remove_file(at);
                return None;
            }
            let _ = crate::paths::ours_alone(at);
            Some(*one)
        }
        // The first key sealed wins, so two starts minting at once end on one.
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => match opened(seal, at) {
            Kept::Good(one) => Some(one),
            Kept::Gone | Kept::Blocked => None,
        },
        Err(_) => None,
    }
}

fn swept_plain(plain: &Path, sealed: &[u8; 32]) {
    let Ok(held) = std::fs::read(plain) else {
        return;
    };
    if held.as_slice() != sealed.as_slice() {
        witness::warn(
            channel::STORE,
            "a plain signing key other than the sealed one was left beside it, so it was not touched",
            &[("at", Fact::Path(plain.to_path_buf()))],
        );
        return;
    }
    if let Err(e) = std::fs::remove_file(plain) {
        witness::warn(
            channel::STORE,
            "the signing key is sealed and its plain copy could not be taken away",
            &[
                ("at", Fact::Path(plain.to_path_buf())),
                ("why", Fact::Why(e.to_string())),
            ],
        );
    }
}

#[cfg(test)]
#[path = "kept_sealed_test.rs"]
mod tests;
