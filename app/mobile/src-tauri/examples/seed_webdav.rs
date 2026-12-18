//! Fills a WebDAV folder as a desktop would, so a phone has a real store to bring home.
//! `cargo run -p tisty-mobile --example seed_webdav -- <address> <user> <password> <room> [tasks] [docs] [rings]`
//! The first `rings` tasks ring two, four, six… minutes from now, to try the phone's reminders.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use tisty_carrier::{Cloud, Hitch, Round, Secrets, Tokens, Way};
use tisty_core::config::Holds;
use tisty_core::event::{DocAdd, Said, TaskAdd};
use tisty_core::{DateSpec, Op, Paths};
use tisty_session::{Desk, Ledger};

struct Kept(Mutex<BTreeMap<String, String>>);

impl Secrets for Kept {
    fn read(&self, key: &str) -> Result<Option<String>, Hitch> {
        Ok(self
            .0
            .lock()
            .map_err(|_| Hitch::Broke("poisoned".into()))?
            .get(key)
            .cloned())
    }
    fn write(&self, key: &str, value: &str) -> Result<(), Hitch> {
        self.0
            .lock()
            .map_err(|_| Hitch::Broke("poisoned".into()))?
            .insert(key.into(), value.into());
        Ok(())
    }
    fn forget(&self, key: &str) -> Result<(), Hitch> {
        self.0
            .lock()
            .map_err(|_| Hitch::Broke("poisoned".into()))?
            .remove(key);
        Ok(())
    }
}

fn doc_added(file: &str, body: &str, order: &str) -> Op {
    Op::DocAdd {
        id: ulid::Ulid::generate(),
        d: DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: None,
            said: Some(Said::of(body)),
            file: file.to_string(),
            order: order.to_string(),
            folder: None,
            page_of: None,
            task_of: None,
            edited: None,
        },
    }
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [address, user, password, room, rest @ ..] = args.as_slice() else {
        return Err(
            "usage: seed_webdav <address> <user> <password> <room> [tasks] [docs] [rings]".into(),
        );
    };
    let count = |at: usize, or: usize| rest.get(at).and_then(|n| n.parse().ok()).unwrap_or(or);
    let (tasks, docs, rings) = (count(0, 300), count(1, 40), count(2, 0));
    let system = jiff::tz::TimeZone::system();
    let (here, zone) = match system.iana_name() {
        Some(name) => (system.clone(), name.to_string()),
        None => (jiff::tz::TimeZone::UTC, "UTC".to_string()),
    };
    let now = jiff::Timestamp::now();
    let room = std::path::PathBuf::from(room);
    let paths = Paths::new(room.join("data"), room.join("config"));
    let mut ledger = Ledger::open(paths.clone()).map_err(|e| e.to_string())?;

    let adds = (0..tasks)
        .map(|n| {
            let mut d = TaskAdd::new(format!("seeded task {n:04}"), format!("a{n:04}"));
            if n < rings {
                let minutes = 2 * (i64::try_from(n).unwrap_or(0) + 1);
                let at = (now + jiff::SignedDuration::from_mins(minutes))
                    .to_zoned_datetime(here.clone())
                    .datetime();
                d.reminders = vec![DateSpec::fixed(at, zone.clone())];
            }
            Op::TaskAdd {
                id: ulid::Ulid::generate(),
                d,
            }
        })
        .collect();
    ledger.commit_all(adds).map_err(|e| e.to_string())?;
    for n in 0..docs {
        let file = format!("seeded-{n:04}");
        let title = format!("Seeded document {n:04}");
        let body = format!(
            "# {title}\n\n{}\n",
            "A line the phone reads back. ".repeat(40)
        );
        tisty_core::docs::create_named(&paths.docs(), &file, &body).map_err(|e| e.to_string())?;
        ledger
            .commit(doc_added(&file, &body, &format!("a{n:04}")))
            .map_err(|e| e.to_string())?;
    }

    let dav = tisty_webdav::DavAt::under(address, user).map_err(|e| format!("{e:?}"))?;
    let secrets = Arc::new(Kept(Mutex::new(BTreeMap::from([(
        "refresh".to_string(),
        password.clone(),
    )]))));
    let home = paths.cloud_home("webdav", &dav.account());
    let tokens = Tokens::new(secrets, Arc::new(tisty_webdav::Password), "refresh", &home);
    let server = tisty_webdav::WebDav::new(Arc::new(tokens), dav).map_err(|e| format!("{e:?}"))?;
    let cloud = Cloud::over(Arc::new(server), &home);
    let here = tisty_carrier::Here::of(&paths, ledger.config());
    let mut saying = |_| {};
    let moved = tisty_carrier::Carrier::carry(
        &cloud,
        &here,
        Round {
            way: Way::Both,
            alive: &[],
            holds: Holds::Everywhere,
            saying: &mut saying,
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    let shown = tisty_core::signing::mine(&paths, &ledger.config().device_id)
        .as_ref()
        .map(tisty_core::signing::shown)
        .unwrap_or_default();
    println!(
        "seeded {tasks} tasks and {docs} documents as {} ({shown}); sent {}",
        ledger.config().device_id.0,
        moved.sent
    );
    Ok(())
}
