use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tisty_core::api::documents::docs::BODY_AT_MOST;
use tisty_core::api::mcp::agent::secret_in;
use tisty_platform::{Current, Facts, Folders};
use tisty_plugin::targets::{self, Bases, Case};

use super::Refused;
use super::lacks::{Doors, Lacks};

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
    /// The approved names the system kept something of from Tisty, so a short list is never taken for a whole one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub barred: Vec<String>,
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

// The one rule on links every linked method keeps: none is followed from the base down to the file.
// The home folder may itself be a link; a folder a variable names is an app's own, so it may not.
pub fn linked_on_the_way(root: &Path, at: &Path, bases: &Bases<'_>) -> bool {
    let home = bases.home == Some(root);
    !at.starts_with(root)
        || at
            .ancestors()
            .take_while(|step| step.starts_with(root) && !(home && *step == root))
            .any(is_link)
}

/// Fails only when the system let Tisty into none of them: with some, the list says which it is short of.
pub fn listed(
    approved: &[String],
    bases: &Bases<'_>,
    doors: &Doors,
    stopped: &dyn Fn() -> bool,
) -> Result<LinkedList, Refused> {
    let mut seen = BTreeMap::new();
    let mut crowded = false;
    let mut barred = Vec::new();
    let mut lacking: Vec<Lacks> = Vec::new();
    for pattern in approved {
        let mut kept_out = Vec::new();
        for (root, start) in targets::starts(std::slice::from_ref(pattern), bases) {
            if stopped() || crowded {
                break;
            }
            if let Some(lacks) = doors.lacking(bases.home, &start) {
                kept_out.push(lacks);
                continue;
            }
            if linked_on_the_way(&root, &start, bases) {
                continue;
            }
            let mut walk = Walk {
                approved,
                bases,
                doors,
                stopped,
                kept_out: Vec::new(),
            };
            crowded = walked(&start, 0, &mut walk, &mut seen);
            kept_out.append(&mut walk.kept_out);
        }
        if !kept_out.is_empty() {
            barred.push(pattern.clone());
            lacking.append(&mut kept_out);
        }
    }
    if let (true, Some(lacks)) = (seen.is_empty(), lacking.iter().min_by_key(|one| one.ask)) {
        return Err(Refused::Lacks(*lacks));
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
    Ok(LinkedList {
        files,
        crowded,
        barred,
    })
}

struct Walk<'a> {
    approved: &'a [String],
    bases: &'a Bases<'a>,
    doors: &'a Doors,
    stopped: &'a dyn Fn() -> bool,
    kept_out: Vec<Lacks>,
}

impl Walk<'_> {
    // Gone or in use, it is only not there; kept from Tisty by the system, it is said.
    fn missed(&mut self, at: &Path, why: &std::io::Error) -> bool {
        self.kept_out
            .extend(self.doors.refused(self.bases.home, at, why));
        false
    }
}

fn walked(at: &Path, depth: usize, walk: &mut Walk<'_>, out: &mut BTreeMap<PathBuf, u64>) -> bool {
    let meta = match std::fs::symlink_metadata(at) {
        Ok(meta) => meta,
        Err(why) => return walk.missed(at, &why),
    };
    if meta.file_type().is_symlink() {
        return false;
    }
    if meta.is_file() {
        if !targets::allows(walk.approved, at, walk.bases) || out.contains_key(at) {
            return false;
        }
        if out.len() >= MOST_FILES {
            return true;
        }
        out.insert(at.to_path_buf(), meta.len());
        return false;
    }
    if !meta.is_dir() || depth >= DEEPEST || !targets::may_hold(walk.approved, at, walk.bases) {
        return false;
    }
    if let Some(lacks) = walk.doors.unasked(walk.bases.home, at) {
        walk.kept_out.push(lacks);
        return false;
    }
    let entries = match std::fs::read_dir(at) {
        Ok(entries) => entries,
        Err(why) => return walk.missed(at, &why),
    };
    let mut entries: Vec<_> = entries.flatten().map(|one| one.path()).collect();
    entries.sort();
    for one in entries {
        if (walk.stopped)() || walked(&one, depth + 1, walk, out) {
            return true;
        }
    }
    false
}

// Judged again on the file as it stands when read, never on what the plugin said or an earlier list.
pub fn read(
    approved: &[String],
    said: &str,
    bases: &Bases<'_>,
    doors: &Doors,
) -> Result<LinkedText, Refused> {
    let (root, at) = targets::unspelled(said, bases).ok_or(Refused::Invalid)?;
    if !targets::allows(approved, &at, bases) {
        return Err(Refused::Unapproved);
    }
    if let Some(lacks) = doors.lacking(bases.home, &at) {
        return Err(Refused::Lacks(lacks));
    }
    if linked_on_the_way(&root, &at, bases) {
        return Err(Refused::Denied);
    }
    let missed = |why: std::io::Error| match doors.refused(bases.home, &at, &why) {
        Some(lacks) => Refused::Lacks(lacks),
        None => Refused::Missing,
    };
    let meta = std::fs::symlink_metadata(&at).map_err(missed)?;
    if !meta.is_file() {
        return Err(Refused::Missing);
    }
    if meta.len() > BODY_AT_MOST {
        return Err(Refused::TooBig);
    }
    let bytes = read_unswapped(&root, &at, bases, &missed)?;
    if secret_in(&bytes).is_some() {
        return Err(Refused::Denied);
    }
    let text = String::from_utf8(bytes).map_err(|_| Refused::Invalid)?;
    let path = targets::spelled(approved, &at, bases).ok_or(Refused::Unapproved)?;
    Ok(LinkedText { path, text })
}

// Read through one handle; the path must then still be that plain file, so a link swapped in meanwhile is refused.
fn read_unswapped(
    root: &Path,
    at: &Path,
    bases: &Bases<'_>,
    missed: &dyn Fn(std::io::Error) -> Refused,
) -> Result<Vec<u8>, Refused> {
    let file = std::fs::File::open(at).map_err(missed)?;
    let opened = file.metadata().map_err(|_| Refused::Missing)?;
    let mut bytes = Vec::new();
    file.take(BODY_AT_MOST + 1)
        .read_to_end(&mut bytes)
        .map_err(missed)?;
    if bytes.len() as u64 > BODY_AT_MOST {
        return Err(Refused::TooBig);
    }
    let now = std::fs::symlink_metadata(at).map_err(|_| Refused::Missing)?;
    let same = now.is_file()
        && opened.is_file()
        && now.len() == opened.len()
        && now.modified().ok() == opened.modified().ok();
    match same && !linked_on_the_way(root, at, bases) {
        true => Ok(bytes),
        false => Err(Refused::Denied),
    }
}

#[cfg(test)]
#[path = "plugin_bridge_linked_test.rs"]
mod tests;
