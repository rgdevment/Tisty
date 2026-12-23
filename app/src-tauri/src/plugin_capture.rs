use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tisty_plugin::capture::{Capture, Kept, PERMISSION, reason, taking};
use tisty_plugin::locale::SaidCapture;
use tisty_plugin::record::Installed;

use crate::plugin_bridge::Approved;
use crate::plugin_open::Opened;
use crate::to_window::ToWindow;
use crate::{Answer, Refusal};

// Past what the window gives a plugin to start and to answer, so the window's own word on it comes first.
// The page waits for its own write however long that takes: given up on sooner, the same words would be sent twice.
const WITHIN: Duration = Duration::from_secs(60);
const FROM: &str = "quick";
const TO: &str = "main";

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Modes {
    pub plugin: String,
    pub name: String,
    pub official: bool,
    pub captures: Vec<Capture>,
    // By language, the plugin's name and its modes in it.
    pub locales: BTreeMap<String, Words>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Words {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub captures: BTreeMap<String, SaidCapture>,
}

impl Modes {
    fn of(record: &Installed, opened: &Opened) -> Self {
        Self {
            plugin: record.id.clone(),
            name: record.name.clone(),
            official: record.is_official(),
            captures: opened.contributes.captures.clone(),
            locales: opened
                .locales
                .iter()
                .map(|(tongue, said)| {
                    let words = Words {
                        name: said.name.clone(),
                        captures: said.captures.clone(),
                    };
                    (tongue.clone(), words)
                })
                .collect(),
        }
    }
}

/// How the plugin answered, as the window that runs it tells it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase", tag = "how", content = "said")]
pub enum Ended {
    Kept,
    Refused(String),
    Off,
    // No answer came: the words may be written or not.
    Slow,
    Failed,
}

/// The words on their way to the one plugin they were written for.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Handed {
    pub ticket: String,
    pub plugin: String,
    pub mode: String,
    pub text: String,
}

#[derive(Default)]
pub struct Captures {
    modes: Mutex<Vec<Modes>>,
    waiting: Mutex<HashMap<String, Sender<Ended>>>,
}

impl Captures {
    // Read with the packages as the window opens them: showing the capture reads no package from the disk.
    pub fn keep<'a>(&self, open: impl Iterator<Item = (&'a Installed, &'a Opened)>) {
        let mut fresh: Vec<Modes> = open
            .filter(|(_, opened)| !opened.contributes.captures.is_empty())
            .map(|(record, opened)| Modes::of(record, opened))
            .collect();
        // Tisty's own first; the rest by id, so a mode does not move as others come and go.
        fresh.sort_by(|one, other| {
            (!one.official, &one.plugin).cmp(&(!other.official, &other.plugin))
        });
        *self.modes.lock().unwrap_or_else(PoisonError::into_inner) = fresh;
    }

    // Judged at every look: what was closed or taken back since the packages were read offers nothing.
    pub fn offered(&self, approved: &Approved) -> Vec<Modes> {
        self.modes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|one| {
                approved
                    .record(&one.plugin)
                    .is_some_and(|record| tisty_plugin::bridge::holds(&record, PERMISSION))
            })
            .cloned()
            .collect()
    }

    fn admitted(&self, approved: &Approved, plugin: &str, mode: &str, text: &str) -> Answer<()> {
        let record = approved
            .record(plugin)
            .ok_or_else(|| Refusal::of("captureOff"))?;
        let modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        let captures = modes
            .iter()
            .find(|one| one.plugin == plugin)
            .map_or(&[][..], |one| &one.captures);
        taking(&record, captures, mode, text)
            .map(|_| ())
            .map_err(|why| match why {
                Kept::Denied | Kept::NoMode => Refusal::of("captureOff"),
                Kept::Empty => Refusal::of("untitled"),
                Kept::TooLong => Refusal::of("captureTooLong"),
            })
    }

    fn began(&self) -> (String, Receiver<Ended>) {
        let ticket = ulid::Ulid::generate().to_string();
        let (told, ended) = channel();
        self.waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(ticket.clone(), told);
        (ticket, ended)
    }

    fn done(&self, ticket: &str) -> Option<Sender<Ended>> {
        self.waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(ticket)
    }

    /// Hands the words over and waits for them to be kept: whatever else happens, whoever wrote them still has them.
    pub fn deliver(
        &self,
        approved: &Approved,
        plugin: &str,
        mode: &str,
        text: &str,
        within: Duration,
        hand: impl FnOnce(Handed) -> bool,
    ) -> Answer<()> {
        self.admitted(approved, plugin, mode, text)?;
        let (ticket, ended) = self.began();
        let sent = hand(Handed {
            ticket: ticket.clone(),
            plugin: plugin.to_owned(),
            mode: mode.to_owned(),
            text: text.to_owned(),
        });
        let said = match sent {
            true => ended.recv_timeout(within),
            false => Ok(Ended::Off),
        };
        self.done(&ticket);
        match said {
            Ok(Ended::Kept) => Ok(()),
            Ok(Ended::Refused(why)) => Err(match reason(&why) {
                Some(why) => Refusal::about("captureSaid", why.to_owned()),
                None => Refusal::of("captureFailed"),
            }),
            Ok(Ended::Off) => Err(Refusal::of("captureOff")),
            Ok(Ended::Failed) | Err(RecvTimeoutError::Disconnected) => {
                Err(Refusal::of("captureFailed"))
            }
            Ok(Ended::Slow) | Err(RecvTimeoutError::Timeout) => Err(Refusal::of("captureSlow")),
        }
    }

    pub fn answered(&self, ticket: &str, said: Ended) {
        if let Some(waiting) = self.done(ticket) {
            let _ = waiting.send(said);
        }
    }
}

pub(crate) fn only(window: &tauri::WebviewWindow, label: &str) -> Answer<()> {
    match window.label() == label {
        true => Ok(()),
        false => Err(Refusal::of("notAllowed")),
    }
}

/// The modes the plugins open now add to the quick capture.
#[tauri::command]
pub fn plugin_captures(
    captures: tauri::State<'_, Captures>,
    approved: tauri::State<'_, Approved>,
) -> Vec<Modes> {
    captures.offered(&approved)
}

/// The person kept these words in a plugin's mode; it answers once the plugin says it wrote them.
#[tauri::command]
pub async fn plugin_capture(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    plugin: String,
    mode: String,
    text: String,
) -> Answer<()> {
    use tauri::Manager;
    only(&window, FROM)?;
    crate::elsewhere(move || {
        let captures = app.state::<Captures>();
        let approved = app.state::<Approved>();
        captures.deliver(&approved, &plugin, &mode, &text, WITHIN, |handed| {
            app.get_webview_window(TO).is_some()
                && ToWindow::PluginCapture(handed).to(&app, TO).is_ok()
        })
    })
    .await?
}

#[tauri::command]
pub fn plugin_captured(
    window: tauri::WebviewWindow,
    captures: tauri::State<'_, Captures>,
    ticket: String,
    ended: Ended,
) -> Answer<()> {
    only(&window, TO)?;
    captures.answered(&ticket, ended);
    Ok(())
}

#[cfg(test)]
#[path = "plugin_capture_test.rs"]
mod tests;
