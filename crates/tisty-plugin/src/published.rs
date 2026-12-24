//! An official a build takes from a published version, fixed and signed, instead of from this repository.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use semver::Version;
use serde::Deserialize;

use crate::archive::{self, LIMITS};
use crate::bundled::{OFFICIALS, prints_under};
use crate::package::{Package, is_sha256, sha256};
use crate::{Refusal, manifest};
#[cfg(feature = "officials")]
use crate::{
    admit_on,
    directory::seal_of,
    runs::Here,
    trust::{Provenance, SEAL_AT_MOST, Trust, vouched_own},
};

pub const PINS: &str = "officials.json";
pub const BROUGHT: &str = "officials-published";
#[cfg(feature = "officials")]
const RELEASES: &str = "https://github.com/rgment-dev/tisty-plugins/releases/download";

pub type Contents = BTreeMap<String, Vec<u8>>;
pub type Pins = BTreeMap<String, Pin>;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub version: Version,
    pub sha256: String,
}

#[derive(Debug, thiserror::Error)]
pub enum Fault {
    #[error("{PINS} cannot be read: {0}")]
    Unreadable(String),
    #[error("{PINS} names {0:?}, which is not one of the officials")]
    Stranger(String),
    #[error("the sha256 {PINS} gives {0} is not 64 lowercase hexadecimal digits")]
    BadHash(String),
    #[error(
        "{PINS} fixes {id} at {version}, which was not brought yet: run `cargo run -p tisty-officials`, which needs the network"
    )]
    NotBrought { id: String, version: Version },
    #[error("the .zip of {id} has the sha256 {found}, and {PINS} fixes another")]
    OtherBytes { id: String, found: String },
    #[error("the .zip fixed as {id} {version} holds {found}")]
    Another {
        id: String,
        version: Version,
        found: String,
    },
    #[error("{id} is refused: {why}")]
    Refused { id: String, why: Refusal },
    #[error("the seal of {0} does not say that a person reviewed it")]
    NotReviewed(String),
    #[error("this Tisty holds no keys to check the signature of an official with")]
    NoKeys,
    #[error("{url} could not be downloaded: {why}")]
    NotDownloaded { url: String, why: String },
    #[error("{0}")]
    Disk(#[from] io::Error),
}

impl Pin {
    fn zip(&self, id: &str) -> String {
        format!("{id}-{}.zip", self.version)
    }

    #[cfg(feature = "officials")]
    fn address(&self, id: &str) -> String {
        format!("{RELEASES}/{id}-v{}/{}", self.version, self.zip(id))
    }
}

/// The version of each official that lives in a repository of its own; one that is not named comes from this one.
pub fn pins(home: &Path) -> Result<Pins, Fault> {
    let bytes = std::fs::read(home.join(PINS)).map_err(|why| Fault::Unreadable(why.to_string()))?;
    let pins: Pins =
        serde_json::from_slice(&bytes).map_err(|why| Fault::Unreadable(why.to_string()))?;
    for (id, pin) in &pins {
        if !OFFICIALS.contains(&id.as_str()) {
            return Err(Fault::Stranger(id.clone()));
        }
        if !is_sha256(&pin.sha256) {
            return Err(Fault::BadHash(id.clone()));
        }
    }
    Ok(pins)
}

fn opened(id: &str, pin: &Pin, zip: &[u8]) -> Result<(Contents, Package), Fault> {
    let refused = |why| Fault::Refused {
        id: id.to_owned(),
        why,
    };
    let found = sha256(zip);
    if found != pin.sha256 {
        return Err(Fault::OtherBytes {
            id: id.to_owned(),
            found,
        });
    }
    let contents = archive::contents(zip, LIMITS).map_err(refused)?;
    let package = Package::from_contents(contents.clone()).map_err(refused)?;
    let said = manifest::read(package.manifest()).map_err(refused)?;
    if said.id != id || said.version != pin.version {
        return Err(Fault::Another {
            id: id.to_owned(),
            version: pin.version.clone(),
            found: format!("{} {}", said.id, said.version),
        });
    }
    Ok((contents, package))
}

/// The files of each official fixed, with no network: the signature was checked when it was brought, and the
/// sha256 fixed is of those very bytes.
pub fn brought(home: &Path) -> Result<BTreeMap<String, Contents>, Fault> {
    pins(home)?
        .into_iter()
        .map(|(id, pin)| {
            let zip =
                std::fs::read(home.join(BROUGHT).join(pin.zip(&id))).map_err(|why| {
                    match why.kind() {
                        io::ErrorKind::NotFound => Fault::NotBrought {
                            id: id.clone(),
                            version: pin.version.clone(),
                        },
                        _ => Fault::Disk(why),
                    }
                })?;
            let (contents, _) = opened(&id, &pin, &zip)?;
            Ok((id, contents))
        })
        .collect()
}

/// The print of each official a build carries: the one fixed where there is one, and the one under `plugins` for the rest.
pub fn prints(plugins: &Path, home: &Path) -> Result<Vec<(String, String)>, Fault> {
    let mut all: BTreeMap<String, String> = prints_under(plugins)?.into_iter().collect();
    for (id, contents) in brought(home)? {
        let package = Package::from_contents(contents).map_err(|why| Fault::Refused {
            id: id.clone(),
            why,
        })?;
        all.insert(id, package.print());
    }
    Ok(all.into_iter().collect())
}

// The sha256 fixed in the repository rules; the signature is held to besides it, and only then is the package admitted.
#[cfg(feature = "officials")]
fn held(id: &str, pin: &Pin, zip: &[u8], seal: &[u8], trust: Trust<'_>) -> Result<(), Fault> {
    let refused = |why| Fault::Refused {
        id: id.to_owned(),
        why,
    };
    let (_, package) = opened(id, pin, zip)?;
    let vouched = vouched_own(&package, seal, trust).map_err(refused)?;
    if vouched.provenance != Provenance::Reviewed {
        return Err(Fault::NotReviewed(id.to_owned()));
    }
    let said = manifest::read(package.manifest()).map_err(refused)?;
    let here = Here {
        system: said.platforms.first().copied(),
        ..Here::now()
    };
    admit_on(&package, Provenance::ReviewedToChangeTisty, &here).map_err(refused)?;
    Ok(())
}

#[cfg(feature = "officials")]
fn kept(at: &Path, bytes: &[u8]) -> io::Result<()> {
    let incoming = at.with_extension("incoming");
    std::fs::write(&incoming, bytes)?;
    std::fs::rename(incoming, at)
}

/// Brings each official fixed that is not here already, and keeps only what its signature holds.
#[cfg(feature = "officials")]
pub fn bring(
    home: &Path,
    trust: Trust<'_>,
    download: impl Fn(&str, u64) -> Result<Vec<u8>, String>,
) -> Result<Pins, Fault> {
    let pins = pins(home)?;
    if pins.is_empty() {
        return Ok(pins);
    }
    if trust.keys.is_none() {
        return Err(Fault::NoKeys);
    }
    let folder = home.join(BROUGHT);
    std::fs::create_dir_all(&folder)?;
    let downloaded = |url: &str, most: u64| {
        download(url, most).map_err(|why| Fault::NotDownloaded {
            url: url.to_owned(),
            why,
        })
    };
    for (id, pin) in &pins {
        let zip_at = folder.join(pin.zip(id));
        let seal_at = std::path::PathBuf::from(seal_of(&zip_at.to_string_lossy()));
        if let Ok(zip) = std::fs::read(&zip_at) {
            let seal = std::fs::read(&seal_at).unwrap_or_default();
            if held(id, pin, &zip, &seal, trust).is_ok() {
                continue;
            }
            std::fs::remove_file(&zip_at)?;
        }
        let url = pin.address(id);
        let zip = downloaded(&url, LIMITS.packed_bytes)?;
        let seal = downloaded(&seal_of(&url), SEAL_AT_MOST as u64)?;
        held(id, pin, &zip, &seal, trust)?;
        kept(&seal_at, &seal)?;
        kept(&zip_at, &zip)?;
    }
    Ok(pins)
}

#[cfg(test)]
#[path = "published_test.rs"]
mod tests;
