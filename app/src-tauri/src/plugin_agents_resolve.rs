use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde_json::Value;
use tisty_core::State;
use tisty_core::api::mcp::agent::secret_in;
use tisty_core::api::syncing::agents::{self, Standing};
use tisty_core::api::syncing::linked as files;
use tisty_core::model::Kept;
use tisty_plugin::bridge::{LOCKED, Method, unlocks};
use tisty_plugin::calls::agents::cards::{AgentCopy, AgentLine};
use tisty_plugin::calls::agents::{AgentKeep, AgentsGetCopy, AgentsGetDiff, AgentsKeep};
use tisty_plugin::calls::docs::Body;
use tisty_plugin::calls::{Cause, Fault, Partly, read};
use tisty_plugin::record::Installed;

use super::named_places::place_named;
use super::told::as_declared;
use crate::answers::agent_docs::{self, Brought, Spot, as_brought};
use crate::answers::agents_sync::{self, Line, compared, too_long};
use crate::answers::papers::writable;
use crate::plugin_bridge::lacks;
use crate::plugin_bridge::proposed::{Looked, asked_for, asked_in_part, asked_whole, refused};
use crate::plugin_bridge::{Refused, admitted, doc_reached, json as said};
use crate::wiring::agents::Homes;
use crate::{Refusal, Session, held};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    File,
    Tisty,
    Copy(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Asked {
    file: String,
    at: String,
    side: Side,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    asked: Asked,
    print: String,
    twins: BTreeSet<String>,
    disk: Option<Vec<u8>>,
    was: Vec<u8>,
    will: Vec<u8>,
}

impl Change {
    fn does(&self) -> &'static str {
        match self.asked.side {
            Side::File => "takes",
            Side::Tisty if self.was == self.will => "keeps",
            Side::Tisty => "changes",
            Side::Copy(_) => "restores",
        }
    }
}

static WAITING: Mutex<BTreeMap<String, (String, Change)>> = Mutex::new(BTreeMap::new());

pub fn answered(
    session: &Mutex<Session>,
    record: &Installed,
    homes: &Homes,
    here: &str,
    method: Method,
    args: &Value,
) -> Result<Value, Fault> {
    let fresh = || {
        let mut session = held(session);
        session.reload().map_err(|_| Refused::Failed)?;
        Ok::<_, Refused>(session)
    };
    Ok(match method {
        Method::AgentsKeep => {
            let AgentsKeep {
                id,
                path,
                keep,
                copy,
            } = read(args)?;
            let asked = Asked {
                file: id.into_string(),
                at: path.into_string(),
                side: side(keep, copy.0)?,
            };
            let session = fresh()?;
            said(&look(&session, record, homes, here, asked)?)?
        }
        Method::AgentsGetDiff => {
            let AgentsGetDiff { id, path } = read(args)?;
            let place = (id.as_str(), path.as_str());
            let session = fresh()?;
            let spot = spot(&session, record, homes, here, place, Tells::File)?;
            let (lines, more) = differs(&session, record, &spot)?;
            let items = as_declared::<Vec<AgentLine>>(&lines)?;
            said(&Partly { items, more })?
        }
        Method::AgentsGetCopy => {
            let AgentsGetCopy { id, path, copy: n } = read(args)?;
            let place = (id.as_str(), path.as_str());
            let session = fresh()?;
            let spot = spot(&session, record, homes, here, place, Tells::File)?;
            let text = copy(&session, record, &spot, n.0)?;
            said(&AgentCopy {
                body: Body { text, cut: false },
            })?
        }
        _ => return Err(Refused::Unknown.into()),
    })
}

fn side(keep: AgentKeep, copy: Option<u64>) -> Result<Side, Fault> {
    match (keep, copy) {
        (AgentKeep::File, None) => Ok(Side::File),
        (AgentKeep::Tisty, None) => Ok(Side::Tisty),
        (AgentKeep::Copy, Some(n)) => Ok(Side::Copy(n)),
        _ => Err(Fault::invalid("copy")),
    }
}

/// What the plugin may come to read: the words of the file, or only whether the person said yes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tells {
    File,
    Nothing,
}

fn spot(
    session: &Session,
    record: &Installed,
    homes: &Homes,
    here: &str,
    (file, at): (&str, &str),
    tells: Tells,
) -> Result<Spot, Refused> {
    let reached = |file: &str| reached(session, record, file);
    if !reached(file) {
        return Err(Refused::Missing);
    }
    let spot = agent_docs::spot(session, homes, here, file, |one: &Path| {
        place_named(homes, &one.to_string_lossy()) == at
    })
    .map_err(stuck)?;
    let past = |file: &str| match tells {
        Tells::File => readable(session, record, file),
        Tells::Nothing => reached(file) || gone(session, record, file),
    };
    let whole =
        spot.target.files().all(reached) && spot.ledger.applied_at(&spot.target.at).all(past);
    match whole {
        true => Ok(spot),
        false => Err(Refused::Missing),
    }
}

fn reached(session: &Session, record: &Installed, file: &str) -> bool {
    let mut all = session.state.docs.values();
    all.any(|kept| kept.file == file && doc_reached(&session.state, record, kept))
}

// A document no longer there that the plugin could read before, or, once out of the trash too, that nobody can tell.
fn gone(session: &Session, record: &Installed, file: &str) -> bool {
    let state = &session.state;
    let mut trash = state.trash.values().map(|one| &one.kept);
    match trash.find(|kept| kept.file == file) {
        Some(kept) => (unlocks(record) || !bolted(state, kept)) && doc_reached(state, record, kept),
        None => unlocks(record) && !state.docs.values().any(|kept| kept.file == file),
    }
}

// A page is locked or archived with the document it belongs to, whichever of the two is in the trash.
fn bolted(state: &State, kept: &Kept) -> bool {
    let mother = kept.page_of.and_then(|up| {
        let thrown = || state.trash.get(&up).map(|one| &one.kept);
        state.docs.get(&up).or_else(thrown)
    });
    kept.locked || mother.is_some_and(|one| one.locked || state.held_away(one))
}

fn readable(session: &Session, record: &Installed, file: &str) -> bool {
    reached(session, record, file) || (unlocks(record) && gone(session, record, file))
}

// Words are told only to who reads every document they came from, or, when nobody can tell which, to who reads locked ones.
fn told(session: &Session, record: &Installed, from: &agents::Origin) -> Result<(), Refused> {
    match from {
        Some(docs) if docs.iter().all(|file| readable(session, record, file)) => Ok(()),
        Some(_) => Err(Refused::Missing),
        None if unlocks(record) => Ok(()),
        None => Err(lacks::of(record, LOCKED)),
    }
}

fn from_now(spot: &Spot, bytes: &[u8]) -> agents::Origin {
    agents::from_now(&spot.data, &spot.ledger, &spot.target, bytes)
}

fn stuck(why: Refusal) -> Refused {
    match why.code {
        "agentNoCard" | "agentNoPlace" => Refused::Missing,
        _ => Refused::Failed,
    }
}

fn unbrought(why: agents::Refused) -> Refused {
    match why {
        agents::Refused::Secret(_) => Refused::For(Cause::Secret),
        _ => Refused::Unfit,
    }
}

// Where they differ, and whether either is longer than the lines compared.
fn differs(
    session: &Session,
    record: &Installed,
    spot: &Spot,
) -> Result<(Vec<Line>, bool), Refused> {
    let now = match agents::standing(&spot.ledger, &spot.target) {
        Standing::Outside { now: Some(now), .. } | Standing::Both { now } => now,
        _ => return Ok((Vec::new(), false)),
    };
    told(session, record, &from_now(spot, &now))?;
    let wanted = agents::wanted(&spot.target).map_err(|_| Refused::Unfit)?;
    match secret_in(&now) {
        Some(_) => Err(Refused::For(Cause::Secret)),
        None => Ok((compared(&wanted, &now), too_long(&wanted) || too_long(&now))),
    }
}

fn copy(
    session: &Session,
    record: &Installed,
    spot: &Spot,
    copy: Option<u64>,
) -> Result<String, Refused> {
    if !spot.ledger.consented() {
        return Err(Refused::AgentsOff);
    }
    let bytes = match copy {
        Some(n) => {
            agents::read_kept(&spot.data, &spot.target.at, n).map_err(|_| Refused::Missing)?
        }
        None if files::escapes(&spot.target.root, &spot.target.at) => {
            return Err(Refused::For(Cause::Link));
        }
        None => files::on_disk(&spot.target.at)
            .map_err(refused)?
            .ok_or(Refused::Missing)?,
    };
    let from = match copy {
        Some(n) => agents::kept_from(&spot.data, &spot.target.at, n, &bytes),
        None => from_now(spot, &bytes),
    };
    told(session, record, &from)?;
    match secret_in(&bytes) {
        Some(_) => Err(Refused::For(Cause::Secret)),
        None => String::from_utf8(bytes).map_err(|_| Refused::Unfit),
    }
}

fn look(
    session: &Session,
    record: &Installed,
    homes: &Homes,
    here: &str,
    asked: Asked,
) -> Result<Looked, Refused> {
    let (spot, change) = worked_out(session, record, homes, here, asked)?;
    // A file that already reads as the document is written by Tisty from the yes on, so the person is asked all the same.
    if change.was == change.will && change.asked.side != Side::Tisty {
        return Ok(Looked::Settled);
    }
    let title = match change.asked.side {
        Side::File => Some(spot.taken_into.clone()),
        Side::Tisty => Some(spot.title.clone()),
        Side::Copy(_) => None,
    };
    let shown = match change.asked.side {
        Side::File => without_card(&change),
        _ => None,
    };
    let (was, will) = shown.unwrap_or_else(|| (change.was.clone(), change.will.clone()));
    let ticket = ulid::Ulid::generate().to_string();
    let (does, at, sides) = (change.does(), &spot.target.at, (Some(&*was), Some(&*will)));
    // The person sees all that comes in from outside Tisty. What a file loses, its backup keeps.
    let looked = match change.asked.side {
        Side::File if !spot.alone => asked_for(&ticket, does, at, title, sides)?,
        Side::File | Side::Copy(_) => asked_whole(&ticket, does, at, title, sides),
        Side::Tisty => asked_in_part(&ticket, does, at, title, sides),
    };
    WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(record.id.clone(), (ticket, change));
    Ok(looked)
}

fn without_card(change: &Change) -> Option<(Vec<u8>, Vec<u8>)> {
    let words = |side: &[u8]| agents::rendered(std::str::from_utf8(side).ok()?).ok();
    let (was, will) = (words(&change.was)?, words(&change.will)?);
    (was != will).then_some((was, will))
}

fn worked_out(
    session: &Session,
    record: &Installed,
    homes: &Homes,
    here: &str,
    asked: Asked,
) -> Result<(Spot, Change), Refused> {
    let tells = match asked.side {
        Side::File => Tells::File,
        Side::Tisty | Side::Copy(_) => Tells::Nothing,
    };
    let place = (asked.file.as_str(), asked.at.as_str());
    let spot = spot(session, record, homes, here, place, tells)?;
    if writable(&session.state, &asked.file).is_err() {
        return Err(Refused::Unfit);
    }
    let standing = agents::standing(&spot.ledger, &spot.target);
    let touched = matches!(
        standing,
        Standing::Outside { .. } | Standing::Both { .. } | Standing::Unproven
    );
    let brings = match &standing {
        Standing::Outside { now, piece } => now.is_some() && *piece == Some(spot.piece),
        Standing::Both { .. } => spot.target.pieces.len() == 1,
        _ => false,
    };
    let disk = files::on_disk(&spot.target.at).map_err(refused)?;
    let there = disk.clone().unwrap_or_default();
    let (was, will) = match asked.side {
        Side::File if brings => {
            told(session, record, &from_now(&spot, &there))?;
            if !spot.twins.iter().all(|one| reached(session, record, one)) {
                return Err(Refused::Missing);
            }
            if spot
                .twins
                .iter()
                .any(|one| writable(&session.state, one).is_err())
            {
                return Err(Refused::Unfit);
            }
            let body = agents::bring(&spot.ledger, &spot.target, spot.piece).map_err(unbrought)?;
            let will = as_brought(&spot.body, &body);
            (spot.body.clone().into_bytes(), will.into_bytes())
        }
        Side::Tisty if touched && !spot.memory => {
            let wanted =
                agents::overwritable(&spot.ledger, &spot.target).map_err(|_| Refused::Unfit)?;
            (there, wanted)
        }
        Side::Copy(n) => {
            agents::read_kept(&spot.data, &spot.target.at, n).map_err(|_| Refused::Missing)?;
            let copy = agents::restorable(&spot.data, &spot.ledger, &spot.target, n)
                .map_err(|_| Refused::Unfit)?;
            (there, copy)
        }
        _ => return Err(Refused::Unfit),
    };
    let twins = match asked.side {
        Side::File => spot.twins.clone(),
        _ => BTreeSet::new(),
    };
    let change = Change {
        asked,
        print: spot.print.clone(),
        twins,
        disk,
        was,
        will,
    };
    Ok((spot, change))
}

pub fn said_yes(
    session: &Mutex<Session>,
    record: &Installed,
    ticket: &str,
) -> Result<bool, Refused> {
    let homes = agents_sync::homes().map_err(|_| Refused::Failed)?;
    keep(session, record, &homes, &agents_sync::here(), ticket)
}

fn keep(
    session: &Mutex<Session>,
    record: &Installed,
    homes: &Homes,
    here: &str,
    ticket: &str,
) -> Result<bool, Refused> {
    if let Err(why) = admitted(record, Method::AgentsKeep) {
        disown(&record.id);
        return Err(why);
    }
    let mut session = held(session);
    session.reload().map_err(|_| Refused::Failed)?;
    let waiting = || WAITING.lock().unwrap_or_else(PoisonError::into_inner);
    let shown = waiting()
        .get(&record.id)
        .filter(|(one, _)| one == ticket)
        .map(|(_, change)| change.clone())
        .ok_or(Refused::Missing)?;
    let done = done(&mut session, record, homes, here, &shown);
    if done != Err(Refused::Failed) {
        waiting().remove(&record.id);
    }
    done
}

fn done(
    session: &mut Session,
    record: &Installed,
    homes: &Homes,
    here: &str,
    shown: &Change,
) -> Result<bool, Refused> {
    let (spot, now) = worked_out(session, record, homes, here, shown.asked.clone())?;
    if now != *shown {
        return Err(Refused::Changed);
    }
    let failed = |_: Refusal| Refused::Failed;
    match shown.asked.side {
        Side::File => {
            let body = agents::bring(&spot.ledger, &spot.target, spot.piece)
                .map_err(|_| Refused::Failed)?;
            let brought = Brought {
                file: &shown.asked.file,
                body: &body,
                by: &spot.target.assistant,
                seen: Some(&shown.print),
            };
            agent_docs::kept_in(session, Some(homes), brought).map_err(failed)?;
            Ok(true)
        }
        Side::Tisty => {
            let at = spot.target.at.to_string_lossy();
            agents_sync::kept_side(session, homes, here, &at, true).map_err(failed)?;
            Ok(false)
        }
        Side::Copy(n) => {
            agents::restore(&spot.data, &spot.ledger, &spot.target, n)
                .map_err(|_| Refused::Failed)?;
            Ok(false)
        }
    }
}

pub fn disown(plugin: &str) {
    WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(plugin);
}

#[cfg(test)]
#[path = "plugin_agents_resolve_test.rs"]
pub(super) mod tests;
