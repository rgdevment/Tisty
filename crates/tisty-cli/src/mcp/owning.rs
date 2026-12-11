use serde_json::{Value, json};
use tisty_core::event::{Handing, LogAdd, Op, Resolve};
use tisty_core::model::Task;
use tisty_core::{Paths, State};
use ulid::Ulid;

use super::asked::text;
use super::chores::{seen_task, still_in_sight};
use super::jsonrpc::told;
use super::{Refused, hitch, moved, opened, when};

// Before the door's day every computer would let these go, so nothing is written.
pub(super) fn door_open(doing: &str) -> Result<(), Refused> {
    if jiff::Timestamp::now() >= tisty_core::AGENTS_WIDER_FROM {
        return Ok(());
    }
    Err(Refused::Tool(format!(
        "{doing} opens on {}; until then nothing is written.",
        when(tisty_core::AGENTS_WIDER_FROM)
    )))
}

// Dates, priority and tags of the person's own tasks land only past the door's day.
pub(super) fn plans_reach(state: &State, task: &Task) -> bool {
    state.filed_by_agents(task) || door_open("").is_ok()
}

pub(super) fn owner(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    match args.get("for").and_then(Value::as_str) {
        Some("person") => hand_over(paths, args),
        Some("agent") => ask_to_take(paths, args),
        _ => Err(Refused::Tool(
            "`for` is \"person\", to hand a task of yours over, or \"agent\", to ask for one of \
             theirs."
                .into(),
        )),
    }
}

fn why_body(args: &Value, doing: &str) -> Result<String, Refused> {
    text(args, "body").ok_or_else(|| {
        Refused::Tool(format!(
            "{doing} needs a `body`: why, in a line or two. The person reads it beside the task."
        ))
    })
}

fn logged(id: tisty_core::model::TaskId, entry: Ulid, body: String) -> Op {
    let zone = jiff::tz::TimeZone::system();
    Op::TaskLog {
        id,
        d: LogAdd::new(entry, body).in_zone(zone.iana_name().map(str::to_string)),
    }
}

fn not_to_hand(state: &State, task: &Task) -> Option<String> {
    let title = &task.title;
    if !task.is_open() {
        return Some(format!(
            "{title:?} is closed: there is nothing left to hand over."
        ));
    }
    if !state.agents_own(task) {
        return Some(format!(
            "{title:?} is already the person's; nothing changed."
        ));
    }
    task.resolved.as_ref().map(|_| {
        format!(
            "{title:?} waits on the person's confirmation of your word: handing it over now \
             would leave them a mark to confirm on their own task. Take the word back with \
             `task_resolve` (`outcome: \"withdraw\"`) first."
        )
    })
}

fn hand_over(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let doing = "handing a task to the person";
    door_open(doing)?;
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{doing} needs the `task` id.")));
    };
    let body = why_body(args, doing)?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    if let Some(why) = not_to_hand(&state, task) {
        return Err(Refused::Tool(why));
    }
    let entry = Ulid::generate();
    let ops = vec![
        logged(id, entry, body),
        Op::TaskOwner {
            id,
            d: Handing::to(true).because(Some(entry)),
        },
    ];
    let written = store
        .append_batch_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks
                .get(&id)
                .is_none_or(|now| not_to_hand(&held, now).is_some())
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!(
            "Handed {:?} to the person: it is theirs now, and they see why beside it.",
            task.title
        ),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "link_for_the_person": super::linked_task(&task.title, &id.to_string()),
            "for": "person",
        }),
    ))
}

fn not_to_ask(state: &State, task: &Task) -> Option<String> {
    let title = &task.title;
    if !task.is_open() {
        return Some(format!("{title:?} is closed: there is nothing to take on."));
    }
    if state.agents_own(task) {
        return Some(format!("{title:?} is already yours; nothing to ask."));
    }
    if task.kept_mine {
        return Some(format!(
            "The person was asked for {title:?} and kept it: it stays theirs. Help with it \
             through `task_note`, or ask them in the chat."
        ));
    }
    task.owner_asked.as_ref().map(|asked| {
        format!(
            "Taking {title:?} on was asked on {} and waits for the person.",
            when(asked.at)
        )
    })
}

fn ask_to_take(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let doing = "asking to take a task on";
    door_open(doing)?;
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{doing} needs the `task` id.")));
    };
    let body = why_body(args, doing)?;
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    if let Some(why) = not_to_ask(&state, task) {
        return Err(Refused::Tool(why));
    }
    let entry = Ulid::generate();
    let ops = vec![
        logged(id, entry, body),
        Op::TaskOwnerAsk {
            id,
            d: Resolve::new(entry).said_by(jiff::Timestamp::now(), store.device().clone()),
        },
    ];
    let written = store
        .append_batch_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks
                .get(&id)
                .is_none_or(|now| not_to_ask(&held, now).is_some())
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!(
            "Asked the person to let you take {:?} on. It stays theirs until they answer in the \
             window; `workspace_read` tells you when they have.",
            task.title
        ),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "link_for_the_person": super::linked_task(&task.title, &id.to_string()),
            "for": "person",
            "owner_asked": true,
        }),
    ))
}

pub(super) fn own_word_open(paths: &Paths, args: &Value) -> bool {
    let Some(said) = text(args, "task") else {
        return false;
    };
    let Ok((state, store)) = opened(paths) else {
        return false;
    };
    seen_task(&state, &said).is_ok_and(|(_, task)| {
        task.is_open()
            && task
                .resolved
                .as_ref()
                .is_some_and(|w| &w.by == store.device())
    })
}

pub(super) fn withdraw(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let doing = "taking your word back";
    door_open(doing)?;
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{doing} needs the `task` id.")));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    let me = store.device().clone();
    let title = &task.title;
    if !task.is_open() {
        return Err(Refused::Tool(format!(
            "{title:?} is closed: the person already answered. If it closed too soon, ask to \
             reopen it with `task_resolve` (`outcome: \"reopen\"`)."
        )));
    }
    if let Some(word) = &task.resolved {
        if word.by != me {
            return Err(Refused::Tool(format!(
                "the word on {title:?} is another agent's: only it takes it back. Say what you \
                 found with `task_note`."
            )));
        }
        let written = store
            .append_batch_unless(vec![Op::TaskUnresolve { id }], |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    !now.is_open() || now.resolved.as_ref().is_none_or(|w| w.by != me)
                })
            })
            .map_err(hitch)?;
        if written.is_none() {
            return Err(moved(task));
        }
        return Ok(told(
            format!("Took back your word on {title:?}: it is open as before, unmarked."),
            json!({ "id": id.to_string(), "title": title, "open": true, "said_done": false }),
        ));
    }
    let untouched = |held: &State, now: &Task| {
        held.agents_own(now) && now.created_by.as_ref() == Some(&me) && !now.others_wrote
    };
    if !untouched(&state, task) {
        return Err(Refused::Tool(format!(
            "{title:?} carries no word of yours to take back, and it is not a task you filed \
             that no one else wrote on. Nothing changed."
        )));
    }
    if state.parts_of(id).any(Task::is_open) {
        return Err(Refused::Tool(format!(
            "{title:?} still holds open parts: take those back first."
        )));
    }
    let mut ops = Vec::new();
    if let Some(body) = text(args, "body") {
        ops.push(logged(id, Ulid::generate(), body));
    }
    ops.push(Op::TaskDrop { id });
    let written = store
        .append_batch_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks.get(&id).is_none_or(|now| {
                !still_in_sight(now)
                    || !now.is_open()
                    || now.resolved.is_some()
                    || !untouched(&held, now)
                    || held.parts_of(id).any(Task::is_open)
            })
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!("Took {title:?} back: it is dropped, as no one else had written on it."),
        json!({ "id": id.to_string(), "title": title, "open": false, "dropped": true }),
    ))
}
