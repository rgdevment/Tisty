use semver::{Prerelease, Version, VersionReq};
use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::manifest::{Manifest, Reach};
use crate::record::Grant;

// What a release stamps over: a copy nobody stamped is a developer's, so no range is held against it.
const UNSTAMPED: Version = Version::new(0, 1, 0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    Macos,
    Linux,
}

impl Platform {
    pub fn named(said: &str) -> Option<Self> {
        match said {
            "windows" => Some(Self::Windows),
            "macos" => Some(Self::Macos),
            "linux" => Some(Self::Linux),
            _ => None,
        }
    }

    fn shown(self) -> &'static str {
        match self {
            Self::Windows => "Windows",
            Self::Macos => "macOS",
            Self::Linux => "Linux",
        }
    }
}

/// The Tisty a plugin would run on: its version and the system under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Here {
    pub version: Version,
    pub system: Option<Platform>,
}

impl Here {
    pub fn now() -> Self {
        Self {
            version: Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(UNSTAMPED),
            system: Platform::named(std::env::consts::OS),
        }
    }
}

/// What a plugin says of itself in its manifest, kept with what the person approved.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stated {
    /// None in a record written before Tisty kept it, which nothing is held against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tisty: Option<VersionReq>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub platforms: Vec<Platform>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub whys: Vec<Why>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Why {
    pub id: String,
    pub reach: Reach,
    pub why: String,
}

impl Stated {
    pub fn of(manifest: &Manifest) -> Self {
        Self {
            tisty: Some(manifest.tisty.clone()),
            platforms: manifest.platforms.clone(),
            whys: manifest
                .permissions
                .iter()
                .map(|one| Why {
                    id: one.rule.id.to_owned(),
                    reach: one.reach.clone(),
                    why: one.why.clone(),
                })
                .collect(),
        }
    }

    pub fn why(&self, grant: &Grant) -> Option<&str> {
        self.whys
            .iter()
            .find(|one| one.id == grant.id && one.reach == grant.reach)
            .map(|one| one.why.as_str())
    }

    pub fn asks_once(&self, id: &str) -> bool {
        self.whys.iter().filter(|one| one.id == id).count() < 2
    }

    pub fn fits(&self, here: &Here) -> Result<(), Refusal> {
        if !self.platforms.is_empty()
            && !here.system.is_some_and(|one| self.platforms.contains(&one))
        {
            let named: Vec<&str> = self.platforms.iter().map(|one| one.shown()).collect();
            return Err(Refusal::OtherSystem(named.join(", ")));
        }
        match &self.tisty {
            Some(asked)
                if here.version != UNSTAMPED
                    && !asked.matches(&here.version)
                    && !asked.matches(&released(here)) =>
            {
                Err(Refusal::OtherTisty(asked.to_string()))
            }
            _ => Ok(()),
        }
    }
}

// A range leaves pre-releases out unless it names one, and the one before 1.61.0 is already that Tisty.
fn released(here: &Here) -> Version {
    Version {
        pre: Prerelease::EMPTY,
        ..here.version.clone()
    }
}

#[cfg(test)]
#[path = "runs_test.rs"]
mod tests;
