use std::path::PathBuf;
use std::sync::Arc;

use tisty_carrier::{Cloud, Hitch, Remote, Secrets, Shared, Tokens};
use tisty_core::config::{CloudAt, WEBDAV};
use tisty_core::{Config, Paths};
use tisty_session::knock::Door;
use tisty_share_proto::cloud::CloudKey;

pub const KEPT_AS: &str = "refresh";
const KEY: &str = "key";

pub fn shelf(paths: &Paths) -> PathBuf {
    paths.config().join("sealed")
}

pub fn tokens_of(paths: &Paths, at: &CloudAt) -> Result<Arc<dyn Secrets>, Hitch> {
    crate::platform::secrets(&shelf(paths), &scope_of(at))
}

fn keys_of(paths: &Paths, cloud: &str) -> Result<Arc<dyn Secrets>, Hitch> {
    crate::platform::secrets(&shelf(paths), &format!("cloud-{cloud}"))
}

// A WebDAV account is a whole address, too long and too loose to name a file.
fn scope_of(at: &CloudAt) -> String {
    format!(
        "{}-{}",
        at.provider,
        tisty_core::attach::printed(at.account.as_bytes())
    )
}

pub fn home_of(paths: &Paths, at: &CloudAt) -> PathBuf {
    paths.cloud_home(&at.provider, &at.account)
}

pub fn plain(paths: &Paths, at: &CloudAt) -> Result<Arc<dyn Remote>, String> {
    if at.provider != WEBDAV {
        return Err(format!("the phone does not reach {} yet", at.provider));
    }
    plain_over(
        paths,
        at,
        tokens_of(paths, at).map_err(|e| format!("{e:?}"))?,
    )
}

fn plain_over(
    paths: &Paths,
    at: &CloudAt,
    secrets: Arc<dyn Secrets>,
) -> Result<Arc<dyn Remote>, String> {
    if at.provider != WEBDAV {
        return Err(format!("the phone does not reach {} yet", at.provider));
    }
    let dav = tisty_webdav::DavAt::of_account(&at.account).map_err(|e| format!("{e:?}"))?;
    let tokens = Arc::new(Tokens::new(
        secrets,
        Arc::new(tisty_webdav::Password),
        KEPT_AS,
        home_of(paths, at),
    ));
    let server = tisty_webdav::WebDav::new(tokens, dav).map_err(|e| format!("{e:?}"))?;
    Ok(Arc::new(tisty_carrier::off::OffRuntime(server)))
}

pub fn carrier(
    paths: &Paths,
    at: &CloudAt,
    sealed: Option<(&str, &str)>,
) -> Result<Shared, String> {
    let home = home_of(paths, at);
    tisty_carrier::off::away(|| {
        let inner = plain(paths, at)?;
        let remote: Arc<dyn Remote> = match sealed {
            Some((cloud, named)) => Arc::new(
                tisty_carrier::Sealed::opened(
                    inner,
                    kept_key(paths, cloud).ok_or("this phone holds no key for the sealed cloud")?,
                    cloud,
                    named,
                )
                .ok_or("the key this phone was handed does not open the cloud the log names")?,
            ),
            None => inner,
        };
        Ok::<Shared, String>(Arc::new(Cloud::over(remote, &home)))
    })
}

pub fn kept_key(paths: &Paths, cloud: &str) -> Option<CloudKey> {
    let said = keys_of(paths, cloud).ok()?.read(KEY).ok()??;
    CloudKey::from_text(&said)
}

pub fn keep_key(paths: &Paths, cloud: &str, key: &CloudKey) -> Result<(), String> {
    keys_of(paths, cloud)
        .and_then(|kept| kept.write(KEY, &key.to_text()))
        .map_err(|e| format!("{e:?}"))
}

/// Reached with a password held only in memory, so one that never let this phone in is never kept.
pub fn door(
    paths: &Paths,
    config: &Config,
    at: &CloudAt,
    cloud: &str,
    held: Arc<dyn Secrets>,
) -> Result<Door, String> {
    Ok(Door {
        paths: paths.clone(),
        device: config.device_id.clone(),
        cloud: cloud.to_string(),
        plain: plain_over(paths, at, held)?,
        home: home_of(paths, at),
    })
}

#[cfg(test)]
#[path = "reaching_test.rs"]
mod tests;
