use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use tisty_markdown::diagrams::handed_over;
use tisty_plugin::Refusal;
use tisty_plugin::api::SERVED;
use tisty_plugin::approved;
use tisty_plugin::backing::Backs;
use tisty_plugin::bridge::{PRIVATE, holds};
use tisty_plugin::bundled::Settled;
use tisty_plugin::contributes::Contributes;
use tisty_plugin::fences;
use tisty_plugin::locale::{self, Locales};
use tisty_plugin::manifest::{Manifest, Reach, id_well_formed};
use tisty_plugin::permission::EVENTS;
use tisty_plugin::record::{Installed, PACKAGES, RECORDS, Standing};
use tisty_plugin::theme::{Mode, Theme};

use crate::plugin_bridge::Approved;
use crate::plugin_frame::{Live, Served};
use crate::plugin_launch::{Launch, Spared};
use crate::{Session, held};

const HEAR: &str = "events.hear";
const BLOCKS: &str = "ui.blocks";

#[derive(Debug, Serialize, PartialEq)]
pub struct Opened {
    pub id: String,
    // The mark of the package its frames load: another one, and what they run is another plugin's code.
    pub print: String,
    pub name: String,
    // Who answers for it, which the window says wherever it asks the person something in its name.
    pub provenance: &'static str,
    pub contributes: Contributes,
    pub granted: Vec<String>,
    pub off: Vec<String>,
    // What the window shows of the plugin, by language; it falls back to `en`, then to `name` and the titles.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub locales: Locales,
    // It may draw the mermaid fences: only the one that does keeps them in `contributes`, the rest are offered to the person.
    #[serde(rename = "drawsMermaid", skip_serializing_if = "std::ops::Not::not")]
    pub draws_mermaid: bool,
    // Its blocks are drawn in every document, whatever is kept from plugins there: Tisty's own only.
    #[serde(rename = "lentEverywhere", skip_serializing_if = "std::ops::Not::not")]
    pub lent_everywhere: bool,
    // Its page out of sight may close while nobody uses it, as its manifest says.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sleeps: bool,
    // Tisty's own: their frames share an address, and with it a process, until one of them hangs.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub together: bool,
    // The kinds of event the person let it hear: what each events.hear grant names, never what its manifest asks.
    pub hears: Vec<String>,
    // Its colours, already checked: by mode, each token to its #hex. The window applies one plugin's at most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<Painted>,
    // The shared libraries its frames may load; the window has no use for them.
    #[serde(skip)]
    pub uses: Vec<String>,
    #[serde(skip)]
    pub files: BTreeMap<String, String>,
}

impl Opened {
    pub fn named_in(&self, tongue: &str) -> &str {
        [tongue, locale::FALLBACK]
            .into_iter()
            .find_map(|one| self.locales.get(one)?.name.as_deref())
            .unwrap_or(&self.name)
    }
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

// What the person approves at this moment, for a plugin still on and that nothing keeps out.
pub fn record_now(cache: &Path, id: &str) -> Option<Installed> {
    let marks = crate::plugin_health::marks(cache);
    record(cache, id).filter(|record| !marks.keeps_out(record))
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

pub fn approved_manifest(cache: &Path, record: &Installed) -> Option<Manifest> {
    approved::package(cache, record).map(|(manifest, _)| manifest)
}

/// What its installed package says in each language: nothing when it is no longer the one approved.
pub(crate) fn locales_of(cache: &Path, record: &Installed) -> Locales {
    approved::package(cache, record)
        .and_then(|(manifest, package)| locale::read(&manifest, &package).ok())
        .unwrap_or_default()
}

pub(crate) fn as_said(cache: &Path, record: &Installed, backs: Backs<'_>) -> bool {
    approved::package(cache, record).is_some_and(|(_, package)| backs(record, &package))
}

// The library it declares as this Tisty no longer brings it: it never opens until its author catches up.
pub(crate) fn unshared(cache: &Path, record: &Installed) -> Option<String> {
    let manifest = cache.join(PACKAGES).join(&record.id).join("manifest.json");
    match tisty_plugin::manifest::read(&std::fs::read(manifest).ok()?) {
        Err(Refusal::UnknownLibrary(library)) => Some(library),
        _ => None,
    }
}

// One whose level nothing backs is not opened at all: never let down to a lower one, which would hide what happened.
pub(crate) fn opened(cache: &Path, record: &Installed, backs: Backs<'_>) -> Option<Opened> {
    let (mut manifest, package) =
        approved::package(cache, record).filter(|(_, package)| backs(record, package))?;
    let mut locales = locale::read(&manifest, &package).ok()?;
    let granted: Vec<String> = record
        .granted
        .iter()
        .filter(|grant| record.within_ceiling(grant))
        .map(|grant| grant.id.clone())
        .collect();
    let draws_mermaid =
        claims_mermaid(record, &manifest) && granted.iter().any(|one| one == BLOCKS);
    if draws_mermaid {
        fences::spelled_out(&mut manifest.contributes);
        for said in locales.values_mut() {
            if let Some(title) = said.blocks.get(fences::MERMAID).cloned() {
                said.blocks.insert(fences::MMD.to_owned(), title);
            }
        }
    } else {
        fences::withheld(&mut manifest.contributes);
    }
    Some(Opened {
        locales,
        draws_mermaid,
        lent_everywhere: crate::plugin_lending::everywhere(record),
        together: record.is_official(),
        id: record.id.clone(),
        print: record.print.clone(),
        name: record.name.clone(),
        provenance: crate::answers::plugins::provenance_name(record.provenance),
        contributes: manifest.contributes,
        granted,
        off: record.off().iter().map(|one| one.id.clone()).collect(),
        sleeps: manifest.sleeps,
        hears: heard(record),
        theme: manifest.theme.as_ref().map(painted),
        uses: manifest.uses,
        files: package.files().clone(),
    })
}

// Judged again each time it opens, by who reviewed the package approved, whatever let it in.
fn claims_mermaid(record: &Installed, manifest: &Manifest) -> bool {
    fences::claims(&manifest.contributes) && fences::may_claim(record.provenance)
}

/// Installed here and able to draw the mermaid fences, whether it is open now or not.
pub fn may_draw_mermaid(cache: &Path, id: &str, backs: Backs<'_>) -> bool {
    approved::record(cache, id).is_some_and(|record| {
        approved::package(cache, &record).is_some_and(|(manifest, package)| {
            claims_mermaid(&record, &manifest) && backs(&record, &package)
        })
    })
}

pub fn languages_of(cache: &Path, record: &Installed, drawer: Option<&str>) -> Option<Vec<String>> {
    let mut manifest = approved_manifest(cache, record)?;
    match drawer == Some(record.id.as_str()) && claims_mermaid(record, &manifest) {
        true => fences::spelled_out(&mut manifest.contributes),
        false => fences::withheld(&mut manifest.contributes),
    }
    let blocks = manifest.contributes.blocks.into_iter();
    Some(blocks.map(|one| one.language).collect())
}

/// Leaves the mermaid fences to one plugin at most. Tisty's own, the first time it draws them, is told to `keep`, so one
/// installed or turned on later never takes its place; where that is not kept nobody draws them, as its window would be refused.
fn drawn_by_one(
    cache: &Path,
    all: &mut [(Installed, Opened)],
    chosen: Option<&str>,
    backs: Backs<'_>,
    keep: impl FnOnce(&str) -> bool,
) {
    let claimants: Vec<&str> = all
        .iter()
        .filter(|(_, one)| one.draws_mermaid)
        .map(|(record, _)| record.id.as_str())
        .collect();
    let drawer = fences::drawer(&claimants, chosen, |id| may_draw_mermaid(cache, id, backs))
        .filter(|one| chosen == Some(*one) || keep(one))
        .map(str::to_owned);
    for (_, one) in all {
        if drawer.as_deref() != Some(one.id.as_str()) {
            fences::withheld(&mut one.contributes);
        }
    }
}

// While the window draws the fences itself no plugin claims them, nor is one kept for the day it stops.
fn shared_out(
    cache: &Path,
    all: &mut [(Installed, Opened)],
    chosen: Option<&str>,
    handed: bool,
    backs: Backs<'_>,
    keep: impl FnOnce(&str) -> bool,
) {
    if handed {
        return drawn_by_one(cache, all, chosen, backs, keep);
    }
    for (_, one) in all {
        one.draws_mermaid = false;
        fences::withheld(&mut one.contributes);
    }
}

// To hear that something changed, and nothing else of it, would still tell when the person writes.
fn may_read(record: &Installed, kind: &str) -> bool {
    let reads: &[&str] = match kind {
        "tasks" => &["tasks.read"],
        "docs" => &["docs.read", PRIVATE],
        "links" => &["links.read"],
        _ => &[
            "tasks.read",
            "docs.read",
            PRIVATE,
            "links.read",
            "agents.read",
        ],
    };
    reads.iter().any(|one| holds(record, one))
}

pub(crate) fn heard(record: &Installed) -> Vec<String> {
    let mut kinds: Vec<String> = record
        .granted
        .iter()
        .filter(|grant| grant.id == HEAR && record.within_ceiling(grant))
        .filter_map(|grant| match &grant.reach {
            Reach::Event(kind) if EVENTS.contains(&kind.as_str()) && may_read(record, kind) => {
                Some(kind.clone())
            }
            _ => None,
        })
        .collect();
    kinds.sort();
    kinds.dedup();
    kinds
}

pub fn listed(cache: &Path, backs: Backs<'_>) -> Vec<(Installed, Opened)> {
    // One that stopped for failing, or that the directory withdrew, stays out until the person turns it on again.
    let marks = crate::plugin_health::marks(cache);
    records(cache)
        .into_iter()
        .filter(|record| !marks.keeps_out(record))
        .filter_map(|record| opened(cache, &record, backs).map(|one| (record, one)))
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

// With community plugins off, or after two starts that failed, only Tisty's own open, whatever was installed before;
// an official whose installer copy failed too stays out until the person asks for it.
fn let_open(
    all: Vec<(Installed, Opened)>,
    community: bool,
    spared: &Spared,
    paused: &[&str],
) -> Vec<(Installed, Opened)> {
    all.into_iter()
        .filter(|(record, _)| (community && !spared.safe) || record.is_official())
        .filter(|(record, _)| !spared.without.contains(&record.id))
        .filter(|(record, _)| !paused.contains(&record.id.as_str()))
        .collect()
}

// An official whose new version waits for an answer stays closed until the person gives it in Settings.
fn paused_of(settled: &[(&'static str, Result<Settled, String>)]) -> Vec<&'static str> {
    settled
        .iter()
        .filter(|(_, said)| matches!(said, Ok(Settled::Paused(_))))
        .map(|(id, _)| *id)
        .collect()
}

fn in_force(
    cache: &Path,
    approved: &Approved,
    drawer: Option<&str>,
    handed: bool,
    backs: Backs<'_>,
) -> Vec<Opened> {
    let mut all: Vec<(Installed, Opened)> = listed(cache, backs)
        .into_iter()
        .filter(|(record, _)| approved.record(&record.id).is_some())
        .collect();
    shared_out(cache, &mut all, drawer, handed, backs, |_| false);
    all.into_iter().map(|(_, one)| one).collect()
}

#[tauri::command(async)]
pub fn plugins_in_force(
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
) -> Vec<Opened> {
    let (cache, drawer) = {
        let now = held(&session);
        (now.paths.plugins(), now.config.plugins_mermaid.clone())
    };
    in_force(
        &cache,
        &approved,
        drawer.as_deref(),
        handed_over(),
        &crate::plugin_bundled::backs_at(&cache),
    )
}

#[tauri::command(async)]
pub fn plugins_open(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
    launch: tauri::State<'_, Launch>,
    captures: tauri::State<'_, crate::plugin_capture::Captures>,
    sheets: tauri::State<'_, crate::plugin_sheets::Sheets>,
    cards: tauri::State<'_, crate::plugin_cards::Cards>,
) -> Vec<Opened> {
    use tauri::Manager;
    // Where no frame is held apart from the window, none is served, so no plugin opens.
    let Some(live) = app.try_state::<Live>() else {
        approved.keep([]);
        return Vec::new();
    };
    let (cache, runs) = {
        let now = held(&session);
        (now.paths.plugins(), now.paths.plugin_runs())
    };
    // What the person sees of a refused copy is its absence: their own plugins open the same.
    let settled = match app.path().resource_dir() {
        Ok(resources) => crate::plugin_bundled::settle_officials(&resources, &cache),
        Err(_) => Vec::new(),
    };
    let paused = paused_of(&settled);
    crate::plugin_bridge::process::swept(&runs);
    {
        let _now = held(&session);
        crate::answers::plugins::let_go_unserved(&cache);
    }
    let backs = crate::plugin_bundled::backs_at(&cache);
    let all = listed(&cache, &backs);
    // Read and kept under one hold, so a switch turned off while the packages were read still counts.
    let mut now = held(&session);
    let community = crate::answers::plugins::community_on(&now);
    let mut all = let_open(all, community, &launch.spared(), &paused);
    let chosen = now.config.plugins_mermaid.clone();
    shared_out(
        &cache,
        &mut all,
        chosen.as_deref(),
        handed_over(),
        &backs,
        |first| {
            now.keep(|config| config.plugins_mermaid = Some(first.to_owned()))
                .is_ok()
        },
    );
    approved.keep(all.iter().map(|(record, _)| record.clone()));
    approved.catch_up(|kept| as_written(&cache, kept));
    captures.keep(all.iter().map(|(record, one)| (record, one)));
    sheets.keep(all.iter().map(|(record, one)| (record, one)));
    crate::plugin_trees::forget_all_but(&now.paths.private(), all.iter().map(|(record, _)| record));
    cards.keep(all.iter().map(|(record, one)| (record, one)));
    live.keep(all.iter().map(|(record, one)| {
        let served = Served {
            folder: cache.join(PACKAGES).join(&record.id),
            uses: one.uses.clone(),
            files: Some(one.files.clone()),
            together: one.together,
        };
        (record.id.clone(), served)
    }));
    drop(now);
    crate::viewing::plugin_setup::tell_open(&app, all.iter().map(|(record, _)| record.id.as_str()));
    all.into_iter().map(|(_, one)| one).collect()
}

#[cfg(test)]
#[path = "plugin_open_test.rs"]
mod tests;
