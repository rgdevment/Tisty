use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tisty_plugin::bridge::holds;
use tisty_plugin::calls::{ROUNDS_A_DAY, ROUNDS_APART_MS};

use crate::plugin_bridge::Approved;

pub const PERMISSION: &str = "sync.round";
const EVERY: Duration = Duration::from_millis(ROUNDS_APART_MS);
const DAY: u64 = 24 * 60 * 60;

#[derive(Default)]
struct Spent {
    last: Option<Instant>,
    day: u64,
    rounds: u32,
}

#[derive(Default)]
pub struct Rounds(Mutex<HashMap<String, Spent>>);

impl Rounds {
    fn take(&self, id: &str, now: Instant, day: u64) -> Result<(), &'static str> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let spent = all.entry(id.to_owned()).or_default();
        if spent
            .last
            .is_some_and(|last| now.saturating_duration_since(last) < EVERY)
        {
            return Err("busy");
        }
        if spent.day != day {
            (spent.day, spent.rounds) = (day, 0);
        }
        if spent.rounds >= ROUNDS_A_DAY {
            return Err("full");
        }
        spent.last = Some(now);
        spent.rounds += 1;
        Ok(())
    }

    fn give_back(&self, id: &str, day: u64) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(spent) = all.get_mut(id).filter(|spent| spent.day == day) {
            spent.rounds = spent.rounds.saturating_sub(1);
        }
    }
}

fn today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() / DAY)
}

fn may(approved: &Approved, id: &str) -> Result<(), &'static str> {
    match approved.record(id) {
        Some(record) if holds(&record, PERMISSION) => Ok(()),
        _ => Err("stopped"),
    }
}

#[tauri::command]
pub fn plugin_round(
    id: String,
    approved: tauri::State<'_, Approved>,
    rounds: tauri::State<'_, Rounds>,
) -> Result<(), &'static str> {
    may(&approved, &id)?;
    rounds.take(&id, Instant::now(), today())
}

#[tauri::command]
pub fn plugin_round_held(id: String, rounds: tauri::State<'_, Rounds>) {
    rounds.give_back(&id, today());
}

#[cfg(test)]
#[path = "plugin_rounds_test.rs"]
mod tests;
