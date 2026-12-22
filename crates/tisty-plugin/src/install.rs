use crate::manifest::Permission;
use crate::permission::Class;
use crate::record::{Grant, Installed};
use crate::runs::Stated;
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
    let marked: Vec<Grant> = chosen(admission, path).into_iter().map(Grant::of).collect();
    let accepted = if warning_read { &marked[..] } else { &[] };
    if path == Path::DontInstall {
        return not_yet(admission, installed).map(|()| None);
    }
    choose_each(admission, &marked, accepted, installed).map(Some)
}

fn not_yet(admission: &Admission, installed: &[Installed]) -> Result<(), Refusal> {
    let id = &admission.manifest().id;
    match installed.iter().any(|one| one.id == *id) {
        true => Err(Refusal::AlreadyInstalled(id.clone())),
        false => Ok(()),
    }
}

pub fn choose_each(
    admission: &Admission,
    marked: &[Grant],
    accepted: &[Grant],
    installed: &[Installed],
) -> Result<Installed, Refusal> {
    not_yet(admission, installed)?;
    let offered: Vec<Grant> = admission.offered().iter().map(Grant::of).collect();
    let among = |all: &[Grant], one: &Grant| all.iter().any(|it| it.same_reach(one));
    if let Some(strange) = marked.iter().find(|one| !among(&offered, one)) {
        return Err(Refusal::NotOffered(strange.id.clone()));
    }
    let granted: Vec<Grant> = offered
        .into_iter()
        .filter(|one| one.required || among(marked, one))
        .collect();
    let unread = granted.iter().filter(|one| !among(accepted, one));
    if let Some(grant) = warned_about(admission.is_official(), unread) {
        return Err(Refusal::WarningUnread(grant.id.clone()));
    }
    let manifest = admission.manifest();
    Ok(Installed {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        version: manifest.version.to_string(),
        api: manifest.api.to_string(),
        print: admission.print().to_owned(),
        provenance: admission.provenance(),
        sealed_by: admission.sealed_by().map(str::to_owned),
        declared: manifest.permissions.iter().map(Grant::of).collect(),
        granted,
        guides: admission.guides().clone(),
        linked: Vec::new(),
        stated: Stated::of(manifest),
    })
}

#[cfg(test)]
#[path = "install_test.rs"]
mod tests;
