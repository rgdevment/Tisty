use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tisty_core::api::tasks::capture::Plan;
use tisty_core::api::tasks::sourced;
use tisty_core::event::{LogAdd, StepAdd, TaskAdd};
use tisty_core::model::{DateSpec, ListId};
use tisty_core::{DeviceId, Op, Paths, Pen, State, Store, Task, TaskId};
use tisty_plugin::bridge::{Method, Target, reaches};
use tisty_plugin::calls::items::{A_WHILE_MS, MOST_AT_A_TIME};
use tisty_plugin::calls::tasks::{
    LONGEST_STEP, NoteWritten, TaskWritten, TasksAddNote, TasksCreate,
};
use tisty_plugin::calls::{Day, Fault, Id, Line};
use tisty_plugin::record::Installed;
use ulid::Ulid;

use crate::plugin_bridge::why::{because, told as failed};
use crate::plugin_bridge::{Refused, admitted, caught_up, lacks};
use crate::plugin_docs::Made;
use crate::to_window::ToWindow;
use crate::{Refusal, Session, held};

pub const PERMISSION: &str = "tasks.write";
pub const A_WHILE: Duration = Duration::from_millis(A_WHILE_MS);

/// When each plugin that is not Tisty's own asked to write in the tasks, so none fills them faster than a person reads.
#[derive(Debug, Default)]
pub struct Pace(BTreeMap<String, VecDeque<Instant>>);

impl Pace {
    fn asked(&mut self, record: &Installed, now: Instant) -> Result<(), Refused> {
        if record.came_with_tisty() {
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

    fn give_back(&mut self, record: &Installed, at: Instant) {
        let begun = self.0.get_mut(&record.id);
        if let Some((begun, turn)) = begun.and_then(|all| {
            all.iter()
                .rposition(|one| *one == at)
                .map(|turn| (all, turn))
        }) {
            begun.remove(turn);
        }
    }
}

#[derive(Debug)]
pub struct Planned {
    pub named: Ulid,
    pub about: TaskId,
    pub ops: Vec<Op>,
    /// The page the task comes from, which makes one alone.
    pub from: Option<String>,
}

impl Planned {
    fn on(task: TaskId, ops: Vec<Op>) -> Self {
        Self {
            named: task,
            about: task,
            ops,
            from: None,
        }
    }
}

#[derive(Debug)]
pub struct Written {
    pub said: Value,
    /// The task the person hears of, or none where nothing was written.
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
    let at = Instant::now();
    let (state, paths, agent) = {
        let mut session = held(session);
        session.paced.asked(record, at)?;
        let agent = session.seated_agent().cloned();
        (Arc::clone(&session.state), session.paths.clone(), agent)
    };
    let planned = planned(&state, record, agent.as_ref(), method, args)?;
    let agent = agent.ok_or(Refused::AgentsOff)?;
    let there = planned
        .from
        .as_deref()
        .and_then(|from| already_there(&state, record, from));
    drop(state);
    if let Some(there) = there {
        held(session).paced.give_back(record, at);
        return there;
    }
    if stopped() {
        return Err(Refused::Cancelled.into());
    }
    let written = written(&paths, &agent, record, planned).inspect_err(|fault| {
        // Tisty makes it again by itself while the store is busy: all its tries are one call.
        if fault.why == Refused::Busy {
            held(session).paced.give_back(record, at);
        }
    })?;
    if written.told.is_none() {
        held(session).paced.give_back(record, at);
    }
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
    file: &str,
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
    let at = Instant::now();
    now.paced.asked(record, at)?;
    let spoken = tisty_core::model::spoken(now.locale.as_deref());
    let unmade = |why: Refusal| -> Fault {
        match why.code {
            "untitled" | "pastDeadline" | "pastEnd" => because(Refused::Unfit, why),
            "storeBusy" => Refused::Busy.into(),
            _ => Refused::Failed.into(),
        }
    };
    // What the task's page reads to say where it was born, and to open it.
    let born = crate::answers::born::born_under(file, "");
    if persons {
        return crate::answers::tasks::from_an_idea(now, text, &spoken, there, born)
            .map_err(unmade);
    }
    let agent = now.seated_agent().cloned().ok_or(Refused::AgentsOff)?;
    let plan =
        crate::answers::tasks::planned_from_an_idea(&now.state, text, &spoken, there, born, false)
            .map_err(unmade)?;
    let (planned, title) = signed_by_a_plugin(plan)?;
    let planned = let_in(&now.state, &agent, planned)?;
    let made = Made {
        id: planned.about,
        title,
    };
    written(&now.paths, &agent, record, planned).inspect_err(|fault| {
        if fault.why == Refused::Busy {
            now.paced.give_back(record, at);
        }
    })?;
    Ok(made)
}

fn signed_by_a_plugin(plan: Plan) -> Result<(Planned, String), Fault> {
    let Plan { task, mut ops } = plan;
    let added = ops.iter_mut().find_map(|op| match op {
        Op::TaskAdd { d, .. } => Some(d),
        _ => None,
    });
    let added = added.ok_or(Refused::Failed)?;
    added.for_person = true;
    // An idea may be several lines long, and a task says it in one.
    added.title = tisty_core::text::one_line(&added.title);
    let title = added.title.clone();
    tisty_plugin::calls::read::<TasksCreate>(&json!({ "title": title }))?;
    Ok((Planned::on(task, ops), title))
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

fn steps_of(task: TaskId, texts: impl IntoIterator<Item = Line<LONGEST_STEP>>) -> Vec<Op> {
    let mut order = tisty_core::order::first();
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
        source,
    } = tisty_plugin::calls::read(args)?;
    let list = list_for(state, record, list.0)?;
    let from = source
        .0
        .map(|one| sourced::page(one.as_str()).ok_or_else(|| Fault::invalid("source")))
        .transpose()?;
    let task = Ulid::generate();
    let mut ops = vec![Op::TaskAdd {
        id: task,
        d: TaskAdd {
            list,
            date: day.0.map(spec),
            deadline: deadline.0.map(spec),
            // A plugin is no assistant: what it adds is for whoever uses it, as if they had written it down.
            for_person: true,
            source: from.clone(),
            ..TaskAdd::new(title.as_str(), state.next_task_order())
        },
    }];
    ops.extend(steps_of(task, steps));
    Ok(Planned {
        from,
        ..Planned::on(task, ops)
    })
}

/// What a page that made a task already answers, whoever made it: its id where the plugin reaches it, and nothing of it
/// where it does not or the person let it go.
fn already_there(state: &State, record: &Installed, from: &str) -> Option<Result<Written, Fault>> {
    let id = sourced::already(state, from)?;
    let reachable = state
        .tasks
        .get(&id)
        .filter(|task| !task.folded() && !task.is_dropped() && reached(record, task.list));
    Some(said_of(reachable.map(|task| task.id), false).map(|said| Written { said, told: None }))
}

fn said_of(task: Option<TaskId>, created: bool) -> Result<Value, Fault> {
    let id = task.map(|one| one.to_string());
    Ok(serde_json::to_value(TaskWritten { id, created }).map_err(|_| Refused::Failed)?)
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
        from: None,
    })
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
        Method::TasksAddNote => noted(state, record, args)?,
        _ => return Err(Refused::Unknown.into()),
    };
    let_in(state, agent, planned)
}

// The same door the MCP is held to decides, so a plugin never has more than an assistant.
fn let_in(state: &State, agent: &DeviceId, planned: Planned) -> Result<Planned, Fault> {
    if !planned.ops.iter().all(|op| state.door_lets(agent, op)) {
        return Err(Refused::Unfit.into());
    }
    Ok(planned)
}

fn unwritten(error: tisty_core::Error) -> Fault {
    let why = Refusal::from(error);
    match why.code {
        "storeBusy" => because(Refused::Busy, why),
        _ => failed(why),
    }
}

pub fn written(
    paths: &Paths,
    agent: &DeviceId,
    record: &Installed,
    planned: Planned,
) -> Result<Written, Fault> {
    let said = match planned.named == planned.about {
        true => said_of(Some(planned.about), true)?,
        false => serde_json::to_value(NoteWritten {
            id: planned.named.to_string(),
        })
        .map_err(|_| Refused::Failed)?,
    };
    let key = tisty_core::signing::mine(paths, agent);
    let mut store = Store::open(paths.store(), agent.clone())
        .map_err(unwritten)?
        .signing_with(key)
        .speaking_through(Some(tisty_core::api::mcp::agent::through_plugin(
            &record.id,
        )));
    match planned.from {
        None => {
            let about = planned.about;
            let written = store
                .write_unless(planned.ops, |events| State::gone_from(events, about))
                .map_err(unwritten)?;
            if written.is_none() {
                return Err(Refused::Missing.into());
            }
        }
        Some(from) => {
            let mut there = None;
            // Looked at again with the store held: two calls at once must not both get through.
            store
                .write_unless(planned.ops, |events| {
                    there = already_there(&State::replay(events), record, &from);
                    there.is_some()
                })
                .map_err(unwritten)?;
            if let Some(there) = there {
                return there;
            }
        }
    }
    tisty_core::api::syncing::stirring::stir(paths);
    Ok(Written {
        said,
        told: Some(planned.about),
    })
}

#[cfg(test)]
#[path = "plugin_tasks_test.rs"]
mod tests;
