use std::cell::OnceCell;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::bundled::Prints;
use crate::keys::{self, Keys, LIST_AT_MOST, Roots};
use crate::package::Package;
use crate::record::Installed;
use crate::sealed::Sealed;
use crate::trust::{Provenance, SEAL_AT_MOST, said_by};
use crate::{compiled, manifest, reserved};

pub const BACKINGS: &str = "addon-seals";
const BACKING_AT_MOST: usize = 2 * (LIST_AT_MOST + SEAL_AT_MOST);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Backing {
    pub keys: Sealed,
    pub seal: Sealed,
}

#[derive(Debug, Clone, Copy)]
pub struct Against<'a> {
    pub roots: Option<&'a Roots>,
    pub keys: Option<&'a Keys>,
    pub prints: Prints<'a>,
}

impl Backing {
    fn says(&self, package: &Package, against: &Against<'_>) -> Option<Provenance> {
        let manifest = manifest::read_again(package.manifest()).ok()?;
        let then = keys::opened(&self.keys, against.roots?).ok()?;
        let key = then.key_of(&manifest.id)?;
        let now = against.keys?;
        if now.has_revoked(&key.print()?) || now.has_taken_back(&package.print()) {
            return None;
        }
        said_by(key, &manifest, package, &self.seal).ok()
    }
}

pub fn backs(
    record: &Installed,
    package: &Package,
    kept: Option<&Backing>,
    against: &Against<'_>,
) -> bool {
    let (id, print) = (record.id.as_str(), package.print());
    let named = manifest::read_again(package.manifest())
        .is_ok_and(|one| one.id == record.id && one.name == record.name);
    if print != record.print || !named {
        return false;
    }
    let reserved = reserved(id);
    let sealed = || kept.and_then(|one| one.says(package, against));
    match record.provenance {
        Provenance::Loose => {
            !reserved && !against.keys.is_some_and(|keys| keys.has_taken_back(&print))
        }
        Provenance::Listed | Provenance::Reviewed => {
            !reserved && sealed().is_some_and(|found| found >= record.provenance)
        }
        Provenance::ReviewedToChangeTisty => {
            reserved
                && (against.prints.contains(&(id, print.as_str()))
                    || sealed() == Some(Provenance::ReviewedToChangeTisty))
        }
    }
}

pub struct Judge<'a> {
    home: &'a Path,
    prints: Prints<'a>,
    roots: Option<&'a Roots>,
    built: Option<&'a Sealed>,
    keys: OnceCell<Option<Keys>>,
}

impl<'a> Judge<'a> {
    pub fn at(home: &'a Path, prints: Prints<'a>) -> Self {
        Self::with(home, prints, compiled::roots(), compiled::list())
    }

    pub(crate) const fn with(
        home: &'a Path,
        prints: Prints<'a>,
        roots: Option<&'a Roots>,
        built: Option<&'a Sealed>,
    ) -> Self {
        Self {
            home,
            prints,
            roots,
            built,
            keys: OnceCell::new(),
        }
    }

    pub fn backs(&self, record: &Installed, package: &Package) -> bool {
        // Checking a signature is slow, so the keys are opened once for every plugin and only when one of them did not come with this Tisty.
        let own = record.provenance == Provenance::ReviewedToChangeTisty
            && self
                .prints
                .contains(&(record.id.as_str(), record.print.as_str()));
        let sealed = !own && record.provenance != Provenance::Loose;
        let against = Against {
            roots: self.roots,
            keys: (!own).then(|| self.keys()).flatten(),
            prints: self.prints,
        };
        let kept = sealed.then(|| kept(self.home, &record.id)).flatten();
        backs(record, package, kept.as_ref(), &against)
    }

    fn keys(&self) -> Option<&Keys> {
        self.keys
            .get_or_init(|| {
                let (keys, _) = keys::in_force(self.home, self.roots?, self.built)?;
                Some(keys)
            })
            .as_ref()
    }
}

pub type Backs<'a> = &'a dyn Fn(&Installed, &Package) -> bool;

pub fn judging<'a>(
    home: &'a Path,
    prints: Prints<'a>,
) -> impl Fn(&Installed, &Package) -> bool + 'a {
    let judge = Judge::at(home, prints);
    move |record, package| judge.backs(record, package)
}

pub fn backed(home: &Path, record: &Installed, package: &Package, prints: Prints<'_>) -> bool {
    Judge::at(home, prints).backs(record, package)
}

fn at(home: &Path, id: &str) -> PathBuf {
    home.join(BACKINGS).join(format!("{id}.json"))
}

pub fn kept(home: &Path, id: &str) -> Option<Backing> {
    let bytes = std::fs::read(at(home, id)).ok()?;
    if bytes.len() > BACKING_AT_MOST {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

/// There is a seal and it could not be read now, which says nothing of what it holds.
pub fn unread(home: &Path, id: &str) -> bool {
    std::fs::read(at(home, id)).is_err_and(|why| why.kind() != io::ErrorKind::NotFound)
}

pub fn keep(home: &Path, id: &str, backing: Option<&Backing>) -> io::Result<()> {
    let to = at(home, id);
    let Some(backing) = backing else {
        return match std::fs::remove_file(to) {
            Err(why) if why.kind() != io::ErrorKind::NotFound => Err(why),
            _ => Ok(()),
        };
    };
    std::fs::create_dir_all(home.join(BACKINGS))?;
    let written = home.join(BACKINGS).join(format!(".{id}.json.incoming"));
    std::fs::write(&written, serde_json::to_vec(backing)?)?;
    std::fs::rename(written, to)
}

#[cfg(test)]
#[path = "backing_test.rs"]
mod tests;
