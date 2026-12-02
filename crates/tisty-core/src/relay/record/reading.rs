use std::path::PathBuf;
use std::time::SystemTime;

use jiff::Timestamp;
use serde::Serialize;

use super::format::{Row, Upstream};
use super::{Consent, Seated, local, repo, travel};
use crate::relay::Computer;
use crate::{DeviceId, Paths, State, TaskId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recent {
    #[serde(serialize_with = "computer_said")]
    pub computer: Computer,
    pub repo: Option<String>,
    pub client: Option<String>,
    pub task: Option<TaskId>,
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub uncommitted: u32,
    pub ahead: u32,
    pub behind: u32,
    pub upstream: Upstream,
    pub checked: Timestamp,
    pub last: Timestamp,
    pub open_turn: bool,
    pub folder: Option<PathBuf>,
    pub repo_name: Option<String>,
    pub travels: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    pub on: bool,
    pub since: Option<Timestamp>,
    pub here: Vec<Recent>,
    pub elsewhere: Vec<Recent>,
    pub pending: Vec<String>,
    pub sends: Vec<String>,
    pub left_out: Vec<String>,
}

pub fn recent(paths: &Paths, state: &State) -> Vec<Recent> {
    let kept = kept(paths, state);
    let mut all = [kept.here, kept.elsewhere].concat();
    all.sort_by_key(|one| std::cmp::Reverse(one.last));
    all
}

pub fn kept(paths: &Paths, state: &State) -> Kept {
    let seated = Seated::of(paths);
    let (Some(consent), Some(device)) = (seated.relay, seated.device_id) else {
        return Kept::default();
    };
    let now = Timestamp::now();
    if travel::wiped_elsewhere(paths, &device, consent.since, now).is_some() {
        return Kept::default();
    }
    let store = crate::store::peek_identity(paths.store());
    let locals = local::all(paths.cache(), now);
    let here = here(&locals, store.as_deref(), &consent, state);
    let named = |key: &str| {
        here.iter()
            .find(|one| one.repo.as_deref() == Some(key))
            .and_then(|one| one.repo_name.clone())
    };
    let mut elsewhere = Vec::new();
    let others = travel::others(paths, &device, now);
    let wiped = others
        .iter()
        .filter_map(|(_, record)| record.wiped_all)
        .max();
    for (by, record) in &others {
        if record.is_tombstone() || wiped.is_some_and(|at| record.written <= at) {
            continue;
        }
        for row in &record.rows {
            elsewhere.push(from_row(row, computer(state, by), named(&row.repo), state));
        }
    }
    elsewhere.sort_by_key(|one| std::cmp::Reverse(one.last));
    let mut pending: Vec<String> = locals
        .iter()
        .filter_map(|one| one.origin.clone())
        .filter(|origin| consent.pending(origin))
        .collect();
    pending.sort();
    pending.dedup();
    Kept {
        on: true,
        since: Some(consent.since),
        here,
        elsewhere,
        pending,
        sends: consent.sends.iter().cloned().collect(),
        left_out: consent.left_out.iter().cloned().collect(),
    }
}

pub fn stirred(paths: &Paths) -> Option<SystemTime> {
    let device = Seated::of(paths).device_id?;
    std::fs::metadata(travel::own_file(paths, &device)?)
        .and_then(|meta| meta.modified())
        .ok()
}

pub fn heard_far(paths: &Paths) -> u64 {
    let Some(device) = Seated::of(paths).device_id else {
        return 0;
    };
    let Ok(entries) = std::fs::read_dir(paths.store()) else {
        return 0;
    };
    let mut seen: Vec<(String, u64, u128)> = entries
        .flatten()
        .filter_map(|entry| {
            let named = entry.file_name().to_str()?.to_string();
            if named.eq_ignore_ascii_case(&device) {
                return None;
            }
            let meta = std::fs::metadata(entry.path().join(travel::FILE)).ok()?;
            let at = meta
                .modified()
                .ok()?
                .duration_since(SystemTime::UNIX_EPOCH)
                .ok()?
                .as_nanos();
            Some((named, meta.len(), at))
        })
        .collect();
    seen.sort();
    seen.iter()
        .flat_map(|(named, len, at)| {
            named
                .bytes()
                .chain(len.to_le_bytes())
                .chain(at.to_le_bytes())
                .collect::<Vec<u8>>()
        })
        .fold(0xcbf2_9ce4_8422_2325, |print, byte| {
            (print ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

fn here(
    locals: &[local::Local],
    store: Option<&str>,
    consent: &Consent,
    state: &State,
) -> Vec<Recent> {
    let mut found: Vec<Recent> = Vec::new();
    for one in locals {
        let Some(git) = &one.git else {
            continue;
        };
        let taken = found.iter().any(|kept| {
            kept.folder.as_deref() == Some(std::path::Path::new(&one.folder))
                && kept.branch == git.branch
        });
        if taken {
            continue;
        }
        found.push(Recent {
            computer: Computer::Here,
            repo: store.and_then(|store| repo::key(store, one.origin.as_deref()?)),
            client: one.client.clone(),
            task: known_task(one.task.as_deref(), state),
            branch: git.branch.clone(),
            commit: git.commit.clone(),
            uncommitted: git.uncommitted,
            ahead: git.ahead,
            behind: git.behind,
            upstream: git.upstream,
            checked: one.checked.unwrap_or(one.last),
            last: one.last,
            open_turn: one.open_turn(),
            folder: Some(PathBuf::from(&one.folder)),
            repo_name: one.origin.clone(),
            travels: one
                .origin
                .as_deref()
                .is_some_and(|origin| consent.travels(origin)),
        });
    }
    found
}

fn from_row(row: &Row, computer: Computer, repo_name: Option<String>, state: &State) -> Recent {
    Recent {
        computer,
        repo: Some(row.repo.clone()),
        client: row.client.clone(),
        task: known_task(row.task.as_deref(), state),
        branch: row.branch.clone(),
        commit: row.commit.clone(),
        uncommitted: row.uncommitted,
        ahead: row.ahead,
        behind: row.behind,
        upstream: row.upstream,
        checked: row.checked,
        last: row.last,
        open_turn: row.open_turn(),
        folder: None,
        repo_name,
        travels: true,
    }
}

fn computer_said<S: serde::Serializer>(computer: &Computer, to: S) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut said = to.serialize_map(None)?;
    match computer {
        Computer::Here => said.serialize_entry("kind", "here")?,
        Computer::Named(name) => {
            said.serialize_entry("kind", "named")?;
            said.serialize_entry("name", name)?;
        }
        Computer::Unknown => said.serialize_entry("kind", "unknown")?,
    }
    said.end()
}

fn known_task(said: Option<&str>, state: &State) -> Option<TaskId> {
    said?
        .parse::<TaskId>()
        .ok()
        .filter(|id| state.tasks.contains_key(id))
}

fn computer(state: &State, by: &str) -> Computer {
    state
        .named
        .get(&DeviceId(by.to_string()))
        .map_or(Computer::Unknown, |named| {
            Computer::Named(named.name.clone())
        })
}

#[cfg(test)]
#[path = "reading_test.rs"]
mod tests;
