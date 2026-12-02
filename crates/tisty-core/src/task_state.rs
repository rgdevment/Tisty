use jiff::Timestamp;

use crate::event::{DeviceId, Op, PageChange, Paged};
use crate::model::{LogEntry, Task, TaskId};

pub const STATE: [&str; 2] = ["## State", "## Estado"];

// Every pickup of the task reads it whole, so it says what stands and nothing of how it got there.
pub const STATE_AT_MOST: usize = 3_000;

const WRITTEN_ALONGSIDE_SECONDS: i64 = 10 * 60;

pub fn named(section: &str) -> bool {
    STATE
        .iter()
        .any(|one| one.strip_prefix("## ") == Some(section.trim()))
}

pub fn section(body: &str) -> Option<&str> {
    crate::closing::held(body, &STATE).map(|(_, words)| &body[words])
}

pub fn heading_in(body: &str) -> Option<&'static str> {
    STATE
        .iter()
        .find(|one| crate::closing::held(body, &[**one]).is_some())
        .map(|one| one.trim_start_matches("## "))
}

pub fn said(body: &str) -> Option<&str> {
    section(body)
        .map(str::trim)
        .filter(|words| !words.is_empty())
}

const BLOCKED: [&str; 3] = ["bloqueada:", "bloqueado:", "blocked:"];

pub fn first_line(paths: &crate::Paths, state: &crate::State, task: &Task) -> Option<String> {
    task.stated_at?;
    let owner = crate::task_docs::owner(state, task.id);
    let kept = crate::task_docs::of(state, owner)?;
    let body = crate::docs::read(&paths.docs(), &kept.file).ok()?;
    let first = said(&body)?
        .lines()
        .map(str::trim)
        .find(|one| !one.is_empty() && crate::assistant_notes::signed(one).is_empty())?;
    Some(crate::view::clipped(first))
}

pub fn blocked(line: &str) -> bool {
    let bare = crate::text::folded(line.trim_start_matches(['*', '_', ' ', '>', '-']));
    BLOCKED.iter().any(|one| bare.starts_with(one))
}

pub fn held_up(paths: &crate::Paths, state: &crate::State, task: &Task) -> bool {
    task.is_open() && first_line(paths, state, task).is_some_and(|line| blocked(&line))
}

const SPANISH: [&str; 5] = [
    "## Descripción",
    "## Pasos",
    "## Notas",
    "## Notas del asistente",
    "## Cada vuelta",
];
const ENGLISH: [&str; 5] = [
    "## Description",
    "## Steps",
    "## Notes",
    "## Assistant notes",
    "## Every round",
];

fn spoken_in(body: &str) -> Option<bool> {
    let holds = |heads: &[&str]| body.lines().any(|line| heads.contains(&line.trim_end()));
    match (holds(&SPANISH), holds(&ENGLISH)) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

pub fn stated(body: &str, state: &str, spanish: bool) -> String {
    let line = if body.contains("\r\n") { "\r\n" } else { "\n" };
    let state =
        crate::assistant_notes::kept_inside(state.replace("\r\n", "\n").trim()).replace('\n', line);
    if let Some((_, words)) = crate::closing::held(body, &STATE) {
        let head = body[..words.start].trim_end_matches(['\n', '\r']);
        let rest = &body[words.end..];
        let tail = if rest.is_empty() { "" } else { line };
        return format!("{head}{line}{line}{state}{line}{tail}{rest}");
    }
    let heading = STATE[usize::from(spoken_in(body).unwrap_or(spanish))];
    let before = crate::closing::held(body, &crate::task_docs::NOTES)
        .or_else(|| crate::closing::held(body, &crate::assistant_notes::ASSISTANT_NOTES))
        .map(|(head, _)| head.start);
    match before {
        Some(at) => {
            let top = body[..at].trim_end_matches(['\n', '\r']);
            format!(
                "{top}{line}{line}{heading}{line}{line}{state}{line}{line}{}",
                &body[at..]
            )
        }
        None => {
            let top = body.trim_end_matches(['\n', '\r']);
            format!("{top}{line}{line}{heading}{line}{line}{state}{line}")
        }
    }
}

pub(crate) fn paged(task: &mut Task, d: &Paged, at: Timestamp, by: &DeviceId) {
    let into = named(&d.section);
    match &d.change {
        PageChange::Removed if into => unstated(task),
        PageChange::Renamed { from } if named(from) && !into => unstated(task),
        PageChange::Added | PageChange::Written | PageChange::Renamed { .. } if into => {
            task.stated_at = Some(at);
            task.stated_by = Some(by.clone());
        }
        _ => {}
    }
}

fn unstated(task: &mut Task) {
    task.stated_at = None;
    task.stated_by = None;
}

pub(crate) fn steps_moved(op: &Op) -> Option<TaskId> {
    match op {
        Op::StepAdd { id, .. }
        | Op::StepDone { id, .. }
        | Op::StepUndone { id, .. }
        | Op::StepSaid { id, .. }
        | Op::StepUnsaid { id, .. }
        | Op::StepText { id, .. }
        | Op::StepRemove { id, .. } => Some(*id),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Since {
    pub steps: bool,
    pub notes: usize,
}

impl Since {
    pub fn old(self) -> bool {
        self.steps || self.notes > 0
    }
}

pub fn since(task: &Task) -> Option<Since> {
    let at = task.stated_at?;
    let alongside = |one: &LogEntry| {
        one.by.is_some()
            && one.by == task.stated_by
            && one.at.duration_since(at).as_secs() <= WRITTEN_ALONGSIDE_SECONDS
    };
    Some(Since {
        steps: task.steps_moved_at.is_some_and(|moved| moved > at),
        notes: task
            .journal()
            .filter(|one| one.at > at && !alongside(one))
            .count(),
    })
}

#[cfg(test)]
#[path = "task_state_test.rs"]
mod tests;
