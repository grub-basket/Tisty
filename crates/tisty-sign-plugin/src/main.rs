use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use jiff::Timestamp;
use tisty_core::Paths;
use tisty_core::config::Config;
use tisty_core::guide_seal::MAKER_ROOT;
use tisty_plugin::manifest;
use tisty_plugin::package::{Package, REVIEW};
use tisty_plugin::trust::{Level, Review, reviewed};
use tisty_share_proto::identity::{Certificate, Root, ShareKey};
use tisty_sharing::{certified_by, signer};

// Public on purpose: what it signs installs only in a dev build or a test, never in a release.
const TEST_ROOT_SEED: [u8; 32] = [0x54; 32];
const TEST_SHARE_SEED: [u8; 32] = [0x55; 32];

fn plugin_dir(id: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../plugins/{id}"))
}

fn gather(root: &Path, at: &Path, into: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    let entries = std::fs::read_dir(at).map_err(|e| format!("{}: {e}", at.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            gather(root, &path, into)?;
            continue;
        }
        let name = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        into.insert(name, bytes);
    }
    Ok(())
}

fn tested() -> (ShareKey, Certificate) {
    let share = ShareKey::from_bytes(&TEST_SHARE_SEED);
    let since = Timestamp::from_second(1_767_225_600).unwrap_or(Timestamp::UNIX_EPOCH);
    let certificate = Root::from_bytes(&TEST_ROOT_SEED).certify(&share.public(), since);
    (share, certificate)
}

fn makers() -> Result<(ShareKey, Certificate), String> {
    let paths = Paths::resolve().map_err(|e| format!("no home for Tisty here: {e}"))?;
    let config = Config::load(&paths.config_file())
        .map_err(|e| format!("this Tisty's settings could not be read: {e}"))?
        .ok_or("Tisty was never opened on this machine")?;
    let state = tisty_core::cache::project(&paths.store(), paths.cache())
        .map_err(|e| format!("this Tisty's history could not be read: {e}"))?;
    let (key, certificate) =
        signer(&paths, &state, &config.device_id).ok_or("this machine answers to no root")?;
    certified_by(&certificate, MAKER_ROOT)
        .ok_or("only the maker's root reviews an official plugin")?;
    Ok((key, certificate))
}

pub fn review_of(id: &str, key: &ShareKey, certificate: &Certificate) -> Result<Review, String> {
    let built = plugin_dir(id).join("package");
    let mut contents = BTreeMap::new();
    gather(&built, &built, &mut contents)?;
    let package = Package::from_contents(contents).map_err(|e| format!("{id}: {e}"))?;
    let manifest = manifest::read(package.manifest()).map_err(|e| format!("{id}: {e}"))?;
    reviewed(key, certificate, Level::Reviewed, &manifest, &package)
        .ok_or_else(|| format!("{id} could not be signed"))
}

fn signed(args: &[String]) -> Result<String, String> {
    let test = args.iter().any(|one| one == "--test");
    let id = args
        .iter()
        .find(|one| !one.starts_with("--"))
        .ok_or("name the plugin to sign: tisty-sign-plugin <id> [--test]")?;
    let (key, certificate) = if test { tested() } else { makers()? };
    let review = review_of(id, &key, &certificate)?;
    let mut said = serde_json::to_string_pretty(&review).map_err(|e| e.to_string())?;
    said.push('\n');
    std::fs::write(plugin_dir(id).join(REVIEW), said)
        .map_err(|e| format!("the review could not be written: {e}"))?;
    Ok(format!(
        "{id} is reviewed{}",
        if test { " with the test key" } else { "" }
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match signed(&args) {
        Ok(done) => {
            println!("{done}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "main_test.rs"]
mod tests;
