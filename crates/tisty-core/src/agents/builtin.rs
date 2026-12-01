use std::collections::BTreeSet;

use super::{GLOBAL, Kind, doc_of};

// A file key no document can have, so nothing in the store ever stands for Tisty's own skills.
pub const BUILTIN: &str = "tisty:skill/";

const SHIPPED: [(&str, &str); 8] = [
    (
        "tisty-bug/SKILL.md",
        include_str!("skills/tisty-bug/SKILL.md"),
    ),
    (
        "tisty-consolidate/SKILL.md",
        include_str!("skills/tisty-consolidate/SKILL.md"),
    ),
    (
        "tisty-daily/SKILL.md",
        include_str!("skills/tisty-daily/SKILL.md"),
    ),
    (
        "tisty-define/SKILL.md",
        include_str!("skills/tisty-define/SKILL.md"),
    ),
    (
        "tisty-handoff/SKILL.md",
        include_str!("skills/tisty-handoff/SKILL.md"),
    ),
    (
        "tisty-idea/SKILL.md",
        include_str!("skills/tisty-idea/SKILL.md"),
    ),
    (
        "tisty-report/SKILL.md",
        include_str!("skills/tisty-report/SKILL.md"),
    ),
    (
        "tisty-task/SKILL.md",
        include_str!("skills/tisty-task/SKILL.md"),
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bundled {
    pub skill: String,
    pub name: String,
    pub body: String,
}

impl Bundled {
    pub fn file(&self) -> String {
        format!("{BUILTIN}{}", self.name)
    }
}

pub fn builtin(file: &str) -> bool {
    file.starts_with(BUILTIN)
}

pub fn skill_of(name: &str) -> &str {
    name.split_once('/').map_or(name, |(folder, _)| folder)
}

pub fn shipped() -> Vec<Bundled> {
    SHIPPED
        .iter()
        .filter_map(|(name, text)| {
            let body = doc_of(GLOBAL, Kind::Skill, name, text.as_bytes()).ok()?;
            Some(Bundled {
                skill: skill_of(name).to_string(),
                name: name.to_string(),
                body,
            })
        })
        .collect()
}

pub fn taught(skill: &str) -> Option<&'static str> {
    let name = format!("{skill}/SKILL.md");
    let (_, text) = SHIPPED.iter().find(|(one, _)| *one == name)?;
    body_of(text)
}

fn body_of(text: &str) -> Option<&str> {
    let rest = text
        .strip_prefix("---")?
        .trim_start_matches('\r')
        .strip_prefix('\n')?;
    let (close, _) = rest
        .match_indices("\n---")
        .find(|(at, _)| matches!(rest[at + 4..].chars().next(), Some('\n' | '\r')))?;
    Some(rest[close + 4..].trim_start_matches(['\r', '\n']))
}

pub fn shipped_skills() -> BTreeSet<String> {
    SHIPPED
        .iter()
        .map(|(name, _)| skill_of(name).to_string())
        .collect()
}

#[cfg(test)]
#[path = "builtin_test.rs"]
mod tests;
