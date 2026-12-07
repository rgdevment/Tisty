use super::{Chapter, Standing};
use crate::event::{Op, RecordAdd};

/// The chapter a step set aside, a record or a mark tells, only when it landed as `State::apply` lands it.
pub(super) fn chapter(op: &Op, standing: &mut Standing) -> Option<Chapter> {
    match op {
        Op::StepDrop { d, .. } => {
            let text = standing.steps.get(&d.step).cloned()?;
            let landed =
                !standing.ticked_by_agent.contains_key(&d.step) && standing.dropped.insert(d.step);
            landed.then(|| Chapter::StepDropped {
                text,
                why: d.why.clone(),
            })
        }
        Op::StepUndrop { d, .. } => {
            standing
                .dropped
                .remove(&d.step)
                .then(|| Chapter::StepUndropped {
                    text: standing.steps.get(&d.step).cloned().unwrap_or_default(),
                })
        }
        Op::TaskRecord { d, .. } => recorded(d, standing),
        Op::RecordStage { d, .. } => {
            let (kind, title, stage) = standing.records.get_mut(&d.record)?;
            let landed = kind.takes(d.stage) && *stage != d.stage;
            landed.then(|| {
                *stage = d.stage;
                Chapter::Restaged {
                    title: title.clone(),
                    stage: d.stage,
                    branch: d.branch.clone(),
                    commit: d.commit.clone(),
                }
            })
        }
        Op::StepDone { d, .. } | Op::StepRemove { d, .. } => {
            standing.dropped.remove(&d.step);
            None
        }
        Op::TaskMark { d, .. } => {
            let known =
                standing.steps.contains_key(&d.target) || standing.records.contains_key(&d.target);
            let changed = match d.on {
                true => known && standing.marked.insert(d.target),
                false => standing.marked.remove(&d.target),
            };
            changed.then(|| Chapter::Marked {
                text: standing
                    .steps
                    .get(&d.target)
                    .cloned()
                    .or_else(|| standing.records.get(&d.target).map(|one| one.1.clone()))
                    .unwrap_or_default(),
                on: d.on,
            })
        }
        _ => None,
    }
}

fn recorded(d: &RecordAdd, standing: &mut Standing) -> Option<Chapter> {
    match standing.records.get(&d.record).cloned() {
        Some((_, title, _)) if d.gone => {
            standing.records.remove(&d.record);
            Some(Chapter::Unrecorded { title })
        }
        Some((kind, _, stage)) if kind.takes(d.stage) => {
            standing
                .records
                .insert(d.record, (kind, d.title.clone(), d.stage));
            (stage != d.stage).then(|| Chapter::Restaged {
                title: d.title.clone(),
                stage: d.stage,
                branch: d.branch.clone(),
                commit: d.commit.clone(),
            })
        }
        None if !d.gone && d.kind.takes(d.stage) => {
            standing
                .records
                .insert(d.record, (d.kind, d.title.clone(), d.stage));
            Some(Chapter::Recorded {
                kind: d.kind,
                title: d.title.clone(),
                stage: d.stage,
            })
        }
        _ => None,
    }
}
