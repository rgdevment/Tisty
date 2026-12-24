use semver::Version;

use crate::directory::{Directory, Offer, Release};
use crate::install::{Path, warned_about};
use crate::manifest::Reach;
use crate::record::{Grant, Installed};
use crate::runs::{Here, Stated};
use crate::trust::Provenance;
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
        before.any(|one| one.required && one.covers(grant))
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

/// An update of a plugin of the community: what it needs that was never approved, and what else it asks for the first time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incoming {
    pub record: Installed,
    pub asks: Vec<Grant>,
    pub offers: Vec<Grant>,
}

impl Incoming {
    pub const fn asks_nothing(&self) -> bool {
        self.asks.is_empty() && self.offers.is_empty()
    }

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
        if let Some(grant) = warned_about(self.record.is_official(), unread) {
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
    let offers = incoming
        .optional()
        .map(Grant::of)
        .filter(|grant| !installed.declared.iter().any(|one| one.covers(grant)))
        .collect();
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

/// A file of this computer may share the id of one there and be somebody else's.
pub fn from_the_index(installed: &Installed) -> bool {
    !installed.is_official() && installed.provenance != Provenance::Loose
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
    let was = Version::parse(&installed.version).ok()?;
    let version = Version::parse(&release.version).ok()?;
    (released(&version) > released(&was)).then(|| Ahead {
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
