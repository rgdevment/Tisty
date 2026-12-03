use std::path::{Path, PathBuf};

use super::places::{CopilotHome, Place};

const PREFIXES: [&str; 2] = [".copilot-", ".copilot_"];
const SHAPE: [&str; 3] = ["config.json", "session-state", "mcp-config.json"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Linked {
    SharesUsual,
    Away,
}

pub fn homes(place: &Place, told: Option<&Path>) -> Vec<CopilotHome> {
    let mut found: Vec<CopilotHome> = Vec::new();
    for (suffix, root) in siblings(place) {
        let taken = found.iter().any(|one| one.suffix == suffix);
        if let Some(home) = home_at(&suffix, root).filter(|_| !taken) {
            found.push(home);
        }
    }
    if let Some(home) = told.and_then(|at| named_home(place, at, &found)) {
        found.push(home);
    }
    found.sort_by(|a, b| a.suffix.cmp(&b.suffix));
    found
}

pub fn here_told() -> Option<PathBuf> {
    super::places::var("COPILOT_HOME")
}

pub fn home_named(place: &Place, told: Option<&Path>, suffix: &str) -> Option<CopilotHome> {
    homes(place, told)
        .into_iter()
        .find(|one| one.suffix == suffix)
}

// A folder that lost its shape still holds the hooks written there: taking them away finds it, writing never does.
pub fn home_left(place: &Place, told: Option<&Path>, suffix: &str) -> Option<CopilotHome> {
    home_named(place, told, suffix).or_else(|| {
        siblings(place)
            .into_iter()
            .find(|(one, root)| one == suffix && root.is_dir())
            .map(|(suffix, root)| CopilotHome { suffix, root })
    })
}

// `~/.copilot-Work` and `~/.copilot_work` both name `copilot@work`, sorted so the first one keeps it.
fn siblings(place: &Place) -> Vec<(String, PathBuf)> {
    let mut all: Vec<(String, PathBuf)> = std::fs::read_dir(&place.home)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let rest = PREFIXES.iter().find_map(|one| name.strip_prefix(one))?;
            let suffix = suffix_of(rest);
            fit(&suffix).then(|| (suffix, entry.path()))
        })
        .collect();
    all.sort_by(|a, b| a.1.cmp(&b.1));
    all
}

fn suffix_of(rest: &str) -> String {
    rest.chars()
        .map(|one| match one {
            '_' | '.' | ' ' => '-',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

fn home_at(suffix: &str, root: PathBuf) -> Option<CopilotHome> {
    (fit(suffix) && shaped(&root)).then(|| CopilotHome {
        suffix: suffix.to_string(),
        root,
    })
}

fn named_home(place: &Place, at: &Path, found: &[CopilotHome]) -> Option<CopilotHome> {
    let usual = place.home.join(".copilot");
    let within = at.is_absolute() && at.starts_with(&place.home) && at != usual;
    if !within || found.iter().any(|one| one.root == at) {
        return None;
    }
    let name = at.file_name()?.to_string_lossy();
    let bare = name.trim_start_matches('.');
    let rest = ["copilot-", "copilot_"]
        .iter()
        .find_map(|one| bare.strip_prefix(one))
        .filter(|rest| !rest.is_empty())
        .unwrap_or(bare);
    let suffix = suffix_of(rest);
    match found.iter().any(|one| one.suffix == suffix) {
        true => None,
        false => home_at(&suffix, at.to_path_buf()),
    }
}

// The suffix becomes part of an agent id a hook document names, so it keeps to that id's letters.
fn fit(suffix: &str) -> bool {
    !suffix.is_empty()
        && suffix.len() <= 24
        && suffix
            .chars()
            .all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-')
}

fn shaped(root: &Path) -> bool {
    root.is_dir() && SHAPE.iter().any(|one| root.join(one).exists())
}

// `files` follows links on purpose, so a link is refused here, before anything is written.
pub fn linked(place: &Place, home: &CopilotHome) -> Option<Linked> {
    let hooks = home.root.join("hooks");
    if shares_usual(place, home, &hooks) {
        return Some(Linked::SharesUsual);
    }
    let through_link = [
        home.root.clone(),
        hooks.clone(),
        hooks.join("tisty.json"),
        home.root.join("mcp-config.json"),
    ]
    .iter()
    .any(|at| is_link(at));
    // A distro's files, seen through `\\wsl.localhost`, may not resolve: then the links above are what tells.
    let within = match (home.root.canonicalize(), place.home.canonicalize()) {
        (Ok(root), Ok(base)) => root.starts_with(base),
        _ if place.distro.is_some() => home.root.starts_with(&place.home),
        _ => false,
    };
    (through_link || !within).then_some(Linked::Away)
}

fn is_link(at: &Path) -> bool {
    std::fs::symlink_metadata(at).is_ok_and(|meta| meta.file_type().is_symlink())
}

fn same(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn shares_usual(place: &Place, home: &CopilotHome, hooks: &Path) -> bool {
    let usual = place.home.join(".copilot");
    if same(&home.root, &usual) || same(hooks, &usual.join("hooks")) {
        return true;
    }
    let ours = usual.join("hooks").join("tisty.json");
    std::fs::read_dir(hooks)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|at| at.extension().is_some_and(|end| end == "json"))
        .any(|at| same(&at, &ours))
}

#[cfg(test)]
#[path = "copilot_homes_test.rs"]
mod tests;
