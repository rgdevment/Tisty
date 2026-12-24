use std::io::ErrorKind;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use tisty_core::config::Config;
use tisty_plugin::approved::off_mark;
use tisty_plugin::directory::Directory;
use tisty_plugin::health::{Failed, Fault, HEALTH, Marks, Ward};
use tisty_plugin::record::{Installed, TURNED_OFF};

use crate::plugin_bridge::Approved;
use crate::plugin_frame::Live;
use crate::viewing::plugin_setup::{self, Changed};
use crate::{Answer, Refusal, Session, held};

// What the window does next: keep the plugin, stop its frames, or open them again from the installer's copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Told {
    Again,
    Stopped,
    Restored,
}

impl Told {
    fn said(self) -> &'static str {
        match self {
            Self::Again => "again",
            Self::Stopped => "stopped",
            Self::Restored => "restored",
        }
    }
}

#[derive(Default)]
pub struct Warding(Mutex<Ward>);

// The marks are read, changed and written whole, from more than one thread.
static MARKING: Mutex<()> = Mutex::new(());

pub fn marks(cache: &Path) -> Marks {
    std::fs::read(cache.join(HEALTH))
        .map(|bytes| Marks::read(&bytes))
        .unwrap_or_default()
}

fn changed(cache: &Path, change: impl FnOnce(&mut Marks) -> bool) -> std::io::Result<bool> {
    let _alone = MARKING.lock().unwrap_or_else(PoisonError::into_inner);
    let said = match std::fs::read(cache.join(HEALTH)) {
        Ok(bytes) => serde_json::from_slice(&bytes).ok(),
        Err(why) if why.kind() == ErrorKind::NotFound => Some(Marks::default()),
        Err(why) => return Err(why),
    };
    // Marks that no longer read hide every guide from the agents, so they are written anew even with nothing to change.
    let broken = said.is_none();
    let mut all = said.unwrap_or_default();
    let changed = change(&mut all);
    if changed || broken {
        kept(cache, &all)?;
    }
    Ok(changed)
}

fn marked(cache: &Path, id: &str, fault: Fault) -> std::io::Result<()> {
    changed(cache, |all| {
        all.stop(id, fault);
        true
    })
    .map(|_| ())
}

/// Whether an official waits for the person's answer, kept for the agents, who see no installer to work it out from.
pub fn paused(cache: &Path, id: &str, waits: bool) -> std::io::Result<bool> {
    changed(cache, |all| all.pause(id, waits))
}

/// Taken away by the person, it leaves no mark of any kind.
pub fn unmarked(cache: &Path, id: &str) -> std::io::Result<bool> {
    no_longer_off(cache, id)?;
    changed(cache, |all| all.forget(id))
}

/// The installed ones this directory pauses now, already marked: none of them opens again until the person says so.
pub fn withdrawn(
    cache: &Path,
    installed: Vec<Installed>,
    directory: &Directory,
) -> std::io::Result<Vec<Installed>> {
    let mut paused = installed;
    changed(cache, |all| {
        paused.retain(|record| all.withdraw(record, directory));
        !paused.is_empty()
    })?;
    Ok(paused)
}

fn kept(cache: &Path, all: &Marks) -> std::io::Result<()> {
    std::fs::create_dir_all(cache)?;
    let written = cache.join(format!(".{HEALTH}.incoming"));
    std::fs::write(&written, all.written())?;
    std::fs::rename(written, cache.join(HEALTH))
}

fn no_longer_off(cache: &Path, id: &str) -> std::io::Result<()> {
    let Some(mark) = off_mark(cache, id) else {
        return Ok(());
    };
    match std::fs::remove_file(mark) {
        Err(why) if why.kind() != ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

// Turned on again by the person: its mark goes, so the next list opens it. Nothing written when it had none.
pub fn cleared(cache: &Path, id: &str) -> std::io::Result<bool> {
    no_longer_off(cache, id)?;
    changed(cache, |all| all.turn_on(id))
}

// Turned on again by the person: its count starts from no failures, and an official may come back from the installer once more.
pub fn forgotten(warding: &Warding, id: &str) {
    warding
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .forget(id);
}

// A stopped plugin leaves the bridge and the frames at once, and stays out until the person turns it on again.
pub fn told(
    warding: &Warding,
    cache: &Path,
    approved: &Approved,
    live: Option<&Live>,
    id: &str,
    fault: Fault,
) -> Told {
    let failed = {
        let mut ward = warding.0.lock().unwrap_or_else(PoisonError::into_inner);
        let failed = ward.failed(id);
        // Turned on again later, it starts from no failures, like a plugin never stopped.
        if failed == Failed::Stopped {
            ward.forget(id);
        }
        failed
    };
    match failed {
        Failed::Again => Told::Again,
        Failed::BundledBack => Told::Restored,
        Failed::Stopped => {
            // Marked first: a write refused by the close asks who stopped it. Unwritten, it is still stopped for as long
            // as Tisty runs: the bridge and the frames let it go below.
            let _ = marked(cache, id, fault);
            approved.close(id);
            if let Some(live) = live {
                live.close(id);
            }
            Told::Stopped
        }
    }
}

// A window that missed the stop still counts what its old frame does: it is told to let it go.
fn not_open(cache: &Path, id: &str) -> Result<Told, String> {
    match crate::plugin_open::record_now(cache, id) {
        Some(_) => Err("denied".to_owned()),
        None => Ok(Told::Stopped),
    }
}

#[tauri::command]
pub fn plugin_failed(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
    warding: tauri::State<'_, Warding>,
    id: String,
    fault: String,
) -> Result<&'static str, String> {
    use tauri::Manager;
    let fault = Fault::named(&fault).ok_or_else(|| "invalid".to_owned())?;
    let cache = held(&session).paths.plugins();
    if approved.record(&id).is_none() {
        return not_open(&cache, &id).map(Told::said);
    }
    let live = app.try_state::<Live>();
    let now = told(&warding, &cache, &approved, live.as_deref(), &id, fault);
    match now {
        Told::Stopped => plugin_setup::tell_stopped(&app, &id),
        // Put back, it stays open: a window that answers well keeps its frame, and what it has not saved.
        Told::Restored => plugin_setup::tell(&app, window.label(), Changed::of(&id)),
        Told::Again => {}
    }
    Ok(now.said())
}

pub fn marked_off(cache: &Path, id: &str) -> std::io::Result<()> {
    let mark = off_mark(cache, id).ok_or(ErrorKind::InvalidInput)?;
    std::fs::create_dir_all(cache.join(TURNED_OFF))?;
    std::fs::write(mark, b"")
}

/// The person turns one off: it leaves the bridge and the frames now, and no start opens it until it is turned on.
pub fn turned_off(
    cache: &Path,
    approved: &Approved,
    live: Option<&Live>,
    id: &str,
) -> std::io::Result<()> {
    marked_off(cache, id)?;
    approved.close(id);
    if let Some(live) = live {
        live.close(id);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn plugin_turn_off(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
    id: String,
) -> Answer<()> {
    use tauri::Manager;
    plugin_setup::main_or_its_own(&window, &id)?;
    // Held throughout, so a list being opened meanwhile never brings it back.
    let now = held(&session);
    let cache = now.paths.plugins();
    tisty_plugin::approved::record(&cache, &id).ok_or_else(|| Refusal::of("gone"))?;
    let live = app.try_state::<Live>();
    turned_off(&cache, &approved, live.as_deref(), &id).map_err(|_| Refusal::of("unwritable"))?;
    drop(now);
    plugin_setup::tell_stopped(&app, &id);
    Ok(())
}

/// Out of the list of Settings, or back in it: it turns nothing on or off.
#[tauri::command(async)]
pub fn plugin_hide(
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    on: bool,
) -> Answer<()> {
    plugin_setup::main_or_its_own(&window, &id)?;
    let mut now = held(&session);
    let cache = now.paths.plugins();
    let record = tisty_plugin::approved::record(&cache, &id).ok_or_else(|| Refusal::of("gone"))?;
    // Any other is removed instead: out of the list, nobody would remember it is still here.
    if on && !record.is_official() {
        return Err(Refusal::of("invalid"));
    }
    now.keep(|config| hide(config, &id, on))
}

pub fn hidden(config: &Config, id: &str) -> bool {
    let all = config.plugins_hidden.as_deref().unwrap_or_default();
    all.iter().any(|one| one == id)
}

fn hide(config: &mut Config, id: &str, on: bool) {
    let mut all = config.plugins_hidden.take().unwrap_or_default();
    all.retain(|one| one != id);
    if on {
        all.push(id.to_owned());
    }
    config.plugins_hidden = (!all.is_empty()).then_some(all);
}

// The person turns on again a plugin Tisty stopped or paused, or one they turned off: it starts from no failures and opens at the next list.
#[tauri::command]
pub fn plugin_turn_on(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    warding: tauri::State<'_, Warding>,
    id: String,
) -> Answer<()> {
    plugin_setup::main_or_its_own(&window, &id)?;
    let mut now = held(&session);
    let cache = now.paths.plugins();
    cleared(&cache, &id).map_err(|_| Refusal::of("unwritable"))?;
    if hidden(&now.config, &id) {
        now.keep(|config| hide(config, &id, false))?;
    }
    drop(now);
    forgotten(&warding, &id);
    plugin_setup::tell(&app, window.label(), Changed::of(&id));
    Ok(())
}

// Turned off with the community or removed, it is none of these: what it had not written goes with it, as the person asked.
fn stopped_by_tisty(cache: &Path, approved: &Approved, id: &str) -> bool {
    tisty_plugin::approved::record(cache, id)
        .is_some_and(|record| marks(cache).keeps_out(&record) || approved.fell(id))
}

#[tauri::command]
pub fn plugin_stopped_by_tisty(
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
    id: String,
) -> Answer<bool> {
    plugin_setup::main_or_its_blocks(&window, &id)?;
    let cache = held(&session).paths.plugins();
    Ok(stopped_by_tisty(&cache, &approved, &id))
}

// Only an event or a command answered in time says a plugin works; a ping answered says only that it is there.
#[tauri::command]
pub fn plugin_worked(warding: tauri::State<'_, Warding>, id: String) {
    warding
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .worked(&id);
}

#[cfg(test)]
#[path = "plugin_health_test.rs"]
mod tests;
