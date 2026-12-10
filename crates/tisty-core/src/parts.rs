use crate::event::Op;
use crate::model::{Status, Task, TaskId};
use crate::state::State;

impl State {
    pub fn holds_parts(&self, id: TaskId) -> bool {
        self.tasks.values().any(|task| task.part_of == Some(id))
    }

    pub fn parts_of(&self, id: TaskId) -> impl Iterator<Item = &Task> {
        self.tasks
            .values()
            .filter(move |task| task.part_of == Some(id))
    }

    /// Judged at replay, so two machines that crossed a move agree on where the part landed.
    pub(crate) fn may_hold(&self, whole: TaskId, part: &Task, agent: bool) -> bool {
        let Some(holder) = self.tasks.get(&whole) else {
            return false;
        };
        whole != part.id
            && (holder.is_open() || !agent)
            && holder.part_of.is_none()
            && !self.holds_parts(part.id)
            && !repeats(holder)
            && !repeats(part)
    }

    pub(crate) fn task_parted(&mut self, id: TaskId, whole: Option<TaskId>, agent: bool) {
        let landed = match whole {
            None => true,
            Some(whole) => self
                .tasks
                .get(&id)
                .is_some_and(|part| self.may_hold(whole, part, agent)),
        };
        if landed && let Some(task) = self.tasks.get_mut(&id) {
            task.part_of = whole;
        }
    }

    /// Reachable only from a build that knew no parts, or a move crossed on another machine.
    pub(crate) fn turned_routine(&mut self, id: TaskId) {
        if !self.tasks.get(&id).is_some_and(repeats) {
            return;
        }
        for task in self
            .tasks
            .values_mut()
            .filter(|task| task.id == id || task.part_of == Some(id))
        {
            task.part_of = None;
        }
    }

    /// What comes back never ends, and a whole is there to end.
    pub fn repeat_refused(&self, id: TaskId) -> Option<&'static str> {
        let task = self.tasks.get(&id)?;
        match () {
            () if task.part_of.is_some() => Some("partRepeats"),
            () if self.holds_parts(id) => Some("wholeRepeats"),
            () => None,
        }
    }

    // Closing a task takes the assistant at its word on the steps it said were done.
    pub(crate) fn said_ticked(&self, id: TaskId) -> Vec<Op> {
        self.tasks.get(&id).map_or_else(Vec::new, |task| {
            task.steps
                .iter()
                .filter(|one| one.said && !one.done)
                .map(|one| Op::StepDone {
                    id,
                    d: crate::event::StepRef { step: one.id },
                })
                .collect()
        })
    }

    // Confirming a whole confirms the parts an agent said were done; the person's parts of an agent's whole stay.
    pub(crate) fn open_parts_dropped(&self, id: TaskId) -> Vec<Op> {
        let agents = self
            .tasks
            .get(&id)
            .is_some_and(|whole| self.agents_own(whole));
        let open: Vec<&Task> = self
            .parts_of(id)
            .filter(|part| part.status == Status::Open)
            .collect();
        let mut ops = Vec::new();
        for part in open {
            if part.resolved.as_ref().is_some_and(|said| !said.drop) {
                ops.extend(self.said_ticked(part.id));
                ops.push(Op::TaskDone {
                    id: part.id,
                    filled: false,
                });
            } else if !(agents && part.left_to_person()) {
                ops.push(Op::TaskDrop { id: part.id });
            }
        }
        ops
    }
}

/// Something that comes back never ends, so it can neither hold an end nor be part of one.
fn repeats(task: &Task) -> bool {
    task.repeat.is_some() || task.after.is_some()
}

#[cfg(test)]
#[path = "parts_test.rs"]
mod tests;
