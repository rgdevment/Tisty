use jiff::civil::{Date, Time};

use tisty_core::text::composed;

use crate::{Certainty, vocab::Vocabulary};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Today,
    Tomorrow,
    DayAfterTomorrow,
    Weekday(usize),
    NextWeekday(usize),
    InDays(i64),
    InWeeks(i64),
    InMonths(i64),
    OnDate(u8, Option<u8>, Option<i16>),
    OnDateNamed(u8, usize),
    EndOfWeek,
    EndOfMonth,
    EndOfNextWeek,
    EndOfNextMonth,
    Weekend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Date,
    Deadline,
}

#[derive(Debug, Clone)]
pub struct Found {
    pub anchor: Option<Anchor>,
    pub time: Option<Time>,
    pub role: Role,
    pub spans: Vec<(usize, usize)>,
    pub certainty: Certainty,
}

pub struct Token {
    pub word: String,
    pub start: usize,
    pub end: usize,
}

pub fn tokenize(input: &str) -> Vec<Token> {
    crate::words(input)
        .into_iter()
        .map(|(start, word)| Token {
            word: composed(
                &word
                    .trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase(),
            ),
            start,
            end: start + word.len(),
        })
        .collect()
}

#[derive(Default)]
pub struct Scanned {
    pub found: Option<Found>,
    pub also: Option<Found>,
    pub offer: Option<Found>,
}

enum Reading {
    Taken(Found),
    Offered(Found),
}

pub fn scan(tokens: &[Token], v: &Vocabulary) -> Scanned {
    let mut offer = None;

    for end in (0..=tokens.len()).rev() {
        match at(tokens, end, v) {
            Some(Reading::Taken(found)) => {
                let also = other_role(tokens, &found, v);
                return Scanned {
                    found: Some(found),
                    also,
                    offer: None,
                };
            }
            Some(Reading::Offered(found)) if offer.is_none() => offer = Some(found),
            _ => {}
        }
    }
    Scanned {
        found: None,
        also: None,
        offer,
    }
}

const NEARBY: usize = 12;

fn other_role(tokens: &[Token], taken: &Found, v: &Vocabulary) -> Option<Found> {
    let limit = taken.spans.iter().map(|(from, _)| *from).min()?;
    (limit.saturating_sub(NEARBY)..=limit)
        .rev()
        .find_map(|end| match at(tokens, end, v) {
            Some(Reading::Taken(found)) if found.role != taken.role => Some(found),
            _ => None,
        })
}

fn at(tokens: &[Token], end: usize, v: &Vocabulary) -> Option<Reading> {
    if end == 0 {
        return None;
    }
    let trailing = end == tokens.len();

    let mut cursor = end;
    let mut time = None;
    let mut assumed_hour = false;

    if let Some((t, from, guessed)) = match_time(tokens, cursor, v) {
        time = Some(t);
        cursor = from;
        assumed_hour = guessed;
    }

    let anchor = match_anchor(tokens, cursor, v).map(|(a, from)| {
        cursor = from;
        a
    });

    if anchor.is_none() && time.is_none() {
        return None;
    }

    if anchor.is_some() && names_part_of_day(tokens, cursor, end, v) {
        return None;
    }

    let role = role_before(tokens, cursor, v);
    let strong = trailing || time.is_some() || prefixed(tokens, cursor, v);

    if !strong && takes_complement(tokens, end, v) {
        return None;
    }

    let describes = qualifies_next(tokens, end, v);
    let ambiguous = (anchor.is_some() && time.is_none() && is_descriptive(tokens, cursor, v, role))
        || (!trailing && describes);

    if ambiguous
        && tokens
            .get(end)
            .is_some_and(|next| next.word.parse::<u16>().is_ok())
    {
        return None;
    }

    let certainty = if strong && !assumed_hour {
        Certainty::Sure
    } else {
        Certainty::Assumed
    };

    let from = if describes {
        cursor
    } else {
        skip_particles(tokens, cursor, v, role)
    };
    let mut spans = vec![(from, end)];
    let mut anchor = anchor;

    if anchor.is_none()
        && time.is_some()
        && let Some((found, from, to)) = anchor_before(tokens, cursor, v)
    {
        anchor = Some(found);
        spans.insert(0, (from, to));
    }

    let found = Found {
        anchor,
        time,
        role,
        spans,
        certainty,
    };
    Some(if ambiguous {
        Reading::Offered(found)
    } else {
        Reading::Taken(found)
    })
}

fn anchor_before(tokens: &[Token], limit: usize, v: &Vocabulary) -> Option<(Anchor, usize, usize)> {
    (0..limit).rev().find_map(|end| {
        let (anchor, from) = match_anchor(tokens, end, v)?;
        let role = role_before(tokens, from, v);
        if is_descriptive(tokens, from, v, role) || qualifies_next(tokens, end, v) {
            return None;
        }
        Some((anchor, skip_particles(tokens, from, v, role), end))
    })
}

fn takes_complement(tokens: &[Token], end: usize, v: &Vocabulary) -> bool {
    tokens
        .get(end)
        .is_some_and(|next| v.genitive.contains(&next.word.as_str()))
}

fn qualifies_next(tokens: &[Token], end: usize, v: &Vocabulary) -> bool {
    let Some(next) = tokens.get(end) else {
        return false;
    };
    let word = next.word.as_str();
    !(v.article.contains(&word)
        || v.linker.contains(&word)
        || v.date_prep.contains(&word)
        || v.deadline_prep.contains(&word)
        || v.time_prep.contains(&word)
        || v.in_prep.contains(&word)
        || v.spans_prep.contains(&word))
}

fn is_descriptive(tokens: &[Token], cursor: usize, v: &Vocabulary, role: Role) -> bool {
    if role == Role::Deadline || cursor == 0 {
        return false;
    }
    if !v.genitive.contains(&tokens[cursor - 1].word.as_str()) {
        return false;
    }
    !(cursor >= 2 && v.date_prep.contains(&tokens[cursor - 2].word.as_str()))
}

fn names_part_of_day(tokens: &[Token], cursor: usize, end: usize, v: &Vocabulary) -> bool {
    end == cursor + 1
        && v.day_part.contains(&tokens[cursor].word.as_str())
        && cursor > 0
        && v.article.contains(&tokens[cursor - 1].word.as_str())
}

fn prefixed(tokens: &[Token], cursor: usize, v: &Vocabulary) -> bool {
    (0..cursor).rev().take(3).any(|i| {
        let word = tokens[i].word.as_str();
        v.deadline_prep.contains(&word) || v.date_prep.contains(&word)
    })
}

fn role_before(tokens: &[Token], cursor: usize, v: &Vocabulary) -> Role {
    for i in (0..cursor).rev().take(3) {
        if v.deadline_prep.contains(&tokens[i].word.as_str()) {
            return Role::Deadline;
        }
        if v.date_prep.contains(&tokens[i].word.as_str()) {
            return Role::Date;
        }
        if !v.article.contains(&tokens[i].word.as_str()) {
            break;
        }
    }
    Role::Date
}

fn skip_particles(tokens: &[Token], cursor: usize, v: &Vocabulary, role: Role) -> usize {
    let mut i = cursor;
    while i > 0 {
        let w = tokens[i - 1].word.as_str();
        let droppable = v.article.contains(&w)
            || v.time_prep.contains(&w)
            || v.date_prep.contains(&w)
            || (role == Role::Deadline && v.deadline_prep.contains(&w));
        if !droppable {
            break;
        }
        i -= 1;
    }
    i
}

fn told_apart(tokens: &[Token], end: usize, v: &Vocabulary) -> Option<(Time, usize, bool)> {
    let part = tokens.get(end - 1)?.word.as_str();
    if !v.day_part.contains(&part) {
        return None;
    }

    let mut i = end - 1;
    while i > 0 {
        let w = tokens[i - 1].word.as_str();
        if !(v.article.contains(&w) || v.part_prep.contains(&w)) {
            break;
        }
        i -= 1;
    }
    if i == end - 1 {
        return None;
    }

    let (digits, suffix) = split_suffix(&tokens[i - 1].word, v);
    if suffix.is_some() {
        return None;
    }
    let hour: i8 = digits.parse().ok()?;
    let hour = match hour {
        12 if v.night_part.contains(&part) => 0,
        h if (1..12).contains(&h) && v.pm_part.contains(&part) => h + 12,
        h => h,
    };
    Some((Time::new(hour, 0, 0, 0).ok()?, i - 1, false))
}

fn match_time(tokens: &[Token], end: usize, v: &Vocabulary) -> Option<(Time, usize, bool)> {
    if end == 0 {
        return None;
    }
    if let Some(read) = told_apart(tokens, end, v) {
        return Some(read);
    }

    let last = &tokens[end - 1].word;

    if v.noon.contains(&last.as_str()) {
        return Some((
            Time::constant(12, 0, 0, 0),
            skip_time_preps(tokens, end - 1, v),
            false,
        ));
    }

    if (v.am.contains(&last.as_str()) || v.pm.contains(&last.as_str())) && end >= 2 {
        let joined = format!("{}{last}", tokens[end - 2].word);
        let preceded = end >= 3 && v.clock_prep.contains(&tokens[end - 3].word.as_str());
        if let Some((t, guessed)) = parse_clock(&joined, preceded, v) {
            return Some((t, skip_time_preps(tokens, end - 2, v), guessed));
        }
    }

    let preceded = end >= 2 && v.clock_prep.contains(&tokens[end - 2].word.as_str());
    let (t, guessed) = parse_clock(last, preceded, v)?;
    Some((t, skip_time_preps(tokens, end - 1, v), guessed))
}

fn skip_time_preps(tokens: &[Token], mut from: usize, v: &Vocabulary) -> usize {
    while from > 0 && v.time_prep.contains(&tokens[from - 1].word.as_str()) {
        from -= 1;
    }
    from
}

fn parse_clock(word: &str, preceded: bool, v: &Vocabulary) -> Option<(Time, bool)> {
    let (digits, suffix) = split_suffix(word, v);

    if let Some((h, m)) = digits.split_once(':') {
        let hour: i8 = h.parse().ok()?;
        let m: i8 = m.parse().ok()?;
        let (hour, guessed) = afternoon(hour, suffix, h.starts_with('0'));
        return Time::new(hour, m, 0, 0).ok().map(|t| (t, guessed));
    }

    if suffix.is_some() || preceded {
        let hour: i8 = digits.parse().ok()?;
        let (hour, guessed) = afternoon(hour, suffix, digits.starts_with('0'));
        return Time::new(hour, 0, 0, 0).ok().map(|t| (t, guessed));
    }
    None
}

#[derive(Clone, Copy)]
enum Meridiem {
    Am,
    Pm,
}

fn afternoon(hour: i8, suffix: Option<Meridiem>, padded: bool) -> (i8, bool) {
    match apply_suffix(hour, suffix) {
        Some(h) if suffix.is_none() && !padded && (1..=6).contains(&h) => (h + 12, true),
        Some(h) => (h, false),
        None => (hour, false),
    }
}

fn split_suffix<'w>(word: &'w str, v: &Vocabulary) -> (&'w str, Option<Meridiem>) {
    let said = v.am.iter().map(|s| (s, Meridiem::Am));
    for (s, meridiem) in said.chain(v.pm.iter().map(|s| (s, Meridiem::Pm))) {
        if let Some(rest) = word.strip_suffix(s) {
            return (rest, Some(meridiem));
        }
    }
    (word, None)
}

fn apply_suffix(hour: i8, suffix: Option<Meridiem>) -> Option<i8> {
    match suffix {
        Some(Meridiem::Pm) if hour < 12 => Some(hour + 12),
        Some(Meridiem::Am) if hour == 12 => Some(0),
        _ if (0..=23).contains(&hour) => Some(hour),
        _ => None,
    }
}

fn match_anchor(tokens: &[Token], end: usize, v: &Vocabulary) -> Option<(Anchor, usize)> {
    if end == 0 {
        return None;
    }

    let phrased = [
        (v.weekend, Anchor::Weekend),
        (v.end_of_month, Anchor::EndOfMonth),
        (v.next_week, Anchor::EndOfNextWeek),
        (v.next_month, Anchor::EndOfNextMonth),
        (v.this_week, Anchor::EndOfWeek),
    ];
    for (phrases, anchor) in phrased {
        if let Some(from) = match_phrase(tokens, end, phrases) {
            return Some((anchor, from));
        }
    }

    let last = tokens[end - 1].word.as_str();

    if v.today.contains(&last) {
        return Some((Anchor::Today, end - 1));
    }
    if v.tomorrow.contains(&last) {
        let after = end >= 2 && v.day_after.contains(&tokens[end - 2].word.as_str());
        if !after {
            return Some((Anchor::Tomorrow, end - 1));
        }
        let mut from = end - 2;
        while from > 0 && v.spelled_day.contains(&tokens[from - 1].word.as_str()) {
            from -= 1;
        }
        if from < end - 2 {
            while from > 0 && v.article.contains(&tokens[from - 1].word.as_str()) {
                from -= 1;
            }
        }
        return Some((Anchor::DayAfterTomorrow, from));
    }
    if let Some(day) = v.weekday_index(last) {
        let is_next = end > 1 && v.next.contains(&tokens[end - 2].word.as_str());
        let from = if is_next { end - 2 } else { end - 1 };
        return Some((
            if is_next {
                Anchor::NextWeekday(day)
            } else {
                Anchor::Weekday(day)
            },
            from,
        ));
    }

    if let Some(found) = match_offset(tokens, end, v) {
        return Some(found);
    }
    match_explicit_date(tokens, end, v)
}

fn match_phrase(tokens: &[Token], end: usize, phrases: &[&[&str]]) -> Option<usize> {
    for phrase in phrases {
        if end < phrase.len() {
            continue;
        }
        let from = end - phrase.len();
        if tokens[from..end]
            .iter()
            .zip(phrase.iter())
            .all(|(t, w)| t.word == *w)
        {
            return Some(from);
        }
    }
    None
}

const AT_MOST: i64 = 3_650;

fn match_offset(tokens: &[Token], end: usize, v: &Vocabulary) -> Option<(Anchor, usize)> {
    if end < 2 {
        return None;
    }
    let unit = tokens[end - 1].word.as_str();
    let amount_word = tokens[end - 2].word.as_str();

    let amount: i64 = if v.one.contains(&amount_word) {
        1
    } else {
        amount_word.parse().ok()?
    };
    if !(1..=AT_MOST).contains(&amount) {
        return None;
    }

    let anchor = if v.days_unit.contains(&unit) {
        Anchor::InDays(amount)
    } else if v.weeks_unit.contains(&unit) {
        Anchor::InWeeks(amount)
    } else if v.months_unit.contains(&unit) {
        Anchor::InMonths(amount)
    } else {
        return None;
    };

    let mut from = end - 2;
    let mut asked = false;
    let mut owned = false;
    while from > 0 {
        let w = tokens[from - 1].word.as_str();
        if v.in_prep.contains(&w) {
            asked = true;
            from -= 1;
        } else if v.article.contains(&w) {
            owned |= v.genitive.contains(&w);
            from -= 1;
        } else {
            break;
        }
    }

    let backed = from > 0 && {
        let before = tokens[from - 1].word.as_str();
        v.deadline_prep.contains(&before) || v.date_prep.contains(&before)
    };
    if owned && !asked && !backed {
        return None;
    }

    if from > 0 {
        let before = tokens[from - 1].word.as_str();
        let duration = v.past_prep.contains(&before)
            || (!asked && (v.spans_prep.contains(&before) || v.genitive.contains(&before)));
        if duration {
            return None;
        }
    }
    if tokens
        .get(end)
        .is_some_and(|next| v.past_prep.contains(&next.word.as_str()))
    {
        return None;
    }
    Some((anchor, from))
}

fn as_day(word: &str, v: &Vocabulary) -> Option<u8> {
    if v.first.contains(&word) {
        return Some(1);
    }
    let bare = v
        .ordinal_endings
        .iter()
        .find_map(|suffix| word.strip_suffix(suffix))
        .unwrap_or(word);
    bare.parse().ok().filter(|day| (1..=31).contains(day))
}

fn match_explicit_date(tokens: &[Token], end: usize, v: &Vocabulary) -> Option<(Anchor, usize)> {
    let last = tokens[end - 1].word.as_str();
    if v.idioms.contains(&last) {
        return None;
    }

    if let Ok(date) = last.parse::<Date>() {
        return Some((
            Anchor::OnDate(
                date.day() as u8,
                Some(date.month() as u8),
                Some(date.year()),
            ),
            end - 1,
        ));
    }

    let introduced = end < 2 || {
        let before = tokens[end - 2].word.as_str();
        before.is_empty()
            || v.article.contains(&before)
            || v.date_prep.contains(&before)
            || v.deadline_prep.contains(&before)
    };
    let slashed: Vec<&str> = last.split('/').collect();
    if introduced
        && let [d, m] | [d, m, _] = slashed.as_slice()
        && let (Ok(d), Ok(m)) = (d.parse::<u8>(), m.parse::<u8>())
        && (1..=31).contains(&d)
        && (1..=12).contains(&m)
    {
        let year = match slashed.as_slice() {
            [_, _, y] => {
                let n = y.parse::<i16>().ok()?;
                Some(if n < 100 { 2000 + n } else { n })
            }
            _ => None,
        };
        return Some((Anchor::OnDate(d, Some(m), year), end - 1));
    }

    if let Some(month) = v.month_index(last) {
        for back in 2..=3 {
            if end >= back
                && let Some(day) = as_day(&tokens[end - back].word, v)
            {
                return Some((Anchor::OnDate(day, Some(month), None), end - back));
            }
        }
        return None;
    }

    if let Some(day) = as_day(last, v) {
        for back in 2..=3 {
            if end >= back
                && let Some(month) = v.month_index(tokens[end - back].word.as_str())
            {
                return Some((Anchor::OnDate(day, Some(month), None), end - back));
            }
        }
        if end >= 2
            && let Some(named) = v.weekday_index(tokens[end - 2].word.as_str())
        {
            return Some((Anchor::OnDateNamed(day, named), end - 2));
        }
    }
    None
}
