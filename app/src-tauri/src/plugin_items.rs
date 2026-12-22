use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use tisty_core::State;
use tisty_plugin::bridge::{Target, holds, reaches};
use tisty_plugin::calls::fault::InvalidData;
use tisty_plugin::calls::items::{
    A_WHILE_MS, HIGHEST_COUNT, ItemChange, ItemKind, MOST_AT_A_TIME, UiSetItems,
};
use tisty_plugin::calls::{Change, Fault, Refused, read};
use tisty_plugin::contributes::{Bar, Contributes};
use tisty_plugin::record::Installed;

use crate::plugin_bridge::{Approved, cards, doc_named, doc_reached, task_reached};
use crate::to_window::ToWindow;
use crate::{Session, held};

const A_WHILE: Duration = Duration::from_millis(A_WHILE_MS);

type Named = (ItemKind, String);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Standing {
    hidden: bool,
    disabled: bool,
    active: bool,
    count: u32,
}

#[derive(Default)]
struct Said {
    print: String,
    now: BTreeMap<Named, Standing>,
    begun: VecDeque<Instant>,
}

/// What each plugin changed of its own entries, only while it is open as it was when it said so.
#[derive(Default)]
pub struct Items(Mutex<BTreeMap<String, Said>>);

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Item {
    plugin: String,
    kind: ItemKind,
    id: String,
    #[serde(flatten)]
    now: Standing,
}

fn invalid() -> Fault {
    let field = "items".to_owned();
    match serde_json::to_value(InvalidData { field }) {
        Ok(data) => Fault::with(Refused::Invalid, data),
        Err(_) => Refused::Invalid.into(),
    }
}

fn judged(
    record: &Installed,
    adds: &Contributes,
    asked: UiSetItems,
) -> Result<Vec<(Named, ItemChange)>, Fault> {
    let mut seen = BTreeSet::new();
    let mut all = Vec::new();
    for one in asked.items {
        let named = (one.kind, one.id.as_str().to_owned());
        let marks = one.disabled.0.is_some() || one.active.0.is_some();
        let needs: &[&str] = match one.kind {
            ItemKind::View => &["ui.views"],
            ItemKind::Bar => &["ui.bars", "ui.commands"],
        };
        if !needs.iter().all(|permission| holds(record, permission)) {
            return Err(Refused::Denied.into());
        }
        let fits = match one.kind {
            ItemKind::View => {
                let view = adds.views.iter().find(|view| view.id == named.1);
                view.ok_or(Refused::Missing)?;
                !marks
            }
            ItemKind::Bar => {
                let bar = adds.bars.iter().find(|bar| bar.id == named.1);
                let reason = &bar.ok_or(Refused::Missing)?.reason;
                one.disabled.0 != Some(true) || reason.is_some()
            }
        };
        let high = matches!(one.count, Change::Set(count) if count > HIGHEST_COUNT);
        if !fits || high || !seen.insert(named.clone()) {
            return Err(invalid());
        }
        all.push((named, one));
    }
    Ok(all)
}

impl Standing {
    fn with(self, change: &ItemChange) -> Self {
        Self {
            hidden: change.hidden.0.unwrap_or(self.hidden),
            disabled: change.disabled.0.unwrap_or(self.disabled),
            active: change.active.0.unwrap_or(self.active),
            count: match change.count {
                Change::Keep => self.count,
                Change::Clear => 0,
                Change::Set(count) => count,
            },
        }
    }
}

impl Items {
    fn paced(&self, record: &Installed, now: Instant) -> Result<(), Refused> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let said = all.entry(record.id.clone()).or_default();
        said.begun
            .retain(|at| now.saturating_duration_since(*at) < A_WHILE);
        if said.begun.len() >= MOST_AT_A_TIME {
            return Err(Refused::Busy);
        }
        said.begun.push_back(now);
        Ok(())
    }

    // Asked with the lock held, a stop that came before `forget` never lets the old page write after it.
    fn change(
        &self,
        record: &Installed,
        changes: &[(Named, ItemChange)],
        stopped: &dyn Fn() -> bool,
    ) -> Result<(), Refused> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if stopped() {
            return Err(Refused::Cancelled);
        }
        let said = all.entry(record.id.clone()).or_default();
        if said.print != record.print {
            said.print.clone_from(&record.print);
            said.now.clear();
        }
        for (named, change) in changes {
            let now = said.now.entry(named.clone()).or_default();
            *now = now.with(change);
        }
        Ok(())
    }

    fn forget(&self, id: &str) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(said) = all.get_mut(id) {
            said.now.clear();
        }
    }

    fn standing(&self, approved: &Approved) -> Vec<Item> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|id, said| {
            approved
                .record(id)
                .is_some_and(|record| said.print.is_empty() || record.print == said.print)
        });
        all.iter()
            .flat_map(|(plugin, said)| {
                said.now.iter().map(|((kind, id), now)| Item {
                    plugin: plugin.clone(),
                    kind: *kind,
                    id: id.clone(),
                    now: *now,
                })
            })
            .filter(|one| one.now != Standing::default())
            .collect()
    }
}

fn set(
    items: &Items,
    cache: &Path,
    record: &Installed,
    args: &Value,
    now: Instant,
    stopped: &dyn Fn() -> bool,
) -> Result<(), Fault> {
    let asked = read::<UiSetItems>(args)?;
    items.paced(record, now)?;
    let manifest = crate::plugin_open::approved_manifest(cache, record).ok_or(Refused::Failed)?;
    let changes = judged(record, &manifest.contributes, asked)?;
    Ok(items.change(record, &changes, stopped)?)
}

pub fn call(
    app: &tauri::AppHandle,
    record: &Installed,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Fault> {
    use tauri::Manager;
    let cache = held(&app.state::<Mutex<Session>>()).paths.plugins();
    set(
        &app.state::<Items>(),
        &cache,
        record,
        args,
        Instant::now(),
        stopped,
    )?;
    let _ = ToWindow::PluginItems.to(app, "main");
    Ok(Value::Null)
}

#[tauri::command]
pub fn plugin_items(
    items: tauri::State<'_, Items>,
    approved: tauri::State<'_, Approved>,
) -> Vec<Item> {
    items.standing(&approved)
}

#[tauri::command]
pub fn plugin_items_forget(items: tauri::State<'_, Items>, id: String) {
    items.forget(&id);
}

/// What a menu opens on, as each plugin that may read it sees it; the others are left out.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Seen {
    locked: bool,
    archived: bool,
    by: BTreeMap<String, Option<String>>,
}

fn seen(state: &State, records: &[Installed], at: Bar, id: &str) -> Option<Seen> {
    let by = |sees: &dyn Fn(&Installed) -> bool, kind: &dyn Fn(&Installed) -> Option<String>| {
        let them = records.iter().filter(|one| sees(one));
        them.map(|one| (one.id.clone(), kind(one))).collect()
    };
    match at {
        Bar::Doc => {
            let kept = doc_named(state, id)?;
            Some(Seen {
                locked: state.shut(kept.id),
                archived: state.held_away(kept),
                by: by(&|one| doc_reached(state, one, kept), &|one| {
                    Some(cards::kind(state, one, kept))
                }),
            })
        }
        Bar::Tasks => {
            let task = state.tasks.get(&id.parse().ok()?)?;
            Some(Seen {
                by: by(&|one| task_reached(one, task), &|_| None),
                ..Seen::default()
            })
        }
        Bar::Folder => {
            let folder = state.folders.get(&id.parse().ok()?)?;
            Some(Seen {
                archived: state.folder_away(folder.id),
                by: by(&|one| cards::folder_reached(state, one, folder.id), &|_| {
                    None
                }),
                ..Seen::default()
            })
        }
        Bar::List => {
            let list = state.lists.get(&id.parse().ok()?)?;
            let named = list.id.to_string();
            let target = Target::Task { list: Some(&named) };
            Some(Seen {
                archived: list.archived,
                by: by(&|one| reaches(one, "tasks.read", target), &|_| None),
                ..Seen::default()
            })
        }
        Bar::View => None,
    }
}

#[tauri::command(async)]
pub fn plugin_sees(
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
    at: Bar,
    id: String,
) -> Seen {
    let state = Arc::clone(&held(&session).state);
    seen(&state, &approved.records(), at, &id).unwrap_or_default()
}

#[cfg(test)]
#[path = "plugin_items_test.rs"]
mod tests;
