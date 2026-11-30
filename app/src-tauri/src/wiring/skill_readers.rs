use std::path::{Path, PathBuf};

use super::agents::Homes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillReader {
    pub id: &'static str,
    pub name: &'static str,
    roots: &'static [&'static [&'static str]],
}

impl SkillReader {
    fn roots(&self, home: &Path) -> impl Iterator<Item = PathBuf> + '_ {
        let home = home.to_path_buf();
        self.roots
            .iter()
            .map(move |steps| steps.iter().fold(home.clone(), |at, step| at.join(step)))
    }

    fn found(&self, homes: &Homes) -> Option<PathBuf> {
        self.roots(homes.home())
            .find(|root| homes.within(root) && root.is_dir())
    }
}

pub const SHARED_ONLY_READERS: [SkillReader; 8] = [
    SkillReader {
        id: "opencode",
        name: "OpenCode",
        roots: &[&[".config", "opencode"]],
    },
    SkillReader {
        id: "kilo",
        name: "Kilo Code",
        roots: &[&[".config", "kilo"], &[".kilo"]],
    },
    SkillReader {
        id: "factory",
        name: "Factory Droid",
        roots: &[&[".factory"]],
    },
    SkillReader {
        id: "amp",
        name: "Amp",
        roots: &[&[".config", "amp"]],
    },
    SkillReader {
        id: "qwen",
        name: "Qwen Code",
        roots: &[&[".qwen"]],
    },
    SkillReader {
        id: "roo",
        name: "Roo Code",
        roots: &[&[".roo"]],
    },
    SkillReader {
        id: "windsurf",
        name: "Windsurf",
        roots: &[&[".codeium", "windsurf"]],
    },
    SkillReader {
        id: "devin",
        name: "Devin Desktop",
        roots: &[&[".config", "devin"], &["AppData", "Roaming", "devin"]],
    },
];

pub const DEDICATED_SKILL_READERS: [SkillReader; 3] = [
    SkillReader {
        id: "kiro",
        name: "Kiro",
        roots: &[&[".kiro"]],
    },
    SkillReader {
        id: "cline",
        name: "Cline",
        roots: &[&[".cline"]],
    },
    SkillReader {
        id: "antigravity",
        name: "Antigravity",
        roots: &[&[".gemini", "config"], &[".gemini", "antigravity"]],
    },
];

pub fn detected_shared(homes: &Homes) -> Option<&'static str> {
    detected_shared_all(homes).into_iter().next()
}

pub fn detected_shared_all(homes: &Homes) -> Vec<&'static str> {
    SHARED_ONLY_READERS
        .iter()
        .filter(|one| one.found(homes).is_some())
        .map(|one| one.id)
        .collect()
}

pub fn detected_dedicated(homes: &Homes) -> Vec<(&'static str, PathBuf, PathBuf)> {
    DEDICATED_SKILL_READERS
        .iter()
        .filter_map(|one| {
            let root = one.found(homes)?;
            let skills = root.join("skills");
            Some((one.id, root, skills))
        })
        .collect()
}

pub fn dedicated_owner(homes: &Homes, at: &Path) -> Option<(&'static str, PathBuf)> {
    DEDICATED_SKILL_READERS.iter().find_map(|one| {
        one.roots(homes.home())
            .find(|root| {
                homes.within(root)
                    && (at.starts_with(root.join("skills")) || at.starts_with(root.join("rules")))
            })
            .map(|root| (one.id, root))
    })
}

fn reader(id: &str) -> Option<&'static SkillReader> {
    SHARED_ONLY_READERS
        .iter()
        .chain(&DEDICATED_SKILL_READERS)
        .find(|one| one.id == id)
}

pub fn reader_id(id: &str) -> Option<&'static str> {
    reader(id).map(|one| one.id)
}

pub fn reader_name(id: &str) -> Option<&'static str> {
    reader(id).map(|one| one.name)
}

pub fn dedicated_id(id: &str) -> Option<&'static str> {
    DEDICATED_SKILL_READERS
        .iter()
        .find(|one| one.id == id)
        .map(|one| one.id)
}
