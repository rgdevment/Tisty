use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use tisty_plugin::approved;
use tisty_plugin::backing::{self, BACKINGS, Backing};
use tisty_plugin::record::{Installed, PACKAGES, RECORDS};

const OUTGOING: &str = ".outgoing";
const INCOMING: &str = ".incoming";

fn beside(cache: &Path, id: &str, how: &str) -> PathBuf {
    cache.join(PACKAGES).join(format!(".{id}{how}"))
}

fn seal(cache: &Path, id: &str) -> PathBuf {
    cache.join(BACKINGS).join(format!("{id}.json"))
}

fn seal_aside(cache: &Path, id: &str) -> PathBuf {
    cache.join(BACKINGS).join(format!(".{id}.json{OUTGOING}"))
}

fn gone(done: io::Result<()>) -> io::Result<()> {
    match done {
        Err(why) if why.kind() != ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

/// An empty folder for the new version, on the same volume as the one it takes the place of.
pub fn part(cache: &Path, id: &str) -> io::Result<PathBuf> {
    let part = beside(cache, id, INCOMING);
    gone(std::fs::remove_dir_all(&part))?;
    std::fs::create_dir_all(&part)?;
    Ok(part)
}

/// The version laid in `part` takes the place of the one installed. The record goes last: until it is written,
/// the version installed is the one before, and any failure brings it back.
pub fn swapped(cache: &Path, record: &Installed, backing: Option<&Backing>) -> io::Result<()> {
    let id = record.id.as_str();
    let (live, outgoing) = (cache.join(PACKAGES).join(id), beside(cache, id, OUTGOING));
    gone(std::fs::remove_dir_all(&outgoing))?;
    gone(std::fs::remove_file(seal_aside(cache, id)))?;
    gone(std::fs::copy(seal(cache, id), seal_aside(cache, id)).map(|_| ()))?;
    // One whose folder is gone has nothing to set aside, and the new version is what puts it right.
    gone(std::fs::rename(&live, &outgoing))?;
    let laid = std::fs::rename(beside(cache, id, INCOMING), &live)
        .and_then(|()| backing::keep(cache, id, backing))
        .and_then(|()| recorded(cache, record));
    match laid {
        Ok(()) => cleared(cache, id),
        Err(_) => brought_back(cache, id)?,
    }
    laid
}

fn recorded(cache: &Path, record: &Installed) -> io::Result<()> {
    let records = cache.join(RECORDS);
    let written = records.join(format!(".{}.json{INCOMING}", record.id));
    std::fs::write(&written, serde_json::to_vec_pretty(record)?)?;
    std::fs::rename(written, records.join(format!("{}.json", record.id)))
}

fn brought_back(cache: &Path, id: &str) -> io::Result<()> {
    // The seal is copied and the package goes last, so one cut short here is taken up again whole.
    let aside = seal_aside(cache, id);
    match aside.exists() {
        true => std::fs::copy(&aside, seal(cache, id)).map(|_| ())?,
        false => gone(std::fs::remove_file(seal(cache, id)))?,
    }
    let live = cache.join(PACKAGES).join(id);
    gone(std::fs::remove_dir_all(&live))?;
    std::fs::rename(beside(cache, id, OUTGOING), live)?;
    gone(std::fs::remove_file(aside))
}

fn cleared(cache: &Path, id: &str) {
    let _ = std::fs::remove_dir_all(beside(cache, id, OUTGOING));
    let _ = std::fs::remove_file(seal_aside(cache, id));
}

/// A swap cut short, by a power cut or a closed Tisty, is settled at the next start, before the officials are laid down:
/// whichever version the record names stays.
pub fn mended(cache: &Path) {
    let Ok(entries) = std::fs::read_dir(cache.join(PACKAGES)) else {
        return;
    };
    let named = |entry: std::fs::DirEntry| {
        let name = entry.file_name().into_string().ok()?;
        let name = name.strip_prefix('.')?;
        name.strip_suffix(OUTGOING)
            .or_else(|| name.strip_suffix(INCOMING))
            .map(str::to_owned)
    };
    let ids: std::collections::BTreeSet<String> = entries.flatten().filter_map(named).collect();
    for id in ids {
        mended_one(cache, &id);
    }
}

fn mended_one(cache: &Path, id: &str) {
    let _ = std::fs::remove_dir_all(beside(cache, id, INCOMING));
    let outgoing = beside(cache, id, OUTGOING);
    if !outgoing.exists() {
        return;
    }
    let is = |folder: &Path, record: &Installed| {
        approved::laid(folder).is_some_and(|one| one.print() == record.print)
    };
    match approved::record(cache, id) {
        Some(record) if is(&cache.join(PACKAGES).join(id), &record) => cleared(cache, id),
        Some(record) if is(&outgoing, &record) => {
            let _ = brought_back(cache, id);
        }
        Some(_) => {}
        None => cleared(cache, id),
    }
}

#[cfg(test)]
#[path = "plugin_swap_test.rs"]
mod tests;
