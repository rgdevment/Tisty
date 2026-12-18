use semver::Version;

use crate::install::{Path, warned_about};
use crate::record::{Grant, Installed};
use crate::{Admission, Refusal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paused {
    pub record: Installed,
    pub asks: Vec<Grant>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Update {
    Ready(Installed),
    Paused(Paused),
}

// What the person refused stays refused; what is new, wider or now required waits for their word.
pub fn update(installed: &Installed, incoming: &Admission) -> Result<Update, Refusal> {
    let manifest = incoming.manifest();
    if manifest.id != installed.id {
        return Err(Refusal::OtherPlugin(manifest.id.clone()));
    }
    if Version::parse(&installed.version)
        .is_ok_and(|was| released(&manifest.version) <= released(&was))
    {
        return Err(Refusal::NotNewer(manifest.version.to_string()));
    }
    if incoming.provenance() < installed.provenance {
        return Err(Refusal::LowerProvenance {
            installed: installed.provenance,
            incoming: incoming.provenance(),
        });
    }
    let mut kept = Vec::new();
    let mut asks = Vec::new();
    for grant in incoming.offered().iter().map(Grant::of) {
        if installed.has_granted(&grant) {
            kept.push(grant);
        } else if grant.required || !installed.has_declared(&grant) {
            asks.push(grant);
        }
    }
    let record = Installed {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        version: manifest.version.to_string(),
        api: manifest.api.to_string(),
        print: incoming.print().to_owned(),
        provenance: incoming.provenance(),
        declared: manifest.permissions.iter().map(Grant::of).collect(),
        granted: kept,
    };
    if asks.is_empty() {
        Ok(Update::Ready(record))
    } else {
        Ok(Update::Paused(Paused { record, asks }))
    }
}

fn released(version: &Version) -> Version {
    Version {
        build: semver::BuildMetadata::EMPTY,
        ..version.clone()
    }
}

pub fn approve(
    paused: Paused,
    path: Path,
    warning_read: bool,
) -> Result<Option<Installed>, Refusal> {
    let taken: Vec<Grant> = match path {
        Path::All => paused.asks,
        Path::RequiredOnly => paused.asks.into_iter().filter(|one| one.required).collect(),
        Path::DontInstall => return Ok(None),
    };
    if !warning_read && let Some(grant) = warned_about(paused.record.is_official(), &taken) {
        return Err(Refusal::WarningUnread(grant.id.clone()));
    }
    let mut record = paused.record;
    record.granted.extend(taken);
    Ok(Some(record))
}

#[cfg(test)]
#[path = "update_test.rs"]
mod tests;
