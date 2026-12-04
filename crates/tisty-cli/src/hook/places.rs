use std::path::{Path, PathBuf};
use tisty_platform::{Current, Facts};

const LOOKED_UP_AT_MOST: usize = 40;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Places {
    pub folder: Option<String>,
    pub project: Option<String>,
}

pub fn of(cwd: &str) -> Places {
    let cwd = cwd.trim();
    if cwd.is_empty() {
        return Places::default();
    }
    let Some(root) = root_of(Path::new(cwd)) else {
        return Places::default();
    };
    let project = common(&root).unwrap_or_else(|| root.join(".git"));
    Places {
        folder: Some(key("folder", &root)),
        project: Some(key("project", &project)),
    }
}

pub(crate) fn root_of(cwd: &Path) -> Option<PathBuf> {
    cwd.ancestors()
        .take(LOOKED_UP_AT_MOST)
        .find(|one| one.join(".git").exists())
        .map(Path::to_path_buf)
}

pub(crate) fn common(root: &Path) -> Option<PathBuf> {
    let dot = root.join(".git");
    if dot.is_dir() {
        return Some(dot);
    }
    let said = std::fs::read_to_string(&dot).ok()?;
    let at = said
        .lines()
        .find_map(|line| line.trim().strip_prefix("gitdir:"))?
        .trim();
    let at = joined(root, at);
    let shared = std::fs::read_to_string(at.join("commondir"))
        .ok()
        .map(|said| joined(&at, said.trim()));
    Some(shared.unwrap_or(at))
}

fn joined(base: &Path, said: &str) -> PathBuf {
    match Path::new(said).is_absolute() {
        true => PathBuf::from(said),
        false => base.join(said),
    }
}

fn key(kind: &str, at: &Path) -> String {
    let at = std::fs::canonicalize(at).unwrap_or_else(|_| at.to_path_buf());
    let said = at.to_string_lossy().replace('\\', "/");
    let said = match Current::PATHS_FOLD_CASE {
        true => said.to_lowercase(),
        false => said,
    };
    format!("{kind}-{:016x}", printed(said.trim_end_matches('/')))
}

fn printed(said: &str) -> u64 {
    said.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
#[path = "places_test.rs"]
mod tests;
