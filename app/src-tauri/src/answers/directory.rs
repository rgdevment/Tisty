use std::io::Read;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tisty_core::api::documents::guide_seal::DIRECTORY_URL;
use tisty_plugin::archive::{self, LIMITS};
use tisty_plugin::directory::{
    Directory, Entry, Fault, MOST_BYTES, delivered, read, seal_of, served_from,
};
use tisty_plugin::permission::rule_of;
use tisty_plugin::record::Installed;
use tisty_plugin::trust::SEAL_AT_MOST;

use super::plugins::{Looked, Looking, LookingAt, judged_from};
use crate::plugin_bridge::Approved;
use crate::plugin_frame::Live;
use crate::plugin_keys::Keyring;
use crate::viewing::plugin_setup::{self, Changed};
use crate::{Answer, Refusal, Session, afar, elsewhere, held};

use std::collections::BTreeMap;

const CACHED: &str = "addon-directory.json";
const PATIENCE: Duration = Duration::from_secs(30);
// On a slow line a package at its limit takes minutes: the whole download, body included, gets this long.
const PATIENCE_FOR_A_PACKAGE: Duration = Duration::from_secs(600);

/// The directory last verified, so installing takes an entry the person saw.
#[derive(Default)]
pub struct Browsing(Mutex<Option<Directory>>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    id: String,
    required: bool,
    class: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shelved {
    id: String,
    name: String,
    version: String,
    description: Option<String>,
    tags: Vec<String>,
    permissions: Vec<Shown>,
    installed: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shelf {
    standing: &'static str,
    community: bool,
    issued: Option<u64>,
    entries: Vec<Shelved>,
    paused: Vec<String>,
}

fn class_of(id: &str) -> &'static str {
    match rule_of(id).map(|rule| rule.class) {
        Some(tisty_plugin::permission::Class::Minimal) => "minimal",
        Some(tisty_plugin::permission::Class::Medium) => "medium",
        Some(tisty_plugin::permission::Class::Risky) => "risky",
        Some(tisty_plugin::permission::Class::Critical) | None => "critical",
    }
}

fn shelved(entry: &Entry, installed: &BTreeMap<String, String>) -> Shelved {
    Shelved {
        id: entry.id.clone(),
        name: entry.name.clone(),
        version: entry.version.clone(),
        description: entry.description.clone(),
        tags: entry.tags.clone(),
        permissions: entry
            .permissions
            .iter()
            .map(|one| Shown {
                id: one.id.clone(),
                required: one.required,
                class: class_of(&one.id),
            })
            .collect(),
        installed: installed.get(&entry.id).cloned(),
    }
}

pub fn shelf(
    standing: &'static str,
    directory: Option<&Directory>,
    community: bool,
    cache: &Path,
) -> Shelf {
    let installed = super::plugins::installed_versions(cache);
    Shelf {
        standing,
        community,
        issued: directory.map(|one| one.issued),
        entries: directory
            .filter(|_| community)
            .map(|one| {
                one.entries
                    .iter()
                    .map(|entry| shelved(entry, &installed))
                    .collect()
            })
            .unwrap_or_default(),
        paused: Vec::new(),
    }
}

// What was kept is checked again on every read, against the issue last seen: it is a file anyone on this computer can change.
pub fn cached(cache: &Path) -> Option<Directory> {
    cached_by(cache, &Keyring::at(cache))
}

fn cached_by(cache: &Path, keyring: &Keyring) -> Option<Directory> {
    let bytes = std::fs::read(cache.join(CACHED)).ok()?;
    let (directory, _) = read(&bytes, &keyring.held()).directory.ok()?;
    Some(directory)
}

const fn fault_code(fault: &Fault) -> &'static str {
    match fault {
        Fault::Unreadable | Fault::BadEntry(_) => "directoryUnreadable",
        Fault::Broken | Fault::NoKey => "directorySeal",
        Fault::Older { .. } => "directoryOlder",
        Fault::Expired => "directoryExpired",
        Fault::Ahead => "directoryAhead",
    }
}

fn kept(browsing: &Browsing, directory: Option<Directory>) {
    *browsing
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = directory;
}

#[tauri::command]
pub async fn directory_open(
    session: tauri::State<'_, Mutex<Session>>,
    browsing: tauri::State<'_, Browsing>,
) -> Answer<Shelf> {
    let (community, cache) = {
        let now = held(&session);
        (
            now.config.plugins_community.unwrap_or(false),
            now.paths.plugins(),
        )
    };
    if !Keyring::at(&cache).has_roots() {
        return Ok(shelf("noDirectory", None, community, &cache));
    }
    let (directory, cache) = elsewhere(move || (cached(&cache), cache)).await?;
    let standing = if directory.is_some() {
        "ready"
    } else {
        "empty"
    };
    let shown = shelf(standing, directory.as_ref(), community, &cache);
    kept(&browsing, directory);
    Ok(shown)
}

fn fetched(url: &str, most: u64, patience: Duration) -> Result<Vec<u8>, &'static str> {
    if !served_from(url) {
        return Err("directoryUrl");
    }
    let client = afar::client_over_https(patience).map_err(|_| "offline")?;
    let answer = client
        .get(url)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|_| "offline")?;
    let mut bytes = Vec::new();
    answer
        .take(most + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "offline")?;
    if bytes.len() as u64 > most {
        return Err("tooMuch");
    }
    Ok(bytes)
}

fn refreshed(url: &str, cache: &Path) -> Result<Directory, &'static str> {
    let bytes = fetched(url, MOST_BYTES as u64, PATIENCE)?;
    taken(&bytes, cache, &mut Keyring::at(cache))
}

fn taken(bytes: &[u8], cache: &Path, keyring: &mut Keyring) -> Result<Directory, &'static str> {
    let read = read(bytes, &keyring.held());
    if let Some((keys, list)) = read.keys {
        keyring.take(cache, keys, &list).map_err(|_| "unwritable")?;
    }
    let (directory, floor) = read.directory.map_err(|fault| fault_code(&fault))?;
    std::fs::create_dir_all(cache).map_err(|_| "unwritable")?;
    std::fs::write(cache.join(CACHED), bytes).map_err(|_| "unwritable")?;
    keyring.reach(cache, floor).map_err(|_| "unwritable")?;
    Ok(directory)
}

fn withdrawn(cache: &Path, directory: &Directory) -> Result<Vec<Installed>, &'static str> {
    crate::plugin_health::withdrawn(cache, super::plugins::installed(cache), directory)
        .map_err(|_| "unwritable")
}

#[tauri::command]
pub async fn directory_refresh(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    approved: tauri::State<'_, Approved>,
    session: tauri::State<'_, Mutex<Session>>,
    browsing: tauri::State<'_, Browsing>,
) -> Answer<Shelf> {
    use tauri::Manager;
    let (community, url, cache) = {
        let now = held(&session);
        (
            now.config.plugins_community.unwrap_or(false),
            now.config.plugins_directory.clone(),
            now.paths.plugins(),
        )
    };
    if !Keyring::at(&cache).has_roots() {
        return Ok(shelf("noDirectory", None, community, &cache));
    }
    let url = url.unwrap_or_else(|| DIRECTORY_URL.to_owned());
    let (taken, cache) = elsewhere(move || {
        let taken = refreshed(&url, &cache)
            .and_then(|directory| withdrawn(&cache, &directory).map(|paused| (directory, paused)));
        (taken, cache)
    })
    .await?;
    let (directory, paused) = taken.map_err(Refusal::of)?;
    for record in &paused {
        approved.close(&record.id);
        if let Some(live) = app.try_state::<Live>() {
            live.close(&record.id);
        }
        plugin_setup::tell(&app, window.label(), Changed::of(&record.id));
    }
    let shown = Shelf {
        paused: paused
            .iter()
            .map(|record| super::plugins::name_of(&app, &session, record))
            .collect(),
        ..shelf("ready", Some(&directory), community, &cache)
    };
    kept(&browsing, Some(directory));
    Ok(shown)
}

fn spoken(code: &'static str) -> Looked {
    Looked::Refused { code, about: None }
}

fn installing(
    entry: &Entry,
    bytes: &[u8],
    seal: &[u8],
    keyring: &Keyring,
    community: bool,
    cache: &Path,
) -> (Looked, Option<super::plugins::Judged>) {
    if !delivered(entry, bytes) {
        return (spoken("notDelivered"), None);
    }
    let contents = match archive::contents(bytes, LIMITS) {
        Ok(contents) => contents,
        Err(why) => {
            let (code, about) = super::plugins::code(&why);
            return (Looked::Refused { code, about }, None);
        }
    };
    let at = LookingAt {
        seal: Some(seal),
        list: keyring.list(),
        trust: keyring.trust(),
        expected: Some((&entry.id, &entry.version)),
        community,
        cache,
    };
    let mut judged = None;
    let looked = judged_from(contents, None, &at, &mut judged);
    (looked, judged)
}

#[tauri::command]
pub async fn directory_install(
    id: String,
    session: tauri::State<'_, Mutex<Session>>,
    browsing: tauri::State<'_, Browsing>,
    looking: tauri::State<'_, Looking>,
) -> Answer<Looked> {
    let (community, cache) = {
        let now = held(&session);
        (
            now.config.plugins_community.unwrap_or(false),
            now.paths.plugins(),
        )
    };
    if !community {
        return Ok(spoken("communityOff"));
    }
    let entry = browsing
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_ref()
        .and_then(|directory| directory.entries.iter().find(|one| one.id == id).cloned())
        .ok_or_else(|| Refusal::of("lookAgain"))?;
    let (looked, judged) = elsewhere(move || {
        let both = fetched(&entry.zip, entry.size, PATIENCE_FOR_A_PACKAGE).and_then(|bytes| {
            fetched(&seal_of(&entry.zip), SEAL_AT_MOST as u64, PATIENCE).map(|seal| (bytes, seal))
        });
        match both {
            Ok((bytes, seal)) => {
                let keyring = Keyring::at(&cache);
                installing(&entry, &bytes, &seal, &keyring, community, &cache)
            }
            Err("offline") => (spoken("notDownloaded"), None),
            Err(code) => (spoken(code), None),
        }
    })
    .await?;
    looking.hold(judged);
    Ok(looked)
}

#[cfg(test)]
#[path = "directory_test.rs"]
pub(crate) mod tests;
