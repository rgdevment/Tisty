use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const WAITED_AT_MOST: Duration = Duration::from_millis(1_500);
const LOOKED_EVERY: Duration = Duration::from_millis(10);
const SHORT_COMMIT: usize = 7;
const BRANCH_AT_MOST: usize = 48;
/// Where a branch that never had an upstream is measured from: the remote's own main line. A gone
/// upstream is not measured: that branch was pushed and merged, maybe squashed, so its commits
/// never reach the main line and would stay pending forever.
const BASES: [&str; 3] = [
    "refs/remotes/origin/HEAD",
    "refs/remotes/origin/main",
    "refs/remotes/origin/master",
];

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tree {
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub upstream: Option<String>,
    pub tracked: bool,
    pub ahead: u64,
    pub behind: u64,
    pub uncommitted: usize,
}

pub fn here(cwd: &str) -> Option<Tree> {
    let cwd = cwd.trim();
    if cwd.is_empty() || !Path::new(cwd).is_dir() {
        return None;
    }
    let mut tree = read(&status(cwd)?)?;
    if tree.upstream.is_none() && tree.commit.is_some() {
        tree.ahead = off_base(cwd).unwrap_or(0);
    }
    Some(tree)
}

/// Commits on HEAD that the remote's main line does not hold: work that lives only here.
fn off_base(cwd: &str) -> Option<u64> {
    BASES.iter().find_map(|base| {
        let range = format!("{base}..HEAD");
        match ran(cwd, &["rev-list", "--count", &range])? {
            (Some(0), said) => said.trim().parse().ok(),
            _ => None,
        }
    })
}

pub fn read(said: &str) -> Option<Tree> {
    let mut tree = Tree::default();
    let mut headed = false;
    for line in said.lines() {
        if let Some(header) = line.strip_prefix("# ") {
            let (key, value) = header.split_once(' ').unwrap_or((header, ""));
            let value = value.trim();
            match key {
                "branch.oid" => {
                    headed = true;
                    tree.commit = (value != "(initial)" && !value.is_empty())
                        .then(|| value.chars().take(SHORT_COMMIT).collect());
                }
                "branch.head" => {
                    tree.branch =
                        (value != "(detached)" && !value.is_empty()).then(|| value.to_string());
                }
                "branch.upstream" if !value.is_empty() => {
                    tree.upstream = Some(value.to_string());
                }
                "branch.ab" => {
                    tree.tracked = true;
                    let mut counts = value.split_whitespace();
                    tree.ahead = counted(counts.next(), '+');
                    tree.behind = counted(counts.next(), '-');
                }
                _ => {}
            }
        } else if ["1 ", "2 ", "u ", "? "]
            .iter()
            .any(|kind| line.starts_with(kind))
        {
            tree.uncommitted += 1;
        }
    }
    headed.then_some(tree)
}

impl Tree {
    pub fn said(&self) -> String {
        let head = match (&self.branch, &self.commit) {
            (Some(branch), Some(commit)) => format!("{} at {commit}", clipped(branch)),
            (None, Some(commit)) => format!("detached at {commit}"),
            (Some(branch), None) => format!("{}, no commits yet", clipped(branch)),
            (None, None) => "no commits yet".to_string(),
        };
        let mut parts = vec![head, self.uncommitted_said()];
        if self.branch.is_some() && self.commit.is_some() {
            parts.push(self.upstream_said());
        }
        format!("Git in this folder now: {}.", parts.join(", "))
    }

    fn uncommitted_said(&self) -> String {
        match self.uncommitted {
            0 => "nothing uncommitted".to_string(),
            1 => "1 file uncommitted".to_string(),
            many => format!("{many} files uncommitted"),
        }
    }

    fn upstream_said(&self) -> String {
        let off = match self.ahead {
            0 => None,
            1 => Some("1 commit not on the remote's main branch".to_string()),
            many => Some(format!("{many} commits not on the remote's main branch")),
        };
        if self.upstream.is_none() {
            return match off {
                Some(off) => format!("no upstream set, {off}"),
                None => "no upstream set, so pushed or not is unknown".to_string(),
            };
        }
        if !self.tracked {
            return "its upstream is gone".to_string();
        }
        let ahead = match self.ahead {
            0 => None,
            1 => Some("1 commit not pushed".to_string()),
            many => Some(format!("{many} commits not pushed")),
        };
        let behind =
            (self.behind > 0).then(|| format!("{} behind upstream at last fetch", self.behind));
        match (ahead, behind) {
            (None, None) => "nothing to push".to_string(),
            (Some(ahead), None) => ahead,
            (None, Some(behind)) => behind,
            (Some(ahead), Some(behind)) => format!("{ahead}, {behind}"),
        }
    }
}

fn clipped(branch: &str) -> String {
    match branch.char_indices().nth(BRANCH_AT_MOST) {
        Some((at, _)) => format!("{}…", &branch[..at]),
        None => branch.to_string(),
    }
}

fn counted(said: Option<&str>, sign: char) -> u64 {
    said.and_then(|one| one.strip_prefix(sign))
        .and_then(|one| one.parse().ok())
        .unwrap_or(0)
}

pub fn has_commit(cwd: &str, commit: &str) -> Option<bool> {
    if commit.is_empty() || !commit.bytes().all(|one| one.is_ascii_hexdigit()) {
        return None;
    }
    let asked = format!("{commit}^{{commit}}");
    match ran(cwd, &["rev-parse", "--verify", "--quiet", &asked])?.0 {
        Some(0) => Some(true),
        Some(1) => Some(false),
        _ => None,
    }
}

fn status(cwd: &str) -> Option<String> {
    let (code, said) = ran(
        cwd,
        &[
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "status",
            "--porcelain=v2",
            "--branch",
        ],
    )?;
    (code == Some(0)).then_some(said)
}

fn ran(cwd: &str, args: &[&str]) -> Option<(Option<i32>, String)> {
    let mut command = Command::new("git");
    command
        .args(args)
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let mut child = command.spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (tell, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut said = Vec::new();
        let _ = tell.send(out.read_to_end(&mut said).ok().map(|_| said));
    });
    let started = Instant::now();
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() < WAITED_AT_MOST => std::thread::sleep(LOOKED_EVERY),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let code = ended?.code();
    let left = WAITED_AT_MOST.saturating_sub(started.elapsed()) + LOOKED_EVERY;
    let said = heard.recv_timeout(left).ok()??;
    Some((code, String::from_utf8(said).ok()?))
}

#[cfg(test)]
#[path = "tree_test.rs"]
mod tests;
