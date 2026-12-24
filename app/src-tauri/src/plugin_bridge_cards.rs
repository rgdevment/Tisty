use std::collections::HashSet;

use jiff::civil::Date;
use tisty_core::api::syncing::agents;
use tisty_core::model::{DateSpec, Folder, FolderId, Kept, ListId, Priority};
use tisty_core::{State, Status, Task};
use tisty_plugin::bridge::{Kind, PRIVATE, Seen, Target, holds, reaches, reaches_root};
use tisty_plugin::calls::Fault;
use tisty_plugin::calls::docs::FolderCard;
use tisty_plugin::calls::tasks::{self, ListCard, Owner, TaskCard, TaskStatus, TasksList};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;

use super::{Listed, doc_judged, doc_reached, folders_up, task_reached};

pub fn task_card(state: &State, record: &Installed, task: &Task) -> TaskCard {
    let above = task.part_of.and_then(|up| state.tasks.get(&up));
    TaskCard {
        id: task.id.to_string(),
        title: task.title.clone(),
        closed: task.status == Status::Done,
        list: task.list.map(|list| list.to_string()),
        day: task.date.as_ref().map(when),
        deadline: task.deadline.as_ref().map(when),
        priority: priority(task.priority),
        tags: task.tags.iter().map(ToString::to_string).collect(),
        part_of: above
            .filter(|up| task_reached(record, up))
            .map(|up| up.id.to_string()),
        closed_at: task
            .completed_at
            .filter(|_| task.status == Status::Done)
            .map(|at| at.to_string()),
        owner: match state.agents_own(task) {
            true => Owner::Agent,
            false => Owner::Person,
        },
    }
}

pub fn priority(one: Priority) -> Option<tasks::Priority> {
    match one {
        Priority::Do => Some(tasks::Priority::Do),
        Priority::Decide => Some(tasks::Priority::Decide),
        Priority::Delegate => Some(tasks::Priority::Delegate),
        Priority::Minor => Some(tasks::Priority::Minor),
        Priority::Unset => None,
    }
}

pub fn when(spec: &DateSpec) -> String {
    if !spec.has_time {
        return spec.date().to_string();
    }
    let here = jiff::tz::TimeZone::system();
    let at = match spec.floating {
        true => spec.at,
        false => spec
            .instant(&here)
            .map_or(spec.at, |at| at.to_zoned_datetime(here).datetime()),
    };
    at.strftime("%Y-%m-%dT%H:%M").to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    status: Status,
    from: Option<Date>,
    to: Option<Date>,
}

pub fn standing(asked: &TasksList) -> Result<Standing, Fault> {
    let status = match asked.status.0.unwrap_or_default() {
        TaskStatus::Open => Status::Open,
        TaskStatus::Closed => Status::Done,
    };
    let from = asked.from.0.map(|day| day.0);
    let to = asked.to.0.map(|day| day.0);
    if status == Status::Open {
        let wrong = [("from", from), ("to", to)];
        if let Some((field, _)) = wrong.into_iter().find(|(_, day)| day.is_some()) {
            return Err(Fault::invalid(field));
        }
    }
    Ok(Standing { status, from, to })
}

impl Standing {
    pub fn holds(self, task: &Task, zone: &jiff::tz::TimeZone) -> bool {
        if task.status != self.status {
            return false;
        }
        if self.from.is_none() && self.to.is_none() {
            return true;
        }
        task.counted_on(zone).is_some_and(|day| {
            self.from.is_none_or(|from| from <= day) && self.to.is_none_or(|to| day <= to)
        })
    }
}

fn in_diary(state: &State, kept: &Kept) -> bool {
    let book = match kept.page_of {
        Some(up) => state.docs.get(&up),
        None => Some(kept),
    };
    book.is_some_and(|one| one.diary && one.page_of.is_none())
}

pub fn kind(state: &State, record: &Installed, kept: &Kept) -> String {
    let own = || {
        let mark = format!("{}/", record.id);
        let kinds = kept.kinds.iter().flatten();
        kinds
            .into_iter()
            .find(|one| one.starts_with(&mark))
            .cloned()
    };
    match (in_diary(state, kept), kept.brainstorm) {
        (true, _) => "diary".to_owned(),
        (false, true) => "ideas".to_owned(),
        (false, false) => own().unwrap_or_else(|| "doc".to_owned()),
    }
}

pub fn lists(state: &State, record: &Installed) -> Listed<ListCard> {
    let reached = |id: &ListId| {
        let list = id.to_string();
        reaches(record, "tasks.read", Target::Task { list: Some(&list) })
    };
    let mut lists: Vec<_> = state
        .lists
        .values()
        .filter(|one| reached(&one.id))
        .collect();
    lists.sort_by(|one, other| (&one.order, one.id).cmp(&(&other.order, other.id)));
    let cards = lists.into_iter().map(|one| ListCard {
        id: one.id.to_string(),
        name: one.name.clone(),
        color: one.color.clone(),
        archived: one.archived,
    });
    Listed::whole(cards.collect())
}

pub fn folders(state: &State, record: &Installed) -> Listed<FolderCard> {
    // With docs.private alone, each card names its folder by its id: these are the names of those.
    let holding: HashSet<FolderId> = match holds(record, PRIVATE) {
        true => state
            .papers()
            .filter(|kept| doc_reached(state, record, kept))
            .filter_map(|kept| kept.folder)
            .collect(),
        false => HashSet::new(),
    };
    let told = |id: FolderId| holding.contains(&id) || folder_reached(state, record, id);
    let mut folders: Vec<&Folder> = state.folders.values().filter(|one| told(one.id)).collect();
    folders.sort_by(|one, other| (&one.order, one.id).cmp(&(&other.order, other.id)));
    let cards = folders.into_iter().map(|one| FolderCard {
        id: one.id.to_string(),
        name: one.name.clone(),
        parent: one.parent.filter(|up| told(*up)).map(|up| up.to_string()),
        icon: one.icon.clone(),
        color: one.color.clone(),
    });
    Listed::whole(cards.collect())
}

pub fn folder_reached(state: &State, record: &Installed, id: FolderId) -> bool {
    let up = folders_up(state, Some(id));
    let common = Kind {
        seen: Seen::Visible,
        types: &[],
    };
    let within = Target::Doc {
        folders: &up,
        root: (reaches_root(record, "docs.read") && agents::holds_folder(state, id))
            .then_some(Root::Agents),
        held_back: state.folder_away(id),
        kind: common,
    };
    reaches(record, "docs.read", within)
}

pub fn tag_reached(state: &State, record: &Installed, tag: &str) -> bool {
    let wears = |tags: &[tisty_core::Tag]| tags.iter().any(|one| one.as_str() == tag);
    let on_a_task = |task: &Task| wears(&task.tags) && task_reached(record, task);
    let on_a_doc = |kept: &Kept| {
        wears(&kept.tags)
            && state.doc_in_sight(kept)
            && match state.of_a_task(kept) {
                Some(task) => page_reached(state, record, kept, task),
                None => doc_reached(state, record, kept),
            }
    };
    state.tasks.values().any(on_a_task) || state.docs.values().any(on_a_doc)
}

pub fn page_reached(
    state: &State,
    record: &Installed,
    kept: &Kept,
    task: tisty_core::TaskId,
) -> bool {
    state
        .tasks
        .get(&task)
        .is_some_and(|task| task_reached(record, task))
        && doc_judged(state, record, kept, "docs.read", state.shut(kept.id))
}

#[cfg(test)]
#[path = "plugin_bridge_cards_test.rs"]
mod tests;
