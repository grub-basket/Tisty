use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::own::{Kept, Own, PERMISSION, STORE};
use tisty_plugin::record::Installed;

use crate::plugin_bridge::Refused;

#[derive(Debug, PartialEq)]
pub enum Asked {
    Get(String),
    Set(String, Value),
    Delete(String),
    Keys,
}

// One writer at a time: four calls of one plugin run at once, and a read-change-write must not lose another's change.
static WRITING: Mutex<()> = Mutex::new(());

fn key(args: &Value) -> Result<String, Refused> {
    args.get("key")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or(Refused::Invalid)
}

// Decided before anything is read: who may, and what was asked, from the call alone.
pub fn asked(record: &Installed, method: Method, args: &Value) -> Result<Asked, Refused> {
    if !holds(record, PERMISSION) {
        return Err(Refused::Denied);
    }
    match method {
        Method::StoreGet => key(args).map(Asked::Get),
        Method::StoreSet => {
            let value = args.get("value").cloned().ok_or(Refused::Invalid)?;
            Ok(Asked::Set(key(args)?, value))
        }
        Method::StoreDelete => key(args).map(Asked::Delete),
        Method::StoreKeys => Ok(Asked::Keys),
        _ => Err(Refused::Unknown),
    }
}

pub fn file(private: &Path, id: &str) -> PathBuf {
    private.join(STORE).join(format!("{id}.json"))
}

// A removed plugin takes its store with it: another plugin given the same id later must find it empty.
// Settings calls it from the removal of a plugin.
#[cfg_attr(not(test), allow(dead_code))]
pub fn forget(private: &Path, id: &str) -> std::io::Result<()> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    match std::fs::remove_file(file(private, id)) {
        Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

fn read(at: &Path) -> Own {
    std::fs::read(at)
        .map(|bytes| Own::read(&bytes))
        .unwrap_or_default()
}

fn kept(at: &Path, own: &Own) -> std::io::Result<()> {
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let incoming = at.with_extension("json.incoming");
    std::fs::write(&incoming, own.written())?;
    std::fs::rename(incoming, at)
}

fn refused(why: Kept) -> Refused {
    match why {
        Kept::Invalid => Refused::Invalid,
        Kept::Full => Refused::Full,
    }
}

pub fn answered(private: &Path, id: &str, asked: Asked) -> Result<Value, Refused> {
    let at = file(private, id);
    match asked {
        Asked::Get(key) => Ok(read(&at)
            .get(&key)
            .map_err(refused)?
            .cloned()
            .unwrap_or(Value::Null)),
        Asked::Keys => Ok(json!(read(&at).keys())),
        Asked::Set(key, value) => {
            let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
            let mut own = read(&at);
            own.set(&key, value).map_err(refused)?;
            kept(&at, &own).map_err(|_| Refused::Failed)?;
            Ok(Value::Null)
        }
        Asked::Delete(key) => {
            let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
            let mut own = read(&at);
            if !own.delete(&key).map_err(refused)? {
                return Ok(json!(false));
            }
            kept(&at, &own).map_err(|_| Refused::Failed)?;
            Ok(json!(true))
        }
    }
}

#[cfg(test)]
#[path = "plugin_own_test.rs"]
mod tests;
