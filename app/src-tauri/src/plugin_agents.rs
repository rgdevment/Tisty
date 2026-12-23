use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::syncing::agents::{self, Ledger};
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::record::Installed;

use crate::answers::{
    agent_docs, agent_rows, agent_skills, agents_readers, agents_sync, agents_takeable,
    skill_meter, user_hooks,
};
use crate::plugin_bridge::{Refused, doc_reached, json, text_arg};
use crate::wiring::agents::{Homes, shown_home};
use crate::{Session, held};

#[path = "plugin_agents_form.rs"]
pub mod form;
#[path = "plugin_agents_hooks.rs"]
pub mod hooks;
#[path = "plugin_agents_resolve.rs"]
pub mod resolve;
#[path = "plugin_agents_tickets.rs"]
mod tickets;
#[path = "plugin_agents_write.rs"]
pub mod write;

const LONGEST_NAME: usize = 1024;
const MOST_FILES: usize = 500;

pub const fn answers(method: Method) -> bool {
    write::answers(method)
        || hooks::answers(method)
        || matches!(
            method,
            Method::AgentsCheck
                | Method::AgentsList
                | Method::AgentsListWaiting
                | Method::AgentsListReaders
                | Method::AgentsPlanSkill
                | Method::AgentsGetMeters
                | Method::AgentsGet
                | Method::AgentsGetDiff
                | Method::AgentsGetCopy
                | Method::AgentsKeep
                | Method::AgentsOpenImport
        )
}

#[derive(Debug, Serialize)]
struct Stands {
    #[serde(flatten)]
    stance: agents_sync::Stance,
    home: Option<String>,
}

#[derive(Debug, Serialize)]
struct Waiting {
    files: Option<Vec<String>>,
    memories: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Readers {
    readers: Vec<agents_readers::ReaderSaid>,
    short: Vec<agent_skills::Short>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Meters {
    hooks: Vec<user_hooks::HookMeter>,
    skills: Vec<skill_meter::SkillMeter>,
    counts_skills: bool,
}

// This computer's own folder in AGENTS, once it is there.
fn own_folder(session: &Session) -> Option<String> {
    let root = agents_sync::root_of(&session.state)?;
    let (at, unmade) = agents::computer_folder(&session.state, root, session.store.device());
    unmade.is_none().then(|| at.to_string())
}

pub fn call(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    if hooks::answers(method) {
        return unless_stopped(stopped, || hooks::call(session, record, method, args));
    }
    let homes = agents_sync::homes().map_err(|_| Refused::Failed)?;
    unless_stopped(stopped, || {
        answered(session, record, &homes, &agents_sync::here(), method, args)
    })
}

fn unless_stopped(
    stopped: &dyn Fn() -> bool,
    work: impl FnOnce() -> Result<Value, Refused>,
) -> Result<Value, Refused> {
    if stopped() {
        return Err(Refused::Cancelled);
    }
    let said = work()?;
    match stopped() {
        true => Err(Refused::Cancelled),
        false => Ok(said),
    }
}

fn answered(
    session: &Mutex<Session>,
    record: &Installed,
    homes: &Homes,
    here: &str,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    match method {
        Method::AgentsCheck => {
            let session = held(session);
            json(&Stands {
                stance: agents_sync::stance(&session, homes, here),
                home: own_folder(&session),
            })
        }
        Method::AgentsList => json(&rows(session, record, only(args)?)),
        Method::AgentsListWaiting => {
            let session = held(session);
            json(&Waiting {
                files: agents_takeable::takeable(&session, homes, here)
                    .map(|all| all.iter().map(|at| from_home(homes, at)).collect()),
                memories: agents_takeable::memory_waiting(&session, homes, here)
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            })
        }
        Method::AgentsListReaders => {
            let named = Named::of(&rows(session, record, None));
            let session = held(session);
            let mut readers = agents_readers::readers_said(&session, homes, here);
            for one in &mut readers {
                one.folder = from_home(homes, &one.folder);
                one.clashes.retain(|skill| named.skills.contains(skill));
            }
            let mut short = agent_skills::short_here(&session, homes, here);
            short.retain(|one| named.files.contains(&one.file));
            json(&Readers { readers, short })
        }
        Method::AgentsPlanSkill => {
            let name = named(args, "name")?.ok_or(Refused::Invalid)?;
            let to = named(args, "to")?.ok_or(Refused::Invalid)?;
            let from = named(args, "from")?;
            json(&agent_skills::planned(session, homes, name, from, to))
        }
        Method::AgentsGetMeters => {
            let named = Named::of(&rows(session, record, None));
            let mut skills = skill_meter::skill_meters(session, homes, here);
            skills.retain(|one| named.skills.contains(&one.skill));
            json(&Meters {
                hooks: hooks_told(user_hooks::hook_meters(session), record, &named),
                skills,
                counts_skills: held(session).config.skill_use(),
            })
        }
        Method::AgentsGet => {
            let file = named(args, "id")?.ok_or(Refused::Invalid)?;
            card(session, record, homes, here, file)
        }
        Method::AgentsGetDiff | Method::AgentsGetCopy | Method::AgentsKeep => {
            resolve::answered(session, record, homes, here, method, args)
        }
        Method::AgentsOpenImport => importing(&held(session), here, args),
        one if write::answers(one) => write::answered(session, record, homes, here, one, args),
        _ => Err(Refused::Unknown),
    }
}

// The first yes to Agents is Tisty's own to ask for: a plugin only opens the dialog that comes after it.
fn importing(session: &Session, here: &str, args: &Value) -> Result<Value, Refused> {
    if !args.as_object().is_some_and(serde_json::Map::is_empty) {
        return Err(Refused::Invalid);
    }
    let ledger = Ledger::open(session.paths.data(), here);
    match agents_sync::root_of(&session.state).is_some() && ledger.consented() {
        true => Ok(Value::Null),
        false => Err(Refused::Closed),
    }
}

fn card(
    session: &Mutex<Session>,
    record: &Installed,
    homes: &Homes,
    here: &str,
    file: &str,
) -> Result<Value, Refused> {
    let mut session = held(session);
    session.reload().map_err(|_| Refused::Failed)?;
    let may = |file: &str| {
        let mut all = session.state.docs.values();
        all.any(|kept| kept.file == file && doc_reached(&session.state, record, kept))
    };
    if !may(file) {
        return Err(Refused::Denied);
    }
    let card = agent_docs::card_naming(&session, Some(homes), here, file, &may);
    let Some(card) = card.map_err(|_| Refused::Failed)? else {
        return Ok(Value::Null);
    };
    let mut card = json(&card)?;
    for place in card["places"].as_array_mut().into_iter().flatten() {
        place["lines"] = Value::Array(Vec::new());
        place["filePrint"] = Value::Null;
        place["at"] = home_of(homes, &place["at"]);
        if !place["theirs"].is_null() {
            place["theirs"]["unit"] = home_of(homes, &place["theirs"]["unit"]);
        }
    }
    for waiting in ["proposal", "agreeing"] {
        let Some(waiting) = card[waiting].as_object_mut() else {
            continue;
        };
        for (name, words) in waiting {
            if ["lines", "signals"].contains(&name.as_str()) {
                *words = Value::Array(Vec::new());
            }
        }
    }
    Ok(card)
}

fn home_of(homes: &Homes, at: &Value) -> Value {
    at.as_str()
        .map_or(Value::Null, |at| Value::String(from_home(homes, at)))
}

#[derive(Debug, Default)]
struct Named {
    files: BTreeSet<String>,
    skills: BTreeSet<String>,
}

impl Named {
    fn of(rows: &[agent_rows::Row]) -> Self {
        Self {
            files: rows.iter().map(|one| one.file.clone()).collect(),
            skills: rows
                .iter()
                .filter_map(|one| one.shown.skill.clone())
                .collect(),
        }
    }
}

fn hooks_told(
    mut hooks: Vec<user_hooks::HookMeter>,
    record: &Installed,
    named: &Named,
) -> Vec<user_hooks::HookMeter> {
    hooks.retain(|one| {
        one.file
            .as_ref()
            .is_some_and(|file| named.files.contains(file))
    });
    if !holds(record, Method::PlatformListWsl.permission()) {
        for one in &mut hooks {
            one.meter.seats.clear();
        }
    }
    hooks
}

fn from_home(homes: &Homes, at: &str) -> String {
    shown_home(homes, Path::new(at))
}

fn rows(
    session: &Mutex<Session>,
    record: &Installed,
    only: Option<Vec<String>>,
) -> Vec<agent_rows::Row> {
    let ((docs, files), shared) = {
        let session = held(session);
        let reached: BTreeSet<&str> = session
            .state
            .docs
            .values()
            .filter(|kept| doc_reached(&session.state, record, kept))
            .map(|kept| kept.file.as_str())
            .collect();
        let (docs, mut files) = agent_rows::listed(&session);
        files.retain(|file| reached.contains(file.as_str()));
        ((docs, files), agent_rows::shared(&session))
    };
    agent_rows::rows(&docs, &agent_rows::asked_for(files, only), &shared)
}

fn only(args: &Value) -> Result<Option<Vec<String>>, Refused> {
    match &args["only"] {
        Value::Null => Ok(None),
        Value::Array(all) if all.len() <= MOST_FILES => all
            .iter()
            .map(|one| one.as_str().map(str::to_owned).ok_or(Refused::Invalid))
            .collect::<Result<_, _>>()
            .map(Some),
        _ => Err(Refused::Invalid),
    }
}

fn named<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, Refused> {
    let said = text_arg(args, key)?;
    match said {
        Some(said) if said.is_empty() || said.len() > LONGEST_NAME => Err(Refused::Invalid),
        said => Ok(said),
    }
}

#[cfg(test)]
#[path = "plugin_agents_test.rs"]
mod tests;
