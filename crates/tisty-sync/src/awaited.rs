use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use tisty_core::witness::{self, Fact, channel};

pub(crate) const LANDING: u64 = 60 * 60;
const REMEMBERED: u64 = 24 * 60 * 60;
/// However long the signed log keeps arriving, a body waits no longer than this from its first sight.
pub(crate) const AT_MOST: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Seen {
    first: u64,
    last: u64,
    /// When the hour last started: its first sight, or the last round the signed log was still arriving.
    armed: u64,
}

/// When this machine first and last saw each document's body with no history answering for it.
#[derive(Debug, Default, Clone)]
pub(crate) struct Awaited {
    since: BTreeMap<String, Seen>,
    read: BTreeMap<String, Seen>,
    checked: BTreeSet<String>,
    unread: bool,
}

fn ledger(data: &Path) -> PathBuf {
    data.join("awaited")
}

fn seen(line: &str) -> Option<(String, Seen)> {
    let mut parts = line.split_whitespace();
    let id = parts.next()?.to_string();
    let first: u64 = parts.next()?.parse().ok()?;
    let last = parts.next().and_then(|at| at.parse().ok()).unwrap_or(first);
    let armed: u64 = parts.next().and_then(|at| at.parse().ok()).unwrap_or(first);
    let armed = armed.max(first);
    Some((id, Seen { first, last, armed }))
}

impl Awaited {
    pub(crate) fn read(data: &Path) -> Self {
        match std::fs::read_to_string(ledger(data)) {
            Ok(said) => {
                let since: BTreeMap<_, _> = said.lines().filter_map(seen).collect();
                Self {
                    read: since.clone(),
                    since,
                    ..Self::default()
                }
            }
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(_) => Self {
                unread: true,
                ..Self::default()
            },
        }
    }

    // An unreadable ledger is left as it is, so one bad read never starts every wait over.
    pub(crate) fn save(&self, data: &Path) {
        if self.unread || self.since == self.read {
            return;
        }
        let kept = match self.since.is_empty() {
            true => std::fs::remove_file(ledger(data)),
            false => {
                let said: String = self
                    .since
                    .iter()
                    .map(|(id, at)| format!("{id} {} {} {}\n", at.first, at.last, at.armed))
                    .collect();
                tisty_core::store::write_atomic(&ledger(data), said.as_bytes())
                    .map_err(|e| std::io::Error::other(e.to_string()))
            }
        };
        if let Err(why) = kept {
            witness::warn(
                channel::SYNC,
                "what this machine awaits could not be kept, so a body may wait again from the start",
                &[("why", Fact::Why(why.to_string()))],
            );
        }
    }

    pub(crate) fn knows(&self, id: &str) -> bool {
        self.since.contains_key(id)
    }

    // Counted from this machine's first sight, so whoever writes the folder cannot wind it back.
    pub(crate) fn still_landing(&mut self, id: &str, now: u64) -> bool {
        self.checked.insert(id.to_string());
        let at = self.since.entry(id.to_string()).or_insert(Seen {
            first: now,
            last: now,
            armed: now,
        });
        at.first = at.first.min(now);
        at.armed = at.armed.min(now).max(at.first);
        at.last = now;
        now - at.armed < LANDING && now - at.first < AT_MOST
    }

    // Only a round that took in signed history starts the hour again: writing the folder alone never does.
    pub(crate) fn rearm(&mut self, id: &str, now: u64) {
        if let Some(at) = self.since.get_mut(id) {
            at.armed = at.armed.max(now.min(at.first.saturating_add(AT_MOST)));
        }
    }

    pub(crate) fn arrived(&mut self, ids: &[String]) {
        for id in ids {
            self.since.remove(id);
        }
    }

    // A day keeps a body planted again and again from earning a fresh hour each time.
    pub(crate) fn forget_settled(&mut self, alive: &[String], now: u64) {
        let checked = &self.checked;
        self.since.retain(|id, at| {
            alive.contains(id) && (checked.contains(id) || now.saturating_sub(at.last) < REMEMBERED)
        });
    }
}

#[cfg(test)]
#[path = "awaited_test.rs"]
mod tests;
