use serde_json::{Map, Value};

pub const HOOKS: &str = "hooks";
pub const START: &str = "start";
pub const TOOL: &str = "tool";
pub const EDIT: &str = "edit";
pub const SHELL: &str = "shell";
pub const STOP: &str = "stop";
pub const BEFORE: &str = "before";
pub const SKILL: &str = "skill";
pub const TYPED: &str = "typed";
pub const SKILL_MOMENTS: [&str; 2] = [SKILL, TYPED];

const ANTIGRAVITY_ROOT: &str = "tisty";
const START_SECONDS: u64 = 15;
pub const TURN_SECONDS: u64 = 10;

pub const PROSE_WRITTEN: &str = concat!(
    r"(\.([mM][dD]|[mM][aA][rR][kK][dD][oO][wW][nN]|[tT][xX][tT]|[rR][sS][tT]|[aA][dD][oO][cC]|[oO][rR][gG])",
    r"|\b([hH][aA][nN][dD][oO][fF][fF]|[nN][oO][tT][eE][sS]|[tT][oO][dD][oO]|[pP][lL][aA][nN]|[pP][rR][oO][mM][pP][tT]|[bB][rR][iI][eE][fF])\b)"
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Claude,
    Cursor,
    Gemini,
    Copilot,
    Codex,
    Antigravity,
    Qwen,
    Factory,
    Devin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Grouped,
    Flat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub event: &'static str,
    pub matcher: Option<&'static str>,
    pub moment: &'static str,
    pub shape: Shape,
}

impl Entry {
    pub fn seconds(self) -> u64 {
        seconds(self.moment)
    }
}

pub fn seconds(moment: &str) -> u64 {
    match moment {
        START => START_SECONDS,
        _ => TURN_SECONDS,
    }
}

const fn grouped(
    event: &'static str,
    matcher: Option<&'static str>,
    moment: &'static str,
) -> Entry {
    Entry {
        event,
        matcher,
        moment,
        shape: Shape::Grouped,
    }
}

const fn flat(event: &'static str, matcher: Option<&'static str>, moment: &'static str) -> Entry {
    Entry {
        event,
        matcher,
        moment,
        shape: Shape::Flat,
    }
}

const CLAUDE: &[Entry] = &[
    grouped("SessionStart", None, START),
    grouped(
        "PostToolUse",
        Some("Edit|Write|MultiEdit|NotebookEdit"),
        TOOL,
    ),
    grouped(
        "PostToolUse",
        Some("^(mcp__(tisty|plugin_tisty_tisty)__|MCP:)"),
        TOOL,
    ),
    grouped("PostToolUse", Some("^(Bash|PowerShell)$"), SHELL),
    grouped("Stop", None, STOP),
    grouped(
        "PreToolUse",
        Some("^(Write|Bash|PowerShell|mcp__ccd_session__start_session)$"),
        BEFORE,
    ),
    grouped("PostToolUse", Some("^Skill$"), SKILL),
    grouped("UserPromptExpansion", None, TYPED),
];

const CURSOR: &[Entry] = &[
    flat("sessionStart", None, START),
    flat("afterFileEdit", None, EDIT),
    flat("afterMCPExecution", None, TOOL),
    flat("afterShellExecution", None, SHELL),
    flat("stop", None, STOP),
    flat("preToolUse", Some("Write"), BEFORE),
    flat("beforeShellExecution", Some(PROSE_WRITTEN), BEFORE),
];

const GEMINI: &[Entry] = &[
    grouped("SessionStart", Some("*"), START),
    grouped("AfterTool", Some("^(write_file|replace)$"), TOOL),
    grouped("AfterTool", Some("^mcp_tisty_"), TOOL),
    grouped("AfterTool", Some("^run_shell_command$"), SHELL),
    grouped("AfterAgent", None, STOP),
    grouped(
        "BeforeTool",
        Some("^(write_file|run_shell_command)$"),
        BEFORE,
    ),
    grouped("AfterTool", Some("^activate_skill$"), SKILL),
];

const COPILOT: &[Entry] = &[
    flat("sessionStart", None, START),
    flat(
        "postToolUse",
        Some("create|edit|apply_patch|str_replace_editor"),
        TOOL,
    ),
    flat("postToolUse", Some("tisty-.*"), TOOL),
    flat("postToolUse", Some("bash|powershell|shell"), SHELL),
    flat("agentStop", None, STOP),
    flat("preToolUse", Some("create|bash|powershell|shell"), BEFORE),
    flat("postToolUse", Some("^skill$"), SKILL),
    flat("userPromptSubmitted", None, TYPED),
];

const CODEX: &[Entry] = &[
    grouped("SessionStart", None, START),
    grouped("PostToolUse", Some("^apply_patch$"), TOOL),
    grouped("PostToolUse", Some("^mcp__tisty__"), TOOL),
    grouped("PostToolUse", Some("^Bash$"), SHELL),
    grouped("Stop", None, STOP),
    grouped("PreToolUse", Some("^(Bash|apply_patch)$"), BEFORE),
    grouped("UserPromptSubmit", None, TYPED),
];

// Antigravity CLI 1.5.27 calls its tools `write_file`, `edit_file` and `call_mcp_tool`; the older
// names still ship inside it, so both are matched.
pub const ANTIGRAVITY_WRITES: &str =
    "^(write_file|edit_file|write_to_file|replace_file_content|multi_replace_file_content)$";
pub const ANTIGRAVITY_MCP: &str = "^(call_mcp_tool$|mcp_tisty_)";
pub const ANTIGRAVITY_BEFORE: &str = "^(write_file|write_to_file|run_command)$";

const ANTIGRAVITY: &[Entry] = &[
    flat("SessionStart", None, START),
    grouped("PostToolUse", Some(ANTIGRAVITY_WRITES), TOOL),
    grouped("PostToolUse", Some(ANTIGRAVITY_MCP), TOOL),
    grouped("PostToolUse", Some("^run_command$"), SHELL),
    flat("Stop", None, STOP),
    grouped("PreToolUse", Some(ANTIGRAVITY_BEFORE), BEFORE),
];

const QWEN: &[Entry] = &[
    grouped("SessionStart", Some("*"), START),
    grouped("PostToolUse", Some("^(write_file|edit)$"), TOOL),
    grouped("PostToolUse", Some("^mcp__tisty__"), TOOL),
    grouped("PostToolUse", Some("^run_shell_command$"), SHELL),
    grouped("Stop", None, STOP),
    grouped(
        "PreToolUse",
        Some("^(write_file|run_shell_command)$"),
        BEFORE,
    ),
    grouped("PostToolUse", Some("^skill$"), SKILL),
    grouped("UserPromptExpansion", None, TYPED),
];

const FACTORY: &[Entry] = &[
    grouped("SessionStart", None, START),
    grouped("PostToolUse", Some("^(Create|Edit|ApplyPatch)$"), TOOL),
    grouped("PostToolUse", Some("^(tisty___|mcp__tisty__)"), TOOL),
    grouped("PostToolUse", Some("^Execute$"), SHELL),
    grouped("Stop", None, STOP),
    grouped("PreToolUse", Some("^(Create|Execute)$"), BEFORE),
];

const DEVIN: &[Entry] = &[
    grouped("SessionStart", None, START),
    grouped("PostToolUse", Some("^(write|edit|apply_patch)$"), TOOL),
    grouped("PostToolUse", Some("^mcp__tisty__"), TOOL),
    grouped("PostToolUse", Some("^exec$"), SHELL),
    grouped("Stop", None, STOP),
    grouped("PreToolUse", Some("^(write|exec|apply_patch)$"), BEFORE),
];

pub const ALL: [Kind; 9] = [
    Kind::Claude,
    Kind::Cursor,
    Kind::Gemini,
    Kind::Copilot,
    Kind::Codex,
    Kind::Antigravity,
    Kind::Qwen,
    Kind::Factory,
    Kind::Devin,
];

impl Kind {
    pub fn named(client: &str) -> Option<Kind> {
        ALL.into_iter().find(|kind| kind.client() == client)
    }

    pub fn client(self) -> &'static str {
        match self {
            Kind::Claude => "claude-code",
            Kind::Cursor => "cursor",
            Kind::Gemini => "gemini-cli",
            Kind::Copilot => "copilot",
            Kind::Codex => "codex",
            Kind::Antigravity => "antigravity",
            Kind::Qwen => "qwen",
            Kind::Factory => "factory",
            Kind::Devin => "devin",
        }
    }

    pub fn mark(self) -> String {
        format!("hook {}", self.client())
    }

    pub fn root(self) -> Option<&'static str> {
        match self {
            Kind::Antigravity => Some(ANTIGRAVITY_ROOT),
            Kind::Factory => None,
            _ => Some(HOOKS),
        }
    }

    pub fn events(self) -> &'static [&'static str] {
        match self {
            Kind::Claude | Kind::Qwen => &[
                "SessionStart",
                "PreToolUse",
                "PostToolUse",
                "Stop",
                "UserPromptExpansion",
            ],
            Kind::Codex => &[
                "SessionStart",
                "PreToolUse",
                "PostToolUse",
                "Stop",
                "UserPromptSubmit",
            ],
            Kind::Antigravity | Kind::Factory | Kind::Devin => {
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
            Kind::Copilot => &[
                "sessionStart",
                "preToolUse",
                "postToolUse",
                "agentStop",
                "userPromptSubmitted",
            ],
        }
    }

    pub fn table(self) -> &'static [Entry] {
        match self {
            Kind::Claude => CLAUDE,
            Kind::Cursor => CURSOR,
            Kind::Gemini => GEMINI,
            Kind::Copilot => COPILOT,
            Kind::Codex => CODEX,
            Kind::Antigravity => ANTIGRAVITY,
            Kind::Qwen => QWEN,
            Kind::Factory => FACTORY,
            Kind::Devin => DEVIN,
        }
    }

    pub fn laid(self, run: impl Fn(Entry) -> Value) -> Vec<(&'static str, Value)> {
        self.table()
            .iter()
            .map(|entry| (entry.event, self.held(*entry, run(*entry))))
            .collect()
    }

    pub fn hooks(self, run: impl Fn(Entry) -> Value) -> Value {
        let mut all = Map::new();
        for (event, entry) in self.laid(run) {
            let listed = all.entry(event).or_insert_with(|| Value::Array(Vec::new()));
            if let Value::Array(list) = listed {
                list.push(entry);
            }
        }
        Value::Object(all)
    }

    pub fn held(self, entry: Entry, mut run: Value) -> Value {
        if self == Kind::Cursor && entry.moment == STOP {
            set(&mut run, "loop_limit", Value::Null);
        }
        match (entry.shape, entry.matcher) {
            (Shape::Grouped, Some(matcher)) => {
                serde_json::json!({ "matcher": matcher, "hooks": [run] })
            }
            (Shape::Grouped, None) => serde_json::json!({ "hooks": [run] }),
            (Shape::Flat, Some(matcher)) => {
                set(&mut run, "matcher", Value::from(matcher));
                run
            }
            (Shape::Flat, None) => run,
        }
    }
}

fn set(run: &mut Value, key: &str, value: Value) {
    if let Value::Object(fields) = run {
        fields.insert(key.to_string(), value);
    }
}

#[cfg(test)]
#[path = "hook_table_test.rs"]
mod tests;
