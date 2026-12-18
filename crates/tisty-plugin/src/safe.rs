use serde::{Deserialize, Serialize};

const FAILED_STARTS_BEFORE_SAFE: u8 = 2;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Launches {
    failed: u8,
    open: Option<Open>,
    safe: Option<Safe>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Open {
    with_plugins: bool,
    loading: Option<String>,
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
        if let Some(open) = self.open.take()
            && open.with_plugins
        {
            self.failed = self.failed.saturating_add(1);
            if self.safe.is_none() && self.failed >= FAILED_STARTS_BEFORE_SAFE {
                self.safe = Some(Safe {
                    suspect: open.loading,
                });
            }
        }
        let start = match &self.safe {
            Some(safe) => Start::Safe(safe.clone()),
            None => Start::WithPlugins,
        };
        self.open = Some(Open {
            with_plugins: with_plugins && self.safe.is_none(),
            loading: None,
        });
        start
    }

    pub fn loading(&mut self, id: &str) {
        if let Some(open) = self.open.as_mut().filter(|open| open.with_plugins) {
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
    }

    // Only the person leaves safe mode, or two crashes and one quiet start would loop for ever.
    pub fn resume(&mut self) {
        self.safe = None;
        self.failed = 0;
    }

    pub fn safe(&self) -> Option<&Safe> {
        self.safe.as_ref()
    }
}

#[cfg(test)]
#[path = "safe_test.rs"]
mod tests;
