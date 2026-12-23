use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tisty_core::State;
use tisty_core::api::syncing::agents;
use tisty_core::model::Kept;
use tisty_plugin::bridge::holds;
use tisty_plugin::calls::trees::{MOST_IN_A_SECOND, TreeRow, TreeShow, fits};
use tisty_plugin::calls::{Fault, Refused};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;
use tisty_plugin::trees::PERMISSION;

use crate::plugin_bridge::{Approved, cards, doc_named, doc_reached};
use crate::to_window::ToWindow;
use crate::{Session, held};

const FILE: &str = "addon-trees.json";
const A_SECOND: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Shown {
    root: Root,
    rows: Vec<TreeRow>,
    /// What each document said when the plugin told how it stood.
    marks: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Said {
    print: String,
    trees: BTreeMap<String, Shown>,
}

/// The last tree each plugin said, kept on this computer alone and drawn before the plugin says another.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
struct Shelf(BTreeMap<String, Said>);

impl Shelf {
    fn read(private: &Path) -> Self {
        std::fs::read(private.join(FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn write(&self, private: &Path) -> tisty_core::Result<()> {
        std::fs::create_dir_all(private)?;
        let bytes = serde_json::to_vec(self)?;
        tisty_core::store::write_atomic(&private.join(FILE), &bytes)
    }
}

#[derive(Default)]
pub struct Trees {
    begun: Mutex<BTreeMap<String, VecDeque<Instant>>>,
}

static WRITING: Mutex<()> = Mutex::new(());

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Standing {
    plugin: String,
    tree: String,
    root: Root,
    rows: Vec<TreeRow>,
    /// The documents that say something else than when the plugin told how they stood.
    unsure: Vec<String>,
}

fn mark(kept: &Kept) -> String {
    let wrote = kept.wrote.map(|at| at.to_string());
    kept.print.clone().or(wrote).unwrap_or_default()
}

struct Sight<'a> {
    state: &'a State,
    record: &'a Installed,
    root: Root,
}

impl Sight<'_> {
    fn doc(&self, id: &str) -> Option<&Kept> {
        doc_named(self.state, id).filter(|kept| {
            let Root::Agents = self.root;
            kept.page_of.is_none()
                && !self.state.held_away(kept)
                && agents::holds(self.state, kept)
                && doc_reached(self.state, self.record, kept)
        })
    }

    fn folder(&self, id: &str) -> bool {
        let Some(folder) = id.parse().ok().and_then(|id| self.state.folders.get(&id)) else {
            return false;
        };
        let Root::Agents = self.root;
        folder.parent.is_some()
            && agents::holds_folder(self.state, folder.id)
            && cards::folder_reached(self.state, self.record, folder.id)
    }

    fn within(&self, rows: Vec<TreeRow>) -> Vec<TreeRow> {
        rows.into_iter()
            .filter_map(|row| match row {
                TreeRow::Doc { ref doc, .. } => self.doc(doc).is_some().then_some(row),
                TreeRow::Folder { folder, rows } => self.folder(&folder).then(|| TreeRow::Folder {
                    folder,
                    rows: self.within(rows),
                }),
                TreeRow::Section { section, add, rows } => Some(TreeRow::Section {
                    section,
                    add,
                    rows: self.within(rows),
                }),
                TreeRow::Name { name, rows } => Some(TreeRow::Name {
                    name,
                    rows: self.within(rows),
                }),
                TreeRow::Tisty { .. } => Some(row),
            })
            .collect()
    }

    fn marks(&self, rows: &[TreeRow]) -> BTreeMap<String, String> {
        stated(rows)
            .into_iter()
            .filter_map(|id| Some((id.to_owned(), mark(self.doc(id)?))))
            .collect()
    }
}

fn stated(rows: &[TreeRow]) -> Vec<&str> {
    rows.iter()
        .flat_map(|row| match row {
            TreeRow::Doc {
                doc,
                state: Some(_),
                ..
            } => vec![doc.as_str()],
            row => stated(row.rows()),
        })
        .collect()
}

impl Trees {
    fn paced(&self, id: &str, now: Instant) -> Result<(), Refused> {
        let mut all = self.begun.lock().unwrap_or_else(PoisonError::into_inner);
        let begun = all.entry(id.to_owned()).or_default();
        begun.retain(|at| now.saturating_duration_since(*at) < A_SECOND);
        if begun.len() >= MOST_IN_A_SECOND {
            return Err(Refused::Busy);
        }
        begun.push_back(now);
        Ok(())
    }
}

// Asked with the lock held, a stop that came before a plugin was forgotten never lets its page write after it.
fn keep(
    private: &Path,
    record: &Installed,
    tree: &str,
    shown: Shown,
    stopped: &dyn Fn() -> bool,
) -> Result<bool, Refused> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    if stopped() {
        return Err(Refused::Cancelled);
    }
    let mut shelf = Shelf::read(private);
    let said = shelf.0.entry(record.id.clone()).or_default();
    if said.print != record.print {
        said.print.clone_from(&record.print);
        said.trees.clear();
    }
    if said.trees.get(tree) == Some(&shown) {
        return Ok(false);
    }
    said.trees.insert(tree.to_owned(), shown);
    shelf.write(private).map_err(|_| Refused::Failed)?;
    Ok(true)
}

/// What a plugin no longer open, or open with another package, left behind is gone from the disk too.
pub fn forget_all_but<'a>(private: &Path, open: impl Iterator<Item = &'a Installed>) {
    let kept: BTreeMap<&str, &str> = open
        .filter(|record| holds(record, PERMISSION))
        .map(|record| (record.id.as_str(), record.print.as_str()))
        .collect();
    only(private, |id, said| {
        kept.get(id) == Some(&said.print.as_str())
    });
}

fn standing(private: &Path, approved: &Approved, state: &State) -> Vec<Standing> {
    let mut said: Vec<(Installed, Said)> = Shelf::read(private)
        .0
        .into_iter()
        .filter_map(|(id, said)| {
            let record = approved.record(&id)?;
            (record.print == said.print && holds(&record, PERMISSION)).then_some((record, said))
        })
        .collect();
    said.sort_by_key(|(record, _)| !record.is_official());
    let mut held = BTreeSet::new();
    said.into_iter()
        .flat_map(|(record, said)| {
            let one = |(tree, shown)| (record.clone(), tree, shown);
            said.trees.into_iter().map(one).collect::<Vec<_>>()
        })
        .filter(|(_, _, shown): &(_, _, Shown)| held.insert(shown.root))
        .map(|(record, tree, shown)| {
            let sight = Sight {
                state,
                record: &record,
                root: shown.root,
            };
            let rows = sight.within(shown.rows);
            let now = sight.marks(&rows);
            let unsure = now
                .into_iter()
                .filter(|(id, now)| shown.marks.get(id) != Some(now))
                .map(|(id, _)| id)
                .collect();
            Standing {
                plugin: record.id,
                tree,
                root: shown.root,
                rows,
                unsure,
            }
        })
        .collect()
}

fn only(private: &Path, keeps: impl Fn(&str, &Said) -> bool) {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut shelf = Shelf::read(private);
    let before = shelf.0.len();
    shelf.0.retain(|id, said| keeps(id, said));
    if shelf.0.len() != before {
        let _ = shelf.write(private);
    }
}

pub fn forget(private: &Path, id: &str) {
    only(private, |one, _| one != id);
}

struct Here<'a> {
    cache: &'a Path,
    private: &'a Path,
    state: &'a State,
}

fn show(
    trees: &Trees,
    here: &Here<'_>,
    record: &Installed,
    args: &Value,
    now: Instant,
    stopped: &dyn Fn() -> bool,
) -> Result<bool, Fault> {
    trees.paced(&record.id, now)?;
    let asked = TreeShow::read(args)?;
    let manifest =
        crate::plugin_open::approved_manifest(here.cache, record).ok_or(Refused::Failed)?;
    let mut all = manifest.contributes.trees.iter();
    let tree = all
        .find(|one| one.id == asked.tree.as_str())
        .ok_or(Refused::Missing)?;
    fits(tree, &asked.rows)?;
    let sight = Sight {
        state: here.state,
        record,
        root: tree.root,
    };
    let rows = sight.within(asked.rows);
    let shown = Shown {
        root: tree.root,
        marks: sight.marks(&rows),
        rows,
    };
    Ok(keep(here.private, record, &tree.id, shown, stopped)?)
}

pub fn call(
    app: &tauri::AppHandle,
    record: &Installed,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Fault> {
    use tauri::Manager;
    let (state, paths) = {
        let session = app.state::<Mutex<Session>>();
        let now = held(&session);
        (Arc::clone(&now.state), now.paths.clone())
    };
    let here = Here {
        cache: &paths.plugins(),
        private: &paths.private(),
        state: &state,
    };
    let trees = app.state::<Trees>();
    if show(&trees, &here, record, args, Instant::now(), stopped)? {
        let _ = ToWindow::PluginTrees.to(app, "main");
    }
    Ok(Value::Null)
}

#[tauri::command(async)]
pub fn plugin_trees(
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
) -> Vec<Standing> {
    let (state, private) = {
        let now = held(&session);
        (Arc::clone(&now.state), now.paths.private())
    };
    standing(&private, &approved, &state)
}

#[cfg(test)]
#[path = "plugin_trees_test.rs"]
mod tests;
