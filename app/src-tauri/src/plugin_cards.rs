use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use tisty_core::State;
use tisty_core::api::syncing::agents;
use tisty_core::model::Kept;
use tisty_plugin::cards::{Card, may_show};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;

use crate::answers::agents_sync;
use crate::plugin_agents::named_places::place_named;
use crate::plugin_bridge::{Approved, doc_reached};
use crate::plugin_open::Opened;
use crate::wiring::agents::Homes;
use crate::{Session, held};

#[derive(Default)]
pub struct Cards {
    open: Mutex<Vec<Brought>>,
}

struct Brought {
    plugin: String,
    cards: Vec<Card>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Mounted {
    plugin: String,
    card: String,
    entry: String,
    /// Only the card of an official takes the place of what Tisty itself draws there.
    official: bool,
}

impl Cards {
    pub fn keep<'a>(&self, open: impl Iterator<Item = (&'a Installed, &'a Opened)>) {
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = open
            .filter(|(_, opened)| !opened.contributes.cards.is_empty())
            .map(|(record, opened)| Brought {
                plugin: record.id.clone(),
                cards: opened.contributes.cards.clone(),
            })
            .collect();
    }

    pub fn for_doc(&self, approved: &Approved, state: &State, kept: &Kept) -> Option<Mounted> {
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if open.is_empty() {
            return None;
        }
        let root = root_of(state, kept)?;
        let mut offered = open.iter().filter_map(|one| {
            let card = one.cards.iter().find(|card| card.root == root)?;
            let record = approved.record(&one.plugin)?;
            (may_show(&record) && doc_reached(state, &record, kept)).then(|| Mounted {
                plugin: one.plugin.clone(),
                card: card.id.clone(),
                entry: card.entry.clone(),
                official: record.is_official(),
            })
        });
        let first = offered.next()?;
        match first.official {
            true => Some(first),
            false => offered.find(|one| one.official).or(Some(first)),
        }
    }
}

fn root_of(state: &State, kept: &Kept) -> Option<Root> {
    agents::holds(state, kept).then_some(Root::Agents)
}

#[tauri::command(async)]
pub fn plugin_card(
    session: tauri::State<'_, Mutex<Session>>,
    cards: tauri::State<'_, Cards>,
    approved: tauri::State<'_, Approved>,
    file: String,
) -> Option<Mounted> {
    let state = std::sync::Arc::clone(&held(&session).state);
    let kept = state.papers().find(|kept| kept.file == file)?;
    cards.for_doc(&approved, &state, kept)
}

// A plugin knows each place from a folder it can name, and the window by its whole path.
#[tauri::command(async)]
pub fn plugin_card_place(at: String, among: Vec<String>) -> Option<String> {
    place_told(&agents_sync::homes().ok()?, &at, among)
}

fn place_told(homes: &Homes, at: &str, among: Vec<String>) -> Option<String> {
    among.into_iter().find(|one| place_named(homes, one) == at)
}

#[cfg(test)]
#[path = "plugin_cards_test.rs"]
mod tests;
