use serde::Serialize;
use serde_json::Value;
use tisty_core::api::documents::out_of_sight::masked;
use tisty_core::api::mcp::agent::{client_named, from_a_plugin};
use tisty_core::api::sharing::secrets_out::all_cut;
use tisty_core::event::DeviceId;
use tisty_core::model::{LogEntry, LogId, Record, RecordKind, RecordStage, Task, TaskId};
use tisty_core::state::State;
use tisty_plugin::bridge::{Method, Target, reaches};
use tisty_plugin::record::Installed;

use crate::plugin_bridge::{Body, Refused, cut_at, json, list_of, task_reached, text_arg};

const PERMISSION: &str = "tasks.journal";
const NOTES_AT_ONCE: usize = 50;
const LONGEST_NOTE: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Author {
    Person,
    Agent,
    Plugin,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct Written {
    at: String,
    by: Author,
    client: Option<String>,
    step: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct RecordCard {
    id: String,
    kind: RecordKind,
    stage: RecordStage,
    title: String,
    url: Option<String>,
    repo: Option<String>,
    branch: Option<String>,
    commit: Option<String>,
    why: Option<String>,
    #[serde(flatten)]
    written: Written,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct NoteCard {
    id: String,
    body: Body,
    replaced_by: Option<String>,
    #[serde(flatten)]
    written: Written,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct Page<Card> {
    items: Vec<Card>,
    next: Option<String>,
}

pub fn answered(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    let task = task_of(state, record, args)?;
    match method {
        Method::TasksListRecords => {
            let cards = task.records.iter().map(|one| record_card(state, one));
            json(&Page::<RecordCard> {
                items: cards.collect(),
                next: None,
            })
        }
        Method::TasksListNotes => json(&notes(state, task, text_arg(args, "after")?)?),
        _ => Err(Refused::Unknown),
    }
}

fn task_of<'a>(state: &'a State, record: &Installed, args: &Value) -> Result<&'a Task, Refused> {
    let task = task_read(state, record, args, "task")?;
    let list = list_of(task);
    let list = list.as_deref();
    match reaches(record, PERMISSION, Target::Task { list }) {
        true => Ok(task),
        false => Err(Refused::Denied),
    }
}

pub fn task_read<'a>(
    state: &'a State,
    record: &Installed,
    args: &Value,
    key: &str,
) -> Result<&'a Task, Refused> {
    let id: TaskId = text_arg(args, key)?
        .ok_or(Refused::Invalid)?
        .parse()
        .map_err(|_| Refused::Invalid)?;
    state
        .tasks
        .get(&id)
        .filter(|task| !task.folded() && task_reached(record, task))
        .ok_or(Refused::Denied)
}

fn notes(state: &State, task: &Task, after: Option<&str>) -> Result<Page<NoteCard>, Refused> {
    let kept: Vec<&LogEntry> = task.journal().collect();
    let upto = match after {
        None => kept.len(),
        Some(said) => {
            let id: LogId = said.parse().map_err(|_| Refused::Invalid)?;
            let at = kept.iter().position(|one| one.id == id);
            at.ok_or(Refused::Invalid)?
        }
    };
    let from = upto.saturating_sub(NOTES_AT_ONCE);
    let page = &kept[from..upto];
    Ok(Page {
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

fn note_card(state: &State, task: &Task, note: &LogEntry) -> NoteCard {
    let replaced_by = task.log.iter().rfind(|one| one.replaces == Some(note.id));
    NoteCard {
        id: note.id.to_string(),
        body: cut_at(told(state, &note.body), LONGEST_NOTE),
        replaced_by: replaced_by.map(|one| one.id.to_string()),
        written: Written {
            at: note.at.to_string(),
            by: author(state, note.by.as_ref(), note.via.as_deref()),
            client: client(state, note.by.as_ref(), note.via.as_deref()),
            step: note.step.map(|step| step.to_string()),
        },
    }
}

fn record_card(state: &State, one: &Record) -> RecordCard {
    let said = |text: &Option<String>| text.as_deref().map(|text| told(state, text));
    RecordCard {
        id: one.id.to_string(),
        kind: one.kind,
        stage: one.stage,
        title: told(state, &one.title),
        url: said(&one.url),
        repo: said(&one.repo),
        branch: said(&one.branch),
        commit: one.commit.clone(),
        why: said(&one.why),
        written: Written {
            at: one.at.to_string(),
            by: author(state, Some(&one.by), one.via.as_deref()),
            client: client(state, Some(&one.by), one.via.as_deref()),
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
        Author::Agent => Some(client_named(via)),
        Author::Plugin => via.split_once(':').map(|(_, id)| id.to_string()),
    }
}

#[cfg(test)]
#[path = "plugin_journal_test.rs"]
mod tests;
