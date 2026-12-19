use std::io::Read;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tisty_core::api::documents::guide_seal::{DIRECTORY_ROOT, DIRECTORY_URL, MAKER_ROOT};
use tisty_plugin::RESERVED_IDS;
use tisty_plugin::archive::{self, LIMITS};
use tisty_plugin::directory::{
    Directory, Entry, Fault, MOST_BYTES, delivered, opened, served_from,
};
use tisty_plugin::permission::rule_of;
use tisty_plugin::trust::Roots;

use super::plugins::{Looked, Looking, LookingAt, judged_from};
use crate::{Answer, Refusal, Session, afar, elsewhere, held};

use std::collections::BTreeMap;

const CACHED: &str = "addon-directory.json";
const ROOTS: Roots<'static> = Roots {
    maker: MAKER_ROOT,
    directory: DIRECTORY_ROOT,
};
const SEEN: &str = "addon-directory-issued";
const PATIENCE: Duration = Duration::from_secs(30);
// A package may be tens of megabytes on a slow line: the whole download, body included, gets this long.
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
    official: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shelf {
    standing: &'static str,
    community: bool,
    issued: Option<u64>,
    entries: Vec<Shelved>,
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
        official: RESERVED_IDS.contains(&entry.id.as_str()),
    }
}

// The officials are always offered, by the same road as the rest; the community's only once it is turned on.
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
            .map(|one| {
                one.entries
                    .iter()
                    .map(|entry| shelved(entry, &installed))
                    .filter(|entry| community || entry.official)
                    .collect()
            })
            .unwrap_or_default(),
    }
}

// What was kept is checked again on every read, against the issue last seen: the cache is a file anyone on this computer can change.
pub fn cached(cache: &Path) -> Option<Directory> {
    let bytes = std::fs::read(cache.join(CACHED)).ok()?;
    opened(&bytes, DIRECTORY_ROOT, &[], kept_issued(cache)).ok()
}

const fn fault_code(fault: &Fault) -> &'static str {
    match fault {
        Fault::Unreadable | Fault::BadEntry(_) => "directoryUnreadable",
        Fault::Broken | Fault::ForeignRoot | Fault::Revoked => "directorySeal",
        Fault::Older { .. } => "directoryOlder",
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
            now.paths.cache().to_path_buf(),
        )
    };
    if DIRECTORY_ROOT.is_empty() {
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
    let client = afar::client(patience).map_err(|_| "offline")?;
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

// Kept apart from the directory itself, so a directory that no longer verifies does not reset what was seen.
pub fn seen(cache: &Path) -> Option<u64> {
    kept_issued(cache).max(cached(cache).map(|one| one.issued))
}

fn kept_issued(cache: &Path) -> Option<u64> {
    std::fs::read_to_string(cache.join(SEEN))
        .ok()
        .and_then(|said| said.trim().parse::<u64>().ok())
}

fn refreshed(url: &str, cache: &Path) -> Result<Directory, &'static str> {
    let bytes = fetched(url, MOST_BYTES as u64, PATIENCE)?;
    let seen = seen(cache);
    let directory =
        opened(&bytes, DIRECTORY_ROOT, &[], seen).map_err(|fault| fault_code(&fault))?;
    std::fs::create_dir_all(cache).map_err(|_| "unwritable")?;
    std::fs::write(cache.join(CACHED), &bytes).map_err(|_| "unwritable")?;
    std::fs::write(cache.join(SEEN), directory.issued.to_string()).map_err(|_| "unwritable")?;
    Ok(directory)
}

#[tauri::command]
pub async fn directory_refresh(
    session: tauri::State<'_, Mutex<Session>>,
    browsing: tauri::State<'_, Browsing>,
) -> Answer<Shelf> {
    let (community, url, cache) = {
        let now = held(&session);
        (
            now.config.plugins_community.unwrap_or(false),
            now.config.plugins_directory.clone(),
            now.paths.cache().to_path_buf(),
        )
    };
    if DIRECTORY_ROOT.is_empty() {
        return Ok(shelf("noDirectory", None, community, &cache));
    }
    let url = url.unwrap_or_else(|| DIRECTORY_URL.to_owned());
    let (directory, cache) = elsewhere(move || (refreshed(&url, &cache), cache)).await?;
    let directory = directory.map_err(Refusal::of)?;
    let shown = shelf("ready", Some(&directory), community, &cache);
    kept(&browsing, Some(directory));
    Ok(shown)
}

fn spoken(code: &'static str) -> Looked {
    Looked::Refused { code, about: None }
}

fn installing(
    entry: &Entry,
    bytes: &[u8],
    roots: Roots<'_>,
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
        roots,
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
            now.paths.cache().to_path_buf(),
        )
    };
    if !community && !RESERVED_IDS.contains(&id.as_str()) {
        return Ok(spoken("communityOff"));
    }
    let entry = browsing
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_ref()
        .and_then(|directory| directory.entries.iter().find(|one| one.id == id).cloned())
        .ok_or_else(|| Refusal::of("lookAgain"))?;
    let (looked, judged) =
        elsewhere(
            move || match fetched(&entry.zip, entry.size, PATIENCE_FOR_A_PACKAGE) {
                Ok(bytes) => installing(&entry, &bytes, ROOTS, community, &cache),
                Err("offline") => (spoken("notDownloaded"), None),
                Err(code) => (spoken(code), None),
            },
        )
        .await?;
    looking.hold(judged);
    Ok(looked)
}

#[cfg(test)]
#[path = "directory_test.rs"]
mod tests;
