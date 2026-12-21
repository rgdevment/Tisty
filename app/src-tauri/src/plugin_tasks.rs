use serde_json::{Value, json};
use tisty_core::event::{LogAdd, StepAdd, StepRef, TaskAdd, TaskMove, TaskPatch};
use tisty_core::model::{DateSpec, ListId, StepId};
use tisty_core::{DeviceId, Op, Paths, Pen, State, Store, Task, TaskId};
use tisty_plugin::bridge::{Method, Target, reaches};
use tisty_plugin::record::Installed;
use ulid::Ulid;

use crate::plugin_bridge::Refused;
use crate::plugin_bridge::cards::{day_said, when};

pub const PERMISSION: &str = "tasks.write";
pub const LONGEST_TITLE: usize = 500;
pub const LONGEST_STEP: usize = 500;
pub const MOST_STEPS: usize = 50;
pub const LONGEST_NOTE: usize = 10_000;
const LONGEST_ID: usize = 64;

#[derive(Debug)]
pub struct Planned {
    pub task: TaskId,
    pub ops: Vec<Op>,
}

// What the MCP turns away too: the log is printed in terminals, and a control character would drive one.
fn plain(said: &str) -> bool {
    !said
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
}

fn text<'a>(args: &'a Value, key: &str, longest: usize) -> Result<Option<&'a str>, Refused> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(said)) => {
            let said = said.trim();
            if said.is_empty() || said.chars().count() > longest || !plain(said) {
                return Err(Refused::Invalid);
            }
            Ok(Some(said))
        }
        Some(_) => Err(Refused::Invalid),
    }
}

fn many(args: &Value, key: &str) -> Result<Vec<String>, Refused> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(all)) if all.len() <= MOST_STEPS => all
            .iter()
            .map(|one| match one.as_str().map(str::trim) {
                Some(said)
                    if !said.is_empty() && said.chars().count() <= LONGEST_STEP && plain(said) =>
                {
                    Ok(said.to_owned())
                }
                _ => Err(Refused::Invalid),
            })
            .collect(),
        Some(_) => Err(Refused::Invalid),
    }
}

fn ids(args: &Value, key: &str) -> Result<Vec<Ulid>, Refused> {
    many(args, key)?
        .iter()
        .map(|one| one.parse().map_err(|_| Refused::Invalid))
        .collect()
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

fn list_of(state: &State, record: &Installed, args: &Value) -> Result<Option<ListId>, Refused> {
    let Some(said) = text(args, "list", LONGEST_ID)? else {
        return Ok(None);
    };
    let id: ListId = said.parse().map_err(|_| Refused::Invalid)?;
    match state.lists.get(&id) {
        Some(list) if !list.archived && reached(record, Some(id)) => Ok(Some(id)),
        Some(_) => Err(Refused::Denied),
        None => Err(Refused::Invalid),
    }
}

fn task_of<'a>(state: &'a State, record: &Installed, args: &Value) -> Result<&'a Task, Refused> {
    let id: TaskId = text(args, "id", LONGEST_ID)?
        .ok_or(Refused::Invalid)?
        .parse()
        .map_err(|_| Refused::Invalid)?;
    state
        .tasks
        .get(&id)
        .filter(|task| task.is_open() && !task.folded() && reached(record, task.list))
        .ok_or(Refused::Denied)
}

fn day(args: &Value, key: &str) -> Result<Option<Option<DateSpec>>, Refused> {
    match args.get(key) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(said)) => {
            let zone = jiff::tz::TimeZone::system();
            let zone = zone.iana_name().unwrap_or("UTC");
            let spec = match said.contains('T') {
                false => DateSpec::all_day(day_said(said)?, zone),
                true => jiff::civil::DateTime::strptime("%Y-%m-%dT%H:%M", said)
                    .map(|at| DateSpec::floating(at, zone))
                    .map_err(|_| Refused::Invalid)?,
            };
            Ok(Some(Some(spec)))
        }
        Some(_) => Err(Refused::Invalid),
    }
}

fn changing(state: &State, planned: Planned) -> Planned {
    let now = |id: &TaskId| state.tasks.get(id);
    let same = |said: &Option<Option<DateSpec>>, kept: Option<&DateSpec>| {
        said.as_ref()
            .is_some_and(|said| said.as_ref().map(when) == kept.map(when))
    };
    let ops = planned
        .ops
        .into_iter()
        .filter_map(|op| match op {
            Op::TaskUpdate { id, mut d } => {
                let task = now(&id);
                if same(&d.date, task.and_then(|task| task.date.as_ref())) {
                    d.date = None;
                }
                if same(&d.deadline, task.and_then(|task| task.deadline.as_ref())) {
                    d.deadline = None;
                }
                (d != TaskPatch::default()).then_some(Op::TaskUpdate { id, d })
            }
            op => Some(op),
        })
        .collect();
    Planned {
        task: planned.task,
        ops,
    }
}

fn step_of(task: &Task, id: StepId) -> Result<StepRef, Refused> {
    task.steps
        .iter()
        .any(|step| step.id == id && step.dropped.is_none())
        .then_some(StepRef { step: id })
        .ok_or(Refused::Invalid)
}

fn steps_after(task: TaskId, mut order: String, texts: Vec<String>) -> Vec<Op> {
    texts
        .into_iter()
        .map(|text| {
            let op = Op::StepAdd {
                id: task,
                d: StepAdd {
                    step: Ulid::generate(),
                    text,
                    order: order.clone(),
                },
            };
            order = tisty_core::order::after(&order);
            op
        })
        .collect()
}

fn created(state: &State, record: &Installed, args: &Value) -> Result<Planned, Refused> {
    let title = text(args, "title", LONGEST_TITLE)?.ok_or(Refused::Invalid)?;
    let list = match list_of(state, record, args)? {
        Some(list) => Some(list),
        None if reached(record, None) => None,
        None => return Err(Refused::Invalid),
    };
    let task = Ulid::generate();
    let mut ops = vec![Op::TaskAdd {
        id: task,
        d: TaskAdd {
            list,
            date: day(args, "day")?.flatten(),
            deadline: day(args, "deadline")?.flatten(),
            ..TaskAdd::new(title, state.next_task_order())
        },
    }];
    ops.extend(steps_after(
        task,
        tisty_core::order::first(),
        many(args, "steps")?,
    ));
    Ok(Planned { task, ops })
}

fn updated(state: &State, record: &Installed, args: &Value) -> Result<Planned, Refused> {
    let task = task_of(state, record, args)?;
    let patch = TaskPatch {
        title: text(args, "title", LONGEST_TITLE)?.map(str::to_owned),
        date: day(args, "day")?,
        deadline: day(args, "deadline")?,
        ..Default::default()
    };
    let list = list_of(state, record, args)?;
    let mut ops = Vec::new();
    if patch != TaskPatch::default() {
        ops.push(Op::TaskUpdate {
            id: task.id,
            d: patch,
        });
    }
    if let Some(list) = list.filter(|list| task.list != Some(*list)) {
        ops.push(Op::TaskMove {
            id: task.id,
            d: TaskMove {
                list: Some(Some(list)),
                ..Default::default()
            },
        });
    }
    Ok(Planned { task: task.id, ops })
}

fn stepped(state: &State, record: &Installed, args: &Value) -> Result<Planned, Refused> {
    let task = task_of(state, record, args)?;
    let last = tisty_core::order::last_of(task.steps.iter().map(|step| step.order.as_str()));
    let mut ops = steps_after(task.id, last, many(args, "add")?);
    for step in ids(args, "tick")? {
        ops.push(Op::StepDone {
            id: task.id,
            d: step_of(task, step)?,
        });
    }
    for step in ids(args, "untick")? {
        ops.push(Op::StepUndone {
            id: task.id,
            d: step_of(task, step)?,
        });
    }
    Ok(Planned { task: task.id, ops })
}

fn noted(state: &State, record: &Installed, args: &Value) -> Result<Planned, Refused> {
    let task = task_of(state, record, args)?;
    let body = text(args, "body", LONGEST_NOTE)?.ok_or(Refused::Invalid)?;
    Ok(Planned {
        task: task.id,
        ops: vec![Op::TaskLog {
            id: task.id,
            d: LogAdd::new(Ulid::generate(), body),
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
) -> Result<Planned, Refused> {
    let agent = agent.ok_or(Refused::Closed)?;
    let planned = match method {
        Method::TasksCreate => created(state, record, args),
        Method::TasksUpdate => updated(state, record, args),
        Method::TasksSteps => stepped(state, record, args),
        Method::TasksNote => noted(state, record, args),
        _ => Err(Refused::Unknown),
    }?;
    if planned.ops.is_empty() {
        return Err(Refused::Invalid);
    }
    // The same door the MCP is held to decides, so a plugin never has more than an assistant.
    if !planned.ops.iter().all(|op| {
        state.door_lets(agent, op)
            && only_notes_on_the_persons(state, op)
            && waits_as_said(state, op)
    }) {
        return Err(Refused::Denied);
    }
    Ok(changing(state, planned))
}

pub fn written(
    paths: &Paths,
    agent: &DeviceId,
    record: &Installed,
    planned: Planned,
) -> Result<Value, Refused> {
    let said = json!({ "id": planned.task.to_string() });
    if planned.ops.is_empty() {
        return Ok(said);
    }
    let key = tisty_core::signing::mine(paths, agent);
    let mut store = Store::open(paths.store(), agent.clone())
        .map_err(|_| Refused::Failed)?
        .signing_with(key)
        .speaking_through(Some(tisty_core::api::mcp::agent::through_plugin(
            &record.id,
        )));
    store
        .write_batch(planned.ops)
        .map_err(|_| Refused::Failed)?;
    tisty_core::api::syncing::stirring::stir(paths);
    Ok(said)
}

#[cfg(test)]
#[path = "plugin_tasks_test.rs"]
mod tests;
