//! Plays the computer that lets a phone in by QR, over a WebDAV folder sealed with a fresh key.
//! `cargo run -p tisty-mobile --example give_by_qr -- <address> <user> <password> <room> [honest|forged] [minutes]`

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tisty_carrier::{Cloud, Hitch, Remote, Round, Sealed, Secrets, Tokens, Way, knock};
use tisty_core::config::Holds;
use tisty_core::event::TaskAdd;
use tisty_core::{Op, Paths};
use tisty_session::{Desk, Ledger};
use tisty_share_proto::cloud::CloudKey;
use tisty_share_proto::handing::{Ask, SigningKey, handed};
use tisty_share_proto::invite::{Invite, Place};
use tisty_share_proto::seed::Seed;

const INVITED_FOR: Duration = Duration::from_secs(5 * 60);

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

fn random32() -> Result<[u8; 32], String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [address, user, password, room, rest @ ..] = args.as_slice() else {
        return Err(
            "usage: give_by_qr <address> <user> <password> <room> [honest|forged] [minutes]".into(),
        );
    };
    let forged = rest.first().is_some_and(|mode| mode == "forged");
    let minutes: u64 = rest.get(1).and_then(|n| n.parse().ok()).unwrap_or(10);
    let room = std::path::PathBuf::from(room);
    let paths = Paths::new(room.join("data"), room.join("config"));
    let mut ledger = Ledger::open(paths.clone()).map_err(|e| e.to_string())?;
    let device = ledger.config().device_id.0.clone();
    let adds = (0..12)
        .map(|n| Op::TaskAdd {
            id: ulid::Ulid::generate(),
            d: TaskAdd::new(format!("sealed task {n:02}"), format!("a{n:02}")),
        })
        .collect();
    ledger.commit_all(adds).map_err(|e| e.to_string())?;

    let dav = tisty_webdav::DavAt::under(address, user).map_err(|e| format!("{e:?}"))?;
    let secrets = Arc::new(Kept(Mutex::new(BTreeMap::from([(
        "refresh".to_string(),
        password.clone(),
    )]))));
    let home = paths.cloud_home("webdav", &dav.account());
    let tokens = Tokens::new(secrets, Arc::new(tisty_webdav::Password), "refresh", &home);
    let place = (dav.account(), dav.shown());
    let server = tisty_webdav::WebDav::new(Arc::new(tokens), dav).map_err(|e| format!("{e:?}"))?;
    let plain: Arc<dyn Remote> = Arc::new(server);

    let cloud = tisty_core::store::identity(paths.store()).map_err(|e| e.to_string())?;
    let key = CloudKey::of(&Seed::from_bytes(&random32()?));
    let sealed = Sealed::opened(plain.clone(), key.clone(), &cloud, &key.named_for(&cloud))
        .ok_or("a fresh key did not name its own cloud")?;
    sealed.mark_it().map_err(|e| format!("{e:?}"))?;
    let here = tisty_carrier::Here::of(&paths, ledger.config());
    let mut saying = |_| {};
    let moved = tisty_carrier::Carrier::carry(
        &Cloud::over(Arc::new(sealed), &home),
        &here,
        Round {
            way: Way::Both,
            alive: &[],
            holds: Holds::Everywhere,
            saying: &mut saying,
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    println!("sealed cloud {cloud} as {device}; sent {}", moved.sent);

    let signer = tisty_core::signing::mine(&paths, &ledger.config().device_id)
        .ok_or("this computer has no signing key")?;
    let until = now() + INVITED_FOR.as_secs() as i64;
    let at = Place {
        provider: "webdav",
        account: &place.0,
        email: &place.1,
    };
    let minted = || {
        Invite::minted(&at, &cloud, &key, &device, &signer.verifying_key(), until)
            .ok_or("no randomness for an invite")
    };
    let invite = minted()?;
    let decoy = minted()?;
    std::fs::write(room.join("invite.txt"), invite.said().as_bytes()).map_err(|e| e.to_string())?;
    std::fs::write(room.join("decoy.txt"), decoy.said().as_bytes()).map_err(|e| e.to_string())?;
    let expired = Invite::minted(
        &at,
        &cloud,
        &key,
        &device,
        &signer.verifying_key(),
        now() - 60,
    )
    .ok_or("no randomness for an invite")?;
    std::fs::write(room.join("expired.txt"), expired.said().as_bytes())
        .map_err(|e| e.to_string())?;
    println!(
        "invite, decoy and expired codes written under {}",
        room.display()
    );

    let answering_with = match forged {
        true => SigningKey::from_bytes(&random32()?),
        false => signer,
    };
    let made = Instant::now();
    let mut spent: Option<String> = None;
    let mut told = BTreeMap::new();
    while made.elapsed() < Duration::from_secs(minutes * 60) {
        let knocks = match knock::knocks(&*plain, &home) {
            Ok(knocks) => knocks,
            Err(why) => {
                println!("the knocks could not be listed this turn: {why:?}");
                Vec::new()
            }
        };
        for one in knocks {
            let Some(ask) = one.ask else { continue };
            let verdict = judged(&invite, &decoy, &cloud, &ask, made, &mut spent);
            if told.insert(ask.sig.clone(), verdict) != Some(verdict) {
                println!("{} asked as {:?}: {verdict}", ask.device, ask.name);
            }
            if verdict != "let in" {
                continue;
            }
            if knock::answered(&*plain, &home, &ask.device)
                .map_err(|e| format!("{e:?}"))?
                .is_some()
            {
                continue;
            }
            let answer = handed(&ask, &key, &device, &answering_with)
                .ok_or("the key could not be sealed for the phone")?;
            knock::answer(&*plain, &home, &ask.device, &answer).map_err(|e| format!("{e:?}"))?;
            println!(
                "answered {} ({})",
                ask.device,
                if forged { "forged" } else { "honest" }
            );
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    Ok(())
}

fn judged(
    invite: &Invite,
    decoy: &Invite,
    cloud: &str,
    ask: &Ask,
    made: Instant,
    spent: &mut Option<String>,
) -> &'static str {
    if !ask.holds() || ask.cloud != cloud {
        return "refused: not an ask for this cloud";
    }
    if decoy.proves(ask) {
        return "refused: proved with another code";
    }
    if !invite.proves(ask) {
        return "refused: no proof";
    }
    match spent {
        Some(sig) if *sig == ask.sig => "let in",
        Some(_) => "refused: the code was already spent",
        None if made.elapsed() > INVITED_FOR => "refused: the code expired",
        None => {
            *spent = Some(ask.sig.clone());
            "let in"
        }
    }
}
