use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use jiff::civil::Date;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Manager};
use tisty_core::text::{one_line, title_said};
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::record::Installed;
use ulid::Ulid;

use super::lacks::{Ask, By, Lacks};
use super::{Refused, text_arg};
use crate::platform::{Current, Notice, Notices, Shows};
use crate::to_window::ToWindow;
use crate::{Session, held, native};

pub const NOTIFICATIONS: &str = "notifications";
const LONGEST_TEXT: usize = 120;
const LONGEST_ID: usize = 200;
const APART: Duration = Duration::from_secs(30);
const MOST_A_DAY: u32 = 30;

pub fn answers(method: Method) -> bool {
    method == Method::NoticesShow
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "lowercase")]
pub enum Opens {
    Task(String),
    Doc(String),
    View(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pressed {
    pub plugin: String,
    pub open: Option<Opens>,
}

#[derive(Debug, PartialEq, Eq)]
struct Asked {
    text: String,
    open: Option<Opens>,
}

fn asked(record: &Installed, args: &Value) -> Result<Asked, Refused> {
    if !holds(record, Method::NoticesShow.permission()) {
        return Err(Refused::Denied);
    }
    only(args, &["text", "open"])?;
    let said = one_line(text_arg(args, "text")?.ok_or(Refused::Invalid)?);
    let text = title_said(&said);
    if text.is_empty() || said.chars().count() > LONGEST_TEXT {
        return Err(Refused::Invalid);
    }
    Ok(Asked {
        text,
        open: opens(record, args.get("open"))?,
    })
}

fn only(said: &Value, fields: &[&str]) -> Result<(), Refused> {
    let said = said.as_object().ok_or(Refused::Invalid)?;
    match said.keys().all(|one| fields.contains(&one.as_str())) {
        true => Ok(()),
        false => Err(Refused::Invalid),
    }
}

fn opens(record: &Installed, said: Option<&Value>) -> Result<Option<Opens>, Refused> {
    let Some(said) = said else {
        return Ok(None);
    };
    only(said, &["kind", "id"])?;
    let kind = text_arg(said, "kind")?.ok_or(Refused::Invalid)?;
    let id = text_arg(said, "id")?
        .filter(|id| !id.is_empty() && id.len() <= LONGEST_ID)
        .ok_or(Refused::Invalid)?
        .to_owned();
    let (open, permission) = match kind {
        "task" => (Opens::Task(id), "ui.open"),
        "doc" => (Opens::Doc(id), "ui.open"),
        "view" => (Opens::View(id), "ui.views"),
        _ => return Err(Refused::Invalid),
    };
    match holds(record, permission) {
        true => Ok(Some(open)),
        false => Err(Refused::Denied),
    }
}

fn lacking(quiet: bool, shows: impl FnOnce() -> Shows) -> Option<Lacks> {
    let lacks = |by, ask| {
        Some(Lacks {
            by,
            permission: NOTIFICATIONS,
            ask,
        })
    };
    if quiet {
        return lacks(By::Person, Ask::Settings);
    }
    match shows() {
        Shows::Yes => None,
        Shows::Off => lacks(By::System, Ask::Settings),
        Shows::Unasked => lacks(By::System, Ask::Now),
    }
}

fn unasked(lacks: Lacks) -> bool {
    lacks.by == By::System && lacks.ask == Ask::Now
}

pub fn lacking_now(app: &AppHandle) -> Option<Lacks> {
    let quiet = {
        let session = app.state::<Mutex<Session>>();
        let session = held(&session);
        session.config.muted().iter().any(|one| one == "screen")
    };
    lacking(quiet, || match crate::waking::off_the_machine() {
        true => Shows::Off,
        false => Current.shows(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Last {
    id: Ulid,
    at: Instant,
    day: Date,
    times: u32,
    open: Option<Opens>,
}

static LAST: Mutex<BTreeMap<String, Last>> = Mutex::new(BTreeMap::new());

fn noted(
    plugin: &str,
    open: Option<Opens>,
    now: Instant,
    today: Date,
) -> Result<(Ulid, Option<Last>), Refused> {
    let mut all = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let times = match all.get(plugin) {
        Some(last) if now.saturating_duration_since(last.at) < APART => return Err(Refused::Busy),
        Some(last) if last.day == today => last.times,
        _ => 0,
    };
    if times >= MOST_A_DAY {
        return Err(Refused::Full);
    }
    let id = Ulid::generate();
    let last = Last {
        id,
        at: now,
        day: today,
        times: times + 1,
        open,
    };
    Ok((id, all.insert(plugin.to_owned(), last)))
}

fn unnoted(plugin: &str, before: Option<Last>) {
    let mut all = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    match before {
        Some(before) => all.insert(plugin.to_owned(), before),
        None => all.remove(plugin),
    };
}

pub fn call(
    app: &AppHandle,
    record: &Installed,
    args: &Value,
    stopped: &impl Fn() -> bool,
) -> Result<Value, Refused> {
    let asked = asked(record, args)?;
    if let Some(lacks) = lacking_now(app) {
        if unasked(lacks) {
            Current.ask();
        }
        return Err(Refused::Lacks(lacks));
    }
    let lang = native::lang(
        held(&app.state::<Mutex<Session>>())
            .config
            .locale
            .as_deref(),
    );
    given(record, lang, asked, stopped, |notice| Current.show(notice))?;
    Ok(Value::Null)
}

fn given(
    record: &Installed,
    lang: &str,
    asked: Asked,
    stopped: &impl Fn() -> bool,
    show: impl FnOnce(&Notice) -> bool,
) -> Result<(), Refused> {
    if stopped() {
        return Err(Refused::Cancelled);
    }
    let (id, before) = noted(&record.id, asked.open, Instant::now(), crate::today())?;
    let notice = Notice {
        id: id.to_string(),
        plugin: record.id.clone(),
        heading: heading(lang, &record.name),
        text: asked.text,
    };
    if !show(&notice) {
        unnoted(&record.id, before);
        return Err(Refused::Failed);
    }
    Ok(())
}

fn heading(lang: &str, name: &str) -> String {
    native::with(lang, "pluginNotice", &[("name", &title_said(name))])
}

pub fn pressed(app: &AppHandle, plugin: &str) {
    let open = LAST
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(plugin)
        .and_then(|last| last.open.clone());
    crate::tray::surface(app);
    let pressed = Pressed {
        plugin: plugin.to_owned(),
        open,
    };
    let _ = ToWindow::PluginNotice(pressed).to(app, "main");
}

#[allow(dead_code, reason = "macOS names the plugin on a press")]
pub fn link(id: &str) -> String {
    format!("tisty://notice?id={id}")
}

fn whose(said: &str) -> Option<String> {
    let link = url::Url::parse(said.trim()).ok()?;
    if link.scheme() != "tisty" || link.host_str() != Some("notice") {
        return None;
    }
    let (_, id) = link.query_pairs().find(|(name, _)| name == "id")?;
    let id: Ulid = id.parse().ok()?;
    let all = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    all.iter()
        .find(|(_, last)| last.id == id)
        .map(|(plugin, _)| plugin.clone())
}

pub fn told(app: &AppHandle, argv: &[String]) -> bool {
    let Some(plugin) = argv.iter().skip(1).find_map(|one| whose(one)) else {
        return false;
    };
    pressed(app, &plugin);
    true
}

pub fn gone() {
    let plugins: Vec<String> = LAST
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keys()
        .cloned()
        .collect();
    if !plugins.is_empty() {
        Current.withdraw(&plugins);
    }
}

#[cfg(test)]
#[path = "plugin_bridge_notices_test.rs"]
mod tests;
