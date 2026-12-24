use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, Seek, SeekFrom};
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
    round: Option<Round<'a>>,
}

struct Round<'a> {
    store: &'a Path,
    device: &'a str,
    // What the log says of who hosts whom: a computer that took up another history goes on with an assistant it still
    // calls another's, so this only tells whose clock a date came from.
    hosts: BTreeMap<DeviceId, DeviceId>,
}

impl<'a> Offering<'a> {
    pub fn begins(aside: Option<&'a Path>) -> Self {
        let it = Self { aside, round: None };
        it.said_if_needed();
        it
    }

    /// The same for a round, which comes every few minutes: it writes only when what is kept would leave a task out.
    pub fn of_a_round(
        aside: Option<&'a Path>,
        store: &'a Path,
        device: &'a str,
        state: &State,
    ) -> Self {
        let hosts = state.hosts.clone();
        let it = Self {
            aside,
            round: Some(Round {
                store,
                device,
                hosts,
            }),
        };
        it.said_if_needed();
        it
    }

    fn said_if_needed(&self) {
        let Some(aside) = self.aside else {
            return;
        };
        let left_out = match (&self.round, offered(aside)) {
            (Some(round), Some(until)) => round.left_out(until),
            _ => Some(0),
        };
        if let Some(newest) = left_out {
            said(aside, newest);
        }
    }
}

impl Round<'_> {
    // Listed each time, since an assistant may be made while the round runs. A person's folder holds no task of a plugin.
    fn left_out(&self, until: u64) -> Option<u64> {
        let Ok(folders) = std::fs::read_dir(self.store) else {
            return Some(0);
        };
        let mut newest = None;
        for folder in folders {
            let Ok(folder) = folder else {
                return newest.or(Some(0));
            };
            let who = DeviceId(folder.file_name().to_string_lossy().into_owned());
            let is_ours = |host: &DeviceId| host.0.eq_ignore_ascii_case(self.device);
            if is_ours(&who) || !folder.path().is_dir() {
                continue;
            }
            // Another computer's clock may run ahead, and a date of its own never moves what is kept past now.
            let dated_until = match self.hosts.get(&who).is_none_or(is_ours) {
                true => u64::MAX,
                false => now(),
            };
            newest = newest.max(left_out(&folder.path(), until, dated_until));
        }
        newest
    }
}

impl Drop for Offering<'_> {
    fn drop(&mut self) {
        self.said_if_needed();
    }
}

// A clock set back never makes what already left look new, and with nothing written nothing is known to have stayed.
fn said(aside: &Path, newest: u64) {
    let at = aside.join(OFFERED);
    let until = now().max(newest).max(offered(aside).unwrap_or_default());
    let kept = std::fs::create_dir_all(aside).is_ok()
        && crate::store::write_atomic(&at, until.to_string().as_bytes()).is_ok();
    if !kept {
        let _ = std::fs::remove_file(&at);
    }
}

// More than this since the last time it was said is cheaper to say again than to read every round.
const READ_BACK: u64 = 64 * 1024;

// The newest task of a plugin past `until`, or 0 where that could not be told: either way it has to be said again. Read
// from the log itself, since a cached state may lack a line that came as the window wrote its own.
fn left_out(folder: &Path, until: u64, dated_until: u64) -> Option<u64> {
    let segments = match crate::store::segments_in(folder) {
        Ok(segments) => segments,
        Err(crate::Error::Io(why)) if why.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => return Some(0),
    };
    let mut newest = None;
    let mut to_read = READ_BACK;
    for segment in segments.iter().rev() {
        let Ok((events, whole, read)) = tail_of(segment, to_read) else {
            return newest.or(Some(0));
        };
        for event in events.iter().rev() {
            // A line is stamped no earlier than the task it adds, nor than the line before it.
            let at = u64::try_from(event.timestamp.as_millisecond()).unwrap_or_default();
            if at <= until {
                return newest;
            }
            if let Op::TaskAdd { id, .. } = &event.op
                && event.via.as_deref().is_some_and(from_a_plugin)
                && id.timestamp_ms() > until
                && id.timestamp_ms() <= dated_until
            {
                newest = newest.max(Some(id.timestamp_ms()));
            }
        }
        if !whole {
            return newest.or(Some(0));
        }
        to_read = to_read.saturating_sub(read);
    }
    newest
}

fn tail_of(segment: &Path, at_most: u64) -> crate::Result<(Vec<Event>, bool, u64)> {
    let mut file = std::fs::File::open(segment)?;
    let long = file.seek(SeekFrom::End(0))?;
    let back = long.saturating_sub(at_most);
    let mut cut = Vec::new();
    if back > 0 {
        file.seek(SeekFrom::Start(back))?;
        std::io::BufReader::new(file).read_until(b'\n', &mut cut)?;
    }
    let from = back + cut.len() as u64;
    if back > 0 && from < long {
        let events = crate::store::read_tail(segment, from)?;
        if !events.is_empty() {
            return Ok((events, false, long - back));
        }
    }
    // A line longer than all that is read back takes the whole segment, or every round would say it again.
    Ok((crate::store::read_tail(segment, 0)?, true, long))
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
