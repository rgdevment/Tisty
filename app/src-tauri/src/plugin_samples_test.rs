use std::collections::BTreeMap;

use tisty_plugin::directory::Index;
use tisty_plugin::keys::{self, Keys, Roots};
use tisty_plugin::sealed::{Key, Sealed};

const KEPT: &str = include_str!("../../../crates/tisty-plugin/src/samples_test.json");

#[derive(serde::Deserialize)]
pub struct Samples {
    pub roots: Roots,
    pub community: Key,
    pub officials: Key,
    pub signed: BTreeMap<String, Sealed>,
}

pub fn samples() -> Samples {
    serde_json::from_str(KEPT).unwrap()
}

impl Samples {
    pub fn list(&self, name: &str) -> Keys {
        keys::opened(&self.signed[name], &self.roots).unwrap()
    }

    pub fn index(&self, keys: &str, directory: &str) -> Vec<u8> {
        serde_json::to_vec(&Index {
            keys: self.signed[keys].clone(),
            directory: self.signed[directory].clone(),
        })
        .unwrap()
    }

    pub fn seal(&self, name: &str) -> Vec<u8> {
        serde_json::to_vec(&self.signed[name]).unwrap()
    }
}
