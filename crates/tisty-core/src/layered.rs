use crate::event::{Event, Mark, Op, RecordAdd, Restage, StepDrop};
use crate::model::{Dropped, Marked, Record, RecordStage, Step, Task};
use crate::state::State;

impl State {
    pub(crate) fn layered_applied(&mut self, event: &Event) {
        match &event.op {
            Op::StepDrop { id, d } => self.with_step(*id, d.step, |s| dropped(s, event, d)),
            Op::StepUndrop { id, d } => self.with_step(*id, d.step, |s| s.dropped = None),
            Op::TaskRecord { id, d } => self.with_task(*id, |t| recorded(t, event, d)),
            Op::RecordStage { id, d } => self.with_task(*id, |t| restaged(t, d)),
            Op::TaskMark { id, d } => self.with_task(*id, |t| marked(t, event, d)),
            // What a page says is the page's own; the log keeps only that it moved, for its trail.
            Op::TaskPaged { id, d } => {
                if let Some(step) = crate::paged::step_in(&d.section) {
                    self.with_step(*id, step, |s| s.paged = true);
                }
            }
            _ => {}
        }
    }

    // Judged by what the writer was, never marked: every place that writes on a task carries it.
    pub(crate) fn layered_by(&mut self, event: &Event) {
        if !crate::event::layered_at(event.version) {
            return;
        }
        let Some(id) = event.entity_id() else {
            return;
        };
        let Some(task) = self.tasks.get_mut(&id) else {
            return;
        };
        task.layered = true;
        // A part hung on a task writes on that task too: it now holds the part, so it reads as its index.
        if let Some(whole) = hung_on(&event.op).filter(|whole| task.part_of == Some(*whole))
            && let Some(whole) = self.tasks.get_mut(&whole)
        {
            whole.layered = true;
        }
    }
}

/// The task an event hangs a part on, which it writes on besides the part itself.
pub(crate) fn hung_on(op: &Op) -> Option<crate::model::TaskId> {
    match op {
        Op::TaskAdd { d, .. } => d.part_of,
        Op::TaskMove { d, .. } => d.part_of.flatten(),
        _ => None,
    }
}

// A done step is not set aside, it has to be unticked first; one set aside keeps its first why.
fn dropped(step: &mut Step, event: &Event, d: &StepDrop) {
    if step.done || step.dropped.is_some() {
        return;
    }
    step.said = false;
    step.dropped = Some(Dropped {
        why: d.why.clone(),
        at: d.at.unwrap_or(event.timestamp),
        by: d.by.clone().unwrap_or_else(|| event.device.clone()),
        via: d.via.clone().or_else(|| event.via.clone()),
    });
}

pub(crate) fn recorded(task: &mut Task, event: &Event, d: &RecordAdd) {
    let held = task.records.iter().position(|one| one.id == d.record);
    if d.gone {
        if let Some(at) = held {
            task.records.remove(at);
        }
        return;
    }
    let kind = held.map_or(d.kind, |at| task.records[at].kind);
    if !kind.takes(d.stage) {
        return;
    }
    let fresh = Record {
        id: d.record,
        step: d.step,
        kind,
        title: d.title.clone(),
        // A link written before its secrets were refused is read without them on every computer.
        url: d.url.as_deref().map(crate::record_link::without_someone),
        stage: d.stage,
        why: d.why.clone(),
        repo: d.repo.clone(),
        branch: d.branch.clone(),
        commit: d.commit.clone(),
        at: d.at.unwrap_or(event.timestamp),
        by: d.by.clone().unwrap_or_else(|| event.device.clone()),
        via: d.via.clone().or_else(|| event.via.clone()),
    };
    match held {
        // Two sessions noting the same pull request meet in one record: who noted it first stays.
        Some(at) => {
            let was = &task.records[at];
            task.records[at] = Record {
                at: was.at,
                by: was.by.clone(),
                via: was.via.clone(),
                ..fresh
            };
        }
        None => task.records.push(fresh),
    }
}

pub(crate) fn restaged(task: &mut Task, d: &Restage) {
    if let Some(one) = task.records.iter_mut().find(|one| one.id == d.record)
        && one.kind.takes(d.stage)
    {
        one.stage = d.stage;
        one.why = d.why.clone();
        if let Some(branch) = &d.branch {
            one.branch = Some(branch.clone());
        }
        if let Some(commit) = &d.commit {
            one.commit = Some(commit.clone());
        }
    }
}

// The merge an armed auto-merge makes lands after the close, so a closed task still hears how an open record ended.
pub fn ends_after_closing(hidden: bool, was: Option<&Record>, d: &Restage) -> bool {
    let ending = matches!(
        d.stage,
        RecordStage::Failed | RecordStage::Fixed | RecordStage::Merged | RecordStage::Discarded
    );
    !hidden
        && ending
        && d.branch.is_none()
        && d.commit.is_none()
        && was.is_some_and(|one| one.stage.open() && one.kind.takes(d.stage))
}

pub(crate) fn marked(task: &mut Task, event: &Event, d: &Mark) {
    // A journal note is marked too, so a decision or a block reaches the index; a build that knew
    // only steps and records leaves such a mark out.
    let known = task.step(d.target).is_some()
        || task.record(d.target).is_some()
        || task
            .entry(d.target)
            .is_some_and(|one| !one.body.trim().is_empty());
    match d.on {
        true if known => {
            task.marks.insert(
                d.target,
                Marked {
                    at: d.at.unwrap_or(event.timestamp),
                    by: d.by.clone().unwrap_or_else(|| event.device.clone()),
                    via: d.via.clone().or_else(|| event.via.clone()),
                },
            );
        }
        true => {}
        false => {
            task.marks.remove(&d.target);
        }
    }
}

#[cfg(test)]
#[path = "layered_test.rs"]
mod tests;
