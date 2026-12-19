use std::path::{Path, PathBuf};

use serde::Serialize;
use tisty_core::agent::secret_in;
use tisty_core::docs::BODY_AT_MOST;
use tisty_platform::{Current, Facts, Folders};
use tisty_plugin::targets::{self, Bases, Case};

use crate::plugin_bridge::Refused;

const DEEPEST: usize = 8;
const MOST_FILES: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkedFile {
    pub path: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkedText {
    pub path: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkedList {
    pub files: Vec<LinkedFile>,
    pub crowded: bool,
}

// No distribution: its home is known only by starting it, and its names keep their case.
pub fn with_bases_here<T>(run: impl FnOnce(&Bases<'_>) -> T) -> T {
    let home = Current.home();
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    run(&Bases {
        home: home.as_deref(),
        wsl: &[],
        env: &env,
        case: match Current::NAMES_FOLD_CASE {
            true => Case::Folded,
            false => Case::Kept,
        },
    })
}

fn is_link(at: &Path) -> bool {
    std::fs::symlink_metadata(at).is_ok_and(|meta| meta.file_type().is_symlink())
}

fn linked_on_the_way(root: &Path, at: &Path) -> bool {
    !at.starts_with(root)
        || at
            .ancestors()
            .take_while(|step| step.starts_with(root) && *step != root)
            .any(is_link)
}

pub fn listed(approved: &[String], bases: &Bases<'_>, stopped: &dyn Fn() -> bool) -> LinkedList {
    let mut seen = Vec::new();
    let mut crowded = false;
    for (root, start) in targets::starts(approved, bases) {
        if stopped() || crowded {
            break;
        }
        if linked_on_the_way(&root, &start) {
            continue;
        }
        crowded = walked(&start, 0, stopped, &mut seen);
    }
    let mut files: Vec<LinkedFile> = seen
        .into_iter()
        .filter_map(|(at, size)| {
            let path = targets::spelled(approved, &at, bases)?;
            Some(LinkedFile { path, size })
        })
        .collect();
    files.sort_by(|one, other| one.path.cmp(&other.path));
    files.dedup_by(|one, other| one.path == other.path);
    LinkedList { files, crowded }
}

fn walked(
    at: &Path,
    depth: usize,
    stopped: &dyn Fn() -> bool,
    out: &mut Vec<(PathBuf, u64)>,
) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(at) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return false;
    }
    if meta.is_file() {
        if out.len() >= MOST_FILES {
            return true;
        }
        out.push((at.to_path_buf(), meta.len()));
        return false;
    }
    if !meta.is_dir() || depth >= DEEPEST {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(at) else {
        return false;
    };
    let mut entries: Vec<_> = entries.flatten().map(|one| one.path()).collect();
    entries.sort();
    for one in entries {
        if stopped() || walked(&one, depth + 1, stopped, out) {
            return true;
        }
    }
    false
}

// Judged again on the file as it stands when read, never on what the plugin said or an earlier list.
pub fn read(approved: &[String], said: &str, bases: &Bases<'_>) -> Result<LinkedText, Refused> {
    let (root, at) = targets::unspelled(said, bases).ok_or(Refused::Invalid)?;
    if !targets::allows(approved, &at, bases) {
        return Err(Refused::Unapproved);
    }
    if linked_on_the_way(&root, &at) {
        return Err(Refused::Denied);
    }
    let meta = std::fs::symlink_metadata(&at).map_err(|_| Refused::Missing)?;
    if !meta.is_file() {
        return Err(Refused::Missing);
    }
    if meta.len() > BODY_AT_MOST {
        return Err(Refused::TooBig);
    }
    let bytes = std::fs::read(&at).map_err(|_| Refused::Missing)?;
    if secret_in(&bytes).is_some() {
        return Err(Refused::Denied);
    }
    let text = String::from_utf8(bytes).map_err(|_| Refused::Invalid)?;
    let path = targets::spelled(approved, &at, bases).ok_or(Refused::Unapproved)?;
    Ok(LinkedText { path, text })
}

#[cfg(test)]
#[path = "plugin_bridge_linked_test.rs"]
mod tests;
