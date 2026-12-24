use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::agent::from_a_plugin;
use crate::event::{DeviceId, Event};
use crate::{Op, Paths, Pen, State, Store, Task, TaskId, sourced};

const OFFERED: &str = "offered";

fn now() -> u64 {
    jiff::Timestamp::now()
        .as_millisecond()
        .try_into()
        .unwrap_or_default()
}

fn offered(aside: &Path) -> Option<u64> {
    let said = std::fs::read_to_string(aside.join(OFFERED)).ok()?;
    said.trim().parse().ok()
}

/// What this computer holds may leave it from now on: every task there is counts as seen elsewhere. Said again once it
/// ends, for what was written meanwhile, however it ends.
#[must_use]
pub struct Offering<'a> {
    aside: Option<&'a Path>,
    seen: Option<(&'a Path, String)>,
}

impl<'a> Offering<'a> {
    pub fn begins(aside: Option<&'a Path>) -> Self {
        let it = Self { aside, seen: None };
        it.said(0);
        it
    }

    /// The same for a round, which comes every few minutes: it writes only when what is kept would leave a task out.
    /// `seen` is the store's fingerprint from before `told` was read, so a line that came later shows at the end.
    pub fn of_a_round(
        aside: Option<&'a Path>,
        store: &'a Path,
        seen: String,
        told: &State,
    ) -> Self {
        let newest = newest_of_a_plugin(told);
        let kept = aside.and_then(offered).is_some_and(|until| newest <= until);
        let it = Self {
            aside,
            seen: Some((store, seen)),
        };
        if !kept {
            it.said(newest);
        }
        it
    }

    // A clock set back never makes what already left look new, and with nothing written nothing is known to have stayed.
    fn said(&self, newest: u64) {
        let Some(aside) = self.aside else {
            return;
        };
        let at = aside.join(OFFERED);
        let until = now().max(newest).max(offered(aside).unwrap_or_default());
        let kept = std::fs::create_dir_all(aside).is_ok()
            && crate::store::write_atomic(&at, until.to_string().as_bytes()).is_ok();
        if !kept {
            let _ = std::fs::remove_file(&at);
        }
    }
}

impl Drop for Offering<'_> {
    fn drop(&mut self) {
        let as_it_was = self.seen.as_ref().is_some_and(|(store, seen)| {
            !seen.is_empty() && crate::cache::fingerprint(store) == *seen
        });
        if !as_it_was {
            self.said(0);
        }
    }
}

// Whatever its page, since a later Tisty may read as one what this one does not.
fn newest_of_a_plugin(state: &State) -> u64 {
    let of_a_plugin = |task: &&Task| task.created_via.as_deref().is_some_and(from_a_plugin);
    let all = state.tasks.values().filter(of_a_plugin);
    all.map(|task| task.id.timestamp_ms())
        .max()
        .unwrap_or_default()
}

fn of_one_page(state: &State) -> impl Iterator<Item = Vec<&Task>> {
    let mut pages: BTreeMap<(&str, String), Vec<&Task>> = BTreeMap::new();
    for task in state.tasks.values() {
        let via = task.created_via.as_deref().filter(|via| from_a_plugin(via));
        if let (Some(via), Some(page)) = (via, task.source.as_deref().and_then(sourced::page)) {
            pages
                .entry((via, sourced::one(&page)))
                .or_default()
                .push(task);
        }
    }
    pages.into_values().filter(|all| all.len() > 1)
}

// The other has to stand here already, made by the same plugin on another computer.
fn repeats(state: &State) -> Vec<(&Task, Vec<&Task>)> {
    let mut all = Vec::new();
    for page in of_one_page(state) {
        for one in page.iter().copied().filter(|one| one.is_open()) {
            let others: Vec<&Task> = page
                .iter()
                .copied()
                .filter(|other| other.created_by != one.created_by && !other.folded())
                .collect();
            if !others.is_empty() {
                all.push((one, others));
            }
        }
    }
    all
}

/// The tasks a plugin made here that another computer made too, and that are known never to have left this one: `there`
/// says whether the place being synced holds one. With any doubt, none.
pub fn never_left(
    state: &State,
    aside: Option<&Path>,
    there: impl Fn(&DeviceId, TaskId) -> bool,
) -> Vec<TaskId> {
    let Some(until) = aside.and_then(offered) else {
        return Vec::new();
    };
    repeats(state)
        .into_iter()
        .map(|(task, _)| task)
        .filter(|task| task.id.timestamp_ms() > until)
        .filter(|task| {
            let by = task.created_by.as_ref();
            by.is_some_and(|by| !there(by, task.id))
        })
        .map(|task| task.id)
        .collect()
}

fn names(said: &str, id: &str) -> bool {
    said.to_ascii_lowercase().contains(id)
}

// Only the one write that made it says anything of it: a tick, a note or a link anywhere else is someone's.
fn untouched(events: &[Event], agent: &DeviceId, task: TaskId) -> bool {
    let made = events
        .iter()
        .find(|event| matches!(&event.op, Op::TaskAdd { id, .. } if *id == task));
    let Some(made) = made.filter(|made| made.device == *agent) else {
        return false;
    };
    let id = task.to_string().to_ascii_lowercase();
    events.iter().all(|event| {
        let with_it = event.sort_key() == made.sort_key()
            || (event.batch.is_some() && event.batch == made.batch);
        with_it || serde_json::to_string(event).is_ok_and(|said| !names(&said, &id))
    })
}

/// What a plugin said of a task as it made it, but for its place among the others and the spelling of its page.
fn made_saying(
    events: &[Event],
    task: TaskId,
) -> Option<(serde_json::Map<String, serde_json::Value>, BTreeSet<&str>)> {
    let made = events
        .iter()
        .find(|event| matches!(&event.op, Op::TaskAdd { id, .. } if *id == task))?;
    let Op::TaskAdd { d, .. } = &made.op else {
        return None;
    };
    let serde_json::Value::Object(mut said) = serde_json::to_value(d).ok()? else {
        return None;
    };
    said.remove("order");
    said.remove("source");
    let with_it = |event: &&Event| event.batch.is_some() && event.batch == made.batch;
    let mut steps = BTreeSet::new();
    for event in events.iter().filter(with_it) {
        match &event.op {
            Op::TaskAdd { id, .. } if *id == task => {}
            Op::StepAdd { id, d } if *id == task => {
                steps.insert(d.text.as_str());
            }
            _ => return None,
        }
    }
    Some((said, steps))
}

fn says_nothing_more(events: &[Event], task: TaskId, other: TaskId) -> bool {
    let (Some((mine, steps)), Some((theirs, others))) =
        (made_saying(events, task), made_saying(events, other))
    else {
        return false;
    };
    mine.iter()
        .all(|(name, said)| theirs.get(name) == Some(said))
        && steps.is_subset(&others)
}

fn in_no_document(docs: &Path, task: TaskId) -> bool {
    // A folder that cannot be read would tell no document, as one with none does.
    if std::fs::read_dir(docs).is_err_and(|why| why.kind() != std::io::ErrorKind::NotFound) {
        return false;
    }
    let id = task.to_string().to_ascii_lowercase();
    crate::docs::all(docs)
        .iter()
        .all(|one| crate::docs::read(docs, &one.id).is_ok_and(|body| !names(&body, &id)))
}

/// Lets go of those of `tasks` that `agent`, this computer's own, made for a plugin, that nobody touched since and that say
/// nothing the other does not. It stood nowhere else, so it is deleted: a dropped one would read, here and to the
/// assistants, as a thing the person decided not to do.
pub fn let_go(
    paths: &Paths,
    device: &DeviceId,
    agent: &DeviceId,
    tasks: &[TaskId],
) -> crate::Result<Vec<TaskId>> {
    let docs = paths.docs();
    let mut gone = Vec::new();
    // A plugin and an assistant write as the agent, and look again with this held: neither lands on one that has gone.
    let Some(_alone) = crate::store::alone(&paths.store().join(&agent.0)) else {
        return Ok(gone);
    };
    for task in tasks
        .iter()
        .copied()
        .filter(|task| in_no_document(&docs, *task))
    {
        let written = written_unless(paths, device, task, |events| {
            let state = State::replay(events);
            let twice = repeats(&state).into_iter().any(|(one, others)| {
                one.id == task
                    && others
                        .iter()
                        .any(|other| says_nothing_more(events, task, other.id))
            });
            !(twice && untouched(events, agent, task))
        });
        match written {
            Ok(true) => gone.push(task),
            Ok(false) => {}
            // The window has to hear of those that went already, so what is left stays beside the other.
            Err(why) if !gone.is_empty() => {
                crate::witness::warn(
                    crate::witness::channel::SYNC,
                    "a task made twice could not be let go, so both stay",
                    &[("why", crate::witness::Fact::Why(why.to_string()))],
                );
                break;
            }
            Err(why) => return Err(why),
        }
    }
    Ok(gone)
}

fn written_unless(
    paths: &Paths,
    device: &DeviceId,
    task: TaskId,
    stays: impl FnOnce(&[Event]) -> bool,
) -> crate::Result<bool> {
    let mut store = Store::open(paths.store(), device.clone())?
        .signing_with(crate::signing::mine(paths, device));
    let written = store.write_unless(vec![Op::TaskDelete { id: task }], stays)?;
    Ok(written.is_some())
}

#[cfg(test)]
#[path = "repeated_test.rs"]
mod tests;
