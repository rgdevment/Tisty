use serde_json::Value;
use tisty_core::api::documents::out_of_sight::masked;
use tisty_core::api::mcp::agent::{client_named, from_a_plugin};
use tisty_core::api::sharing::secrets_out::all_cut;
use tisty_core::event::DeviceId;
use tisty_core::model::{LogEntry, Record, RecordKind, RecordStage, Task, TaskId};
use tisty_core::state::State;
use tisty_plugin::bridge::{Method, Target, holds, reaches};
use tisty_plugin::calls::tasks::journal::{LONGEST_NOTE_SHOWN, NOTES_AT_ONCE};
use tisty_plugin::calls::tasks::{
    self, Author, Hand, TaskNote, TaskRecord, TasksListNotes, TasksListRecords,
};
use tisty_plugin::calls::{Fault, Id, Listed};
use tisty_plugin::record::Installed;

use crate::plugin_bridge::{Refused, cut_at, json, lacks, list_of, task_reached};

const PERMISSION: &str = "tasks.journal";
const READ: &str = "tasks.read";
pub fn answered(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Value, Fault> {
    match method {
        Method::TasksListRecords => {
            let TasksListRecords { task } = tisty_plugin::calls::read(args)?;
            let task = task_of(state, record, task)?;
            let cards = task.records.iter().map(|one| record_card(state, one));
            Ok(json(&Listed::whole(cards.collect()))?)
        }
        Method::TasksListNotes => {
            let TasksListNotes { task, after } = tisty_plugin::calls::read(args)?;
            let task = task_of(state, record, task)?;
            Ok(json(&notes(state, task, after.0)?)?)
        }
        _ => Err(Refused::Unknown.into()),
    }
}

fn task_of<'a>(state: &'a State, record: &Installed, id: Id) -> Result<&'a Task, Refused> {
    let task = task_read(state, record, id.0)?;
    let list = list_of(task);
    let list = list.as_deref();
    match reaches(record, PERMISSION, Target::Task { list }) {
        true => Ok(task),
        false => Err(Refused::Missing),
    }
}

pub fn task_read<'a>(
    state: &'a State,
    record: &Installed,
    id: TaskId,
) -> Result<&'a Task, Refused> {
    if !holds(record, READ) {
        return Err(lacks::of(record, READ));
    }
    state
        .tasks
        .get(&id)
        .filter(|task| !task.folded() && task_reached(record, task))
        .ok_or(Refused::Missing)
}

fn notes(state: &State, task: &Task, after: Option<Id>) -> Result<Listed<TaskNote>, Fault> {
    let kept: Vec<&LogEntry> = task.journal().collect();
    let upto = match after {
        None => kept.len(),
        Some(after) => kept
            .iter()
            .position(|one| one.id == after.0)
            .ok_or_else(|| Fault::invalid("after"))?,
    };
    let from = upto.saturating_sub(NOTES_AT_ONCE);
    let page = &kept[from..upto];
    Ok(Listed {
        items: page
            .iter()
            .rev()
            .map(|one| note_card(state, task, one))
            .collect(),
        next: page
            .first()
            .filter(|_| from > 0)
            .map(|one| one.id.to_string()),
    })
}

fn note_card(state: &State, task: &Task, note: &LogEntry) -> TaskNote {
    let replaced_by = task.log.iter().rfind(|one| one.replaces == Some(note.id));
    TaskNote {
        id: note.id.to_string(),
        body: cut_at(told(state, &note.body), LONGEST_NOTE_SHOWN),
        replaced_by: replaced_by.map(|one| one.id.to_string()),
        hand: Hand {
            at: note.at.to_string(),
            by: author(state, note.by.as_ref(), note.via.as_deref()),
            via: client(state, note.by.as_ref(), note.via.as_deref()),
            step: note.step.map(|step| step.to_string()),
        },
    }
}

fn record_card(state: &State, one: &Record) -> TaskRecord {
    let said = |text: &Option<String>| text.as_deref().map(|text| told(state, text));
    TaskRecord {
        id: one.id.to_string(),
        kind: match one.kind {
            RecordKind::Pr => tasks::RecordKind::Pr,
            RecordKind::Issue => tasks::RecordKind::Issue,
            RecordKind::Pending => tasks::RecordKind::Pending,
        },
        stage: match one.stage {
            RecordStage::Open => tasks::RecordStage::Open,
            RecordStage::Failed => tasks::RecordStage::Failed,
            RecordStage::Fixed => tasks::RecordStage::Fixed,
            RecordStage::Merged => tasks::RecordStage::Merged,
            RecordStage::Solved => tasks::RecordStage::Solved,
            RecordStage::Discarded => tasks::RecordStage::Discarded,
        },
        title: told(state, &one.title),
        url: said(&one.url),
        repo: said(&one.repo),
        branch: said(&one.branch),
        commit: one.commit.clone(),
        why: said(&one.why),
        hand: Hand {
            at: one.at.to_string(),
            by: author(state, Some(&one.by), one.via.as_deref()),
            via: client(state, Some(&one.by), one.via.as_deref()),
            step: one.step.map(|step| step.to_string()),
        },
    }
}

fn told(state: &State, text: &str) -> String {
    let text = all_cut(text).text;
    masked(state, &text).unwrap_or(text)
}

pub fn author(state: &State, by: Option<&DeviceId>, via: Option<&str>) -> Author {
    match by.is_some_and(|one| state.assistants.contains(one)) {
        false => Author::Person,
        true if via.is_some_and(from_a_plugin) => Author::Plugin,
        true => Author::Agent,
    }
}

pub fn client(state: &State, by: Option<&DeviceId>, via: Option<&str>) -> Option<String> {
    let via = via?;
    match author(state, by, Some(via)) {
        Author::Person => None,
        Author::Agent | Author::Plugin => Some(hand_named(via)),
    }
}

pub(crate) fn hand_named(via: &str) -> String {
    match via.split_once(':') {
        Some((_, id)) if from_a_plugin(via) => id.to_owned(),
        _ => client_named(via),
    }
}

#[cfg(test)]
#[path = "plugin_journal_test.rs"]
mod tests;
