use serde::{Deserialize, Serialize};

use crate::keys::{Keys, NoKey};
use crate::manifest::{self, Manifest};
use crate::package::Package;
use crate::permission::{Class, Rule};
use crate::sealed::{Broken, Key, Sealed, worded};
use crate::{RESERVED_IDS, Refusal};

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
        match self {
            Self::Listed => rule.class <= Class::Risky,
            // Nobody reviewed a loose one: what holds it back is the person, who accepts each risk on its own.
            Self::Loose | Self::Reviewed => !rule.changes_tisty,
            Self::ReviewedToChangeTisty => true,
        }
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

fn sealed(
    manifest: &Manifest,
    package: &Package,
    seal: &[u8],
    trust: Trust<'_>,
) -> Result<Vouched, SealFault> {
    if seal.len() > SEAL_AT_MOST {
        return Err(SealFault::Unreadable);
    }
    let seal: Sealed = serde_json::from_slice(seal).map_err(|_| SealFault::Unreadable)?;
    if RESERVED_IDS.contains(&manifest.id.as_str()) {
        return Err(SealFault::Reserved);
    }
    let keys = trust.keys.ok_or(SealFault::NoKey)?;
    let key = keys.for_community(trust.now).map_err(|why| match why {
        NoKey::None => SealFault::NoKey,
        NoKey::Expired => SealFault::Expired,
    })?;
    let provenance = said_by(key, manifest, package, &seal).map_err(|why| match why {
        SealFault::Broken if was_revoked(&seal, keys) => SealFault::Revoked,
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
