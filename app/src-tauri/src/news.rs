use std::path::Path;
use std::sync::Mutex;

use tauri::Manager;
use tisty_core::news::{behind, decide, told};
use tisty_core::witness::{self, Fact, channel};

use crate::{HERE, Session, held};

const SEEN: &str = "news-seen";

#[derive(Default)]
pub struct Waiting(Mutex<Vec<String>>);

pub fn raise(app: &tauri::AppHandle, config: &Path, fresh: bool) {
    let seen = std::fs::read_to_string(config.join(SEEN)).ok();
    let versions = decide(fresh, seen.as_deref(), HERE, &told());
    if versions.is_empty() && behind(seen.as_deref(), HERE) {
        mark(config);
    }
    match app.try_state::<Waiting>() {
        Some(waiting) => {
            if let Ok(mut held) = waiting.0.lock() {
                *held = versions;
            }
        }
        None => {
            app.manage(Waiting(Mutex::new(versions)));
        }
    }
}

fn mark(config: &Path) {
    if let Err(why) = tisty_core::store::write_atomic(&config.join(SEEN), HERE.as_bytes()) {
        witness::warn(
            channel::WINDOW,
            "the news told could not be written down",
            &[("why", Fact::Why(why.to_string()))],
        );
    }
}

#[tauri::command]
pub fn news(waiting: tauri::State<'_, Waiting>) -> Vec<String> {
    waiting
        .0
        .lock()
        .map(|held| held.clone())
        .unwrap_or_default()
}

#[tauri::command]
pub fn news_seen(session: tauri::State<'_, Mutex<Session>>, waiting: tauri::State<'_, Waiting>) {
    if let Ok(mut held) = waiting.0.lock() {
        held.clear();
    }
    let config = held(&session).paths.config().to_path_buf();
    mark(&config);
}
