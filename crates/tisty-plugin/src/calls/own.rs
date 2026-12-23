use std::collections::BTreeMap;

use serde::de::{Deserializer, Error};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Call, Listed};
use crate::own::key_ok;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Key(pub String);

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Choice(pub Value);

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = String::deserialize(from)?;
        match key_ok(&said) {
            true => Ok(Self(said)),
            false => Err(D::Error::custom("key")),
        }
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct StoreGet {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name it was kept under.")
    )]
    pub key: Key,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct StoreSet {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "A name the plugin chooses, with no control characters. It is never a path."
        )
    )]
    pub key: Key,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Any JSON, up to 64 KB once written.")
    )]
    pub value: Value,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct StoreDelete {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name it was kept under.")
    )]
    pub key: Key,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct StoreList {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct SettingsGet {}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What the plugin kept under a name.")
)]
pub struct Stored {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What was kept, or null when there is nothing.")
    )]
    pub value: Value,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whether a name was let go.")
)]
pub struct Deleted {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "False when there was nothing under that name.")
    )]
    pub deleted: bool,
}

impl Call for StoreGet {
    const NAME: &'static str = "store.get";
    type Value = Stored;
}

impl Call for StoreSet {
    const NAME: &'static str = "store.set";
    type Value = ();
}

impl Call for StoreDelete {
    const NAME: &'static str = "store.delete";
    type Value = Deleted;
}

impl Call for StoreList {
    const NAME: &'static str = "store.list";
    type Value = Listed<Key>;
}

impl Call for SettingsGet {
    const NAME: &'static str = "settings.get";
    type Value = BTreeMap<String, Choice>;
}

#[cfg(feature = "contract")]
mod told;
