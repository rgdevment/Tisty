use crate::model::{Record, RecordKind, RecordStage, Step, StepId, StepStage, Task};
use crate::state::State;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Important,
    Doing,
    Todo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    FailedPr,
    OpenIssue,
    Important,
    Doing,
    Todo,
}

impl Why {
    pub fn said(self) -> &'static str {
        match self {
            Why::FailedPr => "failed pr",
            Why::OpenIssue => "open issue",
            Why::Important => "important",
            Why::Doing => "doing",
            Why::Todo => "todo",
        }
    }

    pub fn level(self) -> Level {
        match self {
            Why::FailedPr | Why::OpenIssue | Why::Important => Level::Important,
            Why::Doing => Level::Doing,
            Why::Todo => Level::Todo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ahead {
    Step(StepId),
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
    let mut line: Vec<InLine> = task
        .steps
        .iter()
        .filter(|step| step.open())
        .map(|step| InLine {
            what: Ahead::Step(step.id),
            why: alerting(task, step).unwrap_or(match task.stage_of(step) {
                StepStage::Doing => Why::Doing,
                _ => Why::Todo,
            }),
        })
        .collect();
    line.sort_by_key(InLine::level);
    line
}

// A task that holds parts has to weigh them too, and until its line lists them it names nothing.
pub fn up_next(state: &State, task: &Task) -> Option<InLine> {
    if !task.is_open() || state.holds_parts(task.id) {
        return None;
    }
    in_line(task).into_iter().next()
}

pub fn up_next_step<'a>(state: &State, task: &'a Task) -> Option<&'a Step> {
    match up_next(state, task)?.what {
        Ahead::Step(id) => task.step(id),
    }
}

#[cfg(test)]
#[path = "up_next_test.rs"]
mod tests;
