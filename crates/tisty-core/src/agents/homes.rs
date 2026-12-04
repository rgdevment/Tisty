use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tisty_platform::{Current, Facts};

pub const MOVED_BY: [&str; 6] = [
    "CLAUDE_CONFIG_DIR",
    "CODEX_HOME",
    "COPILOT_HOME",
    "DSH_AGENTS_HOME",
    "DSH_HOME",
    "GEMINI_CLI_HOME",
];

pub const KNOWN: [&str; 6] = ["claude", "codex", "copilot", "gemini", "cursor", "dsh"];

pub type Told = BTreeMap<&'static str, PathBuf>;

pub fn assistant_root(home: &Path, told: &Told, id: &str) -> Option<PathBuf> {
    let moved =
        |named: &str, usual: &str| told.get(named).cloned().unwrap_or_else(|| home.join(usual));
    Some(match id {
        "claude" => moved("CLAUDE_CONFIG_DIR", ".claude"),
        "codex" => moved("CODEX_HOME", ".codex"),
        "copilot" => moved("COPILOT_HOME", ".copilot"),
        // Gemini's variable stands for the home folder, and the CLI still keeps `.gemini` inside it.
        "gemini" => told
            .get("GEMINI_CLI_HOME")
            .map_or(home, PathBuf::as_path)
            .join(".gemini"),
        "cursor" => home.join(".cursor"),
        "dsh" => moved("DSH_HOME", ".dsh"),
        _ => return None,
    })
}

pub fn assistant_folders(home: &Path, told: &Told) -> Vec<PathBuf> {
    KNOWN
        .iter()
        .filter_map(|id| assistant_root(home, told, id))
        .chain([told
            .get("DSH_AGENTS_HOME")
            .cloned()
            .unwrap_or_else(|| home.join(".agents"))])
        .collect()
}

pub fn extra_skill_folders(home: &Path) -> [PathBuf; 5] {
    [
        home.join(".cline"),
        home.join(".codeium").join("windsurf"),
        home.join(".kiro"),
        home.join(".qwen"),
        home.join(".roo"),
    ]
}

pub fn guarded_folders(home: &Path, told: &Told) -> Vec<PathBuf> {
    let mut all = assistant_folders(home, told);
    all.extend(extra_skill_folders(home));
    all
}

pub fn inside_any(at: &Path, folders: &[PathBuf]) -> bool {
    folders
        .iter()
        .filter_map(|one| one.canonicalize().ok())
        .any(|one| at.starts_with(one))
}

fn var(named: &str) -> Option<PathBuf> {
    std::env::var_os(named).map(PathBuf::from)
}

pub fn home_here() -> Option<PathBuf> {
    var(Current::HOME_VAR)
}

// A relative folder would land wherever Tisty happens to run, so it counts as never said.
pub fn told_here() -> Told {
    MOVED_BY
        .into_iter()
        .filter_map(|named| var(named).map(|at| (named, at)))
        .filter(|(_, at)| at.is_absolute())
        .collect()
}

pub fn inside_an_assistant(at: &Path) -> bool {
    let told = told_here();
    let folders = match home_here().filter(|home| home.is_absolute()) {
        Some(home) => guarded_folders(&home, &told),
        None => told_alone(&told),
    };
    inside_any(at, &folders)
}

fn told_alone(told: &Told) -> Vec<PathBuf> {
    told.iter()
        .map(|(named, at)| match *named {
            "GEMINI_CLI_HOME" => at.join(".gemini"),
            _ => at.clone(),
        })
        .collect()
}

#[cfg(test)]
#[path = "homes_test.rs"]
mod tests;
