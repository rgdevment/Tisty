use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tisty_core::event::{LogAdd, StepAdd, StepRef, TaskAdd, TaskMove, TaskPatch};
use tisty_core::model::{DateSpec, ListId};
use tisty_core::{DeviceId, Op, Paths, Pen, State, Store, Task, TaskId};
use tisty_plugin::bridge::{Method, Target, reaches};
use tisty_plugin::calls::items::{A_WHILE_MS, MOST_AT_A_TIME};
use tisty_plugin::calls::tasks::{
    LONGEST_STEP, TaskWritten, TasksAddNote, TasksCreate, TasksUpdate, TasksUpdateSteps,
};
use tisty_plugin::calls::{Change, Day, Fault, Id, Text};
use tisty_plugin::record::Installed;
use ulid::Ulid;

use crate::plugin_bridge::cards::when;
use crate::plugin_bridge::why::failed;
use crate::plugin_bridge::{Refused, admitted, caught_up, lacks};
use crate::plugin_docs::Made;
use crate::to_window::ToWindow;
use crate::{Session, held};

pub const PERMISSION: &str = "tasks.write";
const A_WHILE: Duration = Duration::from_millis(A_WHILE_MS);

/// When each plugin that is not Tisty's own asked to write in the tasks, so none fills them faster than a person reads.
#[derive(Debug, Default)]
pub struct Pace(BTreeMap<String, VecDeque<Instant>>);

impl Pace {
    fn asked(&mut self, record: &Installed, now: Instant) -> Result<(), Refused> {
        if record.is_official() {
            return Ok(());
        }
        let begun = self.0.entry(record.id.clone()).or_default();
        begun.retain(|at| now.saturating_duration_since(*at) < A_WHILE);
        if begun.len() >= MOST_AT_A_TIME {
            return Err(Refused::Busy);
        }
        begun.push_back(now);
        Ok(())
    }
}

#[derive(Debug)]
pub struct Planned {
    pub named: Ulid,
    pub about: TaskId,
    pub ops: Vec<Op>,
}

impl Planned {
    fn on(task: TaskId, ops: Vec<Op>) -> Self {
        Self {
            named: task,
            about: task,
            ops,
        }
    }
}

#[derive(Debug)]
pub struct Written {
    pub said: Value,
    pub told: Option<TaskId>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Told {
    pub plugin: String,
    pub task: String,
}

pub fn answers(method: Method) -> bool {
    method.permission() == PERMISSION
}

pub fn said(app: &tauri::AppHandle, record: &Installed, written: Written) -> Value {
    if let Some(task) = written.told {
        let told = Told {
            plugin: record.id.clone(),
            task: task.to_string(),
        };
        let _ = ToWindow::PluginTask(told).to(app, "main");
    }
    written.said
}

pub fn call(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Written, Fault> {
    admitted(record, method)?;
    caught_up(session)?;
    let (state, paths, agent) = {
        let mut session = held(session);
        session.paced.asked(record, Instant::now())?;
        let agent = session.seated_agent().cloned();
        (Arc::clone(&session.state), session.paths.clone(), agent)
    };
    let planned = planned(&state, record, agent.as_ref(), method, args);
    drop(state);
    let (planned, agent) = (planned?, agent.ok_or(Refused::AgentsOff)?);
    if stopped() {
        return Err(Refused::Cancelled.into());
    }
    let written = written(&paths, &agent, record, planned)?;
    // It is written already: a look back that failed is the window's next one to make, never a refusal.
    let _ = caught_up(session);
    Ok(written)
}

fn reached(record: &Installed, list: Option<ListId>) -> bool {
    let list = list.map(|one| one.to_string());
    reaches(
        record,
        PERMISSION,
        Target::Task {
            list: list.as_deref(),
        },
    )
}

fn list_named(
    state: &State,
    record: &Installed,
    said: Option<Id>,
) -> Result<Option<ListId>, Fault> {
    let Some(Id(id)) = said else {
        return Ok(None);
    };
    match state.lists.get(&id) {
        Some(list) if !list.archived && reached(record, Some(id)) => Ok(Some(id)),
        _ => Err(Refused::Missing.into()),
    }
}

fn list_for(state: &State, record: &Installed, said: Option<Id>) -> Result<Option<ListId>, Fault> {
    match list_named(state, record, said)? {
        Some(list) => Ok(Some(list)),
        None if reached(record, None) => Ok(None),
        None => Err(Fault::invalid("list")),
    }
}

pub fn writes(record: &Installed) -> Result<(), Fault> {
    match lacks::person(record, Method::TasksCreate) {
        Some(lacks) => Err(Refused::Lacks(lacks).into()),
        None => Ok(()),
    }
}

pub fn from_an_entry(
    now: &mut Session,
    record: &Installed,
    text: &str,
    list: Option<&str>,
    persons: bool,
) -> Result<Made, Fault> {
    let list = list
        .map(|at| at.parse().map(Id).map_err(|_| Fault::invalid("to")))
        .transpose()?;
    let there = list_for(&now.state, record, list).map_err(|fault| match fault.why {
        Refused::Invalid => Fault::invalid("to"),
        _ => fault,
    })?;
    now.paced.asked(record, Instant::now())?;
    if persons {
        let spoken = tisty_core::model::spoken(now.locale.as_deref());
        let made = crate::answers::tasks::from_an_idea(now, text, &spoken, there);
        return made.map_err(|why| match why.code {
            "untitled" | "pastDeadline" => Refused::Unfit.into(),
            "storeBusy" => Refused::Busy.into(),
            _ => Refused::Failed.into(),
        });
    }
    let agent = now.seated_agent().cloned().ok_or(Refused::AgentsOff)?;
    let mut asked = json!({ "title": text });
    if let Some(list) = there {
        asked["list"] = json!(list.to_string());
    }
    let method = Method::TasksCreate;
    let planned = planned(&now.state, record, Some(&agent), method, &asked)?;
    let made = Made {
        id: planned.about,
        title: text.trim().to_owned(),
    };
    written(&now.paths, &agent, record, planned)?;
    Ok(made)
}

fn task_of<'a>(state: &'a State, record: &Installed, id: Id) -> Result<&'a Task, Refused> {
    let task = state
        .tasks
        .get(&id.0)
        .filter(|task| !task.folded() && reached(record, task.list))
        .ok_or(Refused::Missing)?;
    task.is_open().then_some(task).ok_or(Refused::Locked)
}

fn spec(day: Day) -> DateSpec {
    let zone = jiff::tz::TimeZone::system();
    let zone = zone.iana_name().unwrap_or("UTC");
    match day {
        Day::Whole(date) => DateSpec::all_day(date, zone),
        Day::At(at) => DateSpec::floating(at, zone),
    }
}

fn moved(day: Change<Day>) -> Option<Option<DateSpec>> {
    match day {
        Change::Keep => None,
        Change::Clear => Some(None),
        Change::Set(day) => Some(Some(spec(day))),
    }
}

fn changing(state: &State, mut planned: Planned) -> Planned {
    let now = |id: &TaskId| state.tasks.get(id);
    let same = |said: &Option<Option<DateSpec>>, kept: Option<&DateSpec>| {
        said.as_ref()
            .is_some_and(|said| said.as_ref().map(when) == kept.map(when))
    };
    let ops = std::mem::take(&mut planned.ops)
        .into_iter()
        .filter_map(|op| match op {
            Op::TaskUpdate { id, mut d } => {
                let task = now(&id);
                if task.is_some_and(|task| d.title.as_ref() == Some(&task.title)) {
                    d.title = None;
                }
                if same(&d.date, task.and_then(|task| task.date.as_ref())) {
                    d.date = None;
                }
                if same(&d.deadline, task.and_then(|task| task.deadline.as_ref())) {
                    d.deadline = None;
                }
                (d != TaskPatch::default()).then_some(Op::TaskUpdate { id, d })
            }
            Op::TaskMove { id, mut d } => {
                if now(&id).is_some_and(|task| d.list == Some(task.list)) {
                    d.list = None;
                }
                (d != TaskMove::default()).then_some(Op::TaskMove { id, d })
            }
            op => Some(op),
        })
        .collect();
    Planned { ops, ..planned }
}

fn step_of(task: &Task, field: &str, id: Id) -> Result<StepRef, Fault> {
    task.steps
        .iter()
        .any(|step| step.id == id.0 && step.dropped.is_none())
        .then_some(StepRef { step: id.0 })
        .ok_or_else(|| Fault::invalid(field))
}

fn steps_after(
    task: TaskId,
    mut order: String,
    texts: impl IntoIterator<Item = Text<LONGEST_STEP>>,
) -> Vec<Op> {
    texts
        .into_iter()
        .map(|text| {
            let op = Op::StepAdd {
                id: task,
                d: StepAdd {
                    step: Ulid::generate(),
                    text: text.into_string(),
                    order: order.clone(),
                },
            };
            order = tisty_core::order::after(&order);
            op
        })
        .collect()
}

fn created(state: &State, record: &Installed, args: &Value) -> Result<Planned, Fault> {
    let TasksCreate {
        title,
        list,
        steps,
        day,
        deadline,
    } = tisty_plugin::calls::read(args)?;
    let list = list_for(state, record, list.0)?;
    let task = Ulid::generate();
    let mut ops = vec![Op::TaskAdd {
        id: task,
        d: TaskAdd {
            list,
            date: day.0.map(spec),
            deadline: deadline.0.map(spec),
            // A plugin is no assistant: what it adds is for whoever uses it, as if they had written it down.
            for_person: true,
            ..TaskAdd::new(title.as_str(), state.next_task_order())
        },
    }];
    ops.extend(steps_after(task, tisty_core::order::first(), steps));
    Ok(Planned::on(task, ops))
}

fn updated(state: &State, record: &Installed, args: &Value) -> Result<Planned, Fault> {
    let asked: TasksUpdate = tisty_plugin::calls::read(args)?;
    let task = task_of(state, record, asked.id)?;
    let patch = TaskPatch {
        title: asked.title.0.map(Text::into_string),
        date: moved(asked.day),
        deadline: moved(asked.deadline),
        ..Default::default()
    };
    let list = list_named(state, record, asked.list.0)?;
    let mut ops = Vec::new();
    if patch != TaskPatch::default() {
        ops.push(Op::TaskUpdate {
            id: task.id,
            d: patch,
        });
    }
    if let Some(list) = list {
        ops.push(Op::TaskMove {
            id: task.id,
            d: TaskMove {
                list: Some(Some(list)),
                ..Default::default()
            },
        });
    }
    Ok(Planned::on(task.id, ops))
}

fn stepped(state: &State, record: &Installed, args: &Value) -> Result<Planned, Fault> {
    let asked: TasksUpdateSteps = tisty_plugin::calls::read(args)?;
    let task = task_of(state, record, asked.task)?;
    let last = tisty_core::order::last_of(task.steps.iter().map(|step| step.order.as_str()));
    let mut ops = steps_after(task.id, last, asked.add);
    for step in asked.tick {
        let d = step_of(task, "tick", step)?;
        ops.push(Op::StepDone { id: task.id, d });
    }
    for step in asked.untick {
        let d = step_of(task, "untick", step)?;
        ops.push(Op::StepUndone { id: task.id, d });
    }
    Ok(Planned::on(task.id, ops))
}

fn noted(state: &State, record: &Installed, args: &Value) -> Result<Planned, Fault> {
    let TasksAddNote { task, text } = tisty_plugin::calls::read(args)?;
    let task = task_of(state, record, task)?;
    let note = Ulid::generate();
    Ok(Planned {
        named: note,
        about: task.id,
        ops: vec![Op::TaskLog {
            id: task.id,
            d: LogAdd::new(note, text.as_str()),
        }],
    })
}

// Provisional, stricter than the door: on a task of the person's a plugin only leaves notes.
pub fn only_notes_on_the_persons(state: &State, op: &Op) -> bool {
    match op.about_whom().and_then(|id| state.tasks.get(&id)) {
        Some(task) if !state.agents_own(task) => matches!(op, Op::TaskLog { .. }),
        _ => true,
    }
}

// Said done, a task waits for the person's answer as it was said: as over the MCP, only a note or a day still goes in.
pub fn waits_as_said(state: &State, op: &Op) -> bool {
    match op.about_whom().and_then(|id| state.tasks.get(&id)) {
        Some(task) if task.resolved.is_some() => match op {
            Op::TaskLog { .. } => true,
            Op::TaskUpdate { d, .. } => d.title.is_none(),
            _ => false,
        },
        _ => true,
    }
}

pub fn planned(
    state: &State,
    record: &Installed,
    agent: Option<&DeviceId>,
    method: Method,
    args: &Value,
) -> Result<Planned, Fault> {
    let agent = agent.ok_or(Refused::AgentsOff)?;
    let planned = match method {
        Method::TasksCreate => created(state, record, args)?,
        Method::TasksUpdate => updated(state, record, args)?,
        Method::TasksUpdateSteps => stepped(state, record, args)?,
        Method::TasksAddNote => noted(state, record, args)?,
        _ => return Err(Refused::Unknown.into()),
    };
    if planned.ops.is_empty() {
        return Err(Refused::Invalid.into());
    }
    // The same door the MCP is held to decides, so a plugin never has more than an assistant.
    if !planned.ops.iter().all(|op| {
        state.door_lets(agent, op)
            && only_notes_on_the_persons(state, op)
            && waits_as_said(state, op)
    }) {
        return Err(Refused::Unfit.into());
    }
    Ok(changing(state, planned))
}

pub fn written(
    paths: &Paths,
    agent: &DeviceId,
    record: &Installed,
    planned: Planned,
) -> Result<Written, Fault> {
    let said = serde_json::to_value(TaskWritten {
        id: planned.named.to_string(),
    })
    .map_err(|_| Refused::Failed)?;
    if planned.ops.is_empty() {
        return Ok(Written { said, told: None });
    }
    let key = tisty_core::signing::mine(paths, agent);
    let mut store = Store::open(paths.store(), agent.clone())
        .map_err(failed)?
        .signing_with(key)
        .speaking_through(Some(tisty_core::api::mcp::agent::through_plugin(
            &record.id,
        )));
    store.write_batch(planned.ops).map_err(failed)?;
    tisty_core::api::syncing::stirring::stir(paths);
    Ok(Written {
        said,
        told: Some(planned.about),
    })
}

#[cfg(test)]
#[path = "plugin_tasks_test.rs"]
mod tests;
