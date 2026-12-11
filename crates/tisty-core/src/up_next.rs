use crate::model::{Record, RecordKind, RecordStage, Step, StepId, StepStage, Task, TaskId};
use crate::state::State;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Important,
    Doing,
    Todo,
    SayDone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    FailedPr,
    OpenIssue,
    Important,
    Doing,
    Todo,
    /// Every step of the part is ticked and nothing on it is left: only the agent's word is missing.
    SayDone,
}

impl Why {
    pub fn said(self) -> &'static str {
        match self {
            Why::FailedPr => "failed pr",
            Why::OpenIssue => "open issue",
            Why::Important => "important",
            Why::Doing => "doing",
            Why::Todo => "todo",
            Why::SayDone => "say_done",
        }
    }

    pub fn level(self) -> Level {
        match self {
            Why::FailedPr | Why::OpenIssue | Why::Important => Level::Important,
            Why::Doing => Level::Doing,
            Why::Todo => Level::Todo,
            Why::SayDone => Level::SayDone,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ahead {
    Step(StepId),
    Part(TaskId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InLine {
    pub what: Ahead,
    pub why: Why,
}

impl InLine {
    pub fn level(&self) -> Level {
        self.why.level()
    }
}

// A failed pull request or an open issue raises its step until it is fixed, solved or discarded.
fn alerting(task: &Task, step: &Step) -> Option<Why> {
    let own: Vec<&Record> = task
        .records
        .iter()
        .filter(|one| one.step == Some(step.id))
        .collect();
    let any = |hit: &dyn Fn(&Record) -> bool| own.iter().any(|one| hit(one));
    if any(&|one| one.kind == RecordKind::Pr && one.stage == RecordStage::Failed) {
        return Some(Why::FailedPr);
    }
    if any(&|one| one.kind == RecordKind::Issue && one.stage == RecordStage::Open) {
        return Some(Why::OpenIssue);
    }
    let marked_record = any(&|one| one.stage.open() && task.important(one.id).is_some());
    (task.important(step.id).is_some() || marked_record).then_some(Why::Important)
}

pub fn in_line(task: &Task) -> Vec<InLine> {
    let mut line = own_steps(task);
    line.sort_by_key(InLine::level);
    line
}

fn own_steps(task: &Task) -> Vec<InLine> {
    task.steps
        .iter()
        .filter(|step| step.open())
        .map(|step| InLine {
            what: Ahead::Step(step.id),
            why: alerting(task, step).unwrap_or(match task.stage_of(step) {
                StepStage::Doing => Why::Doing,
                _ => Why::Todo,
            }),
        })
        .collect()
}

/// Own steps and the agent's open parts in one line; the sort is stable, so within a level the
/// task's own steps come first, then its parts, each in its order.
pub fn line_of(state: &State, task: &Task) -> Vec<InLine> {
    let mut line = own_steps(task);
    line.extend(
        crate::mother::parts_of(state, task.id)
            .into_iter()
            .filter_map(|part| {
                part_why(state, part).map(|why| InLine {
                    what: Ahead::Part(part.id),
                    why,
                })
            }),
    );
    line.sort_by_key(InLine::level);
    line
}

// A record of the part's own, on no step it still holds, raises the part as one on a step would.
fn part_alert(part: &Task) -> Option<Why> {
    let loose: Vec<&Record> = part
        .records
        .iter()
        .filter(|one| one.step.is_none_or(|step| part.step(step).is_none()))
        .collect();
    if loose
        .iter()
        .any(|one| one.kind == RecordKind::Pr && one.stage == RecordStage::Failed)
    {
        return Some(Why::FailedPr);
    }
    if loose
        .iter()
        .any(|one| one.kind == RecordKind::Issue && one.stage == RecordStage::Open)
    {
        return Some(Why::OpenIssue);
    }
    loose
        .iter()
        .any(|one| one.stage.open() && part.important(one.id).is_some())
        .then_some(Why::Important)
}

/// A part competes at the level of its own up next; the person's, the hidden ones and those
/// waiting on the person's word are theirs to move, so they never come up. One with every step
/// ticked and nothing left on it waits behind the real work, there to be said done.
pub fn part_why(state: &State, part: &Task) -> Option<Why> {
    if !part.is_open() || part.folded() || part.resolved.is_some() || !state.agents_own(part) {
        return None;
    }
    let first = in_line(part).first().map(|one| one.why);
    let best = [first, part_alert(part)]
        .into_iter()
        .flatten()
        .min_by_key(|why| why.level());
    if best.is_none() && crate::mother::all_ticked(part) {
        return Some(Why::SayDone);
    }
    Some(best.unwrap_or(match crate::mother::part_stage(part) {
        StepStage::Todo => Why::Todo,
        _ => Why::Doing,
    }))
}

pub fn up_next(state: &State, task: &Task) -> Option<InLine> {
    if !task.is_open() {
        return None;
    }
    line_of(state, task).into_iter().next()
}

/// The step up next, for the answers that name a step; when a part is up next they name none.
pub fn up_next_step<'a>(state: &State, task: &'a Task) -> Option<&'a Step> {
    match up_next(state, task)?.what {
        Ahead::Step(id) => task.step(id),
        Ahead::Part(_) => None,
    }
}

#[cfg(test)]
#[path = "up_next_test.rs"]
mod tests;
