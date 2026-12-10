use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

const FOLDER: &str = "hook-runs";
const OPEN: &str = "open";
const LINES: &str = "jsonl";
const KEPT_DAYS: i64 = 30;
const TOOL_AT_MOST: usize = 64;
const NAME_AT_MOST: usize = 128;
const OPEN_AT_MOST: u64 = 4 * 1024;
const PRINT_AT_MOST: usize = 12;
const VERSION: u32 = 1;
const OVER_AFTER: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Ran,
    Failed,
    TimedOut,
    CutByAgent,
    Changed,
    Unregistered,
    NotAllowed,
    NoInterpreter,
    NotStarted,
    DistroUnread,
    TurnedOff,
}

impl Outcome {
    pub fn unchecked(self) -> bool {
        self != Self::Ran
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Ran => "ran",
            Self::Failed => "failed",
            Self::TimedOut => "timed-out",
            Self::CutByAgent => "cut-by-agent",
            Self::Changed => "changed",
            Self::Unregistered => "unregistered",
            Self::NotAllowed => "not-allowed",
            Self::NoInterpreter => "no-interpreter",
            Self::NotStarted => "not-started",
            Self::DistroUnread => "distro-unread",
            Self::TurnedOff => "turned-off",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub v: u32,
    pub id: String,
    pub at: jiff::Timestamp,
    pub hook: String,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distro: Option<String>,
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    pub outcome: Outcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub took_ms: Option<u64>,
    pub timeout_s: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Whether it stopped a `before-tool` call or handed a `stop` turn back; left out where Tisty sees no effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acted: Option<bool>,
    /// Whether, when it acted, it gave the agent a reason of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoke: Option<bool>,
    /// The script's own time, apart from Tisty's start around it in `took_ms`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_ms: Option<u64>,
}

impl Run {
    pub fn asked(at: jiff::Timestamp, hook: &str, agent: &str, event: &str) -> Self {
        Self {
            v: VERSION,
            id: ulid::Ulid::generate().to_string(),
            at,
            hook: bounded(hook, NAME_AT_MOST),
            agent: bounded(agent, NAME_AT_MOST),
            distro: None,
            event: bounded(event, NAME_AT_MOST),
            tool: None,
            outcome: Outcome::CutByAgent,
            code: None,
            took_ms: None,
            timeout_s: 0,
            budget_ms: None,
            published: None,
            version: None,
            acted: None,
            spoke: None,
            script_ms: None,
        }
    }

    pub fn with_tool(mut self, tool: Option<&str>) -> Self {
        self.tool = tool
            .map(|one| bounded(one, TOOL_AT_MOST))
            .filter(|one| !one.is_empty());
        self
    }

    fn over_by(&self) -> Option<jiff::Timestamp> {
        let allowed = Duration::from_secs(u64::from(self.timeout_s))
            + crate::agents::hook_run::SLACK
            + OVER_AFTER;
        self.at
            .checked_add(jiff::SignedDuration::try_from(allowed).ok()?)
            .ok()
    }
}

/// The yes a call ran under, by the first characters of that yes's print.
pub fn version_of(print: &str) -> Option<String> {
    Some(bounded(print, PRINT_AT_MOST)).filter(|one| !one.is_empty())
}

fn bounded(said: &str, most: usize) -> String {
    said.chars()
        .filter(|one| one.is_ascii_alphanumeric() || "_-.:@".contains(*one))
        .take(most)
        .collect()
}

pub struct Open {
    at: PathBuf,
}

// Left as `cut-by-agent` before the script starts: if the agent kills Tisty, it is the only trace.
pub fn begin(cache: &Path, run: &Run) -> Option<Open> {
    let folder = cache.join(FOLDER).join(OPEN);
    std::fs::create_dir_all(&folder).ok()?;
    let at = folder.join(format!("{}.json", bounded(&run.id, NAME_AT_MOST)));
    let said = serde_json::to_vec(run).ok()?;
    std::fs::write(&at, said).ok()?;
    Some(Open { at })
}

pub fn end(cache: &Path, open: Option<Open>, run: &Run) {
    if !kept(cache, run) {
        return;
    }
    if let Some(open) = open {
        let _ = std::fs::remove_file(open.at);
    }
}

pub fn kept(cache: &Path, run: &Run) -> bool {
    let Ok(mut line) = serde_json::to_string(run) else {
        return false;
    };
    line.push('\n');
    let folder = cache.join(FOLDER);
    if std::fs::create_dir_all(&folder).is_err() {
        return false;
    }
    let at = folder.join(day_file(run.at));
    let made = std::fs::OpenOptions::new()
        .append(true)
        .create_new(true)
        .open(&at);
    let opened = match made {
        Ok(file) => {
            let _ = crate::paths::ours_alone(&folder);
            pruned(&folder, run.at);
            Ok(file)
        }
        Err(_) => std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&at),
    };
    // One write per line, so calls kept at once never mix.
    opened.is_ok_and(|mut file| file.write_all(line.as_bytes()).is_ok())
}

pub fn swept(cache: &Path, now: jiff::Timestamp) {
    for (at, run) in open_runs(cache) {
        if run.over_by().is_none_or(|over| over > now) {
            continue;
        }
        // Whoever renames it first keeps it, so two sweeps never keep one call twice.
        let claimed = at.with_extension(format!("swept-{}", std::process::id()));
        if std::fs::rename(&at, &claimed).is_ok() && kept(cache, &run) {
            let _ = std::fs::remove_file(claimed);
        }
    }
}

pub fn read(cache: &Path, since: jiff::Timestamp) -> Vec<Run> {
    let first = day_file(since);
    let mut days: Vec<PathBuf> = std::fs::read_dir(cache.join(FOLDER))
        .into_iter()
        .flatten()
        .flatten()
        .map(|one| one.path())
        .filter(|one| one.extension().is_some_and(|ext| ext == LINES))
        .filter(|one| named_from(one, &first))
        .collect();
    days.sort();
    let now = jiff::Timestamp::now();
    let mut runs: Vec<Run> = read_days(&days)
        .into_iter()
        .chain(
            open_runs(cache)
                .into_iter()
                .map(|(_, run)| run)
                .filter(|run| run.over_by().is_some_and(|over| over <= now)),
        )
        .filter(|run| run.at >= since)
        .collect();
    runs.sort_by(|one, other| one.at.cmp(&other.at).then(one.id.cmp(&other.id)));
    runs.dedup_by(|one, other| one.id == other.id);
    runs
}

// A month of a hook on every tool is half a million lines; the window keeps at most a month of days.
fn read_days(days: &[PathBuf]) -> Vec<Run> {
    std::thread::scope(|scope| {
        let reading: Vec<_> = days
            .iter()
            .map(|day| {
                std::thread::Builder::new()
                    .spawn_scoped(scope, move || day_runs(day))
                    .map_err(|_| day_runs(day))
            })
            .collect();
        let mut runs = Vec::new();
        for one in reading {
            let mut day = match one {
                Ok(parsing) => parsing
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
                Err(parsed) => parsed,
            };
            runs.append(&mut day);
        }
        runs
    })
}

fn day_runs(day: &Path) -> Vec<Run> {
    std::fs::read_to_string(day)
        .map(|text| {
            text.lines()
                .filter_map(|line| serde_json::from_str::<Run>(line).ok())
                .collect()
        })
        .unwrap_or_default()
}

fn named_from(path: &Path, first: &str) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name >= first)
}

fn open_runs(cache: &Path) -> Vec<(PathBuf, Run)> {
    std::fs::read_dir(cache.join(FOLDER).join(OPEN))
        .into_iter()
        .flatten()
        .flatten()
        .map(|one| one.path())
        .filter(|one| one.extension().is_some_and(|ext| ext == "json"))
        .filter(|one| std::fs::metadata(one).is_ok_and(|meta| meta.len() <= OPEN_AT_MOST))
        .filter_map(|one| {
            let run = serde_json::from_slice::<Run>(&std::fs::read(&one).ok()?).ok()?;
            Some((one, run))
        })
        .collect()
}

fn day_file(at: jiff::Timestamp) -> String {
    format!(
        "{}.{LINES}",
        at.to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .strftime("%Y-%m-%d")
    )
}

fn pruned(folder: &Path, now: jiff::Timestamp) {
    let Ok(oldest) = now.checked_sub(jiff::SignedDuration::from_hours(24 * KEPT_DAYS)) else {
        return;
    };
    let oldest = day_file(oldest);
    for one in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = one.path();
        let old = path.extension().is_some_and(|ext| ext == LINES) && !named_from(&path, &oldest);
        if old {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
#[path = "hook_runs_test.rs"]
mod tests;
