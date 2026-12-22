use semver::Version;

use crate::install::{Path, warned_about};
use crate::record::{Grant, Installed};
use crate::runs::Stated;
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
    let taken_back = |grant: &Grant| {
        let mut before = installed.declared.iter();
        before.any(|one| one.required && one.same_reach(grant))
    };
    let mut kept = Vec::new();
    let mut asks = Vec::new();
    for grant in incoming.offered().iter().map(Grant::of) {
        match installed.granted.iter().find(|one| one.same_reach(&grant)) {
            // The list or folder the person chose holds through the update: it never widens to all of them.
            Some(was) => kept.push(Grant {
                within: was.within.clone(),
                ..grant
            }),
            None if grant.required && !taken_back(&grant) => asks.push(grant),
            None => {}
        }
    }
    let record = Installed {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        version: manifest.version.to_string(),
        api: manifest.api.to_string(),
        print: incoming.print().to_owned(),
        provenance: incoming.provenance(),
        sealed_by: incoming.sealed_by().map(str::to_owned),
        declared: manifest.permissions.iter().map(Grant::of).collect(),
        granted: kept,
        guides: incoming.guides().clone(),
        linked: installed
            .linked
            .iter()
            .filter(|one| manifest.linked.contains(one))
            .cloned()
            .collect(),
        stated: Stated::of(manifest),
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

pub fn allow(
    mut record: Installed,
    grant: &Grant,
    warning_read: bool,
) -> Result<Installed, Refusal> {
    if !record.off().iter().any(|one| one.same_reach(grant)) {
        return Err(Refusal::NotOffered(grant.id.clone()));
    }
    if !warning_read && warned_about(record.is_official(), [grant]).is_some() {
        return Err(Refusal::WarningUnread(grant.id.clone()));
    }
    record.granted.push(grant.clone());
    Ok(record)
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
