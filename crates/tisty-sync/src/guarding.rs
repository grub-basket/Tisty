use std::path::Path;

use tisty_core::witness::{self, Fact, channel};

use crate::{HELD, PAPERS, STORE, Trouble, straight};

/// Whether the place already holds the layered schema, read in the same pass that looks for a newer one.
pub(crate) fn before_carrying(data: &Path, dest: &Path, device: &str) -> Result<bool, Trouble> {
    if !dest.is_dir() {
        return Err(Trouble::NotThere(dest.display().to_string()));
    }
    for folder in [STORE, HELD, PAPERS] {
        straight(&dest.join(folder), dest)?;
    }
    match nobody_newer(dest, device) {
        Ok(Looked { layered, whole }) => {
            if whole {
                tisty_core::crossing::none_newer(data);
            }
            Ok(layered)
        }
        Err(Newer { version, by }) => {
            tisty_core::crossing::saw_newer(data, version, &by);
            Err(Trouble::Newer(by))
        }
    }
}

struct Newer {
    version: u32,
    by: String,
}

/// `whole` when every other machine's folder was read: only then has nobody newer been seen.
struct Looked {
    layered: bool,
    whole: bool,
}

pub(crate) fn before_taking(data: &Path) -> Result<(), Trouble> {
    tisty_core::crossing::before_arriving(&data.join(STORE))
        .map_err(|e| Trouble::Broke(e.to_string()))
}

fn nobody_newer(dest: &Path, device: &str) -> Result<Looked, Newer> {
    let entries = match std::fs::read_dir(dest.join(STORE)) {
        Ok(entries) => entries,
        Err(why) => {
            return Ok(Looked {
                layered: false,
                whole: why.kind() == std::io::ErrorKind::NotFound,
            });
        }
    };
    let mut layered = false;
    let mut whole = true;
    for entry in entries.filter_map(|one| one.ok()) {
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        let named = entry.file_name().to_string_lossy().into_owned();
        if named == device {
            continue;
        }
        let newest = tisty_core::store::segments_in(&entry.path())
            .ok()
            .and_then(|all| all.last().cloned());
        // What cannot be read yet may hold the layered schema: a copy costs less than a guess.
        if let Some(newest) = newest.filter(|at| tisty_core::holes::a_hole(at)) {
            tisty_core::holes::ask_for(vec![newest]);
            layered = true;
            whole = false;
            continue;
        }
        let Ok(schema) = tisty_core::store::newest_schema(&entry.path()) else {
            layered = true;
            whole = false;
            continue;
        };
        if schema > tisty_core::event::SCHEMA_VERSION {
            witness::warn(
                channel::SYNC,
                "another machine writes a newer schema, so nothing was carried either way",
                &[
                    ("at", Fact::Id(named.clone())),
                    ("schema", Fact::Count(schema as usize)),
                ],
            );
            return Err(Newer {
                version: schema,
                by: named,
            });
        }
        layered |= tisty_core::crossing::crossed_at(schema);
    }
    Ok(Looked { layered, whole })
}

pub(crate) fn allowed_to_write(store: &Path, device: &str) -> Result<(), Trouble> {
    let who = tisty_core::event::DeviceId(device.to_string());
    let told = crate::ledgered::ledger(store).map_err(|e| Trouble::Unreadable(e.to_string()))?;
    match told.may_write(&who) {
        true => Ok(()),
        false => Err(Trouble::NotAllowed(device.to_string())),
    }
}
