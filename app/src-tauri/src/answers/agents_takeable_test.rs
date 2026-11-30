use super::*;
use crate::answers::agents_sync::tests::{
    HERE, Room, from_another_computer_for, gemini_only_room, opencode_only_room, put, room, sub_of,
};

fn takeable_now(room: &Room) -> Vec<String> {
    takeable(&room.session, &room.homes, HERE).unwrap_or_default()
}

fn lists(room: &Room, name: &str) -> bool {
    takeable_now(room).contains(&room.at(name))
}

#[test]
fn without_the_yes_of_this_computer_nothing_is_listed_even_with_a_new_skill_there() {
    let room = room();
    put(&room.home.join(".claude/skills/pdf/SKILL.md"), "pdf\n");
    assert_eq!(takeable(&room.session, &room.homes, HERE), None);
}

#[test]
fn with_the_yes_a_new_skill_shows_by_its_file_and_so_does_a_rule_not_yet_brought() {
    let mut room = room();
    room.bring(&[".claude/CLAUDE.md"]);
    assert!(lists(&room, ".claude/rules/tone.md"));
    assert!(!lists(&room, ".claude/CLAUDE.md"));
    assert!(!lists(&room, ".claude/settings.json"));

    assert!(!lists(&room, ".claude/skills/pdf/SKILL.md"));
    put(
        &room.home.join(".claude/skills/pdf/SKILL.md"),
        "pdf
",
    );
    assert!(lists(&room, ".claude/skills/pdf/SKILL.md"));
}

#[test]
fn a_file_a_document_already_holds_does_not_show() {
    let mut room = room();
    room.bring(&[".claude/CLAUDE.md"]);
    assert!(lists(&room, ".claude/rules/tone.md"));
    room.bring(&[".claude/rules/tone.md"]);
    assert!(!lists(&room, ".claude/rules/tone.md"));
}

#[test]
fn an_agents_own_memory_never_shows() {
    let mut room = room();
    room.bring(&[".claude/CLAUDE.md"]);
    let before = takeable_now(&room);
    put(
        &room.home.join(".claude/projects/repo/memory/MEMORY.md"),
        "- a fact
",
    );
    assert_eq!(takeable_now(&room), before);
}

#[test]
fn tistys_own_copies_never_show() {
    let mut room = room();
    room.bring(&[".claude/CLAUDE.md"]);
    let at = room.home.join(".claude/skills/tisty/SKILL.md");
    put(
        &at,
        "Work with Tisty.
",
    );
    assert!(lists(&room, ".claude/skills/tisty/SKILL.md"));

    let mut ledger = Ledger::open(room.session.paths.data(), HERE);
    ledger.settle(
        &at,
        b"Work with Tisty.
",
    );
    ledger.applied_to(&at, ["tisty:skill/tisty/SKILL.md".to_string()]);
    ledger.keep(room.session.paths.data()).unwrap();

    assert!(!lists(&room, ".claude/skills/tisty/SKILL.md"));
}

#[test]
fn with_only_opencode_here_a_hand_made_shared_skill_is_offered_once_as_a_codex_skill() {
    let room = opencode_only_room();
    put(&room.home.join(".agents/skills/x/SKILL.md"), "By hand.\n");

    let all = takeable_now(&room);
    let shared = room.at(".agents/skills/x/SKILL.md");
    assert_eq!(
        all.iter().filter(|one| **one == shared).count(),
        1,
        "{all:?}"
    );
    assert_eq!(
        crate::wiring::shared_skills::address_of("codex", agents::Kind::Skill, "x/SKILL.md"),
        "codex/skill/x/SKILL.md"
    );
}

fn waiting_names(room: &Room) -> Vec<String> {
    memory_waiting(&room.session, &room.homes, HERE)
        .into_iter()
        .map(|id| room.session.state.folders[&id].name.clone())
        .collect()
}

#[test]
fn without_the_yes_of_this_computer_no_memory_is_waiting() {
    let room = room();
    put(&room.home.join(".gemini/GEMINI.md"), "- remembered\n");
    assert!(memory_waiting(&room.session, &room.homes, HERE).is_empty());
}

#[test]
fn a_gemini_memory_with_words_that_was_not_brought_leaves_its_folder_waiting() {
    let room = gemini_only_room();
    assert_eq!(waiting_names(&room), ["Gemini"]);
    assert_eq!(
        memory_waiting(&room.session, &room.homes, HERE),
        [sub_of(&room, "Gemini")]
    );
}

#[test]
fn a_gemini_memory_once_brought_stops_waiting() {
    let mut room = gemini_only_room();
    room.bring(&[".gemini/GEMINI.md"]);
    assert!(waiting_names(&room).is_empty());
}

#[test]
fn a_gemini_memory_with_only_tistys_own_line_is_not_waiting() {
    let room = gemini_only_room();
    put(
        &room.home.join(".gemini/GEMINI.md"),
        "\n@tisty-rules.md\n\n  \n",
    );
    assert!(waiting_names(&room).is_empty());
}

#[test]
fn an_agent_without_a_memory_file_is_never_waiting() {
    let mut room = room();
    room.bring(&[]);
    assert!(waiting_names(&room).is_empty());
}

#[test]
fn a_claude_memory_not_brought_leaves_the_claude_folder_waiting() {
    let mut room = room();
    room.bring(&[]);
    put(
        &room.home.join(".claude/projects/repo/memory/MEMORY.md"),
        "- a fact\n",
    );
    assert_eq!(waiting_names(&room), ["Claude"]);
}

#[test]
fn a_folder_of_another_computer_is_never_waiting() {
    let mut room = room();
    room.bring(&[]);
    from_another_computer_for(
        &mut room,
        "gemini",
        agents::Kind::Rule,
        "GEMINI.md",
        "Other.\n",
    );
    assert!(waiting_names(&room).is_empty());
}
