use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::{Map, Value};
use tisty_core::State;
use tisty_core::witness::{self, Fact, channel};
use tisty_plugin::bridge::{Target, holds, reaches};
use tisty_plugin::record::Installed;
use tisty_plugin::settings::{Chosen, FOLDER, Here, Kind, PERMISSION, Setting, secret_fits};
use zeroize::Zeroizing;

use crate::plugin_bridge::{Refused, lacks};
use crate::to_window::ToWindow;
use crate::viewing::plugin_setup;
use crate::{Answer, Refusal, Session, held};

static WRITING: Mutex<()> = Mutex::new(());

pub fn file(private: &Path, id: &str) -> PathBuf {
    private.join(FOLDER).join(format!("{id}.json"))
}

/// What the person chose for a plugin, and what they gave it to send, which goes first: it is what must not stay behind.
pub fn forget(private: &Path, id: &str) -> std::io::Result<()> {
    crate::plugin_secrets::forget(private, id)?;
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

/// What a setting of one plugin may name now.
#[derive(Debug, Clone, Default)]
pub struct Named {
    pub folders: Vec<String>,
    pub lists: Vec<String>,
}

impl Named {
    pub fn of(state: &State, record: &Installed) -> Self {
        Self {
            folders: folders_of(state),
            lists: lists_of(state, record),
        }
    }

    fn told<T>(&self, private: &Path, id: &str, tell: impl FnOnce(&Here<'_>) -> T) -> T {
        let saved = crate::plugin_secrets::saved(private, id);
        tell(&Here {
            folders: &|one| self.folders.iter().any(|known| known == one),
            lists: &|one| self.lists.iter().any(|known| known == one),
            saved: &|setting, host| saved.get(setting).is_some_and(|given| given == host),
        })
    }
}

fn folders_of(state: &State) -> Vec<String> {
    state
        .folders
        .iter()
        .filter(|(_, folder)| !folder.archived)
        .map(|(id, _)| id.to_string())
        .collect()
}

// The ones the plugin reads or writes tasks in, and none it could do nothing with.
fn lists_of(state: &State, record: &Installed) -> Vec<String> {
    let reached = |list: &str| {
        ["tasks.read", "tasks.write"]
            .iter()
            .any(|permission| reaches(record, permission, Target::Task { list: Some(list) }))
    };
    state
        .lists
        .iter()
        .filter(|(_, list)| !list.archived)
        .map(|(id, _)| id.to_string())
        .filter(|id| reached(id))
        .collect()
}

pub fn held_for(
    private: &Path,
    id: &str,
    settings: &[Setting],
    named: &Named,
) -> Map<String, Value> {
    named.told(private, id, |here| chosen(private, id).held(settings, here))
}

pub fn set(
    private: &Path,
    id: &str,
    settings: &[Setting],
    named: &Named,
    setting: &str,
    value: Value,
) -> Answer<Map<String, Value>> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut now = chosen(private, id);
    if !named.told(private, id, |here| now.set(settings, setting, value, here)) {
        return Err(Refusal::of("pluginSettingInvalid"));
    }
    kept(&file(private, id), &now).map_err(|_| Refusal::of("internal"))?;
    Ok(named.told(private, id, |here| now.held(settings, here)))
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
    let (private, settings, named) = {
        let session = held(&session);
        let record = installed(&session.paths.plugins(), &id)?;
        let settings = schema_of(&session, &record)?;
        let named = Named::of(&session.state, &record);
        (session.paths.private(), settings, named)
    };
    // One that could not be let go now is still never sent: it is told only for the host it was given for.
    let _ = crate::plugin_secrets::keep_declared(&private, &id, &settings);
    Ok(held_for(&private, &id, &settings, &named))
}

/// The lists a setting of that plugin may name, by their ids.
#[tauri::command(async)]
pub fn plugin_setting_lists(
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Vec<String>> {
    plugin_setup::main_or_its_own(&window, &id)?;
    let session = held(&session);
    let record = installed(&session.paths.plugins(), &id)?;
    Ok(lists_of(&session.state, &record))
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
        let named = Named::of(&session.state, &record);
        set(
            &session.paths.private(),
            &id,
            &settings,
            &named,
            &setting,
            value,
        )?
    };
    let _ = ToWindow::PluginSettings(id).everywhere(&app);
    Ok(now)
}

/// Keeps what the person wrote for a plugin to send, or lets it go with none. It answers whether there is one, never it.
#[tauri::command(async)]
pub fn plugin_secret_set(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    setting: String,
    value: Option<String>,
) -> Answer<Map<String, Value>> {
    let value = value.map(Zeroizing::new);
    plugin_setup::main_or_its_own(&window, &id)?;
    let (paths, settings, named) = {
        let session = held(&session);
        let record = installed(&session.paths.plugins(), &id)?;
        let settings = schema_of(&session, &record)?;
        let named = Named::of(&session.state, &record);
        (session.paths.clone(), settings, named)
    };
    let private = paths.private();
    // The system may stop to ask the person, so nothing of Tisty's waits on it.
    secret_set(
        &private,
        &id,
        &settings,
        &setting,
        value.as_deref().map(String::as_str),
    )?;
    still_there(&paths, &id)?;
    let now = held_for(&private, &id, &settings, &named);
    let _ = ToWindow::PluginSettings(id).everywhere(&app);
    Ok(now)
}

// Removed while the system asked, there is no one left to let go of it. One that only lost a permission keeps its own.
fn still_there(paths: &tisty_core::Paths, id: &str) -> Answer<()> {
    if tisty_plugin::approved::record(&paths.plugins(), id).is_some() {
        return Ok(());
    }
    let _ = crate::plugin_secrets::forget(&paths.private(), id);
    Err(Refusal::of("gone"))
}

pub fn secret_set(
    private: &Path,
    id: &str,
    settings: &[Setting],
    setting: &str,
    value: Option<&str>,
) -> Answer<()> {
    let host = settings
        .iter()
        .find(|one| one.id == setting)
        .and_then(|one| match &one.kind {
            Kind::Secret { host } => Some(host),
            _ => None,
        })
        .ok_or_else(|| Refusal::of("pluginSettingInvalid"))?;
    let done = match value.map(str::trim) {
        None => crate::plugin_secrets::let_go(private, id, setting),
        Some(said) if secret_fits(said) => {
            crate::plugin_secrets::keep(private, id, setting, host, said)
        }
        Some(_) => return Err(Refusal::of("pluginSecretInvalid")),
    };
    done.map_err(|hitch| {
        witness::warn(
            channel::STORE,
            "the system would not keep, or let go of, what a plugin was given to send",
            &[("kind", Fact::Code(hitch.code()))],
        );
        Refusal::of("pluginSecretUnkept")
    })
}

#[cfg(test)]
#[path = "plugin_settings_test.rs"]
mod tests;
