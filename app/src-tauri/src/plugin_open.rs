use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use tisty_plugin::api::SERVED;
use tisty_plugin::archive::LIMITS;
use tisty_plugin::contributes::Contributes;
use tisty_plugin::locale::{self, Locales};
use tisty_plugin::manifest::{self, Manifest, Reach, id_well_formed};
use tisty_plugin::package::Package;
use tisty_plugin::permission::EVENTS;
use tisty_plugin::record::{Installed, PACKAGES, RECORDS, Standing};
use tisty_plugin::theme::{Mode, Theme};

use crate::plugin_bridge::Approved;
use crate::plugin_frame::Live;
use crate::{Session, held};

const HEAR: &str = "events.hear";

#[derive(Debug, Serialize, PartialEq)]
pub struct Opened {
    pub id: String,
    pub name: String,
    pub contributes: Contributes,
    pub granted: Vec<String>,
    // What the window shows of the plugin, by language; it falls back to `en`, then to `name` and the titles.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub locales: Locales,
    // The kinds of event the person let it hear: what each events.hear grant names, never what its manifest asks.
    pub hears: Vec<String>,
    // Its colours, already checked: by mode, each token to its #hex. The window applies one plugin's at most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<Painted>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Painted {
    pub light: BTreeMap<&'static str, String>,
    pub dark: BTreeMap<&'static str, String>,
}

fn painted(theme: &Theme) -> Painted {
    let colours = |mode| {
        theme
            .tokens(mode)
            .iter()
            .map(|(token, colour)| (token.name(), colour.css()))
            .collect()
    };
    Painted {
        light: colours(Mode::Light),
        dark: colours(Mode::Dark),
    }
}

fn record(cache: &Path, id: &str) -> Option<Installed> {
    if !id_well_formed(id) {
        return None;
    }
    let at = cache.join(RECORDS).join(format!("{id}.json"));
    let record: Installed = serde_json::from_slice(&std::fs::read(at).ok()?).ok()?;
    (record.id == id && record.standing(SERVED) == Standing::Ready).then_some(record)
}

// What the person approves at this moment, for a plugin still on and not stopped for failing.
pub fn record_now(cache: &Path, id: &str) -> Option<Installed> {
    let stopped = crate::plugin_health::marks(cache).stopped(id).is_some();
    record(cache, id).filter(|_| !stopped)
}

fn records(cache: &Path) -> Vec<Installed> {
    let Ok(entries) = std::fs::read_dir(cache.join(RECORDS)) else {
        return Vec::new();
    };
    let mut all: Vec<Installed> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension()? != "json" {
                return None;
            }
            record(cache, path.file_stem()?.to_str()?)
        })
        .collect();
    all.sort_by(|one, other| one.id.cmp(&other.id));
    all
}

struct Gathered {
    contents: BTreeMap<String, Vec<u8>>,
    bytes: u64,
}

const DEEPEST: usize = 32;

fn gather(folder: &Path, under: &str, into: &mut Gathered) -> Option<()> {
    if under.matches('/').count() >= DEEPEST {
        return None;
    }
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
            gather(&entry.path(), &path, into)?;
        } else if kind.is_file() {
            let size = entry.metadata().ok()?.len();
            into.bytes += size;
            let over = into.contents.len() >= LIMITS.files
                || size > LIMITS.file_bytes
                || into.bytes > LIMITS.total_bytes;
            if over {
                return None;
            }
            let bytes = std::fs::read(entry.path()).ok()?;
            if bytes.len() as u64 != size {
                return None;
            }
            into.contents.insert(path, bytes);
        } else {
            return None;
        }
    }
    Some(())
}

// The package on disk must still be the one approved: its print is taken again from every file.
fn approved_package(cache: &Path, record: &Installed) -> Option<(Manifest, Package)> {
    let mut gathered = Gathered {
        contents: BTreeMap::new(),
        bytes: 0,
    };
    gather(&cache.join(PACKAGES).join(&record.id), "", &mut gathered)?;
    let package = Package::from_contents(gathered.contents).ok()?;
    if package.print() != record.print {
        return None;
    }
    let manifest = manifest::read(package.manifest()).ok()?;
    (manifest.id == record.id).then_some((manifest, package))
}

pub fn approved_manifest(cache: &Path, record: &Installed) -> Option<Manifest> {
    approved_package(cache, record).map(|(manifest, _)| manifest)
}

fn opened(cache: &Path, record: &Installed) -> Option<Opened> {
    let (manifest, package) = approved_package(cache, record)?;
    let locales = locale::read(&manifest, &package).ok()?;
    Some(Opened {
        locales,
        id: record.id.clone(),
        name: record.name.clone(),
        contributes: manifest.contributes,
        granted: record
            .granted
            .iter()
            .filter(|grant| record.within_ceiling(grant))
            .map(|grant| grant.id.clone())
            .collect(),
        hears: heard(record),
        theme: manifest.theme.as_ref().map(painted),
    })
}

fn heard(record: &Installed) -> Vec<String> {
    let mut kinds: Vec<String> = record
        .granted
        .iter()
        .filter(|grant| grant.id == HEAR && record.within_ceiling(grant))
        .filter_map(|grant| match &grant.reach {
            Reach::Event(kind) if EVENTS.contains(&kind.as_str()) => Some(kind.clone()),
            _ => None,
        })
        .collect();
    kinds.sort();
    kinds.dedup();
    kinds
}

pub fn listed(cache: &Path) -> Vec<(Installed, Opened)> {
    // One that stopped for failing stays out until the person turns it on again.
    let stopped = crate::plugin_health::marks(cache);
    records(cache)
        .into_iter()
        .filter(|record| stopped.stopped(&record.id).is_none())
        .filter_map(|record| opened(cache, &record).map(|one| (record, one)))
        .collect()
}

// Nothing once its record is gone. One that does not read is being written right now, and whoever writes it renews it.
fn as_written(cache: &Path, kept: &Installed) -> Option<Installed> {
    let said = std::fs::read(cache.join(RECORDS).join(format!("{}.json", kept.id))).ok()?;
    let now = serde_json::from_slice(&said).ok();
    Some(
        now.filter(|now: &Installed| now.id == kept.id)
            .unwrap_or_else(|| kept.clone()),
    )
}

// With community plugins off only Tisty's own open, whatever was installed before.
fn let_open(all: Vec<(Installed, Opened)>, community: bool) -> Vec<(Installed, Opened)> {
    all.into_iter()
        .filter(|(record, _)| community || record.is_official())
        .collect()
}

#[tauri::command(async)]
pub fn plugins_open(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
) -> Vec<Opened> {
    use tauri::Manager;
    // Where no frame is held apart from the window, none is served, so no plugin opens.
    let Some(live) = app.try_state::<Live>() else {
        approved.keep([]);
        return Vec::new();
    };
    let cache = held(&session).paths.cache().to_path_buf();
    // What the person sees of a refused copy is its absence: their own plugins open the same.
    if let Ok(resources) = app.path().resource_dir() {
        let _ = crate::plugin_bundled::settle_officials(&resources, &cache);
    }
    let all = listed(&cache);
    // Read and kept under one hold, so a switch turned off while the packages were read still counts.
    let now = held(&session);
    let all = let_open(all, crate::answers::plugins::community_on(&now));
    approved.keep(all.iter().map(|(record, _)| record.clone()));
    approved.catch_up(|kept| as_written(&cache, kept));
    live.keep(
        all.iter()
            .map(|(record, _)| (record.id.clone(), cache.join(PACKAGES).join(&record.id))),
    );
    all.into_iter().map(|(_, one)| one).collect()
}

#[cfg(test)]
#[path = "plugin_open_test.rs"]
mod tests;
