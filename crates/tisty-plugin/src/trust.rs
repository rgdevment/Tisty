use serde::{Deserialize, Serialize};

use crate::keys::{Keys, NoKey};
use crate::manifest::{self, Manifest};
use crate::package::Package;
use crate::permission::Rule;
use crate::sealed::{Broken, Key, Sealed, worded};
use crate::{Refusal, reserved};

const SEAL: &str = "tisty.plugin.seal.v1";
pub const SEAL_AT_MOST: usize = 32 << 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Listed,
    Reviewed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Vouching {
    id: String,
    version: String,
    print: String,
    level: Level,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Provenance {
    Loose,
    Listed,
    Reviewed,
    ReviewedToChangeTisty,
}

impl Provenance {
    pub fn allows(self, rule: &Rule) -> bool {
        // Below that review, what holds a plugin back is the person, who is shown each risk before taking it.
        self == Self::ReviewedToChangeTisty || !rule.changes_tisty
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vouched {
    pub provenance: Provenance,
    pub by: Option<String>,
}

impl From<Provenance> for Vouched {
    fn from(provenance: Provenance) -> Self {
        Self {
            provenance,
            by: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealFault {
    Unreadable,
    Broken,
    Another,
    Reserved,
    Revoked,
    TakenBack,
    Expired,
    NoKey,
}

#[derive(Debug, Clone, Copy)]
pub struct Trust<'a> {
    pub keys: Option<&'a Keys>,
    pub now: u64,
}

fn vouching(manifest: &Manifest, package: &Package, level: Level) -> Vouching {
    Vouching {
        id: manifest.id.clone(),
        version: manifest.version.to_string(),
        print: package.print(),
        level,
    }
}

pub fn to_sign(by: &Key, level: Level, manifest: &Manifest, package: &Package) -> Option<String> {
    worded(SEAL, by, vouching(manifest, package, level))
}

pub fn vouched(
    package: &Package,
    seal: Option<&[u8]>,
    trust: Trust<'_>,
) -> Result<Vouched, Refusal> {
    let Some(seal) = seal else {
        return match trust.keys {
            Some(keys) if keys.has_taken_back(&package.print()) => {
                Err(Refusal::Seal(SealFault::TakenBack))
            }
            _ => Ok(Provenance::Loose.into()),
        };
    };
    let manifest = manifest::read(package.manifest())?;
    sealed(&manifest, package, seal, trust).map_err(Refusal::Seal)
}

/// As `vouched`, for whoever signs or builds in one of Tisty's own, and for no other: a running Tisty refuses a seal over a reserved id.
#[cfg(feature = "officials")]
pub fn vouched_own(package: &Package, seal: &[u8], trust: Trust<'_>) -> Result<Vouched, Refusal> {
    let manifest = manifest::read(package.manifest())?;
    if !reserved(&manifest.id) {
        return Err(Refusal::Seal(SealFault::Another));
    }
    opened(seal)
        .and_then(|seal| {
            let keys = trust.keys.ok_or(SealFault::NoKey)?;
            held_to(
                &manifest,
                package,
                &seal,
                keys,
                keys.for_officials(trust.now),
            )
        })
        .map_err(Refusal::Seal)
}

fn opened(seal: &[u8]) -> Result<Sealed, SealFault> {
    if seal.len() > SEAL_AT_MOST {
        return Err(SealFault::Unreadable);
    }
    serde_json::from_slice(seal).map_err(|_| SealFault::Unreadable)
}

fn sealed(
    manifest: &Manifest,
    package: &Package,
    seal: &[u8],
    trust: Trust<'_>,
) -> Result<Vouched, SealFault> {
    let seal = opened(seal)?;
    if reserved(&manifest.id) {
        return Err(SealFault::Reserved);
    }
    let keys = trust.keys.ok_or(SealFault::NoKey)?;
    held_to(
        manifest,
        package,
        &seal,
        keys,
        keys.for_community(trust.now),
    )
}

fn held_to(
    manifest: &Manifest,
    package: &Package,
    seal: &Sealed,
    keys: &Keys,
    key: Result<&Key, NoKey>,
) -> Result<Vouched, SealFault> {
    let key = key.map_err(|why| match why {
        NoKey::None => SealFault::NoKey,
        NoKey::Expired => SealFault::Expired,
    })?;
    let provenance = said_by(key, manifest, package, seal).map_err(|why| match why {
        SealFault::Broken if was_revoked(seal, keys) => SealFault::Revoked,
        why => why,
    })?;
    if keys.has_taken_back(&package.print()) {
        return Err(SealFault::TakenBack);
    }
    Ok(Vouched {
        provenance,
        by: key.print(),
    })
}

pub(crate) fn said_by(
    key: &Key,
    manifest: &Manifest,
    package: &Package,
    seal: &Sealed,
) -> Result<Provenance, SealFault> {
    let said: Vouching = seal.read(key, SEAL).map_err(|why| match why {
        Broken::Unreadable => SealFault::Unreadable,
        Broken::Unsigned | Broken::Another => SealFault::Broken,
    })?;
    if said != vouching(manifest, package, said.level) {
        return Err(SealFault::Another);
    }
    Ok(match said.level {
        Level::Listed => Provenance::Listed,
        Level::Reviewed => Provenance::Reviewed,
    })
}

fn was_revoked(seal: &Sealed, keys: &Keys) -> bool {
    seal.claims()
        .is_some_and(|claimed| keys.revoked.contains(&claimed))
}

#[cfg(test)]
#[path = "trust_test.rs"]
mod tests;
