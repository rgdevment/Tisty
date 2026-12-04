use std::path::PathBuf;

#[cfg(tisty_flag = "relay")]
use jiff::SignedDuration;
use jiff::Timestamp;

use super::format::Record;
#[cfg(tisty_flag = "relay")]
use super::format::{ROWS_AT_MOST, Row};
#[cfg(tisty_flag = "relay")]
use super::{Consent, local};
use super::{device_folder, written};
use crate::Paths;

pub const FILE: &str = "active.relay";
#[cfg(tisty_flag = "relay")]
const REFRESHED_AFTER_MINUTES: i64 = 15;
#[cfg(tisty_flag = "relay")]
const CLOCKS_APART_MINUTES: i64 = 5;

#[cfg(tisty_flag = "relay")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    Hooks,
    Person,
}

#[cfg(tisty_flag = "relay")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Upkept {
    Off,
    On,
    WipedBy(String),
}

pub fn own_file(paths: &Paths, device: &str) -> Option<PathBuf> {
    device_folder(device).then(|| paths.store().join(device).join(FILE))
}

fn carried_from(paths: &Paths, device: &str) -> bool {
    crate::store::segments_in(&paths.store().join(device)).is_ok_and(|found| !found.is_empty())
}

pub fn own(paths: &Paths, device: &str, now: Timestamp) -> Option<Record> {
    let bytes = std::fs::read(own_file(paths, device)?).ok()?;
    Record::read(&bytes, now)
}

#[cfg(tisty_flag = "relay")]
pub fn others(paths: &Paths, device: &str, now: Timestamp) -> Vec<(String, Record)> {
    let Ok(entries) = std::fs::read_dir(paths.store()) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let Some(named) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if named.eq_ignore_ascii_case(device) || !device_folder(&named) {
            continue;
        }
        let read = std::fs::read(entry.path().join(FILE))
            .ok()
            .and_then(|bytes| Record::read(&bytes, now));
        if let Some(record) = read {
            found.push((named, record));
        }
    }
    found
}

#[cfg(tisty_flag = "relay")]
pub fn wiped_elsewhere(
    paths: &Paths,
    device: &str,
    since: Timestamp,
    now: Timestamp,
) -> Option<(String, Timestamp)> {
    others(paths, device, now)
        .into_iter()
        .filter_map(|(by, record)| record.wiped_all.map(|at| (by, at)))
        .filter(|(_, at)| *at + SignedDuration::from_mins(CLOCKS_APART_MINUTES) > since)
        .max_by_key(|(_, at)| *at)
}

pub fn lay_down(paths: &Paths, device: &str, wiped_all: Option<Timestamp>, now: Timestamp) -> bool {
    let Some(at) = own_file(paths, device) else {
        return false;
    };
    if wiped_all.is_none() && !at.exists() {
        return true;
    }
    if wiped_all.is_none() && own(paths, device, now).is_some_and(|one| one.is_tombstone()) {
        return true;
    }
    if !carried_from(paths, device) {
        return false;
    }
    written(&at, &Record::tombstone(now, wiped_all).bytes())
}

#[cfg(tisty_flag = "relay")]
pub fn rebuild(paths: &Paths, device: &str, consent: &Consent, now: Timestamp, pace: Pace) -> bool {
    let Some(at) = own_file(paths, device) else {
        return false;
    };
    let Some(store) = crate::store::peek_identity(paths.store()) else {
        return false;
    };
    if !carried_from(paths, device) {
        return false;
    }
    let rows = travelling(paths, &store, consent, now);
    let current = own(paths, device, now);
    let due = match (&current, pace) {
        (None, _) => !rows.is_empty(),
        (Some(record), _) if record.is_tombstone() => !rows.is_empty(),
        (Some(record), Pace::Person) => record.rows != rows,
        (Some(record), Pace::Hooks) => {
            !alike(&record.rows, &rows) || refresh_due(record, &rows, now)
        }
    };
    if !due {
        return true;
    }
    let wiped_all = current
        .as_ref()
        .and_then(|one| one.wiped_all)
        .filter(|at| super::format::fresh(*at, now));
    let record = Record {
        relay: super::VERSION,
        written: now,
        rows,
        off: false,
        wiped_all,
    };
    written(&at, &record.bytes())
}

#[cfg(tisty_flag = "relay")]
fn travelling(paths: &Paths, store: &str, consent: &Consent, now: Timestamp) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for one in local::all(paths.cache(), now) {
        let Some(origin) = one.origin.as_deref() else {
            continue;
        };
        if !consent.travels(origin) {
            continue;
        }
        let Some(row) = one.row(store).filter(|row| row.sound(now)) else {
            continue;
        };
        let taken = rows
            .iter()
            .any(|kept| kept.repo == row.repo && kept.branch == row.branch);
        if !taken {
            rows.push(row);
        }
    }
    rows.sort_by_key(|one| std::cmp::Reverse(one.last));
    rows.truncate(ROWS_AT_MOST);
    rows
}

#[cfg(tisty_flag = "relay")]
fn alike(was: &[Row], now: &[Row]) -> bool {
    was.len() == now.len()
        && now
            .iter()
            .all(|row| was.iter().any(|one| one.same_facts(row)))
}

#[cfg(tisty_flag = "relay")]
fn refresh_due(record: &Record, rows: &[Row], now: Timestamp) -> bool {
    let newer = rows.iter().any(|row| {
        record
            .rows
            .iter()
            .find(|one| one.repo == row.repo && one.branch == row.branch)
            .is_some_and(|one| one.last < row.last)
    });
    newer
        && now.duration_since(record.written) >= SignedDuration::from_mins(REFRESHED_AFTER_MINUTES)
}

#[cfg(tisty_flag = "relay")]
pub fn upkeep(
    paths: &Paths,
    consent: Option<&Consent>,
    device: &str,
    now: Timestamp,
    pace: Pace,
) -> Upkept {
    let Some(consent) = consent else {
        local::forget(paths.cache());
        lay_down(paths, device, None, now);
        return Upkept::Off;
    };
    if let Some((by, _)) = wiped_elsewhere(paths, device, consent.since, now) {
        local::forget(paths.cache());
        lay_down(paths, device, None, now);
        return Upkept::WipedBy(by);
    }
    rebuild(paths, device, consent, now, pace);
    Upkept::On
}

#[cfg(all(test, tisty_flag = "relay"))]
#[path = "travel_test.rs"]
mod tests;
