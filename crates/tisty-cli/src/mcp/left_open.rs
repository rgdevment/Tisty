use serde_json::{Value, json};
use tisty_core::State;
use tisty_core::model::{Record, RecordKind, Task};

use super::layer_refs::Refs;

const TASKS_SHOWN: usize = 5;

/// Closed tasks whose records are still open: a merge seen later is what puts each one out.
pub(super) fn glance(state: &State) -> Option<(String, Value)> {
    let mut left: Vec<(&Task, Vec<&Record>)> = state
        .tasks
        .values()
        .filter(|task| !task.is_open() && !task.hidden)
        .map(|task| {
            let open = task
                .records
                .iter()
                .filter(|one| one.stage.open())
                .collect::<Vec<_>>();
            (task, open)
        })
        .filter(|(_, open)| !open.is_empty())
        .collect();
    if left.is_empty() {
        return None;
    }
    left.sort_by_key(|(_, open)| std::cmp::Reverse(open.iter().map(|one| one.at).max()));
    let all = left.len();
    let shown: Vec<(&Task, Vec<&Record>)> = left.into_iter().take(TASKS_SHOWN).collect();
    let named: Vec<String> = shown
        .iter()
        .map(|(task, open)| {
            let records: Vec<String> = open.iter().map(|one| record_said(one)).collect();
            format!("{:?} ({})", task.title, records.join(", "))
        })
        .collect();
    let more = match all > TASKS_SHOWN {
        true => format!(", and {} more", all - TASKS_SHOWN),
        false => String::new(),
    };
    let said = format!(
        "Closed with records still open: {}{more}. When you see where one ended, move it with \
         `task_note` on its task (`record` with its `url`, or its `ref` when it has none): a pull \
         request to «merged» or «discarded»; an issue or a pending item only to «discarded».",
        named.join(", ")
    );
    let sheet: Vec<Value> = shown
        .iter()
        .map(|(task, open)| {
            let refs = Refs::of(task);
            json!({
                "id": task.id.to_string(),
                "title": task.title,
                "records": open.iter().map(|one| {
                    let mut said = json!({
                        "ref": refs.of_id(one.id),
                        "kind": one.kind,
                        "stage": one.stage,
                    });
                    if let Some(url) = &one.url {
                        said["url"] = json!(url);
                    }
                    if let Some(branch) = &one.branch {
                        said["branch"] = json!(branch);
                    }
                    said
                }).collect::<Vec<_>>(),
            })
        })
        .collect();
    Some((said, json!(sheet)))
}

fn record_said(record: &Record) -> String {
    let kind = match record.kind {
        RecordKind::Pr if record.is_branch() => "branch",
        RecordKind::Pr => "pull request",
        RecordKind::Issue => "issue",
        RecordKind::Pending => "pending item",
    };
    match (&record.url, &record.branch) {
        (Some(url), _) => format!("{kind} {url}"),
        (None, Some(branch)) => format!("branch `{branch}`"),
        (None, None) => format!("{kind} {:?}", record.title),
    }
}
