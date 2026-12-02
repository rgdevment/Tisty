use std::path::PathBuf;

use serde_json::{Map, Value};
use tisty_core::hook_table::{self, BEFORE, SHELL, START, STOP, TOOL};

use super::files::{self, Read};
use super::hooks::{Hooks, Stray};
use super::leads::{Leads, leads};
use super::places::Place;

pub const CLIENT: &str = "opencode";

const AT: &str = "~/.config/opencode/plugins/tisty.js";
const PROGRAM: &str = "const TISTY = ";
const SECONDS: &str = "const SECONDS = ";
const MARK: &str = "[\"hook\", \"opencode\", moment]";
const BODY: &str = include_str!("opencode_plugin.js");

pub fn file(place: &Place) -> Option<PathBuf> {
    place.resolve(AT)
}

pub fn written(command: &str) -> String {
    let seconds: Map<String, Value> = [START, BEFORE, TOOL, SHELL, STOP]
        .into_iter()
        .map(|moment| (moment.to_string(), hook_table::seconds(moment).into()))
        .collect();
    format!(
        "{PROGRAM}{};\n{SECONDS}{};\n\n{BODY}",
        Value::from(command),
        Value::Object(seconds),
    )
}

pub fn program(text: &str) -> Option<String> {
    let first = text.lines().next()?;
    let said = first.strip_prefix(PROGRAM)?.strip_suffix(';')?;
    let program: String = serde_json::from_str(said).ok()?;
    text.contains(MARK).then_some(program)
}

pub fn hooked(text: &str) -> bool {
    program(text).is_some()
}

pub fn apart(text: &str) -> bool {
    !text.trim().is_empty() && !hooked(text)
}

pub fn seen(place: &Place) -> Option<Hooks> {
    let at = file(place)?;
    let shown = at.display().to_string();
    let text = match files::read(&at) {
        Read::Text(text) => text,
        Read::Missing => String::new(),
        Read::Unread => {
            return Some(Hooks {
                at: shown,
                unread: true,
                ..Hooks::default()
            });
        }
    };
    let Some(program) = program(&text) else {
        return Some(Hooks {
            at: shown,
            apart: apart(&text),
            ..Hooks::default()
        });
    };
    let led = leads(place, &program);
    let stray = led.astray().then(|| Stray {
        said: program.clone(),
        gone: led == Leads::Gone,
    });
    Some(Hooks {
        on: true,
        at: shown,
        lacks_before: text != written(&program),
        stray: stray.into_iter().collect(),
        ..Hooks::default()
    })
}

pub fn with(text: &str, place: &Place) -> Option<String> {
    (!apart(text)).then(|| written(&place.command))
}

pub fn refreshed(text: &str, place: &Place) -> Option<String> {
    let now = written(&program(text).filter(|program| *program == place.command)?);
    (text != now).then_some(now)
}

pub fn repointed(text: &str, place: &Place, said: &[String]) -> Option<String> {
    let program = program(text)?;
    (said.contains(&program) && leads(place, &program).astray()).then(|| written(&place.command))
}

#[cfg(test)]
#[path = "opencode_plugin_test.rs"]
mod tests;
