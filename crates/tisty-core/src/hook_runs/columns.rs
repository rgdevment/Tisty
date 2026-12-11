use super::Outcome;
use super::calls::{Calls, Id, NONE};

const MAGIC: &[u8; 4] = b"THRC";
const FORMAT: u32 = 1;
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

fn said(flag: Option<bool>) -> u8 {
    match flag {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    }
}

fn unsaid(code: u8) -> Option<Option<bool>> {
    match code {
        0 => Some(None),
        1 => Some(Some(false)),
        2 => Some(Some(true)),
        _ => None,
    }
}

// An id that is not a ULID gives none, and its day is read from its lines.
pub(super) fn written(calls: &Calls, covered: u64) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(64 + calls.len() * 64);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT.to_le_bytes());
    out.extend_from_slice(&covered.to_le_bytes());
    out.extend_from_slice(&u32::try_from(calls.len()).ok()?.to_le_bytes());
    out.extend_from_slice(&u32::try_from(calls.names.len()).ok()?.to_le_bytes());
    for name in &calls.names {
        out.extend_from_slice(&u32::try_from(name.len()).ok()?.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
    }
    for id in &calls.id {
        let Id::Ulid(number) = id else { return None };
        out.extend_from_slice(&number.to_le_bytes());
    }
    for at in &calls.at {
        out.extend_from_slice(&at.as_second().to_le_bytes());
    }
    for at in &calls.at {
        out.extend_from_slice(&at.subsec_nanosecond().to_le_bytes());
    }
    for column in [
        &calls.hook,
        &calls.agent,
        &calls.event,
        &calls.tool,
        &calls.distro,
        &calls.version,
        &calls.timeout_s,
    ] {
        for one in column {
            out.extend_from_slice(&one.to_le_bytes());
        }
    }
    for outcome in &calls.outcome {
        let code = OUTCOMES.iter().position(|one| one == outcome)?;
        out.push(u8::try_from(code).ok()?);
    }
    for row in 0..calls.len() {
        let flags = u8::from(calls.code[row].is_some())
            | u8::from(calls.took_ms[row].is_some()) << 1
            | said(calls.published[row]) << 2
            | said(calls.acted[row]) << 4
            | said(calls.spoke[row]) << 6;
        out.push(flags);
    }
    for code in &calls.code {
        out.extend_from_slice(&code.unwrap_or_default().to_le_bytes());
    }
    for took in &calls.took_ms {
        out.extend_from_slice(&took.unwrap_or_default().to_le_bytes());
    }
    Some(out)
}

struct Reading<'a> {
    left: &'a [u8],
}

impl<'a> Reading<'a> {
    fn take(&mut self, many: usize) -> Option<&'a [u8]> {
        if self.left.len() < many {
            return None;
        }
        let (taken, left) = self.left.split_at(many);
        self.left = left;
        Some(taken)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn column<const N: usize, T>(
        &mut self,
        rows: usize,
        each: impl Fn([u8; N]) -> T,
    ) -> Option<Vec<T>> {
        let bytes = self.take(rows.checked_mul(N)?)?;
        Some(
            bytes
                .as_chunks::<N>()
                .0
                .iter()
                .map(|one| each(*one))
                .collect(),
        )
    }

    fn names(&mut self, rows: usize, names: u32, optional: bool) -> Option<Vec<u32>> {
        let column = self.column(rows, u32::from_le_bytes)?;
        column
            .iter()
            .all(|one| *one < names || (optional && *one == NONE))
            .then_some(column)
    }
}

pub(super) fn read(bytes: &[u8], covered: u64) -> Option<Calls> {
    let mut reading = Reading { left: bytes };
    if reading.take(MAGIC.len())? != MAGIC
        || reading.u32()? != FORMAT
        || reading.array().map(u64::from_le_bytes)? != covered
    {
        return None;
    }
    let rows = usize::try_from(reading.u32()?).ok()?;
    let mut calls = Calls::default();
    for _ in 0..reading.u32()? {
        let length = usize::try_from(reading.u32()?).ok()?;
        let name = std::str::from_utf8(reading.take(length)?).ok()?;
        if calls.name(name) as usize + 1 != calls.names.len() {
            return None;
        }
    }
    let names = u32::try_from(calls.names.len()).ok()?;
    calls.id = reading.column(rows, |one| Id::Ulid(u128::from_le_bytes(one)))?;
    let seconds = reading.column(rows, i64::from_le_bytes)?;
    let nanos = reading.column(rows, i32::from_le_bytes)?;
    calls.at = seconds
        .into_iter()
        .zip(nanos)
        .map(|(second, nano)| jiff::Timestamp::new(second, nano).ok())
        .collect::<Option<_>>()?;
    calls.hook = reading.names(rows, names, false)?;
    calls.agent = reading.names(rows, names, false)?;
    calls.event = reading.names(rows, names, false)?;
    calls.tool = reading.names(rows, names, true)?;
    calls.distro = reading.names(rows, names, true)?;
    calls.version = reading.names(rows, names, true)?;
    calls.timeout_s = reading.column(rows, u32::from_le_bytes)?;
    calls.outcome = reading
        .column(rows, |[one]: [u8; 1]| {
            OUTCOMES.get(usize::from(one)).copied()
        })?
        .into_iter()
        .collect::<Option<_>>()?;
    let flags = reading.column(rows, |[one]: [u8; 1]| one)?;
    let codes = reading.column(rows, i32::from_le_bytes)?;
    let took = reading.column(rows, u64::from_le_bytes)?;
    if !reading.left.is_empty() {
        return None;
    }
    for (row, flag) in flags.into_iter().enumerate() {
        calls.code.push((flag & 1 != 0).then_some(codes[row]));
        calls.took_ms.push((flag & 2 != 0).then_some(took[row]));
        calls.published.push(unsaid(flag >> 2 & 3)?);
        calls.acted.push(unsaid(flag >> 4 & 3)?);
        calls.spoke.push(unsaid(flag >> 6 & 3)?);
    }
    Some(calls)
}

#[cfg(test)]
#[path = "columns_test.rs"]
mod tests;
