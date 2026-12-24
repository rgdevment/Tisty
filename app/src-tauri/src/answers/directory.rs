use std::io::Read;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tisty_core::api::documents::guide_seal::DIRECTORY_URL;
use tisty_plugin::abouts::{self, Abouts};
use tisty_plugin::archive::{self, LIMITS};
use tisty_plugin::directory::{
    Back, Directory, Entry, Fault, MOST_BYTES, Newer, Offer, Release, delivered, read, seal_of,
    served_from,
};
use tisty_plugin::locale::{self, Locales};
use tisty_plugin::manifest::Manifest;
use tisty_plugin::permission::rule_of;
use tisty_plugin::record::Installed;
use tisty_plugin::runs::Here;
use tisty_plugin::trust::SEAL_AT_MOST;
use tisty_plugin::update;

use super::plugins::{Card, Looked, Looking, LookingAt, judged_from};
use crate::plugin_bridge::Approved;
use crate::plugin_bundled::OFFICIALS;
use crate::plugin_frame::Live;
use crate::plugin_keys::Keyring;
use crate::viewing::plugin_setup;
use crate::{Answer, Refusal, Session, afar, elsewhere, held};

use std::collections::BTreeSet;

const CACHED: &str = "addon-directory.json";
const CACHED_ABOUTS: &str = "addon-abouts.json";
const PATIENCE: Duration = Duration::from_secs(30);
// On a slow line a package at its limit takes minutes: the whole download, body included, gets this long.
const PATIENCE_FOR_A_PACKAGE: Duration = Duration::from_secs(600);

// Whether this Tisty shows, tells of or brings that one: with the community off, or closed in this build, only its own.
fn may_bring(id: &str, community: bool) -> bool {
    community || OFFICIALS.contains(&id)
}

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
    /// The day that version entered the directory; none for the ones that come with Tisty.
    on: Option<String>,
    description: Option<String>,
    author: String,
    categories: Vec<String>,
    keywords: Vec<String>,
    /// Its other words, in English and as first written, that it is found by too.
    also: Vec<String>,
    official: bool,
    /// It installs from the copy the installer carries, with no network.
    carried: bool,
    permissions: Vec<Shown>,
    installed: Option<String>,
    /// The name of another one here under the same id, which did not come from the directory.
    another: Option<String>,
    opens: bool,
    newest: Option<KeptBack>,
}

/// The newest version of all, when it is not the one offered, and why.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptBack {
    version: String,
    code: &'static str,
    about: Option<String>,
}

fn kept_back(newer: Newer) -> KeptBack {
    let (code, about) = match &newer.why {
        Back::Refused(why) => super::plugins::code(why),
        Back::Withdrawn => ("withdrawn", None),
    };
    KeptBack {
        version: newer.version,
        code,
        about,
    }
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

fn shelved(
    directory: &Directory,
    entry: &Entry,
    installed: &[Installed],
    here: &Here,
    tongue: &str,
) -> Option<Shelved> {
    let (release, opens, newest) = match directory.offer(entry, here)? {
        Offer::Release { release, newer } => (release, true, newer),
        Offer::None { newest, why } => {
            let newer = Newer {
                version: newest.version.clone(),
                why: Back::Refused(why),
            };
            (newest, false, Some(newer))
        }
    };
    let told = entry.told(tongue);
    let same = installed.iter().find(|one| one.id == entry.id);
    Some(Shelved {
        id: entry.id.clone(),
        name: told.name.to_owned(),
        version: release.version.clone(),
        on: Some(release.on.clone()),
        description: told.description.map(str::to_owned),
        author: entry.author.clone(),
        categories: entry.categories.clone(),
        keywords: told.keywords.to_vec(),
        also: entry.also().into_iter().map(str::to_owned).collect(),
        official: OFFICIALS.contains(&entry.id.as_str()),
        carried: false,
        permissions: release
            .permissions
            .iter()
            .map(|one| Shown {
                id: one.id.clone(),
                required: one.required,
                class: class_of(&one.id),
            })
            .collect(),
        installed: same
            .filter(|one| update::from_the_index(one))
            .map(|one| one.version.clone()),
        another: same
            .filter(|one| !update::from_the_index(one))
            .map(|one| one.name.clone()),
        opens,
        newest: newest.map(kept_back),
    })
}

// As an entry of the directory is: found by its English words and its first ones too.
fn also(manifest: &Manifest, locales: &Locales) -> Vec<String> {
    let english = locales.get(locale::FALLBACK);
    let words = [
        Some(&manifest.name),
        Some(&manifest.description),
        english.and_then(|one| one.name.as_ref()),
        english.and_then(|one| one.description.as_ref()),
    ];
    let all: BTreeSet<&String> = words
        .into_iter()
        .flatten()
        .chain(&manifest.keywords)
        .chain(english.into_iter().flat_map(|one| &one.keywords))
        .collect();
    all.into_iter().cloned().collect()
}

// Tisty's own are offered from the copy that came with it, so they are there before any directory is.
fn own(resources: &Path, tongue: &str, cache: &Path) -> Vec<Shelved> {
    let installed = super::plugins::installed_versions(cache);
    let one = |id: &'static str| {
        let (manifest, locales) = crate::plugin_bundled::carried(resources, id)?;
        let described = [tongue, locale::FALLBACK]
            .into_iter()
            .find_map(|one| locales.get(one)?.description.clone());
        Some(Shelved {
            id: id.to_owned(),
            name: locale::named(&locales, &manifest.name, tongue).to_owned(),
            version: manifest.version.to_string(),
            on: None,
            description: described.or_else(|| Some(manifest.description.clone())),
            author: manifest.author.name.clone(),
            keywords: locale::keywords(&locales, &manifest.keywords, tongue).to_vec(),
            also: also(&manifest, &locales),
            categories: manifest.categories,
            official: true,
            carried: true,
            permissions: manifest
                .permissions
                .iter()
                .map(|one| Shown {
                    id: one.rule.id.to_owned(),
                    required: one.required,
                    class: class_of(one.rule.id),
                })
                .collect(),
            installed: installed.get(id).cloned(),
            another: None,
            opens: true,
            newest: None,
        })
    };
    OFFICIALS.into_iter().filter_map(one).collect()
}

fn offered_version(directory: &Directory, id: &str) -> Option<semver::Version> {
    let entry = directory.entries.iter().find(|one| one.id == id)?;
    match directory.offer(entry, &Here::now())? {
        Offer::Release { release, .. } => semver::Version::parse(&release.version).ok(),
        Offer::None { .. } => None,
    }
}

// One of Tisty's own says it from the version that is shown: the index's when newer than the copy that came with it.
fn about_of(
    id: &str,
    tongue: &str,
    resources: Option<&Path>,
    offered: Option<&semver::Version>,
    long: impl Fn() -> Option<Abouts>,
) -> Option<String> {
    let of_index = || long().and_then(|all| all.of(id, tongue).map(str::to_owned));
    let own = resources
        .filter(|_| OFFICIALS.contains(&id))
        .and_then(|resources| crate::plugin_bundled::carried(resources, id));
    let Some((manifest, locales)) = own else {
        return of_index();
    };
    offered
        .filter(|version| **version > manifest.version)
        .and_then(|_| of_index())
        .or_else(|| locale::about(&locales, manifest.about.as_deref(), tongue).map(str::to_owned))
}

// One of Tisty's own is offered once: from the index where that one is newer, and always in Tisty's words for it.
fn merged(own: Vec<Shelved>, mut index: Vec<Shelved>) -> Vec<Shelved> {
    let version = |one: &Shelved| semver::Version::parse(&one.version).ok();
    let mut all: Vec<Shelved> = own
        .into_iter()
        .map(|own| {
            let Some(at) = index.iter().position(|one| one.id == own.id) else {
                return own;
            };
            let found = index.remove(at);
            if !found.opens || version(&found) <= version(&own) {
                return own;
            }
            Shelved {
                name: own.name,
                description: own.description,
                author: own.author,
                categories: own.categories,
                keywords: own.keywords,
                also: own.also,
                ..found
            }
        })
        .collect();
    index.sort_by_key(|one| !one.official);
    all.append(&mut index);
    all
}

async fn with_own(
    mut shelf: Shelf,
    app: &tauri::AppHandle,
    session: &Mutex<Session>,
) -> Answer<Shelf> {
    use tauri::Manager;
    let resources = app
        .path()
        .resource_dir()
        .map_err(|_| Refusal::of("unreadable"))?;
    let (tongue, cache) = {
        let now = held(session);
        (
            crate::native::lang(now.locale.as_deref()),
            now.paths.plugins(),
        )
    };
    let own = elsewhere(move || own(&resources, tongue, &cache)).await?;
    shelf.entries = merged(own, shelf.entries);
    Ok(shelf)
}

pub fn shelf(
    standing: &'static str,
    directory: Option<&Directory>,
    community: bool,
    cache: &Path,
    tongue: &str,
) -> Shelf {
    let installed = super::plugins::installed(cache);
    let here = Here::now();
    Shelf {
        standing,
        community,
        issued: directory.map(|one| one.issued),
        entries: directory
            .map(|one| {
                one.entries
                    .iter()
                    .filter(|entry| may_bring(&entry.id, community))
                    .filter_map(|entry| shelved(one, entry, &installed, &here, tongue))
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

// Tisty's own need none, and one from a file has nobody to vouch for its author.
pub fn by_an_account(record: &Installed) -> bool {
    !record.is_official() && update::from_the_index(record)
}

/// The directory on this computer, read only when one of these came from it.
pub fn for_accounts(cache: &Path, all: &[Installed]) -> Option<Directory> {
    all.iter()
        .any(by_an_account)
        .then(|| cached(cache))
        .flatten()
}

fn with_its_account(looked: Looked, directory: Option<&Directory>) -> Looked {
    match looked {
        Looked::Card(card) if !card.official => {
            let account = directory.and_then(|one| one.account_of(&card.id));
            Looked::Card(Box::new(Card { account, ..*card }))
        }
        other => other,
    }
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
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    browsing: tauri::State<'_, Browsing>,
) -> Answer<Shelf> {
    let (community, cache, tongue) = {
        let now = held(&session);
        (
            super::plugins::community_on(&now),
            now.paths.plugins(),
            crate::native::lang(now.locale.as_deref()),
        )
    };
    if !Keyring::at(&cache).has_roots() {
        let bare = shelf("noDirectory", None, community, &cache, tongue);
        return with_own(bare, &app, &session).await;
    }
    let (directory, cache) = elsewhere(move || (cached(&cache), cache)).await?;
    let standing = if directory.is_some() {
        "ready"
    } else {
        "empty"
    };
    let shown = shelf(standing, directory.as_ref(), community, &cache, tongue);
    kept(&browsing, directory);
    with_own(shown, &app, &session).await
}

// The address answered that there is nothing there, which is not to be offline.
const ABSENT: &str = "directoryAbsent";

fn absent(status: reqwest::StatusCode) -> bool {
    matches!(
        status,
        reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::GONE
    )
}

fn fetched(url: &str, most: u64, patience: Duration) -> Result<Vec<u8>, &'static str> {
    if !served_from(url) {
        return Err("directoryUrl");
    }
    let client = afar::client_over_https(patience).map_err(|_| "offline")?;
    let answer = client.get(url).send().map_err(|_| "offline")?;
    if absent(answer.status()) {
        return Err(ABSENT);
    }
    let answer = answer.error_for_status().map_err(|_| "offline")?;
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
    let directory = taken(&bytes, cache, &mut Keyring::at(cache))?;
    // Without them a plugin only lacks its long text, so whatever goes wrong here is no reason to refuse the directory.
    if let Some(named) = &directory.abouts
        && abouts_kept(cache, named).is_none()
        && let Ok(bytes) = fetched(&named.url, named.size, PATIENCE)
        && Abouts::read(&bytes, named).is_some()
    {
        let _ = std::fs::write(cache.join(CACHED_ABOUTS), bytes);
    }
    Ok(directory)
}

// Held to the print the directory names on every read: a file anyone on this computer can change.
fn abouts_kept(cache: &Path, named: &abouts::Named) -> Option<Abouts> {
    Abouts::read(&std::fs::read(cache.join(CACHED_ABOUTS)).ok()?, named)
}

// Nothing published yet is an answer, and no trouble.
fn published<T>(taken: Result<T, &'static str>) -> Answer<Option<T>> {
    match taken {
        Ok(one) => Ok(Some(one)),
        Err(ABSENT) => Ok(None),
        Err(code) => Err(Refusal::of(code)),
    }
}

// All the paused ones close, but one of another is not named with the community off.
fn told_of(paused: &[Installed], community: bool) -> impl Iterator<Item = &Installed> {
    paused
        .iter()
        .filter(move |record| may_bring(&record.id, community))
}

fn abouts_for(id: &str, community: bool, cache: &Path, named: &abouts::Named) -> Option<Abouts> {
    may_bring(id, community)
        .then(|| abouts_kept(cache, named))
        .flatten()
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
    approved: tauri::State<'_, Approved>,
    session: tauri::State<'_, Mutex<Session>>,
    browsing: tauri::State<'_, Browsing>,
) -> Answer<Shelf> {
    use tauri::Manager;
    let (community, url, cache, tongue) = {
        let now = held(&session);
        (
            super::plugins::community_on(&now),
            now.config.plugins_directory.clone(),
            now.paths.plugins(),
            crate::native::lang(now.locale.as_deref()),
        )
    };
    if !Keyring::at(&cache).has_roots() {
        let bare = shelf("noDirectory", None, community, &cache, tongue);
        return with_own(bare, &app, &session).await;
    }
    let url = url.unwrap_or_else(|| DIRECTORY_URL.to_owned());
    let (taken, cache) = elsewhere(move || {
        let taken = refreshed(&url, &cache)
            .and_then(|directory| withdrawn(&cache, &directory).map(|paused| (directory, paused)));
        (taken, cache)
    })
    .await?;
    let Some((directory, paused)) = published(taken)? else {
        let (kept, cache) = elsewhere(move || (cached(&cache), cache)).await?;
        let bare = shelf("unpublished", kept.as_ref(), community, &cache, tongue);
        return with_own(bare, &app, &session).await;
    };
    for record in &paused {
        approved.close(&record.id);
        if let Some(live) = app.try_state::<Live>() {
            live.close(&record.id);
        }
        plugin_setup::tell_stopped(&app, &record.id);
    }
    let shown = Shelf {
        paused: told_of(&paused, community)
            .map(|record| super::plugins::name_of(&app, &session, record))
            .collect(),
        ..shelf("ready", Some(&directory), community, &cache, tongue)
    };
    kept(&browsing, Some(directory));
    with_own(shown, &app, &session).await
}

/// One installed from the directory that has a newer version there, one this Tisty can open.
#[derive(Serialize)]
pub struct Newest {
    id: String,
    version: String,
    asks: Option<bool>,
}

fn newest(cache: &Path, directory: &Directory, community: bool, here: &Here) -> Vec<Newest> {
    let one = |record: &Installed| {
        let ahead = update::ahead(record, directory, here)?;
        Some(Newest {
            id: record.id.clone(),
            version: ahead.version,
            asks: ahead.asks,
        })
    };
    let all = super::plugins::installed(cache);
    all.iter()
        .filter(|record| community || record.is_official())
        .filter_map(one)
        .collect()
}

/// Read from the directory already on this computer: nothing is asked of the network.
#[tauri::command]
pub async fn plugins_ahead(
    session: tauri::State<'_, Mutex<Session>>,
    browsing: tauri::State<'_, Browsing>,
) -> Answer<Vec<Newest>> {
    let (community, cache) = {
        let now = held(&session);
        (super::plugins::community_on(&now), now.paths.plugins())
    };
    let (found, directory) = elsewhere(move || {
        // Its signature is checked on every read, so it is read only when something installed came from it.
        let all = super::plugins::installed(&cache);
        let directory = all
            .iter()
            .any(|one| (community || one.is_official()) && update::from_the_index(one))
            .then(|| cached(&cache))
            .flatten();
        let found = directory
            .as_ref()
            .map(|one| newest(&cache, one, community, &Here::now()));
        (found.unwrap_or_default(), directory)
    })
    .await?;
    if directory.is_some() {
        kept(&browsing, directory);
    }
    Ok(found)
}

/// What one says of itself at length, read from this computer: nothing is asked of the network.
#[tauri::command]
pub async fn directory_about(
    id: String,
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    browsing: tauri::State<'_, Browsing>,
) -> Answer<Option<String>> {
    use tauri::Manager;
    let (community, cache, tongue) = {
        let now = held(&session);
        (
            now.config.community_plugins(),
            now.paths.plugins(),
            crate::native::lang(now.locale.as_deref()),
        )
    };
    let resources = app.path().resource_dir().ok();
    let (named, offered) = {
        let browsed = browsing
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let directory = browsed.as_ref();
        (
            directory.and_then(|one| one.abouts.clone()),
            directory.and_then(|one| offered_version(one, &id)),
        )
    };
    elsewhere(move || {
        let long = || abouts_for(&id, community, &cache, named.as_ref()?);
        about_of(&id, tongue, resources.as_deref(), offered.as_ref(), long)
    })
    .await
}

fn spoken(code: &'static str) -> Looked {
    Looked::Refused { code, about: None }
}

fn installing(
    id: &str,
    release: &Release,
    bytes: &[u8],
    seal: &[u8],
    keyring: &Keyring,
    community: bool,
    cache: &Path,
) -> (Looked, Option<super::plugins::Judged>) {
    let here = super::plugins::installed(cache);
    if let Some(another) = here
        .iter()
        .find(|one| one.id == id && !update::from_the_index(one))
    {
        let about = Some(another.name.clone());
        let code = "anotherHere";
        return (Looked::Refused { code, about }, None);
    }
    if !delivered(release, bytes) {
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
        expected: Some((id, &release.version)),
        community,
        cache,
    };
    let mut judged = None;
    let looked = judged_from(contents, None, &at, &mut judged);
    (looked, judged)
}

// The very version the shelf showed: it is chosen again here, never taken from what the window says.
fn offered(directory: &Directory, id: &str, here: &Here) -> Option<Result<Release, Looked>> {
    let entry = directory.entries.iter().find(|one| one.id == id)?;
    Some(match directory.offer(entry, here)? {
        Offer::Release { release, .. } => Ok(release.clone()),
        Offer::None { why, .. } => {
            let (code, about) = super::plugins::code(&why);
            Err(Looked::Refused { code, about })
        }
    })
}

// Refused here whatever the window asks for, so no other plugin's bytes are ever fetched with the community off.
fn picked(browsing: &Browsing, id: &str, community: bool) -> Answer<Result<Release, Looked>> {
    if !may_bring(id, community) {
        return Ok(Err(spoken("communityOff")));
    }
    browsing
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_ref()
        .and_then(|directory| offered(directory, id, &Here::now()))
        .ok_or_else(|| Refusal::of("lookAgain"))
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
        (super::plugins::community_on(&now), now.paths.plugins())
    };
    let release = match picked(&browsing, &id, community)? {
        Ok(release) => release,
        Err(refused) => return Ok(refused),
    };
    let (looked, judged) = elsewhere(move || {
        let both = fetched(&release.zip, release.size, PATIENCE_FOR_A_PACKAGE).and_then(|bytes| {
            fetched(&seal_of(&release.zip), SEAL_AT_MOST as u64, PATIENCE).map(|seal| (bytes, seal))
        });
        match both {
            Ok((bytes, seal)) => {
                let keyring = Keyring::at(&cache);
                installing(&id, &release, &bytes, &seal, &keyring, community, &cache)
            }
            Err("offline" | ABSENT) => (spoken("notDownloaded"), None),
            Err(code) => (spoken(code), None),
        }
    })
    .await?;
    looking.hold(judged);
    let directory = browsing
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Ok(with_its_account(looked, directory.as_ref()))
}

#[cfg(test)]
#[path = "directory_test.rs"]
pub(crate) mod tests;
