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
        copilot: None,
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

const CLAUDE_OWN: &str = "{
  \"model\": \"opus\",
  \"hooks\": {
    \"Stop\": [
      { \"hooks\": [ { \"type\": \"command\", \"command\": \"say done\" } ] }
    ]
  }
}
";

const GUARD: Hook = Hook {
    name: "guard.sh",
    event: Event::BeforeTool,
    tools: Tools::Shell,
    timeout: 5,
    wsl: None,
};

const COPILOT_POSIX_GUARD: &str = r#"{
  "hooks": {
    "preToolUse": [
    {
      "bash": "'/Users/a b/bin/tisty' run-hook --name guard.sh --agent copilot || true",
      "matcher": "^(bash|powershell)$",
      "timeoutSec": 7,
      "type": "command"
    }
  ]
  },
  "version": 1
}
"#;

fn own(kind: Kind, text: &str, here: &Place) -> String {
    with(kind, text, here).unwrap_or_else(|| "none".to_string())
}

fn quiet(kind: Kind, text: &str, here: &Place) -> String {
    with_skill_use(kind, text, here, false).unwrap_or_else(|| "none".to_string())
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
fn own_hooks_of_each_agent_in_the_quoting_of_its_shell() {
    golden!("claude_quote.json", own(Kind::Claude, "", &quote()));
    golden!("cursor_windows.json", own(Kind::Cursor, "", &windows()));
    golden!("gemini_quote.json", own(Kind::Gemini, "", &quote()));
    golden!("copilot_windows.json", own(Kind::Copilot, "", &windows()));
    golden!("codex_windows.json", own(Kind::Codex, "", &windows()));
    golden!(
        "antigravity_windows.json",
        own(Kind::Antigravity, "", &windows())
    );
    golden!("qwen_windows.json", own(Kind::Qwen, "", &windows()));
    golden!("factory_posix.json", own(Kind::Factory, "", &posix()));
}

#[test]
fn own_hooks_beside_a_persons_own() {
    golden!(
        "claude_existing.json",
        own(Kind::Claude, CLAUDE_OWN, &posix())
    );
}

#[test]
fn own_hooks_of_claude_with_skill_use_off_stay_as_they_were_before_the_skill_entries() {
    golden!("claude_quote_quiet.json", quiet(Kind::Claude, "", &quote()));
    golden!(
        "claude_existing_quiet.json",
        quiet(Kind::Claude, CLAUDE_OWN, &posix())
    );
}

#[test]
fn own_hooks_of_gemini_qwen_copilot_and_codex_with_skill_use_off_stay_as_they_were_before_the_skill_entries()
 {
    golden!(
        "codex_windows_quiet.json",
        quiet(Kind::Codex, "", &windows())
    );
    golden!("gemini_quote_quiet.json", quiet(Kind::Gemini, "", &quote()));
    golden!("qwen_windows_quiet.json", quiet(Kind::Qwen, "", &windows()));
    golden!(
        "copilot_windows_quiet.json",
        quiet(Kind::Copilot, "", &windows())
    );
}

#[test]
fn a_persons_hook_for_copilot_on_both_shells() {
    golden!(
        "user_copilot_windows_guard.json",
        theirs(Kind::Copilot, &windows(), &GUARD)
    );
    settle(
        "copilot posix guard",
        COPILOT_POSIX_GUARD,
        &theirs(Kind::Copilot, &posix(), &GUARD),
    );
}
