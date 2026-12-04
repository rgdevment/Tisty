mod format;
mod local;
#[cfg(tisty_flag = "relay")]
mod reading;
#[cfg(tisty_flag = "relay")]
mod repo;
mod travel;

use std::collections::BTreeSet;
use std::path::Path;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

// Without the `relay` feature only the format, reading and laying down a record and forgetting the local notes stay: a build that sent one before still clears it on join and restore.
pub use format::{
    BRANCH_AT_MOST, COMMIT_LEN, KEPT_DAYS, ROWS_AT_MOST, Record, Row, Upstream, VERSION, is_branch,
    is_client, is_commit,
};
pub use local::forget as forget_locals;
#[cfg(tisty_flag = "relay")]
pub use local::{Git, Local, all as locals, held, keep, latest};
#[cfg(tisty_flag = "relay")]
pub use reading::{Kept, Recent, heard_far, kept, recent, stirred};
#[cfg(tisty_flag = "relay")]
pub use repo::{Rewrite, key, matches_rule, normalized};
pub use travel::{FILE, lay_down, own, own_file};
#[cfg(tisty_flag = "relay")]
pub use travel::{Pace, Upkept, others, rebuild, upkeep, wiped_elsewhere};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consent {
    pub since: Timestamp,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub sends: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub left_out: BTreeSet<String>,
}

#[cfg(tisty_flag = "relay")]
impl Consent {
    pub fn new(since: Timestamp) -> Self {
        Self {
            since,
            sends: BTreeSet::new(),
            left_out: BTreeSet::new(),
        }
    }

    pub fn left_out(&self, origin: &str) -> bool {
        self.left_out
            .iter()
            .any(|rule| repo::matches_rule(origin, rule))
    }

    pub fn travels(&self, origin: &str) -> bool {
        self.sends.contains(origin) && !self.left_out(origin)
    }

    pub fn pending(&self, origin: &str) -> bool {
        !self.sends.contains(origin) && !self.left_out(origin)
    }
}

#[cfg(tisty_flag = "relay")]
#[derive(Debug, Default, Clone, Deserialize)]
pub struct Seated {
    #[serde(default)]
    pub relay: Option<Consent>,
    #[serde(default)]
    pub device_id: Option<String>,
}

#[cfg(tisty_flag = "relay")]
impl Seated {
    pub fn of(paths: &crate::Paths) -> Self {
        std::fs::read_to_string(paths.config_file())
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }
}

pub(crate) fn written(at: &Path, bytes: &[u8]) -> bool {
    let Some(parent) = at.parent() else {
        return false;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return false;
    }
    let Some(name) = at.file_name().and_then(|one| one.to_str()) else {
        return false;
    };
    let aside = parent.join(format!("{name}.{}.tmp", std::process::id()));
    let done = std::fs::write(&aside, bytes).is_ok() && std::fs::rename(&aside, at).is_ok();
    if !done {
        let _ = std::fs::remove_file(&aside);
    }
    done
}

pub(crate) fn device_folder(said: &str) -> bool {
    !said.is_empty()
        && said.len() <= 128
        && said
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || one == b'-' || one == b'_')
}
