use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::run::{is_hash, ran, ran_with};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Fit {
    Clean,
    Conflicts,
    AlreadyIn,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lines {
    pub new: u64,
    pub in_base: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Merging {
    pub fit: Fit,
    pub ahead: Option<u64>,
    pub lines: Option<Lines>,
}

impl Merging {
    pub fn merged() -> Self {
        Self {
            fit: Fit::AlreadyIn,
            ahead: Some(0),
            lines: None,
        }
    }
}

/// Whether the tip goes onto the base and how much of it already did, from this computer's git alone.
pub fn merging(root: &Path, base: &str, tip: &str, ahead: Option<u64>) -> Merging {
    match ahead {
        Some(0) => Merging {
            fit: Fit::AlreadyIn,
            ahead,
            lines: None,
        },
        _ => Merging {
            fit: fit_of(root, base, tip),
            ahead,
            lines: lines_in(root, base, tip),
        },
    }
}

// The merge's trees land in a store of their own that reads the repo's, so the person's repo is never written.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Option<Self> {
        let at = std::env::temp_dir().join(format!("tisty-merge-{}", ulid::Ulid::generate()));
        std::fs::create_dir(&at).ok()?;
        Some(Self(at))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn objects_of(root: &Path) -> Option<PathBuf> {
    let said = ran(root, &["rev-parse", "--git-path", "objects"])?;
    let objects = said.said.trim();
    (said.fine() && !objects.is_empty()).then(|| root.join(objects))
}

// A merge whose tree is the base's own brings nothing: what the branch holds came in by another squash.
fn fit_of(root: &Path, base: &str, tip: &str) -> Fit {
    let (Some(objects), Some(scratch)) = (objects_of(root), Scratch::new()) else {
        return Fit::Unknown;
    };
    let Some(said) = ran_with(
        root,
        &["merge-tree", "--write-tree", "--no-messages", base, tip],
        &[
            ("GIT_OBJECT_DIRECTORY", scratch.0.as_os_str()),
            ("GIT_ALTERNATE_OBJECT_DIRECTORIES", objects.as_os_str()),
        ],
    ) else {
        return Fit::Unknown;
    };
    let tree = said.said.lines().next().map(str::trim).unwrap_or_default();
    if !is_hash(tree) {
        return Fit::Unknown;
    }
    match said.code {
        Some(0) => match tree_of(root, base) {
            Some(own) if own == tree => Fit::AlreadyIn,
            Some(_) => Fit::Clean,
            None => Fit::Unknown,
        },
        Some(1) => Fit::Conflicts,
        _ => Fit::Unknown,
    }
}

fn tree_of(root: &Path, commit: &str) -> Option<String> {
    let asked = format!("{commit}^{{tree}}");
    let said = ran(root, &["rev-parse", "--verify", "--quiet", &asked])?;
    let tree = said.said.trim();
    (said.fine() && is_hash(tree)).then(|| tree.to_string())
}

fn lines_in(root: &Path, base: &str, tip: &str) -> Option<Lines> {
    let said = ran(root, &["merge-base", base, tip])?;
    let from = said.said.trim();
    if !said.fine() || !is_hash(from) {
        return None;
    }
    let ours = added(root, from, tip)?;
    let theirs = added(root, from, base)?;
    let mut lines = Lines { new: 0, in_base: 0 };
    for (key, count) in &ours {
        lines.new += count;
        lines.in_base += theirs.get(key).map_or(0, |one| (*one).min(*count));
    }
    Some(lines)
}

type Added = HashMap<(String, String), u64>;

fn added(root: &Path, from: &str, to: &str) -> Option<Added> {
    let said = ran(
        root,
        &[
            "-c",
            "core.quotepath=false",
            "diff",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--no-renames",
            "--unified=0",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            from,
            to,
            "--",
        ],
    )?;
    (said.fine() && !said.cut).then(|| added_in(&said.said))
}

pub fn added_in(diff: &str) -> Added {
    let mut found = Added::new();
    let mut file: Option<&str> = None;
    let mut heading = false;
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            heading = true;
            file = None;
        } else if heading && let Some(named) = line.strip_prefix("+++ ") {
            file = named.strip_prefix("b/");
        } else if line.starts_with("@@") {
            heading = false;
        } else if !heading
            && let (Some(file), Some(text)) = (file, line.strip_prefix('+'))
            && !text.trim().is_empty()
        {
            *found
                .entry((file.to_string(), text.trim().to_string()))
                .or_default() += 1;
        }
    }
    found
}

#[cfg(test)]
#[path = "merging_test.rs"]
mod tests;
