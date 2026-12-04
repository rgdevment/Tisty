use std::path::{Path, PathBuf};

#[cfg(tisty_flag = "relay")]
use jiff::Timestamp;
#[cfg(tisty_flag = "relay")]
use serde::{Deserialize, Serialize};

#[cfg(tisty_flag = "relay")]
use super::format::{self, Row, Upstream};

const FOLDER: &str = "relay";
#[cfg(tisty_flag = "relay")]
const NAME_AT_MOST: usize = 64;

#[cfg(tisty_flag = "relay")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Git {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    pub uncommitted: u32,
    pub ahead: u32,
    pub behind: u32,
    pub upstream: Upstream,
}

#[cfg(tisty_flag = "relay")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Local {
    pub folder: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git: Option<Git>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<Timestamp>,
    pub last: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stalled_until: Option<Timestamp>,
}

#[cfg(tisty_flag = "relay")]
impl Local {
    pub fn fresh(folder: &str, at: Timestamp) -> Self {
        Self {
            folder: folder.to_string(),
            origin: None,
            client: None,
            task: None,
            git: None,
            checked: None,
            last: at,
            ended: None,
            stalled_until: None,
        }
    }

    pub fn row(&self, store: &str) -> Option<Row> {
        let git = self.git.as_ref()?;
        if git
            .branch
            .as_deref()
            .is_some_and(|branch| !format::is_branch(branch))
        {
            return None;
        }
        let repo = super::repo::key(store, self.origin.as_deref()?)?;
        Some(Row {
            repo,
            branch: git.branch.clone(),
            commit: git
                .commit
                .clone()
                .filter(|commit| format::is_commit(commit)),
            uncommitted: git.uncommitted.min(format::COUNT_AT_MOST),
            ahead: git.ahead.min(format::COUNT_AT_MOST),
            behind: git.behind.min(format::COUNT_AT_MOST),
            upstream: git.upstream,
            client: self
                .client
                .clone()
                .filter(|client| format::is_client(client)),
            task: self.task.clone().filter(|task| format::is_task(task)),
            checked: self.checked.unwrap_or(self.last),
            last: self.last,
            ended: self.ended,
        })
    }

    pub fn open_turn(&self) -> bool {
        self.ended.is_none_or(|ended| self.last > ended)
    }
}

pub fn folder(cache: &Path) -> PathBuf {
    cache.join(FOLDER)
}

#[cfg(tisty_flag = "relay")]
pub fn file(cache: &Path, session: &str, folder_said: &str) -> Option<PathBuf> {
    let sound = !session.is_empty()
        && session.len() <= NAME_AT_MOST
        && session
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || one == b'-' || one == b'_');
    sound.then(|| folder(cache).join(format!("{session}-{:016x}.json", printed(folder_said))))
}

#[cfg(tisty_flag = "relay")]
pub fn held(cache: &Path, session: &str, folder_said: &str) -> Option<Local> {
    let at = file(cache, session, folder_said)?;
    let bytes = std::fs::read(at).ok()?;
    serde_json::from_slice(&bytes).ok()
}

#[cfg(tisty_flag = "relay")]
pub fn latest(cache: &Path, session: &str) -> Option<Local> {
    let prefix = format!("{session}-");
    std::fs::read_dir(folder(cache))
        .ok()?
        .flatten()
        .filter(|one| {
            one.file_name()
                .to_str()
                .and_then(|name| name.strip_prefix(&prefix))
                .and_then(|rest| rest.strip_suffix(".json"))
                .is_some_and(|hash| {
                    hash.len() == 16 && hash.bytes().all(|one| one.is_ascii_hexdigit())
                })
        })
        .filter_map(|one| std::fs::read(one.path()).ok())
        .filter_map(|bytes| serde_json::from_slice::<Local>(&bytes).ok())
        .max_by_key(|one| one.last)
}

#[cfg(tisty_flag = "relay")]
pub fn keep(cache: &Path, session: &str, local: &Local) -> bool {
    let Some(at) = file(cache, session, &local.folder) else {
        return false;
    };
    let Ok(bytes) = serde_json::to_vec(local) else {
        return false;
    };
    super::written(&at, &bytes)
}

#[cfg(tisty_flag = "relay")]
pub fn all(cache: &Path, now: Timestamp) -> Vec<Local> {
    let Ok(entries) = std::fs::read_dir(folder(cache)) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for at in entries.flatten().map(|one| one.path()) {
        if at.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let read = std::fs::read(&at)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Local>(&bytes).ok());
        match read {
            Some(local) if format::fresh(local.last, now) => found.push(local),
            _ => {
                let _ = std::fs::remove_file(&at);
            }
        }
    }
    found.sort_by_key(|one| std::cmp::Reverse(one.last));
    found
}

pub fn forget(cache: &Path) {
    let _ = std::fs::remove_dir_all(folder(cache));
}

#[cfg(tisty_flag = "relay")]
fn printed(said: &str) -> u64 {
    said.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(all(test, tisty_flag = "relay"))]
#[path = "local_test.rs"]
mod tests;
