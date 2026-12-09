use serde::Deserialize;
use tisty_core::hook_table::{SKILL, TYPED};
use tisty_core::skill_runs::{self, By, SkillRun};

const MCP_PROMPT: &str = "mcp_prompt";

#[derive(Debug, Default, Deserialize)]
struct Heard {
    #[serde(default)]
    tool_input: Option<Named>,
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
        By::Agent => heard
            .tool_input
            .and_then(|input| input.skill.or(input.name)),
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
