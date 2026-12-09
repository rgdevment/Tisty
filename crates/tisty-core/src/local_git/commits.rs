use std::collections::HashMap;
use std::path::Path;

use jiff::Timestamp;
use serde::Serialize;

use super::merging::{Merging, merging};
use super::run::{BASES, is_hash, ran};
use crate::relay::record::is_branch;

pub const COMMITS_AT_MOST: usize = 50;
pub const FILES_AT_MOST: usize = 100;
const MESSAGE_AT_MOST: usize = 8_000;
const RECORD: char = '\u{1e}';
const FIELD: char = '\u{1f}';
const LOCAL_BASES: [&str; 2] = ["refs/heads/main", "refs/heads/master"];
const FORMAT: &str = "--format=%x1e%H%x1f%an%x1f%aI%x1f%B%x1f";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Tip {
    Branch,
    Remote,
    Commit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Change {
    Added,
    Modified,
    Deleted,
    TypeChanged,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct File {
    pub path: String,
    pub change: Change,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Commit {
    pub hash: String,
    pub subject: String,
    pub body: String,
    pub author: String,
    pub at: Option<Timestamp>,
    pub files: Vec<File>,
    pub more_files: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Apart {
    pub ahead: u64,
    pub behind: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub tip: Tip,
    pub branch: Option<String>,
    pub commit: String,
    pub base: Option<String>,
    pub count: Option<u64>,
    pub behind_base: Option<u64>,
    pub merged_by: Option<String>,
    pub upstream: Option<Apart>,
    pub merging: Option<Box<Merging>>,
    pub commits: Vec<Commit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    Read(Line),
    Missing,
    Unread,
    NoGit,
    Denied,
    OtherOwner(String),
}

// Asked only once git failed, in the order that names what the person can fix.
fn unreached(root: &Path) -> Reading {
    if super::reach::missing() {
        return Reading::NoGit;
    }
    if super::barred::denied(root) {
        return Reading::Denied;
    }
    match super::barred::other_owner(root) {
        Some(allow) => Reading::OtherOwner(allow),
        None => Reading::Unread,
    }
}

struct Ref {
    at: String,
    target: Option<String>,
}

/// The branch here, else origin's copy of it, else the commit kept from before a squash took it.
pub fn commits(root: &Path, branch: Option<&str>, commit: Option<&str>) -> Reading {
    let branch = branch.map(str::trim).filter(|one| is_branch(one));
    let commit = commit.map(str::trim).filter(|one| is_hash(one));
    let Some(refs) = refs(root, branch) else {
        return unreached(root);
    };
    let named = |kind: &str| branch.and_then(|one| refs.get(&format!("{kind}{one}")));
    let local = named("refs/heads/");
    let remote = named("refs/remotes/origin/");
    let (tip, at) = match (local, remote, commit) {
        (Some(local), _, _) => (Tip::Branch, local.at.clone()),
        (None, Some(remote), _) => (Tip::Remote, remote.at.clone()),
        (None, None, Some(commit)) => match resolved(root, commit) {
            Some(Some(at)) => (Tip::Commit, at),
            Some(None) => return Reading::Missing,
            None => return Reading::Unread,
        },
        (None, None, None) => return Reading::Missing,
    };
    let apart = |left: &str, right: &str| left_right(root, left, right);
    let upstream = match (local, remote) {
        (Some(local), Some(remote)) => {
            apart(&local.at, &remote.at).map(|(ahead, behind)| Apart { ahead, behind })
        }
        _ => None,
    };
    let mut line = Line {
        tip,
        branch: branch.map(str::to_string),
        commit: at.clone(),
        base: None,
        count: None,
        behind_base: None,
        merged_by: None,
        upstream,
        merging: None,
        commits: Vec::new(),
    };
    let base = BASES.iter().chain(LOCAL_BASES.iter()).find_map(|name| {
        let found = refs.get(*name)?;
        let shown = found.target.as_deref().unwrap_or(name);
        Some((short(shown), found.at.clone()))
    });
    // Without a main line to measure from, the tip's whole history would pass for the PR's commits.
    let Some((base_name, base_at)) = base else {
        return Reading::Read(line);
    };
    line.base = Some(base_name);
    let measured = apart(&base_at, &at);
    line.behind_base = measured
        .filter(|_| tip != Tip::Commit)
        .map(|(behind, _)| behind);
    line.merged_by = match measured {
        Some((_, 0)) => merge_of(root, &at, &base_at),
        _ => None,
    };
    let from = match &line.merged_by {
        Some(merge) => format!("{merge}^1"),
        None => base_at,
    };
    line.count = match &line.merged_by {
        Some(_) => apart(&from, &at),
        None => measured,
    }
    .map(|(_, count)| count);
    let Some(commits) = logged(root, &format!("{from}..{at}")) else {
        return Reading::Unread;
    };
    line.merging = Some(Box::new(match &line.merged_by {
        Some(_) => Merging::merged(),
        None => merging(root, &from, &at, line.count),
    }));
    line.commits = commits;
    Reading::Read(line)
}

fn merge_of(root: &Path, tip: &str, base: &str) -> Option<String> {
    let range = format!("{tip}..{base}");
    let said = ran(
        root,
        &[
            "rev-list",
            "--first-parent",
            "--ancestry-path",
            "--reverse",
            &range,
        ],
    )?;
    let merge = said.said.lines().next()?.trim().to_string();
    if !said.fine() || !is_hash(&merge) {
        return None;
    }
    // A tip already on the base's first-parent line came in before this merge, which brought another branch.
    let before = is_ancestor(root, tip, &format!("{merge}^1"))?;
    (!before).then_some(merge)
}

fn is_ancestor(root: &Path, commit: &str, of: &str) -> Option<bool> {
    match ran(root, &["merge-base", "--is-ancestor", commit, of])?.code {
        Some(0) => Some(true),
        Some(1) => Some(false),
        _ => None,
    }
}

fn refs(root: &Path, branch: Option<&str>) -> Option<HashMap<String, Ref>> {
    let mut asked: Vec<String> = BASES
        .iter()
        .chain(LOCAL_BASES.iter())
        .map(|one| (*one).to_string())
        .collect();
    if let Some(branch) = branch {
        asked.push(format!("refs/heads/{branch}"));
        asked.push(format!("refs/remotes/origin/{branch}"));
    }
    let mut args = vec![
        "for-each-ref",
        "--format=%(objectname)%00%(refname)%00%(symref)",
    ];
    args.extend(asked.iter().map(String::as_str));
    let said = ran(root, &args)?;
    if !said.fine() || said.cut {
        return None;
    }
    Some(
        said.said
            .lines()
            .filter_map(|line| {
                let mut parts = line.split('\0');
                let at = parts.next()?.trim();
                let name = parts.next()?.trim();
                let target = parts.next().map(str::trim).filter(|one| !one.is_empty());
                (is_hash(at) && asked.iter().any(|one| one == name)).then(|| {
                    let found = Ref {
                        at: at.to_string(),
                        target: target.map(str::to_string),
                    };
                    (name.to_string(), found)
                })
            })
            .collect(),
    )
}

fn resolved(root: &Path, commit: &str) -> Option<Option<String>> {
    let asked = format!("{commit}^{{commit}}");
    let said = ran(root, &["rev-parse", "--verify", "--quiet", &asked])?;
    match said.code {
        Some(0) => Some(Some(said.said.trim().to_string()).filter(|one| is_hash(one))),
        Some(1) => Some(None),
        _ => None,
    }
}

fn left_right(root: &Path, left: &str, right: &str) -> Option<(u64, u64)> {
    let range = format!("{left}...{right}");
    let said = ran(root, &["rev-list", "--left-right", "--count", &range])?;
    if !said.fine() {
        return None;
    }
    let mut counts = said.said.split_whitespace().map(str::parse::<u64>);
    Some((counts.next()?.ok()?, counts.next()?.ok()?))
}

fn short(name: &str) -> String {
    name.strip_prefix("refs/remotes/")
        .or_else(|| name.strip_prefix("refs/heads/"))
        .unwrap_or(name)
        .to_string()
}

fn logged(root: &Path, range: &str) -> Option<Vec<Commit>> {
    let most = format!("--max-count={COMMITS_AT_MOST}");
    let said = ran(
        root,
        &[
            "-c",
            "core.quotepath=false",
            "-c",
            "log.showSignature=false",
            "-c",
            "i18n.logOutputEncoding=UTF-8",
            "log",
            "--no-color",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--name-status",
            "-z",
            &most,
            FORMAT,
            range,
            "--",
        ],
    )?;
    said.fine().then(|| parsed(&said.said, said.cut))
}

pub fn parsed(said: &str, cut: bool) -> Vec<Commit> {
    let mut found: Vec<Commit> = said.split(RECORD).skip(1).filter_map(commit_of).collect();
    if cut {
        found.pop();
    }
    found
}

fn commit_of(record: &str) -> Option<Commit> {
    let mut parts = record.splitn(5, FIELD);
    let hash = parts.next()?.trim();
    if !is_hash(hash) {
        return None;
    }
    let author = parts.next()?.trim().to_string();
    let at = parts.next()?.trim().parse::<Timestamp>().ok();
    let message: String = parts.next()?.chars().take(MESSAGE_AT_MOST).collect();
    let (files, more_files) = files_of(parts.next().unwrap_or_default());
    let message = message.trim();
    let (subject, body) = message.split_once('\n').unwrap_or((message, ""));
    Some(Commit {
        hash: hash.to_string(),
        subject: subject.trim().to_string(),
        body: body.trim().to_string(),
        author,
        at,
        files,
        more_files,
    })
}

fn files_of(said: &str) -> (Vec<File>, usize) {
    let mut words = said
        .split('\0')
        .map(|one| one.trim_matches('\n'))
        .filter(|one| !one.is_empty());
    let mut files = Vec::new();
    let mut more = 0;
    while let (Some(status), Some(path)) = (words.next(), words.next()) {
        if files.len() < FILES_AT_MOST {
            files.push(File {
                path: path.to_string(),
                change: change_of(status),
            });
        } else {
            more += 1;
        }
    }
    (files, more)
}

fn change_of(status: &str) -> Change {
    match status.chars().next() {
        Some('A') => Change::Added,
        Some('M') => Change::Modified,
        Some('D') => Change::Deleted,
        Some('T') => Change::TypeChanged,
        _ => Change::Other,
    }
}

#[cfg(test)]
#[path = "commits_test.rs"]
mod tests;
