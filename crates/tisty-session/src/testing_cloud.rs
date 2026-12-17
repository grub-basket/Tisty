use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;

use tisty_carrier::{
    Carrier, Cloud, Costs, Expect, Here, Hitch, Limits, Remote, Round, Seen, Way, named_well,
};
use tisty_core::Paths;
use tisty_core::config::Holds;

use crate::finding::Where;
use crate::{Desk, Ledger};

pub struct Provider {
    pub root: PathBuf,
    asked: Mutex<Vec<String>>,
}

impl Provider {
    pub fn at(root: PathBuf) -> Self {
        std::fs::create_dir_all(&root).unwrap();
        Self {
            root,
            asked: Mutex::default(),
        }
    }

    fn at_name(&self, name: &str) -> Result<PathBuf, Hitch> {
        named_well(name)?;
        Ok(name
            .split('/')
            .fold(self.root.clone(), |at, part| at.join(part)))
    }

    fn seen(&self, name: &str, at: &Path) -> Result<Option<Seen>, Hitch> {
        match std::fs::read(at) {
            Ok(body) => {
                let hash = format!("sha256:{}", tisty_core::attach::printed(&body));
                Ok(Some(Seen {
                    name: name.to_string(),
                    bytes: body.len() as u64,
                    revision: hash.clone(),
                    hash,
                }))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Hitch::Broke(e.to_string())),
        }
    }

    fn walk(&self, at: &Path, named: &str, into: &mut Vec<Seen>) -> Result<(), Hitch> {
        let Ok(entries) = std::fs::read_dir(at) else {
            return Ok(());
        };
        for entry in entries.filter_map(Result::ok) {
            let Some(leaf) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let name = match named {
                "" => leaf,
                named => format!("{named}/{leaf}"),
            };
            let path = entry.path();
            if path.is_dir() {
                self.walk(&path, &name, into)?;
            } else if let Some(seen) = self.seen(&name, &path)? {
                into.push(seen);
            }
        }
        Ok(())
    }
}

impl Remote for Provider {
    fn limits(&self) -> Limits {
        Limits {
            provider: "a folder",
            units_a_day: u64::MAX,
            bytes_a_day: u64::MAX,
            poll_every: std::time::Duration::ZERO,
            chunk: u64::MAX,
            page: usize::MAX,
            most_per_file: u64::MAX,
            folds_case: false,
            costs: Costs {
                list: 1,
                fetch: 1,
                put: 1,
                delete: 1,
                about: 1,
                changes: 1,
                checks: 0,
            },
        }
    }

    fn list(&self, under: &str) -> Result<Vec<Seen>, Hitch> {
        let under = under.trim_end_matches('/');
        let at = match under {
            "" => self.root.clone(),
            under => self.at_name(under)?,
        };
        let mut seen = Vec::new();
        self.walk(&at, under, &mut seen)?;
        Ok(seen)
    }

    fn fetch(&self, name: &str, from: u64, into: &mut dyn Write) -> Result<Seen, Hitch> {
        let at = self.at_name(name)?;
        let seen = self
            .seen(name, &at)?
            .ok_or_else(|| Hitch::Missing(name.to_string()))?;
        let body = std::fs::read(&at).map_err(|e| Hitch::Broke(e.to_string()))?;
        let tail = usize::try_from(from)
            .ok()
            .and_then(|from| body.get(from..))
            .ok_or_else(|| Hitch::Broke(format!("past the end of {name}")))?;
        into.write_all(tail)
            .map_err(|e| Hitch::Broke(e.to_string()))?;
        self.asked.lock().unwrap().push(name.to_string());
        Ok(seen)
    }

    fn put(&self, name: &str, from: &Path, expect: Expect) -> Result<Seen, Hitch> {
        let at = self.at_name(name)?;
        let held = self.seen(name, &at)?;
        match (&expect, held) {
            (Expect::Absent, Some(_)) => return Err(Hitch::Changed(name.to_string())),
            (Expect::Revision(_), None) => return Err(Hitch::Missing(name.to_string())),
            (Expect::Revision(rev), Some(seen)) if seen.revision != *rev => {
                return Err(Hitch::Changed(name.to_string()));
            }
            _ => {}
        }
        let body = std::fs::read(from).map_err(|e| Hitch::Broke(e.to_string()))?;
        if let Some(parent) = at.parent() {
            std::fs::create_dir_all(parent).map_err(|e| Hitch::Broke(e.to_string()))?;
        }
        tisty_core::store::write_atomic(&at, &body).map_err(|e| Hitch::Broke(e.to_string()))?;
        self.seen(name, &at)?
            .ok_or_else(|| Hitch::Broke(format!("{name} went away as it was written")))
    }

    fn delete(&self, name: &str, expect: Option<&str>) -> Result<(), Hitch> {
        let at = self.at_name(name)?;
        let held = self
            .seen(name, &at)?
            .ok_or_else(|| Hitch::Missing(name.to_string()))?;
        if expect.is_some_and(|rev| held.revision != rev) {
            return Err(Hitch::Changed(name.to_string()));
        }
        std::fs::remove_file(&at).map_err(|e| Hitch::Broke(e.to_string()))
    }

    fn hash_of(&self, local: &Path) -> std::io::Result<String> {
        Ok(format!(
            "sha256:{}",
            tisty_core::attach::printed(&std::fs::read(local)?)
        ))
    }
}

pub struct Machine {
    pub desk: Ledger,
    pub carrier: Arc<Cloud>,
    pub here: Here,
}

impl Machine {
    pub fn at(room: &Path, name: &str, remote: &Arc<Provider>) -> Self {
        let remote: Arc<dyn Remote> = remote.clone();
        Self::over(room, name, remote)
    }

    pub fn over(room: &Path, name: &str, remote: Arc<dyn Remote>) -> Self {
        let base = room.join(name);
        let paths = Paths::new(base.join("data"), base.join("config"));
        let desk = Ledger::open(paths.clone()).unwrap();
        Self {
            here: Here {
                data: paths.data().to_path_buf(),
                aside: base.join("cache"),
                device: desk.config().device_id.0.clone(),
            },
            carrier: Arc::new(Cloud::over(remote, base.join("cloud"))),
            desk,
        }
    }

    pub fn vouches_for(&self, other: &Machine) {
        let whose = other.desk.config().device_id.clone();
        let shown = tisty_core::signing::mine(other.desk.paths(), &whose)
            .as_ref()
            .map(tisty_core::signing::shown)
            .expect("a key");
        tisty_core::vouched::confirm(self.desk.paths().data(), &whose, &shown);
    }

    pub fn carry(&self, way: Way, holds: Holds) -> tisty_carrier::Moved {
        let mut saying = |_| {};
        self.carrier
            .carry(
                &self.here,
                Round {
                    way,
                    alive: &[],
                    holds,
                    saying: &mut saying,
                },
            )
            .unwrap()
    }

    pub fn looking(&mut self, reference: &str) -> Where {
        self.desk.reload().unwrap();
        let shared: tisty_carrier::Shared = self.carrier.clone();
        Where::looking(
            self.desk.paths(),
            self.desk.state(),
            None,
            Some((shared, self.here.clone())),
            reference,
        )
    }
}
