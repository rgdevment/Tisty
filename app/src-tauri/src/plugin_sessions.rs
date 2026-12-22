use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::Serialize;
use serde_json::Value;
use tisty_core::api::tasks::seats::Standing;
use tisty_core::model::{Task, TaskId};
use tisty_core::state::State;
use tisty_plugin::calls::tasks::Author;
use tisty_plugin::record::Installed;

use crate::plugin_bridge::{Refused, text_arg};
use crate::plugin_journal::{author, client, task_read};

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Lead {
    at: String,
    open: bool,
    leading: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    client: Option<String>,
    first_at: String,
    last_at: String,
    notes: usize,
    records: usize,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Sessions {
    items: Vec<Client>,
    next: Option<String>,
    lead: Option<Lead>,
}

struct Wrote {
    first: Timestamp,
    last: Timestamp,
    notes: usize,
    records: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Asked {
    task: TaskId,
    clients: Vec<Client>,
}

pub fn asked(state: &State, record: &Installed, args: &Value) -> Result<Asked, Refused> {
    let id: TaskId = text_arg(args, "task")?
        .ok_or(Refused::Invalid)?
        .parse()
        .map_err(|_| Refused::Invalid)?;
    let task = task_read(state, record, id)?;
    Ok(Asked {
        task: task.id,
        clients: clients(state, task),
    })
}

impl Asked {
    pub fn task(&self) -> String {
        self.task.to_string()
    }
}

pub fn told(asked: Asked, standing: Option<Standing>) -> Sessions {
    Sessions {
        lead: standing.map(|one| Lead {
            at: one.at.to_string(),
            open: one.open,
            leading: one.leading,
        }),
        items: asked.clients,
        next: None,
    }
}

fn clients(state: &State, task: &Task) -> Vec<Client> {
    let notes = task
        .journal()
        .map(|one| (one.at, one.by.as_ref(), one.via.as_deref(), 1, 0));
    let records = task
        .records
        .iter()
        .map(|one| (one.at, Some(&one.by), one.via.as_deref(), 0, 1));
    let mut all: BTreeMap<Option<String>, Wrote> = BTreeMap::new();
    for (at, by, via, notes, records) in notes.chain(records) {
        if author(state, by, via) != Author::Agent {
            continue;
        }
        let one = all.entry(client(state, by, via)).or_insert(Wrote {
            first: at,
            last: at,
            notes: 0,
            records: 0,
        });
        one.first = one.first.min(at);
        one.last = one.last.max(at);
        one.notes += notes;
        one.records += records;
    }
    all.into_iter()
        .map(|(client, one)| Client {
            client,
            first_at: one.first.to_string(),
            last_at: one.last.to_string(),
            notes: one.notes,
            records: one.records,
        })
        .collect()
}

#[cfg(test)]
#[path = "plugin_sessions_test.rs"]
mod tests;
