use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;

use tisty_carrier::{
    Carrier, Cloud, Costs, Expect, Here, Hitch, Limits, Remote, Round, Seen, Way, named_well,
};
use tisty_core::Paths;
use tisty_core::config::Holds;

use super::*;
use crate::{Desk, Ledger};

#[test]
fn a_missing_document_the_log_names_is_coming() {
    let room = tempfile::tempdir().unwrap();

    let refused = doc(room.path(), "dev_a-0001", || true).unwrap_err();

    assert_eq!(refused.code, "docComing");
    assert_eq!(refused.name.as_deref(), Some("dev_a-0001"));
}

#[test]
fn a_missing_document_nobody_names_is_missing() {
    let room = tempfile::tempdir().unwrap();

    let refused = doc(room.path(), "dev_a-0001", || false).unwrap_err();

    assert_eq!(refused.code, "noSuchDoc");
}

#[test]
fn a_document_that_is_there_comes_back_as_written() {
    let room = tempfile::tempdir().unwrap();
    tisty_core::docs::write(room.path(), "dev_a-0001", "# Plan\n\nlo primero\n").unwrap();

    let body = doc(room.path(), "dev_a-0001", || unreachable!()).unwrap();

    assert_eq!(body, "# Plan\n\nlo primero\n");
}

#[test]
fn sizes_are_weighed_in_decimal_units() {
    assert_eq!(weighed(999), "999 B");
    assert_eq!(weighed(1_500), "1.5 kB");
    assert_eq!(weighed(2_000_000), "2.0 MB");
}

#[test]
fn a_file_that_is_no_hole_is_told_as_unreadable() {
    let room = tempfile::tempdir().unwrap();
    let plain = room.path().join("a.png");
    std::fs::write(&plain, b"x").unwrap();

    assert_eq!(unopened(&plain, "attachments/a.png").code, "cannotRead");
}

struct Provider {
    root: PathBuf,
    asked: Mutex<Vec<String>>,
}

impl Provider {
    fn at(root: PathBuf) -> Self {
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

struct Machine {
    desk: Ledger,
    carrier: Arc<Cloud>,
    here: Here,
}

impl Machine {
    fn at(room: &Path, name: &str, remote: &Arc<Provider>) -> Self {
        let base = room.join(name);
        let paths = Paths::new(base.join("data"), base.join("config"));
        let desk = Ledger::open(paths.clone()).unwrap();
        let remote: Arc<dyn Remote> = remote.clone();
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

    fn vouches_for(&self, other: &Machine) {
        let whose = other.desk.config().device_id.clone();
        let shown = tisty_core::signing::mine(other.desk.paths(), &whose)
            .as_ref()
            .map(tisty_core::signing::shown)
            .expect("a key");
        tisty_core::vouched::confirm(self.desk.paths().data(), &whose, &shown);
    }

    fn carry(&self, way: Way, holds: Holds) -> tisty_carrier::Moved {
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

    fn looking(&mut self, reference: &str) -> Where {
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

fn an_attachment_up_in_the_cloud(room: &Path) -> (Machine, Machine, String, Vec<u8>) {
    let remote = Arc::new(Provider::at(room.join("provider")));
    let mut desktop = Machine::at(room, "desktop", &remote);
    let phone = Machine::at(room, "phone", &remote);
    desktop.vouches_for(&phone);
    phone.vouches_for(&desktop);
    let body = b"los bytes de una foto".to_vec();
    let source = room.join("foto-source.png");
    std::fs::write(&source, &body).unwrap();
    let kept = tisty_core::attach::keep(
        &source,
        desktop.desk.paths().data(),
        tisty_core::attach::COPIED_IN_DOC,
    )
    .unwrap();
    desktop
        .desk
        .commit_all(vec![kept.told(tisty_core::attach::Via::Window)])
        .unwrap();
    desktop.carry(Way::Both, Holds::Everywhere);
    phone.carry(Way::Pull, Holds::Mine);
    (desktop, phone, kept.at, body)
}

fn vouching() -> impl Fn(&Path, &str, Option<&str>) -> Option<bool> {
    |_, _, _| Some(true)
}

#[test]
fn an_attachment_brought_down_on_demand_stays_through_a_round_that_holds_mine() {
    let room = tempfile::tempdir().unwrap();
    let (_desktop, mut phone, reference, body) = an_attachment_up_in_the_cloud(room.path());
    let on_disk = tisty_core::attach::resolve(&reference, &phone.here.data).unwrap();
    assert!(!on_disk.exists(), "the phone had it before it was opened");
    let at = phone.looking(&reference);
    assert_eq!(at.weight, Some(body.len() as u64));

    let read = attachment(&reference, &at, &vouching()).unwrap();

    assert_eq!(read, body);
    assert!(on_disk.is_file(), "it was not kept after being opened");

    let moved = phone.carry(Way::Both, Holds::Mine);

    assert!(
        moved.let_go.is_empty(),
        "a Mine round let go: {:?}",
        moved.let_go
    );
    assert_eq!(std::fs::read(&on_disk).unwrap(), body);
    let again = attachment(&reference, &phone.looking(&reference), &vouching()).unwrap();
    assert_eq!(again, body);
}

#[test]
fn an_attachment_not_in_the_log_is_not_found_in_the_cloud() {
    let room = tempfile::tempdir().unwrap();
    let (_desktop, mut phone, _, _) = an_attachment_up_in_the_cloud(room.path());
    let at = phone.looking("attachments/nada-0123456789.png");

    let refused = attachment("attachments/nada-0123456789.png", &at, &vouching()).unwrap_err();

    assert_eq!(refused.code, "cloudLater");
}

struct Beside {
    desk: Ledger,
    carrier: tisty_carrier::Folder,
    here: Here,
    reference: String,
    _room: tempfile::TempDir,
}

fn holding_a_big_attachment_beside_a_folder() -> Beside {
    let room = tempfile::tempdir().unwrap();
    let base = room.path().join("desk");
    let paths = Paths::new(base.join("data"), base.join("config"));
    let mut desk = Ledger::open(paths.clone()).unwrap();
    let shared = room.path().join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    let source = room.path().join("video-source.mp4");
    let big = usize::try_from(tisty_core::attach::COPIED_UP_TO).unwrap() + 1;
    std::fs::write(&source, vec![0u8; big]).unwrap();
    let kept =
        tisty_core::attach::keep(&source, paths.data(), tisty_core::attach::COPIED_IN_DOC).unwrap();
    desk.commit_all(vec![kept.told(tisty_core::attach::Via::Window)])
        .unwrap();
    Beside {
        here: Here {
            data: paths.data().to_path_buf(),
            aside: base.join("cache"),
            device: desk.config().device_id.0.clone(),
        },
        carrier: tisty_carrier::Folder::at(shared),
        reference: kept.at,
        desk,
        _room: room,
    }
}

impl Beside {
    fn carry(&self, holds: Holds) -> tisty_carrier::Moved {
        let mut saying = |_| {};
        self.carrier
            .carry(
                &self.here,
                Round {
                    way: Way::Both,
                    alive: &[],
                    holds,
                    saying: &mut saying,
                },
            )
            .unwrap()
    }

    fn here(&self) -> PathBuf {
        tisty_core::attach::resolve(&self.reference, &self.here.data).unwrap()
    }

    fn there(&self) -> PathBuf {
        tisty_core::attach::resolve(&self.reference, self.carrier.place().unwrap()).unwrap()
    }
}

#[test]
fn a_big_attachment_stays_through_a_folder_round_that_holds_mine() {
    let beside = holding_a_big_attachment_beside_a_folder();
    assert!(beside.here().is_file());

    let moved = beside.carry(Holds::Mine);

    assert!(
        moved.let_go.is_empty(),
        "a Mine round let go: {:?}",
        moved.let_go
    );
    assert!(beside.here().is_file(), "the big attachment was let go");
    assert!(beside.desk.state().kept.len() == 1);
}

#[test]
fn a_big_attachment_is_let_go_by_a_folder_round_that_holds_shared() {
    let beside = holding_a_big_attachment_beside_a_folder();

    let moved = beside.carry(Holds::Shared);

    assert_eq!(moved.let_go, std::slice::from_ref(&beside.reference));
    assert!(!beside.here().exists(), "the copy here was not let go");
    assert!(beside.there().is_file(), "the copy up there is missing");
}
