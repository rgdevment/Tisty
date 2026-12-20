use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use tisty_core::api::documents::docs;
use tisty_core::api::mcp::agent::PLUGIN_HAND;
use tisty_core::history::Writer;
use tisty_markdown::diagrams::{self, Place, Seek, Unwritten};
use tisty_plugin::bridge::holds;
use tisty_plugin::record::Installed;

use crate::answers::papers::{unwritten, writable};
use crate::diagramming::brought;
use crate::plugin_bridge::Approved;
use crate::plugin_open::{Opened, listed, record_now};
use crate::to_window::ToWindow;
use crate::viewing::{self, Fenced, Paper, Shown, Views};
use crate::{Answer, Refusal, Session, held, signing};

pub const WRITE: &str = "blocks.write";
const BLOCKS: &str = "ui.blocks";

// Sent by Tisty's own page in the window, never by the plugin's frame.
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum BlockAsked {
    Open {
        paper: Paper,
        at: usize,
        nth: usize,
        source: String,
        plugin: String,
        language: String,
    },
    Write {
        now: String,
    },
    Accept {
        now: String,
    },
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockShown {
    pub paper: Paper,
    pub source: String,
    pub language: String,
    pub window: String,
    pub plugin: Opened,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockWritten {
    pub id: String,
    pub plugin: String,
    pub title: String,
}

fn open_one(session: &Mutex<Session>, id: &str) -> Answer<Opened> {
    let cache = held(session).paths.cache().to_path_buf();
    listed(&cache)
        .into_iter()
        .map(|(_, one)| one)
        .find(|one| one.id == id)
        .ok_or_else(|| Refusal::of("notAllowed"))
}

// Read from disk at each write, so a grant taken back or a plugin removed stops a window already open;
// what the bridge closed stays closed, even where its stop could not be written.
fn granted_now(
    session: &Mutex<Session>,
    approved: &Approved,
    fenced: &Fenced,
) -> Option<Installed> {
    approved.record(&fenced.plugin)?;
    let cache = held(session).paths.cache().to_path_buf();
    record_now(&cache, &fenced.plugin)
}

pub(crate) fn may_write(record: Option<Installed>, alone: bool) -> Answer<Installed> {
    record
        .filter(|one| holds(one, BLOCKS) && (!alone || holds(one, WRITE)))
        .ok_or_else(|| Refusal::of("notAllowed"))
}

// Keyed by id, never by its chosen name, so a plugin cannot sign as an agent.
pub(crate) fn via_of(plugin: &str) -> String {
    format!("{PLUGIN_HAND}{plugin}")
}

pub(crate) fn window_of(plugin: &Opened, language: &str) -> Answer<String> {
    if !plugin.granted.iter().any(|one| one == BLOCKS) {
        return Err(Refusal::of("notAllowed"));
    }
    plugin
        .contributes
        .blocks
        .iter()
        .find(|one| one.language == language)
        .and_then(|one| one.window.clone())
        .ok_or_else(|| Refusal::of("notAllowed"))
}

pub fn showing(app: &AppHandle, fenced: Fenced) -> Answer<BlockShown> {
    let plugin = open_one(&app.state::<Mutex<Session>>(), &fenced.plugin)?;
    let window = window_of(&plugin, &fenced.language)?;
    Ok(BlockShown {
        paper: fenced.paper,
        source: fenced.was,
        language: fenced.language,
        window,
        plugin,
    })
}

fn fenced_in(views: &Views, window: &tauri::WebviewWindow) -> Answer<Fenced> {
    match viewing::shown_in(views, window.label())? {
        Shown::Block(fenced) => Ok(fenced),
        _ => Err(Refusal::of("notAllowed")),
    }
}

#[tauri::command(async)]
pub fn plugin_block(
    app: AppHandle,
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    views: tauri::State<'_, Views>,
    approved: tauri::State<'_, Approved>,
    asked: BlockAsked,
) -> Answer<()> {
    match asked {
        BlockAsked::Open {
            paper,
            at,
            nth,
            source,
            plugin,
            language,
        } => {
            if window.label() != "main" {
                return Err(Refusal::of("notAllowed"));
            }
            window_of(&open_one(&session, &plugin)?, &language)?;
            let fenced = Fenced {
                paper,
                place: Place { at, nth },
                was: source,
                language,
                plugin,
            };
            open(&app, &session, &views, fenced)
        }
        BlockAsked::Write { now } => {
            let fenced = fenced_in(&views, &window)?;
            let by = may_write(granted_now(&session, &approved, &fenced), true)?;
            write(&app, &window, &session, &views, fenced, &by.name, &now)
        }
        BlockAsked::Accept { now } => {
            let fenced = fenced_in(&views, &window)?;
            let by = may_write(granted_now(&session, &approved, &fenced), false)?;
            write(&app, &window, &session, &views, fenced, &by.name, &now)
        }
    }
}

fn open(app: &AppHandle, session: &Mutex<Session>, views: &Views, asked: Fenced) -> Answer<()> {
    writable(&held(session).state, &asked.paper.file)?;
    let body = viewing::doc_body(app, &asked.paper.file)?;
    let seek = Seek::Fence(&asked.language);
    let found = diagrams::still_sought(&body, seek, asked.place, &asked.was);
    let sitting = found.as_ref().map_or(asked.place.at, |(place, _)| place.at);
    // Two windows on one block would refuse each other's writes.
    let open = viewing::showing(
        views,
        |one| matches!(one, Shown::Block(fenced) if fenced.paper.file == asked.paper.file && fenced.place.at == sitting),
    );
    if let Some(window) = open.and_then(|label| app.get_webview_window(&label)) {
        brought(&window);
        return Ok(());
    }
    let Some((place, found)) = found else {
        return Err(Refusal::about("pieceMoved", asked.paper.title));
    };
    let fenced = Fenced {
        place,
        was: found.source,
        ..asked
    };
    viewing::open(app, Shown::Block(fenced));
    Ok(())
}

fn write(
    app: &AppHandle,
    window: &tauri::WebviewWindow,
    session: &Mutex<Session>,
    views: &Views,
    fenced: Fenced,
    name: &str,
    now: &str,
) -> Answer<()> {
    // The same words again leave no step in the history and tell nobody.
    if diagrams::as_read(now) == fenced.was {
        return Ok(());
    }
    let file = fenced.paper.file.clone();
    let seek = Seek::Fence(&fenced.language);
    let (stirred, told) = {
        let (mut session, alone) = crate::answers::papers::held_alone(session)?;
        writable(&session.state, &file)?;
        let mut written = Err(Unwritten::Moved);
        let mut before = String::new();
        let by = Writer::now(session.paths.data(), Some(via_of(&fenced.plugin)));
        let body = docs::amend(&alone, &by, &file, |was| {
            before = was.to_string();
            written = diagrams::redrawn_sought(was, seek, fenced.place, &fenced.was, now);
            written.as_ref().ok().map(|(body, _)| body.clone())
        })
        .map_err(unwritten)?;
        drop(alone);
        let (body, place) = match (body, written) {
            (Some(body), Ok((_, place))) => (body, place),
            (_, Err(Unwritten::Unread)) => {
                return Err(Refusal::about("pieceUnread", fenced.paper.title));
            }
            _ => return Err(Refusal::about("pieceMoved", fenced.paper.title)),
        };
        session.corpus.forget(&file);
        let hand = signing(&session.state);
        session.retell(&file, &body, hand);
        let told = BlockWritten {
            id: fenced.plugin.clone(),
            plugin: name.to_owned(),
            title: fenced.paper.title.clone(),
        };
        let kept = Fenced {
            place,
            was: diagrams::as_read(now),
            ..fenced
        };
        viewing::reshow(views, window.label(), Shown::Block(kept));
        (viewing::Stirred::of(&file, &before, &body), told)
    };
    let _ = ToWindow::Stirred(Some(stirred)).to(app, "main");
    let _ = ToWindow::BlockWritten(told).to(app, "main");
    Ok(())
}

#[cfg(test)]
#[path = "plugin_window_test.rs"]
mod tests;
