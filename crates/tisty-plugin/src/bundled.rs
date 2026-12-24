use std::io;
use std::path::Path as Folder;

use semver::Version;

use crate::approved::laid;
use crate::install;
use crate::package::Package;
use crate::record::{Grant, Installed};
use crate::trust::Provenance;
use crate::update::{self, Update};
use crate::{Admission, Refusal, admit, manifest};

pub type Prints<'a> = &'a [(&'a str, &'a str)];

/// The officials every Tisty carries, wherever a build takes each one from.
pub const OFFICIALS: [&str; 5] = ["agents", "brainsty", "diagrams", "diary", "ideas"];

/// The officials that are not among these, for a build to stop instead of going out without one.
pub fn lacking<'a>(ids: impl IntoIterator<Item = &'a str>) -> Vec<&'static str> {
    let found: Vec<&str> = ids.into_iter().collect();
    OFFICIALS
        .into_iter()
        .filter(|id| !found.contains(id))
        .collect()
}

/// The print of each official a build finds ready, for a build script to compile in.
pub fn prints_under(plugins: &Folder) -> io::Result<Vec<(String, String)>> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(plugins)? {
        let home = entry?.path();
        let ready = home.join("package");
        let Some(id) = home.file_name().and_then(|one| one.to_str()) else {
            continue;
        };
        if ready.is_dir() {
            let package = laid(&ready)
                .ok_or_else(|| io::Error::other(format!("{} is no plugin", ready.display())))?;
            all.push((id.to_owned(), package.print()));
        }
    }
    all.sort();
    Ok(all)
}

// What each official did in 1.60.0, before it was a plugin, without asking: named here one by one, so a new optional is asked for.
const AS_BEFORE: &[(&str, &[&str])] = &[
    ("agents", &["docs.locked", "platform.wsl"]),
    ("brainsty", &["docs.locked"]),
    ("diary", &["ui.open"]),
    ("ideas", &["tasks.read"]),
];

/// What this computer knows of an official before its copy is laid down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Before<'a> {
    Never,
    Lost,
    Removed,
    Installed(&'a Installed),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    Installed(Installed),
    Updated(Installed),
    Current,
    Paused(update::Paused),
    Declined,
    Refused(Refusal),
}

fn answered_for(package: &Package, prints: Prints<'_>) -> Result<Provenance, Refusal> {
    let (id, print) = (manifest::read(package.manifest())?.id, package.print());
    let built_with = prints.contains(&(id.as_str(), print.as_str()));
    Ok(if built_with {
        Provenance::ReviewedToChangeTisty
    } else {
        Provenance::Loose
    })
}

// The installer's copy of an official plugin: installed once, brought up to date, never back after the person removed it.
pub fn settle(package: &Package, prints: Prints<'_>, before: Before<'_>) -> Settled {
    if before == Before::Removed {
        return Settled::Declined;
    }
    let admission = match answered_for(package, prints).and_then(|by| admit(package, by)) {
        Ok(admission) => admission,
        Err(why) => return Settled::Refused(why),
    };
    if !admission.is_official() {
        return Settled::Refused(Refusal::ReservedId(admission.manifest().id.clone()));
    }
    match before {
        Before::Installed(was) if was.print == admission.print() => {
            if was.is_official() {
                return Settled::Current;
            }
            Settled::Updated(Installed {
                provenance: admission.provenance(),
                sealed_by: None,
                ..was.clone()
            })
        }
        Before::Installed(was) => match update::update(was, &admission) {
            Ok(Update::Ready(record)) => Settled::Updated(record),
            Ok(Update::Paused(paused)) => Settled::Paused(paused),
            // Other bytes under the same version is a bundle that forgot its bump: said, not kept quiet.
            Err(Refusal::NotNewer(version))
                if Version::parse(&was.version)
                    .is_ok_and(|one| one == admission.manifest().version) =>
            {
                Settled::Refused(Refusal::NotNewer(version))
            }
            Err(Refusal::NotNewer(_)) => Settled::Current,
            Err(why) => Settled::Refused(why),
        },
        Before::Never => laid_down(&admission, &as_before(&admission)),
        Before::Lost => laid_down(&admission, &[]),
        Before::Removed => Settled::Declined,
    }
}

pub(crate) fn as_before(admission: &Admission) -> Vec<Grant> {
    let id = admission.manifest().id.as_str();
    let named = AS_BEFORE
        .iter()
        .find(|(official, _)| *official == id)
        .map_or(&[][..], |(_, all)| *all);
    admission
        .optional()
        .filter(|one| named.contains(&one.rule.id))
        .map(Grant::of)
        .collect()
}

fn laid_down(admission: &Admission, more: &[Grant]) -> Settled {
    match install::choose_each(admission, more, &[], &[]) {
        Ok(record) => Settled::Installed(record),
        Err(why) => Settled::Refused(why),
    }
}

#[cfg(test)]
#[path = "bundled_test.rs"]
mod tests;
