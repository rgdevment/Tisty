use std::collections::{BTreeMap, BTreeSet};

use ulid::Ulid;

use crate::event::Event;
use crate::model::{Task, TaskId};
use crate::{DeviceId, Paths, State};

mod handing;
pub mod record;

pub use handing::{HANDED_AT_MOST, handed};

const LOOKED_BACK: usize = 5_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub task: TaskId,
    pub at: jiff::Timestamp,
    pub via: Option<String>,
    pub by: DeviceId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Computer {
    Here,
    Named(String),
    Unknown,
}

#[derive(Debug, Clone, Copy)]
pub struct Here<'a> {
    pub agent: Option<&'a DeviceId>,
    pub machine: Option<&'a DeviceId>,
}

impl Here<'_> {
    fn host<'s>(&self, state: &'s State) -> Option<&'s DeviceId> {
        self.agent.and_then(|agent| state.hosts.get(agent))
    }

    fn is(&self, state: &State, machine: &DeviceId) -> bool {
        self.machine == Some(machine) || self.host(state) == Some(machine)
    }

    pub fn computer(&self, state: &State, by: &DeviceId) -> Computer {
        let host = state.hosts.get(by);
        if self.agent == Some(by) || host.is_some_and(|host| self.is(state, host)) {
            return Computer::Here;
        }
        host.and_then(|host| state.named.get(host))
            .map_or(Computer::Unknown, |named| {
                Computer::Named(named.name.clone())
            })
    }

    pub fn another_computer(&self, state: &State) -> bool {
        if self.machine.is_none() && self.host(state).is_none() {
            return false;
        }
        state
            .devices
            .iter()
            .chain(state.hosts.values())
            .chain(state.named.keys())
            .filter(|one| !state.assistants.contains(*one) && !state.dropped.contains(*one))
            .any(|one| !self.is(state, one))
    }
}

pub fn agents_events_newest_first(paths: &Paths, agents: &BTreeSet<DeviceId>) -> Vec<Event> {
    let mut all: Vec<Event> = agents
        .iter()
        .flat_map(|agent| agent_events_newest_first(paths, agent).take(LOOKED_BACK))
        .collect();
    all.sort_by(|a, b| b.sort_key().cmp(&a.sort_key()));
    all.truncate(LOOKED_BACK);
    all
}

fn agent_events_newest_first(paths: &Paths, agent: &DeviceId) -> impl Iterator<Item = Event> {
    crate::store::segments_in(&paths.store().join(&agent.0))
        .unwrap_or_default()
        .into_iter()
        .rev()
        .flat_map(|segment| {
            crate::store::read_tail(&segment, 0)
                .unwrap_or_default()
                .into_iter()
                .rev()
        })
}

pub fn open_tasks_left<E: std::borrow::Borrow<Event>>(
    state: &State,
    newest_first: impl Iterator<Item = E>,
    at_most: usize,
) -> Vec<Left> {
    let owners = crate::task_docs::behind(state);
    let mut found: Vec<Left> = Vec::new();
    for one in newest_first.take(LOOKED_BACK) {
        let one = one.borrow();
        if found.len() == at_most {
            break;
        }
        if !state.assistants.contains(&one.device) {
            continue;
        }
        let Some(task) =
            what_it_touched(one).and_then(|(named, id)| touched_task(state, &owners, &named, &id))
        else {
            continue;
        };
        let open = state.tasks.get(&task).is_some_and(still_left);
        if open && found.iter().all(|was| was.task != task) {
            found.push(Left {
                task,
                at: one.timestamp,
                via: one.via.clone(),
                by: one.device.clone(),
            });
        }
    }
    found
}

fn still_left(task: &Task) -> bool {
    task.is_open() && !task.folded() && task.resolved.is_none() && !task.for_person
}

fn touched_task(
    state: &State,
    owners: &BTreeMap<String, TaskId>,
    named: &str,
    id: &str,
) -> Option<TaskId> {
    if named.starts_with("task.") {
        return id.parse().ok();
    }
    if !named.starts_with("doc.") {
        return None;
    }
    let kept = state.docs.get(&id.parse::<Ulid>().ok()?)?;
    owners.get(&kept.file).copied()
}

fn what_it_touched(event: &Event) -> Option<(String, String)> {
    let said = serde_json::to_value(&event.op).ok()?;
    let named = said.get("op")?.as_str()?.to_string();
    let id = said.get("id")?.as_str()?.to_string();
    Some((named, id))
}

pub fn state_of(paths: &Paths, state: &State, task: &Task) -> Option<String> {
    task.stated_at?;
    let owner = crate::task_docs::owner(state, task.id);
    let kept = crate::task_docs::of(state, owner)?;
    let body = crate::docs::read(&paths.docs(), &kept.file).ok()?;
    let said = crate::task_state::said(&body)?.trim();
    (!said.is_empty()).then(|| said.to_string())
}

pub fn stale(task: &Task) -> bool {
    crate::task_state::since(task).is_some_and(crate::task_state::Since::old)
}

pub fn next_step(task: &Task) -> Option<&str> {
    task.steps
        .iter()
        .find(|step| !step.done && !step.said)
        .map(|step| step.text.trim())
}

#[cfg(test)]
#[path = "relay_test.rs"]
mod tests;
