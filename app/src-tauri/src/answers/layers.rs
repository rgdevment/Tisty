use std::sync::Mutex;

use serde::Serialize;
use tisty_core::State;
use tisty_core::model::{RecordKind, StepStage, Task, TaskId};

use crate::{Answer, Refusal, Session, held};

/// What the window draws of a step beside its line: the stage the core reads, its open records and its page.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StepLayer {
    pub id: String,
    pub stage: StepStage,
    pub prs: usize,
    pub issues: usize,
    pub pending: usize,
    pub notes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<StepPage>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StepPage {
    pub id: String,
    pub file: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Layers {
    pub steps: Vec<StepLayer>,
    /// What the person wrote under the page's closing heading, read only once the task is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed_with: Option<String>,
}

fn open_of(task: &Task, step: tisty_core::model::StepId, kind: RecordKind) -> usize {
    task.records
        .iter()
        .filter(|one| one.step == Some(step) && one.kind == kind && one.stage.open())
        .count()
}

pub fn layers_of(state: &State, id: TaskId) -> Option<Layers> {
    let task = state.tasks.get(&id)?;
    let steps = task
        .steps
        .iter()
        .map(|step| StepLayer {
            id: step.id.to_string(),
            stage: task.stage_of(step),
            prs: open_of(task, step.id, RecordKind::Pr),
            issues: open_of(task, step.id, RecordKind::Issue),
            pending: open_of(task, step.id, RecordKind::Pending),
            notes: task
                .journal()
                .filter(|entry| entry.step == Some(step.id))
                .count(),
            page: state.step_page(id, step.id).map(|page| StepPage {
                id: page.id.to_string(),
                file: page.file.clone(),
            }),
        })
        .collect();
    Some(Layers {
        steps,
        closed_with: None,
    })
}

#[tauri::command(async)]
pub fn task_layers(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Layers> {
    let id: TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    session.reload()?;
    let mut layers = layers_of(&session.state, id).ok_or_else(|| Refusal::of("notATaskId"))?;
    if session
        .state
        .tasks
        .get(&id)
        .is_some_and(|task| !task.is_open())
    {
        layers.closed_with = closed_with(&session.state, &session.paths.docs(), id);
    }
    Ok(layers)
}

fn closed_with(state: &State, docs: &std::path::Path, id: TaskId) -> Option<String> {
    let words = tisty_core::task_docs::of(state, tisty_core::task_docs::owner(state, id))?;
    let page = tisty_core::docs::read(docs, &words.file).ok()?;
    tisty_core::task_docs::closed_with(&page)
}

#[cfg(test)]
#[path = "layers_test.rs"]
mod tests;
