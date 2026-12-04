//! Plugins start the MCP server as `tisty`; this keeps the installer's copy on the PATH while assistants have a voice.

use semver::Version;

pub(crate) const HERE: &str = env!("CARGO_PKG_VERSION");
// Only a developer's build carries the version the release has not stamped yet.
const UNSTAMPED: &str = "0.1.0";
pub(crate) const SEPARATOR: char = ';';

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Due {
    Out,
    In,
}

/// Leaving the PATH is always safe; only a stable copy with a voice, newer than any other, joins it.
pub fn due(voice: bool, standalone: Option<&Version>, newest_other: Option<&Version>) -> Due {
    let Some(standalone) = standalone.filter(|it| it.pre.is_empty()) else {
        return Due::Out;
    };
    if !voice || newest_other.is_some_and(|other| other > standalone) {
        return Due::Out;
    }
    Due::In
}

/// The first entry holding an older copy, which this one has to come before; an equal one keeps its place.
pub fn first_older<'a>(others: &'a [(String, Version)], here: &Version) -> Option<&'a str> {
    others
        .iter()
        .find(|(_, other)| other < here)
        .map(|(entry, _)| entry.as_str())
}

/// A developer's build never touches the PATH, not even to take a folder of the developer's own off it.
pub fn developer() -> bool {
    cfg!(debug_assertions) || HERE == UNSTAMPED
}

/// `%NAME%` as Windows would expand it, so an entry written either way is recognised.
pub fn expanded(one: &str) -> String {
    let mut out = String::new();
    let mut rest = one;
    while let Some(open) = rest.find('%') {
        let Some(close) = rest[open + 1..].find('%') else {
            break;
        };
        let name = &rest[open + 1..open + 1 + close];
        out.push_str(&rest[..open]);
        match std::env::var(name) {
            Ok(value) => out.push_str(&value),
            Err(_) => out.push_str(&rest[open..open + close + 2]),
        }
        rest = &rest[open + close + 2..];
    }
    out.push_str(rest);
    out
}

fn tidy(one: &str, expand: &dyn Fn(&str) -> String) -> String {
    expand(one.trim())
        .trim_end_matches(['\\', '/'])
        .to_lowercase()
}

pub(crate) fn alike(a: &str, b: &str, expand: &dyn Fn(&str) -> String) -> bool {
    !a.trim().is_empty() && tidy(a, expand) == tidy(b, expand)
}

/// The PATH with `dir` at the end, or just before `ahead_of`; `None` when it already sits there.
pub fn within(
    path: &str,
    dir: &str,
    ahead_of: Option<&str>,
    expand: &dyn Fn(&str) -> String,
) -> Option<String> {
    // Empty entries stay, so taking the folder out again gives back the PATH as it was spelled.
    let mut entries: Vec<&str> = match path.is_empty() {
        true => Vec::new(),
        false => path.split(SEPARATOR).collect(),
    };
    let mine = entries.iter().position(|one| alike(one, dir, expand));
    let theirs =
        ahead_of.and_then(|other| entries.iter().position(|one| alike(one, other, expand)));
    match (mine, theirs) {
        (Some(mine), Some(theirs)) if mine > theirs => {
            let kept = entries.remove(mine);
            entries.insert(theirs, kept);
        }
        (Some(_), _) => return None,
        (None, Some(theirs)) => entries.insert(theirs, dir),
        // A PATH spelled with a trailing `;` keeps it last, so adding never leaves an empty entry mid-list.
        (None, None) => match entries.last() {
            Some(&"") => entries.insert(entries.len() - 1, dir),
            _ => entries.push(dir),
        },
    }
    Some(entries.join(&SEPARATOR.to_string()))
}

/// The PATH without `dir`, or `None` when it was never there.
pub fn without(path: &str, dir: &str, expand: &dyn Fn(&str) -> String) -> Option<String> {
    let entries: Vec<&str> = path.split(SEPARATOR).collect();
    if !entries.iter().any(|one| alike(one, dir, expand)) {
        return None;
    }
    let kept: Vec<&str> = entries
        .into_iter()
        .filter(|one| !alike(one, dir, expand))
        .collect();
    Some(kept.join(&SEPARATOR.to_string()))
}

#[cfg(test)]
#[path = "pathing_test.rs"]
mod tests;
