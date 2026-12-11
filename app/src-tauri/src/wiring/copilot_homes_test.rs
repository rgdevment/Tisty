use std::path::Path;

use super::*;
use crate::wiring::hook_clients::Wired;
use crate::wiring::places::Os;
use crate::wiring::{Seen, Stuck, agent_place, hooks, seen_in, writable};
use tisty_core::hook_table::Kind;

fn place(home: &Path) -> Place {
    let bins = home.join("bin");
    std::fs::create_dir_all(&bins).unwrap();
    std::fs::write(bins.join("copilot"), b"").unwrap();
    Place {
        distro: None,
        os: Os::Linux,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: vec![bins],
        command: "/opt/tisty".to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

fn folder(home: &Path, name: &str) -> PathBuf {
    let at = home.join(name);
    std::fs::create_dir_all(&at).unwrap();
    at
}

fn shaped_folder(home: &Path, name: &str) -> PathBuf {
    let at = folder(home, name);
    std::fs::write(at.join("config.json"), "{}").unwrap();
    at
}

fn suffixes(place: &Place, told: Option<&Path>) -> Vec<String> {
    homes(place, told)
        .into_iter()
        .map(|one| one.suffix)
        .collect()
}

fn link(target: &Path, at: &Path) -> bool {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, at).is_ok();
    #[cfg(windows)]
    return match target.is_dir() {
        true => std::os::windows::fs::symlink_dir(target, at).is_ok() || junction(target, at),
        false => std::os::windows::fs::symlink_file(target, at).is_ok(),
    };
}

#[cfg(windows)]
fn junction(target: &Path, at: &Path) -> bool {
    std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(at)
        .arg(target)
        .output()
        .is_ok_and(|out| out.status.success())
}

fn usual_hooks(home: &Path) -> PathBuf {
    let hooks = folder(home, ".copilot/hooks");
    std::fs::write(hooks.join("tisty.json"), "{}").unwrap();
    hooks
}

fn home_of(place: &Place, name: &str) -> CopilotHome {
    CopilotHome {
        suffix: "work".to_string(),
        root: place.home.join(name),
    }
}

#[test]
fn a_folder_needs_one_of_copilots_files_to_be_a_home() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    folder(tmp.path(), ".copilot-empty");
    assert!(homes(&here, None).is_empty());
    let config = folder(tmp.path(), ".copilot-config");
    std::fs::write(config.join("config.json"), "{}").unwrap();
    let state = folder(tmp.path(), ".copilot-state");
    std::fs::create_dir(state.join("session-state")).unwrap();
    let mcp = folder(tmp.path(), ".copilot-mcp");
    std::fs::write(mcp.join("mcp-config.json"), "{}").unwrap();
    std::fs::write(tmp.path().join(".copilot-file"), "x").unwrap();
    assert_eq!(suffixes(&here, None), ["config", "mcp", "state"]);
}

#[test]
fn both_prefixes_are_read_and_the_suffix_is_normalized() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    shaped_folder(tmp.path(), ".copilot_Work");
    shaped_folder(tmp.path(), ".copilot-A.B_c d");
    shaped_folder(tmp.path(), ".copilot-X9");
    shaped_folder(tmp.path(), ".copilot");
    shaped_folder(tmp.path(), ".copilotwork");
    assert_eq!(suffixes(&here, None), ["a-b-c-d", "work", "x9"]);
}

#[test]
fn a_suffix_that_is_empty_too_long_or_not_plain_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    shaped_folder(tmp.path(), ".copilot-");
    shaped_folder(tmp.path(), ".copilot_");
    shaped_folder(tmp.path(), &format!(".copilot-{}", "a".repeat(25)));
    shaped_folder(tmp.path(), ".copilot-caf\u{e9}");
    shaped_folder(tmp.path(), ".copilot-a+b");
    shaped_folder(tmp.path(), ".copilot-a@b");
    let fits = "b".repeat(24);
    shaped_folder(tmp.path(), &format!(".copilot-{fits}"));
    assert_eq!(suffixes(&here, None), [fits]);
}

#[test]
fn the_first_sorted_folder_keeps_a_suffix_two_folders_share() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let first = shaped_folder(tmp.path(), ".copilot-work");
    shaped_folder(tmp.path(), ".copilot_work");
    shaped_folder(tmp.path(), ".copilot-Work");
    let found = homes(&here, None);
    assert_eq!(found.len(), 1);
    assert!(
        found[0].root == first || found[0].root == tmp.path().join(".copilot-Work"),
        "{:?}",
        found[0].root
    );
    assert_ne!(found[0].root, tmp.path().join(".copilot_work"));
}

#[test]
fn a_duplicate_without_the_shape_never_hides_the_one_that_has_it() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    folder(tmp.path(), ".copilot-work");
    let real = shaped_folder(tmp.path(), ".copilot_work");
    let found = homes(&here, None);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].root, real);
}

#[test]
fn homes_come_sorted_by_suffix() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for name in [".copilot-zeta", ".copilot-alpha", ".copilot_mid"] {
        shaped_folder(tmp.path(), name);
    }
    assert_eq!(suffixes(&here, None), ["alpha", "mid", "zeta"]);
}

#[test]
fn a_copilot_home_told_inside_the_home_is_added() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let told = shaped_folder(tmp.path(), "Projects");
    let found = homes(&here, Some(&told));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].suffix, "projects");
    assert_eq!(found[0].root, told);
}

#[test]
fn a_told_home_named_like_a_sibling_takes_its_suffix_once() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let told = shaped_folder(tmp.path(), ".copilot-work");
    assert_eq!(suffixes(&here, Some(&told)), ["work"]);
    let elsewhere = shaped_folder(tmp.path(), "work");
    assert_eq!(homes(&here, Some(&elsewhere)).len(), 1);
    assert_eq!(homes(&here, Some(&elsewhere))[0].root, told);
}

#[test]
fn a_told_home_outside_the_home_relative_or_the_usual_one_is_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    shaped_folder(outside.path(), "work");
    assert!(homes(&here, Some(&outside.path().join("work"))).is_empty());
    shaped_folder(tmp.path(), "relative");
    assert!(homes(&here, Some(Path::new("relative"))).is_empty());
    let usual = shaped_folder(tmp.path(), ".copilot");
    assert!(homes(&here, Some(&usual)).is_empty());
    folder(tmp.path(), "shapeless");
    assert!(homes(&here, Some(&tmp.path().join("shapeless"))).is_empty());
    assert!(homes(&here, Some(&tmp.path().join("missing"))).is_empty());
}

#[test]
fn a_told_home_with_a_suffix_that_does_not_fit_is_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let told = shaped_folder(tmp.path(), &"a".repeat(25));
    assert!(homes(&here, Some(&told)).is_empty());
}

#[test]
fn a_home_that_lost_its_shape_is_found_only_to_take_away() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let bare = folder(tmp.path(), ".copilot-work");
    assert!(homes(&here, None).is_empty());
    assert!(home_named(&here, None, "work").is_none());
    let found = home_left(&here, None, "work").unwrap();
    assert_eq!((found.suffix.as_str(), found.root), ("work", bare));
    assert!(home_left(&here, None, "other").is_none());
}

#[test]
fn a_file_named_like_a_home_is_never_one() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    std::fs::write(tmp.path().join(".copilot-work"), "x").unwrap();
    assert!(home_named(&here, None, "work").is_none());
}

#[test]
fn a_shaped_home_is_named_before_any_fallback() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let told = shaped_folder(tmp.path(), "elsewhere");
    let found = home_named(&here, Some(&told), "elsewhere").unwrap();
    assert_eq!(found.root, told);
}

#[test]
fn an_ordinary_home_is_linked_to_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    shaped_folder(tmp.path(), ".copilot-work");
    folder(tmp.path(), ".copilot-work/hooks");
    std::fs::write(tmp.path().join(".copilot-work/hooks/tisty.json"), "{}").unwrap();
    usual_hooks(tmp.path());
    assert_eq!(linked(&here, &home_of(&here, ".copilot-work")), None);
}

#[test]
fn a_home_that_is_the_usual_one_or_reaches_its_hooks_shares_them() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let usual = usual_hooks(tmp.path());
    let root = usual.parent().unwrap();
    shaped_folder(tmp.path(), ".copilot-same");
    assert_eq!(
        linked(
            &here,
            &CopilotHome {
                suffix: "usual".into(),
                root: root.to_path_buf()
            }
        ),
        Some(Linked::SharesUsual)
    );
    let hooks_linked = shaped_folder(tmp.path(), ".copilot-hooks");
    if link(&usual, &hooks_linked.join("hooks")) {
        assert_eq!(
            linked(&here, &home_of(&here, ".copilot-hooks")),
            Some(Linked::SharesUsual)
        );
    }
    let file_linked = shaped_folder(tmp.path(), ".copilot-file");
    std::fs::create_dir(file_linked.join("hooks")).unwrap();
    if link(
        &usual.join("tisty.json"),
        &file_linked.join("hooks/other.json"),
    ) {
        assert_eq!(
            linked(&here, &home_of(&here, ".copilot-file")),
            Some(Linked::SharesUsual)
        );
    }
}

#[test]
fn a_root_linked_to_the_usual_home_shares_it() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let usual = usual_hooks(tmp.path()).parent().unwrap().to_path_buf();
    if link(&usual, &tmp.path().join(".copilot-root")) {
        assert_eq!(
            linked(&here, &home_of(&here, ".copilot-root")),
            Some(Linked::SharesUsual)
        );
    }
}

#[test]
fn a_root_a_hooks_folder_or_a_file_that_is_a_link_is_away() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let real = shaped_folder(tmp.path(), "real");
    if link(&real, &tmp.path().join(".copilot-root")) {
        assert_eq!(
            linked(&here, &home_of(&here, ".copilot-root")),
            Some(Linked::Away)
        );
    }
    let kept = shaped_folder(tmp.path(), "kept");
    let hooks_at = shaped_folder(tmp.path(), ".copilot-hooks");
    if link(&kept, &hooks_at.join("hooks")) {
        assert_eq!(
            linked(&here, &home_of(&here, ".copilot-hooks")),
            Some(Linked::Away)
        );
    }
    std::fs::write(kept.join("tisty.json"), "{}").unwrap();
    let ours = shaped_folder(tmp.path(), ".copilot-ours");
    std::fs::create_dir(ours.join("hooks")).unwrap();
    if link(&kept.join("tisty.json"), &ours.join("hooks/tisty.json")) {
        assert_eq!(
            linked(&here, &home_of(&here, ".copilot-ours")),
            Some(Linked::Away)
        );
    }
    let mcp = shaped_folder(tmp.path(), ".copilot-mcp");
    if link(&kept.join("tisty.json"), &mcp.join("mcp-config.json")) {
        assert_eq!(
            linked(&here, &home_of(&here, ".copilot-mcp")),
            Some(Linked::Away)
        );
    }
}

#[test]
fn a_root_outside_the_home_is_away() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let away = CopilotHome {
        suffix: "work".into(),
        root: outside.path().to_path_buf(),
    };
    assert_eq!(linked(&here, &away), Some(Linked::Away));
}

#[test]
fn a_distro_root_that_cannot_be_resolved_is_judged_by_its_path() {
    let tmp = tempfile::tempdir().unwrap();
    let mut here = place(tmp.path());
    here.home = tmp.path().join("missing-home");
    let inside = home_of(&here, ".copilot-work");
    assert_eq!(linked(&here, &inside), Some(Linked::Away));
    here.distro = Some("Ubuntu".to_string());
    assert_eq!(linked(&here, &inside), None);
    let outside = CopilotHome {
        suffix: "work".into(),
        root: tmp.path().join("elsewhere"),
    };
    assert_eq!(linked(&here, &outside), Some(Linked::Away));
}

#[test]
fn copilot_paths_resolve_under_the_extra_home() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path()).with_copilot(home_of(&place(tmp.path()), ".copilot-work"));
    let root = tmp.path().join(".copilot-work");
    assert_eq!(here.resolve("~/.copilot"), Some(root.clone()));
    assert_eq!(
        here.resolve("~/.copilot/hooks/tisty.json"),
        Some(root.join("hooks").join("tisty.json"))
    );
    assert_eq!(
        here.resolve("~/.copilot/mcp-config.json"),
        Some(root.join("mcp-config.json"))
    );
    assert_eq!(
        here.resolve("~/.claude.json"),
        Some(tmp.path().join(".claude.json"))
    );
    assert_eq!(
        here.resolve("~/.copilotx/a"),
        Some(tmp.path().join(".copilotx").join("a"))
    );
}

#[test]
fn an_extra_home_is_shown_with_a_tilde_and_a_far_path_whole() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    assert_eq!(
        here.shown(&tmp.path().join(".copilot-work")),
        "~/.copilot-work"
    );
    let far = Path::new("/far/away");
    assert_eq!(here.shown(far), far.display().to_string());
}

#[test]
fn each_extra_home_gets_its_own_row_with_the_suffix_in_its_id() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    shaped_folder(tmp.path(), ".copilot-work");
    shaped_folder(tmp.path(), ".copilot_home");
    let rows: Vec<Seen> = seen_in(&here)
        .into_iter()
        .filter(|one| one.id.starts_with("copilot"))
        .collect();
    let ids: Vec<&str> = rows.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, ["copilot", "copilot@home", "copilot@work"]);
    assert_eq!(rows[0].name, "GitHub Copilot CLI");
    let work = &rows[2];
    assert_eq!(work.name, "GitHub Copilot CLI \u{b7} ~/.copilot-work");
    assert!(work.at.contains(".copilot-work"), "{}", work.at);
    assert_eq!(work.linked, None);
}

#[test]
fn a_distro_row_carries_the_suffix_after_the_distro() {
    let tmp = tempfile::tempdir().unwrap();
    let mut here = place(tmp.path());
    here.distro = Some("Ubuntu".to_string());
    shaped_folder(tmp.path(), ".copilot-work");
    let ids: Vec<String> = seen_in(&here)
        .into_iter()
        .map(|one| one.id)
        .filter(|id| id.contains("copilot"))
        .collect();
    assert_eq!(ids, ["wsl:Ubuntu:copilot", "wsl:Ubuntu:copilot@work"]);
}

#[test]
fn a_linked_home_is_told_so_in_its_row() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let usual = usual_hooks(tmp.path());
    let work = shaped_folder(tmp.path(), ".copilot-work");
    if link(&usual, &work.join("hooks")) {
        let row = seen_in(&here)
            .into_iter()
            .find(|one| one.id == "copilot@work")
            .unwrap();
        assert_eq!(row.linked, Some(Linked::SharesUsual));
    }
}

#[test]
fn an_agent_id_with_a_suffix_names_its_copilot_home() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    shaped_folder(tmp.path(), ".copilot-work");
    let (client, there) = agent_place(&here, "copilot@work").unwrap();
    assert_eq!(client, "copilot");
    assert_eq!(
        there.copilot.unwrap().root,
        tmp.path().join(".copilot-work")
    );
    let (plain, same) = agent_place(&here, "claude-code").unwrap();
    assert_eq!(plain, "claude-code");
    assert!(same.copilot.is_none());
    assert!(agent_place(&here, "copilot@nope").is_none());
    assert!(agent_place(&here, "claude-code@work").is_none());
}

#[test]
fn only_a_home_that_reaches_its_own_files_is_written() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    assert!(writable(&here).is_ok());
    let usual = usual_hooks(tmp.path());
    shaped_folder(tmp.path(), ".copilot-work");
    let own = here.with_copilot(home_of(&here, ".copilot-work"));
    assert!(writable(&own).is_ok());
    let linked_one = shaped_folder(tmp.path(), ".copilot-linked");
    if link(&usual, &linked_one.join("hooks")) {
        let there = here.with_copilot(home_of(&here, ".copilot-linked"));
        match writable(&there) {
            Err(Stuck::Linked(shown)) => assert_eq!(shown, "~/.copilot-linked"),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn tistys_hooks_are_written_refreshed_and_removed_in_the_extra_home() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    shaped_folder(tmp.path(), ".copilot-work");
    let there = here.with_copilot(home_of(&here, ".copilot-work"));
    let at = Kind::Copilot.file(&there).unwrap();
    assert_eq!(
        at,
        tmp.path()
            .join(".copilot-work")
            .join("hooks")
            .join("tisty.json")
    );
    let text = hooks::with(Kind::Copilot, "", &there).unwrap();
    assert!(hooks::hooked(Kind::Copilot, &text));
    assert!(text.contains("/opt/tisty"));
    assert_eq!(hooks::refreshed(Kind::Copilot, &text, &there), None);
    let gone = hooks::without(Kind::Copilot, &text).unwrap();
    assert!(!hooks::hooked(Kind::Copilot, &gone));
    assert!(!tmp.path().join(".copilot").exists());
}

// On Windows `remove_dir` would take a junction away whatever the folder it leads to holds.
#[test]
fn a_hooks_folder_reached_through_a_link_is_never_swept() {
    let tmp = tempfile::tempdir().unwrap();
    let real = folder(tmp.path(), "real");
    let hooks = tmp.path().join("home").join(".copilot").join("hooks");
    if !link(&real, &hooks) {
        return;
    }
    let at = hooks.join("tisty.json");
    std::fs::write(real.join("keep.txt"), "keep").unwrap();
    std::fs::write(real.join("tisty.json.before-tisty-folders"), "1").unwrap();

    let mut writes = crate::wiring::files::Writes::default();
    writes.forget(&at);
    drop(writes);

    assert!(std::fs::symlink_metadata(&hooks).unwrap().is_symlink());
    assert_eq!(
        std::fs::read_to_string(real.join("keep.txt")).unwrap(),
        "keep"
    );
}
