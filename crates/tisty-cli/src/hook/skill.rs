use serde::Deserialize;
use tisty_core::hook_table::{SKILL, TYPED};
use tisty_core::skill_runs::{self, By, SkillRun};

const MCP_PROMPT: &str = "mcp_prompt";
// The skill tool of each agent: Claude Code, Gemini CLI, then Copilot CLI, Qwen Code and OpenCode.
const SKILL_TOOLS: [&str; 3] = ["Skill", "activate_skill", "skill"];

#[derive(Debug, Default, Deserialize)]
struct Heard {
    #[serde(default, alias = "toolName")]
    tool_name: Option<String>,
    #[serde(default)]
    tool_input: Option<Named>,
    // Copilot CLI hands its arguments over as `toolArgs`, an object or JSON inside a string.
    #[serde(default, rename = "toolArgs")]
    tool_args: Option<Args>,
    #[serde(default)]
    command_name: Option<String>,
    #[serde(default)]
    expansion_type: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct Named {
    #[serde(default)]
    skill: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Args {
    Named(Named),
    Said(String),
    Other(serde::de::IgnoredAny),
}

impl Args {
    fn named(self) -> Option<Named> {
        match self {
            Args::Named(named) => Some(named),
            Args::Said(said) => serde_json::from_str(&said).ok(),
            Args::Other(_) => None,
        }
    }
}

impl Named {
    fn said(self) -> Option<String> {
        self.skill.or(self.name)
    }
}

pub(crate) fn by(moment: &str) -> Option<By> {
    match moment {
        SKILL => Some(By::Agent),
        TYPED => Some(By::Person),
        _ => None,
    }
}

pub(crate) fn named(raw: &[u8], by: By) -> Option<String> {
    let heard: Heard = serde_json::from_slice(raw).ok()?;
    let said = match by {
        // The matcher already picks the skill tool; a call named otherwise is not a skill.
        By::Agent
            if heard
                .tool_name
                .as_deref()
                .is_some_and(|tool| !SKILL_TOOLS.contains(&tool)) =>
        {
            None
        }
        By::Agent => heard
            .tool_input
            .and_then(Named::said)
            .or_else(|| heard.tool_args.and_then(Args::named).and_then(Named::said)),
        By::Person if heard.expansion_type.as_deref() == Some(MCP_PROMPT) => None,
        By::Person => heard.command_name,
    }?;
    Some(said).filter(|one| !one.trim().is_empty())
}

pub(crate) fn kept(cache: &std::path::Path, agent: &str, raw: &[u8], by: By, at: i128) {
    let Some(skill) = named(raw, by) else {
        return;
    };
    let Ok(at) = jiff::Timestamp::from_nanosecond(at) else {
        return;
    };
    if let Some(run) = SkillRun::of(at, agent, &skill, by) {
        skill_runs::kept(cache, &run);
    }
}

#[cfg(test)]
#[path = "skill_test.rs"]
mod tests;
