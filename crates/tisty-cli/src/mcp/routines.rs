use serde_json::Value;
use tisty_core::model::{Cadence, From, Repeat, Unit};

use super::Refused;
use super::asked::text;

const EVERY_AT_MOST: u16 = 366;

fn unit_named(said: &str) -> Option<Unit> {
    match said.trim_end_matches('s') {
        "day" | "daily" => Some(Unit::Day),
        "week" | "weekly" => Some(Unit::Week),
        "month" | "monthly" => Some(Unit::Month),
        "year" | "yearly" => Some(Unit::Year),
        _ => None,
    }
}

fn cadence_read(said: &str) -> Option<(Cadence, From)> {
    let lowered = said.trim().to_lowercase();
    let (spoken, from) = match lowered.strip_suffix(" after done") {
        Some(rest) => (rest.trim(), From::Done),
        None => (lowered.as_str(), From::Due),
    };
    let mut words = spoken.split_whitespace();
    let first = words.next()?;
    let (every, unit) = match first.parse::<u16>() {
        Ok(n) => (n, unit_named(words.next()?)?),
        Err(_) => (1, unit_named(first)?),
    };
    if words.next().is_some() || !(1..=EVERY_AT_MOST).contains(&every) {
        return None;
    }
    Some((Cadence { every, unit }, from))
}

pub(super) fn repeat_asked(
    args: &Value,
    is_part: bool,
    from_day: Option<jiff::civil::Date>,
) -> Result<Option<Repeat>, Refused> {
    let Some(said) = text(args, "repeat") else {
        if args.get("until").is_some_and(|one| !one.is_null()) {
            return Err(Refused::Tool(
                "`until` goes with `repeat`: the last day a routine comes back.".into(),
            ));
        }
        return Ok(None);
    };
    if is_part || args.get("parts").is_some() {
        return Err(Refused::Tool(
            "a routine neither holds parts nor is one: something that comes back never ends. \
             Create it on its own."
                .into(),
        ));
    }
    let Some((each, from)) = cadence_read(&said) else {
        return Err(Refused::Tool(format!(
            "`repeat` is \"day\", \"week\", \"month\", \"year\" or \"N <unit>\" like \"2 weeks\", \
             from 1 to {EVERY_AT_MOST}, with \" after done\" to count from when it is finished; \
             not {said:?}."
        )));
    };
    let until = match text(args, "until") {
        None => None,
        Some(day) => Some(day.parse::<jiff::civil::Date>().map_err(|_| {
            Refused::Tool(format!("`until` is a day like 2026-12-31, not {day:?}."))
        })?),
    };
    let starts = from_day.unwrap_or_else(|| jiff::ZonedDateTime::now().date());
    if until.is_some_and(|last| last < starts) {
        return Err(Refused::Tool(format!(
            "`until` falls before the routine's first day, {starts}: it would never come back."
        )));
    }
    Ok(Some(Repeat { from, each, until }))
}

#[cfg(test)]
#[path = "routines_test.rs"]
mod tests;
