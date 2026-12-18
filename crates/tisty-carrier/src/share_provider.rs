use crate::folio_client::{Start, Stopped, Stored, Version};
use crate::folio_limits::FolioLimits;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Admission<'a> {
    pub pressed: Option<&'a str>,
    pub new_shares: usize,
    pub shares_held: Option<u64>,
    pub ttl_days: Option<u64>,
    pub now: u64,
}

impl Admission<'_> {
    pub fn renewal(now: u64) -> Self {
        Self {
            now,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    pub(crate) limits: FolioLimits,
    pub(crate) pressed: Option<(String, u64)>,
}

pub trait ShareProvider {
    fn admit(&self, asked: &Admission<'_>) -> Result<Pass, Stopped>;
    fn fits(&self, pass: &Pass, envelope: &[u8], files: Option<&[u8]>) -> Result<(), Stopped>;
    fn start(&self, pass: &Pass) -> Result<Start, Stopped>;
    fn send_version(&self, pass: &Pass, version: &Version<'_>) -> Result<Stored, Stopped>;
    fn send_files(&self, pass: &Pass, id: &str, envelope: &[u8]) -> Result<(), Stopped>;
    fn renew(
        &self,
        pass: &Pass,
        id: &str,
        admin: &str,
        permit: Option<&str>,
    ) -> Result<(), Stopped>;
}
