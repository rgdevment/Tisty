use super::Chapter;
use crate::State;
use crate::event::{Event, Op};
use crate::model::{Record, RecordId, StepId, StepStage, Task, TaskId};

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct About {
    pub step: Option<StepId>,
    pub record: Option<RecordId>,
}

pub(super) struct Before {
    pub about: About,
    stage: Option<StepStage>,
    said: bool,
    dropped: bool,
    record: Option<Record>,
    marked: bool,
}

/// The trail replays the state, so what landed is the state's call and never a guess.
pub(super) struct World {
    state: State,
    id: TaskId,
}

impl World {
    pub fn new(id: TaskId) -> Self {
        Self {
            state: State::default(),
            id,
        }
    }

    pub fn task(&self) -> Option<&Task> {
        self.state.tasks.get(&self.id)
    }

    pub fn apply(&mut self, event: &Event) {
        crate::witness::hushed(|| self.state.apply(event));
    }

    pub fn before(&self, op: &Op) -> Before {
        let task = self.task();
        let about = about(op, task);
        let step = about.step.and_then(|one| task?.step(one));
        let target = match op {
            Op::TaskMark { d, .. } => Some(d.target),
            _ => None,
        };
        Before {
            about,
            stage: step.and_then(|one| Some(task?.stage_of(one))),
            said: step.is_some_and(|one| one.said),
            dropped: step.is_some_and(|one| one.dropped.is_some()),
            record: about.record.and_then(|one| task?.record(one).cloned()),
            marked: target.is_some_and(|one| task.is_some_and(|t| t.important(one).is_some())),
        }
    }

    pub fn moved(&self, before: &Before) -> Option<StepStage> {
        let task = self.task()?;
        let now = task.stage_of(task.step(before.about.step?)?);
        (before.stage? != now).then_some(now)
    }
}

fn about(op: &Op, task: Option<&Task>) -> About {
    let step = |step: StepId| About {
        step: Some(step),
        record: None,
    };
    let record = |id: RecordId, said: Option<StepId>| About {
        step: said.or_else(|| task?.record(id)?.step),
        record: Some(id),
    };
    match op {
        Op::StepAdd { d, .. } => step(d.step),
        Op::StepText { d, .. } => step(d.step),
        Op::StepDrop { d, .. } => step(d.step),
        Op::StepDone { d, .. }
        | Op::StepUndone { d, .. }
        | Op::StepSaid { d, .. }
        | Op::StepUnsaid { d, .. }
        | Op::StepRemove { d, .. }
        | Op::StepUndrop { d, .. } => step(d.step),
        Op::TaskLog { d, .. } => About {
            step: d.step,
            record: None,
        },
        Op::TaskLogEdit { d, .. } => About {
            step: task.and_then(|one| one.entry(d.entry)?.step),
            record: None,
        },
        Op::TaskRecord { d, .. } => record(d.record, d.step),
        Op::RecordStage { d, .. } => record(d.record, None),
        Op::TaskMark { d, .. } => match task.and_then(|one| one.step(d.target)) {
            Some(_) => step(d.target),
            None => record(d.target, None),
        },
        Op::TaskPaged { d, .. } => About {
            step: crate::paged::step_in(&d.section),
            record: None,
        },
        _ => About::default(),
    }
}

pub(super) fn chapter(op: &Op, before: &Before, now: Option<&Task>) -> Option<Chapter> {
    let step = before.about.step.and_then(|one| now?.step(one));
    let text = || step.map(|one| one.text.clone()).unwrap_or_default();
    match op {
        Op::StepDrop { d, .. } => {
            let landed = !before.dropped && step.is_some_and(|one| one.dropped.is_some());
            landed.then(|| Chapter::StepDropped {
                text: text(),
                why: d.why.clone(),
            })
        }
        Op::StepUndrop { .. } => (before.dropped && step.is_some_and(|one| one.dropped.is_none()))
            .then(|| Chapter::StepUndropped { text: text() }),
        Op::StepSaid { .. } => (!before.said && step.is_some_and(|one| one.said))
            .then(|| Chapter::Said { text: text() }),
        Op::StepUnsaid { .. } => (before.said && step.is_some_and(|one| !one.said))
            .then(|| Chapter::Unsaid { text: text() }),
        Op::TaskRecord { .. } | Op::RecordStage { .. } => {
            let now = before.about.record.and_then(|one| now?.record(one));
            recorded(before.record.as_ref(), now)
        }
        Op::TaskMark { d, .. } => {
            let on = now.is_some_and(|one| one.important(d.target).is_some());
            let title = || {
                let record = now?.record(d.target).or(before.record.as_ref())?;
                Some(record.title.clone())
            };
            (on != before.marked).then(|| Chapter::Marked {
                text: step
                    .map(|one| one.text.clone())
                    .or_else(title)
                    .unwrap_or_default(),
                on,
            })
        }
        _ => None,
    }
}

// A record told again is a chapter only for what it changed: its stage, its why, its branch or its commit.
fn recorded(was: Option<&Record>, now: Option<&Record>) -> Option<Chapter> {
    match (was, now) {
        (None, Some(now)) => Some(Chapter::Recorded {
            kind: now.kind,
            title: now.title.clone(),
            stage: now.stage,
            url: now.url.clone(),
            why: now.why.clone(),
            branch: now.branch.clone(),
            commit: now.commit.clone(),
        }),
        (Some(was), None) => Some(Chapter::Unrecorded {
            kind: was.kind,
            title: was.title.clone(),
        }),
        (Some(was), Some(now)) => {
            let changed =
                |was: &Option<String>, now: &Option<String>| now.clone().filter(|_| was != now);
            let why = changed(&was.why, &now.why);
            let branch = changed(&was.branch, &now.branch);
            let commit = changed(&was.commit, &now.commit);
            let moved = was.stage != now.stage || why.is_some() || branch.is_some();
            (moved || commit.is_some()).then(|| Chapter::Restaged {
                kind: now.kind,
                title: now.title.clone(),
                stage: now.stage,
                why,
                branch,
                commit,
            })
        }
        (None, None) => None,
    }
}
