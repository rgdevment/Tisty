use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::classified::about_well_formed;
use crate::directory::served_from;
use crate::locale::FALLBACK;
use crate::package::{is_sha256, sha256};

/// Kept out of the index, which holds what is searched and has a limit no later version can raise for this one.
pub const MOST_BYTES: usize = 8 << 20;

/// Where the signed index says the long texts are, and what vouches for them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

impl Named {
    pub fn well_formed(&self) -> bool {
        served_from(&self.url)
            && is_sha256(&self.sha256)
            && (1..=MOST_BYTES as u64).contains(&self.size)
    }
}

/// What each plugin says of itself at length, by its id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Abouts(BTreeMap<String, About>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    pub about: String,
    #[serde(default)]
    pub locales: BTreeMap<String, String>,
}

impl Abouts {
    /// None unless they are the very ones the index named.
    pub fn read(bytes: &[u8], named: &Named) -> Option<Self> {
        let same = bytes.len() as u64 == named.size && sha256(bytes) == named.sha256;
        same.then(|| serde_json::from_slice(bytes).ok()).flatten()
    }

    pub fn of(&self, id: &str, tongue: &str) -> Option<&str> {
        let one = self.0.get(id)?;
        [tongue, FALLBACK]
            .into_iter()
            .find_map(|tongue| one.locales.get(tongue))
            .into_iter()
            .chain([&one.about])
            .map(String::as_str)
            .find(|said| about_well_formed(said))
    }
}

#[cfg(test)]
#[path = "abouts_test.rs"]
mod tests;
