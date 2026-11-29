use std::path::Path;

use tisty_core::agents::{Event, Tools};

use super::*;
use crate::wiring::places::Os;
use crate::wiring::user_hooks::{self, Hook};

fn place(home: &Path, os: Os, command: &str) -> Place {
    Place {
        distro: None,
        os,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: Vec::new(),
        command: command.to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
    }
}

fn windows() -> Place {
    place(
        Path::new(r"C:\Users\A B"),
        Os::Windows,
        r"C:\Users\A B\AppData\Local\Microsoft\WindowsApps\tisty.exe",
    )
}

fn posix() -> Place {
    place(Path::new("/Users/a b"), Os::Macos, "/Users/a b/bin/tisty")
}

fn quote() -> Place {
    place(Path::new("/home/o'neil"), Os::Linux, "/Users/o'neil/tisty")
}

fn wsl() -> Place {
    let mut here = place(
        Path::new("/home/a"),
        Os::Windows,
        "/home/a/.local/bin/tisty",
    );
    here.distro = Some("Ubuntu".into());
    here
}

const CLAUDE_OWN: &str = "{
  \"model\": \"opus\",
  \"hooks\": {
    \"Stop\": [
      { \"hooks\": [ { \"type\": \"command\", \"command\": \"say done\" } ] }
    ]
  }
}
";

const CURSOR_OWN: &str = "{
  \"version\": 1,
  \"hooks\": {
    \"stop\": [ { \"command\": \"say done\" } ]
  }
}
";

const STOP: Hook = Hook {
    name: "notify.sh",
    event: Event::Stop,
    tools: Tools::Any,
    timeout: 5,
};

const GUARD: Hook = Hook {
    name: "guard.sh",
    event: Event::BeforeTool,
    tools: Tools::Shell,
    timeout: 5,
};

fn own(kind: Kind, text: &str, here: &Place) -> String {
    with(kind, text, here).unwrap_or_else(|| "none".to_string())
}

fn theirs(kind: Kind, here: &Place, hook: &Hook) -> String {
    user_hooks::with(kind, "", here, hook).unwrap_or_else(|| "none".to_string())
}

fn settle(name: &str, want: &str, got: &str) {
    assert_eq!(want, got, "{name}");
}

macro_rules! golden {
    ($name:literal, $got:expr) => {
        settle($name, include_str!(concat!("hooks_golden/", $name)), &$got)
    };
}

#[test]
fn own_hooks_on_windows() {
    let here = windows();
    golden!("claude_windows.json", own(Kind::Claude, "", &here));
    golden!("cursor_windows.json", own(Kind::Cursor, "", &here));
    golden!("gemini_windows.json", own(Kind::Gemini, "", &here));
    golden!("copilot_windows.json", own(Kind::Copilot, "", &here));
    golden!("codex_windows.json", own(Kind::Codex, "", &here));
    golden!(
        "antigravity_windows.json",
        own(Kind::Antigravity, "", &here)
    );
    golden!("qwen_windows.json", own(Kind::Qwen, "", &here));
    golden!("factory_windows.json", own(Kind::Factory, "", &here));
}

#[test]
fn own_hooks_on_posix() {
    let here = posix();
    golden!("claude_posix.json", own(Kind::Claude, "", &here));
    golden!("cursor_posix.json", own(Kind::Cursor, "", &here));
    golden!("gemini_posix.json", own(Kind::Gemini, "", &here));
    golden!("copilot_posix.json", own(Kind::Copilot, "", &here));
    golden!("codex_posix.json", own(Kind::Codex, "", &here));
    golden!("antigravity_posix.json", own(Kind::Antigravity, "", &here));
    golden!("qwen_posix.json", own(Kind::Qwen, "", &here));
    golden!("factory_posix.json", own(Kind::Factory, "", &here));
}

#[test]
fn own_hooks_on_quote() {
    let here = quote();
    golden!("claude_quote.json", own(Kind::Claude, "", &here));
    golden!("cursor_quote.json", own(Kind::Cursor, "", &here));
    golden!("gemini_quote.json", own(Kind::Gemini, "", &here));
    golden!("copilot_quote.json", own(Kind::Copilot, "", &here));
    golden!("codex_quote.json", own(Kind::Codex, "", &here));
    golden!("antigravity_quote.json", own(Kind::Antigravity, "", &here));
    golden!("qwen_quote.json", own(Kind::Qwen, "", &here));
    golden!("factory_quote.json", own(Kind::Factory, "", &here));
}

#[test]
fn own_hooks_on_wsl() {
    let here = wsl();
    golden!("claude_wsl.json", own(Kind::Claude, "", &here));
    golden!("cursor_wsl.json", own(Kind::Cursor, "", &here));
    golden!("gemini_wsl.json", own(Kind::Gemini, "", &here));
    golden!("copilot_wsl.json", own(Kind::Copilot, "", &here));
    golden!("codex_wsl.json", own(Kind::Codex, "", &here));
    golden!("antigravity_wsl.json", own(Kind::Antigravity, "", &here));
    golden!("qwen_wsl.json", own(Kind::Qwen, "", &here));
    golden!("factory_wsl.json", own(Kind::Factory, "", &here));
}

#[test]
fn own_hooks_beside_a_persons_own() {
    let here = posix();
    golden!("claude_existing.json", own(Kind::Claude, CLAUDE_OWN, &here));
    golden!("cursor_existing.json", own(Kind::Cursor, CURSOR_OWN, &here));
}

#[test]
fn a_persons_hook_on_windows_stop() {
    let here = windows();
    golden!(
        "user_claude_windows_stop.json",
        theirs(Kind::Claude, &here, &STOP)
    );
    golden!(
        "user_cursor_windows_stop.json",
        theirs(Kind::Cursor, &here, &STOP)
    );
    golden!(
        "user_gemini_windows_stop.json",
        theirs(Kind::Gemini, &here, &STOP)
    );
    golden!(
        "user_copilot_windows_stop.json",
        theirs(Kind::Copilot, &here, &STOP)
    );
    golden!(
        "user_codex_windows_stop.json",
        theirs(Kind::Codex, &here, &STOP)
    );
    golden!(
        "user_antigravity_windows_stop.json",
        theirs(Kind::Antigravity, &here, &STOP)
    );
    golden!(
        "user_qwen_windows_stop.json",
        theirs(Kind::Qwen, &here, &STOP)
    );
    golden!(
        "user_factory_windows_stop.json",
        theirs(Kind::Factory, &here, &STOP)
    );
}

#[test]
fn a_persons_hook_on_windows_guard() {
    let here = windows();
    golden!(
        "user_claude_windows_guard.json",
        theirs(Kind::Claude, &here, &GUARD)
    );
    golden!(
        "user_cursor_windows_guard.json",
        theirs(Kind::Cursor, &here, &GUARD)
    );
    golden!(
        "user_gemini_windows_guard.json",
        theirs(Kind::Gemini, &here, &GUARD)
    );
    golden!(
        "user_copilot_windows_guard.json",
        theirs(Kind::Copilot, &here, &GUARD)
    );
    golden!(
        "user_codex_windows_guard.json",
        theirs(Kind::Codex, &here, &GUARD)
    );
    golden!(
        "user_antigravity_windows_guard.json",
        theirs(Kind::Antigravity, &here, &GUARD)
    );
    golden!(
        "user_qwen_windows_guard.json",
        theirs(Kind::Qwen, &here, &GUARD)
    );
    golden!(
        "user_factory_windows_guard.json",
        theirs(Kind::Factory, &here, &GUARD)
    );
}

#[test]
fn a_persons_hook_on_posix_stop() {
    let here = posix();
    golden!(
        "user_claude_posix_stop.json",
        theirs(Kind::Claude, &here, &STOP)
    );
    golden!(
        "user_cursor_posix_stop.json",
        theirs(Kind::Cursor, &here, &STOP)
    );
    golden!(
        "user_gemini_posix_stop.json",
        theirs(Kind::Gemini, &here, &STOP)
    );
    golden!(
        "user_copilot_posix_stop.json",
        theirs(Kind::Copilot, &here, &STOP)
    );
    golden!(
        "user_codex_posix_stop.json",
        theirs(Kind::Codex, &here, &STOP)
    );
    golden!(
        "user_antigravity_posix_stop.json",
        theirs(Kind::Antigravity, &here, &STOP)
    );
    golden!(
        "user_qwen_posix_stop.json",
        theirs(Kind::Qwen, &here, &STOP)
    );
    golden!(
        "user_factory_posix_stop.json",
        theirs(Kind::Factory, &here, &STOP)
    );
}

#[test]
fn a_persons_hook_on_posix_guard() {
    let here = posix();
    golden!(
        "user_claude_posix_guard.json",
        theirs(Kind::Claude, &here, &GUARD)
    );
    golden!(
        "user_cursor_posix_guard.json",
        theirs(Kind::Cursor, &here, &GUARD)
    );
    golden!(
        "user_gemini_posix_guard.json",
        theirs(Kind::Gemini, &here, &GUARD)
    );
    golden!(
        "user_copilot_posix_guard.json",
        theirs(Kind::Copilot, &here, &GUARD)
    );
    golden!(
        "user_codex_posix_guard.json",
        theirs(Kind::Codex, &here, &GUARD)
    );
    golden!(
        "user_antigravity_posix_guard.json",
        theirs(Kind::Antigravity, &here, &GUARD)
    );
    golden!(
        "user_qwen_posix_guard.json",
        theirs(Kind::Qwen, &here, &GUARD)
    );
    golden!(
        "user_factory_posix_guard.json",
        theirs(Kind::Factory, &here, &GUARD)
    );
}

#[test]
fn a_persons_hook_on_wsl_stop() {
    let here = wsl();
    golden!(
        "user_claude_wsl_stop.json",
        theirs(Kind::Claude, &here, &STOP)
    );
    golden!(
        "user_cursor_wsl_stop.json",
        theirs(Kind::Cursor, &here, &STOP)
    );
    golden!(
        "user_gemini_wsl_stop.json",
        theirs(Kind::Gemini, &here, &STOP)
    );
    golden!(
        "user_copilot_wsl_stop.json",
        theirs(Kind::Copilot, &here, &STOP)
    );
    golden!(
        "user_codex_wsl_stop.json",
        theirs(Kind::Codex, &here, &STOP)
    );
    golden!(
        "user_antigravity_wsl_stop.json",
        theirs(Kind::Antigravity, &here, &STOP)
    );
    golden!("user_qwen_wsl_stop.json", theirs(Kind::Qwen, &here, &STOP));
    golden!(
        "user_factory_wsl_stop.json",
        theirs(Kind::Factory, &here, &STOP)
    );
}

#[test]
fn a_persons_hook_on_wsl_guard() {
    let here = wsl();
    golden!(
        "user_claude_wsl_guard.json",
        theirs(Kind::Claude, &here, &GUARD)
    );
    golden!(
        "user_cursor_wsl_guard.json",
        theirs(Kind::Cursor, &here, &GUARD)
    );
    golden!(
        "user_gemini_wsl_guard.json",
        theirs(Kind::Gemini, &here, &GUARD)
    );
    golden!(
        "user_copilot_wsl_guard.json",
        theirs(Kind::Copilot, &here, &GUARD)
    );
    golden!(
        "user_codex_wsl_guard.json",
        theirs(Kind::Codex, &here, &GUARD)
    );
    golden!(
        "user_antigravity_wsl_guard.json",
        theirs(Kind::Antigravity, &here, &GUARD)
    );
    golden!(
        "user_qwen_wsl_guard.json",
        theirs(Kind::Qwen, &here, &GUARD)
    );
    golden!(
        "user_factory_wsl_guard.json",
        theirs(Kind::Factory, &here, &GUARD)
    );
}
