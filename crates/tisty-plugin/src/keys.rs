use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::package::is_sha256;
use crate::reserved;
use crate::sealed::{Broken, Key, Sealed, worded};

const KEYS: &str = "tisty.plugin.keys.v1";
pub const LIST_AT_MOST: usize = 12 << 10;
pub const KEPT_LIST: &str = "addon-keys.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roots {
    pub main: Key,
    pub spare: Key,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keys {
    pub serial: u64,
    pub until: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community: Option<Key>,
    /// Signs what Tisty publishes of its own, and nothing else; with none named, nobody's seal makes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub officials: Option<Key>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revoked: Vec<Key>,
    /// Packages taken back one by one, by their print, while the key that sealed them goes on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub packages: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Unreadable,
    Unsigned,
    Muddled,
}

pub fn to_sign(by: &Key, keys: &Keys) -> Option<String> {
    worded(KEYS, by, keys)
}

pub fn opened(sealed: &Sealed, roots: &Roots) -> Result<Keys, Fault> {
    let weight = sealed.body.len() + sealed.signature.len();
    if weight > LIST_AT_MOST {
        return Err(Fault::Unreadable);
    }
    let mut last = Fault::Unsigned;
    for root in [&roots.main, &roots.spare] {
        match sealed.read::<Keys>(root, KEYS) {
            Ok(keys) => {
                return if well_formed(&keys, roots) {
                    Ok(keys)
                } else {
                    Err(Fault::Muddled)
                };
            }
            Err(Broken::Unreadable) => last = Fault::Unreadable,
            Err(Broken::Unsigned | Broken::Another) => {}
        }
    }
    Err(last)
}

fn well_formed(keys: &Keys, roots: &Roots) -> bool {
    let mut seen = BTreeSet::new();
    let mut prints = BTreeSet::new();
    let packages = keys
        .packages
        .iter()
        .all(|print| is_sha256(print) && prints.insert(print));
    let signers = [&roots.main, &roots.spare]
        .into_iter()
        .chain(&keys.community)
        .chain(&keys.officials)
        .chain(&keys.revoked)
        .all(|key| key.bare().is_some_and(|one| seen.insert(one)));
    packages && signers
}

pub fn newer(held: Option<&Keys>, offered: &Sealed, roots: &Roots) -> Result<Option<Keys>, Fault> {
    let keys = opened(offered, roots)?;
    Ok(held
        .is_none_or(|one| keys.serial > one.serial)
        .then_some(keys))
}

pub fn in_force(home: &Path, roots: &Roots, built: Option<&Sealed>) -> Option<(Keys, Sealed)> {
    let built = built.and_then(|list| Some((opened(list, roots).ok()?, list.clone())));
    let kept = std::fs::read(home.join(KEPT_LIST))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Sealed>(&bytes).ok())
        .and_then(|list| {
            let held = built.as_ref().map(|(keys, _)| keys);
            Some((newer(held, &list, roots).ok()??, list))
        });
    kept.or(built)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoKey {
    None,
    Expired,
}

impl Keys {
    pub fn for_community(&self, now: u64) -> Result<&Key, NoKey> {
        self.standing(self.community.as_ref(), now)
    }

    /// The only key whose seal counts for that id: neither of the two ever answers for the other.
    pub fn key_of(&self, id: &str) -> Option<&Key> {
        match reserved(id) {
            true => self.officials.as_ref(),
            false => self.community.as_ref(),
        }
    }

    pub fn for_id(&self, id: &str, now: u64) -> Result<&Key, NoKey> {
        self.standing(self.key_of(id), now)
    }

    fn standing<'a>(&self, key: Option<&'a Key>, now: u64) -> Result<&'a Key, NoKey> {
        let key = key.ok_or(NoKey::None)?;
        if now > self.until {
            return Err(NoKey::Expired);
        }
        Ok(key)
    }

    pub fn has_revoked(&self, print: &str) -> bool {
        self.revoked
            .iter()
            .any(|one| one.print().as_deref() == Some(print))
    }

    pub fn has_taken_back(&self, package: &str) -> bool {
        self.packages.iter().any(|one| one == package)
    }
}

#[cfg(test)]
#[path = "keys_test.rs"]
mod tests;
