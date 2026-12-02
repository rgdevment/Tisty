use std::collections::BTreeMap;
use std::ops::Range;

use crate::State;
use crate::model::TaskId;

const TASK: &str = tisty_markdown::refs::TASK;
const HTML_LINK: &str = "<a href=\"tisty:task/";
const HTML_END: &str = "</a>";

pub const OUT_OF_SIGHT: &str = "a task out of sight";

struct Spot {
    label: Range<usize>,
    id: String,
}

pub fn in_sight(state: &State, id: &str) -> bool {
    id.parse::<TaskId>()
        .ok()
        .and_then(|id| state.tasks.get(&id))
        .is_some_and(|task| !task.folded())
}

fn spots(text: &str) -> Vec<Spot> {
    let mut all: Vec<Spot> = linked(text).chain(anchored(text)).collect();
    all.sort_by_key(|one| one.label.start);
    all
}

fn linked(text: &str) -> impl Iterator<Item = Spot> + '_ {
    let opening = format!("]({TASK}");
    text.match_indices(opening.as_str())
        .map(|(at, _)| at)
        .collect::<Vec<_>>()
        .into_iter()
        .filter_map(move |at| {
            let from = at + opening.len();
            let id_len = text[from..].find(|c: char| !c.is_ascii_alphanumeric())?;
            if id_len == 0 || !text[from + id_len..].starts_with(')') {
                return None;
            }
            Some(Spot {
                label: label_start(&text[..at])?..at,
                id: text[from..from + id_len].to_string(),
            })
        })
}

fn label_start(before: &str) -> Option<usize> {
    let bytes = before.as_bytes();
    let mut at = bytes.len();
    let mut inner = 0;
    while at > 0 {
        at -= 1;
        match bytes[at] {
            b'\n' if at > 0 && bytes[at - 1] == b'\n' => return None,
            b']' if !escaped(bytes, at) => inner += 1,
            b'[' if !escaped(bytes, at) && inner > 0 => inner -= 1,
            b'[' if !escaped(bytes, at) => return Some(at + 1),
            _ => {}
        }
    }
    None
}

fn escaped(bytes: &[u8], at: usize) -> bool {
    bytes[..at]
        .iter()
        .rev()
        .take_while(|one| **one == b'\\')
        .count()
        % 2
        == 1
}

fn anchored(text: &str) -> impl Iterator<Item = Spot> + '_ {
    text.match_indices(HTML_LINK).filter_map(|(at, _)| {
        let from = at + HTML_LINK.len();
        let id_len = text[from..].find('"')?;
        let rest = &text[from + id_len..];
        let start = from + id_len + rest.find('>')? + 1;
        let end = start + text[start..].find(HTML_END)?;
        Some(Spot {
            label: start..end,
            id: text[from..from + id_len].to_string(),
        })
    })
}

pub fn masked(state: &State, text: &str) -> Option<String> {
    let hidden: Vec<Spot> = spots(text)
        .into_iter()
        .filter(|one| !in_sight(state, &one.id) && text[one.label.clone()] != *OUT_OF_SIGHT)
        .collect();
    if hidden.is_empty() {
        return None;
    }
    let mut out = text.to_string();
    for one in hidden.iter().rev() {
        out.replace_range(one.label.clone(), OUT_OF_SIGHT);
    }
    Some(out)
}

pub fn unmasked(state: &State, sent: &str, was: &str) -> Option<String> {
    let mut named: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for one in spots(was) {
        if !in_sight(state, &one.id) {
            named
                .entry(one.id.to_ascii_uppercase())
                .or_default()
                .push(&was[one.label.clone()]);
        }
    }
    if named.is_empty() {
        return None;
    }
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut back: Vec<(Range<usize>, &str)> = Vec::new();
    for one in spots(sent) {
        if sent[one.label.clone()] != *OUT_OF_SIGHT {
            continue;
        }
        let id = one.id.to_ascii_uppercase();
        let Some(labels) = named.get(&id) else {
            continue;
        };
        let turn = seen.entry(id).or_default();
        back.push((one.label, labels[(*turn).min(labels.len() - 1)]));
        *turn += 1;
    }
    if back.is_empty() {
        return None;
    }
    let mut out = sent.to_string();
    for (at, label) in back.iter().rev() {
        out.replace_range(at.clone(), label);
    }
    Some(out)
}

#[cfg(test)]
#[path = "out_of_sight_test.rs"]
mod tests;
