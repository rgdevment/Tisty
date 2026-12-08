use std::collections::BTreeMap;

use serde::Serialize;

use crate::hook_runs::{Outcome, Run};

pub const DAYS: i64 = 30;
const RECENT_DAYS: i64 = 7;
// A mended hook stops looking slow within days, while a month of runs keeps the measure steady.
const HALF_LIFE_DAYS: f64 = 7.0;
const TYPICAL: f64 = 0.5;
const SLOW: f64 = 0.9;
const NEAR: f64 = 0.8;
const ENOUGH: u32 = 5;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub timed_out: u32,
    pub cut_by_agent: u32,
    pub failed: u32,
    pub changed: u32,
    pub no_interpreter: u32,
    pub not_started: u32,
    pub unregistered: u32,
    pub distro_unread: u32,
    pub not_allowed: u32,
    pub turned_off: u32,
    pub published: u32,
}

impl Counts {
    fn add(&mut self, run: &Run) {
        let slot = match run.outcome {
            Outcome::Ran => return,
            Outcome::Failed => &mut self.failed,
            Outcome::TimedOut => &mut self.timed_out,
            Outcome::CutByAgent => &mut self.cut_by_agent,
            Outcome::Changed => &mut self.changed,
            Outcome::Unregistered => &mut self.unregistered,
            Outcome::NotAllowed => &mut self.not_allowed,
            Outcome::NoInterpreter => &mut self.no_interpreter,
            Outcome::NotStarted => &mut self.not_started,
            Outcome::DistroUnread => &mut self.distro_unread,
            Outcome::TurnedOff => &mut self.turned_off,
        };
        *slot += 1;
        if run.published == Some(true) {
            self.published += 1;
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Times {
    pub calls: u32,
    pub timed: u32,
    pub typical_ms: Option<u64>,
    pub slow_ms: Option<u64>,
    pub slow_share: Option<f64>,
    pub timeout_s: Option<u32>,
    pub unchecked: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub name: Option<String>,
    #[serde(flatten)]
    pub times: Times,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Warning {
    pub slow: bool,
    pub unchecked: u32,
    pub most: Option<&'static str>,
    pub last: Option<jiff::Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Meter {
    pub hook: String,
    #[serde(flatten)]
    pub times: Times,
    pub counts: Counts,
    pub tools: Vec<Part>,
    pub seats: Vec<Part>,
    pub versions: Vec<Part>,
    pub version: Option<String>,
    pub last: jiff::Timestamp,
    pub warning: Option<Warning>,
}

// A shut door or an agent without its yes is the person's choice, not something amiss.
fn amiss(outcome: Outcome) -> bool {
    outcome.unchecked() && !matches!(outcome, Outcome::NotAllowed | Outcome::TurnedOff)
}

fn took(run: &Run) -> Option<u64> {
    match run.outcome {
        Outcome::Ran | Outcome::Failed => run.took_ms,
        Outcome::TimedOut => run.took_ms.or(Some(u64::from(run.timeout_s) * 1000)),
        _ => None,
    }
}

fn weight(run: &Run, now: jiff::Timestamp) -> f64 {
    let days = now.duration_since(run.at).as_secs_f64().max(0.0) / 86_400.0;
    0.5_f64.powf(days / HALF_LIFE_DAYS)
}

fn quantile(mut values: Vec<(f64, f64)>, share: f64) -> Option<f64> {
    values.retain(|(value, weight)| value.is_finite() && *weight > 0.0);
    values.sort_by(|one, other| one.0.total_cmp(&other.0));
    let total: f64 = values.iter().map(|(_, weight)| weight).sum();
    if total <= 0.0 {
        return None;
    }
    let mut seen = 0.0;
    for (value, weight) in &values {
        seen += weight;
        if seen >= share * total {
            return Some(*value);
        }
    }
    values.last().map(|(value, _)| *value)
}

fn counted(many: usize) -> u32 {
    u32::try_from(many).unwrap_or(u32::MAX)
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn times(runs: &[&Run], now: jiff::Timestamp) -> Times {
    let mut spans = Vec::new();
    let mut shares = Vec::new();
    for run in runs {
        let Some(ms) = took(run) else { continue };
        let weight = weight(run, now);
        spans.push((ms as f64, weight));
        if run.timeout_s > 0 {
            shares.push((ms as f64 / (f64::from(run.timeout_s) * 1000.0), weight));
        }
    }
    let ms = |value: Option<f64>| value.map(|one| one.round().max(0.0) as u64);
    Times {
        calls: counted(runs.len()),
        timed: counted(spans.len()),
        typical_ms: ms(quantile(spans.clone(), TYPICAL)),
        slow_ms: ms(quantile(spans, SLOW)),
        slow_share: quantile(shares, SLOW),
        timeout_s: runs
            .iter()
            .rev()
            .map(|run| run.timeout_s)
            .find(|seconds| *seconds > 0),
        unchecked: counted(runs.iter().filter(|run| amiss(run.outcome)).count()),
    }
}

fn parts<'a>(
    runs: &[&'a Run],
    now: jiff::Timestamp,
    key: impl Fn(&Run) -> Option<&str>,
) -> Vec<Part> {
    let mut by: BTreeMap<Option<&str>, Vec<&'a Run>> = BTreeMap::new();
    for run in runs {
        by.entry(key(run)).or_default().push(run);
    }
    if by.len() < 2 {
        return Vec::new();
    }
    by.into_iter()
        .map(|(name, runs)| Part {
            name: name.map(str::to_string),
            times: times(&runs, now),
        })
        .collect()
}

fn warning(times: &Times, runs: &[&Run], now: jiff::Timestamp) -> Option<Warning> {
    let since = now
        .checked_sub(jiff::SignedDuration::from_hours(24 * RECENT_DAYS))
        .ok()?;
    let recent: Vec<&Run> = runs
        .iter()
        .copied()
        .filter(|run| run.at >= since && amiss(run.outcome))
        .collect();
    let slow = times.timed >= ENOUGH && times.slow_share.is_some_and(|share| share >= NEAR);
    if !slow && recent.is_empty() {
        return None;
    }
    let mut tally: BTreeMap<&'static str, u32> = BTreeMap::new();
    for run in &recent {
        *tally.entry(run.outcome.word()).or_default() += 1;
    }
    let most = tally
        .into_iter()
        .max_by(|one, other| one.1.cmp(&other.1).then(other.0.cmp(one.0)))
        .map(|(word, _)| word);
    Some(Warning {
        slow,
        unchecked: counted(recent.len()),
        most,
        last: recent.iter().map(|run| run.at).max(),
    })
}

pub fn measured(runs: &[Run], now: jiff::Timestamp) -> Vec<Meter> {
    let mut by: BTreeMap<&str, Vec<&Run>> = BTreeMap::new();
    for run in runs {
        by.entry(run.hook.as_str()).or_default().push(run);
    }
    by.into_iter()
        .filter_map(|(hook, mut runs)| {
            runs.sort_by_key(|one| one.at);
            let last = runs.last()?.at;
            // A line kept before calls said their version is of none in particular, never an older one.
            let versioned: Vec<&Run> = runs
                .iter()
                .copied()
                .filter(|run| run.version.is_some())
                .collect();
            let times = times(&runs, now);
            let mut counts = Counts::default();
            for run in &runs {
                counts.add(run);
            }
            Some(Meter {
                hook: hook.to_string(),
                warning: warning(&times, &runs, now),
                tools: parts(&runs, now, |run| run.tool.as_deref()),
                seats: parts(&runs, now, |run| run.distro.as_deref()),
                versions: parts(&versioned, now, |run| run.version.as_deref()),
                version: versioned.last().and_then(|run| run.version.clone()),
                times,
                counts,
                last,
            })
        })
        .collect()
}

pub fn read(cache: &std::path::Path, now: jiff::Timestamp) -> Vec<Meter> {
    let Ok(since) = now.checked_sub(jiff::SignedDuration::from_hours(24 * DAYS)) else {
        return Vec::new();
    };
    measured(&crate::hook_runs::read(cache, since), now)
}

#[cfg(test)]
#[path = "hook_meter_test.rs"]
mod tests;
