use serde_json::Value;

use super::Refused;

pub(super) fn not_yet(what: &str) -> Refused {
    Refused::Tool(format!(
        "{what} is not open in this version of Tisty yet, so nothing was written. Do it the way \
         that works today, or tell the person what you would do."
    ))
}

/// Parts of the surface the store does not take from an agent yet: each is turned away whole.
pub(super) fn wired(name: &str, args: &Value) -> Result<(), Refused> {
    match name {
        "task_create" => not_repeating(args),
        "task_resolve" if args.get("outcome").and_then(Value::as_str) == Some("withdraw") => {
            Err(not_yet("`withdraw` on `task_resolve`"))
        }
        "task_edit_steps"
            if args.get("action").and_then(Value::as_str) == Some("move")
                || args.get("before").is_some()
                || args.get("after").is_some() =>
        {
            Err(not_yet("Placing steps with `move`, `before` or `after`"))
        }
        _ => Ok(()),
    }
}

fn not_repeating(args: &Value) -> Result<(), Refused> {
    let items = ["tasks", "parts"]
        .into_iter()
        .filter_map(|key| args.get(key).and_then(Value::as_array))
        .flatten();
    let repeats = |one: &Value| one.get("repeat").is_some() || one.get("until").is_some();
    match repeats(args) || items.into_iter().any(repeats) {
        true => Err(not_yet("`repeat` on `task_create`")),
        false => Ok(()),
    }
}
