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

impl Refs {
    pub(super) fn of(task: &Task) -> Self {
        Self::with(task, None)
    }

    /// As they will read once `fresh`, a record not written yet, is on the task.
    pub(super) fn with(task: &Task, fresh: Option<(Ulid, RecordKind)>) -> Self {
        let all: Vec<(Ulid, String, &'static str)> = task
            .steps
            .iter()
            .map(|one| (one.id, "s"))
            .chain(task.records.iter().map(|one| (one.id, kind_word(one.kind))))
            .chain(fresh.map(|(id, kind)| (id, kind_word(kind))))
            .map(|(id, word)| (id, id.to_string().to_ascii_lowercase(), word))
            .collect();
        let tail = |written: &str, letters: usize| written[ID_LETTERS - letters..].to_string();
        let unique_at = |id: Ulid, written: &str| {
            (TAIL_AT_LEAST..=ID_LETTERS)
                .find(|letters| {
                    all.iter().all(|(other, theirs, _)| {
                        *other == id
                            || theirs[ID_LETTERS - letters..] != written[ID_LETTERS - letters..]
                    })
                })
                .unwrap_or(ID_LETTERS)
        };
        let named = all
            .iter()
            .map(|(id, written, word)| {
                (
                    *id,
                    format!("{word}-{}", tail(written, unique_at(*id, written))),
                )
            })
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

/// Steps that read alike are told apart only by their `ref`, so a guess at one is never made.
pub(super) fn same_words<'a>(task: &'a Task, said: &str) -> Result<Option<&'a Step>, String> {
    let sought = tisty_core::text::folded(said.trim());
    let alike: Vec<&Step> = task
        .steps
        .iter()
        .filter(|step| tisty_core::text::folded(step.text.trim()) == sought)
        .collect();
    match alike.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        many => {
            let refs = Refs::of(task);
            let named: Vec<String> = many
                .iter()
                .map(|step| format!("{} ({})", refs.of_id(step.id), where_it_stands(step)))
                .collect();
            Err(format!(
                "{} steps of {:?} read {said:?}: {}. Name the one you mean by its `ref`.",
                many.len(),
                task.title,
                named.join(", ")
            ))
        }
    }
}

fn where_it_stands(step: &Step) -> &'static str {
    match (step.dropped.is_some(), step.done, step.said) {
        (true, _, _) => "discarded",
        (_, true, _) => "ticked",
        (_, _, true) => "said done",
        _ => "open",
    }
}

#[cfg(test)]
#[path = "layer_refs_test.rs"]
mod tests;
