use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::{Map, Value};
use tisty_core::State;
use tisty_plugin::bridge::holds;
use tisty_plugin::record::Installed;
use tisty_plugin::settings::{Chosen, FOLDER, PERMISSION, Setting};

use crate::plugin_bridge::{Refused, lacks};
use crate::to_window::ToWindow;
use crate::viewing::plugin_setup;
use crate::{Answer, Refusal, Session, held};

static WRITING: Mutex<()> = Mutex::new(());

pub fn file(private: &Path, id: &str) -> PathBuf {
    private.join(FOLDER).join(format!("{id}.json"))
}

pub fn forget(private: &Path, id: &str) -> std::io::Result<()> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    match std::fs::remove_file(file(private, id)) {
        Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

fn chosen(private: &Path, id: &str) -> Chosen {
    std::fs::read(file(private, id))
        .map(|bytes| Chosen::read(&bytes))
        .unwrap_or_default()
}

fn kept(at: &Path, chosen: &Chosen) -> std::io::Result<()> {
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let incoming = at.with_extension("json.incoming");
    std::fs::write(&incoming, chosen.written())?;
    std::fs::rename(incoming, at)
}

pub fn folders_of(state: &State) -> Vec<String> {
    state
        .folders
        .iter()
        .filter(|(_, folder)| !folder.archived)
        .map(|(id, _)| id.to_string())
        .collect()
}

pub fn held_for(
    private: &Path,
    id: &str,
    settings: &[Setting],
    folders: &[String],
) -> Map<String, Value> {
    chosen(private, id).held(settings, &|one| folders.iter().any(|known| known == one))
}

pub fn set(
    private: &Path,
    id: &str,
    settings: &[Setting],
    folders: &[String],
    setting: &str,
    value: Value,
) -> Answer<Map<String, Value>> {
    let known = |one: &str| folders.iter().any(|folder| folder == one);
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut now = chosen(private, id);
    if !now.set(settings, setting, value, &known) {
        return Err(Refusal::of("pluginSettingInvalid"));
    }
    kept(&file(private, id), &now).map_err(|_| Refusal::of("internal"))?;
    Ok(now.held(settings, &known))
}

pub fn asked(record: &Installed) -> Result<(), Refused> {
    holds(record, PERMISSION)
        .then_some(())
        .ok_or_else(|| lacks::of(record, PERMISSION))
}

fn schema_of(session: &Session, record: &Installed) -> Answer<Vec<Setting>> {
    crate::plugin_open::approved_manifest(&session.paths.plugins(), record)
        .map(|manifest| manifest.contributes.settings)
        .ok_or_else(|| Refusal::of("gone"))
}

fn installed(cache: &Path, id: &str) -> Answer<Installed> {
    tisty_plugin::approved::record(cache, id)
        .filter(|record| holds(record, PERMISSION))
        .ok_or_else(|| Refusal::of("notAllowed"))
}

#[tauri::command(async)]
pub fn plugin_settings(
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Map<String, Value>> {
    plugin_setup::main_or_its_own(&window, &id)?;
    let session = held(&session);
    let record = installed(&session.paths.plugins(), &id)?;
    let settings = schema_of(&session, &record)?;
    let folders = folders_of(&session.state);
    Ok(held_for(&session.paths.private(), &id, &settings, &folders))
}

#[tauri::command(async)]
pub fn plugin_setting_set(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    setting: String,
    value: Value,
) -> Answer<Map<String, Value>> {
    plugin_setup::main_or_its_own(&window, &id)?;
    let now = {
        let session = held(&session);
        let record = installed(&session.paths.plugins(), &id)?;
        let settings = schema_of(&session, &record)?;
        let folders = folders_of(&session.state);
        set(
            &session.paths.private(),
            &id,
            &settings,
            &folders,
            &setting,
            value,
        )?
    };
    let _ = ToWindow::PluginSettings(id).everywhere(&app);
    Ok(now)
}

#[cfg(test)]
#[path = "plugin_settings_test.rs"]
mod tests;
