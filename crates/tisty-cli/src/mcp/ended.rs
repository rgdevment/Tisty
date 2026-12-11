use tisty_core::model::Task;

use super::{Refused, saying, when};

pub(super) fn named(status: tisty_core::model::Status) -> &'static str {
    match status {
        tisty_core::model::Status::Open => "open",
        tisty_core::model::Status::Done => "done",
        tisty_core::model::Status::Dropped => "dropped",
    }
}

fn ended(task: &Task) -> String {
    task.completed_at
        .map(|at| format!(" on {}", when(at)))
        .unwrap_or_default()
}

pub(super) fn history(task: &Task) -> Refused {
    let ended = ended(task);
    let how = match task.status {
        tisty_core::model::Status::Dropped if task.dropped_by_agent() => {
            "was dropped by an agent, not by the person, and".to_string()
        }
        tisty_core::model::Status::Dropped => {
            "was dropped — the person decided not to do it —".to_string()
        }
        _ => format!("was closed{ended} and"),
    };
    let look = match task.hidden {
        true => {
            "it is put away, so `workspace_read` does not reach it; if the same work has come back"
        }
        false => "if the same work has come back, `workspace_read` how this one ended and",
    };
    let ask = saying::ask_to_reopen(task);
    Refused::Tool(format!(
        "{:?} {how} is history now: it reads as it ended, and nothing on it changes — not its \
         day, not its journal, not a mark saying it is done.{ask} And {look} create a new task \
         with `task_create` whose description says so, naming this one by its title and the day \
         it ended, with a source of its own. [{}]",
        task.title, task.id
    ))
}
