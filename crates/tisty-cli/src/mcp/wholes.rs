use serde_json::Value;
use tisty_core::State;
use tisty_core::event::Op;
use tisty_core::model::TaskId;

use super::asked::{Takes, only_what_it_takes, short_and_plain, text};
use super::chores::{Drafted, drafted, standing};
use super::mistaken::not_a_task_id;
use super::order;
use super::{Refused, alike};

const PARTS_AT_MOST: usize = 32;

/// Refused here, with the reason, rather than let go quietly when the log is read back.
pub(super) fn whole_named(state: &State, args: &Value) -> Result<Option<TaskId>, Refused> {
    let Some(said) = text(args, "part_of") else {
        return Ok(None);
    };
    if args.get("parts").is_some_and(|one| !one.is_null()) {
        return Err(Refused::Tool(
            "a task that holds `parts` is not itself a part: send one or the other.".into(),
        ));
    }
    let Ok(id) = said.parse::<TaskId>() else {
        return Err(Refused::Tool(not_a_task_id(state, &said)));
    };
    let Some(whole) = state.tasks.get(&id).filter(|one| !one.folded()) else {
        return Err(super::dropped::refused(state, id)
            .unwrap_or_else(|| Refused::Tool(format!("no task here has the id {said}."))));
    };
    let why = if !whole.is_open() {
        Some("is closed, and a closed task takes no new parts")
    } else if whole.part_of.is_some() {
        Some("is itself a part, and a part holds no parts: one level only")
    } else if whole.repeat.is_some() || whole.after.is_some() {
        Some("comes back, and something that never ends holds no parts")
    } else {
        None
    };
    match why {
        Some(why) => Err(Refused::Tool(format!(
            "{:?} {why}. Nothing was written.",
            whole.title
        ))),
        None => Ok(Some(id)),
    }
}

// A part named into the list the task itself makes takes it from the task, so the list is made once.
fn in_the_whole_s_list(args: &Value, one: &Value) -> Result<Value, Refused> {
    let mut one = one.clone();
    let same = |said: String| {
        text(args, "list").is_some_and(|whole| {
            tisty_core::text::folded(whole.trim()) == tisty_core::text::folded(said.trim())
        })
    };
    if text(&one, "list").is_some_and(same)
        && let Some(fields) = one.as_object_mut()
    {
        fields.remove("list");
        fields.remove("new_list");
    }
    if one.get("new_list").and_then(Value::as_bool) == Some(true) {
        return Err(Refused::Tool(
            "a part takes its list from the task: put `list` and `new_list` on the task. Nothing \
             was written."
                .into(),
        ));
    }
    Ok(one)
}

pub(super) fn parts_drafted(
    state: &State,
    taken: Option<&Takes>,
    args: &Value,
    whole: &Drafted,
    again: bool,
) -> Result<Vec<Drafted>, Refused> {
    let Some(given) = args.get("parts").filter(|one| !one.is_null()) else {
        return Ok(Vec::new());
    };
    let Some(given) = given.as_array() else {
        return Err(Refused::Tool(
            "`parts` is a list of tasks, each written the way a single one is.".into(),
        ));
    };
    if given.len() > PARTS_AT_MOST {
        return Err(Refused::Tool(format!(
            "{} is more than the {PARTS_AT_MOST} parts one call takes. Nothing was written. Send \
             the first {PARTS_AT_MOST} here, and the rest in rounds of their own, each with \
             `part_of` set to the id this call gives back.",
            given.len()
        )));
    }
    let (list, mut place) = whole
        .ops
        .iter()
        .find_map(|op| match op {
            Op::TaskAdd { id, d } if *id == whole.id => Some((d.list, d.order.clone())),
            _ => None,
        })
        .unwrap_or_else(|| (None, order::first()));

    let mut drafts: Vec<Drafted> = Vec::with_capacity(given.len());
    for one in given {
        if !one.is_object() {
            return Err(Refused::Tool(
                "every entry in `parts` is a task of its own, written the way a single one is."
                    .into(),
            ));
        }
        if let Some(key) = ["parts", "tasks", "part_of", "again"]
            .into_iter()
            .find(|key| one.get(*key).is_some())
        {
            return Err(Refused::Tool(format!(
                "a part cannot carry `{key}`: there is one level only, and it belongs to the \
                 task around it. Nothing was written."
            )));
        }
        only_what_it_takes("task_create", taken, one)?;
        short_and_plain(one)?;
        let Some(title) = text(one, "title") else {
            return Err(Refused::Tool(
                "every part needs a `title`. Nothing was written.".into(),
            ));
        };
        if !again && let Some(dropped) = super::dropped::alike(state, &title) {
            let card = super::dropped::card(state, dropped);
            return Err(Refused::Tool(format!(
                "the part {title:?} reads as a task the person dropped: {} Nothing was written. \
                 Leave it out, or set `again` on the task if it is other work.",
                super::dropped::told(&card)
            )));
        }
        if let Some(source) = text(one, "source") {
            let spelled = alike(&source);
            let twice = whole
                .source
                .iter()
                .chain(drafts.iter().filter_map(|drafted| drafted.source.as_ref()))
                .any(|other| alike(other) == spelled);
            if twice || standing(state, &source, again).is_some() {
                return Err(Refused::Tool(format!(
                    "the part {title:?} comes from {source:?}, which {} Nothing was written.",
                    match twice {
                        true => "the task or another part in this call comes from too.",
                        false => "was proposed already: `workspace_search` finds it with `source`.",
                    }
                )));
            }
        }
        let for_person = super::chores::whose(one)?.unwrap_or(whole.for_person);
        let one = &in_the_whole_s_list(args, one)?;
        let mut part = drafted(state, one, &title, Some(whole.id), for_person)?;
        place = order::after(&place);
        let its_own_list = text(one, "list").is_some();
        for op in &mut part.ops {
            if let Op::TaskAdd { id, d } = op
                && *id == part.id
            {
                d.order.clone_from(&place);
                if !its_own_list {
                    d.list = list;
                }
            }
        }
        drafts.push(part);
    }
    Ok(drafts)
}
