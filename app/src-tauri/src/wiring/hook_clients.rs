use std::path::PathBuf;

use serde_json::{Value, json};

use super::hooks::{BEFORE, HOOKS, Kind, SHELL, windows};
use super::places::Place;

/// Antigravity keys its hooks by name, so Tisty's live under a name of their own.
const ANTIGRAVITY_ROOT: &str = "tisty";
const START_SECONDS: u64 = 15;
const TURN_SECONDS: u64 = 5;
const BEFORE_SECONDS: u64 = 3;
// Cursor runs a case-sensitive JS RegExp, so character classes match TODO/NOTES/.MD without ES2025 modifiers.
pub(super) const PROSE_WRITTEN: &str = concat!(
    r"(\.([mM][dD]|[mM][aA][rR][kK][dD][oO][wW][nN]|[tT][xX][tT]|[rR][sS][tT]|[aA][dD][oO][cC]|[oO][rR][gG])",
    r"|\b([hH][aA][nN][dD][oO][fF][fF]|[nN][oO][tT][eE][sS]|[tT][oO][dD][oO]|[pP][lL][aA][nN]|[pP][rR][oO][mM][pP][tT]|[bB][rR][iI][eE][fF])\b)"
);

impl Kind {
    pub fn file(self, place: &Place) -> Option<PathBuf> {
        place.resolve(match self {
            Kind::Claude => "~/.claude/settings.json",
            Kind::Cursor => "~/.cursor/hooks.json",
            Kind::Gemini => "~/.gemini/settings.json",
            Kind::Copilot => "~/.copilot/hooks/tisty.json",
            Kind::Codex => "~/.codex/hooks.json",
            // Antigravity CLI reads hooks here, never from its own settings.json.
            Kind::Antigravity => "~/.gemini/config/hooks.json",
            Kind::Qwen => "~/.qwen/settings.json",
            Kind::Factory => "~/.factory/hooks.json",
        })
    }

    pub(super) fn root(self) -> Option<&'static str> {
        match self {
            Kind::Antigravity => Some(ANTIGRAVITY_ROOT),
            Kind::Factory => None,
            _ => Some(HOOKS),
        }
    }

    pub(super) fn client(self) -> &'static str {
        match self {
            Kind::Claude => "claude-code",
            Kind::Cursor => "cursor",
            Kind::Gemini => "gemini-cli",
            Kind::Copilot => "copilot",
            Kind::Codex => "codex",
            Kind::Antigravity => "antigravity",
            Kind::Qwen => "qwen",
            Kind::Factory => "factory",
        }
    }

    pub(super) fn mark(self) -> String {
        format!("hook {}", self.client())
    }

    pub(super) fn events(self) -> &'static [&'static str] {
        match self {
            Kind::Claude | Kind::Codex | Kind::Antigravity | Kind::Qwen | Kind::Factory => {
                &["SessionStart", "PreToolUse", "PostToolUse", "Stop"]
            }
            Kind::Cursor => &[
                "sessionStart",
                "preToolUse",
                "beforeShellExecution",
                "afterShellExecution",
                "afterFileEdit",
                "afterMCPExecution",
                "stop",
            ],
            Kind::Gemini => &["SessionStart", "BeforeTool", "AfterTool", "AfterAgent"],
            Kind::Copilot => &["sessionStart", "preToolUse", "postToolUse", "agentStop"],
        }
    }

    pub(super) fn entries(self, place: &Place) -> Vec<(&'static str, Value)> {
        let mut all = self.turn_entries(place);
        all.extend(self.before_entries(place));
        all
    }

    fn before_entries(self, place: &Place) -> Vec<(&'static str, Value)> {
        let run = self.run(place, BEFORE, BEFORE_SECONDS);
        let matched = |matcher: &str| {
            let mut run = run.clone();
            run["matcher"] = json!(matcher);
            run
        };
        match self {
            Kind::Claude => vec![(
                "PreToolUse",
                json!({
                    "matcher": "^(Write|Bash|PowerShell|mcp__ccd_session__start_session)$",
                    "hooks": [run]
                }),
            )],
            Kind::Cursor => vec![
                ("preToolUse", matched("Write")),
                ("beforeShellExecution", matched(PROSE_WRITTEN)),
            ],
            Kind::Gemini => vec![(
                "BeforeTool",
                json!({ "matcher": "^(write_file|run_shell_command)$", "hooks": [run] }),
            )],
            Kind::Copilot => vec![("preToolUse", matched("create|bash|powershell|shell"))],
            Kind::Codex => vec![(
                "PreToolUse",
                json!({ "matcher": "^(Bash|apply_patch)$", "hooks": [run] }),
            )],
            Kind::Antigravity => vec![(
                "PreToolUse",
                json!({ "matcher": "^(write_to_file|run_command)$", "hooks": [run] }),
            )],
            Kind::Qwen => vec![(
                "PreToolUse",
                json!({ "matcher": "^(write_file|run_shell_command)$", "hooks": [run] }),
            )],
            Kind::Factory => vec![(
                "PreToolUse",
                json!({ "matcher": "^(Create|Execute)$", "hooks": [run] }),
            )],
        }
    }

    fn turn_entries(self, place: &Place) -> Vec<(&'static str, Value)> {
        let run = |moment: &str, seconds: u64| self.run(place, moment, seconds);
        let start = run("start", START_SECONDS);
        let tool = run("tool", TURN_SECONDS);
        let stop = run("stop", TURN_SECONDS);
        let shell = run(SHELL, TURN_SECONDS);
        let after_shell = |matcher: &str| json!({ "matcher": matcher, "hooks": [shell.clone()] });
        match self {
            Kind::Claude => vec![
                ("SessionStart", json!({ "hooks": [start] })),
                (
                    "PostToolUse",
                    json!({ "matcher": "Edit|Write|MultiEdit|NotebookEdit", "hooks": [tool] }),
                ),
                (
                    "PostToolUse",
                    json!({ "matcher": "^(mcp__(tisty|plugin_tisty_tisty)__|MCP:)", "hooks": [tool] }),
                ),
                ("PostToolUse", after_shell("^(Bash|PowerShell)$")),
                ("Stop", json!({ "hooks": [stop] })),
            ],
            Kind::Cursor => {
                let mut stop = stop;
                // Cursor counts follow-ups over a whole conversation; Tisty's marks keep it to one a turn.
                stop["loop_limit"] = Value::Null;
                vec![
                    ("sessionStart", start),
                    ("afterFileEdit", run("edit", TURN_SECONDS)),
                    ("afterMCPExecution", tool),
                    ("afterShellExecution", shell),
                    ("stop", stop),
                ]
            }
            Kind::Gemini => vec![
                ("SessionStart", json!({ "matcher": "*", "hooks": [start] })),
                (
                    "AfterTool",
                    json!({ "matcher": "^(write_file|replace)$", "hooks": [tool] }),
                ),
                (
                    "AfterTool",
                    json!({ "matcher": "^mcp_tisty_", "hooks": [tool] }),
                ),
                ("AfterTool", after_shell("^run_shell_command$")),
                ("AfterAgent", json!({ "hooks": [stop] })),
            ],
            Kind::Copilot => {
                let mut edits = tool.clone();
                edits["matcher"] = json!("create|edit|apply_patch|str_replace_editor");
                let mut ours = tool;
                ours["matcher"] = json!("tisty-.*");
                let mut shells = shell;
                shells["matcher"] = json!("bash|powershell|shell");
                vec![
                    ("sessionStart", start),
                    ("postToolUse", edits),
                    ("postToolUse", ours),
                    ("postToolUse", shells),
                    ("agentStop", stop),
                ]
            }
            Kind::Codex => vec![
                ("SessionStart", json!({ "hooks": [start] })),
                (
                    "PostToolUse",
                    json!({ "matcher": "^apply_patch$", "hooks": [tool] }),
                ),
                (
                    "PostToolUse",
                    json!({ "matcher": "^mcp__tisty__", "hooks": [tool] }),
                ),
                ("PostToolUse", after_shell("^Bash$")),
                ("Stop", json!({ "hooks": [stop] })),
            ],
            Kind::Antigravity => vec![
                ("SessionStart", start),
                (
                    "PostToolUse",
                    json!({
                        "matcher": "^(write_to_file|replace_file_content|multi_replace_file_content)$",
                        "hooks": [tool]
                    }),
                ),
                (
                    "PostToolUse",
                    json!({ "matcher": "^mcp_tisty_", "hooks": [tool] }),
                ),
                ("PostToolUse", after_shell("^run_command$")),
                ("Stop", stop),
            ],
            Kind::Qwen => vec![
                ("SessionStart", json!({ "matcher": "*", "hooks": [start] })),
                (
                    "PostToolUse",
                    json!({ "matcher": "^(write_file|edit)$", "hooks": [tool] }),
                ),
                (
                    "PostToolUse",
                    json!({ "matcher": "^mcp__tisty__", "hooks": [tool] }),
                ),
                ("PostToolUse", after_shell("^run_shell_command$")),
                ("Stop", json!({ "hooks": [stop] })),
            ],
            Kind::Factory => vec![
                ("SessionStart", json!({ "hooks": [start] })),
                (
                    "PostToolUse",
                    json!({ "matcher": "^(Create|Edit|ApplyPatch)$", "hooks": [tool] }),
                ),
                (
                    "PostToolUse",
                    json!({ "matcher": "^(tisty___|mcp__tisty__)", "hooks": [tool] }),
                ),
                ("PostToolUse", after_shell("^Execute$")),
                ("Stop", json!({ "hooks": [stop] })),
            ],
        }
    }

    fn run(self, place: &Place, moment: &str, seconds: u64) -> Value {
        let args = ["hook", self.client(), moment];
        let named = format!("tisty-{moment}");
        self.run_with(place, &args, seconds, moment == BEFORE, &named)
    }

    pub(super) fn run_with(
        self,
        place: &Place,
        args: &[&str],
        seconds: u64,
        never_fails: bool,
        named: &str,
    ) -> Value {
        match self {
            Kind::Claude => json!({
                "type": "command", "command": place.command, "args": args, "timeout": seconds
            }),
            Kind::Cursor => json!({ "command": self.spoken(place, args), "timeout": seconds }),
            Kind::Gemini | Kind::Qwen => json!({
                "name": named, "type": "command",
                "command": self.spoken(place, args), "timeout": seconds * 1_000
            }),
            Kind::Codex | Kind::Antigravity | Kind::Factory => json!({
                "type": "command", "command": self.spoken(place, args), "timeout": seconds
            }),
            // Copilot refuses the call when this hook fails, so it goes through a shell that never does.
            Kind::Copilot if never_fails => {
                let said = self.spoken(place, args);
                let (shell, never_fails) = match windows(place) {
                    true => ("powershell", format!("{said}; exit 0")),
                    false => ("bash", format!("{said} || true")),
                };
                let mut run = json!({ "type": "command", "timeoutSec": seconds });
                run[shell] = json!(never_fails);
                run
            }
            Kind::Copilot => json!({
                "type": "command", "exec": place.command, "args": args, "timeoutSec": seconds
            }),
        }
    }

    pub(super) fn spoken(self, place: &Place, args: &[&str]) -> String {
        format!("{} {}", self.quoted(place), args.join(" "))
    }

    // On Windows Codex, Antigravity, Qwen Code and Factory Droid run hooks through cmd.exe, others through PowerShell; macOS and WSL2 use a POSIX shell.
    pub(super) fn quoted(self, place: &Place) -> String {
        match (windows(place), self) {
            (true, Kind::Codex | Kind::Antigravity | Kind::Qwen | Kind::Factory) => {
                format!("\"{}\"", place.command)
            }
            (true, _) => format!("& '{}'", place.command.replace('\'', "''")),
            (false, _) => format!("'{}'", place.command.replace('\'', "'\\''")),
        }
    }
}
