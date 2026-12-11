use std::collections::BTreeMap;

use super::super::{
    BLOCKS, Counts, Day, ENOUGH, HALF_LIFE_DAYS, Meter, NEAR, Part as MeterPart, RECENT_DAYS, Rest,
    SLOW, SLOW_ENOUGH, SLOWEST, Slow, TOP_TOOLS, TYPICAL, TYPICAL_ENOUGH, Times, Tool, Warning,
    amiss, counted, distinct, heard, on_tools,
};
use super::*;
use crate::hook_runs::{Outcome, Run};

fn add(counts: &mut Counts, run: &Run) {
    let slot = match run.outcome {
        Outcome::Ran => return,
        Outcome::Failed => &mut counts.failed,
        Outcome::TimedOut => &mut counts.timed_out,
        Outcome::CutByAgent => &mut counts.cut_by_agent,
        Outcome::Changed => &mut counts.changed,
        Outcome::Unregistered => &mut counts.unregistered,
        Outcome::NotAllowed => &mut counts.not_allowed,
        Outcome::NoInterpreter => &mut counts.no_interpreter,
        Outcome::NotStarted => &mut counts.not_started,
        Outcome::DistroUnread => &mut counts.distro_unread,
        Outcome::TurnedOff => &mut counts.turned_off,
    };
    *slot += 1;
    if run.published == Some(true) {
        counts.published += 1;
    }
}

fn ran(run: &Run) -> bool {
    matches!(
        run.outcome,
        Outcome::Ran | Outcome::Failed | Outcome::TimedOut
    )
}

fn ended_two(run: &Run) -> bool {
    run.outcome == Outcome::Ran && run.code == Some(BLOCKS)
}

// A line kept before runs said whether they acted reads an answer of 2 where it counts as acting.
fn acted(run: &Run) -> bool {
    run.acted
        .unwrap_or_else(|| ended_two(run) && heard(&run.event))
}

fn spoke(run: &Run) -> Option<bool> {
    run.spoke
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

// A call refused before Tisty read the yes names no version: it belongs to the one running then,
// and lines kept before calls named theirs belong to the one declared.
fn of_version<'a>(runs: &[&'a Run], version: Option<&str>) -> Vec<&'a Run> {
    let Some(version) = version.filter(|_| runs.iter().any(|run| run.version.is_some())) else {
        return runs.to_vec();
    };
    let Some(since) = runs
        .iter()
        .find(|run| run.version.as_deref() == Some(version))
        .map(|run| run.at)
    else {
        return Vec::new();
    };
    runs.iter()
        .copied()
        .filter(|run| match run.version.as_deref() {
            Some(one) => one == version,
            None => run.at >= since,
        })
        .collect()
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn times(window: &[&Run], version: &[&Run], now: jiff::Timestamp) -> Times {
    let mut spans = Vec::new();
    let mut shares = Vec::new();
    for run in version {
        let Some(ms) = took(run) else { continue };
        let weight = weight(run, now);
        spans.push((ms as f64, weight));
        if run.timeout_s > 0 {
            shares.push((ms as f64 / (f64::from(run.timeout_s) * 1000.0), weight));
        }
    }
    let ms = |value: Option<f64>| value.map(|one| one.round().max(0.0) as u64);
    let at_least = |least: usize, share: f64| {
        (spans.len() >= least)
            .then(|| ms(quantile(spans.clone(), share)))
            .flatten()
    };
    let latest = |runs: &[&Run]| {
        runs.iter()
            .rev()
            .map(|run| run.timeout_s)
            .find(|seconds| *seconds > 0)
    };
    Times {
        calls: counted(window.len()),
        timed: counted(spans.len()),
        typical_ms: at_least(TYPICAL_ENOUGH, TYPICAL),
        slow_ms: at_least(SLOW_ENOUGH, SLOW),
        slow_share: quantile(shares, SLOW),
        timeout_s: latest(version).or_else(|| latest(window)),
        unchecked: counted(window.iter().filter(|run| amiss(run.outcome)).count()),
    }
}

fn grouped<'a, K: Ord>(runs: &[&'a Run], key: impl Fn(&'a Run) -> K) -> BTreeMap<K, Vec<&'a Run>> {
    let mut by: BTreeMap<K, Vec<&'a Run>> = BTreeMap::new();
    for run in runs {
        by.entry(key(run)).or_default().push(run);
    }
    by
}

fn parts<'a>(
    runs: &[&'a Run],
    now: jiff::Timestamp,
    key: impl Fn(&'a Run) -> Option<&'a str>,
) -> Vec<MeterPart> {
    let by = grouped(runs, key);
    if by.len() < 2 {
        return Vec::new();
    }
    by.into_iter()
        .map(|(name, runs)| MeterPart {
            name: name.map(str::to_string),
            times: times(&runs, &runs, now),
        })
        .collect()
}

// The latest call first, so the version that runs now heads the list and the one it replaced follows.
fn versions(runs: &[&Run], now: jiff::Timestamp) -> Vec<MeterPart> {
    let mut by: Vec<(jiff::Timestamp, MeterPart)> = grouped(runs, |run| run.version.as_deref())
        .into_iter()
        .map(|(name, runs)| {
            let last = runs.iter().map(|run| run.at).max().unwrap_or(now);
            let part = MeterPart {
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

fn total_ms(runs: &[&Run]) -> u64 {
    runs.iter().filter_map(|run| took(run)).sum()
}

fn tools(runs: &[&Run], now: jiff::Timestamp) -> (Vec<Tool>, Option<Rest>) {
    let by = grouped(runs, |run| run.tool.as_deref());
    if by.len() < 2 {
        return (Vec::new(), None);
    }
    let mut all: Vec<Tool> = by
        .into_iter()
        .map(|(name, runs)| Tool {
            name: name.map(str::to_string),
            times: times(&runs, &runs, now),
            ran: counted(runs.iter().filter(|run| ran(run)).count()),
            total_ms: total_ms(&runs),
            acted: counted(runs.iter().filter(|run| acted(run)).count()),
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

fn days(runs: &[&Run], zone: &jiff::tz::TimeZone) -> Vec<Day> {
    let mut by: BTreeMap<String, Day> = BTreeMap::new();
    for run in runs {
        let day = run
            .at
            .to_zoned_datetime(zone.clone())
            .strftime("%Y-%m-%d")
            .to_string();
        let one = by.entry(day.clone()).or_insert_with(|| Day {
            day,
            calls: 0,
            unchecked: 0,
            acted: 0,
        });
        one.calls += 1;
        one.unchecked += u32::from(amiss(run.outcome));
        one.acted += u32::from(acted(run));
    }
    by.into_values().collect()
}

fn slowest(runs: &[&Run]) -> Vec<Slow> {
    let mut timed: Vec<(&Run, u64)> = runs
        .iter()
        .filter_map(|run| took(run).map(|ms| (*run, ms)))
        .collect();
    timed.sort_by(|one, other| other.1.cmp(&one.1).then(other.0.at.cmp(&one.0.at)));
    timed
        .into_iter()
        .take(SLOWEST)
        .map(|(run, took_ms)| Slow {
            at: run.at,
            tool: run.tool.clone(),
            took_ms,
            acted: acted(run),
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

fn meter(
    hook: &str,
    mut runs: Vec<&Run>,
    now: jiff::Timestamp,
    zone: &jiff::tz::TimeZone,
    declared: Option<&Declared>,
) -> Option<Meter> {
    runs.sort_by_key(|one| one.at);
    let first = runs.first()?.at;
    let last = runs.last()?.at;
    // A line kept before calls said their version is of none in particular, never an older one.
    let versioned: Vec<&Run> = runs
        .iter()
        .copied()
        .filter(|run| run.version.is_some())
        .collect();
    let version = versioned.last().and_then(|run| run.version.clone());
    let running = declared.map_or(version.as_deref(), |one| one.version.as_deref());
    let current = of_version(&runs, running);
    let times = times(&runs, &current, now);
    let mut counts = Counts::default();
    for run in &runs {
        add(&mut counts, run);
    }
    let (tools, tools_rest) = tools(&runs, now);
    Some(Meter {
        hook: hook.to_string(),
        warning: warning(&times, &runs, now),
        ran: counted(runs.iter().filter(|run| ran(run)).count()),
        total_ms: total_ms(&runs),
        acted: counted(runs.iter().filter(|run| acted(run)).count()),
        first,
        days: days(&runs, zone),
        slowest: slowest(&current),
        tools,
        tools_rest,
        seats: parts(&runs, now, |run| run.distro.as_deref()),
        versions: versions(&versioned, now),
        score: declared.map(|declared| scored(&runs, declared, now)),
        version,
        times,
        counts,
        last,
    })
}

pub(super) fn measured_with(
    runs: &[Run],
    now: jiff::Timestamp,
    zone: &jiff::tz::TimeZone,
    declared: &dyn Fn(&str) -> Option<Declared>,
) -> Vec<Meter> {
    let all: Vec<&Run> = runs.iter().collect();
    grouped(&all, |run| run.hook.as_str())
        .into_iter()
        .filter_map(|(hook, runs)| meter(hook, runs, now, zone, declared(hook).as_ref()))
        .collect()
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

    fn recent(&self, run: &Run) -> bool {
        self.until
            .checked_sub(jiff::SignedDuration::from_hours(24 * FITS_RECENT_DAYS))
            .is_ok_and(|from| run.at >= from)
    }
}

pub(super) fn scored(runs: &[&Run], declared: &Declared, now: jiff::Timestamp) -> Score {
    let current = of_version(runs, declared.version.as_deref());
    let span = Span {
        since: current.first().map(|run| run.at),
        until: now,
    };
    let mut score = graded(&current, declared, &span, now);
    let running = declared.version.as_deref();
    score.before = running
        .and_then(|running| prior(runs, running))
        .and_then(|prior| alone(runs, prior, declared, now));
    score.versions = graded_versions(runs, running, score.grade, declared, now);
    score
}

fn prior<'a>(runs: &[&'a Run], running: &str) -> Option<&'a str> {
    runs.iter()
        .rev()
        .filter_map(|run| run.version.as_deref())
        .find(|one| *one != running)
}

// A version that no longer runs is graded on its own calls alone: its yes and its script are gone.
fn alone(runs: &[&Run], version: &str, declared: &Declared, now: jiff::Timestamp) -> Option<u8> {
    let calls: Vec<&Run> = runs
        .iter()
        .copied()
        .filter(|run| run.version.as_deref() == Some(version))
        .collect();
    let span = Span {
        since: calls.first().map(|run| run.at),
        until: calls.last().map_or(now, |run| run.at),
    };
    let alone = Declared {
        version: Some(version.to_string()),
        event: calls
            .last()
            .map_or_else(|| declared.event.clone(), |run| run.event.clone()),
        ..Declared::default()
    };
    graded(&calls, &alone, &span, span.until.min(now)).grade
}

fn graded_versions(
    runs: &[&Run],
    running: Option<&str>,
    grade: Option<u8>,
    declared: &Declared,
    now: jiff::Timestamp,
) -> Vec<Graded> {
    let mut latest: Vec<(&str, jiff::Timestamp)> = Vec::new();
    for run in runs.iter().rev() {
        let Some(version) = run.version.as_deref() else {
            continue;
        };
        if latest.iter().all(|(seen, _)| *seen != version) {
            latest.push((version, run.at));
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

fn graded(runs: &[&Run], declared: &Declared, span: &Span, now: jiff::Timestamp) -> Score {
    let ran: Vec<&Run> = runs.iter().copied().filter(|run| ran(run)).collect();
    let calls = counted(ran.len());
    let hours = counted(distinct(
        runs.iter()
            .map(|run| run.at.as_second().div_euclid(HOUR_SECONDS)),
    ));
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

fn reliable(runs: &[&Run]) -> Part {
    let should = runs
        .iter()
        .filter(|run| !matches!(run.outcome, Outcome::NotAllowed | Outcome::TurnedOff))
        .count();
    let unchecked: Vec<&Run> = runs
        .iter()
        .copied()
        .filter(|run| amiss(run.outcome))
        .collect();
    let published = unchecked
        .iter()
        .filter(|run| run.published == Some(true))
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
        part.count = Some(counted(match why {
            Why::Published => published,
            _ => unchecked.len(),
        }));
        part.of = Some(counted(should));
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

fn effect(ran: &[&Run], declared: &Declared, span: &Span) -> Part {
    if !heard(&declared.event) {
        return Part::new(Kind::Effect, None, Why::Unseen);
    }
    let calls = ran.len();
    let acts: Vec<&Run> = ran.iter().copied().filter(|run| acted(run)).collect();
    if acts.is_empty() {
        let least = match on_tools(&declared.event) {
            true => EFFECT_NEVER_CALLS,
            false => EFFECT_NEVER_TURNS,
        };
        let long = counted(calls) >= least && span.days() >= EFFECT_NEVER_DAYS;
        if !long {
            return Part::new(Kind::Effect, None, Why::Early);
        }
        let mut part = Part::new(Kind::Effect, Some(EFFECT_NEVER), Why::Never);
        part.count = Some(counted(calls));
        return part.advised(Some(Advice::Leave));
    }
    let count = Some(counted(acts.len()));
    if !on_tools(&declared.event) {
        let mut part = Part::new(Kind::Effect, Some(TOP), Why::On);
        part.count = count;
        return part;
    }
    let acted_on: Vec<Option<&str>> = acts.iter().map(|run| run.tool.as_deref()).collect();
    let where_acted = ran
        .iter()
        .filter(|run| acted_on.contains(&run.tool.as_deref()))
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

fn narrowed(part: Part, declared: &Declared, acts: &[&Run]) -> Part {
    let to = (declared.tools == ANY_TOOL)
        .then(|| only_family(acts))
        .flatten();
    let mut part = part.advised(to.map(|_| Advice::Narrow));
    part.to = to.filter(|_| part.advice.is_some());
    part
}

fn fast(runs: &[&Run], declared: &Declared, now: jiff::Timestamp) -> Part {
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

fn only_family(acts: &[&Run]) -> Option<&'static str> {
    let families: Vec<Option<&'static str>> = acts
        .iter()
        .map(|run| run.tool.as_deref().and_then(family))
        .collect();
    match families.as_slice() {
        [first, rest @ ..] if rest.iter().all(|one| one == first) => *first,
        _ => None,
    }
}

fn fits(runs: &[&Run], ran: &[&Run], declared: &Declared, span: &Span) -> Part {
    let acts: Vec<&Run> = ran.iter().copied().filter(|run| acted(run)).collect();
    let narrow = (declared.tools == ANY_TOOL && counted(acts.len()) >= FITS_NARROW_ACTS)
        .then(|| only_family(&acts))
        .flatten();
    let unasked = runs
        .iter()
        .rev()
        .find(|run| {
            span.recent(run) && matches!(run.outcome, Outcome::NotAllowed | Outcome::Unregistered)
        })
        .map(|run| run.agent.clone());
    let deaf = ran
        .iter()
        .filter(|run| ended_two(run) && !heard(&declared.event))
        .count();
    let told: Vec<bool> = acts.iter().filter_map(|run| spoke(run)).collect();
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
        self.count = Some(counted(count));
        self
    }

    fn advised(mut self, advice: Advice) -> Self {
        self.advice = Some(advice);
        self
    }
}

#[cfg(test)]
mod identity {
    use proptest::prelude::*;

    use super::measured_with as from_runs;
    use crate::hook_meter::{Declared, measured_with};
    use crate::hook_runs::{self, Calls, Outcome, Run};

    const OUTCOMES: [Outcome; 11] = [
        Outcome::Ran,
        Outcome::Failed,
        Outcome::TimedOut,
        Outcome::CutByAgent,
        Outcome::Changed,
        Outcome::Unregistered,
        Outcome::NotAllowed,
        Outcome::NoInterpreter,
        Outcome::NotStarted,
        Outcome::DistroUnread,
        Outcome::TurnedOff,
    ];
    const DAY: i64 = 86_400;

    fn now() -> jiff::Timestamp {
        "2026-12-08T12:00:00Z".parse().unwrap()
    }

    fn zones() -> Vec<jiff::tz::TimeZone> {
        vec![
            jiff::tz::TimeZone::UTC,
            jiff::tz::TimeZone::get("America/Santiago").unwrap(),
            jiff::tz::TimeZone::get("Asia/Kolkata").unwrap(),
        ]
    }

    fn pick<T: Clone>(from: &[T], at: u8) -> T {
        from[usize::from(at) % from.len()].clone()
    }

    fn flag(at: u8) -> Option<bool> {
        pick(&[None, Some(false), Some(true)], at)
    }

    // Seconds back from now: edges of the week and the month, ties, and anywhere in a month.
    fn back(kind: u8, seconds: i64, nanos: i32) -> (i64, i32) {
        match kind % 6 {
            0 => (7 * DAY, 0),
            1 => (30 * DAY, 0),
            2 => (3_600, 0),
            3 => (7 * DAY - 1, nanos),
            _ => (seconds % (31 * DAY), nanos),
        }
    }

    fn call() -> impl Strategy<Value = Run> {
        (
            (
                any::<u8>(),
                any::<u8>(),
                any::<u8>(),
                any::<u8>(),
                any::<u8>(),
                any::<u8>(),
            ),
            (
                any::<u8>(),
                any::<u8>(),
                0u64..12_000,
                any::<u8>(),
                any::<u8>(),
            ),
            (any::<u8>(), any::<u8>(), any::<u8>()),
            (any::<u8>(), 0i64..(31 * DAY), 0i32..1_000_000_000),
        )
            .prop_map(
                |(
                    (hook, agent, event, tool, distro, version),
                    (outcome, code, took, timed, timeout),
                    (published, acted, spoke),
                    (kind, seconds, nanos),
                )| {
                    let (secs, nanos) = back(kind, seconds, nanos);
                    let at = now()
                        .checked_sub(jiff::SignedDuration::new(secs, nanos))
                        .unwrap();
                    let mut run = Run::asked(
                        at,
                        pick(&["guard.sh", "notes.sh"], hook),
                        pick(&["codex", "claude-code", "gemini"], agent),
                        pick(
                            &["before-tool", "after-tool", "stop", "session-start"],
                            event,
                        ),
                    )
                    .with_tool(pick(
                        &[
                            None,
                            Some("Bash"),
                            Some("Edit"),
                            Some("Read"),
                            Some("mcp__x__y"),
                        ],
                        tool,
                    ));
                    run.distro = pick(&[None, None, Some("Ubuntu".to_string())], distro);
                    run.version = pick(
                        &[
                            None,
                            Some("v1".into()),
                            Some("v2".into()),
                            Some("v3".into()),
                        ],
                        version,
                    );
                    run.outcome = pick(&OUTCOMES, outcome);
                    run.code = pick(&[None, Some(0), Some(1), Some(2)], code);
                    run.took_ms = (timed % 4 != 0).then_some(took - took % 50);
                    run.timeout_s = pick(&[0, 5, 10], timeout);
                    run.published = flag(published);
                    run.acted = flag(acted);
                    run.spoke = flag(spoke);
                    run
                },
            )
    }

    fn month() -> impl Strategy<Value = Vec<Run>> {
        (
            prop::collection::vec(call(), 0..160),
            prop::collection::vec(any::<prop::sample::Index>(), 0..12),
        )
            .prop_map(|(mut runs, again)| {
                for one in again {
                    if !runs.is_empty() {
                        let twin = runs[one.index(runs.len())].clone();
                        runs.push(twin);
                    }
                }
                runs
            })
    }

    fn declared(version: Option<&str>) -> impl Fn(&str) -> Option<Declared> + '_ {
        move |hook| {
            (hook == "guard.sh").then(|| Declared {
                version: version.map(str::to_string),
                event: "before-tool".into(),
                tools: "any".into(),
                ..Declared::default()
            })
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(160))]

        #[test]
        fn columns_measure_as_the_runs_did(runs in month(), running in 0u8..3) {
            let version = [None, Some("v2"), Some("v9")][usize::from(running)];
            let calls = Calls::of(&runs);
            for zone in zones() {
                let given = declared(version);
                prop_assert_eq!(
                    measured_with(&calls, now(), &zone, &given),
                    from_runs(&runs, now(), &zone, &given)
                );
            }
        }

        #[test]
        fn a_month_read_from_columns_measures_as_its_lines(runs in month()) {
            let cache = tempfile::tempdir().unwrap();
            let real = jiff::Timestamp::now();
            let shift = real.duration_since(now());
            let runs: Vec<Run> = runs
                .into_iter()
                .map(|mut run| {
                    run.at = run.at.checked_add(shift).unwrap();
                    run
                })
                .collect();
            for run in &runs {
                hook_runs::kept(cache.path(), run);
            }
            let since = real.checked_sub(jiff::SignedDuration::from_hours(24 * 30)).unwrap();
            let lines = hook_runs::read(cache.path(), since);
            let zone = jiff::tz::TimeZone::get("America/Santiago").unwrap();
            let given = declared(Some("v2"));
            let expected = from_runs(&lines, real, &zone, &given);
            for _ in 0..2 {
                let calls = hook_runs::read_calls(cache.path(), since);
                prop_assert_eq!(calls.len(), lines.len());
                prop_assert_eq!(measured_with(&calls, real, &zone, &given), expected.clone());
            }
        }
    }
}
