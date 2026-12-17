use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{Hitch, Secrets};

pub trait Seal: Send + Sync {
    fn sealed(&self, open: &[u8]) -> Result<Vec<u8>, Hitch>;
    /// `Hitch::Lost` when the key that sealed it is gone, as on a phone restored from another's backup.
    fn opened(&self, sealed: &[u8]) -> Result<Vec<u8>, Hitch>;
}

pub struct Sealed {
    at: PathBuf,
    seal: Arc<dyn Seal>,
}

impl Sealed {
    pub fn under(home: &Path, scope: &str, seal: Arc<dyn Seal>) -> Self {
        Self {
            at: home.join(plain(scope)),
            seal,
        }
    }

    fn file(&self, key: &str) -> PathBuf {
        self.at.join(plain(key))
    }
}

fn plain(said: &str) -> String {
    said.chars()
        .map(
            |one| match one.is_ascii_alphanumeric() || one == '-' || one == '_' {
                true => one,
                false => '_',
            },
        )
        .collect()
}

impl Secrets for Sealed {
    fn read(&self, key: &str) -> Result<Option<String>, Hitch> {
        let sealed = match std::fs::read(self.file(key)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        String::from_utf8(self.seal.opened(&sealed)?)
            .map(Some)
            .map_err(|_| Hitch::Broke("a sealed token is not text".into()))
    }

    fn write(&self, key: &str, value: &str) -> Result<(), Hitch> {
        std::fs::create_dir_all(&self.at)?;
        let sealed = self.seal.sealed(value.as_bytes())?;
        tisty_core::store::write_atomic(&self.file(key), &sealed)
            .map_err(|e| Hitch::Broke(e.to_string()))
    }

    fn forget(&self, key: &str) -> Result<(), Hitch> {
        match std::fs::remove_file(self.file(key)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
#[path = "sealed_test.rs"]
mod tests;
