use std::process::Command;

use serde_json::{Value, json};
use tisty_core::witness;

use super::jsonrpc::with_said;

const MARK: &str = "TISTY_HANDED_FROM";
pub(super) const LIST_CHANGED: &str =
    r#"{"jsonrpc":"2.0","method":"notifications/tools/list_changed"}"#;

pub(super) fn marked(command: &mut Command) {
    command.env(MARK, env!("CARGO_PKG_VERSION"));
}

#[derive(Default)]
pub(super) struct Handed {
    greeted: bool,
    settled: bool,
    handed: bool,
    legacy: bool,
    announced: bool,
    relisted: bool,
    hinted: bool,
}

impl Handed {
    pub(super) fn now() -> Self {
        Self::told(std::env::var_os(MARK).is_some())
    }

    pub(super) fn told(marked: bool) -> Self {
        Self {
            handed: marked,
            settled: marked,
            ..Self::default()
        }
    }

    // An unmarked handover sends no `notifications/initialized`: the client said it to the older door.
    pub(super) fn heard(
        &mut self,
        line: &str,
        started_by_tisty: impl FnOnce() -> bool,
    ) -> Option<&'static str> {
        let asked: Value = serde_json::from_str(line).ok()?;
        let method = asked.get("method").and_then(Value::as_str).unwrap_or("");
        if method == "initialize" || (method == "server/discover" && self.handed) {
            self.greeted = true;
            self.legacy |= method == "initialize";
            return None;
        }
        if !self.greeted {
            return None;
        }
        if method == "notifications/initialized" {
            self.settled = true;
            return None;
        }
        if method == "tools/list" && self.announced {
            self.relisted = true;
        }
        if !self.settled && asked.get("id").is_some() {
            self.settled = true;
            self.handed = started_by_tisty();
        }
        if !self.handed || self.announced {
            return None;
        }
        self.announced = true;
        self.relisted = method == "tools/list";
        // From 2026-07-28 a notification goes only on a `subscriptions/listen` stream.
        if !self.legacy {
            witness::note(
                witness::channel::AGENT,
                "this door was handed over by an older Tisty, so the client is told the tools changed in its next tool answer",
                &[],
            );
            return None;
        }
        witness::note(
            witness::channel::AGENT,
            "this door was handed over by an older Tisty, so the client is told the tools changed",
            &[],
        );
        Some(LIST_CHANGED)
    }

    pub(super) fn owes_word(&self) -> bool {
        self.announced && !self.relisted && !self.hinted
    }

    pub(super) fn answered(&mut self, method: &str, said: &mut Value) {
        if method != "tools/call" || !self.owes_word() {
            return;
        }
        let Some(result) = said.get_mut("result") else {
            return;
        };
        self.hinted = true;
        let sentence = format!(
            "Tisty was updated to {} while this connection stayed open. If a tool, a \
             parameter or a value the guide names is missing, or is refused before it reaches \
             Tisty, your tool list is the older one: ask the person to reconnect Tisty's MCP \
             server (in Claude Code, `/mcp`).",
            env!("CARGO_PKG_VERSION")
        );
        if with_said(result, "updated", json!({ "said": sentence })) {
            return;
        }
        if let Some(text) = result.pointer_mut("/content/0/text")
            && let Some(was) = text.as_str()
        {
            *text = Value::String(format!("{was}\n\n{sentence}"));
        }
    }
}

pub(super) fn started_by_tisty() -> bool {
    let Some(mine) = std::env::current_exe().ok().and_then(|at| {
        at.file_name()
            .map(|name| name.to_string_lossy().into_owned())
    }) else {
        return false;
    };
    tisty_platform::Processes::parent_name(&tisty_platform::Current)
        .is_some_and(|parent| parent.eq_ignore_ascii_case(&mine))
}

#[cfg(test)]
#[path = "handed_test.rs"]
mod tests;
