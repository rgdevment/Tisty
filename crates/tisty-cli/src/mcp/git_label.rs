use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::local_git::{Said, Standing, found, standing};
use tisty_core::model::{Record, RecordKind, TaskId};
use tisty_core::record_link;

static WARNED: Mutex<BTreeSet<TaskId>> = Mutex::new(BTreeSet::new());

const READ_FOR: Duration = Duration::from_millis(400);
const RECORDS_READ: usize = 3;
pub(crate) const AS_OF: &str = "git on this computer, as of its last `git fetch`";

#[derive(Debug, Clone, Default)]
pub(crate) struct Asked {
    pub repo: Option<String>,
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub url: Option<String>,
}

impl Asked {
    pub fn of(record: &Record) -> Self {
        Self {
            repo: record.repo.clone(),
            branch: record.branch.clone(),
            commit: record.commit.clone(),
            url: record.url.clone(),
        }
    }

    fn linked(&self) -> Option<record_link::Link> {
        self.url.as_deref().and_then(record_link::read)
    }
}

/// One allowance for a whole answer: three records at most, read within 400 ms.
pub(crate) struct Reader {
    cache: PathBuf,
    deadline: Instant,
    left: usize,
}

impl Reader {
    pub fn new(paths: &Paths) -> Self {
        Self {
            cache: paths.cache().to_path_buf(),
            deadline: Instant::now() + read_for(),
            left: RECORDS_READ,
        }
    }

    pub fn record(&mut self, record: &Record) -> Option<Standing> {
        match record.kind == RecordKind::Pr && record.stage.open() {
            true => self.read(&Asked::of(record)),
            false => None,
        }
    }

    pub fn read(&mut self, asked: &Asked) -> Option<Standing> {
        let linked = asked.linked();
        let repo = linked
            .as_ref()
            .and_then(|one| one.repo.clone())
            .or_else(|| asked.repo.clone())?;
        if asked.branch.is_none() && asked.commit.is_none() && asked.url.is_none() {
            return None;
        }
        let root = found(&self.cache, &repo)?;
        self.left = self.left.checked_sub(1)?;
        if Instant::now() >= self.deadline {
            return Some(Standing {
                said: Said::Unchecked,
                dirty_in: None,
            });
        }
        Some(standing(
            &root,
            asked.branch.as_deref(),
            asked.commit.as_deref(),
            linked.and_then(|one| one.number),
            self.deadline,
        ))
    }
}

pub(crate) fn label(read: &Standing) -> String {
    let said = match &read.said {
        Said::NotPushed(n) => format!("on this computer: {n} commit(s) not pushed"),
        Said::Merged => "merged into main".to_string(),
        Said::Gone => "gone from the remote: probably merged or closed".to_string(),
        Said::Pushed => "pushed".to_string(),
        Said::Renamed(name) => format!("the branch is now named {name}"),
        Said::Unchecked => "not checked".to_string(),
    };
    match &read.dirty_in {
        Some(at) => format!(
            "{said}; uncommitted changes in the worktree {}",
            at.display()
        ),
        None => said,
    }
}

pub(crate) fn kept(read: &Standing) -> Value {
    let mut kept = json!({
        "said": match &read.said {
            Said::NotPushed(_) => "not_pushed",
            Said::Merged => "merged",
            Said::Gone => "gone",
            Said::Pushed => "pushed",
            Said::Renamed(_) => "renamed",
            Said::Unchecked => "unchecked",
        },
    });
    match &read.said {
        Said::NotPushed(n) => kept["commits"] = json!(n),
        Said::Renamed(name) => kept["branch"] = json!(name),
        _ => {}
    }
    if let Some(at) = &read.dirty_in {
        kept["dirty_in"] = json!(at.display().to_string());
    }
    kept
}

// A test on a busy machine sets its own allowance; the person's stays at 400 ms.
fn read_for() -> Duration {
    std::env::var("TISTY_GIT_READ_MS")
        .ok()
        .and_then(|said| said.trim().parse().ok())
        .map_or(READ_FOR, Duration::from_millis)
}

pub(crate) fn left_here(read: &Standing) -> bool {
    matches!(read.said, Said::NotPushed(_)) || read.dirty_in.is_some()
}

pub(crate) fn added(mut answer: Value, line: &str, git: Value) -> Value {
    if let Some(text) = answer["content"][0]["text"].as_str() {
        answer["content"][0]["text"] = json!(format!("{text}{line}"));
    }
    if let Some(said) = answer["structuredContent"]["said"].as_str() {
        answer["structuredContent"]["said"] = json!(format!("{said}{line}"));
    }
    if answer["structuredContent"].is_object() {
        answer["structuredContent"]["git"] = git;
    }
    answer
}

impl Reader {
    pub fn on_line(&mut self, record: &Record, said: &mut String, kept: &mut Value) -> bool {
        let Some(read) = self.record(record) else {
            return false;
        };
        said.push_str(&format!(" — git: {}", label(&read)));
        kept["git"] = self::kept(&read);
        true
    }
}

/// A `why` counts only once the warning was shown, so what is open is seen before it is waved off.
pub(crate) fn warned_before(task: TaskId) -> bool {
    WARNED.lock().is_ok_and(|warned| warned.contains(&task))
}

pub(crate) fn warned(task: TaskId) {
    if let Ok(mut warned) = WARNED.lock() {
        warned.insert(task);
    }
}

pub(crate) fn filed(paths: &Paths, asked: Option<Asked>, answer: Value) -> Value {
    let Some(read) = asked.and_then(|one| Reader::new(paths).read(&one)) else {
        return answer;
    };
    let line = format!(" Git: {} ({AS_OF}).", label(&read));
    added(answer, &line, kept(&read))
}

#[cfg(test)]
#[path = "git_label_test.rs"]
mod tests;
