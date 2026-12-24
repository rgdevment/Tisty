use serde::{Deserialize, Serialize};

use crate::RESERVED_IDS;

const FAILED_STARTS_BEFORE_SAFE: u8 = 2;
const ENDED_HELD_BEFORE_SAFE: u8 = 2;

/// Where the starts are kept, beside the records.
pub const LAUNCHES: &str = "addon-launches.json";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Launches {
    failed: u8,
    open: Option<Open>,
    safe: Option<Safe>,
    #[serde(default)]
    restore: Option<String>,
    #[serde(default)]
    restored: Vec<String>,
    #[serde(default)]
    without: Vec<String>,
    #[serde(default)]
    held: Option<Held>,
    #[serde(default)]
    ended_held: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Open {
    with_plugins: bool,
    loading: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Held {
    suspect: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Safe {
    pub suspect: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
    WithPlugins,
    Safe(Safe),
}

impl Launches {
    pub fn read(bytes: &[u8]) -> Self {
        serde_json::from_slice(bytes).unwrap_or_default()
    }

    pub fn written(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn begin(&mut self, with_plugins: bool) -> Start {
        match (self.held.take(), self.open.take()) {
            (Some(held), _) => self.ended_held_by(held),
            (None, Some(open)) => self.crashed(open),
            // It opened and was answering when it ended, however it ended.
            (None, None) => self.ended_held = 0,
        }
        self.open = Some(Open {
            with_plugins: with_plugins && self.safe.is_none(),
            loading: None,
        });
        self.started()
    }

    // An official never sends Tisty to safe mode: its installer copy comes back once, then it starts without it.
    fn crashed(&mut self, open: Open) {
        match open.loading {
            Some(id) if is_official(&id) && self.restored.contains(&id) => {
                if !self.without.contains(&id) {
                    self.without.push(id);
                }
            }
            Some(id) if is_official(&id) => {
                self.restored.push(id.clone());
                self.restore = Some(id);
            }
            loading if open.with_plugins => {
                self.failed = self.failed.saturating_add(1);
                if self.safe.is_none() && self.failed >= FAILED_STARTS_BEFORE_SAFE {
                    self.safe = Some(Safe { suspect: loading });
                }
            }
            _ => {}
        }
    }

    fn ended_held_by(&mut self, held: Held) {
        self.ended_held = self.ended_held.saturating_add(1);
        if self.safe.is_none() && self.ended_held >= ENDED_HELD_BEFORE_SAFE {
            self.safe = Some(Safe {
                suspect: held.suspect,
            });
        }
    }

    fn started(&self) -> Start {
        match &self.safe {
            Some(safe) => Start::Safe(safe.clone()),
            None => Start::WithPlugins,
        }
    }

    pub fn take_restore(&mut self) -> Option<String> {
        self.restore.take()
    }

    pub fn loading(&mut self, id: &str) {
        if let Some(open) = self
            .open
            .as_mut()
            .filter(|open| open.with_plugins || is_official(id))
        {
            open.loading = Some(id.to_owned());
        }
    }

    pub fn loaded(&mut self) {
        if let Some(open) = self.open.as_mut() {
            open.loading = None;
        }
    }

    pub fn opened(&mut self) {
        self.open = None;
        self.failed = 0;
        self.restored.clear();
    }

    /// Once open, the window stopped answering with community plugins in it. It counts only if Tisty ends like that.
    pub fn held(&mut self, suspect: Option<String>) {
        if self.held.is_none() {
            self.held = Some(Held { suspect });
        }
    }

    pub fn answers(&mut self) {
        self.held = None;
    }

    /// Left on purpose before it finished opening: the next start counts nothing against it.
    pub fn left(&mut self) {
        self.open = None;
    }

    pub fn without(&self) -> &[String] {
        &self.without
    }

    // Only the person leaves safe mode, or two crashes and one quiet start would loop for ever.
    pub fn resume(&mut self) {
        self.safe = None;
        self.failed = 0;
        self.ended_held = 0;
        self.without.clear();
    }

    pub fn safe(&self) -> Option<&Safe> {
        self.safe.as_ref()
    }

    /// The plugin a crash was laid on: the suspect of safe mode, or an official that starts without itself.
    pub fn failed(&self, id: &str) -> bool {
        self.safe
            .as_ref()
            .is_some_and(|safe| safe.suspect.as_deref() == Some(id))
            || self.without.iter().any(|one| one == id)
    }
}

fn is_official(id: &str) -> bool {
    RESERVED_IDS.contains(&id)
}

#[cfg(test)]
#[path = "safe_test.rs"]
mod tests;
