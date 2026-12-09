use std::fs::OpenOptions;
use std::path::{Path, PathBuf};

use crate::{
    Error, Result,
    event::{LAYERED_FROM, SCHEMA_VERSION},
    store,
    witness::{self, Fact, channel},
};

pub const KEPT_IN: &str = "before-schema-20";
const _: () = assert!(LAYERED_FROM == 20);

const NEWER: &str = "newer-schema.json";
const STORE: &str = "store";
const DOCS: &str = "docs";
const LOCK: &str = ".lock";
const LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(2);
const LOCK_POLL: std::time::Duration = std::time::Duration::from_millis(20);

pub fn kept(data: &Path) -> Option<PathBuf> {
    copies_in(&data.join(KEPT_IN)).into_iter().next()
}

fn copies_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .filter_map(|one| one.ok().map(|one| one.path()))
        .filter(|one| one.extension().is_some_and(|ext| ext == "zip"))
        .filter(|one| std::fs::metadata(one).is_ok_and(|made| made.is_file() && made.len() > 0))
        .collect();
    found.sort();
    found
}

fn data_of(store_root: &Path) -> Option<&Path> {
    (store_root.file_name()? == STORE)
        .then(|| store_root.parent())
        .flatten()
}

pub(crate) fn before_writing(
    store_root: &Path,
    newest_here: u32,
    crossed: &mut bool,
    events: &[crate::event::Event],
) -> Result<()> {
    if let Some(data) = data_of(store_root) {
        may_write(data)?;
    }
    if *crossed
        || !events
            .iter()
            .any(|one| crate::event::layered_at(one.version))
    {
        return Ok(());
    }
    if !crate::event::layered_at(newest_here) {
        before_crossing(store_root)?;
    }
    *crossed = true;
    Ok(())
}

pub(crate) fn before_crossing(store_root: &Path) -> Result<()> {
    let data = data_of(store_root);
    if data.is_some_and(|data| kept(data).is_some()) {
        return Ok(());
    }
    if !worth_keeping(store_root) {
        return Ok(());
    }
    let Some(data) = data else {
        return Err(refused(
            store_root,
            "the store is not inside a data folder, so there is nowhere to keep it".into(),
        ));
    };
    match keep(data) {
        Ok(_) => Ok(()),
        Err(Error::AlreadyRunning) => Err(Error::AlreadyRunning),
        Err(e) => Err(refused(store_root, e.to_string())),
    }
}

pub fn before_arriving(store_root: &Path) -> Result<()> {
    before_crossing(store_root)
}

fn refused(store_root: &Path, why: String) -> Error {
    witness::error(
        channel::BACKUP,
        "the log could not be kept before its first event in the layered schema, so nothing was written",
        &[
            ("at", Fact::Path(store_root.to_path_buf())),
            ("why", Fact::Why(why.clone())),
        ],
    );
    Error::NotKeptBefore { why }
}

fn worth_keeping(store_root: &Path) -> bool {
    let devices = devices_in(store_root);
    if devices
        .iter()
        .any(|device| store::newest_schema(device).is_ok_and(crossed_at))
    {
        return false;
    }
    let mut held = false;
    for device in devices {
        match store::segments_in(&device) {
            Ok(found) if found.is_empty() => continue,
            Ok(_) => held = true,
            Err(_) => {
                held = true;
                continue;
            }
        }
        if store::written_since(&device, LAYERED_FROM).unwrap_or(false) {
            return false;
        }
    }
    held
}

// A store being moved fences each log with a line no build reads, which is not the new schema.
pub fn crossed_at(version: u32) -> bool {
    version >= LAYERED_FROM && version != crate::moving::FENCE_VERSION
}

fn devices_in(store_root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(store_root) else {
        return Vec::new();
    };
    entries
        .filter_map(|one| one.ok())
        .filter(|one| one.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|one| store::is_device_name(&one.file_name().to_string_lossy()))
        .map(|one| one.path())
        .collect()
}

// The window and an assistant write through different folders, so whoever comes second finds the copy made.
fn keep(data: &Path) -> Result<PathBuf> {
    let dir = data.join(KEPT_IN);
    std::fs::create_dir_all(&dir)?;
    let _ = crate::paths::ours_alone(&dir);
    let lock = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(LOCK))?;
    held_within(&lock, LOCK_WAIT)?;
    if let Some(made) = copies_in(&dir).into_iter().next() {
        return Ok(made);
    }
    let at = jiff::Timestamp::now();
    let into = dir.join(format!(
        "{}-{:03}.zip",
        at.strftime("%Y%m%d-%H%M%S"),
        at.subsec_millisecond()
    ));
    // Placing can leave half a file behind, which the next write would take for the copy.
    let made = crate::backup::tasks_and_docs(data, &into, &dir).inspect_err(|_| {
        let _ = std::fs::remove_file(&into);
    })?;
    witness::note(
        channel::BACKUP,
        "the tasks and documents were kept whole before the first event in the layered schema",
        &[
            ("at", Fact::Path(into.clone())),
            ("files", Fact::Count(made.files)),
            ("bytes", Fact::Bytes(made.bytes)),
        ],
    );
    Ok(into)
}

// A window waiting on another process's copy would hang; it is told to try again instead.
fn held_within(lock: &std::fs::File, wait: std::time::Duration) -> Result<()> {
    let since = std::time::Instant::now();
    loop {
        match lock.try_lock() {
            Ok(()) => return Ok(()),
            Err(std::fs::TryLockError::Error(why)) => return Err(why.into()),
            Err(std::fs::TryLockError::WouldBlock) if since.elapsed() >= wait => {
                return Err(Error::AlreadyRunning);
            }
            Err(std::fs::TryLockError::WouldBlock) => std::thread::sleep(LOCK_POLL),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Newer {
    v: u32,
    by: String,
}

pub fn saw_newer(data: &Path, version: u32, by: &str) {
    if version <= SCHEMA_VERSION || version == crate::moving::FENCE_VERSION {
        return;
    }
    let said = Newer {
        v: version,
        by: by.to_string(),
    };
    let written = serde_json::to_vec(&said)
        .map_err(Error::from)
        .and_then(|body| store::write_atomic(&data.join(NEWER), &body));
    if let Err(e) = written {
        witness::warn(
            channel::SYNC,
            "that another machine writes a newer schema could not be noted, so only the sync stops",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
}

pub fn none_newer(data: &Path) {
    let _ = std::fs::remove_file(data.join(NEWER));
}

/// Asked by every writer of the person's things: behind a newer machine, none of them writes.
pub fn may_write(data: &Path) -> Result<()> {
    match behind(data) {
        Some((version, device)) => Err(Error::BehindAPeer { version, device }),
        None => Ok(()),
    }
}

// Only the documents of a data folder are held: a parcel being unpacked has its own `docs`.
pub(crate) fn may_write_documents(root: &Path) -> Result<()> {
    match root.parent() {
        Some(data) if root.file_name().is_some_and(|name| name == DOCS) => may_write(data),
        _ => Ok(()),
    }
}

fn behind(data: &Path) -> Option<(u32, String)> {
    let at = data.join(NEWER);
    let body = std::fs::read(&at).ok()?;
    match serde_json::from_slice::<Newer>(&body) {
        Ok(said) if said.v > SCHEMA_VERSION => Some((said.v, said.by)),
        _ => {
            let _ = std::fs::remove_file(&at);
            None
        }
    }
}

#[cfg(test)]
#[path = "crossing_test.rs"]
mod tests;
