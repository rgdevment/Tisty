use tisty_core::{DeviceId, Paths, State, TaskId};

use super::brain::project::progress;
use super::jsonrpc::speaking_as;
use super::looking::named_task;
use super::pressing::{pressed, pressing, tallied};
use super::resuming::{
    Asked, Since, left_off, moved_since, open_tasks_left, own_events_newest_first,
};
use super::{seen_by, when};

pub(crate) const SAID_AT_MOST: usize = 2_000;
const OPEN_TASKS_SHOWN: usize = 3;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Ours {
    pub here: Vec<String>,
    pub project: Vec<String>,
}

// A door the person has not opened says nothing, as the MCP lets nothing through it.
pub(crate) fn opening(paths: &Paths, client: &str, ours: &Ours) -> Option<String> {
    speaking_as(client);
    let agent = registered(paths)?;
    let (state, agent) = seen_by(paths, agent).ok().flatten()?;
    let today = jiff::ZonedDateTime::now().date();
    let mut lines = vec![
        "Tisty holds the person's tasks and documents; you reach them through its MCP tools."
            .to_string(),
    ];

    let here = still_open(&state, &ours.here, &[]);
    let project = still_open(&state, &ours.project, &here);
    let shown = [here.as_slice(), project.as_slice()].concat();
    if !here.is_empty() {
        lines.push(
            "Pick up first what this session or this folder was on; read it before anything else:"
                .to_string(),
        );
        lines.extend(
            here.iter()
                .filter_map(|id| task_line(paths, &state, id, None)),
        );
    }
    if !project.is_empty() {
        lines.push("Also open in this project, from another folder:".to_string());
        lines.extend(
            project
                .iter()
                .filter_map(|id| task_line(paths, &state, id, None)),
        );
    }
    let left: Vec<_> = open_tasks_left(
        &state,
        own_events_newest_first(paths, &agent),
        OPEN_TASKS_SHOWN + shown.len(),
    )
    .into_iter()
    .filter(|(id, _)| !shown.contains(id))
    .take(OPEN_TASKS_SHOWN)
    .collect();
    if !left.is_empty() {
        lines.push(
            match shown.is_empty() {
                true => "Your last open tasks here, newest first:",
                false => "Your other open tasks here, newest first:",
            }
            .to_string(),
        );
        lines.extend(
            left.iter()
                .filter_map(|(id, at)| task_line(paths, &state, id, Some(*at))),
        );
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

fn task_line(
    paths: &Paths,
    state: &State,
    id: &TaskId,
    at: Option<jiff::Timestamp>,
) -> Option<String> {
    let task = state.tasks.get(id)?;
    let written = at
        .map(|at| format!(", last written {}", when(at)))
        .unwrap_or_default();
    Some(format!(
        "- {}{written}: {}",
        named_task(state, task),
        progress(paths, state, task).told()
    ))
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
    let text = std::fs::read_to_string(paths.config_file()).ok()?;
    let table = toml::from_str::<toml::Table>(&text).ok()?;
    let agent = table.get("agent_id")?.as_str()?.trim();
    (!agent.is_empty()).then(|| DeviceId(agent.to_string()))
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
            }
            None => break,
        }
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
