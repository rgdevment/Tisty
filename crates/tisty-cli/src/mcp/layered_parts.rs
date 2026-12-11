use serde_json::{Map, Value, json};
use tisty_core::model::{RecordKind, StepStage, Task, TaskId};
use tisty_core::mother::{PartLine, Unpublished, Waiting};
use tisty_core::up_next::{Ahead, InLine};

use super::{Reading, Refs, Shown, Told, record_label, record_rank, record_stage, step_stage};
use crate::mcp::saying::{left_open, not_published};

const WAITING: &str = "waiting on the person";
// A part's pull requests read from its mother, open ones first, within one allowance that narrows with the records.
const PART_PRS_SHOWN: usize = 5;
const PARTS_PRS_SHOWN: usize = 8;
// The parts ready to be said done named beside up next; the rest are counted.
const READY_NAMED: usize = 5;

fn part_prs(part: &Task, room: &mut usize) -> (Vec<String>, Vec<Value>, usize) {
    let refs = Refs::of(part);
    let mut prs: Vec<_> = part
        .records
        .iter()
        .filter(|one| one.kind == RecordKind::Pr)
        .collect();
    prs.sort_by_key(|one| (record_rank(one.stage), std::cmp::Reverse(one.at)));
    let listed = PART_PRS_SHOWN.min(*room).min(prs.len());
    *room -= listed;
    let left = prs.len() - listed;
    let (said, kept) = prs
        .into_iter()
        .take(listed)
        .map(|one| {
            let mut kept = json!({
                "ref": refs.of_id(one.id),
                "title": one.title,
                "stage": record_stage(one.stage),
            });
            let mut said = format!(
                "{} {} [{}] {}",
                if one.is_branch() { "branch" } else { "PR" },
                refs.of_id(one.id),
                record_label(one),
                one.title
            );
            if let Some(url) = &one.url {
                kept["url"] = json!(url);
                said.push_str(&format!(" — {url}"));
            }
            if one.is_branch() {
                kept["published"] = json!("branch");
            }
            (said, kept)
        })
        .unzip();
    (said, kept, left)
}

fn waiting_word(waiting: Waiting) -> &'static str {
    match waiting {
        Waiting::SaidDone => "said done",
        Waiting::SaidNotDoing => "said not doing",
    }
}

fn part_line(line: &PartLine, room: &mut usize) -> (String, Value) {
    let part = line.part;
    let stage = step_stage(line.stage);
    let mut kept = json!({
        "id": part.id.to_string(),
        "title": part.title,
        "status": part.status,
        "stage": stage,
        "for": if line.agents { "agent" } else { "person" },
    });
    let mut said = Vec::new();
    if line.steps.all > 0 {
        kept["steps"] = json!(format!("{}/{}", line.steps.done, line.steps.all));
        let not_said = if line.say_done { ", not said done" } else { "" };
        said.push(format!(
            "{} of {} steps{not_said}",
            line.steps.done, line.steps.all
        ));
    }
    if line.say_done {
        kept["say_done"] = json!(true);
    }
    // An open issue is counted on its own just below, so it is not told twice.
    let unpublished = Unpublished {
        issues: 0,
        ..line.unpublished
    };
    if unpublished.any() {
        kept["not_published"] = left_open(unpublished);
        said.push(format!(
            "said done, not published: {}",
            not_published(unpublished)
        ));
    }
    for (key, n, word) in [
        ("failed", line.failed, "failed PR(s)"),
        ("issues", line.issues, "open issue(s)"),
        ("important", line.important, "marked important"),
    ] {
        if n > 0 {
            kept[key] = json!(n);
            said.push(format!("{n} {word}"));
        }
    }
    if !line.agents {
        said.push("for the person".into());
    }
    if let Some(waiting) = line.waiting {
        kept["waiting"] = json!(waiting_word(waiting));
        said.push(match unpublished.any() {
            true => WAITING.to_string(),
            false => format!("{}, {WAITING}", waiting_word(waiting)),
        });
    }
    let mut told = format!("\n- part {} [{stage}] {}", part.id, part.title);
    if !said.is_empty() {
        told.push_str(&format!(" — {}", said.join("; ")));
    }
    let (prs, kept_prs, left) = part_prs(part, room);
    for one in &prs {
        told.push_str(&format!("\n  {one}"));
    }
    if left > 0 {
        told.push_str(&format!("\n  ({left} more PR(s) in the part's own index)"));
        kept["prs_left"] = json!(left);
    }
    if !kept_prs.is_empty() {
        kept["prs"] = json!(kept_prs);
    }
    (told, kept)
}

impl Reading<'_> {
    // Alerting parts, the one up next and a part said done but not published always come; the open rest fill what the steps left.
    pub(super) fn parts(
        &self,
        lines: &[PartLine],
        named: Option<TaskId>,
        shown: Shown,
        room: usize,
        told: &mut Told,
    ) {
        if lines.is_empty() {
            return;
        }
        let ended = |stage| lines.iter().filter(|one| one.stage == stage).count();
        let (done, discarded) = (ended(StepStage::Done), ended(StepStage::Discarded));
        let discarded_said = match discarded {
            0 => String::new(),
            n => format!(", {n} discarded"),
        };
        told.text.push_str(&format!(
            "\n\nParts, {done} of {} done{discarded_said}; `workspace_read` with a part's id reads it:",
            lines.len()
        ));
        let mut kept = Vec::new();
        let mut left = Map::new();
        let mut open_shown = 0;
        let mut prs_room = PARTS_PRS_SHOWN.min(shown.open_records / 3);
        let mut count = |key: &str| {
            let held = left.entry(key).or_insert(json!(0));
            *held = json!(held.as_u64().unwrap_or(0) + 1);
        };
        for line in lines {
            let listed = match () {
                () if line.alert() || named == Some(line.part.id) || line.unpublished.any() => true,
                () if line.part.is_open() && open_shown < room => {
                    open_shown += 1;
                    true
                }
                () if line.part.is_open() => {
                    count("open");
                    false
                }
                () if shown.closed_parts => true,
                () => {
                    count(step_stage(line.stage));
                    false
                }
            };
            if listed {
                let (said, one) = part_line(line, &mut prs_room);
                told.text.push_str(&said);
                kept.push(one);
            }
        }
        if !left.is_empty() {
            let named: Vec<String> = left.iter().map(|(key, n)| format!("{n} {key}")).collect();
            told.text.push_str(&format!(
                "\n({} not listed here; `full: true` lists every part.)",
                named.join(", ")
            ));
            told.whole.insert("parts_left".into(), Value::Object(left));
        }
        told.whole.insert("parts".into(), json!(kept));
    }

    /// Beside up next, the parts with every step ticked that wait only on the agent's word, so
    /// one behind real work is not forgotten.
    pub(super) fn ready_to_say_done(
        &self,
        lines: &[PartLine],
        ahead: Option<InLine>,
        told: &mut Told,
    ) {
        if !self.task.is_open() {
            return;
        }
        let up = ahead.and_then(|one| match one.what {
            Ahead::Part(id) => Some(id),
            Ahead::Step(_) => None,
        });
        let ready: Vec<&PartLine> = lines
            .iter()
            .filter(|one| one.say_done && Some(one.part.id) != up)
            .collect();
        if ready.is_empty() {
            return;
        }
        let named: Vec<String> = ready
            .iter()
            .take(READY_NAMED)
            .map(|one| format!("part {} {:?}", one.part.id, one.part.title))
            .collect();
        let more = match ready.len().saturating_sub(READY_NAMED) {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        told.text.push_str(&format!(
            "\nReady to say done, every step ticked: {}{more}; `task_resolve` each once its \
             work is proven.",
            named.join(", ")
        ));
        told.whole.insert(
            "ready_to_say_done".into(),
            json!(
                ready
                    .iter()
                    .take(READY_NAMED)
                    .map(|one| json!({ "part": one.part.id.to_string(), "title": one.part.title }))
                    .collect::<Vec<_>>()
            ),
        );
        if ready.len() > READY_NAMED {
            told.whole.insert(
                "ready_to_say_done_left".into(),
                json!(ready.len() - READY_NAMED),
            );
        }
    }

    /// Counted from the parts on every read, beside the state the lead wrote, so a state that
    /// says more than the parts do shows.
    pub(super) fn parts_closed(&self, lines: &[PartLine], told: &mut Told) {
        if lines.is_empty() || !self.task.is_open() {
            return;
        }
        let closed = lines.iter().filter(|one| !one.part.is_open()).count();
        let said = lines
            .iter()
            .filter(|one| one.waiting == Some(Waiting::SaidDone))
            .count();
        let ready = lines.iter().filter(|one| one.say_done).count();
        let mut counts = json!({ "closed": closed, "of": lines.len() });
        let mut text = format!("\nParts: {closed} of {} closed", lines.len());
        if said > 0 {
            counts["said_done"] = json!(said);
            text.push_str(&format!(", {said} said done"));
        }
        if ready > 0 {
            counts["say_done"] = json!(ready);
            text.push_str(&format!(", {ready} ready to say done"));
        }
        told.text.push_str(&format!("{text}."));
        told.whole.insert("parts_count".into(), counts);
    }
}
