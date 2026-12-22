use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{PublicKey, Signature};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::package::sha256;

const SLH_DSA: [u8; 2] = *b"SL";
const KEY_BYTES: usize = 42;
const KEY_AT: usize = 10;
const LONGEST_SIGNATURE: usize = 16 << 10;

type Bare = [u8; KEY_BYTES - KEY_AT];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Key(String);

impl Key {
    pub fn new(said: impl Into<String>) -> Self {
        Self(said.into())
    }

    pub(crate) fn bare(&self) -> Option<Bare> {
        let bytes = STANDARD.decode(&self.0).ok()?;
        (bytes.len() == KEY_BYTES && bytes[..2] == SLH_DSA)
            .then(|| bytes[KEY_AT..].try_into().ok())
            .flatten()
    }

    pub fn print(&self) -> Option<String> {
        self.bare().map(|key| sha256(&key))
    }

    fn signed(&self, said: &[u8], signature: &str) -> bool {
        let (Some(_), Ok(key), Ok(signature)) = (
            self.bare(),
            PublicKey::from_base64(&self.0),
            Signature::decode(signature),
        ) else {
            return false;
        };
        key.verify(said, &signature, false).is_ok()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sealed {
    pub body: String,
    pub signature: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Said<T> {
    about: String,
    by: Key,
    said: T,
}

#[derive(Deserialize)]
struct Heading {
    about: String,
    by: Key,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broken {
    Unreadable,
    Unsigned,
    Another,
}

pub fn worded<T: Serialize>(about: &str, by: &Key, said: T) -> Option<String> {
    serde_json::to_string(&Said {
        about: about.to_owned(),
        by: by.clone(),
        said,
    })
    .ok()
}

impl Sealed {
    pub(crate) fn read<T: DeserializeOwned>(&self, by: &Key, about: &str) -> Result<T, Broken> {
        if self.signature.len() > LONGEST_SIGNATURE {
            return Err(Broken::Unreadable);
        }
        if !by.signed(self.body.as_bytes(), &self.signature) {
            return Err(Broken::Unsigned);
        }
        let heading: Heading = serde_json::from_str(&self.body).map_err(|_| Broken::Unreadable)?;
        if heading.about != about || heading.by != *by {
            return Err(Broken::Another);
        }
        serde_json::from_str::<Said<T>>(&self.body)
            .map(|one| one.said)
            .map_err(|_| Broken::Unreadable)
    }

    pub(crate) fn claims(&self) -> Option<Key> {
        serde_json::from_str::<Heading>(&self.body)
            .ok()
            .map(|one| one.by)
    }
}

#[cfg(test)]
#[path = "sealed_test.rs"]
mod tests;
