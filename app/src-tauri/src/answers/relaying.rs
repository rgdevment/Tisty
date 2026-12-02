use std::collections::BTreeSet;
use std::sync::Mutex;

use tisty_core::relay::record::{Recent, Upstream};
use tisty_core::relay::{self, Computer, Here, Left};
use tisty_core::{Config, DeviceId, Event, Paths, State, TaskId};

use crate::{Answer, Refusal, Session, held};

const SHOWN: usize = 3;

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Place {
    Here,
    Named { name: String },
    Unknown,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub task: String,
    pub title: String,
    pub list: Option<String>,
    pub at: String,
    pub client: Option<String>,
    pub place: Place,
    pub done: usize,
    pub all: usize,
    pub next: Option<String>,
    pub stale: bool,
    pub git: Option<Git>,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Git {
    pub branch: Option<String>,
    pub uncommitted: u32,
    pub ahead: u32,
    pub upstream: Upstream,
    pub checked: String,
    pub cut: Option<String>,
}

#[tauri::command(async)]
pub fn relay_card(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<Row>> {
    let (paths, agents) = taken(&session)?;
    let events = relay::agents_events_newest_first(&paths, &agents);
    let session = held(&session);
    let ids = Ids::of(&session.config);
    let records = relay::record::recent(&paths, &session.state);
    Ok(rows(&session.state, ids.here(), &events, &records))
}

#[tauri::command(async)]
pub fn relay_copy(session: tauri::State<'_, Mutex<Session>>, task: String) -> Answer<String> {
    let id: TaskId = task.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let (paths, agents) = taken(&session)?;
    let events = relay::agents_events_newest_first(&paths, &agents);
    let session = held(&session);
    let ids = Ids::of(&session.config);
    handed(&paths, &session.state, ids.here(), &events, id)
        .ok_or_else(|| Refusal::of("relayNotLeft"))
}

fn taken(session: &Mutex<Session>) -> Answer<(Paths, BTreeSet<DeviceId>)> {
    let mut session = held(session);
    session.reload()?;
    Ok((session.paths.clone(), session.state.assistants.clone()))
}

struct Ids {
    agent: Option<DeviceId>,
    machine: DeviceId,
}

impl Ids {
    fn of(config: &Config) -> Self {
        Self {
            agent: config.agent_id.clone(),
            machine: config.device_id.clone(),
        }
    }

    fn here(&self) -> Here<'_> {
        Here {
            agent: self.agent.as_ref(),
            machine: Some(&self.machine),
        }
    }
}

pub fn rows(state: &State, here: Here, events: &[Event], records: &[Recent]) -> Vec<Row> {
    relay::open_tasks_left(state, events.iter(), SHOWN)
        .iter()
        .filter_map(|left| row(state, here, left, records))
        .collect()
}

pub fn handed(
    paths: &Paths,
    state: &State,
    here: Here,
    events: &[Event],
    task: TaskId,
) -> Option<String> {
    let left = relay::open_tasks_left(state, events.iter(), usize::MAX)
        .into_iter()
        .find(|one| one.task == task)?;
    relay::handed(paths, state, here, &left)
}

fn row(state: &State, here: Here, left: &Left, records: &[Recent]) -> Option<Row> {
    let task = state.tasks.get(&left.task)?;
    let count = task.step_count();
    Some(Row {
        task: left.task.to_string(),
        title: task.title.clone(),
        list: task
            .list
            .and_then(|id| state.lists.get(&id))
            .map(|list| list.name.clone()),
        at: left.at.to_string(),
        client: left.via.as_deref().map(tisty_core::agent::client_named),
        place: match here.computer(state, &left.by) {
            Computer::Here => Place::Here,
            Computer::Named(name) => Place::Named { name },
            Computer::Unknown => Place::Unknown,
        },
        done: count.done,
        all: count.all,
        next: relay::next_step(task).map(str::to_string),
        stale: task.stated_at.is_some() && relay::stale(task),
        git: {
            let on = here.computer(state, &left.by);
            records
                .iter()
                .find(|one| one.task == Some(left.task) && one.computer == on)
                .map(git)
        },
    })
}

pub fn git(record: &Recent) -> Git {
    Git {
        branch: record.branch.clone(),
        uncommitted: record.uncommitted,
        ahead: record.ahead,
        upstream: record.upstream,
        checked: record.checked.to_string(),
        cut: record.open_turn.then(|| record.last.to_string()),
    }
}

#[cfg(test)]
#[path = "relaying_test.rs"]
mod tests;
