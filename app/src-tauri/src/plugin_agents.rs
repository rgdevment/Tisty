use std::collections::BTreeSet;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::syncing::agents::{self, Ledger};
use tisty_plugin::bridge::{Kind, Method, Target, holds, reaches};
use tisty_plugin::calls::agents::cards::AgentDoc;
use tisty_plugin::calls::agents::meters::AgentsMeters;
use tisty_plugin::calls::agents::rows::{AgentWhom, AgentsReaders, AgentsWaiting};
use tisty_plugin::calls::agents::{
    AgentsCheck, AgentsGet, AgentsGetMeters, AgentsGetReaders, AgentsGetWaiting, AgentsList,
    AgentsOpenImport, AgentsPlanSkill,
};
use tisty_plugin::calls::{Fault, Listed, read};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;

use crate::answers::{
    agent_docs, agent_rows, agent_skills, agents_readers, agents_sync, agents_takeable,
    skill_meter, user_hooks,
};
use crate::plugin_bridge::{Refused, doc_reached, json, lacks};
use crate::wiring::agents::Homes;
use crate::{Session, held};
use named_places::place_named;

#[path = "plugin_agents_entry.rs"]
pub mod entry;
#[path = "plugin_agents_form.rs"]
pub mod form;
#[path = "plugin_agents_hooks.rs"]
pub mod hooks;
#[path = "plugin_agents_places.rs"]
pub(crate) mod named_places;
#[path = "plugin_agents_resolve.rs"]
pub mod resolve;
#[path = "plugin_agents_tickets.rs"]
mod tickets;
#[path = "plugin_agents_told.rs"]
mod told;
#[path = "plugin_agents_trying.rs"]
pub mod trying;
#[path = "plugin_agents_write.rs"]
pub mod write;

pub const fn answers(method: Method) -> bool {
    write::answers(method)
        || hooks::answers(method)
        || matches!(
            method,
            Method::AgentsCheck
                | Method::AgentsList
                | Method::AgentsGetWaiting
                | Method::AgentsGetReaders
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
    #[serde(rename = "doorOpen")]
    door_open: bool,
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
) -> Result<Value, Fault> {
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
    work: impl FnOnce() -> Result<Value, Fault>,
) -> Result<Value, Fault> {
    if stopped() {
        return Err(Refused::Cancelled.into());
    }
    let said = work()?;
    match stopped() {
        true => Err(Refused::Cancelled.into()),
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
) -> Result<Value, Fault> {
    Ok(match method {
        Method::AgentsCheck => {
            let AgentsCheck {} = read(args)?;
            let session = held(session);
            files_told(&session, record)?;
            json(&told::state(&Stands {
                stance: agents_sync::stance(&session, homes, here),
                home: own_folder(&session),
                door_open: session.config.agent_id.is_some(),
            })?)?
        }
        Method::AgentsList => {
            let AgentsList { only } = read(args)?;
            let only = only.0.map(|all| all.into_iter().collect());
            json(&Listed::whole(told::rows(&rows(session, record, only))?))?
        }
        Method::AgentsGetWaiting => {
            let AgentsGetWaiting {} = read(args)?;
            let session = held(session);
            files_told(&session, record)?;
            json(&AgentsWaiting {
                files: agents_takeable::takeable(&session, homes, here)
                    .map(|all| all.iter().map(|at| place_named(homes, at)).collect()),
                memories: agents_takeable::memory_waiting(&session, homes, here)
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            })?
        }
        Method::AgentsGetReaders => {
            let AgentsGetReaders {} = read(args)?;
            files_told(&held(session), record)?;
            let named = Named::of(&rows(session, record, None));
            let session = held(session);
            let mut readers = agents_readers::readers_said(&session, homes, here);
            for one in &mut readers {
                one.folder = place_named(homes, &one.folder);
                one.clashes.retain(|skill| named.skills.contains(skill));
            }
            let mut short = agent_skills::short_here(&session, homes, here);
            short.retain(|one| named.files.contains(&one.file));
            json(&AgentsReaders {
                readers: told::readers(&readers)?,
                short: told::short(&short)?,
            })?
        }
        Method::AgentsPlanSkill => {
            let AgentsPlanSkill { name, from, to } = read(args)?;
            files_told(&held(session), record)?;
            let from = from.0.map(level);
            let plan = agent_skills::planned(session, homes, name.as_str(), from, level(to));
            json(&Listed::whole(told::plan(&plan, |at| {
                place_named(homes, at)
            })?))?
        }
        Method::AgentsGetMeters => {
            let AgentsGetMeters {} = read(args)?;
            let named = Named::of(&rows(session, record, None));
            let mut skills = skill_meter::skill_meters(session, homes, here);
            skills.retain(|one| named.skills.contains(&one.skill));
            json(&AgentsMeters {
                hooks: told::hook_meters(&hooks_told(
                    user_hooks::hook_meters(session),
                    record,
                    &named,
                ))?,
                skills: told::skill_meters(&skills)?,
                counts_skills: held(session).config.skill_use(),
            })?
        }
        Method::AgentsGet => {
            let AgentsGet { id } = read(args)?;
            json(&card(session, record, homes, here, id.as_str())?)?
        }
        Method::AgentsGetDiff | Method::AgentsGetCopy | Method::AgentsKeep => {
            resolve::answered(session, record, homes, here, method, args)?
        }
        Method::AgentsOpenImport => importing(&held(session), here, args)?,
        one if write::answers(one) => write::answered(session, record, homes, here, one, args)?,
        _ => return Err(Refused::Unknown.into()),
    })
}

const fn level(whom: AgentWhom) -> &'static str {
    match whom {
        AgentWhom::Global => agents::GLOBAL,
        AgentWhom::Claude => "claude",
        AgentWhom::Shared => "codex",
    }
}

// Where the assistants keep their files is let known only to who reads AGENTS.
fn files_told(session: &Session, record: &Installed) -> Result<(), Refused> {
    let folder = agents_sync::root_of(&session.state).map(|at| at.to_string());
    let target = Target::Doc {
        folders: folder.as_slice(),
        root: Some(Root::Agents),
        held_back: false,
        kind: Kind::DOC,
    };
    match reaches(record, "docs.read", target) {
        true => Ok(()),
        false => Err(lacks::of(record, "docs.read")),
    }
}

// The first yes to Agents is Tisty's own to ask for: a plugin only opens the dialog that comes after it.
fn importing(session: &Session, here: &str, args: &Value) -> Result<Value, Fault> {
    let AgentsOpenImport {} = read(args)?;
    let ledger = Ledger::open(session.paths.data(), here);
    match agents_sync::root_of(&session.state).is_some() && ledger.consented() {
        true => Ok(Value::Null),
        false => Err(Refused::AgentsOff.into()),
    }
}

fn card(
    session: &Mutex<Session>,
    record: &Installed,
    homes: &Homes,
    here: &str,
    file: &str,
) -> Result<Option<AgentDoc>, Refused> {
    let mut session = held(session);
    session.reload().map_err(|_| Refused::Failed)?;
    let may = |file: &str| {
        let mut all = session.state.docs.values();
        all.any(|kept| kept.file == file && doc_reached(&session.state, record, kept))
    };
    if !may(file) {
        return Err(Refused::Missing);
    }
    let card = agent_docs::card_naming(&session, Some(homes), here, file, &may);
    let Some(card) = card.map_err(|_| Refused::Failed)? else {
        return Ok(None);
    };
    told::card(&card, |at| place_named(homes, at)).map(Some)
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

#[cfg(test)]
#[path = "plugin_agents_test.rs"]
pub(crate) mod tests;
