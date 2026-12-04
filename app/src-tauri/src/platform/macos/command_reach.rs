use std::path::{Path, PathBuf};

use crate::command::CLI;
use crate::platform::{CommandReach, Current};

impl CommandReach for Current {
    const CLI: &'static str = "tisty";

    fn keep(&self, _paths: tisty_core::Paths) {}

    fn out_of_reach(&self) -> std::io::Result<bool> {
        untie()
    }

    fn aliased(&self) -> Option<PathBuf> {
        None
    }

    // Opened from the disk image or moved aside by macOS, the path is gone once the app is quit.
    fn settled(&self, at: &Path) -> PathBuf {
        let shown = at.display().to_string();
        let passing = shown.contains("/AppTranslocation/") || shown.starts_with("/Volumes/");
        let installed = Path::new("/Applications/Tisty.app/Contents/MacOS").join(CLI);
        match passing && installed.is_file() {
            true => installed,
            false => at.to_path_buf(),
        }
    }

    fn resource(&self, exe: &Path, name: &str) -> PathBuf {
        let folder = exe.parent().unwrap_or(exe);
        folder.join("../Resources").join(name)
    }
}

fn shelf() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("bin"))
}

fn link() -> Option<PathBuf> {
    Some(shelf()?.join("tisty"))
}

fn untie() -> std::io::Result<bool> {
    match link() {
        Some(link) => untie_at(&link),
        None => Ok(false),
    }
}

/// Only a link of ours is taken out — one pointing at this window's command, or at an
/// install that moved — and somebody else's `tisty` on the shelf is left where it is.
fn untie_at(link: &Path) -> std::io::Result<bool> {
    if !is_our_own_link(link) {
        return Ok(false);
    }
    std::fs::remove_file(link)?;
    Ok(true)
}

fn is_our_own_link(at: &Path) -> bool {
    at.symlink_metadata().is_ok_and(|it| it.is_symlink())
        && std::fs::read_link(at)
            .is_ok_and(|to| to.file_name().is_some_and(|n| n == "tisty") && into_a_bundle(&to))
}

// Only what points into an app bundle was ours: a formula's or a build of somebody's own stays.
fn into_a_bundle(to: &Path) -> bool {
    to.components()
        .any(|one| one.as_os_str().to_string_lossy().ends_with(".app"))
}

#[cfg(test)]
#[path = "command_reach_test.rs"]
mod tests;
