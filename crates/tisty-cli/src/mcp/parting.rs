use serde_json::Value;
use tisty_core::api::documents::{attach, docs};

use super::asked::text;
use super::{Refused, ideas, papers, sectioned};

/// Long enough that reading it whole is a decision, not an accident.
pub(super) const WHOLE_UP_TO: usize = 12_000;

pub(super) enum Part {
    Outline,
    Held {
        body: String,
        from: usize,
        to: usize,
        next: Option<usize>,
        cut: bool,
    },
    PastEnd {
        from: usize,
        last: usize,
    },
}

pub(super) fn nothing_between(from: usize, to: usize, last: usize) -> Refused {
    Refused::Tool(match from > last {
        true => format!(
            "the page ends at line {last}, so `from` {from} names nothing to change. Nothing was \
             changed. Name lines from 1 to {last}, or add at the end with `doc_edit` \
             (`mode: \"append\"`)."
        ),
        false => format!(
            "`from` is line {from} and `to` is line {to}, so there is nothing between them. The \
             page ends at line {last}."
        ),
    })
}

/// The last line that fits in a budget of characters, counting from `start`.
pub(super) fn as_far_as(body: &str, start: usize, most: usize, last: usize) -> usize {
    let mut room = 0usize;
    let mut at = start;
    for line in body.lines().skip(start.saturating_sub(1)) {
        let next = room + line.chars().count() + 1;
        if next > most && at > start {
            break;
        }
        room = next;
        at += 1;
    }
    (at - 1).max(start).min(last)
}

// A paragraph is one line, so one alone may outgrow the room a part has.
fn held_part(body: &str, from: usize, fits: usize, to: usize) -> Part {
    let part = docs::lines_between(body, from, fits);
    let (part, cut) = match part.char_indices().nth(WHOLE_UP_TO) {
        Some((at, _)) => (format!("{}…", &part[..at]), true),
        None => (part, false),
    };
    Part::Held {
        body: part,
        from,
        to: fits,
        next: (fits < to).then_some(fits + 1),
        cut,
    }
}

fn bounded_part(body: &str, from: usize, to: usize, room: usize, last: usize) -> Part {
    let fits = as_far_as(body, from, room, last).min(to);
    let fits = match fits < to {
        true => idea_whole(body, from, fits),
        false => fits,
    };
    held_part(body, from, fits, to)
}

pub(super) fn part_asked(body: &str, args: &Value) -> Result<Part, Refused> {
    let last = body.lines().count().max(1);
    let room = args
        .get("chars")
        .and_then(Value::as_u64)
        .map_or(WHOLE_UP_TO, |asked| (asked as usize).min(WHOLE_UP_TO));
    let held = |from: usize, to: usize| Part::Held {
        body: docs::lines_between(body, from, to),
        from,
        to,
        next: None,
        cut: false,
    };

    if let Some(section) = sectioned::asked(body, args)?
        && let Some((from, to)) = docs::section_lines(body, section.at)
    {
        return Ok(bounded_part(body, from, to, room, last));
    }

    let from = args
        .get("from")
        .and_then(Value::as_u64)
        .map(|one| one as usize);
    let to = args
        .get("to")
        .and_then(Value::as_u64)
        .map(|one| one as usize);
    if from.is_some() || to.is_some() {
        let from = from.unwrap_or(1).max(1);
        // Reading past the end is a question with an empty answer, not a mistake.
        if from > last {
            return Ok(Part::PastEnd { from, last });
        }
        let to = to.unwrap_or(last).min(last);
        if from > to {
            return Err(nothing_between(from, to, last));
        }
        // Naming a run wide enough to cover the document was the way round the budget every other
        // way of reading one is held to.
        return Ok(bounded_part(body, from, to, room, last));
    }

    if args.get("chars").and_then(Value::as_u64).is_some() {
        let start = args
            .get("cursor")
            .and_then(Value::as_u64)
            .map(|one| one as usize)
            .unwrap_or(1)
            .max(1);
        if start > 1 {
            let now = attach::printed(body.as_bytes());
            match text(args, "print") {
                Some(then) if papers::same_print(&then, &now) => {}
                Some(_) => {
                    return Err(Refused::Tool(format!(
                        "this document was written since you read the part before it, so carrying \
                         on from line {start} would join two different versions. Read it again \
                         from the top, or ask `workspace_read` (`view: \"card\"`) for its card as \
                         it is now."
                    )));
                }
                None => {
                    return Err(Refused::Tool(
                        "carrying on from a `cursor` needs the `print` the part before it came \
                         with, so that the two halves are known to be the same document."
                            .into(),
                    ));
                }
            }
        }
        if start > last {
            return Ok(Part::PastEnd { from: start, last });
        }
        return Ok(bounded_part(body, start, last, room, last));
    }

    match (body.chars().count() > WHOLE_UP_TO, ideas::is_sheet(body)) {
        (false, _) => Ok(held(1, last)),
        // A sheet's headings are only the minutes its ideas came, so its outline would say nothing.
        (true, true) => {
            let to = idea_whole(body, 1, as_far_as(body, 1, WHOLE_UP_TO, last));
            Ok(held_part(body, 1, to, last))
        }
        (true, false) => Ok(Part::Outline),
    }
}

// On a sheet a part ends between two notes, never between a note's heading and its words.
fn idea_whole(body: &str, from: usize, to: usize) -> usize {
    if !ideas::is_sheet(body) {
        return to;
    }
    let lines: Vec<&str> = body.lines().collect();
    let mut end = to;
    while end > from && lines.get(end).is_some_and(|next| !next.trim().is_empty()) {
        end -= 1;
    }
    if end > from { end } else { to }
}
