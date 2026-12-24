use std::collections::BTreeMap;

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::bridge::served;
use crate::manifest::{Permission, Reach};
use crate::permission::rule_of;
use crate::runs::{Here, Stated};
use crate::trust::Provenance;
use crate::{Refusal, api, came_with_tisty, is_official};

// In this computer's plugins folder: each package in `addons/<id>/`, and what the person approved apart, in `addon-records/<id>.json`,
// so a package never brings its own approval.
pub const PACKAGES: &str = "addons";
pub const RECORDS: &str = "addon-records";
// One empty file per official the person removed, so the installer never brings it back.
pub const REMOVED: &str = "addon-removed";
// One empty file per plugin the person turned off: apart from the health marks, which are written anew when they do not read.
pub const TURNED_OFF: &str = "addon-off";

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub id: String,
    pub required: bool,
    pub reach: Reach,
    /// The list or folder the person chose for a permission that can be narrowed, by its id, so renaming it keeps the grant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
}

impl Grant {
    pub fn of(permission: &Permission) -> Self {
        Self {
            id: permission.rule.id.to_owned(),
            required: permission.required,
            reach: permission.reach.clone(),
            within: None,
        }
    }

    pub fn same_reach(&self, other: &Self) -> bool {
        self.id == other.id && self.reach == other.reach
    }

    /// Whether what this one gives already holds all the other asks for.
    pub fn covers(&self, other: &Self) -> bool {
        let fewer = |mine: &Reach, asked: &Reach| match (mine, asked) {
            (Reach::Hosts(mine), Reach::Hosts(asked)) => asked.iter().all(|one| mine.contains(one)),
            _ => mine == asked,
        };
        self.id == other.id && fewer(&self.reach, &other.reach)
    }
}

// Kept as text, so a plugin whose api or permissions Tisty stopped knowing still has a name to warn with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Installed {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api: String,
    pub print: String,
    pub provenance: Provenance,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed_by: Option<String>,
    pub declared: Vec<Grant>,
    pub granted: Vec<Grant>,
    #[serde(default)]
    pub guides: BTreeMap<String, String>,
    /// The files outside Tisty the person approved on this computer, each among those the manifest names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked: Vec<String>,
    #[serde(default)]
    pub stated: Stated,
}

fn serves(grant: &Grant) -> bool {
    served(&grant.id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Ready,
    Short(Vec<String>),
    Disabled(Refusal),
}

impl Installed {
    pub fn is_official(&self) -> bool {
        is_official(&self.id, self.provenance)
    }

    pub fn came_with_tisty(&self) -> bool {
        came_with_tisty(&self.id, self.provenance)
    }

    pub fn is_as_judged(&self, judged: &Self) -> bool {
        (&self.id, &self.name, &self.print, self.provenance)
            == (&judged.id, &judged.name, &judged.print, judged.provenance)
    }

    pub fn standing(&self, served: &[(u64, u64)]) -> Standing {
        let Ok(api) = Version::parse(&self.api) else {
            return Standing::Disabled(Refusal::ApiUnreadable(self.api.clone()));
        };
        match api::serves(&api, served).and_then(|()| self.stated.fits(&Here::now())) {
            Ok(()) => match (self.unserved(), self.missing()) {
                (Some(id), _) => Standing::Disabled(Refusal::NotYet(id)),
                (None, missing) if missing.is_empty() => Standing::Ready,
                (None, missing) => Standing::Short(missing),
            },
            Err(why) => Standing::Disabled(why),
        }
    }

    fn unserved(&self) -> Option<String> {
        let mut needed = self.declared.iter().filter(|one| one.required);
        needed.find(|one| !serves(one)).map(|one| one.id.clone())
    }

    fn missing(&self) -> Vec<String> {
        self.declared
            .iter()
            .filter(|one| one.required && !self.has_granted(one))
            .map(|one| one.id.clone())
            .collect()
    }

    /// Served here, and either official or let in by the switch for community plugins.
    pub fn is_let_in(&self, served: &[(u64, u64)], community_on: bool) -> bool {
        self.standing(served) == Standing::Ready && (self.is_official() || community_on)
    }

    pub fn rules_its_documents(&self, served: &[(u64, u64)], community_on: bool) -> bool {
        matches!(self.standing(served), Standing::Ready | Standing::Short(_))
            && (self.is_official() || community_on)
    }

    pub fn offers_guide(&self, served: &[(u64, u64)], community_on: bool) -> bool {
        self.is_let_in(served, community_on)
            && self
                .granted
                .iter()
                .any(|one| one.id == crate::guide::PERMISSION)
            && self.guides.contains_key(crate::guide::GUIDE)
    }

    pub fn has_granted(&self, grant: &Grant) -> bool {
        self.granted.iter().any(|one| one.same_reach(grant))
    }

    pub fn has_declared(&self, grant: &Grant) -> bool {
        self.declared.iter().any(|one| one.same_reach(grant))
    }

    pub fn off(&self) -> Vec<&Grant> {
        self.declared
            .iter()
            .filter(|one| !self.has_granted(one) && self.within_ceiling(one) && serves(one))
            .collect()
    }

    pub fn let_go_unserved(&mut self) -> bool {
        self.let_go(serves)
    }

    fn let_go(&mut self, serves: impl Fn(&Grant) -> bool) -> bool {
        let before = self.granted.len();
        self.granted.retain(serves);
        self.granted.len() != before
    }

    pub fn within_ceiling(&self, grant: &Grant) -> bool {
        rule_of(&grant.id).is_some_and(|rule| self.provenance.allows(rule))
    }

    // Approved one by one when first needed, never at install, and only among what the manifest names.
    pub fn approve_linked(&mut self, named: &[String], asked: &[String]) -> Result<(), Refusal> {
        if let Some(one) = asked.iter().find(|one| !named.contains(one)) {
            return Err(Refusal::NotOffered(one.clone()));
        }
        for one in asked {
            if !self.linked.contains(one) {
                self.linked.push(one.clone());
            }
        }
        self.linked.sort();
        Ok(())
    }

    pub fn withdraw_linked(&mut self, pattern: &str) -> Result<(), Refusal> {
        let before = self.linked.len();
        self.linked.retain(|one| one != pattern);
        match self.linked.len() == before {
            true => Err(Refusal::NotOffered(pattern.to_owned())),
            false => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "record_test.rs"]
mod tests;
