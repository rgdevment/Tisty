use std::collections::BTreeMap;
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
}

impl<'a> Offering<'a> {
    pub fn begins(aside: Option<&'a Path>) -> Self {
        let it = Self { aside };
        it.said();
        it
    }

    // A clock set back never makes what already left look new, and with nothing written nothing is known to have stayed.
    fn said(&self) {
        let Some(aside) = self.aside else {
            return;
        };
        let at = aside.join(OFFERED);
        let until = now().max(offered(aside).unwrap_or_default());
        let kept = std::fs::create_dir_all(aside).is_ok()
            && crate::store::write_atomic(&at, until.to_string().as_bytes()).is_ok();
        if !kept {
            let _ = std::fs::remove_file(&at);
        }
    }
}

impl Drop for Offering<'_> {
    fn drop(&mut self) {
        self.said();
    }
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
fn repeats(state: &State) -> Vec<&Task> {
    of_one_page(state)
        .flat_map(|all| {
            let twice = |one: &Task| {
                all.iter()
                    .any(|other| other.created_by != one.created_by && !other.folded())
            };
            all.iter()
                .copied()
                .filter(|one| one.is_open() && twice(one))
                .collect::<Vec<_>>()
        })
        .collect()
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

/// Lets go of those of `tasks` that `agent`, this computer's own, made for a plugin and that nobody touched since. What it
/// lets go of stood nowhere else and said nothing the other does not, so it is deleted: a dropped one would read, here and
/// to the assistants, as a thing the person decided not to do.
pub fn let_go(
    paths: &Paths,
    device: &DeviceId,
    agent: &DeviceId,
    tasks: &[TaskId],
) -> crate::Result<Vec<TaskId>> {
    let docs = paths.docs();
    let mut gone = Vec::new();
    for task in tasks
        .iter()
        .copied()
        .filter(|task| in_no_document(&docs, *task))
    {
        let mut store = Store::open(paths.store(), device.clone())?
            .signing_with(crate::signing::mine(paths, device));
        let written = store.write_unless(vec![Op::TaskDelete { id: task }], |events| {
            let state = State::replay(events);
            let still = repeats(&state).iter().any(|one| one.id == task);
            !(still && untouched(events, agent, task))
        })?;
        if written.is_some() {
            gone.push(task);
        }
    }
    Ok(gone)
}

#[cfg(test)]
#[path = "repeated_test.rs"]
mod tests;
