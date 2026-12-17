use std::collections::BTreeMap;
use std::sync::Mutex;

use tisty_carrier::{Hitch, Renewed};

use super::*;

#[derive(Default)]
struct Held(Mutex<BTreeMap<String, String>>);

impl Secrets for Held {
    fn read(&self, key: &str) -> Result<Option<String>, Hitch> {
        Ok(self.0.lock().unwrap().get(key).cloned())
    }
    fn write(&self, key: &str, value: &str) -> Result<(), Hitch> {
        self.0.lock().unwrap().insert(key.into(), value.into());
        Ok(())
    }
    fn forget(&self, key: &str) -> Result<(), Hitch> {
        self.0.lock().unwrap().remove(key);
        Ok(())
    }
}

struct Never;

impl Renew for Never {
    fn renew(&self, _: &str) -> Result<Renewed, Hitch> {
        Err(Hitch::Lost)
    }
}

fn at(provider: &str, account: &str) -> CloudAt {
    CloudAt {
        provider: provider.into(),
        account: account.into(),
        email: "someone@example.com".into(),
    }
}

#[test]
fn each_cloud_the_app_names_is_built_and_one_it_does_not_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let dav = tisty_webdav::DavAt::under("https://dav.example.com/remote.php/dav/files/me", "me")
        .unwrap()
        .account();
    for at in [
        at(GOOGLE, "google-account"),
        at(ONEDRIVE, "onedrive-account"),
        at(WEBDAV, &dav),
    ] {
        let built = remote_of(
            home.path(),
            &at,
            Arc::new(Held::default()),
            Arc::new(Never),
            "refresh",
        );
        assert!(
            built.is_ok(),
            "{} was not built: {:?}",
            at.provider,
            built.err()
        );
    }
    let unknown = remote_of(
        home.path(),
        &at("dropbox", "x"),
        Arc::new(Held::default()),
        Arc::new(Never),
        "refresh",
    );
    assert!(unknown.is_err());
}

#[test]
fn webdav_renews_with_the_password_alone_and_an_unknown_cloud_is_refused() {
    assert!(renew_of(WEBDAV).is_ok());
    assert!(renew_of("dropbox").is_err());
}
