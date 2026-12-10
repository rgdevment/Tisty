use serde_json::{Value, json};
use tisty_core::{Paths, State, TaskId};

use super::read_as::note;

const DONE: [&str; 3] = ["completed", "complete", "finished"];
const NOT_DOING: [&str; 5] = ["cancelled", "canceled", "wont_do", "won't_do", "won't do"];

pub(super) fn as_meant(paths: &Paths, name: &str, mut args: Value) -> Value {
    aliased(name, &mut args);
    recorded(name, &mut args);
    projected(name, &mut args);
    let keys = task_keys(name);
    if keys.iter().any(|key| unread_task(&args, key)) {
        if let Ok((state, _)) = super::opened(paths) {
            for key in keys {
                titled(&state, name, key, &mut args);
            }
        }
    }
    args
}

fn aliased(name: &str, args: &mut Value) {
    let (key, read): (&str, fn(&str) -> Option<&'static str>) = match name {
        "task_resolve" => ("outcome", |said| {
            let said = said.trim().to_ascii_lowercase();
            if DONE.contains(&said.as_str()) {
                Some("done")
            } else if NOT_DOING.contains(&said.as_str()) {
                Some("not_doing")
            } else {
                None
            }
        }),
        "doc_edit_table" => ("action", |said| {
            (said.trim() == "set_cell").then_some("set")
        }),
        _ => return,
    };
    let Some(said) = args.get(key).and_then(Value::as_str).map(str::to_string) else {
        return;
    };
    if let Some(meant) = read(&said) {
        args[key] = json!(meant);
        note(format!("`{key}: \"{said}\"` as \"{meant}\""));
    }
}

fn recorded(name: &str, args: &mut Value) {
    if name != "task_note" {
        return;
    }
    let Some(record) = args.get_mut("record").and_then(Value::as_object_mut) else {
        return;
    };
    if !record.contains_key("title")
        && let Some(body) = record.remove("body")
    {
        record.insert("title".into(), body);
        note("`record.body` as its `title` (the note's `body` says why)".into());
    }
    let new = !record.contains_key("url") && !record.contains_key("ref");
    if !record.contains_key("stage") && record.contains_key("kind") && new {
        record.insert("stage".into(), json!("open"));
        note("a new `record` without `stage` as \"open\"".into());
    }
}

fn projected(name: &str, args: &mut Value) {
    let project = args.get("mode").and_then(Value::as_str) == Some("project");
    if name != "workspace_search" || !project || args.get("part_of").is_some() {
        return;
    }
    if let Some(query) = args.as_object_mut().and_then(|all| all.remove("query")) {
        args["part_of"] = query;
        note("`query` as the parent task, `part_of`".into());
    }
}

fn task_keys(name: &str) -> &'static [&'static str] {
    match name {
        "task_update" => &["task", "part_of"],
        "task_create" => &["part_of"],
        "task_edit_steps" => &["task", "to"],
        "task_note" | "task_resolve" | "workspace_read" | "file_transfer" => &["task"],
        "workspace_search" => &["part_of"],
        _ => &[],
    }
}

fn unread_task(args: &Value, key: &str) -> bool {
    args.get(key)
        .and_then(Value::as_str)
        .is_some_and(|said| !said.trim().is_empty() && said.trim().parse::<TaskId>().is_err())
}

fn titled(state: &State, name: &str, key: &str, args: &mut Value) {
    let Some(said) = args.get(key).and_then(Value::as_str).map(str::to_string) else {
        return;
    };
    if !unread_task(args, key) || super::mistaken::named_document(state, said.trim()).is_some() {
        return;
    }
    if let Some(id) = only_one_called(state, &said, reads_only(name)) {
        args[key] = json!(id.to_string());
        note(format!("`{key}: {said:?}` as the one task titled so"));
    }
}

// A write on a title that an archived task shares could land on the wrong one, so it waits for the id.
fn only_one_called(state: &State, said: &str, reading: bool) -> Option<TaskId> {
    let wanted = tisty_core::text::folded(said.trim());
    let alike: Vec<_> = state
        .tasks
        .values()
        .filter(|one| !one.folded() && tisty_core::text::folded(one.title.trim()) == wanted)
        .collect();
    match alike.as_slice() {
        [one] if reading || one.is_open() => Some(one.id),
        _ => None,
    }
}

fn reads_only(name: &str) -> bool {
    matches!(name, "workspace_read" | "workspace_search")
}
