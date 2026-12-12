use super::*;
use serde_json::{Value, json};

fn raw(tool_response: Value, outcome: &str, cwd: &Path) -> Vec<u8> {
    json!({
        "cwd": cwd.to_str().unwrap(),
        "tool_input": { "outcome": outcome, "task": "01M9KH1KJPQJAA4VGG0TXRR9Z8", "body": "Done." },
        "tool_response": tool_response,
    })
    .to_string()
    .into_bytes()
}

fn paths(root: &Path) -> Paths {
    Paths::new(root.join("data"), root.join("config"))
}

fn fine() -> Value {
    json!({ "content": [{ "type": "text", "text": "Said done." }] })
}

#[test]
fn only_a_task_resolve_is_looked_at() {
    let tmp = tempfile::tempdir().unwrap();
    let heard = raw(fine(), "done", tmp.path());
    assert_eq!(after(&paths(tmp.path()), "task_note", &heard), None);
    assert_eq!(after(&paths(tmp.path()), "workspace_read", &heard), None);
}

#[test]
fn a_refused_call_or_another_outcome_says_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let refused = raw(json!({ "isError": true }), "done", tmp.path());
    assert_eq!(after(&paths(tmp.path()), RESOLVES, &refused), None);
    for outcome in ["not_doing", "reopen", "withdraw"] {
        let heard = raw(fine(), outcome, tmp.path());
        assert_eq!(
            after(&paths(tmp.path()), RESOLVES, &heard),
            None,
            "{outcome}"
        );
    }
}

#[test]
fn a_call_that_names_no_task_or_no_folder_says_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let no_task = json!({ "cwd": tmp.path().to_str().unwrap(),
        "tool_input": { "outcome": "done" }, "tool_response": fine() });
    assert_eq!(
        after(&paths(tmp.path()), RESOLVES, no_task.to_string().as_bytes()),
        None
    );
    let gone = tmp.path().join("not-here");
    let heard = raw(fine(), "done", &gone);
    assert_eq!(after(&paths(tmp.path()), RESOLVES, &heard), None);
}

#[test]
fn a_folder_that_is_not_a_repo_says_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let heard = raw(fine(), "done", tmp.path());
    assert_eq!(after(&paths(tmp.path()), RESOLVES, &heard), None);
}
