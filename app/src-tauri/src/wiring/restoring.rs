use serde_json::Value;

use super::json;

// With no copy to ask, the key may have been the person's, so it stays.
pub fn had(before: Option<&str>, key: &str) -> bool {
    match before {
        None => true,
        Some(text) if text.trim().is_empty() => false,
        Some(text) if !json::valid(text) => true,
        Some(text) => {
            let raw = text.as_bytes();
            json::opens(raw).is_none_or(|root| json::member(raw, root, key).is_some())
        }
    }
}

pub fn pruned(text: String, key: &str, before: Option<&str>) -> String {
    if had(before, key) || !bare(&text, key) {
        return text;
    }
    json::unset_top(&text, key).unwrap_or(text)
}

fn bare(text: &str, key: &str) -> bool {
    let raw = text.as_bytes();
    let found = json::opens(raw).and_then(|root| json::member(raw, root, key));
    found.is_some_and(|it| {
        let (from, to) = it.value;
        raw.get(from) == Some(&b'{') && text[from + 1..to - 1].trim().is_empty()
    })
}

pub fn left(now: &str, before: Option<&str>, lined: bool, stays: bool) -> Option<String> {
    match before {
        Some(was) if was.trim().is_empty() && emptied(now) => stays.then(|| was.to_string()),
        Some(was) if alike(now, was, lined) => Some(was.to_string()),
        _ => Some(now.to_string()),
    }
}

fn emptied(text: &str) -> bool {
    if text.trim().is_empty() {
        return true;
    }
    match json::value(text) {
        Some(Value::Object(doc)) => doc.keys().all(|key| key == "version"),
        Some(Value::Array(all)) => all.is_empty(),
        _ => false,
    }
}

fn alike(one: &str, other: &str, lined: bool) -> bool {
    match lined {
        true => lines(one).eq(lines(other)),
        false => json::tokens(one) == json::tokens(other),
    }
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty() && *line != "[]")
}
