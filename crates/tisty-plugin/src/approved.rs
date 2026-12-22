//! An installed plugin as it sits in the cache, read by the window and by the assistant's door alike.

use std::collections::BTreeMap;
use std::path::Path;

use crate::RESERVED_IDS;
use crate::archive::LIMITS;
use crate::health::{HEALTH, Marks};
use crate::manifest::{self, Manifest, id_well_formed};
use crate::package::{Package, names_a_device};
use crate::record::{Installed, PACKAGES, RECORDS};
use crate::trust::{Provenance, Roots, vouched};

pub const DEEPEST: usize = 32;

#[derive(Default)]
struct Gathered {
    contents: BTreeMap<String, Vec<u8>>,
    bytes: u64,
}

fn gather(folder: &Path, under: &str, into: &mut Gathered) -> Option<()> {
    if under.matches('/').count() >= DEEPEST {
        return None;
    }
    for entry in std::fs::read_dir(folder).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name().into_string().ok()?;
        let path = if under.is_empty() {
            name
        } else {
            format!("{under}/{name}")
        };
        let kind = entry.file_type().ok()?;
        if kind.is_dir() {
            gather(&entry.path(), &path, into)?;
        } else if kind.is_file() {
            let size = entry.metadata().ok()?.len();
            into.bytes += size;
            let over = into.contents.len() >= LIMITS.files
                || size > LIMITS.file_bytes
                || into.bytes > LIMITS.total_bytes;
            if over {
                return None;
            }
            let bytes = std::fs::read(entry.path()).ok()?;
            if bytes.len() as u64 != size {
                return None;
            }
            into.contents.insert(path, bytes);
        } else {
            return None;
        }
    }
    Some(())
}

/// What the person approved of one plugin, or none when it is not installed here.
pub fn record(cache: &Path, id: &str) -> Option<Installed> {
    // The id may come from a document, and `con.json` is a device on Windows whatever its folder.
    if !id_well_formed(id) || names_a_device(id) {
        return None;
    }
    let bytes = std::fs::read(cache.join(RECORDS).join(format!("{id}.json"))).ok()?;
    let record: Installed = serde_json::from_slice(&bytes).ok()?;
    (record.id == id).then_some(record)
}

/// The package on disk must still be the one approved: its print is taken again from every file.
pub fn package(cache: &Path, record: &Installed) -> Option<(Manifest, Package)> {
    let mut gathered = Gathered::default();
    gather(&cache.join(PACKAGES).join(&record.id), "", &mut gathered)?;
    let package = Package::from_contents(gathered.contents).ok()?;
    if package.print() != record.print {
        return None;
    }
    let manifest = manifest::read(package.manifest()).ok()?;
    (manifest.id == record.id).then_some((manifest, package))
}

/// An installed plugin that may speak here: let in, not stopped, and its package still the one approved.
pub fn let_in(
    cache: &Path,
    id: &str,
    served: &[(u64, u64)],
    community: bool,
) -> Option<(Installed, Manifest, Package)> {
    let record = admitted(cache, id, served, community)?;
    let (manifest, package) = package(cache, &record)?;
    Some((record, manifest, package))
}

fn admitted(cache: &Path, id: &str, served: &[(u64, u64)], community: bool) -> Option<Installed> {
    let record = record(cache, id)?;
    let stopped = std::fs::read(cache.join(HEALTH))
        .is_ok_and(|bytes| Marks::read(&bytes).stopped(id).is_some());
    (!stopped && record.rules_its_documents(served, community)).then_some(record)
}

pub enum Hold {
    Absent,
    Backed(Box<(Installed, Manifest, Package)>),
    Shut,
}

pub fn held(
    cache: &Path,
    id: &str,
    served: &[(u64, u64)],
    community: bool,
    backed: impl FnOnce(&Installed, &Manifest, &Package) -> bool,
) -> Hold {
    let Some(record) = admitted(cache, id, served, community) else {
        return Hold::Absent;
    };
    match package(cache, &record) {
        Some((manifest, package)) if backed(&record, &manifest, &package) => {
            Hold::Backed(Box::new((record, manifest, package)))
        }
        _ => Hold::Shut,
    }
}

pub fn backed(
    record: &Installed,
    manifest: &Manifest,
    package: &Package,
    makers: &[&str],
    directory: &str,
) -> bool {
    if record.name != manifest.name {
        return false;
    }
    let official = RESERVED_IDS.contains(&record.id.as_str());
    if package.review().is_none() && package.listing().is_none() {
        return !official;
    }
    let claimed = match official {
        true => record.provenance.max(Provenance::Reviewed),
        false => record.provenance,
    };
    makers.iter().any(|maker| {
        vouched(manifest, package, Roots { maker, directory }, &[])
            .is_ok_and(|found| found >= claimed)
    })
}

#[cfg(test)]
#[path = "approved_test.rs"]
mod tests;
