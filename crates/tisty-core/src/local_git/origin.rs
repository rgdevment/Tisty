use std::path::{Path, PathBuf};

use super::remote::{Rewrite, normalized};

const READ_AT_MOST: u64 = 256 * 1024;
const LOOKED_UP_AT_MOST: usize = 40;

pub fn root_of(cwd: &Path) -> Option<PathBuf> {
    cwd.ancestors()
        .take(LOOKED_UP_AT_MOST)
        .find(|one| one.join(".git").exists())
        .map(Path::to_path_buf)
}

pub fn common(root: &Path) -> Option<PathBuf> {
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

pub fn of(root: &Path) -> Option<String> {
    let common = common(root)?;
    let own = read(&common.join("config"));
    let url = origin_url(&own)?;
    let mut rewrites = rewrites_in(&own);
    for global in globals() {
        rewrites.extend(rewrites_in(&read(&global)));
    }
    normalized(&url, &rewrites)
}

fn read(at: &Path) -> String {
    use std::io::Read;
    let mut said = String::new();
    let _ =
        std::fs::File::open(at).and_then(|file| file.take(READ_AT_MOST).read_to_string(&mut said));
    said
}

fn globals() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME")
        .filter(|one| !one.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|one| !one.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|home| home.join(".config")));
    [
        home.map(|home| home.join(".gitconfig")),
        xdg.map(|xdg| xdg.join("git").join("config")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn origin_url(said: &str) -> Option<String> {
    entries(said)
        .into_iter()
        .find(|(section, key, _)| section == "remote \"origin\"" && key == "url")
        .map(|(_, _, value)| value)
}

fn rewrites_in(said: &str) -> Vec<Rewrite> {
    entries(said)
        .into_iter()
        .filter(|(_, key, _)| key == "insteadof")
        .filter_map(|(section, _, value)| {
            let into = section
                .strip_prefix("url \"")?
                .strip_suffix('"')?
                .to_string();
            Some(Rewrite { into, from: value })
        })
        .collect()
}

fn entries(said: &str) -> Vec<(String, String, String)> {
    let mut section = String::new();
    let mut found = Vec::new();
    for line in said.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if let Some(head) = line.strip_prefix('[').and_then(|one| one.strip_suffix(']')) {
            section = match head.split_once(' ') {
                Some((kind, name)) => format!("{} {}", kind.to_lowercase(), name.trim()),
                None => head.to_lowercase(),
            };
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|one| one.strip_suffix('"'))
            .unwrap_or(value);
        found.push((
            section.clone(),
            key.trim().to_lowercase(),
            value.to_string(),
        ));
    }
    found
}

#[cfg(test)]
#[path = "origin_test.rs"]
mod tests;
