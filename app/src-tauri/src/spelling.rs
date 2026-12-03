//! The page keeps the right-click for its own menu, so the suggestions the browser would offer are asked of the system here.

use serde::Serialize;

use crate::platform::{Current, Spelling};

const GUESSES_SHOWN: usize = 5;
const LONGEST_WORD: usize = 64;

#[derive(Serialize, Default, Debug, PartialEq, Eq)]
pub struct Spelled {
    pub wrong: bool,
    pub guesses: Vec<String>,
}

fn spellable(word: &str) -> Option<String> {
    let word = word.trim();
    let letters = word.chars().count();
    (letters > 0 && letters <= LONGEST_WORD && !word.chars().any(char::is_whitespace))
        .then(|| word.to_owned())
}

#[tauri::command(async)]
pub async fn word_spelled(app: tauri::AppHandle, word: String, tongue: Option<String>) -> Spelled {
    let Some(word) = spellable(&word) else {
        return Spelled::default();
    };
    let mut said = asked_of_system(app, move || Current.spelled(&word, tongue.as_deref()))
        .await
        .unwrap_or_default();
    said.guesses.truncate(GUESSES_SHOWN);
    said
}

#[tauri::command(async)]
pub async fn word_learned(app: tauri::AppHandle, word: String, tongue: Option<String>) -> bool {
    let Some(word) = spellable(&word) else {
        return false;
    };
    asked_of_system(app, move || Current.learned(&word, tongue.as_deref()))
        .await
        .unwrap_or(false)
}

async fn asked_of_system<T: Send + 'static>(
    app: tauri::AppHandle,
    ask: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = std::sync::mpsc::channel();
    Current.run_there(&app, move || {
        let _ = tx.send(ask());
    })?;
    tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(SYSTEM_ANSWERS_WITHIN).ok())
        .await
        .ok()
        .flatten()
}

const SYSTEM_ANSWERS_WITHIN: std::time::Duration = std::time::Duration::from_secs(2);

#[cfg(test)]
#[path = "spelling_test.rs"]
mod tests;
