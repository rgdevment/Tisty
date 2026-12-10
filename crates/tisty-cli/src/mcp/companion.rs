use serde_json::json;
use tisty_core::model::{Task, TaskId};
use tisty_core::{Op, State, order};

use super::Refused;
use super::chores::{Drafted, already_said_done, drafted, still_in_sight};

pub(super) enum Companion<'a> {
    Held(TaskId, &'a Task),
    Fresh(Drafted, Sought),
}

pub(super) struct Sought {
    pub(super) anchor: TaskId,
    title: String,
    any: bool,
}

impl Sought {
    pub(super) fn found_in(&self, state: &State) -> bool {
        held(state, self.anchor, &self.title, self.any).is_some()
    }
}

pub(super) fn anchor_of<'a>(state: &'a State, task: &'a Task) -> &'a Task {
    task.part_of
        .and_then(|whole| state.tasks.get(&whole))
        .unwrap_or(task)
}

fn alike(one: &str, other: &str) -> bool {
    tisty_core::text::folded(one.trim()) == tisty_core::text::folded(other.trim())
}

// Parts hold no parts, so every companion hangs from the top task and its title says whose it is.
pub(super) fn held<'a>(
    state: &'a State,
    anchor: TaskId,
    title: &str,
    any: bool,
) -> Option<&'a Task> {
    let theirs = || {
        state
            .parts_of(anchor)
            .filter(|part| part.for_person && still_in_sight(part) && part.resolved.is_none())
    };
    let first = |one: &&Task, other: &&Task| one.order.cmp(&other.order);
    if let Some(named) = theirs()
        .filter(|part| alike(&part.title, title))
        .min_by(first)
    {
        return Some(named);
    }
    // Beside a part of the agent's, a part of the person's may be that part's companion.
    if !any || state.parts_of(anchor).any(|one| !one.for_person) {
        return None;
    }
    theirs().min_by(first)
}

pub(super) fn companion<'a>(
    state: &'a State,
    task: &'a Task,
    title: Option<String>,
    steps: &[String],
    lang: crate::i18n::Lang,
) -> Result<Companion<'a>, Refused> {
    if !state.agents_own(task) {
        return Err(Refused::Tool(format!(
            "{:?} is the person's already, so its steps are theirs: nothing was moved. \
             `to_person` hands over steps from a task of yours.",
            task.title
        )));
    }
    let anchor = anchor_of(state, task);
    let asked = title.filter(|one| !one.trim().is_empty());
    if anchor.id != task.id
        && !state.agents_own(anchor)
        && still_in_sight(anchor)
        && asked.as_deref().is_none_or(|one| alike(one, &anchor.title))
    {
        if let Some(why) = already_said_done(anchor, "adding steps to it") {
            return Err(why);
        }
        return Ok(Companion::Held(anchor.id, anchor));
    }
    let any = anchor.id == task.id && asked.is_none();
    let title = asked.unwrap_or_else(|| lang.fill("companion-title", &[("task", &task.title)]));
    if let Some(one) = held(state, anchor.id, &title, any) {
        return Ok(Companion::Held(one.id, one));
    }
    if anchor.id != task.id
        && let Some(why) = already_said_done(anchor, "hanging the person's part on it")
    {
        return Err(why);
    }
    let repeats = anchor.repeat.is_some() || anchor.after.is_some();
    if repeats || !still_in_sight(anchor) {
        return Err(Refused::Tool(format!(
            "{:?} {} so it holds no part for the person: nothing was moved. Call `task_create` \
             with `for` \"person\" in the same list, then hand the steps to it with `to`.",
            anchor.title,
            match repeats {
                true => "is a turn of something that repeats,",
                false => "is closed,",
            }
        )));
    }
    let asked = json!({ "title": title, "steps": steps });
    let mut fresh = drafted(state, &asked, &title, Some(anchor.id), true)?;
    for op in &mut fresh.ops {
        if let Op::TaskAdd { id, d } = op
            && *id == fresh.id
        {
            d.list = anchor.list;
            d.order = order::after(&anchor.order);
        }
    }
    let sought = Sought {
        anchor: anchor.id,
        title,
        any,
    };
    Ok(Companion::Fresh(fresh, sought))
}
