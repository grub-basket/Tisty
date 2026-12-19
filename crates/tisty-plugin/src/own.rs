use std::collections::BTreeMap;

use serde_json::Value;

// A plugin's own keys and values, in this computer's private folder: never in the cache, which a restore empties,
// never inside its package, which an update replaces whole, and never synced to another computer.
pub const STORE: &str = "addon-store";
pub const PERMISSION: &str = "store.own";
pub const LONGEST_KEY: usize = 128;
// Each value fits a bridge message with room to spare once wrapped as the bridge's JSON text.
pub const LARGEST_VALUE: usize = 64 * 1024;
// Counted here, not in the window: a loose package gets this permission too.
pub const LARGEST_STORE: usize = 1024 * 1024;
pub const MOST_KEYS: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Invalid,
    Full,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Own(BTreeMap<String, Value>);

// A key is a name the plugin chooses, never a path: it is only ever a key inside one file.
pub fn key_ok(key: &str) -> bool {
    let length = key.chars().count();
    (1..=LONGEST_KEY).contains(&length) && !key.chars().any(char::is_control)
}

fn size(value: &Value) -> usize {
    serde_json::to_vec(value).map_or(usize::MAX, |bytes| bytes.len())
}

impl Own {
    // What cannot be read starts empty: a plugin's store is its own to rebuild, never Tisty's to refuse to open.
    pub fn read(bytes: &[u8]) -> Self {
        serde_json::from_slice::<BTreeMap<String, Value>>(bytes)
            .map(|all| Self(all.into_iter().filter(|(key, _)| key_ok(key)).collect()))
            .unwrap_or_default()
    }

    pub fn written(&self) -> Vec<u8> {
        serde_json::to_vec(&self.0).unwrap_or_default()
    }

    pub fn get(&self, key: &str) -> Result<Option<&Value>, Kept> {
        if !key_ok(key) {
            return Err(Kept::Invalid);
        }
        Ok(self.0.get(key))
    }

    pub fn set(&mut self, key: &str, value: Value) -> Result<(), Kept> {
        if !key_ok(key) || size(&value) > LARGEST_VALUE {
            return Err(Kept::Invalid);
        }
        let was = self.0.insert(key.to_owned(), value);
        if self.0.len() > MOST_KEYS || self.written().len() > LARGEST_STORE {
            match was {
                Some(before) => self.0.insert(key.to_owned(), before),
                None => self.0.remove(key),
            };
            return Err(Kept::Full);
        }
        Ok(())
    }

    pub fn delete(&mut self, key: &str) -> Result<bool, Kept> {
        if !key_ok(key) {
            return Err(Kept::Invalid);
        }
        Ok(self.0.remove(key).is_some())
    }

    pub fn keys(&self) -> Vec<&str> {
        self.0.keys().map(String::as_str).collect()
    }
}

#[cfg(test)]
#[path = "own_test.rs"]
mod tests;
