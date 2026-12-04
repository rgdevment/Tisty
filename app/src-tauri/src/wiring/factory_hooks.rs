use serde_json::Value;

use super::super::files::{self, Read};
use super::super::hook_clients::Wired;
use super::super::json;
use super::super::places::Place;
use super::super::user_hooks::ANY_HOOK;
use super::{HOOKS, Kind, Shadow, Why, ours};

const SETTINGS: &str = "~/.factory/settings.json";
const LEGACY: &str = "~/.factory/hooks/hooks.json";

pub(super) fn shadows(kind: Kind, text: &str, place: &Place, events: &[&str]) -> Option<Shadow> {
    if kind != Kind::Factory {
        return None;
    }
    let fresh = kind
        .file(place)
        .is_some_and(|at| matches!(files::read(&at), Read::Missing));
    let legacy = place
        .resolve(LEGACY)
        .is_some_and(|at| !matches!(files::read(&at), Read::Missing));
    if fresh && legacy {
        return Some(shadow(Why::Legacy, ""));
    }
    let doc = json::value(text).and_then(|doc| doc.as_object().cloned());
    let doc = doc.unwrap_or_default();
    let settings = match place.resolve(SETTINGS).map(|at| files::read(&at)) {
        Some(Read::Text(text)) => text,
        _ => String::new(),
    };
    let emptied: Vec<&str> = events
        .iter()
        .copied()
        .filter(|event| {
            doc.get(*event)
                .and_then(Value::as_array)
                .is_some_and(Vec::is_empty)
        })
        .collect();
    let foreign: Vec<&str> = events
        .iter()
        .copied()
        .filter(|event| {
            !held_by_person(kind, doc.get(*event)) && foreign_in(kind, &settings, event)
        })
        .collect();
    match (emptied.is_empty(), foreign.is_empty()) {
        (false, _) => Some(shadow(Why::Emptied, &emptied.join(", "))),
        (true, false) => Some(shadow(Why::Settings, &foreign.join(", "))),
        (true, true) => None,
    }
}

fn shadow(why: Why, event: &str) -> Shadow {
    Shadow {
        why,
        event: event.to_string(),
    }
}

fn held_by_person(kind: Kind, listed: Option<&Value>) -> bool {
    match listed {
        None => false,
        Some(Value::Array(groups)) => groups.iter().any(|group| foreign(kind, group)),
        Some(_) => true,
    }
}

fn foreign_in(kind: Kind, settings: &str, event: &str) -> bool {
    let groups =
        json::value(settings).and_then(|doc| doc.get(HOOKS)?.get(event)?.as_array().cloned());
    groups
        .unwrap_or_default()
        .iter()
        .any(|group| foreign(kind, group))
}

fn foreign(kind: Kind, group: &Value) -> bool {
    let runs: Vec<&Value> = match group.get(HOOKS).and_then(Value::as_array) {
        Some(inner) => inner.iter().collect(),
        None => vec![group],
    };
    let mark = kind.mark();
    runs.iter()
        .any(|run| !ours(run, &mark) && !ours(run, ANY_HOOK))
}

pub(super) fn emptied_lists_gone(
    was: &str,
    now: String,
    events: &[&str],
    kept: &[&str],
) -> Option<String> {
    let listed = |text: &str, event: &str| {
        json::value(text).and_then(|doc| doc.get(event)?.as_array().map(Vec::len))
    };
    let mut now = now;
    for event in events.iter().filter(|event| !kept.contains(event)) {
        let held = listed(was, event).is_some_and(|len| len > 0);
        if held && listed(&now, event) == Some(0) {
            now = json::unset_top(&now, event)?;
        }
    }
    Some(now)
}

#[cfg(test)]
#[path = "factory_hooks_test.rs"]
mod tests;
