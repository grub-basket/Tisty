use std::path::Path;
use std::sync::Arc;

use tisty_carrier::{Remote, Renew, Secrets, Tokens};
use tisty_core::config::{CloudAt, GOOGLE, ONEDRIVE, WEBDAV};

/// The cloud as the round reaches it, and the tokens behind it so a sign-in can let go of an old one.
pub type Reached = (Arc<dyn Remote>, Arc<Tokens>);

/// Built alike on every platform: only where the token is kept and how it renews come from the holder.
pub fn remote_of(
    home: &Path,
    at: &CloudAt,
    secrets: Arc<dyn Secrets>,
    renew: Arc<dyn Renew>,
    kept_as: &str,
) -> Result<Reached, String> {
    let said = |e: tisty_carrier::Hitch| format!("{e:?}");
    let tokens = Arc::new(Tokens::new(secrets, renew, kept_as, home));
    let remote = match at.provider.as_str() {
        GOOGLE => off_runtime(
            tisty_google::Drive::new(tokens.clone(), tisty_google::DriveAt::google())
                .map_err(said)?
                .for_account(&at.account)
                .owing_at(home),
        ),
        ONEDRIVE => off_runtime(
            tisty_onedrive::OneDrive::new(tokens.clone(), tisty_onedrive::GraphAt::microsoft())
                .map_err(said)?
                .for_account(&at.account)
                .keeping_at(home),
        ),
        WEBDAV => {
            let dav = tisty_webdav::DavAt::of_account(&at.account).map_err(said)?;
            off_runtime(tisty_webdav::WebDav::new(tokens.clone(), dav).map_err(said)?)
        }
        other => return Err(format!("this build does not know the cloud {other}")),
    };
    Ok((remote, tokens))
}

fn off_runtime<R: Remote + 'static>(inner: R) -> Arc<dyn Remote> {
    Arc::new(tisty_carrier::off::OffRuntime(inner))
}

/// How a token renews with the clients this build was made with; a build without one cannot reach that cloud.
pub fn renew_of(provider: &str) -> Result<Arc<dyn Renew>, String> {
    let said = |e: tisty_carrier::Hitch| format!("{e:?}");
    match provider {
        GOOGLE => {
            let client =
                tisty_google::client().ok_or("this build has no access to Google Drive")?;
            let renew = tisty_google::GoogleRenew::new(client, tisty_google::Endpoints::google())
                .map_err(said)?;
            Ok(Arc::new(renew))
        }
        ONEDRIVE => {
            let client = tisty_onedrive::client().ok_or("this build has no access to OneDrive")?;
            let renew =
                tisty_onedrive::MicrosoftRenew::new(client, tisty_onedrive::Endpoints::microsoft())
                    .map_err(said)?;
            Ok(Arc::new(renew))
        }
        WEBDAV => Ok(Arc::new(tisty_webdav::Password)),
        other => Err(format!("this build does not know the cloud {other}")),
    }
}

#[cfg(test)]
#[path = "reach_test.rs"]
mod tests;
