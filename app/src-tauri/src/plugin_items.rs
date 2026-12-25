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

use crate::plugin_bridge::{Approved, cards, doc_named, doc_reached, lacks, task_reached};
use crate::to_window::ToWindow;
use crate::viewing::{Shown, Views, shown_in};
use crate::{Session, held};

const A_WHILE: Duration = Duration::from_millis(A_WHILE_MS);

type Named = (ItemKind, String);

/// The window of a block of the plugin the call comes from, or none for its other pages.
type At<'a> = Option<&'a str>;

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

/// What each plugin changed of its own entries, only while it is open as it was when it said so: those of the main
/// window together, and those of a block's window by its label.
#[derive(Default)]
pub struct Items(Mutex<BTreeMap<(String, Option<String>), Said>>);

fn spot(record: &Installed, at: At) -> (String, Option<String>) {
    (record.id.clone(), at.map(str::to_owned))
}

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

struct Changed {
    named: Named,
    change: ItemChange,
    in_block: bool,
}

fn judged(
    record: &Installed,
    adds: &Contributes,
    asked: UiSetItems,
    at: At,
) -> Result<Vec<Changed>, Fault> {
    let mut seen = BTreeSet::new();
    let mut all = Vec::new();
    for one in asked.items {
        let named = (one.kind, one.id.as_str().to_owned());
        let marks = one.disabled.0.is_some() || one.active.0.is_some();
        let bar = (one.kind == ItemKind::Bar)
            .then(|| adds.bars.iter().find(|bar| bar.id == named.1))
            .flatten();
        let in_block = bar.is_some_and(|bar| bar.at == Bar::Block);
        let needs: &[&'static str] = match one.kind {
            ItemKind::View => &["ui.views"],
            ItemKind::Bar if in_block => &["ui.bars", "ui.blocks"],
            ItemKind::Bar => &["ui.bars", "ui.commands"],
        };
        if let Some(lacking) = needs.iter().find(|permission| !holds(record, permission)) {
            return Err(lacks::of(record, lacking).into());
        }
        let fits = match one.kind {
            ItemKind::View => {
                let view = adds.views.iter().find(|view| view.id == named.1);
                view.ok_or(Refused::Missing)?;
                !marks
            }
            ItemKind::Bar => {
                let bar = bar.ok_or(Refused::Missing)?;
                let words = bar.command.is_none();
                let only_active = one.hidden.0.is_none()
                    && one.disabled.0.is_none()
                    && matches!(one.count, Change::Keep);
                (one.disabled.0 != Some(true) || bar.reason.is_some())
                    && (!words || only_active)
                    && (!in_block || at.is_some())
            }
        };
        let high = matches!(one.count, Change::Set(count) if count > HIGHEST_COUNT);
        if !fits || high || !seen.insert(named.clone()) {
            return Err(invalid());
        }
        all.push(Changed {
            named,
            change: one,
            in_block,
        });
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
    fn paced(&self, record: &Installed, at: At, now: Instant) -> Result<(), Refused> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let said = all.entry(spot(record, at)).or_default();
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
        changes: &[Changed],
        at: At,
        stopped: &dyn Fn() -> bool,
    ) -> Result<(), Refused> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if stopped() {
            return Err(Refused::Cancelled);
        }
        for one in changes {
            let spot = spot(record, at.filter(|_| one.in_block));
            let said = all.entry(spot).or_default();
            if said.print != record.print {
                said.print.clone_from(&record.print);
                said.now.clear();
            }
            let now = said.now.entry(one.named.clone()).or_default();
            *now = now.with(&one.change);
        }
        Ok(())
    }

    fn forget(&self, id: &str, at: At) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(said) = all.get_mut(&(id.to_owned(), at.map(str::to_owned))) {
            said.now.clear();
        }
    }

    pub fn closed(&self, window: &str) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|(_, at), _| at.as_deref() != Some(window));
    }

    fn standing(&self, approved: &Approved, at: At) -> Vec<Item> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|(id, _), said| {
            approved
                .record(id)
                .is_some_and(|record| said.print.is_empty() || record.print == said.print)
        });
        all.iter()
            .filter(|((_, window), _)| window.as_deref() == at)
            .flat_map(|((plugin, _), said)| {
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
    at: At,
    now: Instant,
    stopped: &dyn Fn() -> bool,
) -> Result<bool, Fault> {
    let asked = read::<UiSetItems>(args)?;
    items.paced(record, at, now)?;
    let manifest = crate::plugin_open::approved_manifest(cache, record).ok_or(Refused::Failed)?;
    let changes = judged(record, &manifest.contributes, asked, at)?;
    items.change(record, &changes, at, stopped)?;
    Ok(changes.iter().any(|one| !one.in_block))
}

fn block_window(app: &tauri::AppHandle, label: &str, plugin: &str) -> bool {
    use tauri::Manager;
    let views = app.state::<Views>();
    matches!(shown_in(&views, label), Ok(Shown::Block(one)) if one.plugin == plugin)
}

pub fn call(
    app: &tauri::AppHandle,
    window: &str,
    record: &Installed,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Fault> {
    use tauri::Manager;
    let at = block_window(app, window, &record.id).then_some(window);
    let cache = held(&app.state::<Mutex<Session>>()).paths.plugins();
    let in_main = set(
        &app.state::<Items>(),
        &cache,
        record,
        args,
        at,
        Instant::now(),
        stopped,
    )?;
    for label in at.into_iter().chain(in_main.then_some("main")) {
        let _ = ToWindow::PluginItems.to(app, label);
    }
    Ok(Value::Null)
}

#[tauri::command]
pub fn plugin_items(
    window: tauri::WebviewWindow,
    items: tauri::State<'_, Items>,
    approved: tauri::State<'_, Approved>,
) -> Vec<Item> {
    items.standing(&approved, beside_main(window.label()))
}

fn beside_main(label: &str) -> At<'_> {
    (label != "main").then_some(label)
}

#[tauri::command]
pub fn plugin_items_forget(
    window: tauri::WebviewWindow,
    items: tauri::State<'_, Items>,
    id: String,
) {
    items.forget(&id, beside_main(window.label()));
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
        Bar::Task => {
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
        Bar::View | Bar::Block => None,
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
