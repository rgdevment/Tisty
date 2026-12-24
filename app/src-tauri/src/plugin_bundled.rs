use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use tisty_plugin::approved::is_removed;
use tisty_plugin::archive::LIMITS;
use tisty_plugin::backing;
use tisty_plugin::bundled::{self, Before, Prints, Settled};
use tisty_plugin::health::HEALTH;
use tisty_plugin::locale::{self, Locales};
use tisty_plugin::manifest::Manifest;
use tisty_plugin::package::Package;
use tisty_plugin::record::{Installed, PACKAGES, RECORDS, REMOVED};
use tisty_plugin::safe::LAUNCHES;
use tisty_plugin::update::Paused;

use crate::{Answer, Refusal};

// The officials the installer carries, each under `plugins/<id>/` among its resources.
pub const OFFICIALS: [&str; 5] = ["agents", "brainsty", "diagrams", "diary", "ideas"];
pub const CARRIED: &str = "plugins";

include!(concat!(env!("OUT_DIR"), "/officials.rs"));

pub fn backs_at(home: &Path) -> impl Fn(&Installed, &Package) -> bool + '_ {
    backing::judging(home, PRINTS)
}

// Two windows, or one effect run twice, must not lay the same copy down at once.
static SETTLING: Mutex<()> = Mutex::new(());

pub fn alone() -> std::sync::MutexGuard<'static, ()> {
    SETTLING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn read(folder: &Path, under: &str, into: &mut BTreeMap<String, Vec<u8>>) -> Option<()> {
    for entry in std::fs::read_dir(folder).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name().into_string().ok()?;
        let path = if under.is_empty() {
            name
        } else {
            format!("{under}/{name}")
        };
        let kind = entry.file_type().ok()?;
        if kind.is_dir() {
            read(&entry.path(), &path, into)?;
        } else if kind.is_file() {
            into.insert(path, std::fs::read(entry.path()).ok()?);
            if into.len() > LIMITS.files {
                return None;
            }
        }
    }
    Some(())
}

fn record_in(cache: &Path, id: &str) -> Option<Installed> {
    let bytes = std::fs::read(cache.join(RECORDS).join(format!("{id}.json"))).ok()?;
    serde_json::from_slice(&bytes).ok()
}

// The package lands whole beside the old one and takes its name in one rename; the record follows it.
fn place(
    cache: &Path,
    record: &Installed,
    contents: &BTreeMap<String, Vec<u8>>,
) -> std::io::Result<()> {
    let packages = cache.join(PACKAGES);
    let (incoming, outgoing, live) = (
        packages.join(format!(".{}.incoming", record.id)),
        packages.join(format!(".{}.outgoing", record.id)),
        packages.join(&record.id),
    );
    let _ = std::fs::remove_dir_all(&incoming);
    let _ = std::fs::remove_dir_all(&outgoing);
    for (name, bytes) in contents {
        let file = incoming.join(name);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, bytes)?;
    }
    if live.exists() {
        std::fs::rename(&live, &outgoing)?;
    }
    std::fs::rename(&incoming, &live)?;
    let _ = std::fs::remove_dir_all(&outgoing);
    let records = cache.join(RECORDS);
    std::fs::create_dir_all(&records)?;
    let written = records.join(format!(".{}.json.incoming", record.id));
    let said = serde_json::to_vec_pretty(record).map_err(std::io::Error::other)?;
    std::fs::write(&written, said)?;
    std::fs::rename(written, records.join(format!("{}.json", record.id)))
}

fn intact(cache: &Path, id: &str, carried: &BTreeMap<String, Vec<u8>>) -> bool {
    let mut cached = BTreeMap::new();
    read(&cache.join(PACKAGES).join(id), "", &mut cached).is_some() && cached == *carried
}

struct Weighed {
    contents: BTreeMap<String, Vec<u8>>,
    package: Package,
    current: Option<Installed>,
    settled: Settled,
}

// An official once here whose record is gone or unreadable is not new: what the person turned off is not known.
fn before<'a>(cache: &Path, id: &str, current: Option<&'a Installed>, back: bool) -> Before<'a> {
    if !back && is_removed(cache, id) {
        return Before::Removed;
    }
    let left = [
        cache.join(RECORDS).join(format!("{id}.json")),
        cache.join(PACKAGES).join(id),
    ];
    match current {
        Some(was) => Before::Installed(was),
        None if back || left.iter().any(|one| one.exists()) => Before::Lost,
        None => Before::Never,
    }
}

fn weighed(
    carried: &Path,
    cache: &Path,
    id: &str,
    prints: Prints<'_>,
    back: bool,
) -> Result<Weighed, String> {
    let mut contents = BTreeMap::new();
    read(&carried.join(id), "", &mut contents).ok_or("the installer carries no readable copy")?;
    let package = Package::from_contents(contents.clone()).map_err(|why| why.to_string())?;
    let current = record_in(cache, id);
    let settled = bundled::settle(&package, prints, before(cache, id, current.as_ref(), back));
    Ok(Weighed {
        contents,
        package,
        current,
        settled,
    })
}

// An installer copy that did not read tells nothing of the pause, so the mark stays as it was.
fn pause_told(cache: &Path, id: &str, settled: &Settled) {
    let waits = matches!(settled, Settled::Paused(_));
    let _ = crate::plugin_health::paused(cache, id, waits);
}

fn settled_and_told(
    carried: &Path,
    cache: &Path,
    id: &str,
    prints: Prints<'_>,
) -> Result<Settled, String> {
    settle_one(carried, cache, id, prints).inspect(|settled| pause_told(cache, id, settled))
}

// Err when the copy is not there to read or cannot be put in place; the person's own plugins are never touched.
pub fn settle_one(
    carried: &Path,
    cache: &Path,
    id: &str,
    prints: Prints<'_>,
) -> Result<Settled, String> {
    laid_down(carried, cache, id, prints, false)
}

fn laid_down(
    carried: &Path,
    cache: &Path,
    id: &str,
    prints: Prints<'_>,
    back: bool,
) -> Result<Settled, String> {
    let Weighed {
        contents,
        package,
        current,
        settled,
    } = weighed(carried, cache, id, prints, back)?;
    match (&settled, current.as_ref()) {
        (Settled::Installed(record) | Settled::Updated(record), _) => {
            place(cache, record, &contents).map_err(|why| why.to_string())?;
        }
        // The record matches, but the copy in the cache may not: a damaged one is laid down again, grants kept.
        (Settled::Current, Some(record))
            if record.print == package.print() && !intact(cache, id, &contents) =>
        {
            place(cache, record, &contents).map_err(|why| why.to_string())?;
        }
        _ => {}
    }
    Ok(settled)
}

/// The officials kept closed because their new version needs a permission the person never approved.
pub fn paused(resources: &Path, cache: &Path) -> Vec<Paused> {
    let _alone = alone();
    OFFICIALS
        .into_iter()
        .filter_map(|id| paused_one(&resources.join(CARRIED), cache, id, PRINTS))
        .collect()
}

fn paused_one(carried: &Path, cache: &Path, id: &str, prints: Prints<'_>) -> Option<Paused> {
    match weighed(carried, cache, id, prints, false).ok()?.settled {
        Settled::Paused(paused) => Some(paused),
        _ => None,
    }
}

/// The person answered what the new version asks for: it is laid down with what `choose` granted, and only if
/// it is still the version they were shown.
pub fn approved(
    resources: &Path,
    cache: &Path,
    id: &str,
    print: &str,
    choose: impl FnOnce(Paused) -> Answer<Installed>,
) -> Answer<()> {
    let _alone = alone();
    if !OFFICIALS.contains(&id) {
        return Err(Refusal::of("notAnUpdate"));
    }
    approved_one(&resources.join(CARRIED), cache, id, PRINTS, print, choose)
}

fn approved_one(
    carried: &Path,
    cache: &Path,
    id: &str,
    prints: Prints<'_>,
    print: &str,
    choose: impl FnOnce(Paused) -> Answer<Installed>,
) -> Answer<()> {
    let found =
        weighed(carried, cache, id, prints, false).map_err(|_| Refusal::of("unreadable"))?;
    let Settled::Paused(paused) = found.settled else {
        return Err(Refusal::of("notAnUpdate"));
    };
    if paused.record.print != print {
        return Err(Refusal::of("notAnUpdate"));
    }
    let record = choose(paused)?;
    place(cache, &record, &found.contents).map_err(|_| Refusal::of("unwritable"))?;
    let _ = crate::plugin_health::paused(cache, id, false);
    Ok(())
}

// What a Tisty before this one kept of its plugins in the cache, moved in the order a cut leaves whole:
// the packages first, the records that point at them last.
const ONCE_IN_THE_CACHE: [&str; 5] = [PACKAGES, REMOVED, HEALTH, LAUNCHES, RECORDS];

/// Moves the plugins a Tisty before this one kept in the cache into their own place, once per start and
/// before any official is settled; what is already there wins, and a move cut short is taken up again.
pub fn moved_home(cache: &Path, home: &Path) {
    let _alone = alone();
    if ONCE_IN_THE_CACHE
        .iter()
        .all(|one| !cache.join(one).exists())
    {
        return;
    }
    if std::fs::create_dir_all(home).is_err() {
        return;
    }
    for one in ONCE_IN_THE_CACHE {
        let from = cache.join(one);
        if from.is_dir() {
            let _ = std::fs::create_dir_all(home.join(one));
            for entry in std::fs::read_dir(&from).into_iter().flatten().flatten() {
                let _ = carried_over(&entry.path(), &home.join(one).join(entry.file_name()));
            }
            let _ = std::fs::remove_dir(&from);
        } else if from.is_file() {
            let _ = carried_over(&from, &home.join(one));
        }
    }
}

// A rename where both lie on one volume, a copy then a removal where they do not.
fn carried_over(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.exists() {
        return remove_all(from);
    }
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    // Copied beside and named at the end: a copy cut short is never taken for the plugin at the next start.
    let part = to.with_extension("moving");
    let _ = remove_all(&part);
    copied_all(from, &part)?;
    std::fs::rename(&part, to)?;
    remove_all(from)
}

fn copied_all(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copied_all(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(from, to).map(|_| ())
    }
}

fn remove_all(at: &Path) -> std::io::Result<()> {
    if at.is_dir() {
        std::fs::remove_dir_all(at)
    } else {
        std::fs::remove_file(at)
    }
}

fn removed_at(cache: &Path, id: &str) -> std::path::PathBuf {
    cache.join(REMOVED).join(id)
}

// Written before the official is taken away, so a removal cut short never brings it back at the next start.
// A settling under way finishes first: one that read no mark cannot lay the copy down after the removal.
pub fn mark_removed(cache: &Path, id: &str) -> std::io::Result<()> {
    let _alone = alone();
    marked(cache, id)
}

fn marked(cache: &Path, id: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(cache.join(REMOVED))?;
    std::fs::write(removed_at(cache, id), b"")
}

// Installed again by the person, by any road: the installer's copy may keep it up to date once more.
pub fn unmark_removed(cache: &Path, id: &str) -> std::io::Result<()> {
    match std::fs::remove_file(removed_at(cache, id)) {
        Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

/// The officials the person removed that the installer still carries, named in their language as their copy says.
pub fn away(resources: &Path, cache: &Path, tongue: &str) -> Vec<(&'static str, String)> {
    OFFICIALS
        .into_iter()
        .filter(|id| is_removed(cache, id))
        .filter_map(|id| Some((id, carried_name(resources, id, tongue)?)))
        .collect()
}

fn carried(resources: &Path, id: &str) -> Option<(Manifest, Locales)> {
    let mut contents = BTreeMap::new();
    read(&resources.join(CARRIED).join(id), "", &mut contents)?;
    let package = Package::from_contents(contents).ok()?;
    let manifest = tisty_plugin::manifest::read(package.manifest()).ok()?;
    let locales = locale::read(&manifest, &package).unwrap_or_default();
    Some((manifest, locales))
}

/// What the copy the installer carries of an official says in each language.
pub fn carried_locales(resources: &Path, id: &str) -> Locales {
    carried(resources, id)
        .map(|(_, said)| said)
        .unwrap_or_default()
}

fn carried_name(resources: &Path, id: &str, tongue: &str) -> Option<String> {
    let (manifest, locales) = carried(resources, id)?;
    Some(locale::named(&locales, &manifest.name, tongue).to_owned())
}

/// What a plugin is called while its package is closed: one of Tisty's own goes by what the installer's copy says.
pub fn named(resources: &Path, record: &Installed, tongue: &str) -> String {
    OFFICIALS
        .contains(&record.id.as_str())
        .then(|| carried_name(resources, &record.id, tongue))
        .flatten()
        .unwrap_or_else(|| record.name.clone())
}

// The person asked for it back: the mark goes, and the installer's copy is laid down with only what it requires.
// It comes back turned off, and is marked so first: Agents, on for an instant, could write in the files of an agent.
pub fn restored(resources: &Path, cache: &Path, id: &str) -> Result<Settled, String> {
    let _alone = alone();
    if !OFFICIALS.contains(&id) {
        return Err("not an official the installer carries".to_owned());
    }
    if !resources.join(CARRIED).join(id).is_dir() {
        return Err("the installer carries no copy to lay down".to_owned());
    }
    if is_removed(cache, id) {
        crate::plugin_health::marked_off(cache, id).map_err(|why| why.to_string())?;
    }
    unmark_removed(cache, id).map_err(|why| why.to_string())?;
    let settled = laid_down(&resources.join(CARRIED), cache, id, PRINTS, true)
        .inspect(|settled| pause_told(cache, id, settled));
    // A copy that would not lay down leaves it as it was: still away, and offered again.
    if !matches!(
        settled,
        Ok(Settled::Installed(_) | Settled::Updated(_) | Settled::Current)
    ) {
        let _ = marked(cache, id);
    }
    settled
}

// Each official the installer carries: installed once, kept up to date, never back after the person removed it.
pub fn settle_officials(
    resources: &Path,
    cache: &Path,
) -> Vec<(&'static str, Result<Settled, String>)> {
    let _alone = alone();
    OFFICIALS
        .into_iter()
        .map(|id| {
            let settled = settled_and_told(&resources.join(CARRIED), cache, id, PRINTS);
            (id, settled)
        })
        .collect()
}

#[cfg(test)]
#[path = "plugin_bundled_test.rs"]
mod tests;
