use serde_json::{Value, json};
use tisty_core::model::{Task, TaskId};
use tisty_core::{Event, Paths, State};

use super::asked::text;
use super::jsonrpc::mirrored;
use super::looking::{gone, named_task};
use super::resuming::whose;
use super::{Refused, hitch, opened, when};

const TRAIL_SHOWN: usize = 40;

pub(super) struct Trail {
    pub(super) pages: Vec<Value>,
    pub(super) earlier: usize,
    told: Vec<String>,
}

impl Trail {
    pub(super) fn of(state: &State, log: &[Event], task: &Task, me: &tisty_core::DeviceId) -> Self {
        let story = tisty_core::story::story(log, task.id);
        let earlier = story.pages.len().saturating_sub(TRAIL_SHOWN);
        let mut pages = Vec::new();
        let mut told = Vec::new();
        for page in &story.pages[earlier..] {
            let who = whose(state, &page.by, None, me).unwrap_or_else(|| "you".to_string());
            let Ok(Value::Object(mut kept)) = serde_json::to_value(page) else {
                continue;
            };
            kept.remove("by");
            kept.insert("at".into(), json!(when(page.at)));
            kept.insert("by".into(), json!(who));
            let chapter = kept
                .get("chapter")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let rest: serde_json::Map<String, Value> = kept
                .iter()
                .filter(|(key, _)| !matches!(key.as_str(), "n" | "at" | "by" | "chapter"))
                .map(|(key, one)| (key.clone(), one.clone()))
                .collect();
            let rest = match rest.is_empty() {
                true => String::new(),
                false => format!(" {}", Value::Object(rest)),
            };
            told.push(format!("({}, {who}) {chapter}{rest}", when(page.at)));
            pages.push(Value::Object(kept));
        }
        Self {
            pages,
            earlier,
            told,
        }
    }

    pub(super) fn put(&self, whole: &mut Value) {
        if !self.pages.is_empty() {
            whole["trail"] = json!(self.pages);
        }
        if self.earlier > 0 {
            whole["trail_earlier"] = json!(self.earlier);
        }
    }

    pub(super) fn told(&self) -> String {
        if self.pages.is_empty() {
            return "\n\nIts trail holds nothing yet.".to_string();
        }
        let earlier = match self.earlier {
            0 => String::new(),
            n => format!(" ({n} earlier left out)"),
        };
        format!(
            "\n\nIts trail, latest {}{earlier}:\n{}",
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
    let (state, store) = opened(paths)?;
    let task = said
        .parse::<TaskId>()
        .ok()
        .and_then(|id| state.tasks.get(&id))
        .filter(|one| !one.folded())
        .ok_or_else(|| gone(&state, &said))?;
    let log = store.read_all().map_err(hitch)?;
    let trail = Trail::of(&state, &log, task, store.device());
    let mut whole = json!({ "id": task.id.to_string(), "title": task.title });
    trail.put(&mut whole);
    Ok(mirrored(
        format!("{}{}", named_task(&state, task), trail.told()),
        whole,
    ))
}
