use std::io;
use std::path::Path as Folder;

use semver::Version;

use crate::approved::laid;
use crate::install::{self, Path};
use crate::package::Package;
use crate::record::Installed;
use crate::trust::Provenance;
use crate::update::{self, Update};
use crate::{Refusal, admit, manifest};

pub type Prints<'a> = &'a [(&'a str, &'a str)];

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
pub fn settle(
    package: &Package,
    prints: Prints<'_>,
    current: Option<&Installed>,
    removed: bool,
) -> Settled {
    if removed {
        return Settled::Declined;
    }
    let admission = match answered_for(package, prints).and_then(|by| admit(package, by)) {
        Ok(admission) => admission,
        Err(why) => return Settled::Refused(why),
    };
    if !admission.is_official() {
        return Settled::Refused(Refusal::ReservedId(admission.manifest().id.clone()));
    }
    match current {
        Some(was) if was.print == admission.print() => {
            if was.is_official() {
                return Settled::Current;
            }
            Settled::Updated(Installed {
                provenance: admission.provenance(),
                sealed_by: None,
                ..was.clone()
            })
        }
        Some(was) => match update::update(was, &admission) {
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
        None => match install::choose(&admission, Path::RequiredOnly, false, &[]) {
            Ok(Some(record)) => Settled::Installed(record),
            Ok(None) => Settled::Declined,
            Err(why) => Settled::Refused(why),
        },
    }
}

#[cfg(test)]
#[path = "bundled_test.rs"]
mod tests;
