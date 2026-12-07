use std::collections::BTreeMap;

use tisty_core::model::{Record, RecordKind, Step, Task};
use ulid::Ulid;

// Ids made in the same instant differ at their end, since the generator counts up from there.
const TAIL_AT_LEAST: usize = 6;
const ID_LETTERS: usize = 26;

#[derive(Debug, Clone, Copy)]
pub(super) enum Held<'a> {
    Step(&'a Step),
    Record(&'a Record),
}

pub(super) struct Refs {
    named: BTreeMap<Ulid, String>,
}

fn kind_word(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Pr => "pr",
        RecordKind::Issue => "issue",
        RecordKind::Pending => "pending",
    }
}

fn tail(id: Ulid, letters: usize) -> String {
    let written = id.to_string().to_ascii_lowercase();
    written[ID_LETTERS - letters..].to_string()
}

impl Refs {
    pub(super) fn of(task: &Task) -> Self {
        let all: Vec<(Ulid, &'static str)> = task
            .steps
            .iter()
            .map(|one| (one.id, "s"))
            .chain(task.records.iter().map(|one| (one.id, kind_word(one.kind))))
            .collect();
        let unique_at = |id: Ulid| {
            (TAIL_AT_LEAST..=ID_LETTERS)
                .find(|letters| {
                    all.iter().all(|(other, _)| {
                        *other == id || tail(*other, *letters) != tail(id, *letters)
                    })
                })
                .unwrap_or(ID_LETTERS)
        };
        let named = all
            .iter()
            .map(|(id, word)| (*id, format!("{word}-{}", tail(*id, unique_at(*id)))))
            .collect();
        Self { named }
    }

    pub(super) fn of_id(&self, id: Ulid) -> String {
        self.named.get(&id).cloned().unwrap_or_default()
    }

    pub(super) fn find<'a>(&self, task: &'a Task, said: &str) -> Option<Held<'a>> {
        let said = said.trim().to_ascii_lowercase();
        let (id, _) = self.named.iter().find(|(_, one)| **one == said)?;
        task.step(*id)
            .map(Held::Step)
            .or_else(|| task.record(*id).map(Held::Record))
    }

    pub(super) fn step<'a>(&self, task: &'a Task, said: &str) -> Option<&'a Step> {
        match self.find(task, said)? {
            Held::Step(one) => Some(one),
            Held::Record(_) => None,
        }
    }
}

#[cfg(test)]
#[path = "layer_refs_test.rs"]
mod tests;
