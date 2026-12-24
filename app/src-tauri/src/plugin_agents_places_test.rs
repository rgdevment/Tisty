use std::path::{Path, PathBuf};

use super::{hook_named, place_named};
use crate::wiring::agents::Homes;
use crate::wiring::places::{Os, Place};

fn at(parts: &[&str]) -> PathBuf {
    let root = std::env::temp_dir().join("tisty-named");
    parts.iter().fold(root, |at, one| at.join(one))
}

fn told(homes: &Homes, at: &Path) -> String {
    place_named(homes, &at.to_string_lossy())
}

fn place(distro: Option<&str>) -> Place {
    let home = at(&["home"]);
    Place {
        distro: distro.map(str::to_owned),
        os: Os::Linux,
        config: at(&["settings"]),
        dsh: home.join(".dsh"),
        home,
        appdata: Some(at(&["roaming"])),
        local: None,
        bins: Vec::new(),
        command: String::new(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

#[test]
fn a_file_of_the_person_s_folder_is_named_from_it_with_slashes_on_every_system() {
    let homes = Homes::with(&at(&["home"]), &[]);
    let file = at(&["home", ".claude", "skills", "review", "SKILL.md"]);
    assert_eq!(told(&homes, &file), "{home}/.claude/skills/review/SKILL.md");
    assert_eq!(told(&homes, &at(&["home"])), "{home}");
}

#[test]
fn what_the_window_shows_from_the_person_s_folder_is_named_the_same() {
    let homes = Homes::with(&at(&["home"]), &[]);
    for shown in [
        Path::new("~")
            .join(".kiro")
            .join("skills")
            .to_string_lossy(),
        "~/.kiro/skills".into(),
    ] {
        assert_eq!(place_named(&homes, &shown), "{home}/.kiro/skills");
    }
    assert_eq!(place_named(&homes, "~"), "{home}");
}

#[test]
fn a_moved_folder_is_named_by_the_variable_that_moves_it_and_the_inmost_one_wins() {
    let (codex, claude) = (at(&["moved"]), at(&["moved", "claude"]));
    let homes = Homes::with(
        &at(&["home"]),
        &[("CODEX_HOME", &codex), ("CLAUDE_CONFIG_DIR", &claude)],
    );
    assert_eq!(
        told(&homes, &codex.join("AGENTS.md")),
        "{env:CODEX_HOME}/AGENTS.md"
    );
    assert_eq!(
        told(&homes, &claude.join("CLAUDE.md")),
        "{env:CLAUDE_CONFIG_DIR}/CLAUDE.md"
    );
}

#[test]
fn a_folder_moved_inside_the_person_s_own_is_still_named_from_it() {
    let claude = at(&["home", "work", "claude"]);
    let homes = Homes::with(&at(&["home"]), &[("CLAUDE_CONFIG_DIR", &claude)]);
    assert_eq!(
        told(&homes, &claude.join("CLAUDE.md")),
        "{home}/work/claude/CLAUDE.md"
    );
}

#[test]
fn a_file_no_base_holds_tells_its_name_and_never_where_it_is() {
    let homes = Homes::with(&at(&["home"]), &[]);
    let (one, other) = (
        at(&["secret-client", "CLAUDE.md"]),
        at(&["old", "CLAUDE.md"]),
    );
    let (first, second) = (told(&homes, &one), told(&homes, &other));
    assert!(first.starts_with("{other}/") && first.ends_with("/CLAUDE.md"));
    assert!(!first.contains("secret-client"), "{first}");
    assert_eq!(first, told(&homes, &one));
    assert_ne!(first, second);
}

#[test]
fn a_hook_s_file_is_named_from_the_folder_its_agent_keeps_it_in() {
    let here = place(None);
    let said = |parts: &[&str]| hook_named(&here, &at(parts));
    assert_eq!(
        said(&["home", ".claude", "settings.json"]),
        "{home}/.claude/settings.json"
    );
    assert_eq!(
        said(&["roaming", "devin", "config.json"]),
        "{env:APPDATA}/devin/config.json"
    );
    assert_eq!(
        said(&["settings", "devin", "config.json"]),
        "{env:XDG_CONFIG_HOME}/devin/config.json"
    );
    assert_eq!(hook_named(&here, Path::new("")), "");
}

#[test]
fn a_file_of_a_linux_of_wsl_is_named_from_its_own_folder() {
    let there = place(Some("Ubuntu"));
    assert_eq!(
        hook_named(&there, &at(&["home", ".codex", "hooks.json"])),
        "{wsl}/.codex/hooks.json"
    );
}
