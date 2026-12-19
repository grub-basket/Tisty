use crate::manifest::Permission;
use crate::permission::Class;
use crate::record::{Grant, Installed};
use crate::{Admission, Refusal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Path {
    All,
    RequiredOnly,
    DontInstall,
}

pub fn chosen(admission: &Admission, path: Path) -> Vec<&Permission> {
    match path {
        Path::All => admission.offered().iter().collect(),
        Path::RequiredOnly => admission.required().collect(),
        Path::DontInstall => Vec::new(),
    }
}

// Official plugins come in the installer and show no terms; every other risky or critical grant does.
pub fn warned_about<'a>(
    official: bool,
    grants: impl IntoIterator<Item = &'a Grant>,
) -> Option<&'a Grant> {
    if official {
        return None;
    }
    grants.into_iter().find(|grant| {
        crate::permission::rule_of(&grant.id).is_none_or(|rule| rule.class >= Class::Risky)
    })
}

pub fn choose(
    admission: &Admission,
    path: Path,
    warning_read: bool,
    installed: &[Installed],
) -> Result<Option<Installed>, Refusal> {
    let id = &admission.manifest().id;
    if installed.iter().any(|one| one.id == *id) {
        return Err(Refusal::AlreadyInstalled(id.clone()));
    }
    if path == Path::DontInstall {
        return Ok(None);
    }
    let granted: Vec<Grant> = chosen(admission, path).into_iter().map(Grant::of).collect();
    if !warning_read && let Some(grant) = warned_about(admission.is_official(), &granted) {
        return Err(Refusal::WarningUnread(grant.id.clone()));
    }
    let manifest = admission.manifest();
    Ok(Some(Installed {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        version: manifest.version.to_string(),
        api: manifest.api.to_string(),
        print: admission.print().to_owned(),
        provenance: admission.provenance(),
        declared: manifest.permissions.iter().map(Grant::of).collect(),
        granted,
        guides: admission.guides().clone(),
        linked: Vec::new(),
    }))
}

#[cfg(test)]
#[path = "install_test.rs"]
mod tests;
