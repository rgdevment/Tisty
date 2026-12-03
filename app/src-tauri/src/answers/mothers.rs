use std::sync::Mutex;

use tisty_core::State;
use tisty_core::model::{Kept, Status, TaskId};

use tisty_core::task_docs::owner;

use super::agents_homes::kept_of;
use super::parts::task_id;
use crate::{Answer, Refusal, Session, held};

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Mother {
    pub id: String,
    pub title: String,
    /// Another document that already goes with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holds: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WithTask {
    id: String,
    title: String,
    open: bool,
    waits: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mothered {
    #[serde(skip_serializing_if = "Option::is_none")]
    with_task: Option<WithTask>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    names_task: bool,
    /// Away because its task, or the task of the document it is a page of, is closed.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    gone_with_task: bool,
}

pub(crate) fn mothered(state: &State, kept: &Kept) -> Mothered {
    Mothered {
        with_task: with_task(state, kept),
        names_task: kept.translation_of.is_none() && state.names_its_mother(kept),
        gone_with_task: gone_with_task(state, kept),
    }
}

fn with_task(state: &State, kept: &Kept) -> Option<WithTask> {
    let (task, open) = state.its_mother(kept)?;
    Some(WithTask {
        id: task.id.to_string(),
        title: task.title.clone(),
        open,
        waits: state.waits_for_its_mother(kept),
    })
}

pub(crate) fn gone_with_task(state: &State, kept: &Kept) -> bool {
    let up = kept.page_of.and_then(|up| state.docs.get(&up));
    state.gone_with_its_mother(up.unwrap_or(kept))
}

fn anchor<'a>(state: &'a State, kept: &'a Kept) -> &'a Kept {
    kept.translation_of
        .and_then(|up| state.docs.get(&up))
        .unwrap_or(kept)
}

pub fn offered(state: &State, kept: &Kept) -> Vec<Mother> {
    if !state.names_its_mother(kept) {
        return Vec::new();
    }
    let own = anchor(state, kept);
    let mut held: std::collections::HashMap<TaskId, &Kept> = std::collections::HashMap::new();
    for other in state.docs.values() {
        if other.id == own.id || other.translation_of.is_some() {
            continue;
        }
        if let Some((mother, _)) = state.its_mother(other) {
            held.entry(owner(state, mother.id)).or_insert(other);
        }
    }
    let mut all: Vec<Mother> = state
        .tasks
        .values()
        .filter(|one| one.status == Status::Open && !one.folded() && one.part_of.is_none())
        .map(|one| Mother {
            id: one.id.to_string(),
            title: one.title.clone(),
            holds: held
                .get(&owner(state, one.id))
                .map(|other| other.title.clone().unwrap_or_else(|| other.file.clone())),
        })
        .collect();
    all.sort_by_key(|one| one.title.to_lowercase());
    all
}

pub fn going_with(state: &State, task: TaskId) -> Vec<String> {
    state
        .going_with(task)
        .into_iter()
        .map(|kept| kept.file.clone())
        .collect()
}

#[tauri::command(async)]
pub fn mothers_offered(
    session: tauri::State<'_, Mutex<Session>>,
    doc: String,
) -> Answer<Vec<Mother>> {
    let session = held(&session);
    let kept = kept_of(&session, &doc).ok_or_else(|| Refusal::of("noSuchDoc"))?;
    Ok(offered(&session.state, kept))
}

#[tauri::command(async)]
pub fn docs_with_task(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Vec<String>> {
    let id = task_id(&id)?;
    let session = held(&session);
    Ok(going_with(&session.state, id))
}

#[cfg(test)]
#[path = "mothers_test.rs"]
mod tests;
