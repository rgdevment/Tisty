use tisty_core::{DeviceId, Paths, State, TaskId};

use super::brain::project::{last_moved, progress};
use super::jsonrpc::speaking_as;
use super::looking::named_task;
use super::pressing::{pressed, pressing, tallied};
use super::resuming::{
    Asked, Left, Since, agents_events_newest_first, left_off, moved_since, open_tasks_left,
    own_events_newest_first,
};
use super::{seen_by, when};

pub(crate) const SAID_AT_MOST: usize = 2_000;
const OPEN_TASKS_SHOWN: usize = 3;
const NOT_SEEN_HERE: &str = "Not visible here: commits another computer has not pushed, and \
                             what it wrote in Tisty since its last sync.";

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Ours {
    pub here: Vec<String>,
    pub project: Vec<String>,
    pub edited_here: Option<jiff::Timestamp>,
    pub git: Option<String>,
}

struct Lines<'a> {
    paths: &'a Paths,
    state: &'a State,
    here: Here<'a>,
    found: &'a [Left],
}

#[derive(Clone, Copy)]
struct Here<'a> {
    agent: &'a DeviceId,
    machine: Option<&'a DeviceId>,
    host: Option<&'a DeviceId>,
}

impl Here<'_> {
    fn is(&self, machine: &DeviceId) -> bool {
        self.machine == Some(machine) || self.host == Some(machine)
    }
}

// A door the person has not opened says nothing, as the MCP lets nothing through it.
pub(crate) fn opening(paths: &Paths, client: &str, ours: &Ours) -> Option<String> {
    speaking_as(client);
    let agent = registered(paths)?;
    let (state, agent) = seen_by(paths, agent).ok().flatten()?;
    let machine = configured(paths, "device_id");
    let here_now = Here {
        agent: &agent,
        machine: machine.as_ref(),
        host: state.hosts.get(&agent),
    };
    let today = jiff::ZonedDateTime::now().date();
    let mut lines = vec![
        "Tisty holds the person's tasks and documents; you reach them through its MCP tools."
            .to_string(),
    ];
    lines.extend(ours.git.clone());

    let here = still_open(&state, &ours.here, &[]);
    let project = still_open(&state, &ours.project, &here);
    let shown = [here.as_slice(), project.as_slice()].concat();
    let found = open_tasks_left(
        &state,
        agents_events_newest_first(paths, &state).iter(),
        OPEN_TASKS_SHOWN + shown.len(),
    );
    let told = Lines {
        paths,
        state: &state,
        here: here_now,
        found: &found,
    };
    if !here.is_empty() {
        lines.push("The task last written from this session or this folder:".to_string());
        lines.extend(here.iter().filter_map(|id| told.task(id, ours.edited_here)));
    }
    if !project.is_empty() {
        lines.push("Also open in this project, from another folder:".to_string());
        lines.extend(project.iter().filter_map(|id| told.task(id, None)));
    }
    let left: Vec<&Left> = found
        .iter()
        .filter(|one| !shown.contains(&one.task))
        .take(OPEN_TASKS_SHOWN)
        .collect();
    if !left.is_empty() {
        lines.push(
            match shown.is_empty() {
                true => "Open tasks last written by any agent on any computer, newest first:",
                false => {
                    "Other open tasks, last written by any agent on any computer, newest first:"
                }
            }
            .to_string(),
        );
        lines.extend(left.iter().filter_map(|one| told.task(&one.task, None)));
    }
    if another_computer(&state, here_now) {
        lines.push(NOT_SEEN_HERE.to_string());
    }
    let tally = tallied(&pressing(&state, today));
    let pressed = pressed(&tally);
    let pressed = (!pressed.is_empty()).then(|| {
        format!(
            "pressing for the person:{}",
            pressed.trim_end_matches(')').replacen(" (", " ", 1)
        )
    });
    lines.extend(moved_and_pressing(
        moved(paths, &state, &agent, today),
        pressed,
    ));
    lines.push(format!(
        "Before working on one of these tasks, call `workspace_read`; as you finish steps, call \
         `task_edit_steps` (`action: \"tick\"`), and `task_resolve` (`outcome: \"done\"`) with \
         the proof when it is done. {} `workspace_catch_up` gives the whole picture.",
        super::ONE_OWNER
    ));
    Some(capped(lines))
}

fn still_open(state: &State, said: &[String], shown: &[TaskId]) -> Vec<TaskId> {
    let mut found: Vec<TaskId> = Vec::new();
    for id in said
        .iter()
        .filter_map(|one| one.trim().parse::<TaskId>().ok())
    {
        let open = state
            .tasks
            .get(&id)
            .is_some_and(|task| task.is_open() && !task.folded() && task.resolved.is_none());
        if open && !shown.contains(&id) && !found.contains(&id) {
            found.push(id);
        }
    }
    found
}

impl Lines<'_> {
    fn task(&self, id: &TaskId, edited: Option<jiff::Timestamp>) -> Option<String> {
        let task = self.state.tasks.get(id)?;
        let written = self
            .found
            .iter()
            .find(|one| one.task == *id)
            .map(|one| self.written(one))
            .unwrap_or_default();
        let since = task.stated_at.unwrap_or_else(|| last_moved(task));
        let edits = edited.filter(|at| *at > since).map(when);
        Some(format!(
            "- {}{written}: {}",
            named_task(self.state, task),
            progress(self.paths, self.state, task).told_beside(edits.as_deref())
        ))
    }

    fn written(&self, left: &Left) -> String {
        let by = left
            .via
            .as_deref()
            .map(|via| format!(" by {}", tisty_core::agent::client_named(via)))
            .unwrap_or_default();
        format!(
            ", last written {}{by} on {}",
            when(left.at),
            self.computer(&left.by)
        )
    }

    fn computer(&self, by: &DeviceId) -> String {
        let host = self.state.hosts.get(by);
        if by == self.here.agent || host.is_some_and(|host| self.here.is(host)) {
            return "this computer".to_string();
        }
        host.and_then(|host| self.state.named.get(host))
            .map_or_else(
                || "another computer".to_string(),
                |named| named.name.clone(),
            )
    }
}

fn another_computer(state: &State, here: Here) -> bool {
    if here.machine.is_none() && here.host.is_none() {
        return false;
    }
    state
        .devices
        .iter()
        .chain(state.hosts.values())
        .chain(state.named.keys())
        .filter(|one| !state.assistants.contains(*one) && !state.dropped.contains(*one))
        .any(|one| !here.is(one))
}

fn moved_and_pressing(moved: Option<String>, pressed: Option<String>) -> Option<String> {
    match (moved, pressed) {
        (Some(moved), Some(pressed)) => Some(format!("{moved}; {pressed}.")),
        (Some(moved), None) => Some(format!("{moved}.")),
        (None, Some(pressed)) => Some(format!("{}{}.", pressed[..1].to_uppercase(), &pressed[1..])),
        (None, None) => None,
    }
}

fn registered(paths: &Paths) -> Option<DeviceId> {
    configured(paths, "agent_id")
}

fn configured(paths: &Paths, key: &str) -> Option<DeviceId> {
    let text = std::fs::read_to_string(paths.config_file()).ok()?;
    let table = toml::from_str::<toml::Table>(&text).ok()?;
    let id = table.get(key)?.as_str()?.trim();
    (!id.is_empty()).then(|| DeviceId(id.to_string()))
}

fn moved(
    paths: &Paths,
    state: &State,
    agent: &DeviceId,
    today: jiff::civil::Date,
) -> Option<String> {
    let left = left_off(paths, state, own_events_newest_first(paths, agent));
    let since = left
        .seen
        .clone()
        .map(Since::Seen)
        .or(left.at.map(Since::At));
    let since = since?;
    let log = tisty_core::store::read_all(paths.store()).ok()?;
    let moved = moved_since(
        state,
        &log,
        Asked {
            since: &since,
            mine_too: false,
            seen: left.seen.clone().unwrap_or_default(),
        },
        agent,
        today,
    );
    if moved.tasks_all + moved.docs_all == 0 {
        return None;
    }
    let from = left
        .looked_at
        .or_else(|| since.latest())
        .map(|at| format!(", {}", when(at)))
        .unwrap_or_default();
    let by = match moved.by.is_empty() {
        true => String::new(),
        false => format!(
            ", by {}",
            moved.by.iter().cloned().collect::<Vec<_>>().join(" and ")
        ),
    };
    Some(format!(
        "Since you were last here{from}, {} task(s) and {} document(s) moved{by}",
        moved.tasks_all, moved.docs_all
    ))
}

fn capped(mut lines: Vec<String>) -> String {
    let size = |all: &[String]| all.iter().map(|one| one.chars().count() + 1).sum::<usize>();
    while size(&lines) > SAID_AT_MOST {
        match lines.iter().rposition(|one| one.starts_with("- ")) {
            Some(at) => {
                lines.remove(at);
                let above = at.checked_sub(1);
                let orphan = above
                    .and_then(|above| lines.get(above))
                    .is_some_and(|one| !one.starts_with("- ") && one.ends_with(':'))
                    && !lines.get(at).is_some_and(|one| one.starts_with("- "));
                if let (true, Some(above)) = (orphan, above) {
                    lines.remove(above);
                }
            }
            None => break,
        }
    }
    if size(&lines) > SAID_AT_MOST {
        lines.retain(|one| one != NOT_SEEN_HERE);
    }
    let mut said = lines.join("\n");
    if said.chars().count() > SAID_AT_MOST {
        said = said.chars().take(SAID_AT_MOST - 1).collect::<String>() + "…";
    }
    said
}

#[cfg(test)]
#[path = "opening_test.rs"]
mod tests;
