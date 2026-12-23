use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use tisty_core::api::syncing::agents::{self, Gate, Ledger, Seen, Standing};

use super::agents_draft::{Drafts, UNMADE};
use super::agents_homes;
use super::agents_sync::{self, gated, marked_led, refused, unled};
use super::cursor_copies::{self, Written};
use crate::wiring::agents::{self as places, Homes, Lead, Placed};
use crate::{Answer, Refusal, Session};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Touched {
    pub at: PathBuf,
    pub assistant: String,
    pub was: Option<Vec<u8>>,
    pub will: Option<Vec<u8>>,
}

/// Why a place of a change stays as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Left {
    /// Other words are there, or two documents want it: the person chooses in Agents.
    Asks,
    Gone,
    Paused,
    Empty,
    Shut,
    /// The person or their agent changed it, so it is not taken away.
    Changed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aside {
    pub at: PathBuf,
    pub files: Vec<String>,
    pub why: Left,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreseen {
    pub touched: Vec<Touched>,
    pub files: BTreeSet<String>,
    pub loses: BTreeSet<String>,
    pub held: BTreeSet<String>,
    aside: Vec<Aside>,
    seen: Ledger,
    ledger: Ledger,
    placed: Vec<Placed>,
    leads: Vec<Lead>,
    leaving: Vec<Written>,
}

/// What drafts would do. It holds no ledger nor round, so nothing worked out over words not yet said can be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expected {
    pub touched: Vec<Touched>,
    pub files: BTreeSet<String>,
    pub loses: BTreeSet<String>,
    pub held: BTreeSet<String>,
    pub aside: Vec<Aside>,
}

#[derive(Default)]
struct Outcome {
    touched: BTreeMap<String, Touched>,
    placed: Vec<Placed>,
    aside: Vec<(Placed, Left)>,
    held: BTreeSet<String>,
    leads: Vec<Lead>,
    leaving: Vec<Written>,
}

pub fn here(session: &Session, homes: &Homes, now: &Ledger, file: &str, here: bool) -> Foreseen {
    let choice = |gate: &Gate, ledger: &mut Ledger| {
        agents_homes::chosen(session, ledger, gate, homes, file, here);
        ledger.take_rule(file, here);
    };
    let mut one = foreseen(session, homes, now, false, choice, |ledger| {
        gated(session, ledger)
    });
    one.files.insert(file.to_string());
    one.loses.remove(file);
    one
}

/// What leaving those documents out of this computer writes, before any copy of theirs goes.
pub fn without(
    session: &Session,
    homes: &Homes,
    now: &Ledger,
    files: &BTreeSet<String>,
) -> Foreseen {
    let choice = |_: &Gate, ledger: &mut Ledger| {
        for file in files {
            ledger.take(file, false);
        }
    };
    foreseen(session, homes, now, false, choice, |ledger| {
        gated(session, ledger)
    })
}

impl Foreseen {
    pub const fn after(&self) -> &Ledger {
        &self.ledger
    }
}

impl From<Foreseen> for Expected {
    fn from(one: Foreseen) -> Self {
        Self {
            touched: one.touched,
            files: one.files,
            loses: one.loses,
            held: one.held,
            aside: one.aside,
        }
    }
}

pub fn drafted(session: &Session, homes: &Homes, now: &Ledger, drafts: &Drafts) -> Expected {
    let mut one = foreseen(
        session,
        homes,
        now,
        false,
        |_, ledger| drafts.marked(ledger),
        |ledger| drafts.gate(ledger),
    );
    one.files.remove(UNMADE);
    one.loses.remove(UNMADE);
    one.into()
}

pub fn led_again(session: &Session, homes: &Homes, now: &Ledger) -> Foreseen {
    foreseen(
        session,
        homes,
        now,
        true,
        |_, _| {},
        |ledger| gated(session, ledger),
    )
}

pub fn done(
    session: &Session,
    homes: &Homes,
    machine: &str,
    mut one: Foreseen,
) -> Answer<Vec<PathBuf>> {
    let data = session.paths.data();
    if Ledger::open(data, machine) != one.seen {
        return Err(Refusal::of("agentChanged"));
    }
    one.ledger.keep(data).map_err(refused)?;
    for lead in &one.leads {
        agents::lead_in(data, &one.ledger, &lead.target, &lead.line).map_err(refused)?;
    }
    agents_sync::rounded(data, &mut one.ledger, &one.placed);
    cursor_copies::taken_away(data, homes, &mut one.ledger, one.leaving);
    Ok(left_undone(&one.touched))
}

pub fn caught_up(
    session: &Session,
    homes: &Homes,
    machine: &str,
    shown: &[Touched],
) -> Vec<PathBuf> {
    let data = session.paths.data();
    let mut ledger = Ledger::open(data, machine);
    let gate = gated(session, &ledger);
    let now = outcome(homes, &gate, &mut ledger, false);
    let agreed: BTreeSet<String> = shown
        .iter()
        .map(|one| (agents::path_key(&one.at), one))
        .filter(|(key, one)| now.touched.get(key) == Some(one))
        .map(|(key, _)| key)
        .collect();
    let mut placed = now.placed;
    placed.retain(|one| agreed.contains(&agents::path_key(&one.target.at)));
    placed.extend(beside(now.aside, &agreed));
    agents_sync::rounded(data, &mut ledger, &placed);
    let mut leaving = now.leaving;
    leaving.retain(|one| agreed.contains(&agents::path_key(&one.at)));
    cursor_copies::taken_away(data, homes, &mut ledger, leaving);
    left_undone(shown)
}

// A line may go into a file that also waits for the person: the round has to see it, or it would take that file as settled.
fn beside(
    aside: Vec<(Placed, Left)>,
    keys: &BTreeSet<String>,
) -> impl Iterator<Item = Placed> + '_ {
    aside
        .into_iter()
        .map(|(one, _)| one)
        .filter(|one| keys.contains(&agents::path_key(&one.target.at)))
}

fn left_undone(shown: &[Touched]) -> Vec<PathBuf> {
    shown
        .iter()
        .filter(|it| std::fs::read(&it.at).ok() != it.will)
        .map(|it| it.at.clone())
        .collect()
}

fn foreseen(
    session: &Session,
    homes: &Homes,
    now: &Ledger,
    leads_back: bool,
    change: impl FnOnce(&Gate, &mut Ledger),
    opened: impl FnOnce(&Ledger) -> Gate,
) -> Foreseen {
    let gate = gated(session, now);
    let before = outcome(homes, &gate, &mut now.clone(), false);
    let mut ledger = now.clone();
    change(&gate, &mut ledger);
    let opened = opened(&ledger);
    let mut after = outcome(homes, &opened, &mut ledger, leads_back);

    let mut keys: BTreeSet<String> = after
        .touched
        .iter()
        .filter(|(key, one)| before.touched.get(*key) != Some(*one))
        .map(|(key, _)| key.clone())
        .collect();
    let led: Vec<String> = after
        .placed
        .iter()
        .filter(|one| led_into(one, &keys) && awaits_line(one))
        .map(|one| agents::path_key(&one.target.at))
        .filter(|key| after.touched.contains_key(key))
        .collect();
    keys.extend(led);

    let loses = displaced(now, &before.placed, &after, &keys);
    let known: BTreeSet<(String, Vec<String>)> = before.placed.iter().map(standing_as).collect();
    let mut placed = std::mem::take(&mut after.placed);
    placed.retain(|one| {
        let (key, _) = &standing_as(one);
        match after.touched.contains_key(key) {
            true => keys.contains(key),
            false => led_into(one, &keys) || !known.contains(&standing_as(one)),
        }
    });
    after.touched.retain(|key, _| keys.contains(key));
    after
        .leaving
        .retain(|one| keys.contains(&agents::path_key(&one.at)));
    let mut files = turned(&gate, &opened);
    files.extend(placed.iter().flat_map(|one| one.files.clone()));
    let aside = after
        .aside
        .iter()
        .map(|(one, why)| Aside {
            at: one.target.at.clone(),
            files: one.files.clone(),
            why: *why,
        })
        .collect();
    placed.extend(beside(after.aside, &keys));
    Foreseen {
        aside,
        touched: after.touched.into_values().collect(),
        files,
        loses,
        held: after.held,
        seen: now.clone(),
        ledger,
        placed,
        leads: after.leads,
        leaving: after.leaving,
    }
}

// A file only taken away loses nobody: its skill still stands in the folder it is read from.
fn displaced(
    now: &Ledger,
    before: &[Placed],
    after: &Outcome,
    keys: &BTreeSet<String>,
) -> BTreeSet<String> {
    let of = |all: &[Placed], key: &str| -> BTreeSet<String> {
        all.iter()
            .filter(|one| agents::path_key(&one.target.at) == key)
            .flat_map(|one| one.files.clone())
            .collect()
    };
    let mut out = BTreeSet::new();
    for (key, one) in &after.touched {
        if !keys.contains(key) || one.will.is_none() {
            continue;
        }
        let stays = of(&after.placed, key);
        if stays.is_empty() {
            continue;
        }
        let mut was = of(before, key);
        was.extend(now.applied_at(&one.at).map(str::to_string));
        out.extend(was.into_iter().filter(|file| !stays.contains(file)));
    }
    out
}

fn standing_as(one: &Placed) -> (String, Vec<String>) {
    (agents::path_key(&one.target.at), one.files.clone())
}

fn led_into(one: &Placed, keys: &BTreeSet<String>) -> bool {
    one.lead_in
        .as_ref()
        .is_some_and(|lead| keys.contains(&agents::path_key(&lead.target.at)))
}

fn awaits_line(one: &Placed) -> bool {
    one.lead_in
        .as_ref()
        .is_some_and(|lead| agents::lacks(&lead.target, &lead.line))
}

const fn left_for(standing: &Standing) -> Left {
    match standing {
        Standing::Outside { now: None, .. } => Left::Gone,
        Standing::Off | Standing::NoConsent => Left::Paused,
        Standing::Empty => Left::Empty,
        Standing::Linked | Standing::Unreadable(_) | Standing::Broken { .. } => Left::Shut,
        _ => Left::Asks,
    }
}

fn turned(before: &Gate, after: &Gate) -> BTreeSet<String> {
    after
        .all_seen()
        .filter(|(file, seen)| before.seen(file) != Some(*seen))
        .filter(|(file, seen)| *seen == Seen::Admitted || before.seen(file) == Some(Seen::Admitted))
        .map(|(file, _)| file.to_string())
        .collect()
}

fn outcome(homes: &Homes, gate: &Gate, ledger: &mut Ledger, leads_back: bool) -> Outcome {
    ledger.taken_all(gate.admitted().iter().map(agents::Admitted::file));
    agents_homes::let_in(gate, ledger);
    ledger.wait_all(gate.unclaimed());
    let placed = places::targets(homes, gate, ledger);
    marked_led(ledger, &placed);
    let placing: BTreeSet<String> = placed
        .iter()
        .map(|one| agents::path_key(&one.target.at))
        .collect();

    let mut out = Outcome::default();
    let mut settled = BTreeSet::new();
    for one in placed {
        if let Some(lead) = one.lead_in.as_ref().filter(|lead| unled(ledger, lead)) {
            if !leads_back {
                continue;
            }
            out.lead(lead);
            out.leads.push(lead.clone());
        }
        match agents::standing(ledger, &one.target) {
            Standing::Write => out.write(&one),
            Standing::UpToDate | Standing::Agreed => {}
            other => {
                if other == Standing::Held {
                    out.held.extend(one.files.clone());
                }
                out.aside.push((one, left_for(&other)));
                continue;
            }
        }
        settled.insert(agents::path_key(&one.target.at));
        if let Some(lead) = &one.lead_in {
            out.lead(lead);
        }
        out.placed.push(one);
    }
    out.leaving = cursor_copies::leaving(homes, gate, ledger, &placing, &settled);
    for one in out.leaving.clone() {
        out.take_away(&one.at);
    }
    out
}

impl Outcome {
    fn write(&mut self, one: &Placed) {
        let (Ok(was), Ok(will)) = (agents::seen(&one.target), agents::wanted(&one.target)) else {
            return;
        };
        self.put(&one.target.at, &one.target.assistant, was, Some(will));
    }

    fn lead(&mut self, lead: &Lead) {
        let at = &lead.target.at;
        let Ok(was) = agents::seen(&lead.target) else {
            return;
        };
        let base = match self.touched.get(&agents::path_key(at)) {
            Some(one) => one.will.clone(),
            None => was.clone(),
        };
        if let Ok(Some(will)) = agents::with_line(&base.unwrap_or_default(), &lead.line) {
            self.put(at, &lead.target.assistant, was, Some(will));
        }
    }

    fn take_away(&mut self, at: &Path) {
        if let Ok(was) = std::fs::read(at) {
            self.put(at, "cursor", Some(was), None);
        }
    }

    fn put(&mut self, at: &Path, assistant: &str, was: Option<Vec<u8>>, will: Option<Vec<u8>>) {
        let one = Touched {
            at: at.to_path_buf(),
            assistant: assistant.to_string(),
            was,
            will,
        };
        self.touched.insert(agents::path_key(at), one);
    }
}

#[cfg(test)]
#[path = "agents_foreseen_test.rs"]
mod tests;
