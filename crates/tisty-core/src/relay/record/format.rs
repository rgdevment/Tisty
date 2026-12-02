use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;
pub const KEPT_DAYS: i64 = 14;
pub const ROWS_AT_MOST: usize = 12;
pub const BRANCH_AT_MOST: usize = 100;
pub const COUNT_AT_MOST: u32 = 1_000_000;
pub const COMMIT_LEN: usize = 7;
pub const REPO_LEN: usize = 16;
const BYTES_AT_MOST: usize = 64 * 1024;
const SKEW_SECONDS: i64 = 5 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Upstream {
    Set,
    Gone,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub repo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    pub uncommitted: u32,
    pub ahead: u32,
    pub behind: u32,
    pub upstream: Upstream,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    pub checked: Timestamp,
    pub last: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub relay: u32,
    pub written: Timestamp,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<Row>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiped_all: Option<Timestamp>,
}

impl Row {
    pub fn open_turn(&self) -> bool {
        self.ended.is_none_or(|ended| self.last > ended)
    }

    pub fn same_facts(&self, other: &Row) -> bool {
        self.repo == other.repo
            && self.branch == other.branch
            && self.commit == other.commit
            && self.uncommitted == other.uncommitted
            && self.ahead == other.ahead
            && self.behind == other.behind
            && self.upstream == other.upstream
            && self.client == other.client
            && self.task == other.task
            && self.open_turn() == other.open_turn()
    }

    pub fn sound(&self, now: Timestamp) -> bool {
        is_repo(&self.repo)
            && self.branch.as_deref().is_none_or(is_branch)
            && self.commit.as_deref().is_none_or(is_commit)
            && [self.uncommitted, self.ahead, self.behind]
                .iter()
                .all(|count| *count <= COUNT_AT_MOST)
            && self.client.as_deref().is_none_or(is_client)
            && self.task.as_deref().is_none_or(is_task)
            && not_ahead(self.checked, now)
            && not_ahead(self.last, now)
            && self.ended.is_none_or(|ended| not_ahead(ended, now))
            && fresh(self.last, now)
    }
}

impl Record {
    pub fn tombstone(written: Timestamp, wiped_all: Option<Timestamp>) -> Self {
        Self {
            relay: VERSION,
            written,
            rows: Vec::new(),
            off: true,
            wiped_all,
        }
    }

    pub fn is_tombstone(&self) -> bool {
        self.off
    }

    pub fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn read(bytes: &[u8], now: Timestamp) -> Option<Self> {
        if bytes.len() > BYTES_AT_MOST {
            return None;
        }
        let mut record: Record = serde_json::from_slice(bytes).ok()?;
        if record.relay != VERSION || !not_ahead(record.written, now) {
            return None;
        }
        if record.wiped_all.is_some_and(|wiped| !not_ahead(wiped, now)) {
            record.wiped_all = None;
        }
        record.rows.retain(|row| row.sound(now));
        record.rows.truncate(ROWS_AT_MOST);
        if record.off {
            record.rows.clear();
        }
        Some(record)
    }
}

pub fn fresh(at: Timestamp, now: Timestamp) -> bool {
    now.duration_since(at) <= SignedDuration::from_hours(24 * KEPT_DAYS)
}

fn not_ahead(at: Timestamp, now: Timestamp) -> bool {
    at.duration_since(now) <= SignedDuration::from_secs(SKEW_SECONDS)
}

pub fn is_repo(said: &str) -> bool {
    said.len() == REPO_LEN
        && said
            .bytes()
            .all(|one| matches!(one, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn is_commit(said: &str) -> bool {
    said.len() == COMMIT_LEN
        && said
            .bytes()
            .all(|one| matches!(one, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn is_client(said: &str) -> bool {
    crate::agent::client_id(said) == Some(said)
}

pub fn is_task(said: &str) -> bool {
    said.parse::<crate::TaskId>().is_ok()
}

pub fn is_branch(said: &str) -> bool {
    let allowed = said
        .bytes()
        .all(|one| one.is_ascii_alphanumeric() || b"-_./+#@".contains(&one));
    allowed
        && !said.is_empty()
        && said.len() <= BRANCH_AT_MOST
        && !said.contains("..")
        && !said.contains("@{")
        && !said.contains("//")
        && !said.starts_with(['-', '.', '/'])
        && !said.ends_with(['/', '.'])
        && !said.ends_with(".lock")
        && said != "@"
}

#[cfg(test)]
#[path = "format_test.rs"]
mod tests;
