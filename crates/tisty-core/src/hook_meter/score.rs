use serde::Serialize;

use super::{acted, amiss, distinct, ended_two, heard, of_version, on_tools, ran, spoke, times};
use crate::agents::HookYes;
use crate::hook_runs::{Call, Outcome};

pub const WEIGHT_RELIABLE: u32 = 35;
pub const WEIGHT_EFFECT: u32 = 25;
pub const WEIGHT_FAST: u32 = 20;
pub const WEIGHT_FITS: u32 = 20;
pub const HOURS_NEEDED: u32 = 8;
pub const CALLS_NEEDED: u32 = 100;
pub const CALLS_NEEDED_OFF_TOOLS: u32 = 20;
pub const RELIABLE_UNCHECKED: [f64; 3] = [0.005, 0.02, 0.10];
pub const RELIABLE_PUBLISHED_AT_MOST: u8 = 2;
pub const EFFECT_ON: [f64; 3] = [0.90, 0.70, 0.40];
pub const EFFECT_NEVER_CALLS: u32 = 500;
pub const EFFECT_NEVER_TURNS: u32 = 100;
pub const EFFECT_NEVER_DAYS: i64 = 7;
pub const EFFECT_NEVER: u8 = 2;
pub const EFFECT_UNDER: u8 = 2;
pub const FAST_ON_TOOLS_MS: [u64; 4] = [300, 1_000, 2_000, 5_000];
pub const FAST_OFF_TOOLS_MS: [u64; 4] = [1_000, 2_000, 5_000, 10_000];
pub const FAST_NEAR_DEADLINE: f64 = 0.8;
pub const FAST_NEAR_AT_MOST: u8 = 2;
pub const FITS_NARROW_ACTS: u32 = 5;
pub const FITS_RECENT_DAYS: i64 = 7;
pub const FITS_MUTE_SHARE: f64 = 0.2;
pub const FITS_SPEAKS_COST: u8 = 2;
pub const ADVICE_AT_MOST: u8 = 3;
pub const SECRET_AT_MOST: u8 = 1;
pub const FETCHED_AT_MOST: u8 = 2;
const TOP: u8 = 5;
const LOW: u8 = 1;
const DAY_SECONDS: i64 = 86_400;
const HOUR_SECONDS: i64 = 3_600;
const ANY_TOOL: &str = "any";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SignalKind {
    Secret,
    Fetched,
    Network,
    Credentials,
    ThirdParty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    Critical,
    High,
    Medium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Signal {
    pub kind: SignalKind,
    pub level: Level,
}

impl Signal {
    pub fn of(kind: SignalKind) -> Self {
        let level = match kind {
            SignalKind::Secret => Level::Critical,
            SignalKind::Fetched => Level::High,
            SignalKind::Network | SignalKind::Credentials | SignalKind::ThirdParty => Level::Medium,
        };
        Self { kind, level }
    }

    fn at_most(self) -> Option<(u8, Cap)> {
        match self.kind {
            SignalKind::Secret => Some((SECRET_AT_MOST, Cap::Secret)),
            SignalKind::Fetched => Some((FETCHED_AT_MOST, Cap::Fetched)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Cap {
    Secret,
    Fetched,
    Weakest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Reliable,
    Effect,
    Fast,
    Fits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    All,
    Some,
    Published,
    On,
    Spread,
    Never,
    Early,
    Unseen,
    Said,
    Few,
    Narrow,
    Silent,
    Unasked,
    Deaf,
    Mute,
    Speaks,
    Beside,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Advice {
    Verify,
    Narrow,
    Faster,
    Deadline,
    Reason,
    Leave,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub kind: Kind,
    pub grade: Option<u8>,
    pub why: Why,
    pub advice: Option<Advice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<&'static str>,
}

impl Part {
    fn new(kind: Kind, grade: Option<u8>, why: Why) -> Self {
        Self {
            kind,
            grade,
            why,
            advice: None,
            count: None,
            of: None,
            share: None,
            name: None,
            to: None,
        }
    }

    fn advised(mut self, advice: Option<Advice>) -> Self {
        self.advice = advice.filter(|_| self.grade.is_some_and(|grade| grade <= ADVICE_AT_MOST));
        self
    }

    fn weight(&self) -> u32 {
        match self.kind {
            Kind::Reliable => WEIGHT_RELIABLE,
            Kind::Effect => WEIGHT_EFFECT,
            Kind::Fast => WEIGHT_FAST,
            Kind::Fits => WEIGHT_FITS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Wait {
    pub hours: u32,
    pub of_hours: u32,
    pub calls: u32,
    pub of_calls: u32,
}

/// One version's grade: the running one's is the hook's own; an earlier one's, on its calls alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Graded {
    pub version: String,
    pub grade: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Score {
    pub grade: Option<u8>,
    pub wait: Option<Wait>,
    pub before: Option<u8>,
    pub cap: Option<Cap>,
    pub since: Option<jiff::Timestamp>,
    pub parts: Vec<Part>,
    pub signals: Option<Vec<Signal>>,
    /// Latest call first; empty unless calls of two versions or more are in the window.
    pub versions: Vec<Graded>,
}

/// What a hook's yes declares, with what Tisty found around it; `None` where nobody looked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Declared {
    pub version: Option<String>,
    pub event: String,
    pub tools: String,
    pub silent: Vec<String>,
    pub speaks: Option<bool>,
    pub beside: Option<bool>,
    pub signals: Option<Vec<Signal>>,
}

impl Declared {
    pub fn of(yes: &HookYes) -> Self {
        Self {
            version: crate::hook_runs::version_of(&yes.print),
            event: yes.event.clone(),
            tools: yes.tools.clone(),
            ..Self::default()
        }
    }
}

struct Span {
    since: Option<jiff::Timestamp>,
    until: jiff::Timestamp,
}

impl Span {
    fn days(&self) -> i64 {
        self.since.map_or(0, |since| {
            self.until.duration_since(since).as_secs() / DAY_SECONDS
        })
    }

    fn recent(&self, run: Call) -> bool {
        self.until
            .checked_sub(jiff::SignedDuration::from_hours(24 * FITS_RECENT_DAYS))
            .is_ok_and(|from| run.at() >= from)
    }
}

pub fn scored(runs: &[Call], declared: &Declared, now: jiff::Timestamp) -> Score {
    let current = of_version(runs, declared.version.as_deref());
    let span = Span {
        since: current.first().map(|run| run.at()),
        until: now,
    };
    let mut score = graded(&current, declared, &span, now);
    let running = declared.version.as_deref();
    score.before = running
        .and_then(|running| prior(runs, running))
        .and_then(|prior| alone(runs, prior, declared, now));
    score.versions = versions(runs, running, score.grade, declared, now);
    score
}

fn prior<'a>(runs: &[Call<'a>], running: &str) -> Option<&'a str> {
    runs.iter()
        .rev()
        .filter_map(|run| run.version())
        .find(|one| *one != running)
}

// A version that no longer runs is graded on its own calls alone: its yes and its script are gone.
fn alone(runs: &[Call], version: &str, declared: &Declared, now: jiff::Timestamp) -> Option<u8> {
    let calls: Vec<Call> = runs
        .iter()
        .copied()
        .filter(|run| run.version() == Some(version))
        .collect();
    let span = Span {
        since: calls.first().map(|run| run.at()),
        until: calls.last().map_or(now, |run| run.at()),
    };
    let alone = Declared {
        version: Some(version.to_string()),
        event: calls
            .last()
            .map_or_else(|| declared.event.clone(), |run| run.event().to_string()),
        ..Declared::default()
    };
    graded(&calls, &alone, &span, span.until.min(now)).grade
}

fn versions(
    runs: &[Call],
    running: Option<&str>,
    grade: Option<u8>,
    declared: &Declared,
    now: jiff::Timestamp,
) -> Vec<Graded> {
    let mut latest: Vec<(&str, jiff::Timestamp)> = Vec::new();
    for run in runs.iter().rev() {
        let Some(version) = run.version() else {
            continue;
        };
        if latest.iter().all(|(seen, _)| *seen != version) {
            latest.push((version, run.at()));
        }
    }
    if latest.len() < 2 {
        return Vec::new();
    }
    latest.sort_by_key(|one| std::cmp::Reverse(one.1));
    latest
        .into_iter()
        .map(|(version, _)| Graded {
            version: version.to_string(),
            grade: match running == Some(version) {
                true => grade,
                false => alone(runs, version, declared, now),
            },
        })
        .collect()
}

fn graded(runs: &[Call], declared: &Declared, span: &Span, now: jiff::Timestamp) -> Score {
    let ran: Vec<Call> = runs.iter().copied().filter(|run| ran(*run)).collect();
    let calls = super::counted(ran.len());
    let mut hours: Vec<i64> = runs
        .iter()
        .map(|run| run.at().as_second().div_euclid(HOUR_SECONDS))
        .collect();
    hours.dedup();
    hours.sort_unstable();
    hours.dedup();
    let hours = super::counted(hours.len());
    let of_calls = if on_tools(&declared.event) {
        CALLS_NEEDED
    } else {
        CALLS_NEEDED_OFF_TOOLS
    };
    let wait = (hours < HOURS_NEEDED || calls < of_calls).then_some(Wait {
        hours,
        of_hours: HOURS_NEEDED,
        calls,
        of_calls,
    });
    let parts = vec![
        reliable(runs),
        effect(&ran, declared, span),
        fast(runs, declared, now),
        fits(runs, &ran, declared, span),
    ];
    let (grade, cap) = match wait {
        Some(_) => (None, None),
        None => overall(&parts, declared.signals.as_deref()),
    };
    Score {
        grade,
        wait,
        before: None,
        cap,
        since: span.since,
        parts,
        signals: declared.signals.clone(),
        versions: Vec::new(),
    }
}

fn overall(parts: &[Part], signals: Option<&[Signal]>) -> (Option<u8>, Option<Cap>) {
    let graded: Vec<(u32, u8)> = parts
        .iter()
        .filter_map(|part| part.grade.map(|grade| (part.weight(), grade)))
        .collect();
    let weights: u32 = graded.iter().map(|(weight, _)| weight).sum();
    let Some(worst) = graded.iter().map(|(_, grade)| *grade).min() else {
        return (None, None);
    };
    let sum: u32 = graded
        .iter()
        .map(|(weight, grade)| weight * u32::from(*grade))
        .sum();
    let mean = u8::try_from((2 * sum + weights) / (2 * weights)).unwrap_or(TOP);
    let weakest = worst + 1;
    let signal = signals
        .unwrap_or_default()
        .iter()
        .filter_map(|signal| signal.at_most())
        .min_by_key(|(most, _)| *most);
    let grade = signal.map_or(mean.min(weakest), |(most, _)| mean.min(weakest).min(most));
    let cap = match signal {
        Some((most, cap)) if most == grade && grade < mean => Some(cap),
        _ if weakest == grade && grade < mean => Some(Cap::Weakest),
        _ => None,
    };
    (Some(grade), cap)
}

#[allow(clippy::cast_precision_loss)]
fn share(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        return 0.0;
    }
    part as f64 / whole as f64
}

fn reliable(runs: &[Call]) -> Part {
    let should = runs
        .iter()
        .filter(|run| !matches!(run.outcome(), Outcome::NotAllowed | Outcome::TurnedOff))
        .count();
    let unchecked: Vec<Call> = runs
        .iter()
        .copied()
        .filter(|run| amiss(run.outcome()))
        .collect();
    let published = unchecked
        .iter()
        .filter(|run| run.published() == Some(true))
        .count();
    if should == 0 {
        return Part::new(Kind::Reliable, None, Why::Few);
    }
    let rate = share(unchecked.len(), should);
    let mut grade = match unchecked.len() {
        0 => TOP,
        _ => falling(rate, &RELIABLE_UNCHECKED),
    };
    let why = if published > 0 {
        grade = grade.min(RELIABLE_PUBLISHED_AT_MOST);
        Why::Published
    } else if unchecked.is_empty() {
        Why::All
    } else {
        Why::Some
    };
    let mut part = Part::new(Kind::Reliable, Some(grade), why);
    if why != Why::All {
        part.count = Some(super::counted(match why {
            Why::Published => published,
            _ => unchecked.len(),
        }));
        part.of = Some(super::counted(should));
    }
    part.advised(Some(Advice::Verify))
}

// Grades a rate where less is better: at or under each cut, one step down from five.
fn falling(rate: f64, cuts: &[f64; 3]) -> u8 {
    let under = cuts.iter().position(|cut| rate <= *cut);
    under.map_or(LOW, |at| TOP - 1 - u8::try_from(at).unwrap_or(0))
}

// Grades a share where more is better: at or over each cut, five, four, three; under all, two.
fn rising(value: f64, cuts: &[f64; 3]) -> u8 {
    let over = cuts.iter().position(|cut| value >= *cut);
    over.map_or(EFFECT_UNDER, |at| TOP - u8::try_from(at).unwrap_or(0))
}

fn effect(ran: &[Call], declared: &Declared, span: &Span) -> Part {
    if !heard(&declared.event) {
        return Part::new(Kind::Effect, None, Why::Unseen);
    }
    let calls = ran.len();
    let acts: Vec<Call> = ran.iter().copied().filter(|run| acted(*run)).collect();
    if acts.is_empty() {
        let least = match on_tools(&declared.event) {
            true => EFFECT_NEVER_CALLS,
            false => EFFECT_NEVER_TURNS,
        };
        let long = super::counted(calls) >= least && span.days() >= EFFECT_NEVER_DAYS;
        if !long {
            return Part::new(Kind::Effect, None, Why::Early);
        }
        let mut part = Part::new(Kind::Effect, Some(EFFECT_NEVER), Why::Never);
        part.count = Some(super::counted(calls));
        return part.advised(Some(Advice::Leave));
    }
    let count = Some(super::counted(acts.len()));
    if !on_tools(&declared.event) {
        let mut part = Part::new(Kind::Effect, Some(TOP), Why::On);
        part.count = count;
        return part;
    }
    let acted_on: Vec<Option<&str>> = acts.iter().map(|run| run.tool()).collect();
    let mut acted_keys: Vec<Option<u32>> = acts.iter().map(|run| run.tool_key()).collect();
    acted_keys.sort_unstable();
    acted_keys.dedup();
    let where_acted = ran
        .iter()
        .filter(|run| acted_keys.binary_search(&run.tool_key()).is_ok())
        .count();
    let on = share(where_acted, calls);
    let one_tool = distinct(acted_on.iter().copied()) == 1;
    let single = acted_on.first().copied().flatten().filter(|_| one_tool);
    let why = if one_tool { Why::On } else { Why::Spread };
    let mut part = Part::new(Kind::Effect, Some(rising(on, &EFFECT_ON)), why);
    part.count = count;
    part.share = Some(1.0 - on);
    part.name = single.map(str::to_string);
    narrowed(part, declared, &acts)
}

fn narrowed(part: Part, declared: &Declared, acts: &[Call]) -> Part {
    let to = (declared.tools == ANY_TOOL)
        .then(|| only_family(acts))
        .flatten();
    let mut part = part.advised(to.map(|_| Advice::Narrow));
    part.to = to.filter(|_| part.advice.is_some());
    part
}

fn fast(runs: &[Call], declared: &Declared, now: jiff::Timestamp) -> Part {
    let times = times(runs, runs, now);
    let Some(slow) = times.slow_ms else {
        return Part::new(Kind::Fast, None, Why::Few);
    };
    let cuts = match on_tools(&declared.event) {
        true => FAST_ON_TOOLS_MS,
        false => FAST_OFF_TOOLS_MS,
    };
    let under = cuts.iter().position(|cut| slow < *cut);
    let mut grade = under.map_or(LOW, |at| TOP - u8::try_from(at).unwrap_or(0));
    let near = times
        .slow_share
        .is_some_and(|share| share >= FAST_NEAR_DEADLINE);
    if near {
        grade = grade.min(FAST_NEAR_AT_MOST);
    }
    let mut part = Part::new(Kind::Fast, Some(grade), Why::Said);
    part.share = times.slow_share;
    part.advised(Some(if near {
        Advice::Deadline
    } else {
        Advice::Faster
    }))
}

pub fn family(tool: &str) -> Option<&'static str> {
    const SHELL: [&str; 7] = [
        "Bash",
        "PowerShell",
        "bash",
        "powershell",
        "run_shell_command",
        "run_command",
        "Shell",
    ];
    const WRITE: [&str; 13] = [
        "Write",
        "Edit",
        "MultiEdit",
        "NotebookEdit",
        "apply_patch",
        "write_file",
        "replace",
        "edit",
        "create",
        "str_replace_editor",
        "edit_file",
        "write_to_file",
        "replace_file_content",
    ];
    if SHELL.contains(&tool) {
        Some("shell")
    } else if WRITE.contains(&tool) {
        Some("write")
    } else if tool == "call_mcp_tool"
        || tool.starts_with("mcp_")
        || tool.starts_with("MCP:")
        || tool.contains("___")
    {
        Some("mcp")
    } else {
        None
    }
}

fn only_family(acts: &[Call]) -> Option<&'static str> {
    let families: Vec<Option<&'static str>> =
        acts.iter().map(|run| run.tool().and_then(family)).collect();
    match families.as_slice() {
        [first, rest @ ..] if rest.iter().all(|one| one == first) => *first,
        _ => None,
    }
}

fn fits(runs: &[Call], ran: &[Call], declared: &Declared, span: &Span) -> Part {
    let acts: Vec<Call> = ran.iter().copied().filter(|run| acted(*run)).collect();
    let narrow = (declared.tools == ANY_TOOL && super::counted(acts.len()) >= FITS_NARROW_ACTS)
        .then(|| only_family(&acts))
        .flatten();
    let unasked = runs
        .iter()
        .rev()
        .find(|run| {
            span.recent(**run)
                && matches!(run.outcome(), Outcome::NotAllowed | Outcome::Unregistered)
        })
        .map(|run| run.agent().to_string());
    let deaf = ran
        .iter()
        .filter(|run| ended_two(**run) && !heard(&declared.event))
        .count();
    let told: Vec<bool> = acts.iter().filter_map(|run| spoke(*run)).collect();
    let mute = told.iter().filter(|said| !**said).count();
    let muted = !told.is_empty() && share(mute, told.len()) >= FITS_MUTE_SHARE;
    let found: Vec<Cost> = [
        (declared.speaks == Some(true)).then(|| Cost::of(FITS_SPEAKS_COST, Why::Speaks)),
        narrow.map(|one| Cost::of(1, Why::Narrow).named(one).advised(Advice::Narrow)),
        declared.silent.first().map(|agent| {
            Cost::of(1, Why::Silent)
                .named(agent)
                .advised(Advice::Verify)
        }),
        unasked.map(|agent| {
            Cost::of(1, Why::Unasked)
                .named(&agent)
                .advised(Advice::Verify)
        }),
        (deaf > 0).then(|| Cost::of(1, Why::Deaf).counted(deaf)),
        muted.then(|| Cost::of(1, Why::Mute).counted(mute).advised(Advice::Reason)),
        (declared.beside == Some(true)).then(|| Cost::of(1, Why::Beside)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let lost: u8 = found.iter().map(|cost| cost.points).sum();
    let grade = TOP.saturating_sub(lost).max(LOW);
    let Some(first) = found.into_iter().next() else {
        return Part::new(Kind::Fits, Some(grade), Why::All);
    };
    let mut part = Part::new(Kind::Fits, Some(grade), first.why);
    part.count = first.count;
    part.name = first.name;
    match first.advice {
        Some(Advice::Narrow) => narrowed(part, declared, &acts),
        other => part.advised(other),
    }
}

struct Cost {
    points: u8,
    why: Why,
    advice: Option<Advice>,
    count: Option<u32>,
    name: Option<String>,
}

impl Cost {
    fn of(points: u8, why: Why) -> Self {
        Self {
            points,
            why,
            advice: None,
            count: None,
            name: None,
        }
    }

    fn named(mut self, name: &str) -> Self {
        self.name = Some(name.to_string());
        self
    }

    fn counted(mut self, count: usize) -> Self {
        self.count = Some(super::counted(count));
        self
    }

    fn advised(mut self, advice: Advice) -> Self {
        self.advice = Some(advice);
        self
    }
}

#[cfg(test)]
#[path = "score_test.rs"]
mod tests;

#[cfg(test)]
#[path = "oracle_test.rs"]
mod oracle;
