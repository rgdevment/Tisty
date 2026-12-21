use std::collections::BTreeMap;
use std::path::PathBuf;

use tisty_core::diary_day::cuts;

use super::*;

fn today() -> Date {
    jiff::civil::date(2026, 12, 20)
}

fn one() -> (tempfile::TempDir, Workspace, State) {
    let room = tempfile::tempdir().unwrap();
    let made = made(room.path(), today()).unwrap();
    let paths = crate::sow::paths_under(room.path());
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    (room, made, state)
}

// The words of every document and assistant's file, in order: the device's own name and keys are left out.
fn said(room: &tempfile::TempDir) -> Vec<String> {
    let paths = crate::sow::paths_under(room.path());
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    let names: BTreeMap<_, _> = state
        .docs
        .values()
        .map(|kept| (kept.file.clone(), format!("«{}»", kept.id)))
        .collect();
    let mut all: Vec<String> = state
        .docs
        .values()
        .filter(|kept| kept.task_of.is_none())
        .map(|kept| {
            let body = docs::read(&paths.docs(), &kept.file).unwrap();
            names
                .iter()
                .fold(body, |body, (file, name)| body.replace(file, name))
        })
        .collect();
    all.sort();
    all
}

#[test]
fn it_holds_what_the_report_says_it_holds() {
    let (room, made, state) = one();
    let paths = crate::sow::paths_under(room.path());
    assert_eq!(made.open + made.closed, 500);
    assert_eq!(state.tasks.len(), 500);

    let book = state.docs.values().find(|kept| kept.diary).unwrap();
    assert_eq!(book.file, made.diary);
    let days: usize = state
        .docs
        .values()
        .filter(|kept| kept.page_of == Some(book.id))
        .map(|kept| cuts(&docs::read(&paths.docs(), &kept.file).unwrap()).len())
        .sum();
    assert_eq!(days, DIARY_DAYS);

    let sheet = state.docs.values().find(|kept| kept.brainstorm).unwrap();
    assert_eq!(sheet.file, made.ideas_sheet);
    let sheet = docs::read(&paths.docs(), &sheet.file).unwrap();
    assert_eq!(brainstorm::ideas(&sheet), IDEAS);

    let plain = state
        .docs
        .values()
        .filter(|kept| {
            kept.task_of.is_none() && !kept.diary && !kept.brainstorm && kept.page_of.is_none()
        })
        .count();
    assert_eq!(plain, DOCUMENTS);
    assert!(made.links > DOCUMENTS, "{} links", made.links);
}

#[test]
fn an_agent_may_read_its_diary() {
    let (_room, _, state) = one();
    assert_eq!(
        tisty_core::policy::agents_see(&state, tisty_core::policy::DIARY),
        tisty_core::policy::Sight::Shown
    );
}

#[test]
fn the_same_day_gives_the_same_words() {
    let (first, ..) = one();
    let (second, ..) = one();
    assert_eq!(said(&first), said(&second));
}

#[test]
fn the_days_cross_a_year_into_a_second_book() {
    let room = tempfile::tempdir().unwrap();
    made(room.path(), jiff::civil::date(2027, 1, 15)).unwrap();
    let paths = crate::sow::paths_under(room.path());
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    assert_eq!(state.docs.values().filter(|kept| kept.diary).count(), 2);
}

#[test]
fn the_assistants_files_are_where_each_one_looks() {
    let (room, made, _) = one();
    let home: PathBuf = room.path().join("home");
    for one in [
        ".claude/CLAUDE.md",
        ".codex/AGENTS.md",
        ".gemini/GEMINI.md",
        ".claude/skills/tarea-1/SKILL.md",
        ".codex/skills/tarea-3/SKILL.md",
    ] {
        assert!(home.join(one).is_file(), "{one}");
    }
    assert_eq!(made.assistant_files, 23);
}
