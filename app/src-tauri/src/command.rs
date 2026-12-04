use std::path::{Path, PathBuf};

use tisty_core::witness::{self, Fact, channel};

use crate::platform::{CommandReach, Current};

fn unwritten(why: &std::io::Error) {
    witness::error(
        channel::TERMINAL,
        "the tisty command could not be taken off PATH",
        &[("why", Fact::Why(why.to_string()))],
    );
}

pub const CLI: &str = if cfg!(windows) { "tisty.exe" } else { "tisty" };

pub fn beside() -> Option<PathBuf> {
    with_cli(std::env::current_exe().ok()?.as_path())
}

fn with_cli(here: &Path) -> Option<PathBuf> {
    let folder = here.parent()?;
    let cli = folder.join(CLI);
    (cli.is_file() && !one_file(&cli, here)).then(|| folder.to_path_buf())
}

/// Packaged for the Store the window is `Tisty.exe`, and Windows hands that back for `tisty.exe`:
/// the CLI is off in `cli\`, so a window that answers to its own name has none beside it.
fn one_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// What another program has to run to reach the MCP server: the copy beside the window, or the
/// name alone, which is what the Store's execution alias answers to and survives its updates.
pub fn calling() -> String {
    called(beside().as_deref(), Current.aliased())
}

fn called(folder: Option<&Path>, alias: Option<PathBuf>) -> String {
    match folder {
        Some(at) => Current.settled(&at.join(CLI)).display().to_string(),
        None => alias.map_or_else(|| "tisty".to_string(), |at| at.display().to_string()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reach {
    pub binary: Option<String>,
}

pub fn reach() -> Reach {
    Reach {
        binary: beside().map(|at| at.join(CLI).display().to_string()),
    }
}

#[tauri::command]
pub fn reachable() -> Reach {
    reach()
}

// Only what calls this install's own copy goes: a wrapper of the person's for anything else stays.
pub fn ours_on_the_shelf(at: &Path, home: &Path) -> bool {
    let named = |text: &str| {
        text.to_lowercase()
            .contains(&home.display().to_string().to_lowercase())
    };
    match at.symlink_metadata() {
        Ok(it) if it.is_symlink() => {
            std::fs::read_link(at).is_ok_and(|to| named(&to.display().to_string()))
        }
        Ok(it) => {
            it.len() < 4096
                && std::fs::read(at).is_ok_and(|bytes| named(&String::from_utf8_lossy(&bytes)))
        }
        Err(_) => false,
    }
}

/// Takes off PATH only what belongs to this installation.
pub fn out_of_reach() -> std::io::Result<bool> {
    Current.out_of_reach().inspect_err(unwritten)
}

#[cfg(test)]
#[path = "command_finding.rs"]
mod finding;
