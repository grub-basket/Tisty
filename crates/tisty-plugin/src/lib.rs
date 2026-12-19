pub mod api;
pub mod archive;
pub mod bridge;
pub mod bundled;
pub mod contributes;
pub mod guide;
pub mod health;
pub mod install;
pub mod locale;
pub mod manifest;
pub mod own;
pub mod package;
pub mod permission;
pub mod record;
pub mod safe;
pub mod share;
pub mod targets;
pub mod theme;
pub mod trust;
pub mod untouchable;
pub mod update;

use std::collections::BTreeMap;

use semver::Version;
use tisty_share_proto::identity::Revocation;

use crate::manifest::{Manifest, Permission};
use crate::package::Package;
use crate::permission::Class;
use crate::trust::{Provenance, Roots, SealFault};

// Ids of Tisty's own plugins: anyone else claiming one would pass for them.
pub const RESERVED_IDS: &[&str] = &["tisty", "agentes", "cerebro"];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the .zip cannot be read: {0}")]
    ArchiveUnreadable(String),
    #[error("the .zip holds a link, {0}, and a plugin carries only files")]
    ArchiveLink(String),
    #[error("the .zip is past the {0} limit")]
    ArchiveTooBig(&'static str),
    #[error("the package has no manifest.json, or it does not match its own entry")]
    NoManifest,
    #[error("the package names a path that cannot be a file under its folder: {0}")]
    BadPath(String),
    #[error("two paths of the package are the same file on Windows: {0}")]
    SamePath(String),
    #[error("the package's hash of {0} is not a sha256")]
    BadHash(String),
    #[error("the manifest cannot be read: {0}")]
    Unreadable(String),
    #[error("the id {0:?} is not 3 to 40 lowercase letters, digits and single dashes")]
    BadId(String),
    #[error("the name {0:?} is empty, too long or carries control characters")]
    BadName(String),
    #[error("the description is empty, too long or carries control characters")]
    BadDescription,
    #[error("the version {0:?} is not SemVer")]
    BadVersion(String),
    #[error("the api {0:?} is not a plain SemVer version")]
    ApiUnreadable(String),
    #[error("Tisty does not serve major {} of the api", .0.major)]
    ApiMajor(Version),
    #[error("the api {0} is newer than this Tisty")]
    ApiAhead(Version),
    #[error("Tisty has no permission called {0:?}")]
    UnknownPermission(String),
    #[error("{id} is declared {declared:?}, but Tisty holds it {}", class.name())]
    WrongClass {
        id: String,
        declared: String,
        class: Class,
    },
    #[error("the id {0:?} belongs to a plugin of Tisty and needs its review to install")]
    ReservedId(String),
    #[error("{0} can only be asked for as optional")]
    MustBeOptional(String),
    #[error("{id} does not take or is missing {field}")]
    Unfitting { id: String, field: &'static str },
    #[error("the host {0:?} is not a plain lowercase name, or it is repeated")]
    BadHost(String),
    #[error(
        "the file outside Tisty {0:?} is no pattern Tisty takes, names a file no plugin reaches, or is repeated"
    )]
    BadTarget(String),
    #[error("the plugin names more than {0} files outside Tisty")]
    TooManyTargets(usize),
    #[error("{0} is asked for twice")]
    Repeated(String),
    #[error("the theme sets no token")]
    EmptyTheme,
    #[error("Tisty has no theme token called {0:?}")]
    UnknownToken(String),
    #[error("{token} in {mode} is not a #rrggbb colour, or its alpha does not fit the token")]
    BadColor {
        mode: &'static str,
        token: &'static str,
    },
    #[error("the {0} theme sets only part of the surfaces, text and accent, which go together")]
    PartPalette(&'static str),
    #[error("{text} does not read on {surface} in the {mode} theme")]
    LowContrast {
        mode: &'static str,
        text: &'static str,
        surface: &'static str,
    },
    #[error("{0} is risky or critical and its warning was not accepted")]
    WarningUnread(String),
    #[error("{0} is installed already: it changes through an update")]
    AlreadyInstalled(String),
    #[error("{0} was not declared as an optional permission within the ceiling")]
    NotOffered(String),
    #[error("the update is for {0}, not for the plugin installed")]
    OtherPlugin(String),
    #[error("the update's version {0} is not newer than the one installed")]
    NotNewer(String),
    #[error("the update comes from {incoming:?}, below the {installed:?} it was installed from")]
    LowerProvenance {
        installed: Provenance,
        incoming: Provenance,
    },
    #[error("{file} does not hold: {fault:?}")]
    Seal {
        file: &'static str,
        fault: SealFault,
    },
    #[error("{id} is required and {} is above what a {provenance:?} plugin may ask for", class.name())]
    OverCeiling {
        id: String,
        class: Class,
        provenance: Provenance,
    },
    #[error("mcp.guide is asked for and the package has no guide.md")]
    GuideMissing,
    #[error("the package carries a guide and does not ask for mcp.guide")]
    GuideUnasked,
    #[error("{file} cannot be a guide: {why}")]
    BadGuide { file: String, why: &'static str },
    #[error("{file} cannot be read as the plugin's words: {why}")]
    BadLocale { file: String, why: &'static str },
    #[error("the plugin adds {kind} and does not ask for {permission}")]
    ContributionUnasked {
        kind: &'static str,
        permission: &'static str,
    },
    #[error("the plugin adds more than {most} {kind}")]
    TooManyContributions { kind: &'static str, most: usize },
    #[error("{key} of its {kind} cannot be added: {why}")]
    BadContribution {
        kind: &'static str,
        key: String,
        why: &'static str,
    },
    #[error("the package has no {0}, which its manifest opens")]
    EntryMissing(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admission {
    manifest: Manifest,
    provenance: Provenance,
    print: String,
    guides: BTreeMap<String, String>,
    locales: locale::Locales,
    offered: Vec<Permission>,
    withheld: Vec<Permission>,
}

impl Admission {
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn provenance(&self) -> Provenance {
        self.provenance
    }

    pub fn print(&self) -> &str {
        &self.print
    }

    pub fn guides(&self) -> &BTreeMap<String, String> {
        &self.guides
    }

    pub fn locales(&self) -> &locale::Locales {
        &self.locales
    }

    pub fn offered(&self) -> &[Permission] {
        &self.offered
    }

    pub fn is_official(&self) -> bool {
        RESERVED_IDS.contains(&self.manifest.id.as_str()) && self.provenance >= Provenance::Reviewed
    }

    pub fn required(&self) -> impl Iterator<Item = &Permission> {
        self.offered.iter().filter(|one| one.required)
    }

    pub fn optional(&self) -> impl Iterator<Item = &Permission> {
        self.offered.iter().filter(|one| !one.required)
    }

    pub fn withheld(&self) -> &[Permission] {
        &self.withheld
    }
}

pub fn admit(
    package: &Package,
    roots: Roots<'_>,
    revoked: &[Revocation],
) -> Result<Admission, Refusal> {
    let manifest = manifest::read(package.manifest())?;
    let provenance = trust::vouched(&manifest, package, roots, revoked)?;
    if RESERVED_IDS.contains(&manifest.id.as_str()) && provenance < Provenance::Reviewed {
        return Err(Refusal::ReservedId(manifest.id));
    }
    let guides = guides(&manifest, package)?;
    let locales = locale::read(&manifest, package)?;
    if let Some(missing) = manifest
        .contributes
        .entries()
        .into_iter()
        .find(|entry| !package.files().contains_key(*entry))
    {
        return Err(Refusal::EntryMissing(missing.to_owned()));
    }
    let mut offered = Vec::new();
    let mut withheld = Vec::new();
    for permission in &manifest.permissions {
        if provenance.allows(permission.rule) {
            offered.push(permission.clone());
        } else if permission.required {
            return Err(Refusal::OverCeiling {
                id: permission.rule.id.to_owned(),
                class: permission.rule.class,
                provenance,
            });
        } else {
            withheld.push(permission.clone());
        }
    }
    Ok(Admission {
        manifest,
        provenance,
        print: package.print(),
        guides,
        locales,
        offered,
        withheld,
    })
}

fn guides(manifest: &Manifest, package: &Package) -> Result<BTreeMap<String, String>, Refusal> {
    let guides: BTreeMap<String, String> = package
        .files()
        .iter()
        .filter(|(path, _)| guide::is_guide(path))
        .map(|(path, print)| (path.clone(), print.clone()))
        .collect();
    let asked = manifest
        .permissions
        .iter()
        .any(|one| one.rule.id == guide::PERMISSION);
    if !asked && !guides.is_empty() {
        return Err(Refusal::GuideUnasked);
    }
    if asked && !guides.contains_key(guide::GUIDE) {
        return Err(Refusal::GuideMissing);
    }
    for file in guides.keys() {
        let bytes = package.guides().get(file).ok_or(Refusal::BadGuide {
            file: file.clone(),
            why: "not read with the package",
        })?;
        guide::read(file, bytes)?;
    }
    Ok(guides)
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

#[cfg(test)]
#[path = "officials_test.rs"]
mod officials;
