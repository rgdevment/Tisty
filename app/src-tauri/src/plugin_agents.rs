//! What a plugin reads of Agents, from the same code that answers the window. It says how the rules, skills and hooks
//! stand on this computer and how much they are used, never what a file outside Tisty says.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::record::Installed;

use crate::answers::{
    agent_rows, agent_skills, agents_readers, agents_sync, agents_takeable, skill_meter, user_hooks,
};
use crate::plugin_bridge::{Refused, doc_reached, json, text_arg};
use crate::wiring::agents::{Homes, shown_home};
use crate::{Session, held};

const LONGEST_NAME: usize = 200;
const MOST_FILES: usize = 500;

pub const fn answers(method: Method) -> bool {
    matches!(
        method,
        Method::AgentsState
            | Method::AgentsRows
            | Method::AgentsWaiting
            | Method::AgentsReaders
            | Method::AgentsPlan
            | Method::AgentsMeters
    )
}

/// What on this computer could still come into the folder; `files` is null until the person says yes to Agents here.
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

pub fn call(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    // These calls never go through planned(), so the permission is looked at here.
    if !holds(record, method.permission()) {
        return Err(Refused::Denied);
    }
    let homes = agents_sync::homes().map_err(|_| Refused::Failed)?;
    unless_stopped(stopped, || {
        answered(session, record, &homes, &agents_sync::here(), method, args)
    })
}

// The native reads cannot be broken off half way, so a stop only keeps back what they found.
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
        Method::AgentsState => json(&agents_sync::stance(&held(session), homes, here)),
        Method::AgentsRows => json(&rows(session, record, only(args)?)),
        Method::AgentsWaiting => {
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
        Method::AgentsReaders => {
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
        Method::AgentsPlan => {
            let name = named(args, "name")?.ok_or(Refused::Invalid)?;
            let to = named(args, "to")?.ok_or(Refused::Invalid)?;
            let from = named(args, "from")?;
            json(&agent_skills::planned(session, homes, name, from, to))
        }
        Method::AgentsMeters => {
            let named = Named::of(&rows(session, record, None));
            let mut skills = skill_meter::skill_meters(session, homes, here);
            skills.retain(|one| named.skills.contains(&one.skill));
            json(&Meters {
                hooks: hooks_told(user_hooks::hook_meters(session), record, &named),
                skills,
                counts_skills: held(session).config.skill_use(),
            })
        }
        _ => Err(Refused::Unknown),
    }
}

/// The documents of the folder the plugin may read: no answer names a skill or a hook of any other.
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

// The seats of a hook are the person's WSL distributions, and those are told only under a permission of their own.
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
    if !holds(record, Method::WslList.permission()) {
        for one in &mut hooks {
            one.meter.seats.clear();
        }
    }
    hooks
}

// Told from `~`, so no plugin learns the name of the person's own folder.
fn from_home(homes: &Homes, at: &str) -> String {
    shown_home(homes, Path::new(at))
}

// A document is named only to a plugin that may read it: this permission alone opens none.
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
