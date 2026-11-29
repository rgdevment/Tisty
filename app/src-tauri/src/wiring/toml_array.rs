use std::ops::Range;

use toml_edit::{Document, Item, TableLike, Value};

use super::{BOM, faithful, notes, parsed};

pub fn reads_array(text: &str, key: &str, name: &str) -> Option<String> {
    let doc = parsed(text)?;
    let entry = doc
        .get(key)?
        .as_array()?
        .iter()
        .filter_map(::toml::Value::as_table)
        .find(|t| t.get("name").and_then(::toml::Value::as_str) == Some(name))?;
    entry.get("command")?.as_str().map(str::to_string)
}

pub fn holds_array(text: &str, key: &str, name: &str) -> bool {
    parsed(text).is_some_and(|doc| {
        doc.get(key)
            .and_then(::toml::Value::as_array)
            .is_some_and(|arr| {
                arr.iter()
                    .filter_map(::toml::Value::as_table)
                    .any(|t| t.get("name").and_then(::toml::Value::as_str) == Some(name))
            })
    })
}

pub fn sound_array(was: &str, now: &str, key: &str, name: &str) -> bool {
    let side = |text: &str| match text.trim().is_empty() {
        true => Some(::toml::Table::new()),
        false => others_array(text, key, name),
    };
    match (side(was), side(now)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

pub fn set_array(text: &str, key: &str, name: &str, command: &str) -> Option<String> {
    if !text.trim().is_empty() {
        parsed(text)?;
    }
    let now = match holds_array(text, key, name) {
        true => {
            let now = field_set_array(text, key, name, "command", Value::from(command))?;
            let now = match field_str(&now, key, name, "transport").as_deref() == Some("stdio") {
                true => now,
                false => field_set_array(&now, key, name, "transport", Value::from("stdio"))?,
            };
            match array_args(&now, key, name) == Some(vec!["mcp".to_string()]) {
                true => now,
                false => field_set_array(&now, key, name, "args", Value::from_iter(["mcp"]))?,
            }
        }
        false => append_or_replace_empty(text, key, name, command)?,
    };
    let sound = reads_array(&now, key, name).as_deref() == Some(command);
    (sound && rest_array(&now, key, name) == rest_array(text, key, name)).then_some(now)
}

pub fn repoint_array(text: &str, key: &str, name: &str, command: &str) -> Option<String> {
    reads_array(text, key, name)?;
    let now = spliced_array(text, key, name, "command", &Value::from(command))?;
    let sound = reads_array(&now, key, name).as_deref() == Some(command);
    (sound && rest_array(&now, key, name) == rest_array(text, key, name)).then_some(now)
}

pub fn unset_array(text: &str, key: &str, name: &str) -> Option<String> {
    if !holds_array(text, key, name) {
        return None;
    }
    let gone = |now: &String| {
        !holds_array(now, key, name)
            && others_array(now, key, name) == others_array(text, key, name)
    };
    let now = lines_cut_array(text, key, name).filter(gone).or_else(|| {
        array_removed(text, key, name)
            .filter(gone)
            .filter(|now| notes(now) == notes(text))
    })?;
    Some(match now.trim().is_empty() {
        true => String::new(),
        false => now,
    })
}

fn append_or_replace_empty(text: &str, key: &str, name: &str, command: &str) -> Option<String> {
    let body = text.strip_prefix(BOM).unwrap_or(text);
    if !body.trim().is_empty() {
        let doc = Document::parse(body).ok()?;
        match doc.get(key) {
            None | Some(Item::ArrayOfTables(_)) => {}
            Some(Item::Value(Value::Array(arr))) if arr.is_empty() => {
                let span = arr.span()?;
                let mark = text.len() - body.len();
                return Some(format!(
                    "{}{}{}",
                    &text[..mark + span.start],
                    inline_entry(name, command),
                    &text[mark + span.end..]
                ));
            }
            Some(_) => return None,
        }
    }
    Some(appended_array(text, key, name, command))
}

fn inline_entry(name: &str, command: &str) -> String {
    format!(
        "[{{ name = {}, transport = \"stdio\", command = {}, args = [\"mcp\"] }}]",
        ::toml::Value::from(name),
        ::toml::Value::from(command)
    )
}

fn appended_array(text: &str, key: &str, name: &str, command: &str) -> String {
    let line = match text.contains("\r\n") {
        true => "\r\n",
        false => "\n",
    };
    let mut out = text.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(line);
    }
    if !out.trim().is_empty() {
        out.push_str(line);
    }
    let said_name = ::toml::Value::from(name);
    let said_cmd = ::toml::Value::from(command);
    out.push_str(&format!(
        "[[{key}]]{line}name = {said_name}{line}transport = \"stdio\"{line}command = {said_cmd}{line}args = [\"mcp\"]{line}"
    ));
    out
}

fn field_str(text: &str, key: &str, name: &str, field: &str) -> Option<String> {
    let doc = parsed(text)?;
    doc.get(key)?
        .as_array()?
        .iter()
        .filter_map(::toml::Value::as_table)
        .find(|t| t.get("name").and_then(::toml::Value::as_str) == Some(name))?
        .get(field)?
        .as_str()
        .map(str::to_string)
}

fn array_args(text: &str, key: &str, name: &str) -> Option<Vec<String>> {
    let doc = parsed(text)?;
    let all = doc
        .get(key)?
        .as_array()?
        .iter()
        .filter_map(::toml::Value::as_table)
        .find(|t| t.get("name").and_then(::toml::Value::as_str) == Some(name))?
        .get("args")?
        .as_array()?
        .clone();
    all.into_iter()
        .map(|one| one.as_str().map(str::to_string))
        .collect()
}

fn field_set_array(text: &str, key: &str, name: &str, field: &str, value: Value) -> Option<String> {
    spliced_array(text, key, name, field, &value).or_else(|| {
        edited_array(text, key, name, |entry| {
            entry.insert(field, Item::Value(value));
        })
    })
}

fn field_span(doc: &Document<&str>, key: &str, name: &str, field: &str) -> Option<Range<usize>> {
    match doc.get(key)? {
        Item::ArrayOfTables(arr) => arr
            .iter()
            .find(|t| t.get("name").and_then(Item::as_str) == Some(name))?
            .get(field)?
            .span(),
        Item::Value(Value::Array(arr)) => arr
            .iter()
            .filter_map(Value::as_inline_table)
            .find(|t| t.get("name").and_then(Value::as_str) == Some(name))?
            .get(field)?
            .span(),
        _ => None,
    }
}

fn spliced_array(text: &str, key: &str, name: &str, field: &str, value: &Value) -> Option<String> {
    let body = text.strip_prefix(BOM).unwrap_or(text);
    let mark = text.len() - body.len();
    let doc = Document::parse(body).ok()?;
    let span = field_span(&doc, key, name, field)?;
    Some(format!(
        "{}{}{}",
        &text[..mark + span.start],
        value.to_string().trim(),
        &text[mark + span.end..]
    ))
}

fn edited_array(
    text: &str,
    key: &str,
    name: &str,
    change: impl FnOnce(&mut dyn TableLike),
) -> Option<String> {
    faithful(text, |doc| match doc.get_mut(key) {
        Some(Item::ArrayOfTables(arr)) => {
            if let Some(entry) = arr
                .iter_mut()
                .find(|t| t.get("name").and_then(Item::as_str) == Some(name))
            {
                change(entry);
            }
        }
        Some(Item::Value(Value::Array(arr))) => {
            if let Some(entry) = arr
                .iter_mut()
                .filter_map(Value::as_inline_table_mut)
                .find(|t| t.get("name").and_then(Value::as_str) == Some(name))
            {
                change(entry);
            }
        }
        _ => {}
    })
}

fn array_removed(text: &str, key: &str, name: &str) -> Option<String> {
    faithful(text, |doc| {
        let emptied = match doc.get_mut(key) {
            Some(Item::ArrayOfTables(arr)) => {
                arr.retain(|t| t.get("name").and_then(Item::as_str) != Some(name));
                arr.is_empty()
            }
            Some(Item::Value(Value::Array(arr))) => {
                arr.retain(|v| {
                    v.as_inline_table()
                        .and_then(|t| t.get("name"))
                        .and_then(Value::as_str)
                        != Some(name)
                });
                false
            }
            _ => false,
        };
        if emptied {
            doc.remove(key);
        }
    })
}

fn is_array_head(line: &str, key: &str) -> bool {
    let head = line.split('#').next().unwrap_or_default().trim();
    head.strip_prefix("[[")
        .and_then(|it| it.strip_suffix("]]"))
        .is_some_and(|inner| inner.trim().trim_matches(['"', '\'']) == key)
}

fn is_subtable_head(line: &str, key: &str) -> bool {
    let head = line.split('#').next().unwrap_or_default().trim();
    let inner = head
        .strip_prefix("[[")
        .and_then(|it| it.strip_suffix("]]"))
        .or_else(|| head.strip_prefix('[').and_then(|it| it.strip_suffix(']')));
    inner.is_some_and(|inner| {
        let mut parts = inner
            .split('.')
            .map(|part| part.trim().trim_matches(['"', '\'']));
        parts.next() == Some(key) && parts.next().is_some()
    })
}

fn lines_cut_array(text: &str, key: &str, name: &str) -> Option<String> {
    let body = text.strip_prefix(BOM).unwrap_or(text);
    let prefix = &text[..text.len() - body.len()];
    let doc = Document::parse(body).ok()?;
    let Item::ArrayOfTables(arr) = doc.get(key)? else {
        return None;
    };
    let target_idx = arr
        .iter()
        .position(|t| t.get("name").and_then(Item::as_str) == Some(name))?;
    let mut kept = String::with_capacity(body.len());
    let mut ours = false;
    let mut found = false;
    let mut idx = 0usize;
    let mut trailing = String::new();
    for line in body.split_inclusive('\n') {
        let said = line.trim_start();
        if is_array_head(line, key) {
            kept.push_str(&std::mem::take(&mut trailing));
            ours = idx == target_idx;
            found |= ours;
            idx += 1;
        } else if said.starts_with('[') && !(ours && is_subtable_head(line, key)) {
            kept.push_str(&std::mem::take(&mut trailing));
            ours = false;
        }
        match ours {
            false => kept.push_str(line),
            true if said.starts_with('#') || (!trailing.is_empty() && said.is_empty()) => {
                trailing.push_str(line);
            }
            true => trailing.clear(),
        }
    }
    kept.push_str(&trailing);
    found.then(|| format!("{prefix}{kept}"))
}

fn others_array(text: &str, key: &str, name: &str) -> Option<::toml::Table> {
    let mut doc = parsed(text)?;
    if let Some(arr) = doc.get_mut(key).and_then(::toml::Value::as_array_mut) {
        arr.retain(|el| {
            el.as_table()
                .and_then(|t| t.get("name"))
                .and_then(::toml::Value::as_str)
                != Some(name)
        });
        if arr.is_empty() {
            doc.remove(key);
        }
    }
    Some(doc)
}

fn rest_array(text: &str, key: &str, name: &str) -> Option<::toml::Table> {
    let mut doc = parsed(text)?;
    if let Some(arr) = doc.get_mut(key).and_then(::toml::Value::as_array_mut) {
        for el in arr.iter_mut() {
            if let Some(table) = el.as_table_mut()
                && table.get("name").and_then(::toml::Value::as_str) == Some(name)
            {
                table.remove("name");
                table.remove("transport");
                table.remove("command");
                table.remove("args");
            }
        }
        arr.retain(|el| !el.as_table().is_some_and(::toml::Table::is_empty));
        if arr.is_empty() {
            doc.remove(key);
        }
    }
    Some(doc)
}
