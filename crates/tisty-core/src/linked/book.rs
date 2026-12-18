use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// What Tisty last wrote to each linked file, by its print: the base every round weighs against.
pub trait Book {
    fn written(&self, at: &Path) -> Option<&str>;
    fn settle(&mut self, at: &Path, bytes: &[u8]);
    fn forget(&mut self, at: &Path);
}

/// A book of its own, for a linked file that needs nothing more than the base.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Written {
    #[serde(default)]
    wrote: BTreeMap<String, String>,
}

impl Book for Written {
    fn written(&self, at: &Path) -> Option<&str> {
        self.wrote.get(&keyed(at)).map(String::as_str)
    }

    fn settle(&mut self, at: &Path, bytes: &[u8]) {
        self.wrote.insert(keyed(at), super::printed(bytes));
    }

    fn forget(&mut self, at: &Path) {
        self.wrote.remove(&keyed(at));
    }
}

pub(crate) fn keyed(at: &Path) -> String {
    at.to_string_lossy().into_owned()
}
