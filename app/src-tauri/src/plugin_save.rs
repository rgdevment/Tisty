use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use tauri_plugin_dialog::DialogExt;
use tisty_plugin::bridge::holds;
use tisty_plugin::calls::{Answer as Said, Answered, SaveKind};

use crate::plugin_bridge::Approved;
use crate::{Answer, Refusal};

pub const PERMISSION: &str = "ui.save";
const LARGEST: usize = 32 << 20;
const LONGEST_NAME: usize = 120;

static ASKING: AtomicBool = AtomicBool::new(false);

struct Alone;

impl Alone {
    fn now() -> Option<Self> {
        (!ASKING.swap(true, Ordering::SeqCst)).then(|| Self)
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        ASKING.store(false, Ordering::SeqCst);
    }
}

fn named(said: &str, kind: SaveKind) -> String {
    let plain: String = said
        .chars()
        .filter(|one| {
            !one.is_control()
                && !matches!(one, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
                && !tisty_plugin::manifest::hidden_or_reordering(*one)
        })
        .take(LONGEST_NAME)
        .collect();
    let plain = plain.trim_matches(|one: char| one == '.' || one.is_whitespace());
    let ending = kind.ending();
    match plain.is_empty() {
        true => format!("Tisty.{ending}"),
        false => format!("{plain}.{ending}"),
    }
}

fn ends_in(at: &Path, kind: SaveKind) -> bool {
    at.extension()
        .and_then(|one| one.to_str())
        .is_some_and(|one| {
            one.eq_ignore_ascii_case(kind.ending())
                || (kind == SaveKind::Jpg && one.eq_ignore_ascii_case("jpeg"))
        })
}

fn written(at: PathBuf, kind: SaveKind, bytes: &[u8]) -> std::io::Result<()> {
    if ends_in(&at, kind) {
        return std::fs::write(at, bytes);
    }
    let mut whole = at.into_os_string();
    whole.push(format!(".{}", kind.ending()));
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(whole)?
        .write_all(bytes)
}

fn may_save(approved: &Approved, id: &str) -> Answer<()> {
    approved
        .record(id)
        .filter(|record| holds(record, PERMISSION))
        .map(|_| ())
        .ok_or_else(|| Refusal::of("stopped"))
}

#[tauri::command(async)]
pub fn plugin_save(
    window: tauri::WebviewWindow,
    approved: tauri::State<'_, Approved>,
    id: String,
    name: String,
    kind: SaveKind,
    bytes: Vec<u8>,
) -> Answer<Answered> {
    may_save(&approved, &id)?;
    if bytes.len() > LARGEST {
        return Err(Refusal::of("too-big"));
    }
    let _alone = Alone::now().ok_or_else(|| Refusal::of("busy"))?;
    let ending = kind.ending();
    let chosen = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_file_name(named(&name, kind))
        .add_filter(ending.to_uppercase(), &[ending])
        .blocking_save_file();
    let Some(at) = chosen.and_then(|at| at.into_path().ok()) else {
        return Ok(Answered {
            answer: Said::Declined,
        });
    };
    may_save(&approved, &id)?;
    written(at, kind, &bytes).map_err(|_| Refusal::of("unwritable"))?;
    Ok(Answered { answer: Said::Done })
}

#[cfg(test)]
#[path = "plugin_save_test.rs"]
mod tests;
