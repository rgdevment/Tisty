use std::collections::BTreeMap;
#[cfg(tisty_flag = "relay")]
use std::collections::BTreeSet;

use ulid::Ulid;

#[cfg(tisty_flag = "relay")]
use crate::Paths;
use crate::event::Event;
use crate::model::{Task, TaskId};
use crate::{DeviceId, State};

#[cfg(tisty_flag = "relay")]
mod handing;
pub mod record;

#[cfg(tisty_flag = "relay")]
pub use handing::{HANDED_AT_MOST, handed};

// Pick up and relay compile only with the `relay` feature: no clear definition of when a task needs relay (it is just a task), and git and hooks are not reliable to decide it; see «Retomar: definición» in Tisty.
// Without it stay what other code needs: the open tasks an agent left for the opening block, and the record's format and clean-up.

const LOOKED_BACK: usize = 5_000;
#[cfg(tisty_flag = "relay")]
/// Pick up shows first a task with something left in git that an agent touched in this many days.
pub const RECENT_DAYS: i64 = 7;
#[cfg(tisty_flag = "relay")]
/// Without git left, a task an agent has not touched in this many hours waits behind «Show older».
pub const QUIET_HOURS: i64 = 8;
#[cfg(tisty_flag = "relay")]
/// A state an agent left this lately keeps a task with nothing done and nothing in git.
pub const STATED_LATELY_HOURS: i64 = 24;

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

    #[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
pub fn agents_events_newest_first(paths: &Paths, agents: &BTreeSet<DeviceId>) -> Vec<Event> {
    let mut all: Vec<Event> = agents
        .iter()
        .flat_map(|agent| agent_events_newest_first(paths, agent).take(LOOKED_BACK))
        .collect();
    all.sort_by(|a, b| b.sort_key().cmp(&a.sort_key()));
    all.truncate(LOOKED_BACK);
    all
}

#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
/// What Pick up shows of the tasks agents left: recent first, then older, newest first in each.
/// Recent is what an agent touched in the last 8 hours, or in the last 7 days with git left.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sifted {
    pub recent: Vec<Left>,
    pub older: Vec<Left>,
    /// Taken out by the person: shown last, after the older ones, to be brought back.
    pub passed: Vec<Left>,
}

#[cfg(tisty_flag = "relay")]
/// Keeps only work left half done: no task with open parts (they show on their own), none with
/// every step done and nothing in git, and none with nothing done, nothing in git and no state
/// said lately. What the person took out since an agent last wrote goes apart, in `passed`.
/// `pending` tells whether git has something left for that task.
pub fn sift(
    state: &State,
    left: Vec<Left>,
    now: jiff::Timestamp,
    pending: impl Fn(&Left) -> bool,
) -> Sifted {
    let week = now - jiff::SignedDuration::from_hours(RECENT_DAYS * 24);
    let lately = now - jiff::SignedDuration::from_hours(QUIET_HOURS);
    let mut sifted = Sifted::default();
    for one in left {
        if !worth(state, &one, now, &pending) {
            continue;
        }
        if passed(state, &one) {
            sifted.passed.push(one);
            continue;
        }
        match one.at >= lately || (one.at >= week && pending(&one)) {
            true => sifted.recent.push(one),
            false => sifted.older.push(one),
        }
    }
    sifted
}

#[cfg(tisty_flag = "relay")]
fn worth(
    state: &State,
    left: &Left,
    now: jiff::Timestamp,
    pending: impl Fn(&Left) -> bool,
) -> bool {
    let Some(task) = state.tasks.get(&left.task) else {
        return false;
    };
    let open_parts = state.parts_of(left.task).any(still_left);
    if open_parts {
        return false;
    }
    let count = task.step_count();
    let finished = count.done + count.said;
    if count.all > 0 && finished >= count.all {
        return pending(left);
    }
    finished > 0 || pending(left) || stated_lately(task, now)
}

#[cfg(tisty_flag = "relay")]
/// Taken out of Pick up by the person while the agent's last write on it was this one or newer.
pub fn passed(state: &State, left: &Left) -> bool {
    state
        .relay_passed
        .get(&left.task)
        .is_some_and(|at| *at >= left.at)
}

#[cfg(tisty_flag = "relay")]
fn stated_lately(task: &Task, now: jiff::Timestamp) -> bool {
    task.stated_at.is_some_and(|at| {
        now.duration_since(at) <= jiff::SignedDuration::from_hours(STATED_LATELY_HOURS)
    })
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

#[cfg(tisty_flag = "relay")]
pub fn state_of(paths: &Paths, state: &State, task: &Task) -> Option<String> {
    task.stated_at?;
    let owner = crate::task_docs::owner(state, task.id);
    let kept = crate::task_docs::of(state, owner)?;
    let body = crate::docs::read(&paths.docs(), &kept.file).ok()?;
    let said = crate::task_state::said(&body)?.trim();
    (!said.is_empty()).then(|| said.to_string())
}

#[cfg(tisty_flag = "relay")]
pub fn stale(state: &State, task: &Task) -> bool {
    crate::task_state::since(state, task).is_some_and(crate::task_state::Since::old)
}

#[cfg(tisty_flag = "relay")]
pub fn next_step<'a>(state: &State, task: &'a Task) -> Option<&'a str> {
    crate::up_next::up_next_step(state, task).map(|step| step.text.trim())
}

#[cfg(test)]
#[path = "relay_test.rs"]
mod tests;
