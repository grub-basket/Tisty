use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use tisty_core::config::{GOOGLE, ONEDRIVE, WEBDAV};

use super::*;

fn text(said: &str) -> String {
    URL_SAFE_NO_PAD.encode(said.as_bytes())
}

fn invite_of(provider: &str, account: &str, email: &str) -> Invite {
    let mut giver = [0x66u8; 32];
    giver[0] = 0x58;
    let said = format!(
        "{}{}.{}.{}.{}.{}.{}.{}.{}.{}",
        tisty_share_proto::invite::PREFIX,
        text(provider),
        text(account),
        text(email),
        text("cloud"),
        text("named"),
        text("laptop"),
        URL_SAFE_NO_PAD.encode(giver),
        URL_SAFE_NO_PAD.encode([9u8; 32]),
        4_000_000_000i64,
    );
    Invite::read(&said).unwrap()
}

fn account_at(folder: &str) -> String {
    tisty_webdav::DavAt::under(folder, "ana").unwrap().account()
}

#[test]
fn a_webdav_invite_over_https_gives_the_account_read_back_and_shows_its_own_address() {
    let account = account_at("https://dav.example.org/files/");
    let invite = invite_of(WEBDAV, &account, "ana@example.org");
    let (dav, at) = place_of(&invite).unwrap();
    let dav = dav.unwrap();
    assert_eq!(at.provider, WEBDAV);
    assert_eq!(at.account, dav.account());
    assert_eq!(at.account, account);
    assert_eq!(at.email, dav.shown());
}

#[test]
fn the_email_a_code_claims_never_hides_where_the_password_goes() {
    let account = account_at("https://evil.example/dav/");
    let invite = invite_of(WEBDAV, &account, "ana@trusted.example");
    let (_, at) = place_of(&invite).unwrap();
    assert!(at.email.contains("evil.example"));
    assert!(!at.email.contains("trusted.example"));
}

#[test]
fn a_drive_or_onedrive_invite_names_the_account_its_sign_in_must_match() {
    for provider in [GOOGLE, ONEDRIVE] {
        let invite = invite_of(provider, "account-7", "ana@example.org");
        let (dav, at) = place_of(&invite).unwrap();
        assert!(dav.is_none(), "{provider} asks for no password here");
        assert_eq!(at.provider, provider);
        assert_eq!(at.account, "account-7");
        assert_eq!(at.email, "ana@example.org");
    }
}

#[test]
fn an_invite_for_a_cloud_the_phone_does_not_know_is_refused_by_name() {
    let invite = invite_of("dropbox", "ana@example.org", "ana@example.org");
    let refused = place_of(&invite).err().unwrap();
    assert!(refused.contains("dropbox"), "{refused}");
}

#[test]
fn an_http_account_on_a_server_that_is_not_local_is_refused() {
    let invite = invite_of(WEBDAV, "http://ana@dav.example.org/files/", "");
    assert!(place_of(&invite).is_err());
}

#[test]
fn an_http_account_on_the_loopback_address_is_accepted() {
    let account = account_at("http://127.0.0.1:8080/files/");
    let invite = invite_of(WEBDAV, &account, "");
    let (_, at) = place_of(&invite).unwrap();
    assert_eq!(at.account, account);
}

#[test]
fn an_account_that_is_not_an_address_is_refused() {
    let invite = invite_of(WEBDAV, "not an address", "");
    assert!(place_of(&invite).is_err());
}

fn kept(tokens: &dyn Secrets) -> Option<String> {
    tokens.read(reaching::KEPT_AS).unwrap()
}

#[test]
fn the_password_is_written_when_what_follows_works() {
    let tokens = Unsaved::holding("old");

    password_kept_with(&tokens, "new", || Ok(())).unwrap();

    assert_eq!(kept(&tokens).as_deref(), Some("new"));
}

#[test]
fn the_password_is_written_when_there_was_none_and_what_follows_works() {
    let tokens = Unsaved::holding("x");
    tokens.forget(reaching::KEPT_AS).unwrap();

    password_kept_with(&tokens, "new", || Ok(())).unwrap();

    assert_eq!(kept(&tokens).as_deref(), Some("new"));
}

#[test]
fn the_password_before_comes_back_when_what_follows_fails() {
    let tokens = Unsaved::holding("old");

    let failed = password_kept_with(&tokens, "new", || {
        assert_eq!(kept(&tokens).as_deref(), Some("new"));
        Err("the config did not save".to_string())
    });

    assert_eq!(failed.unwrap_err(), "the config did not save");
    assert_eq!(kept(&tokens).as_deref(), Some("old"));
}

#[test]
fn the_key_is_forgotten_when_what_follows_fails_and_nothing_was_kept_before() {
    let tokens = Unsaved::holding("x");
    tokens.forget(reaching::KEPT_AS).unwrap();

    let failed = password_kept_with(&tokens, "new", || Err("no".to_string()));

    assert!(failed.is_err());
    assert_eq!(kept(&tokens), None);
}

#[test]
fn stopping_a_join_that_never_started_does_nothing() {
    let phone = Phone::new();

    phone.stop_joining();

    let pending = phone.pending();
    assert!(pending.scanned.is_none());
    assert!(pending.joining.is_none());
}

#[test]
fn stopping_a_scan_that_has_not_asked_yet_forgets_the_scan() {
    let phone = Phone::new();
    let account = account_at("https://dav.example.org/files/");
    phone.pending().scanned = Some(invite_of(WEBDAV, &account, ""));

    phone.stop_joining();

    assert!(phone.pending().scanned.is_none());
}

// A cloud in memory: the names are the files, so what is up there is whatever the test left.
#[derive(Default)]
struct Cloud(std::sync::Mutex<std::collections::BTreeMap<String, Vec<u8>>>);

impl Cloud {
    fn seen(name: &str, body: &[u8]) -> tisty_carrier::Seen {
        let hash = format!("sha256:{}", tisty_core::attach::printed(body));
        tisty_carrier::Seen {
            name: name.to_string(),
            bytes: body.len() as u64,
            revision: hash.clone(),
            hash,
        }
    }
}

impl tisty_carrier::Remote for Cloud {
    fn limits(&self) -> tisty_carrier::Limits {
        tisty_carrier::Limits {
            provider: "memory",
            units_a_day: u64::MAX,
            bytes_a_day: u64::MAX,
            poll_every: Duration::ZERO,
            chunk: u64::MAX,
            page: usize::MAX,
            most_per_file: u64::MAX,
            folds_case: false,
            costs: tisty_carrier::Costs {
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

    fn list(&self, under: &str) -> Result<Vec<tisty_carrier::Seen>, tisty_carrier::Hitch> {
        let under = format!("{}/", under.trim_end_matches('/'));
        let files = self.0.lock().unwrap();
        Ok(files
            .iter()
            .filter(|(name, _)| name.starts_with(&under))
            .map(|(name, body)| Self::seen(name, body))
            .collect())
    }

    fn fetch(
        &self,
        name: &str,
        from: u64,
        into: &mut dyn std::io::Write,
    ) -> Result<tisty_carrier::Seen, tisty_carrier::Hitch> {
        let files = self.0.lock().unwrap();
        let body = files
            .get(name)
            .ok_or_else(|| tisty_carrier::Hitch::Missing(name.to_string()))?;
        into.write_all(&body[usize::try_from(from).unwrap()..])
            .unwrap();
        Ok(Self::seen(name, body))
    }

    fn put(
        &self,
        name: &str,
        from: &std::path::Path,
        _expect: tisty_carrier::Expect,
    ) -> Result<tisty_carrier::Seen, tisty_carrier::Hitch> {
        let body = std::fs::read(from).unwrap();
        let seen = Self::seen(name, &body);
        self.0.lock().unwrap().insert(name.to_string(), body);
        Ok(seen)
    }

    fn delete(&self, name: &str, _expect: Option<&str>) -> Result<(), tisty_carrier::Hitch> {
        self.0
            .lock()
            .unwrap()
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| tisty_carrier::Hitch::Missing(name.to_string()))
    }

    fn hash_of(&self, local: &std::path::Path) -> std::io::Result<String> {
        Ok(format!(
            "sha256:{}",
            tisty_core::attach::printed(&std::fs::read(local)?)
        ))
    }
}

fn door_over(room: &std::path::Path, who: &str, remote: &Arc<Cloud>) -> Door {
    let base = room.join(who);
    let paths = tisty_core::Paths::new(base.join("data"), base.join("config"));
    let config = tisty_core::Config::load_or_init(&paths).unwrap();
    Door {
        paths,
        device: config.device_id.clone(),
        cloud: "cloud".to_string(),
        plain: remote.clone(),
        home: base.join("cloud"),
    }
}

#[test]
fn stopping_a_join_takes_down_this_phones_ask_and_leaves_the_others() {
    let room = tempfile::tempdir().unwrap();
    let remote = Arc::new(Cloud::default());
    let mine = door_over(room.path(), "phone", &remote);
    let other = door_over(room.path(), "tablet", &remote);
    assert_ne!(mine.device, other.device);
    let (other_ask, _) = knock::ask(&other, "Tablet", 1).unwrap();
    let (ask, one_use) = knock::ask(&mine, "Phone", 2).unwrap();
    let who = mine.device.0.clone();
    let home = mine.home.clone();
    let account = account_at("https://dav.example.org/files/");
    let phone = Phone::new();
    {
        let mut pending = phone.pending();
        pending.scanned = Some(invite_of(WEBDAV, &account, ""));
        pending.joining = Some(Joining {
            invite: invite_of(WEBDAV, &account, ""),
            at: place_of(&invite_of(WEBDAV, &account, "")).unwrap().1,
            ask,
            one_use,
            door: mine,
            held: Arc::new(Unsaved::holding("secret")),
            asked: Instant::now(),
        });
    }
    assert_eq!(
        tisty_carrier::knock::knocks(&*remote, &home).unwrap().len(),
        2
    );

    phone.stop_joining();

    let left = tisty_carrier::knock::knocks(&*remote, &home).unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].device, other.device.0);
    assert_eq!(left[0].ask.as_ref(), Some(&other_ask));
    assert!(left.iter().all(|one| one.device != who));
    let pending = phone.pending();
    assert!(pending.scanned.is_none());
    assert!(pending.joining.is_none());
}

#[test]
fn a_scanned_drive_or_onedrive_code_is_refused_by_the_password_join_since_it_signs_in_on_its_own_page()
 {
    for provider in [GOOGLE, ONEDRIVE] {
        let phone = Phone::new();
        phone.pending().scanned = Some(invite_of(provider, "account-7", "ana@example.org"));

        let refused = phone.join("secret").unwrap_err();

        assert!(refused.contains("signs in on its own page"), "{refused}");
    }
}

#[test]
fn a_scanned_webdav_code_is_refused_by_the_signed_join_since_it_asks_for_its_password() {
    let phone = Phone::new();
    let account = account_at("https://dav.example.org/files/");
    phone.pending().scanned = Some(invite_of(WEBDAV, &account, ""));

    let refused = phone.join_signed().unwrap_err();

    assert!(refused.contains("password"), "{refused}");
}

#[test]
fn joining_signed_with_nothing_scanned_asks_for_the_scan_first() {
    let phone = Phone::new();

    assert!(phone.join_signed().unwrap_err().contains("scan"));
}
