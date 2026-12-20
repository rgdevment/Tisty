use crate::event::{DeviceId, Event, Op, TaskPatch};
use crate::model::{StepId, Task};
use crate::state::State;

impl State {
    pub(crate) fn lets_agents(&self, task: &Task, event: &Event) -> bool {
        let settled = self.settled_by_agents(task);
        let widened = event.timestamp >= ANY_TASK_FROM;
        let wider = event.timestamp >= AGENTS_WIDER_FROM;
        let owns = self.agents_own(task);
        let reaches = (task.is_open() || settled) && (widened || settled);
        let filed = self.filed_by_agents(task);
        let open = task.is_open();
        match &event.op {
            Op::TaskLog { .. } | Op::StepSaid { .. } | Op::StepUnsaid { .. } => true,
            Op::TaskDescribe { .. } | Op::StepAdd { .. } => reaches,
            Op::TaskPaged { d, .. } => {
                reaches && (open || crate::paged::step_in(&d.section).is_none())
            }
            Op::TaskUpdate { d, .. } => {
                (filed && task.owner != Some(crate::model::Owner::Person))
                    || only_bells(d)
                    || (widened && reaches && only_title(d))
                    || (wider && reaches && only_plans(d))
            }
            // A word on any task is only a word: the person decides, so it needs no door.
            Op::TaskResolve { d, .. } => d.word || self.settled_by_agents(task),
            // Asking to reopen is a word too: answering it is the person's alone.
            Op::TaskReopenAsk { .. } => true,
            Op::TaskUnresolve { .. } => {
                wider && open && task.resolved.as_ref().is_some_and(|r| r.by == event.device)
            }
            Op::TaskDrop { .. } => {
                wider
                    && open
                    && owns
                    && !task.others_wrote
                    && task.created_by.as_ref() == Some(&event.device)
                    && !self.parts_of(task.id).any(Task::is_open)
            }
            // Taking one is the person's answer to an asking.
            Op::TaskOwner { d, .. } => wider && open && owns && d.for_person,
            Op::TaskOwnerAsk { .. } => wider && open && !owns && !task.kept_mine,
            Op::StepReorder { d, .. } => wider && reaches && mendable(task, d.step),
            Op::StepDone { .. } => self.settled_by_agents(task),
            Op::StepUndone { d, .. } => ticked_by_agent(task, d.step),
            Op::StepText { d, .. } => reaches && mendable(task, d.step),
            Op::StepRemove { d, .. } => reaches && mendable(task, d.step),
            Op::StepDrop { d, .. } => open && reaches && mendable(task, d.step),
            // Taking a record out is only an undo's, never an assistant's.
            Op::TaskRecord { d, .. } => open && reaches && !d.gone,
            Op::StepUndrop { .. } | Op::TaskMark { .. } => open && reaches,
            Op::RecordStage { d, .. } => match open {
                true => reaches,
                false => crate::layered::ends_after_closing(task.hidden, task.record(d.record), d),
            },
            Op::TaskLogEdit { d, .. } => reaches && !d.body.trim().is_empty(),
            Op::TaskMove { d, .. } => {
                reaches
                    && (d.list.is_some() || d.part_of.is_some())
                    && (widened || filed || d.list.is_none())
            }
            _ => false,
        }
    }
}

impl State {
    /// What the door would say now to this assistant's write, asked before it is written: a client that hears no
    /// can say why, where the replay would only let the write go. What it does not name a task of passes here.
    pub fn door_lets(&self, by: &DeviceId, op: &Op) -> bool {
        let Some(task) = op.about_whom().and_then(|id| self.tasks.get(&id)) else {
            return true;
        };
        self.lets_agents(
            task,
            &Event::new(by.clone(), jiff::Timestamp::now(), op.clone()),
        )
    }
}

/// A bell is the one thing an assistant adds to any open task: `remind` only ever adds one.
pub(crate) fn only_bells(d: &TaskPatch) -> bool {
    d.reminders.is_some()
        && *d
            == TaskPatch {
                reminders: d.reminders.clone(),
                ..Default::default()
            }
}

// Older writes keep the door they were judged by, so replaying an old log changes nothing.
pub(crate) const ANY_TASK_FROM: jiff::Timestamp = jiff::Timestamp::constant(1_794_441_600, 0);

// Older writes keep the door they were judged by, and no server writes these before it.
pub const AGENTS_WIDER_FROM: jiff::Timestamp = jiff::Timestamp::constant(1_796_871_600, 0);

// A whitelist, so a field added later stays the person's.
pub(crate) fn only_plans(d: &TaskPatch) -> bool {
    *d != TaskPatch::default()
        && *d
            == TaskPatch {
                title: d.title.clone(),
                date: d.date.clone(),
                deadline: d.deadline.clone(),
                priority: d.priority,
                tags: d.tags.clone(),
                reminders: d.reminders.clone(),
                ..Default::default()
            }
}

pub(crate) fn only_title(d: &TaskPatch) -> bool {
    d.title.is_some()
        && *d
            == TaskPatch {
                title: d.title.clone(),
                ..Default::default()
            }
}

fn ticked_by_agent(task: &Task, step: StepId) -> bool {
    task.step(step).is_some_and(|one| one.by_agent)
}

fn mendable(task: &Task, step: StepId) -> bool {
    task.step(step).is_some_and(|one| !one.done)
}

#[cfg(test)]
#[path = "door_test.rs"]
mod tests;
