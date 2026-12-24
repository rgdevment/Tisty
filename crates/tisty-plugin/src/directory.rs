use std::collections::BTreeSet;

use semver::{BuildMetadata, Version};
use serde::{Deserialize, Serialize};

use crate::archive::LIMITS;
use crate::keys::{self, Keys, NoKey, Roots};
use crate::languages::coloured;
use crate::manifest::{self, id_well_formed, text_well_formed};
use crate::names::passes_for_tistys;
use crate::package::is_sha256;
use crate::permission::rule_of;
use crate::runs::{Here, Platform, Stated};
use crate::sealed::{Broken, Key, Sealed, worded};
use crate::trust::Trust;
use crate::{RESERVED_IDS, Refusal, api, bridge};

// A field it does not know is passed over, so an older Tisty still reads a newer index: what changes a meaning needs a v2.
const DIRECTORY: &str = "tisty.plugin.directory.v1";
pub const MOST_BYTES: usize = 4 << 20;
const MOST_ENTRIES: usize = 2_000;
const MOST_TAGS: usize = 8;
const MOST_VERSIONS: usize = 10;
const MOST_PLATFORMS: usize = 10;
const MOST_PERMISSIONS: usize = 64;
const LONGEST_NAME: usize = 60;
const LONGEST_DESCRIPTION: usize = 300;
const LONGEST_TAG: usize = 30;
const LONGEST_PERMISSION: usize = 60;
const LONGEST_NEED: usize = 60;
const LONGEST_URL: usize = 2_000;
const MOST_WITHDRAWN: usize = 2_000;
const LONGEST_WHY: usize = 300;
const EVERY_VERSION: &str = "*";
const AHEAD_AT_MOST: u64 = 48 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Index {
    pub keys: Sealed,
    pub directory: Sealed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Directory {
    pub issued: u64,
    pub entries: Vec<Entry>,
    // Never left out: with unknown fields passed over, a misspelt one would read as nothing withdrawn.
    pub withdrawn: Vec<Withdrawn>,
}

impl Directory {
    /// Why an installed one waits for the person, where it was withdrawn for more than its author's wish.
    pub fn pauses(&self, id: &str, version: &str) -> Option<&Withdrawn> {
        self.withdrawn
            .iter()
            .find(|one| one.id == id && one.reaches(version) && one.reason.pauses())
    }

    /// The newest version this Tisty can open, and what kept a newer one back.
    pub fn offer<'a>(&'a self, entry: &'a Entry, here: &Here) -> Option<Offer<'a>> {
        let mut all: Vec<_> = entry
            .versions
            .iter()
            .filter_map(|one| Some((ranked(&one.version)?, one)))
            .collect();
        all.sort_by(|(one, _), (other, _)| other.cmp(one));
        let (newest, last) = all.first()?;
        let kept_back = last.opens(here).err();
        let Some((rank, release)) = all.iter().find(|(_, one)| one.opens(here).is_ok()) else {
            return Some(Offer::None {
                newest: last,
                why: kept_back?,
            });
        };
        let gone = self.withdrawn_of(&entry.id).max();
        let newer = match (gone, kept_back) {
            (Some(gone), _) if gone > *newest => Some((gone, Back::Withdrawn)),
            (_, Some(why)) => Some((newest.clone(), Back::Refused(why))),
            _ => None,
        };
        // A trial version is offered only where no finished one opens, and none of those is newer than it.
        let newer = newer
            .filter(|(one, _)| one.version > rank.version)
            .map(|(one, why)| Newer {
                version: one.version.to_string(),
                why,
            });
        Some(Offer::Release { release, newer })
    }

    fn withdrawn_of(&self, id: &str) -> impl Iterator<Item = Ranked> {
        self.withdrawn
            .iter()
            .filter(move |one| one.id == id)
            .flat_map(|one| &one.versions)
            .filter_map(|one| ranked(one))
    }
}

// A finished version goes before any trial one, and two that differ only in how they were built are the same.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Ranked {
    finished: bool,
    version: Version,
}

fn ranked(said: &str) -> Option<Ranked> {
    let version = Version::parse(said).ok()?;
    Some(Ranked {
        finished: version.pre.is_empty(),
        version: Version {
            build: BuildMetadata::EMPTY,
            ..version
        },
    })
}

#[derive(Debug, PartialEq, Eq)]
pub enum Offer<'a> {
    Release {
        release: &'a Release,
        newer: Option<Newer>,
    },
    None {
        newest: &'a Release,
        why: Refusal,
    },
}

/// The newest version of all, when it is not the one offered.
#[derive(Debug, PartialEq, Eq)]
pub struct Newer {
    pub version: String,
    pub why: Back,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Back {
    Refused(Refusal),
    Withdrawn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdrawn {
    pub id: String,
    pub versions: Vec<String>,
    pub reason: Reason,
    pub why: String,
    pub on: String,
}

impl Withdrawn {
    fn reaches(&self, version: &str) -> bool {
        let asked = ranked(version);
        self.versions.iter().any(|one| {
            one == EVERY_VERSION || one == version || (asked.is_some() && ranked(one) == asked)
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    Security,
    Terms,
    Reports,
    Author,
    #[serde(other)]
    Other,
}

impl Reason {
    pub const fn pauses(self) -> bool {
        matches!(self, Self::Security | Self::Terms)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub versions: Vec<Release>,
}

// None of its fields has a default: with unknown ones passed over, one misspelt would go unnoticed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    pub api: String,
    pub tisty: String,
    pub platforms: Vec<String>,
    pub permissions: Vec<Shown>,
    pub zip: String,
    pub sha256: String,
    pub size: u64,
    pub print: String,
}

impl Release {
    /// Whatever only a later Tisty understands keeps back this version alone, never the index.
    pub fn opens(&self, here: &Here) -> Result<(), Refusal> {
        let platforms: Vec<Platform> = self
            .platforms
            .iter()
            .filter_map(|one| Platform::named(one))
            .collect();
        if platforms.is_empty() {
            return Err(Refusal::OtherSystem(self.platforms.join(", ")));
        }
        // Its manifest names it too, and one that names a system unknown here is not read at all.
        if platforms.len() < self.platforms.len() {
            return Err(Refusal::BadField("platforms"));
        }
        let stated = Stated {
            tisty: Some(manifest::tisty(&self.tisty)?),
            platforms,
            whys: Vec::new(),
        };
        stated.fits(here)?;
        api::served(&self.api)?;
        for one in &self.permissions {
            if rule_of(&one.id).is_none() {
                return Err(Refusal::UnknownPermission(one.id.clone()));
            }
            if one.required && !bridge::served(&one.id) {
                return Err(Refusal::NotYet(one.id.clone()));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shown {
    pub id: String,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    Unreadable,
    Broken,
    NoKey,
    Expired,
    Ahead,
    Older { issued: u64, seen: u64 },
    BadEntry(String),
}

pub fn to_sign(by: &Key, directory: &Directory) -> Option<String> {
    worded(DIRECTORY, by, directory)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Floor {
    pub issued: u64,
    pub by: String,
}

#[derive(Debug, Clone, Copy)]
pub struct Held<'a> {
    pub roots: Option<&'a Roots>,
    pub keys: Option<&'a Keys>,
    pub floor: Option<&'a Floor>,
    pub clock: u64,
}

impl Held<'_> {
    pub fn trust<'k>(&self, keys: Option<&'k Keys>) -> Trust<'k> {
        Trust {
            keys,
            now: self
                .clock
                .max(self.floor_of(keys).map_or(0, |one| one.issued)),
        }
    }

    fn floor_of(&self, keys: Option<&Keys>) -> Option<&Floor> {
        let by = keys?.community.as_ref()?.print()?;
        self.floor.filter(|one| one.by == by)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Read {
    pub keys: Option<(Keys, Sealed)>,
    pub directory: Result<(Directory, Floor), Fault>,
}

impl Read {
    fn refused(fault: Fault) -> Self {
        Self {
            keys: None,
            directory: Err(fault),
        }
    }
}

pub fn read(bytes: &[u8], held: &Held<'_>) -> Read {
    if bytes.len() > MOST_BYTES {
        return Read::refused(Fault::Unreadable);
    }
    let Ok(index) = serde_json::from_slice::<Index>(bytes) else {
        return Read::refused(Fault::Unreadable);
    };
    let brought = held
        .roots
        .and_then(|roots| keys::newer(held.keys, &index.keys, roots).ok().flatten());
    let directory = opened(&index.directory, held, brought.as_ref().or(held.keys));
    Read {
        keys: brought.map(|keys| (keys, index.keys)),
        directory,
    }
}

fn opened(
    sealed: &Sealed,
    held: &Held<'_>,
    keys: Option<&Keys>,
) -> Result<(Directory, Floor), Fault> {
    let trust = held.trust(keys);
    let key = trust
        .keys
        .ok_or(Fault::NoKey)?
        .for_community(trust.now)
        .map_err(|why| match why {
            NoKey::None => Fault::NoKey,
            NoKey::Expired => Fault::Expired,
        })?;
    let directory: Directory = sealed.read(key, DIRECTORY).map_err(|why| match why {
        Broken::Unreadable => Fault::Unreadable,
        Broken::Unsigned | Broken::Another => Fault::Broken,
    })?;
    if directory.issued > held.clock.saturating_add(AHEAD_AT_MOST) {
        return Err(Fault::Ahead);
    }
    if let Some(floor) = held.floor_of(keys)
        && directory.issued < floor.issued
    {
        return Err(Fault::Older {
            issued: directory.issued,
            seen: floor.issued,
        });
    }
    let floor = Floor {
        issued: directory.issued,
        by: key.print().ok_or(Fault::NoKey)?,
    };
    Ok((offered(directory)?, floor))
}

fn offered(mut directory: Directory) -> Result<Directory, Fault> {
    well_formed(&directory)?;
    let withdrawn = std::mem::take(&mut directory.withdrawn);
    directory.entries.retain_mut(|entry| {
        let gone = |version: &str| {
            withdrawn
                .iter()
                .any(|one| one.id == entry.id && one.reaches(version))
        };
        entry.versions.retain(|one| !gone(&one.version));
        !entry.versions.is_empty()
            && !RESERVED_IDS.contains(&entry.id.as_str())
            && !coloured(&entry.id)
            && !passes_for_tistys(&entry.name)
    });
    directory.withdrawn = withdrawn;
    Ok(directory)
}

fn well_formed(directory: &Directory) -> Result<(), Fault> {
    if directory.entries.len() > MOST_ENTRIES {
        return Err(Fault::BadEntry("entries".into()));
    }
    let mut ids = BTreeSet::new();
    for entry in &directory.entries {
        if !entry_well_formed(entry) || !ids.insert(entry.id.as_str()) {
            return Err(Fault::BadEntry(entry.id.clone()));
        }
    }
    if directory.withdrawn.len() > MOST_WITHDRAWN {
        return Err(Fault::BadEntry("withdrawn".into()));
    }
    match directory
        .withdrawn
        .iter()
        .find(|one| !withdrawn_well_formed(one))
    {
        Some(one) => Err(Fault::BadEntry(one.id.clone())),
        None => Ok(()),
    }
}

fn withdrawn_well_formed(one: &Withdrawn) -> bool {
    id_well_formed(&one.id)
        && !one.versions.is_empty()
        && one
            .versions
            .iter()
            .all(|version| version == EVERY_VERSION || Version::parse(version).is_ok())
        && text_well_formed(&one.why, LONGEST_WHY)
        && day_well_formed(&one.on)
}

fn day_well_formed(said: &str) -> bool {
    said.len() == 10
        && said.char_indices().all(|(at, c)| match at {
            4 | 7 => c == '-',
            _ => c.is_ascii_digit(),
        })
}

fn entry_well_formed(entry: &Entry) -> bool {
    let mut tags = BTreeSet::new();
    let mut versions = BTreeSet::new();
    id_well_formed(&entry.id)
        && text_well_formed(&entry.name, LONGEST_NAME)
        && entry
            .description
            .as_deref()
            .is_none_or(|said| text_well_formed(said, LONGEST_DESCRIPTION))
        && entry.tags.len() <= MOST_TAGS
        && entry
            .tags
            .iter()
            .all(|tag| text_well_formed(tag, LONGEST_TAG) && tags.insert(tag.to_lowercase()))
        && (1..=MOST_VERSIONS).contains(&entry.versions.len())
        && entry.versions.iter().all(|one| {
            release_well_formed(one)
                && ranked(&one.version).is_some_and(|version| versions.insert(version))
        })
}

fn release_well_formed(release: &Release) -> bool {
    let mut asked = BTreeSet::new();
    let needs = [&release.api, &release.tisty];
    (1..=MOST_PLATFORMS).contains(&release.platforms.len())
        && needs
            .into_iter()
            .chain(&release.platforms)
            .all(|one| text_well_formed(one, LONGEST_NEED))
        && release.permissions.len() <= MOST_PERMISSIONS
        && release.permissions.iter().all(|one| {
            text_well_formed(&one.id, LONGEST_PERMISSION)
                && asked.insert((one.id.as_str(), one.required))
        })
        && served_from(&release.zip)
        && is_sha256(&release.sha256)
        && is_sha256(&release.print)
        && (1..=LIMITS.packed_bytes).contains(&release.size)
}

pub fn seal_of(zip: &str) -> String {
    format!("{zip}.seal.json")
}

pub fn served_from(url: &str) -> bool {
    url.len() <= LONGEST_URL
        && url::Url::parse(url).is_ok_and(|at| {
            at.scheme() == "https"
                && at.port().is_none()
                && at.username().is_empty()
                && at.password().is_none()
                && at.host_str().is_some()
        })
}

// The bytes downloaded are held to the version the signed directory named, before they are unpacked.
pub fn delivered(release: &Release, bytes: &[u8]) -> bool {
    bytes.len() as u64 == release.size && crate::package::sha256(bytes) == release.sha256
}

#[cfg(test)]
#[path = "directory_test.rs"]
mod tests;
