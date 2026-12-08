use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::Path;

use tisty_platform::{Current, Facts};

use super::run::complained;

const REFUSALS: [&str; 2] = ["dubious ownership", "is owned by someone else"];
const ALLOWED_BY: &str = "safe.directory ";
const COMMAND: &str = "git config --global --add safe.directory";

/// macOS answers a folder it keeps from Tisty as if it held nothing; only there is the refusal the
/// person's to lift, in its privacy settings.
pub fn denied(at: &Path) -> bool {
    shut(at, Current::NAME == "macOS")
}

pub(crate) fn shut(at: &Path, mac: bool) -> bool {
    mac && std::fs::read_dir(at).is_err_and(|failed| failed.kind() == ErrorKind::PermissionDenied)
}

/// The command that lets git read a repo owned by another user, for that one folder alone, as git
/// itself words it. Tisty never runs it, nor allows every folder with `*`.
pub fn other_owner(root: &Path) -> Option<String> {
    other_owner_with(root, &[])
}

pub(crate) fn other_owner_with(root: &Path, env: &[(&str, &OsStr)]) -> Option<String> {
    let said = complained(root, &["rev-parse", "--git-dir"], env)?;
    if said.fine() {
        return None;
    }
    allowing(&said.said, root)
}

pub(crate) fn allowing(said: &str, root: &Path) -> Option<String> {
    if !REFUSALS.iter().any(|one| said.contains(one)) {
        return None;
    }
    let named = said
        .lines()
        .find_map(|line| line.split_once(ALLOWED_BY).map(|(_, at)| at.trim()))
        .filter(|at| !at.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| root.display().to_string().replace('\\', "/"));
    Some(format!("{COMMAND} {}", quoted(&named)))
}

// Double quotes hold in sh, zsh, PowerShell and cmd; single ones only where `"`, `$` or ` would break them.
fn quoted(at: &str) -> String {
    let plain = !at.contains(|one: char| one.is_whitespace() || "'\"$`;&|()<>".contains(one));
    if plain || at.starts_with(['"', '\'']) {
        return at.to_string();
    }
    match at.contains(['"', '$', '`']) {
        true => format!("'{}'", at.replace('\'', r"'\''")),
        false => format!("\"{at}\""),
    }
}

#[cfg(test)]
#[path = "barred_test.rs"]
mod tests;
