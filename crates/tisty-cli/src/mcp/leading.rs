use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use tisty_core::Paths;
use tisty_core::model::TaskId;
use tisty_core::seats::{self, Lead, Seat};
use tisty_platform::{Current, Processes};

use super::Refused;

static SEAT: OnceLock<Option<Seat>> = OnceLock::new();
static PARENT: OnceLock<Option<u32>> = OnceLock::new();
static READ: Mutex<BTreeMap<TaskId, jiff::Timestamp>> = Mutex::new(BTreeMap::new());
static STOPPED: Mutex<BTreeMap<TaskId, jiff::Timestamp>> = Mutex::new(BTreeMap::new());

pub(super) fn seated(paths: &Paths) {
    seats::sweep(paths.cache(), std::time::SystemTime::now());
    tisty_core::store::forget_old_tails(paths, std::time::SystemTime::now());
    let _ = SEAT.set(Seat::take(paths.cache()));
    let _ = PARENT.set(Current.parent_id());
}

fn parent() -> Option<u32> {
    PARENT.get().copied().flatten()
}

// The one place that says who is writing, so a session named by the hooks can take its place.
fn writer() -> Option<&'static str> {
    SEAT.get()?.as_ref().map(Seat::id)
}

pub(super) fn read(task: TaskId) {
    if let Ok(mut read) = READ.lock() {
        read.insert(task, jiff::Timestamp::now());
    }
}

fn at(kept: &Mutex<BTreeMap<TaskId, jiff::Timestamp>>, task: TaskId) -> Option<jiff::Timestamp> {
    kept.lock().ok().and_then(|kept| kept.get(&task).copied())
}

// Agents read a task before writing anyway, so only a read after being stopped takes it over.
fn taken_over(task: TaskId, lead: jiff::Timestamp) -> bool {
    let (Some(stopped), Some(read)) = (at(&STOPPED, task), at(&READ, task)) else {
        return false;
    };
    stopped > lead && read > stopped
}

pub(super) fn may_state(paths: &Paths, task: TaskId, title: &str) -> Result<(), Refused> {
    let Some(me) = writer() else {
        return Ok(());
    };
    let Some(lead) = seats::lead_of(paths.cache(), &task.to_string()) else {
        return Ok(());
    };
    // A client that opens a second connection for the same session starts it from the same process.
    let same_session = lead.seat == me || lead.parent.is_some_and(|one| Some(one) == parent());
    if same_session || taken_over(task, lead.at) || !seats::open(paths.cache(), &lead.seat) {
        return Ok(());
    }
    if let Ok(mut stopped) = STOPPED.lock() {
        stopped.insert(task, jiff::Timestamp::now());
    }
    Err(Refused::Tool(format!(
        "another session on this computer leads {title:?}: it wrote its state {} and is still \
         open, so nothing was ticked or written. If it gave you a step, leave a `task_note` with \
         `step` instead; ticks, the state and saying it done are the lead's. If you took this \
         task over, `workspace_read` it now and write the state with what it says.",
        ago(lead.at, jiff::Timestamp::now()),
    )))
}

/// Saying a task done or not done is the lead's, as its state is; a task not found is told later.
pub(super) fn may_resolve(paths: &Paths, args: &serde_json::Value) -> Result<(), Refused> {
    let Some(said) = super::asked::text(args, "task") else {
        return Ok(());
    };
    let (state, _) = super::opened(paths)?;
    match super::chores::reaching(&state, &said) {
        Ok((id, task)) => may_state(paths, id, &task.title),
        Err(_) => Ok(()),
    }
}

pub(super) fn stated(paths: &Paths, task: TaskId) {
    if let Some(me) = writer() {
        let lead = Lead {
            seat: me.to_string(),
            parent: parent(),
            at: jiff::Timestamp::now(),
        };
        seats::led(paths.cache(), &task.to_string(), &lead);
    }
}

pub(super) fn handed(paths: &Paths, task: TaskId, lead: bool) -> Result<String, Refused> {
    let Some(me) = writer() else {
        return Err(Refused::Tool(
            "this connection has no session of its own on this computer, so there is no lead to \
             take or let go; nothing changed."
                .into(),
        ));
    };
    let held = seats::lead_of(paths.cache(), &task.to_string()).is_some_and(|one| one.seat == me);
    let changed = match lead {
        true if held => false,
        true => {
            stated(paths, task);
            true
        }
        false => seats::let_go(paths.cache(), &task.to_string(), me),
    };
    if changed {
        let (_, mut store) = super::opened(paths)?;
        store
            .append(super::tending::lead_noted(task, lead))
            .map_err(super::hitch)?;
    }
    Ok(match (lead, changed) {
        (true, true) => "this session leads it now".into(),
        (true, false) => "this session already led it".into(),
        (false, true) => "this session let go of it".into(),
        (false, false) => "this session was not leading it".into(),
    })
}

pub(super) fn ago(at: jiff::Timestamp, now: jiff::Timestamp) -> String {
    let minutes = (now.as_second() - at.as_second()).max(0) / 60;
    match minutes {
        0 => "less than a minute ago".to_string(),
        1 => "1 minute ago".to_string(),
        2..60 => format!("{minutes} minutes ago"),
        60..120 => "1 hour ago".to_string(),
        120..1440 => format!("{} hours ago", minutes / 60),
        1440..2880 => "1 day ago".to_string(),
        _ => format!("{} days ago", minutes / 1440),
    }
}

#[cfg(test)]
#[path = "leading_test.rs"]
mod tests;
