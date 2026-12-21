use std::collections::BTreeSet;

use semver::Version;
use serde::{Deserialize, Serialize};
use tisty_share_proto::identity::{
    Certificate, Person, Revocation, ShareKey, Signed, Verdict, check,
};

use crate::archive::LIMITS;
use crate::manifest::{id_well_formed, text_well_formed};
use crate::permission::rule_of;

const DIRECTORY: &str = "tisty.plugin.directory.v1";
pub const MOST_BYTES: usize = 4 << 20;
const MOST_ENTRIES: usize = 2_000;
const MOST_TAGS: usize = 8;
const MOST_PERMISSIONS: usize = 64;
const LONGEST_NAME: usize = 60;
const LONGEST_DESCRIPTION: usize = 300;
const LONGEST_TAG: usize = 30;
const LONGEST_PERMISSION: usize = 60;
const LONGEST_URL: usize = 2_000;
const MOST_WITHDRAWN: usize = 2_000;
const LONGEST_WHY: usize = 300;
const EVERY_VERSION: &str = "*";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sealed {
    pub body: String,
    pub signed: Signed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Directory {
    pub issued: u64,
    pub entries: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub withdrawn: Vec<Withdrawn>,
}

impl Directory {
    pub fn withdrawal(&self, id: &str, version: &str) -> Option<&Withdrawn> {
        self.withdrawn
            .iter()
            .find(|one| one.id == id && one.reaches(version))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Withdrawn {
    pub id: String,
    pub versions: Vec<String>,
    pub reason: Reason,
    pub why: String,
    pub on: String,
}

impl Withdrawn {
    fn reaches(&self, version: &str) -> bool {
        self.versions
            .iter()
            .any(|one| one == EVERY_VERSION || one == version)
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub permissions: Vec<Shown>,
    pub zip: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shown {
    pub id: String,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    Unreadable,
    Broken,
    ForeignRoot,
    Revoked,
    Older { issued: u64, seen: u64 },
    BadEntry(String),
}

pub fn seal(key: &ShareKey, certificate: &Certificate, directory: &Directory) -> Option<Sealed> {
    let body = serde_json::to_string(directory).ok()?;
    let signed = key.sign(certificate, DIRECTORY, body.as_bytes())?;
    Some(Sealed { body, signed })
}

// The signature is checked on the bytes as they came, before a single field of them is read.
pub fn opened(
    bytes: &[u8],
    root: &str,
    revoked: &[Revocation],
    seen: Option<u64>,
) -> Result<Directory, Fault> {
    if bytes.len() > MOST_BYTES {
        return Err(Fault::Unreadable);
    }
    let sealed: Sealed = serde_json::from_slice(bytes).map_err(|_| Fault::Unreadable)?;
    let root = Person::read(root).ok_or(Fault::ForeignRoot)?;
    match check(&sealed.signed, DIRECTORY, sealed.body.as_bytes(), revoked) {
        Verdict::Holds { person, .. } if person == root => {}
        Verdict::Revoked { person, .. } if person == root => return Err(Fault::Revoked),
        Verdict::Holds { .. } | Verdict::Revoked { .. } => return Err(Fault::ForeignRoot),
        Verdict::Refused => return Err(Fault::Broken),
        Verdict::Unreadable => return Err(Fault::Unreadable),
    }
    let mut directory: Directory =
        serde_json::from_str(&sealed.body).map_err(|_| Fault::Unreadable)?;
    if let Some(seen) = seen.filter(|seen| directory.issued < *seen) {
        return Err(Fault::Older {
            issued: directory.issued,
            seen,
        });
    }
    well_formed(&directory)?;
    let withdrawn = std::mem::take(&mut directory.withdrawn);
    directory.entries.retain(|entry| {
        entry
            .permissions
            .iter()
            .all(|one| rule_of(&one.id).is_some())
            && !withdrawn
                .iter()
                .any(|one| one.id == entry.id && one.reaches(&entry.version))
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
    let mut asked = BTreeSet::new();
    id_well_formed(&entry.id)
        && text_well_formed(&entry.name, LONGEST_NAME)
        && Version::parse(&entry.version).is_ok()
        && entry
            .description
            .as_deref()
            .is_none_or(|said| text_well_formed(said, LONGEST_DESCRIPTION))
        && entry.tags.len() <= MOST_TAGS
        && entry
            .tags
            .iter()
            .all(|tag| text_well_formed(tag, LONGEST_TAG) && tags.insert(tag.to_lowercase()))
        && entry.permissions.len() <= MOST_PERMISSIONS
        && entry.permissions.iter().all(|one| {
            text_well_formed(&one.id, LONGEST_PERMISSION)
                && asked.insert((one.id.as_str(), one.required))
        })
        && served_from(&entry.zip)
        && entry.sha256.len() == 64
        && entry
            .sha256
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        && (1..=LIMITS.packed_bytes).contains(&entry.size)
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

// The bytes downloaded are held to the entry the signed directory named, before they are unpacked.
pub fn delivered(entry: &Entry, bytes: &[u8]) -> bool {
    bytes.len() as u64 == entry.size && crate::package::sha256(bytes) == entry.sha256
}

#[cfg(test)]
#[path = "directory_test.rs"]
mod tests;
