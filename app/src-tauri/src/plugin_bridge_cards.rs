use jiff::civil::Date;
use serde::Serialize;
use serde_json::Value;
use tisty_core::api::syncing::agents;
use tisty_core::model::{DateSpec, Folder, FolderId, Kept, ListId, Priority};
use tisty_core::{State, Status, Task};
use tisty_plugin::bridge::{Kind, Seen, Target, reaches, reaches_root};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;

use super::{Refused, doc_judged, doc_reached, folders_up, in_diary, task_reached, text_arg};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TaskMore {
    day: Option<String>,
    deadline: Option<String>,
    priority: Option<&'static str>,
    tags: Vec<String>,
    part_of: Option<String>,
    closed_at: Option<String>,
    owner: &'static str,
}

pub fn task_more(state: &State, record: &Installed, task: &Task) -> TaskMore {
    let above = task.part_of.and_then(|up| state.tasks.get(&up));
    TaskMore {
        day: task.date.as_ref().map(when),
        deadline: task.deadline.as_ref().map(when),
        priority: (task.priority != Priority::Unset).then(|| task.priority.name()),
        tags: task.tags.iter().map(ToString::to_string).collect(),
        part_of: above
            .filter(|up| task_reached(record, up))
            .map(|up| up.id.to_string()),
        closed_at: task
            .completed_at
            .filter(|_| task.status == Status::Done)
            .map(|at| at.to_string()),
        owner: match state.agents_own(task) {
            true => "agent",
            false => "person",
        },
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

pub fn day_said(said: &str) -> Result<Date, Refused> {
    Date::strptime("%Y-%m-%d", said).map_err(|_| Refused::Invalid)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    status: Status,
    from: Option<Date>,
    to: Option<Date>,
}

pub fn standing(args: &Value) -> Result<Standing, Refused> {
    let day = |key| text_arg(args, key)?.map(day_said).transpose();
    let status = match text_arg(args, "status")? {
        None | Some("open") => Status::Open,
        Some("closed") => Status::Done,
        Some(_) => return Err(Refused::Invalid),
    };
    let (from, to) = (day("from")?, day("to")?);
    if status == Status::Open && (from.is_some() || to.is_some()) {
        return Err(Refused::Invalid);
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

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DocMore {
    file: String,
    kind: String,
    tags: Vec<String>,
    lang: Option<String>,
    made: Option<String>,
    wrote: Option<String>,
    locked: bool,
    archived: bool,
    flagged: bool,
}

pub fn doc_more(state: &State, record: &Installed, kept: &Kept) -> DocMore {
    DocMore {
        file: kept.file.clone(),
        kind: kind(state, record, kept),
        tags: kept.tags.iter().map(ToString::to_string).collect(),
        lang: kept.lang.clone(),
        made: kept.made.map(|at| at.to_string()),
        wrote: kept.wrote.map(|at| at.to_string()),
        locked: state.shut(kept.id),
        archived: state.held_away(kept),
        flagged: kept.flagged.is_some(),
    }
}

fn kind(state: &State, record: &Installed, kept: &Kept) -> String {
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

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ListCard {
    id: String,
    name: String,
    color: Option<String>,
    archived: bool,
}

pub fn lists(state: &State, record: &Installed) -> Vec<ListCard> {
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
    lists
        .into_iter()
        .map(|one| ListCard {
            id: one.id.to_string(),
            name: one.name.clone(),
            color: one.color.clone(),
            archived: one.archived,
        })
        .collect()
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FolderCard {
    id: String,
    name: String,
    parent: Option<String>,
    icon: Option<String>,
    color: Option<String>,
}

pub fn folders(state: &State, record: &Installed) -> Vec<FolderCard> {
    let mut folders: Vec<&Folder> = state
        .folders
        .values()
        .filter(|one| folder_reached(state, record, one.id))
        .collect();
    folders.sort_by(|one, other| (&one.order, one.id).cmp(&(&other.order, other.id)));
    folders
        .into_iter()
        .map(|one| FolderCard {
            id: one.id.to_string(),
            name: one.name.clone(),
            parent: one
                .parent
                .filter(|up| folder_reached(state, record, *up))
                .map(|up| up.to_string()),
            icon: one.icon.clone(),
            color: one.color.clone(),
        })
        .collect()
}

fn folder_reached(state: &State, record: &Installed, id: FolderId) -> bool {
    let up = folders_up(state, Some(id));
    let common = Kind {
        diary: false,
        seen: Seen::Visible,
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
