use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use tisty_core::State;
use tisty_core::api::documents::kinds::{self, Mode};
use tisty_core::api::documents::policy;
use tisty_core::api::documents::{diary, docs};
use tisty_core::model::Kept;
use tisty_markdown::front;
use tisty_plugin::bridge::{holds, unlocks};
use tisty_plugin::calls::sheets::SheetChanged as Told;
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;
use tisty_plugin::sheets::{Layout, Sheet, may_show, owner_of};
use tisty_plugin::{cards, trees};

use crate::plugin_bridge::{Approved, doc_judged, doc_reached, doc_writable};
use crate::plugin_docs::class_reached;
use crate::plugin_open::Opened;
use crate::{Answer, Refusal, Session, held};

const FILE: &str = "addon-sheets.json";
/// The folder of the agents, chosen for as a type of document is: who draws the card of its documents and its rows.
/// No type can be named so.
pub const FOLDER: &str = "folder:agents";
const READS: &str = "docs.read";
const WRITES: &str = "docs.write";

#[derive(Default)]
pub struct Sheets {
    open: Mutex<Vec<Brought>>,
}

#[derive(Debug, Clone, PartialEq)]
struct Brought {
    plugin: String,
    official: bool,
    sheets: Vec<Sheet>,
    card: bool,
    tree: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chosen {
    #[serde(default)]
    kinds: BTreeMap<String, Option<String>>,
    #[serde(default)]
    told: BTreeMap<String, BTreeSet<String>>,
}

static CHOOSING: Mutex<()> = Mutex::new(());

impl Chosen {
    pub fn read(private: &Path) -> Self {
        std::fs::read(private.join(FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn write(&self, private: &Path) -> tisty_core::Result<()> {
        std::fs::create_dir_all(private)?;
        let bytes = serde_json::to_vec_pretty(self)?;
        tisty_core::store::write_atomic(&private.join(FILE), &bytes)
    }
}

fn holder<'a>(kind: &str, chosen: &Chosen, offered: &'a [Offer]) -> Option<&'a Offer> {
    let official = || {
        let maker = |one: &&Offer| Some(one.plugin.as_str()) == owner_of(kind);
        let made = offered.iter().find(maker);
        made.or_else(|| offered.iter().find(|one| one.official))
    };
    match chosen.kinds.get(kind) {
        Some(None) if kind != FOLDER => None,
        Some(Some(id)) => offered
            .iter()
            .find(|one| one.plugin == *id)
            .or_else(official),
        // The folder of the agents always goes to one: the official, or another only once the person chose it.
        _ => official().or(match offered {
            [only] if kind != FOLDER => Some(only),
            _ => None,
        }),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Offer {
    plugin: String,
    official: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Way {
    kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    plugin: Option<String>,
    plain: bool,
    others: Vec<String>,
    fresh: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Mounted {
    plugin: String,
    kind: String,
    entry: String,
    layout: Layout,
    sheet: Told,
}

impl Sheets {
    pub fn keep<'a>(&self, open: impl Iterator<Item = (&'a Installed, &'a Opened)>) {
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = open
            .map(|(record, opened)| {
                let adds = &opened.contributes;
                Brought {
                    plugin: record.id.clone(),
                    official: record.is_official(),
                    sheets: adds.sheets.clone(),
                    card: adds.cards.iter().any(|one| one.root == Root::Agents),
                    tree: adds.trees.iter().any(|one| one.root == Root::Agents),
                }
            })
            .filter(|one| one.card || one.tree || !one.sheets.is_empty())
            .collect();
    }

    fn keepers(&self, approved: &Approved) -> Vec<Offer> {
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.iter()
            .filter(|one| {
                approved.record(&one.plugin).is_some_and(|record| {
                    (one.card && cards::may_show(&record))
                        || (one.tree && holds(&record, trees::PERMISSION))
                })
            })
            .map(|one| Offer {
                plugin: one.plugin.clone(),
                official: one.official,
            })
            .collect()
    }

    /// The plugin that shows the folder of the agents, or none where nobody does.
    pub fn keeper(&self, approved: &Approved, chosen: &Chosen) -> Option<String> {
        holder(FOLDER, chosen, &self.keepers(approved)).map(|one| one.plugin.clone())
    }

    fn offers(&self, approved: &Approved, kind: &str) -> Vec<Offer> {
        match kind {
            FOLDER => self.keepers(approved),
            _ => self
                .offered(approved, kind)
                .into_iter()
                .map(|(offer, ..)| offer)
                .collect(),
        }
    }

    fn offered(&self, approved: &Approved, kind: &str) -> Vec<(Offer, Installed, Sheet)> {
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.iter()
            .filter_map(|one| {
                let record = approved.record(&one.plugin)?;
                let sheet = one
                    .sheets
                    .iter()
                    .find(|sheet| sheet.kind == kind && drawable(sheet))?;
                may_show(&record, kind).then(|| {
                    let offer = Offer {
                        plugin: one.plugin.clone(),
                        official: one.official,
                    };
                    (offer, record, sheet.clone())
                })
            })
            .collect()
    }

    fn contested(&self) -> BTreeSet<String> {
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let folder = open.iter().any(|one| one.card || one.tree);
        open.iter()
            .flat_map(|one| one.sheets.iter().map(move |sheet| (one, sheet)))
            .filter(|(one, sheet)| owner_of(&sheet.kind) != Some(&one.plugin))
            .map(|(_, sheet)| sheet.kind.clone())
            .chain(folder.then(|| FOLDER.to_owned()))
            .collect()
    }

    pub fn ways(&self, approved: &Approved, chosen: &Chosen) -> Vec<Way> {
        self.contested()
            .into_iter()
            .filter_map(|kind| {
                let kind = kind.as_str();
                let offers = self.offers(approved, kind);
                let holds = holder(kind, chosen, &offers).map(|one| one.plugin.clone());
                let plain = kind != FOLDER && chosen.kinds.get(kind) == Some(&None);
                if offers.is_empty() {
                    return None;
                }
                let others: Vec<String> = offers
                    .into_iter()
                    .map(|one| one.plugin)
                    .filter(|one| Some(one) != holds.as_ref())
                    .collect();
                let told = chosen.told.get(kind);
                let fresh = others
                    .iter()
                    .filter(|one| !told.is_some_and(|told| told.contains(*one)))
                    .cloned()
                    .collect();
                Some(Way {
                    kind: kind.to_owned(),
                    plugin: holds,
                    plain,
                    others,
                    fresh,
                })
            })
            .collect()
    }

    pub fn for_doc(
        &self,
        approved: &Approved,
        chosen: &Chosen,
        root: &Path,
        state: &State,
        kept: &Kept,
        today: jiff::civil::Date,
    ) -> Option<Mounted> {
        let (record, sheet) = shown_kinds(root, state, kept)
            .into_iter()
            .find_map(|kind| self.shown_by(approved, chosen, &kind))?;
        let others = owner_of(&sheet.kind) != Some(&record.id);
        let shut = state.shut(kept.id) || state.held_away(kept);
        let held_back = shut && sheet.layout != Layout::Days && !unlocks(&record);
        let reached = |permission| doc_judged(state, &record, kept, permission, held_back);
        let (writes, writable) = match sheet.layout {
            Layout::Own => {
                let writable = !shut && doc_writable(state, &record, kept);
                (reached(WRITES), writable)
            }
            Layout::Days => {
                let reached = class_reached(state, &record, &sheet.kind);
                (reached, reached && diary::takes(root, state, today))
            }
        };
        if !reached(READS) || (others && !writes) {
            return None;
        }
        let seen = doc_judged(state, &record, kept, READS, shut);
        let above = kept.page_of.and_then(|up| state.docs.get(&up));
        let book = above.filter(|up| seen && doc_reached(state, &record, up));
        Some(Mounted {
            plugin: record.id,
            kind: sheet.kind,
            entry: sheet.entry,
            layout: sheet.layout,
            sheet: Told {
                doc: seen.then(|| kept.file.clone()),
                title: kept.title.clone().filter(|_| seen),
                page_of_title: book.and_then(|up| up.title.clone()),
                today: today.to_string(),
                writable,
            },
        })
    }

    fn shown_by(
        &self,
        approved: &Approved,
        chosen: &Chosen,
        kind: &str,
    ) -> Option<(Installed, Sheet)> {
        let offered = self.offered(approved, kind);
        let offers: Vec<Offer> = offered.iter().map(|(one, ..)| one.clone()).collect();
        let holds = holder(kind, chosen, &offers)?.plugin.clone();
        offered
            .into_iter()
            .find(|(one, ..)| one.plugin == holds)
            .map(|(_, record, sheet)| (record, sheet))
    }
}

// A document of the person's own that says it is seen as notes is drawn as the ideas are, after any type of its own.
fn shown_kinds(root: &Path, state: &State, kept: &Kept) -> Vec<String> {
    let mut kinds = kinds_of(state, kept);
    let plain = policy::class_unread(state, kept) == policy::DOC;
    if plain && docs::read(root, &kept.file).is_ok_and(|body| front::noted(&body)) {
        kinds.push(policy::IDEAS.to_owned());
    }
    kinds
}

fn kinds_of(state: &State, kept: &Kept) -> Vec<String> {
    match policy::class_unread(state, kept) {
        policy::DOC => kept.kinds.clone().unwrap_or_default(),
        class => vec![class.to_owned()],
    }
}

fn drawable(sheet: &Sheet) -> bool {
    sheet.layout != Layout::Days
        || kinds::declared(&sheet.kind).is_some_and(|one| one.write.mode == Mode::AppendDated)
}

fn only_main(window: &tauri::WebviewWindow) -> Answer<()> {
    match window.label() == "main" {
        true => Ok(()),
        false => Err(Refusal::of("notAllowed")),
    }
}

#[tauri::command(async)]
pub fn plugin_sheet_ways(
    session: tauri::State<'_, Mutex<Session>>,
    sheets: tauri::State<'_, Sheets>,
    approved: tauri::State<'_, Approved>,
) -> Vec<Way> {
    let private = held(&session).paths.private();
    sheets.ways(&approved, &Chosen::read(&private))
}

#[tauri::command(async)]
pub fn plugin_sheet_choose(
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    sheets: tauri::State<'_, Sheets>,
    approved: tauri::State<'_, Approved>,
    kind: String,
    plugin: Option<String>,
) -> Answer<Vec<Way>> {
    only_main(&window)?;
    let private = held(&session).paths.private();
    chose(&private, &sheets, &approved, &kind, plugin)
}

fn chose(
    private: &Path,
    sheets: &Sheets,
    approved: &Approved,
    kind: &str,
    plugin: Option<String>,
) -> Answer<Vec<Way>> {
    let offered: BTreeSet<String> = sheets
        .offers(approved, kind)
        .into_iter()
        .map(|one| one.plugin)
        .collect();
    if offered.is_empty() || plugin.as_ref().is_some_and(|id| !offered.contains(id)) {
        return Err(Refusal::of("notAllowed"));
    }
    let _one = CHOOSING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut chosen = Chosen::read(private);
    chosen.kinds.insert(kind.to_owned(), plugin);
    chosen
        .told
        .entry(kind.to_owned())
        .or_default()
        .extend(offered);
    chosen.write(private)?;
    Ok(sheets.ways(approved, &chosen))
}

#[tauri::command(async)]
pub fn plugin_sheet_told(
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    sheets: tauri::State<'_, Sheets>,
    approved: tauri::State<'_, Approved>,
    kind: String,
) -> Answer<()> {
    only_main(&window)?;
    let private = held(&session).paths.private();
    settled(&private, &sheets, &approved, &kind)
}

fn settled(private: &Path, sheets: &Sheets, approved: &Approved, kind: &str) -> Answer<()> {
    let _one = CHOOSING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut chosen = Chosen::read(private);
    let was = chosen.clone();
    let ways = sheets.ways(approved, &was);
    if let Some(way) = ways.into_iter().find(|one| one.kind == kind) {
        let told = chosen.told.entry(way.kind.clone()).or_default();
        told.extend(way.others);
        told.extend(way.plugin.clone());
        chosen.kinds.entry(way.kind).or_insert(way.plugin);
    }
    if chosen != was {
        chosen.write(private)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn plugin_sheet(
    session: tauri::State<'_, Mutex<Session>>,
    sheets: tauri::State<'_, Sheets>,
    approved: tauri::State<'_, Approved>,
    file: String,
) -> Option<Mounted> {
    let (state, private, root) = {
        let now = held(&session);
        (
            std::sync::Arc::clone(&now.state),
            now.paths.private(),
            now.paths.docs(),
        )
    };
    let kept = state.papers().find(|kept| kept.file == file)?;
    let today = jiff::ZonedDateTime::now().date();
    sheets.for_doc(
        &approved,
        &Chosen::read(&private),
        &root,
        &state,
        kept,
        today,
    )
}

#[cfg(test)]
#[path = "plugin_sheets_test.rs"]
mod tests;
