use std::cmp::Ordering;

use semver::Version;

use crate::directory::{Directory, Offer, Release};
use crate::install::warned_about;
use crate::manifest::Reach;
use crate::record::{Grant, Installed};
use crate::runs::{Here, Stated};
use crate::trust::Provenance;
use crate::{Admission, Refusal};

/// What a new version asks for and was never asked before, needed or not: each waits for the person's answer.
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
    let not_newer = match against(installed, &manifest.version) {
        Some(Ordering::Less) => !goes_back(installed, incoming),
        Some(Ordering::Equal) => true,
        Some(Ordering::Greater) | None => false,
    };
    if not_newer {
        return Err(Refusal::NotNewer(manifest.version.to_string()));
    }
    if incoming.provenance() < installed.provenance {
        return Err(Refusal::LowerProvenance {
            installed: installed.provenance,
            incoming: incoming.provenance(),
        });
    }
    // Asked for before and off now is what the person said no to, unless it has just become needed.
    let answered = |grant: &Grant| {
        let mut before = installed.declared.iter();
        before.any(|one| (one.required || !grant.required) && one.covers(grant))
    };
    let mut kept = Vec::new();
    let mut asks = Vec::new();
    for grant in incoming.offered().iter().map(Grant::of) {
        match installed.granted.iter().find(|one| one.covers(&grant)) {
            // The list or folder the person chose holds through the update: it never widens to all of them.
            Some(was) => kept.push(Grant {
                within: was.within.clone(),
                ..grant
            }),
            None if !answered(&grant) => asks.push(grant),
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

/// An update the person is to answer: what it needs that was never approved, and what else it asks for the first time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incoming {
    pub record: Installed,
    pub asks: Vec<Grant>,
    pub offers: Vec<Grant>,
}

impl Incoming {
    /// The record it is laid down with: everything it now needs has to be among what was taken, and each risk accepted.
    pub fn answered(self, taken: &[Grant], accepted: &[Grant]) -> Result<Installed, Refusal> {
        let among = |all: &[Grant], one: &Grant| all.iter().any(|it| it.same_reach(one));
        if let Some(missed) = self.asks.iter().find(|one| !among(taken, one)) {
            return Err(Refusal::NotOffered(missed.id.clone()));
        }
        let known = |one: &Grant| among(&self.asks, one) || among(&self.offers, one);
        if let Some(strange) = taken.iter().find(|one| !known(one)) {
            return Err(Refusal::NotOffered(strange.id.clone()));
        }
        let unread = taken.iter().filter(|one| !among(accepted, one));
        if let Some(grant) = warned_about(self.record.came_with_tisty(), unread) {
            return Err(Refusal::WarningUnread(grant.id.clone()));
        }
        let mut record = self.record;
        record.granted.extend(taken.iter().cloned());
        Ok(record)
    }
}

/// `by` is the author of the package installed: one by anybody else never takes its place, nor its data.
pub fn incoming(
    installed: &Installed,
    by: &str,
    incoming: &Admission,
) -> Result<Incoming, Refusal> {
    let author = &incoming.manifest().author.name;
    if author != by {
        return Err(Refusal::OtherAuthor(author.clone()));
    }
    let (record, asks) = match update(installed, incoming)? {
        Update::Ready(record) => (record, Vec::new()),
        Update::Paused(Paused { record, asks }) => (record, asks),
    };
    let (asks, offers) = asks.into_iter().partition(|one| one.required);
    Ok(Incoming {
        record,
        asks,
        offers,
    })
}

/// A version the signed index has past the one installed, and whether it asks for more: None when only the package can tell.
#[derive(Debug, PartialEq, Eq)]
pub struct Ahead {
    pub version: String,
    pub asks: Option<bool>,
}

/// Whether the one of that id in the index is this same one: a file of this computer may share the id and be somebody else's.
pub fn from_the_index(installed: &Installed) -> bool {
    installed.provenance != Provenance::Loose
}

pub fn ahead(installed: &Installed, directory: &Directory, here: &Here) -> Option<Ahead> {
    if !from_the_index(installed) {
        return None;
    }
    let mut entries = directory.entries.iter();
    let entry = entries.find(|one| one.id == installed.id)?;
    let Offer::Release { release, .. } = directory.offer(entry, here)? else {
        return None;
    };
    let version = Version::parse(&release.version).ok()?;
    (against(installed, &version)? == Ordering::Greater).then(|| Ahead {
        version: release.version.clone(),
        asks: asks_more(installed, release),
    })
}

fn asks_more(installed: &Installed, release: &Release) -> Option<bool> {
    let mut narrow = false;
    for asked in &release.permissions {
        let mut before = installed.declared.iter().filter(|one| one.id == asked.id);
        let known = before.clone().next().is_some();
        let granted = installed.granted.iter().any(|one| one.id == asked.id);
        if !known || (asked.required && !granted && !before.clone().any(|one| one.required)) {
            return Some(true);
        }
        narrow |= before.any(|one| one.reach != Reach::Everything);
    }
    // The index names no hosts, lists or types, so one that had them may now want others.
    (!narrow).then_some(false)
}

// Of its own with no seal, a Tisty opens only the copy it was built with, so one that goes back to an older Tisty goes back with it.
// One with a seal is as good in any Tisty, and nothing older ever takes its place.
fn goes_back(installed: &Installed, incoming: &Admission) -> bool {
    incoming.came_with_tisty() && incoming.sealed_by().is_none() && installed.sealed_by.is_none()
}

fn against(installed: &Installed, version: &Version) -> Option<Ordering> {
    let was = Version::parse(&installed.version).ok()?;
    Some(released(version).cmp(&released(&was)))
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
    if !warning_read && warned_about(record.came_with_tisty(), [grant]).is_some() {
        return Err(Refusal::WarningUnread(grant.id.clone()));
    }
    record.granted.push(grant.clone());
    Ok(record)
}

#[cfg(test)]
#[path = "update_test.rs"]
mod tests;
