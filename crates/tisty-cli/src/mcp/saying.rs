use serde_json::{Value, json};
use tisty_core::event::{LogAdd, Op, Resolve};
use tisty_core::{Paths, State};
use ulid::Ulid;

use super::asked::text;
use super::chores::{seen_task, still_in_sight};
use super::jsonrpc::{speaking_through, told};
use super::{Refused, history, hitch, moved, opened, unticked, when};

pub(super) fn say_done(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    spoken_for(paths, args, false)
}

pub(super) fn say_not_doing(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    spoken_for(paths, args, true)
}

fn spoken_for(paths: &Paths, args: &Value, drop: bool) -> Result<Value, Refused> {
    let saying = if drop {
        "saying a task will not be done"
    } else {
        "saying a task is done"
    };
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{saying} needs the `task` id.")));
    };
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool(format!(
            "{saying} needs a `body`: {} Without it the person has only your word and nothing \
             to check it against.",
            if drop {
                "why it should not be done, and what you found that says so."
            } else {
                "what you did and how you know it holds."
            }
        )));
    };
    let (branch, pr) = match drop {
        true => (None, None),
        false => (landed(args, "branch")?, landed(args, "pr")?),
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    let me = store.device().clone();
    if !task.is_open() {
        return Err(history(task));
    }
    if let Some(already) = &task.resolved {
        let who = match already.by == me && already.via == speaking_through() {
            true => "you".to_string(),
            false => already
                .via
                .as_deref()
                .map(tisty_core::agent::client_named)
                .unwrap_or_else(|| "an assistant".to_string()),
        };
        return Err(Refused::Tool(format!(
            "{who} already said {:?} {} on {}, and the person has not looked yet. Saying \
             it again would only stack another entry on the journal: {}.",
            task.title,
            if already.drop {
                "would not be done"
            } else {
                "was done"
            },
            when(already.at),
            super::chores::SAID_DONE_WAY_OUT
        )));
    }
    let open_parts = open_parts(&state, id);
    if !drop && open_parts > 0 {
        return Err(Refused::Tool(format!(
            "{:?} still has {open_parts} part(s) open, and a whole is done only when its parts \
             are. Say each of yours done as you finish it. What only the person can do goes to \
             them with `task_edit_steps` (`action: \"remove\"`, `to_person: true`), and their part \
             never holds the whole; then `task_resolve` (`outcome: \"done\"`). Whether to let the \
             rest go is the person's call: say what is left with `task_note`.",
            task.title
        )));
    }
    if drop && (task.repeat.is_some() || task.after.is_some()) {
        return Err(Refused::Tool(format!(
            "{:?} is a turn of something that repeats, and dropping it would end the repeat. \
             Whether it goes on is the person's call: say why with `task_note`.",
            task.title
        )));
    }
    if !drop && let Some(refusal) = unticked(task, state.agents_own(task)) {
        return Err(refusal);
    }

    let attended = state.agents_own(task);
    let zone = jiff::tz::TimeZone::system();
    let entry = Ulid::generate();
    // Judged again under the lock: the mark must not land beside a step the person just
    // unticked, nor on top of one another agent just left.
    let written = store
        .append_batch_unless(
            vec![
                Op::TaskLog {
                    id,
                    d: LogAdd::new(entry, body).in_zone(zone.iana_name().map(str::to_string)),
                },
                Op::TaskResolve {
                    id,
                    d: Resolve::new(entry)
                        .said_by(jiff::Timestamp::now(), me.clone())
                        .dropping(drop)
                        .as_word(!attended)
                        .landing(branch.clone(), pr.clone()),
                },
            ],
            |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    !still_in_sight(now)
                        || held.agents_own(now) != attended
                        || now.resolved.is_some()
                        || (!drop && now.steps.iter().any(|step| step.open()))
                })
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }

    let mut kept = json!({
        "id": id.to_string(),
        "title": task.title,
        "link_for_the_person": super::linked_task(&task.title, &id.to_string()),
        "open": true,
    });
    if let Some(branch) = &branch {
        kept["branch"] = json!(branch);
    }
    if let Some(pr) = &pr {
        kept["pr"] = json!(pr);
    }
    Ok(told(
        format!(
            "{} {:?}{}. It stays open until the person decides.{}",
            if drop {
                "Said it will not be done:"
            } else {
                "Said done:"
            },
            task.title,
            match (&branch, &pr) {
                (_, Some(pr)) => format!(", on {pr}"),
                (Some(branch), None) => format!(", on the branch {branch}"),
                (None, None) => String::new(),
            },
            match drop {
                true => String::new(),
                false => format!(
                    "{}{}",
                    super::records_open(task),
                    unrecorded(&state, task, pr.as_deref())
                ),
            }
        ),
        kept,
    ))
}

// `pr` only names where the work landed: the PR list is the records of the task, its mother and its parts.
fn unrecorded(state: &State, task: &tisty_core::model::Task, pr: Option<&str>) -> String {
    let Some(pr) = pr.map(str::trim).filter(|one| !one.is_empty()) else {
        return String::new();
    };
    let asked = tisty_core::record_link::read(pr);
    let repo = asked.as_ref().and_then(|link| link.repo.clone());
    let (named_repo, after_hash) = match pr.rsplit_once('#') {
        Some((repo, number)) if !repo.is_empty() && !repo.contains("://") => (Some(repo), number),
        _ => (None, pr.trim_start_matches('#')),
    };
    let repo = repo.or_else(|| {
        named_repo.and_then(|named| {
            tisty_core::record_link::read(&format!("https://github.com/{named}/pull/0"))
                .and_then(|link| link.repo)
        })
    });
    let number = after_hash
        .parse::<u64>()
        .ok()
        .or_else(|| asked.and_then(|link| link.number));
    let mother = task.part_of.and_then(|whole| state.tasks.get(&whole));
    let held = std::iter::once(task)
        .chain(mother)
        .chain(state.parts_of(task.id))
        .flat_map(|one| one.records.iter())
        .filter(|one| one.kind == tisty_core::model::RecordKind::Pr)
        .filter_map(|one| one.url.as_deref())
        .filter_map(tisty_core::record_link::read)
        .any(|link| {
            number.is_some()
                && link.number == number
                && repo
                    .as_ref()
                    .is_none_or(|asked| link.repo.as_ref() == Some(asked))
        });
    match held {
        true => String::new(),
        false => format!(
            " {pr} is not among its records: `task_note` with `record` (`kind: \"pr\"`, its \
             `url` and stage) puts it in the task's pull requests."
        ),
    }
}

/// The agent's parts still open and unmarked, which keep a whole from being said done.
pub(super) fn open_parts(state: &State, id: tisty_core::model::TaskId) -> usize {
    state
        .parts_of(id)
        .filter(|part| {
            part.is_open() && !part.folded() && part.resolved.is_none() && !part.for_person
        })
        .count()
}

const LANDED_AT_MOST: usize = 200;

fn landed(args: &Value, key: &str) -> Result<Option<String>, Refused> {
    let Some(said) = text(args, key) else {
        return Ok(None);
    };
    // A pull request is never a branch, so one written without its scheme is read as a link.
    let schemeless = key == "pr" && !said.contains("://");
    let linked = match schemeless {
        true => format!("https://{said}"),
        false => said.clone(),
    };
    if tisty_core::record_link::names_someone(&linked) {
        let bare = tisty_core::record_link::without_someone(&linked);
        let bare = match schemeless {
            true => bare.trim_start_matches("https://").to_string(),
            false => bare,
        };
        return Err(Refused::Tool(format!(
            "this `{key}` carries a name, a password or a key: what is said here reaches every \
             computer of the person, so write it without them, as `{bare}`. Nothing was said."
        )));
    }
    if said.chars().count() > LANDED_AT_MOST || said.contains(char::is_control) {
        return Err(Refused::Tool(format!(
            "`{key}` is one line of at most {LANDED_AT_MOST} characters: the branch name, or the \
             pull request's number or link. Nothing was said."
        )));
    }
    Ok(Some(said))
}

/// Asking to reopen is a word as saying done is: the task stays closed until the person answers.
pub(super) fn say_reopen(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(
            "asking to reopen a task needs the `task` id.".into(),
        ));
    };
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool(
            "asking to reopen a task needs a `body`: what of its aim was not met, and the proof. \
             Without it the person has only your word."
                .into(),
        ));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    if let Some(refusal) = not_to_reopen(&state, task) {
        return Err(refusal);
    }

    let zone = jiff::tz::TimeZone::system();
    let entry = Ulid::generate();
    let written = store
        .append_batch_unless(
            vec![
                Op::TaskLog {
                    id,
                    d: LogAdd::new(entry, body).in_zone(zone.iana_name().map(str::to_string)),
                },
                Op::TaskReopenAsk {
                    id,
                    d: Resolve::new(entry).said_by(jiff::Timestamp::now(), store.device().clone()),
                },
            ],
            |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    now.status != tisty_core::model::Status::Done
                        || now.folded()
                        || now.reopen_asked.is_some()
                        || now.left_closed
                })
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!(
            "Asked the person to reopen {:?}. It stays closed until they decide; `workspace_read` \
             tells you when they have.",
            task.title
        ),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "link_for_the_person": super::linked_task(&task.title, &id.to_string()),
            "open": false,
            "reopen_asked": true,
        }),
    ))
}

fn not_to_reopen(state: &State, task: &tisty_core::model::Task) -> Option<Refused> {
    let title = &task.title;
    if task.is_open() && task.resolved.is_some() {
        return Some(Refused::Tool(format!(
            "{title:?} is still open, so there is nothing to reopen.{}",
            super::chores::said_done_way_out(task)
        )));
    }
    if task.is_open() {
        return Some(Refused::Tool(format!(
            "{title:?} is open, so there is nothing to reopen: say what you found with \
             `task_note`."
        )));
    }
    if task.status == tisty_core::model::Status::Dropped {
        let how = match task.dropped_by_agent() {
            true => "by an agent, not by the person —",
            false => "— the person decided not to do it —",
        };
        return Some(Refused::Tool(format!(
            "{title:?} was dropped {how} and only they bring it back. If they ask you, \
             `task_create` it again with `again`."
        )));
    }
    if task.repeat.is_some() || task.after.is_some() {
        return Some(Refused::Tool(format!(
            "{title:?} is a turn of something that repeats: reopening it would take back the turn \
             after it, and the next one comes anyway. What is left goes in a new task naming \
             this one."
        )));
    }
    if let Some(whole) = task.part_of.and_then(|at| state.tasks.get(&at))
        && !whole.is_open()
    {
        return Some(Refused::Tool(format!(
            "{title:?} is a part of {:?}, which is closed too: ask to reopen that one, \
             [{}].",
            whole.title, whole.id
        )));
    }
    if let Some(asked) = &task.reopen_asked {
        return Some(Refused::Tool(format!(
            "Reopening {title:?} was asked on {} and waits for the person: asking again would \
             only stack another entry on its journal.",
            when(asked.at)
        )));
    }
    if task.left_closed {
        return Some(Refused::Tool(format!(
            "The person was asked to reopen {title:?} and left it closed. What is still left \
             goes in a new task with `task_create`, naming this one by its title and the day it \
             closed."
        )));
    }
    None
}

/// Where an agent meets a closed task's wall is where it learns it may ask for it back.
pub(crate) fn ask_to_reopen(task: &tisty_core::model::Task) -> &'static str {
    let askable = task.status == tisty_core::model::Status::Done
        && !task.hidden
        && task.reopen_asked.is_none()
        && !task.left_closed;
    match askable {
        true => {
            " If it closed too soon or what it delivered failed, ask to reopen it with \
             `task_resolve` (`outcome: \"reopen\"`)."
        }
        false => "",
    }
}
