use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::ErrorKind;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::directory::{Directory, Reason};
use crate::record::Installed;
use crate::reserved;

// Three in a row stop a plugin: one slow answer is a bad moment, three are a plugin that stopped working.
pub const FAILURES_BEFORE_STOP: u8 = 3;
// Beside the records: what stopped and why, and which officials wait for the person's answer to a new version.
pub const HEALTH: &str = "addon-health.json";
// Each window that showed a process says that it ended, some only once a page they ask has not answered.
const ONE_FALL: Duration = Duration::from_secs(13);

// What a plugin fails at is what it stops doing; anything Tisty refuses it is not its failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fault {
    // A call of Tisty's (an event, a command, the watch's ping) found no answer in time.
    Silent,
    // Its answer could not be read, or was past the size the bridge takes.
    Unreadable,
    // It sent more than the bridge takes in a second.
    Flooded,
    // Its frame went to another page, which no plugin may do.
    Navigated,
    // The process of its frame ended. Kept as `Silent`, which every Tisty reads.
    #[serde(skip)]
    Fallen,
}

impl Fault {
    pub fn named(said: &str) -> Option<Self> {
        match said {
            "silent" => Some(Self::Silent),
            "unreadable" => Some(Self::Unreadable),
            "flooded" => Some(Self::Flooded),
            "navigated" => Some(Self::Navigated),
            "fallen" => Some(Self::Fallen),
            _ => None,
        }
    }

    fn kept(self) -> Self {
        match self {
            Self::Fallen => Self::Silent,
            other => other,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Health {
    failures_in_a_row: u8,
    bundled_back: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failed {
    Again,
    Stopped,
    BundledBack,
}

impl Health {
    pub fn failed(&mut self, id: &str) -> Failed {
        self.failures_in_a_row = self.failures_in_a_row.saturating_add(1);
        if self.failures_in_a_row < FAILURES_BEFORE_STOP {
            Failed::Again
        } else if reserved(id) && !self.bundled_back {
            self.bundled_back = true;
            self.failures_in_a_row = 0;
            Failed::BundledBack
        } else {
            Failed::Stopped
        }
    }

    // With no page left to answer it counts at once, and the system may have ended it, so the first is nobody's fault.
    pub fn fell(&mut self) -> Failed {
        self.failures_in_a_row = 0;
        match std::mem::replace(&mut self.bundled_back, true) {
            false => Failed::BundledBack,
            true => Failed::Stopped,
        }
    }

    pub fn worked(&mut self) {
        self.failures_in_a_row = 0;
    }
}

// Each plugin's count, for as long as Tisty runs: a plugin has two frames, so no frame keeps it alone.
#[derive(Debug, Default)]
pub struct Ward {
    health: HashMap<String, Health>,
    falls: HashMap<String, (String, Instant)>,
}

impl Ward {
    pub fn failed(&mut self, id: &str) -> Failed {
        self.health.entry(id.to_owned()).or_default().failed(id)
    }

    /// None when another window already said it of the same process, and it counts once.
    pub fn fell(&mut self, id: &str, window: &str, at: Instant) -> Option<Failed> {
        if let Some((first, when)) = self.falls.get(id)
            && first != window
            && at.duration_since(*when) < ONE_FALL
        {
            return None;
        }
        self.falls.insert(id.to_owned(), (window.to_owned(), at));
        Some(self.health.entry(id.to_owned()).or_default().fell())
    }

    pub fn worked(&mut self, id: &str) {
        if let Some(health) = self.health.get_mut(id) {
            health.worked();
        }
    }

    // Turned on again by the person: it starts with no failures and may have its installer copy back once more.
    pub fn forget(&mut self, id: &str) {
        self.health.remove(id);
    }
}

/// Why the directory withdrew the version installed here, and whether the person turned it on again knowing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdrawal {
    version: String,
    pub reason: Reason,
    pub why: String,
    on: String,
    #[serde(default)]
    answered: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marks {
    #[serde(default)]
    stopped: BTreeMap<String, Fault>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    paused: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    withdrawn: BTreeMap<String, Withdrawal>,
}

impl Marks {
    pub fn read(bytes: &[u8]) -> Self {
        serde_json::from_slice(bytes).unwrap_or_default()
    }

    /// The marks of that home; None when they are there and do not read, which is not the same as having none.
    pub fn under(home: &Path) -> Option<Self> {
        match std::fs::read(home.join(HEALTH)) {
            Ok(bytes) => serde_json::from_slice(&bytes).ok(),
            Err(why) if why.kind() == ErrorKind::NotFound => Some(Self::default()),
            Err(_) => None,
        }
    }

    pub fn written(&self) -> Vec<u8> {
        serde_json::to_vec_pretty(self).unwrap_or_default()
    }

    pub fn stop(&mut self, id: &str, fault: Fault) {
        self.stopped.insert(id.to_owned(), fault.kept());
    }

    pub fn stopped(&self, id: &str) -> Option<Fault> {
        self.stopped.get(id).copied()
    }

    pub fn again(&mut self, id: &str) -> bool {
        self.stopped.remove(id).is_some()
    }

    /// Whether the directory pauses it now. The same withdrawal pauses once: what the person answered holds.
    pub fn withdraw(&mut self, record: &Installed, directory: &Directory) -> bool {
        let Some(said) = directory.pauses(&record.id, &record.version) else {
            return false;
        };
        let known = self.withdrawn.get(&record.id).is_some_and(|one| {
            one.version == record.version && one.reason == said.reason && one.on == said.on
        });
        if known {
            return false;
        }
        let withdrawal = Withdrawal {
            version: record.version.clone(),
            reason: said.reason,
            why: said.why.clone(),
            on: said.on.clone(),
            answered: false,
        };
        self.withdrawn.insert(record.id.clone(), withdrawal);
        true
    }

    /// The withdrawal that still waits for the person's answer, of the very version installed.
    pub fn withdrawn(&self, record: &Installed) -> Option<&Withdrawal> {
        self.withdrawn
            .get(&record.id)
            .filter(|one| !one.answered && one.version == record.version)
    }

    /// Out until the person turns it on: it stopped for failing, or the directory withdrew it.
    pub fn keeps_out(&self, record: &Installed) -> bool {
        self.stopped(&record.id).is_some() || self.withdrawn(record).is_some()
    }

    /// Turned on by the person, whatever kept it out. Whether that changed anything.
    pub fn turn_on(&mut self, id: &str) -> bool {
        let answered = self
            .withdrawn
            .get_mut(id)
            .is_some_and(|one| !std::mem::replace(&mut one.answered, true));
        self.again(id) || answered
    }

    /// Whether it had a mark of any kind.
    pub fn forget(&mut self, id: &str) -> bool {
        let withdrawn = self.withdrawn.remove(id).is_some();
        let paused = self.pause(id, false);
        self.again(id) || paused || withdrawn
    }

    pub fn is_paused(&self, id: &str) -> bool {
        self.paused.contains(id)
    }

    /// Whether that changed anything.
    pub fn pause(&mut self, id: &str, waits: bool) -> bool {
        if waits {
            self.paused.insert(id.to_owned())
        } else {
            self.paused.remove(id)
        }
    }
}

#[cfg(test)]
#[path = "health_test.rs"]
mod tests;
