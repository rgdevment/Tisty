use std::path::{Path, PathBuf};

use serde_json::Value;

const NAME: &str = "tisty";
const MANIFEST: &str = "gemini-extension.json";
const INSTALLED: &str = ".gemini-extension-install.json";
const ENABLEMENT: &str = "extension-enablement.json";
const CLIENT: &str = "gemini-cli";

pub fn brings_hooks(root: &Path, home: &Path) -> Result<bool, PathBuf> {
    let extensions = root.join("extensions");
    let Some(content) = tisty_content(&extensions)? else {
        return Ok(false);
    };
    if !content.join("hooks").join("hooks.json").is_file() {
        return Ok(false);
    }
    let rules = rules(&extensions.join(ENABLEMENT))?;
    let settings = read(&root.join("settings.json"))?.unwrap_or(Value::Null);
    let hooks_off = settings.pointer("/hooksConfig/enabled") == Some(&Value::Bool(false));
    Ok(!hooks_off && counts(&rules, home))
}

fn counts(rules: &[String], home: &Path) -> bool {
    let enables_somewhere = rules.iter().any(|rule| !rule.starts_with('!'));
    let off_everywhere = rules
        .iter()
        .filter_map(|rule| rule.strip_prefix('!'))
        .any(|rule| everywhere(rule, home));
    enabled(rules, home) || enables_somewhere || !off_everywhere
}

fn everywhere(rule: &str, home: &Path) -> bool {
    let Some(base) = rule.strip_suffix('*') else {
        return false;
    };
    match pieces(&slashed(base)).as_slice() {
        [] => true,
        [drive] => {
            cfg!(windows)
                && is_drive(drive)
                && home_drive(home).is_some_and(|it| it.eq_ignore_ascii_case(drive))
        }
        _ => false,
    }
}

fn home_drive(home: &Path) -> Option<String> {
    let here = slashed(&home.to_string_lossy());
    pieces(&here)
        .first()
        .filter(|it| is_drive(it))
        .map(|it| it.to_string())
}

fn pieces(path: &str) -> Vec<&str> {
    path.split('/').filter(|one| !one.is_empty()).collect()
}

fn is_drive(piece: &str) -> bool {
    piece.len() == 2
        && piece.ends_with(':')
        && piece.starts_with(|it: char| it.is_ascii_alphabetic())
}

fn tisty_content(extensions: &Path) -> Result<Option<PathBuf>, PathBuf> {
    let Ok(all) = std::fs::read_dir(extensions) else {
        return Ok(None);
    };
    let mut unread = None;
    for one in all.flatten().map(|it| it.path()).filter(|it| it.is_dir()) {
        let content = linked(&one).unwrap_or_else(|| one.clone());
        match read(&content.join(MANIFEST)) {
            Ok(said) => {
                let named = said.and_then(|it| it.get("name")?.as_str().map(str::to_string));
                if named.as_deref() == Some(NAME) {
                    return Ok(Some(content));
                }
            }
            Err(at) if unread.is_none() && looks_ours(&one, &content) => unread = Some(at),
            Err(_) => {}
        }
    }
    unread.map_or(Ok(None), Err)
}

fn looks_ours(folder: &Path, content: &Path) -> bool {
    let named = folder
        .file_name()
        .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case(NAME));
    let hooks = std::fs::read_to_string(content.join("hooks").join("hooks.json"))
        .is_ok_and(|said| said.contains(NAME) && said.contains(CLIENT));
    named || hooks
}

fn linked(folder: &Path) -> Option<PathBuf> {
    let installed = read(&folder.join(INSTALLED)).ok().flatten()?;
    let link = installed.get("type").and_then(Value::as_str) == Some("link");
    let source = installed.get("source").and_then(Value::as_str);
    source.filter(|_| link).map(PathBuf::from)
}

fn rules(at: &Path) -> Result<Vec<String>, PathBuf> {
    let Some(config) = read(at)? else {
        return Ok(Vec::new());
    };
    let said = config.get(NAME).and_then(|it| it.get("overrides"));
    Ok(said
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect())
}

fn read(at: &Path) -> Result<Option<Value>, PathBuf> {
    match std::fs::read_to_string(at) {
        Ok(text) => super::json::value(&text)
            .map(Some)
            .ok_or_else(|| at.to_path_buf()),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(at.to_path_buf()),
    }
}

pub(super) fn enabled(rules: &[String], home: &Path) -> bool {
    let here = slashed(&home.to_string_lossy());
    rules.iter().fold(true, |on, rule| {
        let (off, rule) = match rule.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, rule.as_str()),
        };
        match matches(rule, &here) {
            true => !off,
            false => on,
        }
    })
}

fn slashed(path: &str) -> String {
    let path = path.replace('\\', "/");
    let path = match path.starts_with('/') {
        true => path,
        false => format!("/{path}"),
    };
    match path.ends_with('/') {
        true => path,
        false => format!("{path}/"),
    }
}

fn matches(rule: &str, here: &str) -> bool {
    let (base, below) = match rule.strip_suffix('*') {
        Some(base) => (slashed(base), true),
        None => (slashed(rule), false),
    };
    let same = |one: &str, other: &str| match cfg!(windows) {
        true => one.eq_ignore_ascii_case(other),
        false => one == other,
    };
    match below {
        true => here.get(..base.len()).is_some_and(|head| same(head, &base)),
        false => same(here, &base),
    }
}

#[cfg(test)]
#[path = "gemini_extension_test.rs"]
mod tests;
