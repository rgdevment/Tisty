use std::collections::BTreeSet;

use super::{GLOBAL, Kind, doc_of};

// A file key no document can have, so nothing in the store ever stands for Tisty's own skills.
pub const BUILTIN: &str = "tisty:skill/";

const SHIPPED: [(&str, &str); 6] = [
    (
        "tisty-consolidate/SKILL.md",
        include_str!("skills/tisty-consolidate/SKILL.md"),
    ),
    (
        "tisty-daily/SKILL.md",
        include_str!("skills/tisty-daily/SKILL.md"),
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
        "tisty-plan/SKILL.md",
        include_str!("skills/tisty-plan/SKILL.md"),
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

pub fn shipped_skills() -> BTreeSet<String> {
    SHIPPED
        .iter()
        .map(|(name, _)| skill_of(name).to_string())
        .collect()
}

#[cfg(test)]
#[path = "builtin_test.rs"]
mod tests;
