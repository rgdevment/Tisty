use std::path::PathBuf;

use super::*;
use crate::mcp::{BRING_IT_IN, FILES_LEFT_OUTSIDE, FILES_LEFT_THEN, HAND_IT_OVER, WRITE_IT_IN};

struct Folder {
    tmp: tempfile::TempDir,
}

fn folder() -> Folder {
    Folder {
        tmp: tempfile::tempdir().unwrap(),
    }
}

impl Folder {
    fn session(&self, name: &str) -> Session {
        Session::of(&self.tmp.path().join("marks"), name)
    }

    fn file(&self, name: &str) -> PathBuf {
        let at = self.tmp.path().join("out").join(name);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, "x").unwrap();
        at
    }

    fn gone(&self, name: &str) -> PathBuf {
        self.tmp.path().join("gone").join(name)
    }
}

fn reaching(_: &Path) -> bool {
    true
}

fn blind(_: &Path) -> bool {
    false
}

#[test]
fn nothing_left_says_nothing() {
    let folder = folder();

    assert_eq!(behind(&folder.session("s1"), reaching), None);
}

#[test]
fn a_file_that_still_exists_is_listed_with_the_words_around_it() {
    let folder = folder();
    let session = folder.session("s1");
    let at = folder.file("a.md");
    session.left(&at);

    let said = behind(&session, reaching).unwrap();

    assert_eq!(
        said,
        format!(
            "{FILES_LEFT_OUTSIDE}\n- {}: {BRING_IT_IN}.\n{FILES_LEFT_THEN}",
            at.display()
        )
    );
}

#[test]
fn a_file_never_created_or_a_folder_is_not_listed() {
    let folder = folder();
    let session = folder.session("s1");
    let kept = folder.file("kept.md");
    session.left(&folder.gone("never.md"));
    session.left(&kept);
    session.left(kept.parent().unwrap());

    let said = behind(&session, reaching).unwrap();

    assert!(said.contains(&kept.display().to_string()), "{said}");
    assert!(!said.contains("never.md"), "{said}");
    assert_eq!(said.matches("\n- ").count(), 1, "{said}");
}

#[test]
fn only_what_does_not_exist_leaves_nothing_to_say() {
    let folder = folder();
    let session = folder.session("s1");
    session.left(&folder.gone("never.md"));

    assert_eq!(behind(&session, reaching), None);
}

#[test]
fn a_file_is_listed_once_in_a_session_and_again_in_another() {
    let folder = folder();
    let at = folder.file("a.md");
    let one = folder.session("s1");
    one.left(&at);
    one.left(&at);

    let first = behind(&one, reaching).unwrap();
    let second = behind(&one, reaching);
    let other = folder.session("s2");
    other.left(&at);

    assert_eq!(first.matches("\n- ").count(), 1, "{first}");
    assert_eq!(second, None);
    assert!(behind(&other, reaching).is_some());
}

#[test]
fn a_file_recorded_later_is_listed_alone_at_a_later_stop() {
    let folder = folder();
    let session = folder.session("s1");
    session.left(&folder.file("early.md"));
    behind(&session, reaching).unwrap();
    session.left(&folder.file("late.md"));

    let said = behind(&session, reaching).unwrap();

    assert!(said.contains("late.md"), "{said}");
    assert!(!said.contains("early.md"), "{said}");
}

#[test]
fn a_reachable_markdown_file_is_brought_in_and_other_text_is_written_in() {
    let folder = folder();
    let session = folder.session("s1");
    for name in ["a.md", "b.MARKDOWN", "c.txt", "d"] {
        session.left(&folder.file(name));
    }

    let said = behind(&session, reaching).unwrap();
    let lines: Vec<&str> = said.lines().filter(|one| one.starts_with("- ")).collect();

    assert_eq!(lines.len(), 4, "{said}");
    assert!(lines[0].ends_with(&format!("{BRING_IT_IN}.")), "{said}");
    assert!(lines[1].ends_with(&format!("{BRING_IT_IN}.")), "{said}");
    assert!(lines[2].ends_with(&format!("{WRITE_IT_IN}.")), "{said}");
    assert!(lines[3].ends_with(&format!("{WRITE_IT_IN}.")), "{said}");
}

#[test]
fn an_unreachable_markdown_file_is_written_in_and_not_brought_in() {
    let folder = folder();
    let session = folder.session("s1");
    session.left(&folder.file("a.md"));

    let said = behind(&session, blind).unwrap();

    assert!(said.contains(&format!("{WRITE_IT_IN}.")), "{said}");
    assert!(!said.contains(BRING_IT_IN), "{said}");
}

#[test]
fn the_files_are_all_said_in_one_message() {
    let folder = folder();
    let session = folder.session("s1");
    session.left(&folder.file("a.md"));
    session.left(&folder.file("b.md"));

    let said = behind(&session, reaching).unwrap();

    assert_eq!(said.matches(FILES_LEFT_OUTSIDE).count(), 1, "{said}");
    assert_eq!(said.matches(FILES_LEFT_THEN).count(), 1, "{said}");
    assert_eq!(said.matches("\n- ").count(), 2, "{said}");
}

#[test]
fn a_file_brought_in_is_not_listed_and_another_still_is() {
    let folder = folder();
    let session = folder.session("s1");
    let done = folder.file("done.md");
    let left = folder.file("left.md");
    session.left(&done);
    session.left(&left);

    brought_in(&session, &done);
    let said = behind(&session, reaching).unwrap();

    assert!(!said.contains("done.md"), "{said}");
    assert!(said.contains("left.md"), "{said}");
}

#[test]
fn a_file_brought_in_before_it_was_recorded_is_never_listed() {
    let folder = folder();
    let session = folder.session("s1");
    let at = folder.file("a.md");

    brought_in(&session, &at);
    session.left(&at);

    assert_eq!(behind(&session, reaching), None);
}

#[test]
fn bringing_a_file_in_in_one_session_leaves_another_listing_it() {
    let folder = folder();
    let at = folder.file("a.md");
    let other = folder.session("s2");
    other.left(&at);

    brought_in(&folder.session("s1"), &at);

    assert!(behind(&other, reaching).is_some());
}

#[test]
fn a_file_named_as_a_handoff_is_handed_over_as_a_task_not_brought_in() {
    let folder = folder();
    let session = folder.session("s1");
    session.left(&folder.file("handoff.md"));
    session.left(&folder.file("my-brief.html"));
    session.left(&folder.file("notes.md"));

    let said = behind(&session, reaching).unwrap();
    let lines: Vec<&str> = said.lines().filter(|one| one.starts_with("- ")).collect();

    assert_eq!(lines.len(), 3, "{said}");
    assert!(lines[0].ends_with(&format!("{HAND_IT_OVER}.")), "{said}");
    assert!(lines[1].ends_with(&format!("{HAND_IT_OVER}.")), "{said}");
    assert!(lines[2].ends_with(&format!("{BRING_IT_IN}.")), "{said}");
}
