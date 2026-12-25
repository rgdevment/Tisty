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

/// The copy the installer carries, let in as Tisty's own only when it is the very one this Tisty was built with.
pub fn carried(package: &Package, prints: Prints<'_>) -> Result<Admission, Refusal> {
    let (id, print) = (manifest::read(package.manifest())?.id, package.print());
    if !prints.contains(&(id.as_str(), print.as_str())) {
        return Err(Refusal::ReservedId(id));
    }
    let admission = admit(package, Provenance::ReviewedToChangeTisty)?;
    match admission.came_with_tisty() {
        true => Ok(admission),
        false => Err(Refusal::ReservedId(id)),
    }
}

// The installer's copy of an official plugin: installed once, brought up to date, never back after the person removed it.
pub fn settle(package: &Package, prints: Prints<'_>, before: Before<'_>) -> Settled {
    if before == Before::Removed {
        return Settled::Declined;
    }
    let admission = match carried(package, prints) {
        Ok(admission) => admission,
        Err(why) => return Settled::Refused(why),
    };
    match before {
        Before::Installed(was) if was.print == admission.print() => {
            if was.came_with_tisty() {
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
                if was.sealed_by.is_none()
                    && Version::parse(&was.version)
                        .is_ok_and(|one| one == admission.manifest().version) =>
            {
                Settled::Refused(Refusal::NotNewer(version))
            }
            Err(Refusal::NotNewer(_)) => Settled::Current,
            Err(why) => Settled::Refused(why),
        },
        Before::Never => {
            let all: Vec<Grant> = admission.optional().map(Grant::of).collect();
            laid_down(&admission, &all)
        }
        // What the person had turned off is not known, so nothing they could have turned off comes back on.
        Before::Lost => laid_down(&admission, &[]),
        Before::Removed => Settled::Declined,
    }
}

/// As `settle` over one already here. A copy no newer takes its place only when this Tisty can no longer open it, and then
/// its version counts for nothing: any copy that opens is better, and what the person allowed it goes on.
pub fn settle_over(
    package: &Package,
    prints: Prints<'_>,
    was: &Installed,
    opens: impl FnOnce() -> bool,
) -> Settled {
    let settled = settle(package, prints, Before::Installed(was));
    let kept = settled == Settled::Current && was.sealed_by.is_some();
    if !kept || was.print == package.print() || opens() {
        return settled;
    }
    settle(package, prints, Before::Installed(&giving_way(was)))
}

/// One this Tisty can no longer open, as weighed against the installer's copy: older than any, with all the person allowed it.
pub fn giving_way(was: &Installed) -> Installed {
    Installed {
        version: "0.0.0".to_owned(),
        ..was.clone()
    }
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
