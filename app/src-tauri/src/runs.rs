//! The window's own runs: when this one began, whether the one before it said goodbye, and the
//! last update. Only the window keeps it; assistants' doors are ended by their clients.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;

use tisty_core::bug_report::said;
use tisty_core::witness::{self, Fact, channel};

static KEPT: OnceLock<PathBuf> = OnceLock::new();
static BEGAN: OnceLock<Instant> = OnceLock::new();

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Runs {
    pub version: String,
    pub started: i64,
    pub ended: bool,
    pub updated_from: Option<String>,
    pub updated: Option<i64>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub without_goodbye: bool,
    pub updated_from: Option<String>,
}

pub fn place(paths: &tisty_core::Paths) -> PathBuf {
    paths.private().join("runs.json")
}

pub fn read(at: &std::path::Path) -> Option<Runs> {
    serde_json::from_slice(&std::fs::read(at).ok()?).ok()
}

pub fn kept() -> Option<Runs> {
    read(KEPT.get()?)
}

/// How long this window has been open, once it began.
pub fn up() -> Option<std::time::Duration> {
    BEGAN.get().map(Instant::elapsed)
}

pub fn began(paths: &tisty_core::Paths) {
    let at = place(paths);
    let _ = BEGAN.set(Instant::now());
    let (runs, told) = next(
        read(&at).as_ref(),
        env!("CARGO_PKG_VERSION"),
        jiff::Timestamp::now().as_second(),
    );
    if told.without_goodbye {
        witness::warn(
            channel::WINDOW,
            said::WITHOUT_GOODBYE,
            &[("version", Fact::Id(runs.version.clone()))],
        );
    }
    if let Some(from) = &told.updated_from {
        witness::note(
            channel::UPDATE,
            "Tisty was updated",
            &[
                ("from", Fact::Id(from.clone())),
                ("to", Fact::Id(runs.version.clone())),
            ],
        );
    }
    write(&at, &runs);
    let _ = KEPT.set(at);
}

/// An update ends the run that installs it, so a run of another version is never taken for a fall.
pub fn next(before: Option<&Runs>, version: &str, now: i64) -> (Runs, Told) {
    let mut runs = before.cloned().unwrap_or_default();
    let mut told = Told::default();
    if let Some(before) = before {
        let same = before.version == version;
        told.without_goodbye = !before.ended && same && !before.version.is_empty();
        if !same && !before.version.is_empty() {
            told.updated_from = Some(before.version.clone());
            runs.updated_from = Some(before.version.clone());
            runs.updated = Some(now);
        }
    }
    runs.version = version.to_string();
    runs.started = now;
    runs.ended = false;
    (runs, told)
}

/// The window is leaving on purpose: closed, ended with the session, uninstalled or updated.
pub fn ended() {
    amend(|runs| runs.ended = true);
}

/// What was meant to end it, an update say, did not.
pub fn resumed() {
    amend(|runs| runs.ended = false);
}

fn amend(change: impl FnOnce(&mut Runs)) {
    let Some(at) = KEPT.get() else {
        return;
    };
    if let Some(mut runs) = read(at) {
        change(&mut runs);
        write(at, &runs);
    }
}

fn write(at: &std::path::Path, runs: &Runs) {
    if let Some(dir) = at.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_vec_pretty(runs) {
        let _ = tisty_core::store::write_atomic(at, &text);
        let _ = tisty_core::paths::ours_alone(at);
    }
}

#[cfg(test)]
#[path = "runs_test.rs"]
mod tests;
