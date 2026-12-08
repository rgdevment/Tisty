use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use tisty_core::agents::{EXTENSIONS, Event, TIMEOUT_AT_MOST, Tools};

use super::hook_clients::Wired;
use super::hooks::Kind;
use super::json;
use super::places::Place;
use super::user_hook_table::placed;

const COMMANDS: [&str; 5] = ["command", "exec", "bash", "powershell", "commandWindows"];
const OWN_ROOT: &str = "tisty";
// Claude Code's own wait when an entry names none.
pub const UNTIMED: u32 = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub event: String,
    pub matcher: Option<String>,
    pub command: String,
    pub timeout: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Unfit {
    Moment,
    Inline,
    Variable,
    Arguments,
    Extension,
}

// Copilot reads every `*.json` beside the file Tisty writes for itself.
pub fn files(kind: Kind, place: &Place) -> Vec<PathBuf> {
    let Some(at) = kind.file(place) else {
        return Vec::new();
    };
    if kind != Kind::Copilot {
        return vec![at];
    }
    let Some(folder) = at.parent() else {
        return Vec::new();
    };
    let Ok(read) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut all: Vec<PathBuf> = read
        .filter_map(Result::ok)
        .map(|one| one.path())
        .filter(|one| one.extension().is_some_and(|ext| ext == "json"))
        .collect();
    all.sort();
    all
}

pub fn entries(kind: Kind, text: &str) -> Vec<Entry> {
    let Some(doc) = json::value(text) else {
        return Vec::new();
    };
    holders(kind, &doc)
        .into_iter()
        .flat_map(|holder| {
            holder
                .iter()
                .flat_map(move |(event, list)| in_event(kind, event, list))
        })
        .filter(|one| !own(&one.command))
        .collect()
}

fn holders(kind: Kind, doc: &Value) -> Vec<&Map<String, Value>> {
    let Some(top) = doc.as_object() else {
        return Vec::new();
    };
    match kind {
        // Antigravity names each hook at the top, Tisty's own as `tisty` and `tisty-<name>`.
        Kind::Antigravity => top
            .iter()
            .filter(|(key, _)| !key.starts_with(OWN_ROOT))
            .filter_map(|(_, one)| one.as_object())
            .collect(),
        _ => match kind.root() {
            Some(root) => top
                .get(root)
                .and_then(Value::as_object)
                .into_iter()
                .collect(),
            None => vec![top],
        },
    }
}

fn in_event(kind: Kind, event: &str, list: &Value) -> Vec<Entry> {
    let Some(list) = list.as_array() else {
        return Vec::new();
    };
    let mut all = Vec::new();
    for group in list {
        let matcher = group
            .get("matcher")
            .and_then(Value::as_str)
            .map(str::to_string);
        match group.get("hooks").and_then(Value::as_array) {
            Some(inner) => all.extend(
                inner
                    .iter()
                    .filter_map(|one| entry(kind, event, matcher.clone(), one)),
            ),
            None => all.extend(entry(kind, event, matcher, group)),
        }
    }
    all
}

fn entry(kind: Kind, event: &str, matcher: Option<String>, run: &Value) -> Option<Entry> {
    let program = COMMANDS
        .iter()
        .find_map(|field| run.get(*field).and_then(Value::as_str))?;
    let args: Vec<String> = run
        .get("args")
        .and_then(Value::as_array)
        .map(|all| all.iter().filter_map(Value::as_str).map(quoted).collect())
        .unwrap_or_default();
    let command = std::iter::once(program.trim().to_string())
        .chain(args)
        .collect::<Vec<_>>()
        .join(" ");
    Some(Entry {
        event: event.to_string(),
        matcher,
        command,
        timeout: timeout_of(kind, run),
    })
}

fn quoted(arg: &str) -> String {
    match arg.contains(char::is_whitespace) {
        true => format!("\"{arg}\""),
        false => arg.to_string(),
    }
}

// Gemini CLI and Qwen Code count milliseconds; Copilot calls it `timeoutSec`.
fn timeout_of(kind: Kind, run: &Value) -> Option<u32> {
    let (field, per_second) = match kind {
        Kind::Gemini | Kind::Qwen => ("timeout", 1_000),
        Kind::Copilot => ("timeoutSec", 1),
        _ => ("timeout", 1),
    };
    let said = run.get(field)?.as_u64()?;
    let seconds = said
        .div_ceil(per_second)
        .clamp(1, u64::from(TIMEOUT_AT_MOST));
    u32::try_from(seconds).ok()
}

fn own(command: &str) -> bool {
    let low = command.to_lowercase();
    low.contains(OWN_ROOT) && (low.contains("run-hook") || low.contains(" hook "))
}

pub fn trigger_of(kind: Kind, entry: &Entry) -> Option<(Event, Tools)> {
    let asked = matcher_of(entry.matcher.as_deref());
    Event::ALL.into_iter().find_map(|event| {
        Tools::ALL
            .into_iter()
            .filter(|tools| event.on_tools() || *tools == Tools::Any)
            .find(|tools| {
                placed(kind, event, *tools)
                    .is_some_and(|at| at.event == entry.event && matcher_of(at.matcher) == asked)
            })
            .map(|tools| (event, tools))
    })
}

fn matcher_of(said: Option<&str>) -> Option<&str> {
    said.map(str::trim)
        .filter(|one| !matches!(*one, "" | "*" | ".*"))
}

pub fn script_of(command: &str, place: &Place) -> Result<PathBuf, Unfit> {
    let words = words(command).ok_or(Unfit::Inline)?;
    let mut rest: &[String] = &words;
    if rest.first().map(String::as_str) == Some("&") {
        rest = &rest[1..];
    }
    let (first, after) = rest.split_first().ok_or(Unfit::Inline)?;
    let (runner, path, extra) = match extension(first) {
        Some(_) => (None, first, after),
        None => {
            let runner = interpreter(first).ok_or(Unfit::Inline)?;
            let after = flags_skipped(runner, after)?;
            let (path, extra) = after.split_first().ok_or(Unfit::Inline)?;
            (Some(runner), path, extra)
        }
    };
    if !extra.is_empty() {
        return Err(Unfit::Arguments);
    }
    let ext = extension(path).ok_or(Unfit::Extension)?;
    if runner.is_some_and(|runner| !runs(runner, ext)) {
        return Err(Unfit::Extension);
    }
    expanded(path, place)
}

fn words(command: &str) -> Option<Vec<String>> {
    if command.contains(['|', ';', '>', '<', '`', '\n']) || command.contains("&&") {
        return None;
    }
    let mut all = Vec::new();
    let mut now = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for c in command.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => now.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                started = true;
            }
            None if c.is_whitespace() => {
                if started {
                    all.push(std::mem::take(&mut now));
                    started = false;
                }
            }
            None => {
                now.push(c);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return None;
    }
    if started {
        all.push(now);
    }
    Some(all)
}

fn leaf(said: &str) -> &str {
    said.rsplit(['/', '\\']).next().unwrap_or(said)
}

fn extension(said: &str) -> Option<&'static str> {
    let (stem, ext) = leaf(said).rsplit_once('.')?;
    let ext = ext.to_ascii_lowercase();
    (!stem.is_empty())
        .then(|| EXTENSIONS.into_iter().find(|one| *one == ext))
        .flatten()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Runner {
    Shell,
    Python,
    Node,
    PowerShell,
}

fn interpreter(said: &str) -> Option<Runner> {
    let name = leaf(said).to_ascii_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    Some(match name {
        "bash" | "sh" | "zsh" => Runner::Shell,
        "python" | "python3" | "py" => Runner::Python,
        "node" => Runner::Node,
        "pwsh" | "powershell" => Runner::PowerShell,
        _ => return None,
    })
}

fn runs(runner: Runner, ext: &str) -> bool {
    matches!(
        (runner, ext),
        (Runner::Shell, "sh")
            | (Runner::Python, "py")
            | (Runner::Node, "js")
            | (Runner::PowerShell, "ps1")
    )
}

// Only flags that change how PowerShell starts, never what the script is given.
fn flags_skipped(runner: Runner, words: &[String]) -> Result<&[String], Unfit> {
    if runner != Runner::PowerShell {
        return Ok(words);
    }
    let mut rest = words;
    while let Some((flag, after)) = rest.split_first() {
        let low = flag.to_ascii_lowercase();
        rest = match low.as_str() {
            "-noprofile" | "-nologo" | "-noninteractive" => after,
            "-executionpolicy" => after.get(1..).ok_or(Unfit::Inline)?,
            "-file" => return Ok(after),
            _ if low.starts_with('-') => return Err(Unfit::Arguments),
            _ => return Ok(rest),
        };
    }
    Ok(rest)
}

const HOMED: [&str; 7] = [
    "~/",
    "~\\",
    "$HOME/",
    "${HOME}/",
    "%USERPROFILE%\\",
    "%USERPROFILE%/",
    "$env:USERPROFILE\\",
];

// Claude Code runs hooks through Git Bash on Windows, where `/c/Users` is `C:\Users`.
fn drive_of(path: &str) -> Option<PathBuf> {
    let (drive, after) = path.strip_prefix('/')?.split_once('/')?;
    let letter = drive
        .chars()
        .next()
        .filter(|c| drive.len() == 1 && c.is_ascii_alphabetic())?;
    Some(PathBuf::from(format!(
        "{}:\\{}",
        letter.to_ascii_uppercase(),
        after.replace('/', "\\")
    )))
}

fn expanded(path: &str, place: &Place) -> Result<PathBuf, Unfit> {
    let home: &Path = &place.home;
    if let Some(rest) = HOMED.iter().find_map(|lead| path.strip_prefix(lead)) {
        if rest.contains(['$', '%']) {
            return Err(Unfit::Variable);
        }
        return Ok(home.join(rest));
    }
    if path.contains(['$', '%', '~']) {
        return Err(Unfit::Variable);
    }
    if super::hooks::windows(place)
        && let Some(at) = drive_of(path)
    {
        return Ok(at);
    }
    let at = PathBuf::from(path);
    match at.is_absolute() {
        true => Ok(at),
        false => Err(Unfit::Variable),
    }
}

#[cfg(test)]
#[path = "found_hooks_test.rs"]
mod tests;
