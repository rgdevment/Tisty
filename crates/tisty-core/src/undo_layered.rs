use crate::event::{Event, Mark, Op, RecordAdd, Restage, StepDrop, StepRef};
use crate::model::{Dropped, Record, StepId, TaskId};
use crate::state::State;

/// Each puts back what was there, and whose it was: a drop or a mark said again keeps its first hand.
pub(super) fn undoing(event: &Event, before: &State) -> Option<Op> {
    match &event.op {
        Op::StepDrop {
            id,
            d: StepDrop { step, .. },
        }
        | Op::StepUndrop {
            id,
            d: StepRef { step },
        } => {
            let was = before.tasks.get(id)?.step(*step)?;
            Some(match &was.dropped {
                Some(dropped) => dropped_again(*id, *step, dropped),
                None => Op::StepUndrop {
                    id: *id,
                    d: StepRef { step: *step },
                },
            })
        }
        Op::TaskRecord { id, d } => {
            let task = before.tasks.get(id)?;
            Some(match task.record(d.record) {
                Some(was) => recorded_again(*id, was),
                None => Op::TaskRecord {
                    id: *id,
                    d: RecordAdd {
                        gone: true,
                        ..RecordAdd::new(d.record, d.kind, d.title.clone(), d.stage)
                    },
                },
            })
        }
        Op::RecordStage { id, d } => {
            let was = before.tasks.get(id)?.record(d.record)?;
            Some(Op::RecordStage {
                id: *id,
                d: Restage {
                    record: d.record,
                    stage: was.stage,
                    why: was.why.clone(),
                },
            })
        }
        Op::TaskMark { id, d } => {
            let task = before.tasks.get(id)?;
            Some(Op::TaskMark {
                id: *id,
                d: match task.important(d.target) {
                    Some(was) => Mark {
                        at: Some(was.at),
                        by: Some(was.by.clone()),
                        via: was.via.clone(),
                        ..Mark::new(d.target, true)
                    },
                    None => Mark::new(d.target, false),
                },
            })
        }
        _ => None,
    }
}

pub(super) fn dropped_again(id: TaskId, step: StepId, was: &Dropped) -> Op {
    Op::StepDrop {
        id,
        d: StepDrop {
            step,
            why: was.why.clone(),
            at: Some(was.at),
            by: Some(was.by.clone()),
            via: was.via.clone(),
        },
    }
}

fn recorded_again(id: TaskId, was: &Record) -> Op {
    Op::TaskRecord {
        id,
        d: RecordAdd {
            step: was.step,
            url: was.url.clone(),
            why: was.why.clone(),
            repo: was.repo.clone(),
            branch: was.branch.clone(),
            commit: was.commit.clone(),
            at: Some(was.at),
            by: Some(was.by.clone()),
            via: was.via.clone(),
            ..RecordAdd::new(was.id, was.kind, was.title.clone(), was.stage)
        },
    }
}
