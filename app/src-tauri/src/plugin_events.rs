use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use tisty_core::event::{Layer, Written};
use tisty_core::model::ListId;
use tisty_core::{State, TaskId};
use tisty_plugin::bridge::{Target, holds, reaches};
use tisty_plugin::calls::Partly;
use tisty_plugin::calls::changes::{Became, MOST_CHANGES, TaskChange};
use tisty_plugin::record::Installed;

use crate::Session;
use crate::plugin_bridge::{Approved, Refused, caught_up};
use crate::to_window::{Saved, ToWindow};

const READS: &str = "tasks.read";

const LAYERS: [Layer; 2] = [Layer::Tasks, Layer::Docs];

const fn bit(layer: Layer) -> u8 {
    match layer {
        Layer::Tasks => 1,
        Layer::Docs => 2,
    }
}

// Zero until a plugin hears a kind the core writes, so the watch does nothing more for plugins until then.
#[derive(Default)]
pub struct Hearing(AtomicU8);

impl Hearing {
    pub fn set(&self, kinds: &[String]) {
        let wanted = LAYERS
            .iter()
            .filter(|layer| kinds.iter().any(|kind| kind == layer.name()))
            .fold(0, |all, layer| all | bit(*layer));
        self.0.store(wanted, Ordering::Release);
    }

    pub fn any(&self) -> bool {
        self.0.load(Ordering::Acquire) != 0
    }

    pub fn heard(&self, written: &BTreeSet<Layer>) -> Vec<&'static str> {
        let wanted = self.0.load(Ordering::Acquire);
        written
            .iter()
            .filter(|layer| wanted & bit(**layer) != 0)
            .map(|layer| layer.name())
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stood {
    open: bool,
    folded: bool,
    list: Option<ListId>,
}

pub type Stands = HashMap<TaskId, Stood>;

pub fn stands(state: &State) -> Stands {
    state
        .tasks
        .values()
        .map(|task| {
            let stood = Stood {
                open: task.is_open(),
                folded: task.folded(),
                list: task.list,
            };
            (task.id, stood)
        })
        .collect()
}

fn became(was: Option<&Stood>, is: Option<&Stood>) -> Option<Became> {
    match (was, is) {
        (None, None) => None,
        (None, Some(_)) => Some(Became::Created),
        (Some(_), None) => Some(Became::Removed),
        (Some(was), Some(is)) => Some(match (was.open, is.open) {
            (true, false) => Became::Closed,
            (false, true) => Became::Reopened,
            _ => Became::Changed,
        }),
    }
}

fn reached(record: &Installed, stood: &Stood) -> bool {
    let list = stood.list.map(|one| one.to_string());
    let list = list.as_deref();
    !stood.folded && reaches(record, READS, Target::Task { list })
}

pub fn told(
    record: &Installed,
    written: &Written,
    before: &Stands,
    now: &Stands,
) -> Option<Partly<TaskChange>> {
    let unsaid = Partly {
        items: Vec::new(),
        more: true,
    };
    if !holds(record, READS) || written.unnamed {
        return Some(unsaid);
    }
    let within =
        |all: &Stands, id: &TaskId| all.get(id).filter(|one| reached(record, one)).copied();
    let items: Vec<TaskChange> = written
        .tasks
        .iter()
        .filter_map(|id| {
            let change = became(within(before, id).as_ref(), within(now, id).as_ref())?;
            Some(TaskChange {
                id: id.to_string(),
                change,
            })
        })
        .take(MOST_CHANGES + 1)
        .collect();
    match items.len() {
        0 => None,
        many if many > MOST_CHANGES => Some(unsaid),
        _ => Some(Partly { items, more: false }),
    }
}

pub fn wanted(app: &tauri::AppHandle) -> bool {
    use tauri::Manager;
    app.try_state::<Hearing>()
        .is_some_and(|hearing| hearing.any())
}

/// What is said of a save, if any plugin hears it, once the session they read from holds it too.
pub(crate) fn news(
    session: &Mutex<Session>,
    (hearing, approved): (&Hearing, &Approved),
    written: &Written,
    before: &Stands,
    state: &State,
) -> Result<Option<Saved>, Refused> {
    let kinds = hearing.heard(&written.layers);
    if kinds.is_empty() {
        return Ok(None);
    }
    caught_up(session)?;
    let mut saved = Saved {
        kinds,
        ..Saved::default()
    };
    if saved.kinds.contains(&Layer::Tasks.name()) {
        let now = stands(state);
        saved.tasks = approved
            .hearing(Layer::Tasks.name())
            .iter()
            .filter_map(|record| Some((record.id.clone(), told(record, written, before, &now)?)))
            .collect();
    }
    Ok(Some(saved))
}

/// Whether it was told, or had nothing to tell: what could not be read yet is told with the next save or round.
pub fn tell(app: &tauri::AppHandle, written: &Written, before: &Stands, state: &State) -> bool {
    use tauri::Manager;
    let (Some(session), Some(hearing), Some(approved)) = (
        app.try_state::<Mutex<Session>>(),
        app.try_state::<Hearing>(),
        app.try_state::<Approved>(),
    ) else {
        return true;
    };
    match news(&session, (&hearing, &approved), written, before, state) {
        Ok(Some(saved)) => {
            let _ = ToWindow::Saved(saved).everywhere(app);
            true
        }
        said => said.is_ok(),
    }
}

#[tauri::command]
pub fn plugins_hear(kinds: Vec<String>, hearing: tauri::State<'_, Hearing>) {
    hearing.set(&kinds);
}

#[cfg(test)]
#[path = "plugin_events_test.rs"]
mod tests;
