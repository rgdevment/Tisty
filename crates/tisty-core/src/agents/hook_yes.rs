use std::path::{Path, PathBuf};

use super::{Card, HookYes, Kind, Refused};

const SCRIPT_AT_MOST: u64 = 1024 * 1024;
const PRINT_CHARS: usize = 12;

pub fn hooks_folder(data: &Path) -> PathBuf {
    super::folder(data).join("hooks")
}

// Each registered copy is kept under its own print, so a new yes is written beside the one that runs.
pub fn script_at(folder: &Path, yes: &HookYes) -> PathBuf {
    folder.join(format!("{}.{}", yes.name, short(&yes.script)))
}

fn short(print: &str) -> &str {
    print.get(..PRINT_CHARS).unwrap_or(print)
}

// An earlier Tisty kept the script under the hook's bare name.
fn bare_at(folder: &Path, name: &str) -> PathBuf {
    folder.join(name)
}

/// Every copy kept for a hook's name, whichever yes it was written for.
pub fn scripts_of(folder: &Path, name: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|at| {
            at.file_name()
                .and_then(|leaf| leaf.to_str())
                .is_some_and(|leaf| copy_of(leaf, name))
        })
        .collect()
}

fn copy_of(leaf: &str, name: &str) -> bool {
    if leaf == name {
        return true;
    }
    leaf.strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(|print| {
            print.len() == PRINT_CHARS && print.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

pub fn yes_of(body: &str) -> Result<(HookYes, Vec<u8>), Refused> {
    let card = Card::of(body).ok_or(Refused::NoCard)?;
    let trigger = card.trigger.as_ref().ok_or(Refused::NoCard)?;
    if card.kind != Kind::Hook {
        return Err(Refused::NoCard);
    }
    let bytes = super::rendered(body)?;
    let yes = HookYes {
        print: crate::docs::print_of_text(body),
        name: card.name.clone(),
        script: crate::attach::printed(&bytes),
        event: trigger.event.word().to_string(),
        tools: trigger.tools.word().to_string(),
        timeout: trigger.timeout,
        agents: trigger.agents.clone(),
    };
    Ok((yes, bytes))
}

pub fn yes_for_linux(body: &str) -> Result<(HookYes, Vec<u8>), Refused> {
    let (mut yes, bytes) = yes_of(body)?;
    let bytes = super::standing::for_linux(bytes);
    yes.script = crate::attach::printed(&bytes);
    Ok((yes, bytes))
}

pub fn keep_script(folder: &Path, yes: &HookYes, bytes: &[u8]) -> Result<(), Refused> {
    std::fs::create_dir_all(folder)?;
    let _ = crate::paths::ours_alone(folder);
    crate::store::write_atomic(&script_at(folder, yes), bytes)?;
    Ok(())
}

/// Takes away every copy kept for a hook's name: it no longer runs on this computer.
pub fn drop_scripts(folder: &Path, name: &str) {
    for at in scripts_of(folder, name) {
        let _ = std::fs::remove_file(at);
    }
}

/// Takes away the copies of a hook's name that its yes no longer names, once the ledger holds that yes.
pub fn drop_stale_scripts(folder: &Path, yes: &HookYes) {
    let kept = script_at(folder, yes);
    for at in scripts_of(folder, &yes.name) {
        if at != kept {
            let _ = std::fs::remove_file(at);
        }
    }
}

pub fn script_kept(folder: &Path, yes: &HookYes) -> Option<Vec<u8>> {
    [script_at(folder, yes), bare_at(folder, &yes.name)]
        .iter()
        .find_map(|at| read_matching(at, yes))
}

fn read_matching(at: &Path, yes: &HookYes) -> Option<Vec<u8>> {
    let fits = std::fs::metadata(at).ok()?.len() <= SCRIPT_AT_MOST;
    let bytes = fits.then(|| std::fs::read(at).ok()).flatten()?;
    (crate::attach::printed(&bytes) == yes.script).then_some(bytes)
}

#[cfg(test)]
#[path = "hook_yes_test.rs"]
mod tests;
