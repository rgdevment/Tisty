use super::{Chapter, RecordChange};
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

impl Before {
    pub fn record(&self) -> Option<&Record> {
        self.record.as_ref()
    }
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
            None => match task.and_then(|one| one.entry(d.target)) {
                Some(note) => About {
                    step: note.step,
                    record: None,
                },
                None => record(d.target, None),
            },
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
            let note = || Some(crate::mother::first_line_of(&now?.entry(d.target)?.body));
            let named = match now.and_then(|one| one.entry(d.target)) {
                Some(_) => note(),
                None => step.map(|one| one.text.clone()).or_else(title),
            };
            (on != before.marked).then(|| Chapter::Marked {
                text: named.unwrap_or_default(),
                on,
            })
        }
        _ => None,
    }
}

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
            let changes = changes(was, now);
            (!changes.is_empty()).then(|| Chapter::Restaged {
                kind: now.kind,
                title: now.title.clone(),
                stage: now.stage,
                changes,
            })
        }
        (None, None) => None,
    }
}

// The trail reads like a log: a record told again keeps every field it changed, a cleared one too.
fn changes(was: &Record, now: &Record) -> Vec<RecordChange> {
    let text = |from: &Option<String>, to: &Option<String>| {
        (from != to).then(|| (from.clone(), to.clone()))
    };
    let mut out = Vec::new();
    if was.stage != now.stage {
        out.push(RecordChange::Stage {
            from: was.stage,
            to: now.stage,
        });
    }
    if was.title != now.title {
        out.push(RecordChange::Title {
            from: was.title.clone(),
            to: now.title.clone(),
        });
    }
    if was.step != now.step {
        out.push(RecordChange::Step {
            from: was.step,
            to: now.step,
        });
    }
    if let Some((from, to)) = text(&was.url, &now.url) {
        out.push(RecordChange::Url { from, to });
    }
    if let Some((from, to)) = text(&was.why, &now.why) {
        out.push(RecordChange::Why { from, to });
    }
    if let Some((from, to)) = text(&was.repo, &now.repo) {
        out.push(RecordChange::Repo { from, to });
    }
    if let Some((from, to)) = text(&was.branch, &now.branch) {
        out.push(RecordChange::Branch { from, to });
    }
    if let Some((from, to)) = text(&was.commit, &now.commit) {
        out.push(RecordChange::Commit { from, to });
    }
    out
}
