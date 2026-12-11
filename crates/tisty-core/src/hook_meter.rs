use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::hook_runs::{Call, Calls, Outcome, Run};

pub mod score;

pub use score::{Declared, Graded, Score, Signal, SignalKind};

pub const DAYS: i64 = 30;
const RECENT_DAYS: i64 = 7;
// A mended hook stops looking slow within days, while a month of runs keeps the measure steady.
const HALF_LIFE_DAYS: f64 = 7.0;
const TYPICAL: f64 = 0.5;
const SLOW: f64 = 0.9;
const NEAR: f64 = 0.8;
const ENOUGH: u32 = 5;
const TYPICAL_ENOUGH: usize = 5;
const SLOW_ENOUGH: usize = 10;
const TOP_TOOLS: usize = 3;
const SLOWEST: usize = 3;
const BLOCKS: i32 = 2;
const BEFORE_TOOL: &str = "before-tool";
const AFTER_TOOL: &str = "after-tool";
const STOP: &str = "stop";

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
    fn add(&mut self, run: Call) {
        let slot = match run.outcome() {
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
        if run.published() == Some(true) {
            self.published += 1;
        }
    }
}

/// `calls` and `unchecked` cover the window; the times, the version that runs now.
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

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub name: Option<String>,
    #[serde(flatten)]
    pub times: Times,
    pub ran: u32,
    pub total_ms: u64,
    pub acted: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rest {
    pub tools: u32,
    pub calls: u32,
    pub total_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub day: String,
    pub calls: u32,
    pub unchecked: u32,
    pub acted: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Slow {
    pub at: jiff::Timestamp,
    pub tool: Option<String>,
    pub took_ms: u64,
    pub acted: bool,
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
    pub ran: u32,
    pub total_ms: u64,
    pub acted: u32,
    pub first: jiff::Timestamp,
    pub days: Vec<Day>,
    pub slowest: Vec<Slow>,
    pub tools: Vec<Tool>,
    pub tools_rest: Option<Rest>,
    pub seats: Vec<Part>,
    pub versions: Vec<Part>,
    pub version: Option<String>,
    pub last: jiff::Timestamp,
    pub warning: Option<Warning>,
    pub score: Option<Score>,
}

// A shut door or an agent without its yes is the person's choice, not something amiss.
fn amiss(outcome: Outcome) -> bool {
    outcome.unchecked() && !matches!(outcome, Outcome::NotAllowed | Outcome::TurnedOff)
}

fn ran(run: Call) -> bool {
    matches!(
        run.outcome(),
        Outcome::Ran | Outcome::Failed | Outcome::TimedOut
    )
}

fn heard(event: &str) -> bool {
    event == BEFORE_TOOL || event == STOP
}

fn on_tools(event: &str) -> bool {
    event == BEFORE_TOOL || event == AFTER_TOOL
}

fn ended_two(run: Call) -> bool {
    run.outcome() == Outcome::Ran && run.code() == Some(BLOCKS)
}

// A line kept before runs said whether they acted reads an answer of 2 where it counts as acting.
fn acted(run: Call) -> bool {
    run.acted()
        .unwrap_or_else(|| ended_two(run) && heard(run.event()))
}

fn spoke(run: Call) -> Option<bool> {
    run.spoke()
}

fn took(run: Call) -> Option<u64> {
    match run.outcome() {
        Outcome::Ran | Outcome::Failed => run.took_ms(),
        Outcome::TimedOut => run.took_ms().or(Some(u64::from(run.timeout_s()) * 1000)),
        _ => None,
    }
}

fn weight(run: Call, now: jiff::Timestamp) -> f64 {
    let days = now.duration_since(run.at()).as_secs_f64().max(0.0) / 86_400.0;
    0.5_f64.powf(days / HALF_LIFE_DAYS)
}

fn quantiles<const N: usize>(values: &[(f64, f64)], shares: [f64; N]) -> [Option<f64>; N] {
    let mut sorted: Vec<(f64, f64)> = values
        .iter()
        .copied()
        .filter(|(value, weight)| value.is_finite() && *weight > 0.0)
        .collect();
    sorted.sort_by(|one, other| one.0.total_cmp(&other.0));
    let total: f64 = sorted.iter().map(|(_, weight)| weight).sum();
    shares.map(|share| {
        if total <= 0.0 {
            return None;
        }
        let mut seen = 0.0;
        for (value, weight) in &sorted {
            seen += weight;
            if seen >= share * total {
                return Some(*value);
            }
        }
        sorted.last().map(|(value, _)| *value)
    })
}

fn quantile(values: &[(f64, f64)], share: f64) -> Option<f64> {
    let [one] = quantiles(values, [share]);
    one
}

fn counted(many: usize) -> u32 {
    u32::try_from(many).unwrap_or(u32::MAX)
}

// A call refused before Tisty read the yes names no version: it belongs to the one running then,
// and lines kept before calls named theirs belong to the one declared.
fn of_version<'a>(runs: &[Call<'a>], version: Option<&str>) -> Vec<Call<'a>> {
    let Some(version) = version.filter(|_| runs.iter().any(|run| run.version().is_some())) else {
        return runs.to_vec();
    };
    let Some(since) = runs
        .iter()
        .find(|run| run.version() == Some(version))
        .map(|run| run.at())
    else {
        return Vec::new();
    };
    runs.iter()
        .copied()
        .filter(|run| match run.version() {
            Some(one) => one == version,
            None => run.at() >= since,
        })
        .collect()
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn times(window: &[Call], version: &[Call], now: jiff::Timestamp) -> Times {
    let mut spans = Vec::new();
    let mut shares = Vec::new();
    for run in version {
        let Some(ms) = took(*run) else { continue };
        let weight = weight(*run, now);
        spans.push((ms as f64, weight));
        if run.timeout_s() > 0 {
            shares.push((ms as f64 / (f64::from(run.timeout_s()) * 1000.0), weight));
        }
    }
    let ms = |value: Option<f64>| value.map(|one| one.round().max(0.0) as u64);
    let timed = spans.len();
    let [typical, slow] = match timed >= TYPICAL_ENOUGH {
        true => quantiles(&spans, [TYPICAL, SLOW]),
        false => [None, None],
    };
    let latest = |runs: &[Call]| {
        runs.iter()
            .rev()
            .map(|run| run.timeout_s())
            .find(|seconds| *seconds > 0)
    };
    Times {
        calls: counted(window.len()),
        timed: counted(timed),
        typical_ms: ms(typical),
        slow_ms: ms(slow.filter(|_| timed >= SLOW_ENOUGH)),
        slow_share: quantile(&shares, SLOW),
        timeout_s: latest(version).or_else(|| latest(window)),
        unchecked: counted(window.iter().filter(|run| amiss(run.outcome())).count()),
    }
}

type Group<'a> = (Option<&'a str>, Vec<Call<'a>>);

// Names are kept once, so a call's key tells its group without comparing the text.
fn grouped<'a>(
    runs: &[Call<'a>],
    key: fn(Call<'a>) -> Option<u32>,
    name: fn(Call<'a>) -> Option<&'a str>,
) -> Vec<Group<'a>> {
    let mut slots: Vec<Option<usize>> = Vec::new();
    let mut groups: Vec<Group<'a>> = Vec::new();
    for run in runs {
        let slot = key(*run).map_or(0, |one| one as usize + 1);
        if slot >= slots.len() {
            slots.resize(slot + 1, None);
        }
        let group = *slots[slot].get_or_insert_with(|| {
            groups.push((name(*run), Vec::new()));
            groups.len() - 1
        });
        groups[group].1.push(*run);
    }
    groups.sort_by(|one, other| one.0.cmp(&other.0));
    groups
}

fn seats(runs: &[Call], now: jiff::Timestamp) -> Vec<Part> {
    let by = grouped(runs, Call::distro_key, Call::distro);
    if by.len() < 2 {
        return Vec::new();
    }
    by.into_iter()
        .map(|(name, runs)| Part {
            name: name.map(str::to_string),
            times: times(&runs, &runs, now),
        })
        .collect()
}

// The latest call first, so the version that runs now heads the list and the one it replaced follows.
fn versions(runs: &[Call], now: jiff::Timestamp) -> Vec<Part> {
    let mut by: Vec<(jiff::Timestamp, Part)> = grouped(runs, Call::version_key, Call::version)
        .into_iter()
        .map(|(name, runs)| {
            let last = runs.iter().map(|run| run.at()).max().unwrap_or(now);
            let part = Part {
                name: name.map(str::to_string),
                times: times(&runs, &runs, now),
            };
            (last, part)
        })
        .collect();
    if by.len() < 2 {
        return Vec::new();
    }
    by.sort_by_key(|one| std::cmp::Reverse(one.0));
    by.into_iter().map(|(_, part)| part).collect()
}

fn total_ms(runs: &[Call]) -> u64 {
    runs.iter().filter_map(|run| took(*run)).sum()
}

fn tools(runs: &[Call], now: jiff::Timestamp) -> (Vec<Tool>, Option<Rest>) {
    let by = grouped(runs, Call::tool_key, Call::tool);
    if by.len() < 2 {
        return (Vec::new(), None);
    }
    let mut all: Vec<Tool> = by
        .into_iter()
        .map(|(name, runs)| Tool {
            name: name.map(str::to_string),
            times: times(&runs, &runs, now),
            ran: counted(runs.iter().filter(|run| ran(**run)).count()),
            total_ms: total_ms(&runs),
            acted: counted(runs.iter().filter(|run| acted(**run)).count()),
        })
        .collect();
    all.sort_by(|one, other| {
        other
            .total_ms
            .cmp(&one.total_ms)
            .then(other.ran.cmp(&one.ran))
            .then(one.name.cmp(&other.name))
    });
    let rest = all.split_off(TOP_TOOLS.min(all.len()));
    let rest = (!rest.is_empty()).then(|| Rest {
        tools: counted(rest.len()),
        calls: rest.iter().map(|tool| tool.ran).sum(),
        total_ms: rest.iter().map(|tool| tool.total_ms).sum(),
    });
    (all, rest)
}

// A zone's offset holds until its next transition, so a month of calls asks the zone a few times.
struct Local<'z> {
    zone: &'z jiff::tz::TimeZone,
    from: jiff::Timestamp,
    until: Option<jiff::Timestamp>,
    offset: Option<jiff::tz::Offset>,
}

impl Local<'_> {
    fn date(&mut self, at: jiff::Timestamp) -> jiff::civil::Date {
        let held = self.from <= at && self.until.is_none_or(|until| at < until);
        let offset = match self.offset.filter(|_| held) {
            Some(offset) => offset,
            None => {
                let offset = self.zone.to_offset(at);
                self.from = at;
                self.until = self.zone.following(at).next().map(|next| next.timestamp());
                *self.offset.insert(offset)
            }
        };
        offset.to_datetime(at).date()
    }
}

fn days(runs: &[Call], zone: &jiff::tz::TimeZone) -> Vec<Day> {
    let mut local = Local {
        zone,
        from: jiff::Timestamp::UNIX_EPOCH,
        until: None,
        offset: None,
    };
    let mut by: Vec<(jiff::civil::Date, Day)> = Vec::new();
    for run in runs {
        let date = local.date(run.at());
        let at = match by.iter().rposition(|(seen, _)| *seen == date) {
            Some(at) => at,
            None => {
                let day = date.strftime("%Y-%m-%d").to_string();
                by.push((
                    date,
                    Day {
                        day,
                        calls: 0,
                        unchecked: 0,
                        acted: 0,
                    },
                ));
                by.len() - 1
            }
        };
        let one = &mut by[at].1;
        one.calls += 1;
        one.unchecked += u32::from(amiss(run.outcome()));
        one.acted += u32::from(acted(*run));
    }
    let mut days: Vec<Day> = by.into_iter().map(|(_, day)| day).collect();
    days.sort_by(|one, other| one.day.cmp(&other.day));
    days
}

// The first of equals stays ahead, as a stable sort of all of them would leave it.
fn slowest(runs: &[Call]) -> Vec<Slow> {
    let mut top: Vec<(Call, u64)> = Vec::with_capacity(SLOWEST + 1);
    for (run, ms) in runs
        .iter()
        .filter_map(|run| took(*run).map(|ms| (*run, ms)))
    {
        let ahead = |one: &(Call, u64)| ms > one.1 || (ms == one.1 && run.at() > one.0.at());
        let at = top.iter().position(ahead).unwrap_or(top.len());
        if at < SLOWEST {
            top.insert(at, (run, ms));
            top.truncate(SLOWEST);
        }
    }
    top.into_iter()
        .map(|(run, took_ms)| Slow {
            at: run.at(),
            tool: run.tool().map(str::to_string),
            took_ms,
            acted: acted(run),
        })
        .collect()
}

fn warning(times: &Times, runs: &[Call], now: jiff::Timestamp) -> Option<Warning> {
    let since = now
        .checked_sub(jiff::SignedDuration::from_hours(24 * RECENT_DAYS))
        .ok()?;
    let recent: Vec<Call> = runs
        .iter()
        .copied()
        .filter(|run| run.at() >= since && amiss(run.outcome()))
        .collect();
    let slow = times.timed >= ENOUGH && times.slow_share.is_some_and(|share| share >= NEAR);
    if !slow && recent.is_empty() {
        return None;
    }
    let mut tally: BTreeMap<&'static str, u32> = BTreeMap::new();
    for run in &recent {
        *tally.entry(run.outcome().word()).or_default() += 1;
    }
    let most = tally
        .into_iter()
        .max_by(|one, other| one.1.cmp(&other.1).then(other.0.cmp(one.0)))
        .map(|(word, _)| word);
    Some(Warning {
        slow,
        unchecked: counted(recent.len()),
        most,
        last: recent.iter().map(|run| run.at()).max(),
    })
}

fn meter(
    hook: &str,
    mut runs: Vec<Call>,
    now: jiff::Timestamp,
    zone: &jiff::tz::TimeZone,
    declared: Option<&Declared>,
) -> Option<Meter> {
    runs.sort_by_key(|one| one.at());
    let first = runs.first()?.at();
    let last = runs.last()?.at();
    // A line kept before calls said their version is of none in particular, never an older one.
    let versioned: Vec<Call> = runs
        .iter()
        .copied()
        .filter(|run| run.version().is_some())
        .collect();
    let version = versioned
        .last()
        .and_then(|run| run.version())
        .map(str::to_string);
    let running = declared.map_or(version.as_deref(), |one| one.version.as_deref());
    let current = of_version(&runs, running);
    let times = times(&runs, &current, now);
    let mut counts = Counts::default();
    for run in &runs {
        counts.add(*run);
    }
    let (tools, tools_rest) = tools(&runs, now);
    Some(Meter {
        hook: hook.to_string(),
        warning: warning(&times, &runs, now),
        ran: counted(runs.iter().filter(|run| ran(**run)).count()),
        total_ms: total_ms(&runs),
        acted: counted(runs.iter().filter(|run| acted(**run)).count()),
        first,
        days: days(&runs, zone),
        slowest: slowest(&current),
        tools,
        tools_rest,
        seats: seats(&runs, now),
        versions: versions(&versioned, now),
        score: declared.map(|declared| score::scored(&runs, declared, now)),
        version,
        times,
        counts,
        last,
    })
}

pub fn measured_with(
    calls: &Calls,
    now: jiff::Timestamp,
    zone: &jiff::tz::TimeZone,
    declared: &dyn Fn(&str) -> Option<Declared>,
) -> Vec<Meter> {
    let all: Vec<Call> = calls.iter().collect();
    grouped(&all, Call::hook_key, |run| Some(run.hook()))
        .into_iter()
        .filter_map(|(hook, runs)| {
            let hook = hook.unwrap_or_default();
            meter(hook, runs, now, zone, declared(hook).as_ref())
        })
        .collect()
}

pub fn measured(runs: &[Run], now: jiff::Timestamp) -> Vec<Meter> {
    measured_with(&Calls::of(runs), now, &jiff::tz::TimeZone::UTC, &|_| None)
}

pub fn read_with(
    cache: &std::path::Path,
    now: jiff::Timestamp,
    zone: &jiff::tz::TimeZone,
    declared: &dyn Fn(&str) -> Option<Declared>,
) -> Vec<Meter> {
    let Ok(since) = now.checked_sub(jiff::SignedDuration::from_hours(24 * DAYS)) else {
        return Vec::new();
    };
    measured_with(
        &crate::hook_runs::read_calls(cache, since),
        now,
        zone,
        declared,
    )
}

pub fn read(cache: &std::path::Path, now: jiff::Timestamp) -> Vec<Meter> {
    read_with(cache, now, &jiff::tz::TimeZone::system(), &|_| None)
}

fn distinct<T: Ord>(items: impl Iterator<Item = T>) -> usize {
    items.collect::<BTreeSet<T>>().len()
}

#[cfg(test)]
#[path = "hook_meter_test.rs"]
mod tests;
