use serde_json::Value;
use tisty_core::model::{Cadence, From, Repeat, Unit};

use super::Refused;
use super::asked::text;

const EVERY_AT_MOST: u64 = 366;

pub(super) fn repeat_asked(args: &Value, is_part: bool) -> Result<Option<Repeat>, Refused> {
    let Some(said) = args.get("repeat").filter(|one| !one.is_null()) else {
        if args.get("until").is_some() {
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
    let unit = match said.get("unit").and_then(Value::as_str) {
        Some("day") => Unit::Day,
        Some("week") => Unit::Week,
        Some("month") => Unit::Month,
        Some("year") => Unit::Year,
        _ => {
            return Err(Refused::Tool(
                "`repeat.unit` is \"day\", \"week\", \"month\" or \"year\".".into(),
            ));
        }
    };
    let every = match said.get("every") {
        None => 1,
        Some(one) => one
            .as_u64()
            .filter(|n| (1..=EVERY_AT_MOST).contains(n))
            .ok_or_else(|| {
                Refused::Tool(format!(
                    "`repeat.every` is a whole number from 1 to {EVERY_AT_MOST}."
                ))
            })?,
    };
    let from = match said.get("from").and_then(Value::as_str) {
        None | Some("due") => From::Due,
        Some("done") => From::Done,
        Some(_) => {
            return Err(Refused::Tool(
                "`repeat.from` is \"due\", counted from its day, or \"done\", from when it is \
                 finished."
                    .into(),
            ));
        }
    };
    let until = match text(args, "until") {
        None => None,
        Some(day) => Some(day.parse::<jiff::civil::Date>().map_err(|_| {
            Refused::Tool(format!("`until` is a day like 2026-12-31, not {day:?}."))
        })?),
    };
    Ok(Some(Repeat {
        from,
        each: Cadence {
            every: u16::try_from(every).unwrap_or(1),
            unit,
        },
        until,
    }))
}
