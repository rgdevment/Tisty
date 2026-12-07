use serde_json::{Value, json};
use tisty_core::model::{Task, TaskId};
use tisty_core::{Event, Paths, State};

use super::asked::text;
use super::jsonrpc::mirrored;
use super::looking::{UNPATHED, gone, kept_here, named_task};
use super::resuming::whose;
use super::task_reading::clipped;
use super::{Refused, hitch, opened, when};

const TRAIL_SHOWN: usize = 40;
const TRAIL_SAID_UP_TO: usize = 300;
const TASK_READ_ONLY: [&str; 4] = ["ref", "full", "fields", "notes"];

pub(super) struct Trail {
    pub(super) pages: Vec<Value>,
    pub(super) earlier: usize,
    told: Vec<String>,
    hid: bool,
}

impl Trail {
    pub(super) fn of(state: &State, log: &[Event], task: &Task, me: &tisty_core::DeviceId) -> Self {
        let story = tisty_core::story::story(log, task.id);
        let earlier = story.pages.len().saturating_sub(TRAIL_SHOWN);
        let mut pages = Vec::new();
        let mut told = Vec::new();
        let mut hid = false;
        for page in &story.pages[earlier..] {
            let who = whose(state, &page.by, None, me).unwrap_or_else(|| "you".to_string());
            let Ok(Value::Object(mut kept)) = serde_json::to_value(page) else {
                continue;
            };
            kept.remove("by");
            let mut cut = false;
            for one in kept.values_mut() {
                if let Value::String(said) = one {
                    let unpathed = kept_here(said);
                    hid |= unpathed != *said;
                    let (shown, was_cut) = clipped(&unpathed, TRAIL_SAID_UP_TO);
                    cut |= was_cut;
                    *said = shown;
                }
            }
            if cut {
                kept.insert("cut".into(), json!(true));
            }
            kept.insert("at".into(), json!(when(page.at)));
            kept.insert("by".into(), json!(who));
            let chapter = kept
                .get("chapter")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let rest: serde_json::Map<String, Value> = kept
                .iter()
                .filter(|(key, _)| !matches!(key.as_str(), "n" | "at" | "by" | "chapter" | "cut"))
                .map(|(key, one)| (key.clone(), one.clone()))
                .collect();
            let rest = match rest.is_empty() {
                true => String::new(),
                false => format!(" {}", Value::Object(rest)),
            };
            let cut = match cut {
                true => " (cut)",
                false => "",
            };
            told.push(format!("({}, {who}) {chapter}{rest}{cut}", when(page.at)));
            pages.push(Value::Object(kept));
        }
        Self {
            pages,
            earlier,
            told,
            hid,
        }
    }

    pub(super) fn put(&self, whole: &mut Value) {
        if !self.pages.is_empty() {
            whole["trail"] = json!(self.pages);
        }
        if self.earlier > 0 {
            whole["trail_earlier"] = json!(self.earlier);
        }
        if self.hid {
            whole["unpathed"] = json!(UNPATHED);
        }
    }

    pub(super) fn size(&self) -> usize {
        let mut held = Value::Object(serde_json::Map::new());
        self.put(&mut held);
        self.told().chars().count() + held.to_string().chars().count()
    }

    pub(super) fn told(&self) -> String {
        if self.pages.is_empty() {
            return "\n\nIts trail holds nothing yet.".to_string();
        }
        let earlier = match self.earlier {
            0 => String::new(),
            n => format!(" ({n} earlier left out)"),
        };
        let hid = match self.hid {
            true => format!("\n{UNPATHED}"),
            false => String::new(),
        };
        format!(
            "\n\nIts trail, latest {}{earlier}:\n{}{hid}",
            self.pages.len(),
            self.told.join("\n")
        )
    }
}

pub(super) fn read(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(
            "`view: \"trail\"` is a task's history: send its `task` id.".into(),
        ));
    };
    if let Some(stray) = TASK_READ_ONLY.iter().find(|key| args.get(**key).is_some()) {
        return Err(Refused::Tool(format!(
            "`{stray}` shapes a task's own read, not its trail: send it without `view`."
        )));
    }
    let (state, store) = opened(paths)?;
    let held = said
        .parse::<TaskId>()
        .ok()
        .and_then(|id| state.tasks.get(&id));
    let Some(task) = held.filter(|one| !one.folded()) else {
        return Err(match held.filter(|one| one.hidden && !one.is_dropped()) {
            Some(_) => Refused::Tool(format!(
                "no task here has the id {said}. Look it up again with `workspace_search`."
            )),
            None => gone(&state, &said),
        });
    };
    let log = store.read_all().map_err(hitch)?;
    let trail = Trail::of(&state, &log, task, store.device());
    let mut whole = json!({ "id": task.id.to_string(), "title": task.title });
    trail.put(&mut whole);
    Ok(mirrored(
        format!("{}{}", named_task(&state, task), trail.told()),
        whole,
    ))
}
