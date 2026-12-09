use serde_json::{Value, json};
use tisty_core::model::{Task, TaskId};
use tisty_core::{Event, Paths, State};

use super::asked::text;
use super::jsonrpc::mirrored;
use super::layer_refs::Refs;
use super::looking::{UNPATHED, gone, kept_here, named_task};
use super::resuming::whose;
use super::task_reading::clipped;
use super::{Refused, hitch, opened, when};

const TRAIL_SHOWN: usize = 40;
const TRAIL_SAID_UP_TO: usize = 300;
#[path = "trail_said.rs"]
mod said;

const TASK_READ_ONLY: [&str; 4] = ["ref", "full", "fields", "notes"];

pub(super) struct Trail {
    pub(super) pages: Vec<Value>,
    pub(super) earlier: usize,
    later: usize,
    told: Vec<String>,
    hid: bool,
}

// A link written before keys were refused may still carry one before its host; the trail never repeats it.
fn unnamed(kept: &mut serde_json::Map<String, Value>) {
    if let Some(Value::String(url)) = kept.get_mut("url") {
        *url = said::bare(url);
    }
    for change in kept
        .get_mut("changes")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        if change.get("field").and_then(Value::as_str) != Some("url") {
            continue;
        }
        for side in ["from", "to"] {
            if let Some(Value::String(url)) = change.get_mut(side) {
                *url = said::bare(url);
            }
        }
    }
}

impl Trail {
    pub(super) fn of(
        state: &State,
        log: &[Event],
        task: &Task,
        me: &tisty_core::DeviceId,
        later: usize,
    ) -> Self {
        let story = tisty_core::story::story(log, task.id);
        let end = story.pages.len().saturating_sub(later);
        let earlier = end.saturating_sub(TRAIL_SHOWN);
        let refs = Refs::of(task);
        let named = |id: ulid::Ulid| Some(refs.of_id(id)).filter(|one| !one.is_empty());
        let mut pages = Vec::new();
        let mut told = Vec::new();
        let mut hid = false;
        for page in &story.pages[earlier..end] {
            let who = whose(state, &page.by, page.via.as_deref(), me)
                .unwrap_or_else(|| "you".to_string());
            let Ok(Value::Object(mut kept)) = serde_json::to_value(page) else {
                continue;
            };
            kept.remove("by");
            kept.remove("via");
            unnamed(&mut kept);
            let step = page.step.and_then(&named);
            let record = page.record.and_then(&named);
            if let Some(one) = &step {
                kept.insert("step".into(), json!(one));
            }
            if let Some(one) = &record {
                kept.insert("record".into(), json!(one));
            }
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
            let (sentence, sentence_cut) = clipped(
                &kept_here(&said::said(state, &page.chapter))
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
                TRAIL_SAID_UP_TO,
            );
            let on = match (&record, &step) {
                (Some(one), _) | (None, Some(one)) => format!("{one} "),
                (None, None) => String::new(),
            };
            let now = match (page.stage, &step) {
                (Some(stage), Some(one)) if !said::moves_its_step(&page.chapter) => {
                    format!(" ({one} now {})", said::stage_said(stage))
                }
                _ => String::new(),
            };
            let cut = match cut || sentence_cut {
                true => " (cut)",
                false => "",
            };
            let undoing = match page.undoing {
                true => "undid: ",
                false => "",
            };
            told.push(format!(
                "({}, {who}) {on}{undoing}{sentence}{now}{cut}",
                when(page.at)
            ));
            pages.push(Value::Object(kept));
        }
        Self {
            pages,
            earlier,
            later: later.min(story.pages.len()),
            told,
            hid,
        }
    }

    fn cursor_before(&self) -> usize {
        self.later + self.pages.len()
    }

    pub(super) fn put(&self, whole: &mut Value) {
        if !self.pages.is_empty() {
            whole["trail"] = json!(self.pages);
        }
        if self.earlier > 0 {
            whole["trail_earlier"] = json!(self.earlier);
            whole["trail_cursor"] = json!(self.cursor_before());
        }
        if self.later > 0 {
            whole["trail_later"] = json!(self.later);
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
        if self.pages.is_empty() && self.later > 0 {
            return format!(
                "\n\nIts trail holds {} change(s), none before those.",
                self.later
            );
        }
        if self.pages.is_empty() {
            return "\n\nIts trail holds nothing yet.".to_string();
        }
        let earlier = match self.earlier {
            0 => String::new(),
            n => format!(
                " ({n} earlier left out: `view: \"trail\"` with `cursor: {}` brings the ones before)",
                self.cursor_before()
            ),
        };
        let latest = match self.later {
            0 => format!("latest {}", self.pages.len()),
            n => format!("{} before the latest {n}", self.pages.len()),
        };
        let hid = match self.hid {
            true => format!("\n{UNPATHED}"),
            false => String::new(),
        };
        format!(
            "\n\nIts trail, {latest}{earlier}:\n{}{hid}",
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
    let later = match args.get("cursor") {
        None => 0,
        Some(said) => said
            .as_u64()
            .and_then(|one| usize::try_from(one).ok())
            .ok_or_else(|| {
                Refused::Tool(
                    "`cursor` on a trail is how many of its latest changes to skip, a whole \
                     number: the trail names the one to send."
                        .into(),
                )
            })?,
    };
    let log = store.read_all().map_err(hitch)?;
    let trail = Trail::of(&state, &log, task, store.device(), later);
    let mut whole = json!({ "id": task.id.to_string(), "title": task.title });
    trail.put(&mut whole);
    Ok(mirrored(
        format!("{}{}", named_task(&state, task), trail.told()),
        whole,
    ))
}
