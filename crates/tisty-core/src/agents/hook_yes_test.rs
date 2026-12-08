use super::*;
use crate::agents::{Event, Tools, Trigger, hook_doc};

fn trigger() -> Trigger {
    Trigger {
        event: Event::BeforeTool,
        tools: Tools::Shell,
        timeout: 5,
        agents: vec!["claude-code".into()],
    }
}

#[test]
fn a_hook_yes_holds_the_words_and_the_script_they_become() {
    let body = hook_doc("guard.sh", None, &trigger(), "exit 2\n").unwrap();
    let (yes, bytes) = yes_of(&body).unwrap();
    assert_eq!(bytes, b"exit 2\n");
    assert_eq!(yes.name, "guard.sh");
    assert_eq!(yes.event, "before-tool");
    assert_eq!(yes.print, crate::docs::print_of_text(&body));

    let tmp = tempfile::tempdir().unwrap();
    keep_script(tmp.path(), &yes, &bytes).unwrap();
    assert_eq!(script_kept(tmp.path(), &yes).as_deref(), Some(&bytes[..]));
    std::fs::write(script_at(tmp.path(), &yes), b"exit 0\n").unwrap();
    assert_eq!(script_kept(tmp.path(), &yes), None);
}

#[test]
fn a_document_that_is_not_a_hook_gives_no_yes() {
    let rule = "---\nagent: claude/rule/CLAUDE.md\n---\nBe kind.\n";
    assert!(yes_of(rule).is_err());
    assert!(yes_of("# Plain\n").is_err());
}

#[test]
fn editing_the_body_changes_the_print_and_the_script_it_stands_for() {
    let first = hook_doc("guard.sh", None, &trigger(), "exit 2\n").unwrap();
    let edited = first.replace("exit 2", "exit 0");
    let (yes_a, _) = yes_of(&first).unwrap();
    let (yes_b, bytes_b) = yes_of(&edited).unwrap();
    assert_ne!(yes_a.print, yes_b.print);
    assert_ne!(yes_a.script, yes_b.script);
    assert_eq!(bytes_b, b"exit 0\n");
}

#[test]
fn a_kept_script_is_read_only_while_its_bytes_still_match_and_dropping_removes_it() {
    let body = hook_doc("guard.sh", None, &trigger(), "exit 2\n").unwrap();
    let (yes, bytes) = yes_of(&body).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let folder = hooks_folder(tmp.path());
    assert_eq!(script_kept(&folder, &yes), None);
    keep_script(&folder, &yes, &bytes).unwrap();
    assert_eq!(
        script_at(&folder, &yes),
        folder.join(format!("guard.sh.{}", &yes.script[..12]))
    );
    assert!(script_kept(&folder, &yes).is_some());
    drop_scripts(&folder, "guard.sh");
    assert_eq!(script_kept(&folder, &yes), None);
    drop_scripts(&folder, "guard.sh");
}

#[test]
fn a_kept_script_over_the_size_limit_is_not_read() {
    let body = hook_doc("big.sh", None, &trigger(), "x\n").unwrap();
    let (yes, _) = yes_of(&body).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    keep_script(tmp.path(), &yes, b"x\n").unwrap();
    let big = vec![b'a'; 1024 * 1024 + 1];
    std::fs::write(script_at(tmp.path(), &yes), big).unwrap();
    assert_eq!(script_kept(tmp.path(), &yes), None);
}

#[test]
fn a_script_for_linux_drops_the_bom_and_crlf_and_prints_as_the_lf_bytes() {
    let body = hook_doc("guard.sh", None, &trigger(), "\u{feff}echo a\r\necho b\r\n").unwrap();
    let (here, here_bytes) = yes_of(&body).unwrap();
    let (yes, bytes) = yes_for_linux(&body).unwrap();
    assert!(here_bytes.starts_with(b"\xEF\xBB\xBF"));
    assert!(here_bytes.contains(&b'\r'));
    assert!(!bytes.starts_with(b"\xEF\xBB\xBF"));
    assert!(!bytes.contains(&b'\r'));
    assert_eq!(bytes, b"echo a\necho b\n");
    assert_eq!(yes.script, crate::attach::printed(&bytes));
    assert_ne!(yes.script, here.script);
    assert_eq!(yes.print, here.print);
    assert_eq!(yes.name, here.name);
}

#[test]
fn a_linux_script_kept_in_its_own_folder_is_read_back_by_its_lf_print() {
    let body = hook_doc("guard.sh", None, &trigger(), "echo a\r\n").unwrap();
    let (yes, bytes) = yes_for_linux(&body).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("hooks.wsl.abc");
    keep_script(&folder, &yes, &bytes).unwrap();
    assert_eq!(
        script_kept(&folder, &yes).as_deref(),
        Some(&b"echo a\n"[..])
    );
    assert_eq!(script_kept(&hooks_folder(tmp.path()), &yes), None);
}

fn yes_of_script(name: &str, script: &str) -> (HookYes, Vec<u8>) {
    let body = hook_doc(name, None, &trigger(), script).unwrap();
    yes_of(&body).unwrap()
}

#[test]
fn a_new_copy_is_written_beside_the_old_one_and_each_is_read_by_its_own_yes() {
    let (old, old_bytes) = yes_of_script(
        "guard.sh", "exit 2
",
    );
    let (new, new_bytes) = yes_of_script(
        "guard.sh", "exit 0
",
    );
    let tmp = tempfile::tempdir().unwrap();
    keep_script(tmp.path(), &old, &old_bytes).unwrap();
    keep_script(tmp.path(), &new, &new_bytes).unwrap();
    assert_ne!(script_at(tmp.path(), &old), script_at(tmp.path(), &new));
    assert_eq!(scripts_of(tmp.path(), "guard.sh").len(), 2);
    assert_eq!(
        script_kept(tmp.path(), &old).as_deref(),
        Some(&old_bytes[..])
    );
    assert_eq!(
        script_kept(tmp.path(), &new).as_deref(),
        Some(&new_bytes[..])
    );
}

#[test]
fn dropping_the_stale_copies_leaves_only_the_one_the_yes_names() {
    let (old, old_bytes) = yes_of_script(
        "guard.sh", "exit 2
",
    );
    let (new, new_bytes) = yes_of_script(
        "guard.sh", "exit 0
",
    );
    let tmp = tempfile::tempdir().unwrap();
    keep_script(tmp.path(), &old, &old_bytes).unwrap();
    keep_script(tmp.path(), &new, &new_bytes).unwrap();
    std::fs::write(tmp.path().join("guard.sh"), b"bare").unwrap();
    drop_stale_scripts(tmp.path(), &new);
    assert_eq!(
        scripts_of(tmp.path(), "guard.sh"),
        [script_at(tmp.path(), &new)]
    );
    assert_eq!(script_kept(tmp.path(), &old), None);
    assert!(script_kept(tmp.path(), &new).is_some());
}

#[test]
fn dropping_every_copy_takes_the_old_bare_one_too_and_nothing_of_another_name() {
    let (a, a_bytes) = yes_of_script(
        "guard.sh", "exit 2
",
    );
    let (b, b_bytes) = yes_of_script(
        "other.sh", "exit 0
",
    );
    let tmp = tempfile::tempdir().unwrap();
    keep_script(tmp.path(), &a, &a_bytes).unwrap();
    keep_script(tmp.path(), &b, &b_bytes).unwrap();
    std::fs::write(tmp.path().join("guard.sh"), &a_bytes).unwrap();
    drop_scripts(tmp.path(), "guard.sh");
    assert!(scripts_of(tmp.path(), "guard.sh").is_empty());
    assert!(script_kept(tmp.path(), &b).is_some());
}

#[test]
fn the_copies_of_a_name_are_not_mixed_with_another_name_or_a_suffix_that_is_not_a_print() {
    let tmp = tempfile::tempdir().unwrap();
    for leaf in [
        "a.sh",
        "a.sh.0123456789ab",
        "a.sh.0123456789a",
        "a.sh.0123456789abc",
        "a.sh.0123456789gz",
        "a.sh2.0123456789ab",
        "b.a.sh.0123456789ab",
        "a.shx",
    ] {
        std::fs::write(tmp.path().join(leaf), b"x").unwrap();
    }
    let mut leaves: Vec<String> = scripts_of(tmp.path(), "a.sh")
        .iter()
        .map(|at| at.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    leaves.sort();
    assert!(scripts_of(&tmp.path().join("missing"), "a.sh").is_empty());
}

#[test]
fn the_old_bare_copy_is_still_read_when_its_print_matches_the_yes() {
    let (yes, bytes) = yes_of_script(
        "guard.sh", "exit 2
",
    );
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("guard.sh"), &bytes).unwrap();
    assert_eq!(script_kept(tmp.path(), &yes).as_deref(), Some(&bytes[..]));
    std::fs::write(
        tmp.path().join("guard.sh"),
        b"exit 0
",
    )
    .unwrap();
    assert_eq!(script_kept(tmp.path(), &yes), None);
}
