use std::path::Path;

use tisty_core::agents::{self, Card, Kind, Ledger};

use crate::answers::agent_docs::{Brought, card_of, kept_in};
use crate::answers::agents_sync::tests::{HERE, Room, doc_here, put, room};
use crate::answers::agents_sync::{
    bodies, gated, kept_side, rewritten_by, rewritten_twins, round_here, round_now, turned,
};
use crate::wiring::agents as places;
use crate::wiring::shared_skills;

const SHARED: &str = ".agents/skills/x/SKILL.md";
const SHARED_EXTRA: &str = ".agents/skills/x/scripts/a.py";

fn twin_room() -> Room {
    let mut room = room();
    std::fs::create_dir_all(room.home.join(".dsh")).unwrap();
    room.bring(&[]);
    room
}

fn twin_of(room: &mut Room, name: &str, said: &str) -> (String, String) {
    let codex = doc_here(room, "codex", Kind::Skill, name, said);
    let dsh = doc_here(room, "dsh", Kind::Skill, name, said);
    (codex, dsh)
}

fn card_json(room: &Room, file: &str) -> serde_json::Value {
    let card = card_of(&room.session, Some(&room.homes), HERE, file)
        .unwrap()
        .unwrap();
    serde_json::to_value(card).unwrap()
}

fn level_of(room: &Room, file: &str) -> String {
    let body = bodies(&room.session)
        .into_iter()
        .find(|(one, _)| one == file)
        .unwrap()
        .1;
    Card::of(&body).unwrap().level
}

fn text_of(room: &Room, file: &str) -> String {
    bodies(&room.session)
        .into_iter()
        .find(|(one, _)| one == file)
        .unwrap()
        .1
}

fn all_alike(room: &Room, files: &[&String]) -> bool {
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    let alike = shared_skills::alike(&gated(&room.session, &ledger));
    files.iter().all(|one| alike.contains(*one))
}

fn written_outside(room: &mut Room, said: &str) {
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    put(Path::new(&room.at(SHARED)), said);
    let mut ledger = Ledger::open(room.session.paths.data(), HERE);
    let told = round_now(&room.session, &room.homes, &mut ledger);
    let standing = told.told.iter().find(|one| one.at.ends_with("SKILL.md"));
    assert_eq!(
        standing.map(|one| one.standing),
        Some("outside"),
        "{told:?}"
    );
}

fn brought_from_file(room: &Room, file: &str) -> String {
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    let placed = places::targets(&room.homes, &gated(&room.session, &ledger), &ledger);
    let one = placed
        .iter()
        .find(|one| one.target.at == Path::new(&room.at(SHARED)))
        .unwrap_or_else(|| panic!("{file}"));
    agents::bring(&ledger, &one.target, 0).unwrap()
}

#[test]
fn the_card_of_the_surplus_twin_shows_the_shared_copy_like_its_codex_twin() {
    let mut room = twin_room();
    let (codex, dsh) = twin_of(&mut room, "x/SKILL.md", "Body.\n");
    round_here(&mut room.session, &room.homes, HERE).unwrap();

    let first = card_json(&room, &codex);
    let second = card_json(&room, &dsh);

    assert_eq!(second["here"], first["here"]);
    let places = second["places"].as_array().unwrap();
    assert!(!places.is_empty(), "{second}");
    assert_eq!(places, first["places"].as_array().unwrap());
    assert!(
        places.iter().any(|one| one["at"]
            .as_str()
            .unwrap()
            .replace('\\', "/")
            .ends_with(SHARED)),
        "{second}"
    );
}

#[test]
fn the_card_of_a_twin_shows_the_copies_of_its_own_file_and_not_a_sibling_files() {
    let mut room = twin_room();
    let (_, dsh) = twin_of(&mut room, "x/SKILL.md", "Body.\n");
    twin_of(&mut room, "x/scripts/a.py", "print(1)\n");
    round_here(&mut room.session, &room.homes, HERE).unwrap();

    let second = card_json(&room, &dsh);

    let ats: Vec<String> = second["places"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["at"].as_str().unwrap().replace('\\', "/"))
        .collect();
    assert!(!ats.is_empty(), "{second}");
    assert!(ats.iter().all(|one| one.ends_with("SKILL.md")), "{ats:?}");
}

#[test]
fn a_copy_in_the_shared_folder_names_every_reader_here_and_the_folder_of_the_skill() {
    let mut room = twin_room();
    std::fs::create_dir_all(room.home.join(".config/opencode")).unwrap();
    let (codex, _) = twin_of(&mut room, "x/SKILL.md", "Body.\n");
    round_here(&mut room.session, &room.homes, HERE).unwrap();

    let shown = card_json(&room, &codex);

    let shared = shown["places"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| {
            one["at"]
                .as_str()
                .unwrap()
                .replace('\\', "/")
                .ends_with(SHARED)
        })
        .unwrap_or_else(|| panic!("{shown}"));
    let readers: Vec<&str> = shared["readers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one.as_str().unwrap())
        .collect();
    assert!(
        readers.contains(&"Codex") && readers.contains(&"OpenCode"),
        "{readers:?}"
    );
    let folder = shared["folder"].as_str().unwrap().replace('\\', "/");
    assert!(folder.ends_with(".agents/skills/x"), "{folder}");
}

#[test]
fn pausing_either_twin_agent_stops_the_shared_copy_and_resuming_writes_it() {
    for paused in ["dsh", "codex"] {
        let mut room = twin_room();
        twin_of(&mut room, "x/SKILL.md", "Body.\n");
        turned(&room.session, &room.homes, HERE, Some(paused), false).unwrap();

        let told = round_here(&mut room.session, &room.homes, HERE).unwrap();

        assert!(!Path::new(&room.at(SHARED)).exists(), "{paused}: {told:?}");
        assert!(
            told.told.iter().any(|one| one.standing == "off"),
            "{paused}: {told:?}"
        );

        turned(&room.session, &room.homes, HERE, Some(paused), true).unwrap();
        assert_eq!(room.read(SHARED), "Body.\n", "{paused}");
    }
}

#[test]
fn pausing_an_agent_that_is_not_here_changes_nothing_for_the_twins() {
    let mut room = twin_room();
    twin_of(&mut room, "x/SKILL.md", "Body.\n");
    turned(&room.session, &room.homes, HERE, Some("kiro"), false).unwrap();

    let told = round_here(&mut room.session, &room.homes, HERE).unwrap();

    assert_eq!(room.read(SHARED), "Body.\n");
    assert!(
        told.told.iter().all(|one| one.standing != "off"),
        "{told:?}"
    );
}

#[test]
fn keeping_the_files_side_of_one_twin_rewrites_both_and_they_stay_twins() {
    let mut room = twin_room();
    let (codex, dsh) = twin_of(&mut room, "x/SKILL.md", "Body.\n");
    written_outside(&mut room, "Changed outside.\n");

    let at = room.at(SHARED);
    kept_side(&mut room.session, &room.homes, HERE, &at, false).unwrap();

    for file in [&codex, &dsh] {
        assert!(text_of(&room, file).contains("Changed outside."), "{file}");
    }
    assert_eq!(level_of(&room, &codex), "codex");
    assert_eq!(level_of(&room, &dsh), "dsh");
    assert!(all_alike(&room, &[&codex, &dsh]));
    assert_eq!(room.read(SHARED), "Changed outside.\n");
}

#[test]
fn bringing_the_file_in_from_the_card_of_either_twin_rewrites_both_with_their_own_line() {
    for from_dsh in [false, true] {
        let mut room = twin_room();
        let (codex, dsh) = twin_of(&mut room, "x/SKILL.md", "Body.\n");
        written_outside(&mut room, "Changed outside.\n");
        let brought = brought_from_file(&room, &codex);
        let (file, by) = match from_dsh {
            true => (&dsh, "dsh"),
            false => (&codex, "codex"),
        };

        kept_in(
            &mut room.session,
            Some(&room.homes),
            Brought {
                file,
                body: &brought,
                by,
                seen: None,
            },
        )
        .unwrap();

        for file in [&codex, &dsh] {
            assert!(
                text_of(&room, file).contains("Changed outside."),
                "{from_dsh}"
            );
        }
        assert_eq!(level_of(&room, &codex), "codex", "{from_dsh}");
        assert_eq!(level_of(&room, &dsh), "dsh", "{from_dsh}");
        assert!(all_alike(&room, &[&codex, &dsh]), "{from_dsh}");
    }
}

#[test]
fn keeping_the_text_of_one_file_of_a_twin_skill_leaves_its_other_files_alone() {
    let mut room = twin_room();
    let (codex, dsh) = twin_of(&mut room, "x/SKILL.md", "Body.\n");
    let (codex_py, dsh_py) = twin_of(&mut room, "x/scripts/a.py", "print(1)\n");
    written_outside(&mut room, "Changed outside.\n");
    let before = (text_of(&room, &codex_py), text_of(&room, &dsh_py));

    let at = room.at(SHARED);
    kept_side(&mut room.session, &room.homes, HERE, &at, false).unwrap();

    assert!(text_of(&room, &codex).contains("Changed outside."));
    assert!(text_of(&room, &dsh).contains("Changed outside."));
    assert_eq!((text_of(&room, &codex_py), text_of(&room, &dsh_py)), before);
    assert!(text_of(&room, &codex_py).contains("print(1)"));
    assert_eq!(room.read(SHARED_EXTRA), "print(1)\n");
    assert!(all_alike(&room, &[&codex, &dsh, &codex_py, &dsh_py]));
}

#[test]
fn bringing_the_file_in_from_a_twin_of_a_multi_file_skill_leaves_its_other_files_alone() {
    let mut room = twin_room();
    let (codex, dsh) = twin_of(&mut room, "x/SKILL.md", "Body.\n");
    let (codex_py, dsh_py) = twin_of(&mut room, "x/scripts/a.py", "print(1)\n");
    written_outside(&mut room, "Changed outside.\n");
    let brought = brought_from_file(&room, &codex);
    let before = (text_of(&room, &codex_py), text_of(&room, &dsh_py));

    kept_in(
        &mut room.session,
        Some(&room.homes),
        Brought {
            file: &dsh,
            body: &brought,
            by: "dsh",
            seen: None,
        },
    )
    .unwrap();

    assert!(text_of(&room, &codex).contains("Changed outside."));
    assert!(text_of(&room, &dsh).contains("Changed outside."));
    assert_eq!((text_of(&room, &codex_py), text_of(&room, &dsh_py)), before);
}

const GLOBAL_SHARED: &str = ".agents/skills/x/SKILL.md";
const GLOBAL_CLAUDE: &str = ".claude/skills/x/SKILL.md";

fn global_room() -> (Room, String) {
    let mut room = room();
    room.bring(&[".claude/CLAUDE.md", ".codex/AGENTS.md"]);
    let file = doc_here(&mut room, "global", Kind::Skill, "x/SKILL.md", "Body.\n");
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    (room, file)
}

fn changed_outside(room: &mut Room, name: &str, said: &str) {
    put(Path::new(&room.at(name)), said);
    let mut ledger = Ledger::open(room.session.paths.data(), HERE);
    round_now(&room.session, &room.homes, &mut ledger);
}

fn place_json(room: &Room, file: &str, name: &str) -> serde_json::Value {
    let ends = name.to_string();
    card_json(room, file)["places"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| {
            one["at"]
                .as_str()
                .unwrap()
                .replace('\\', "/")
                .ends_with(&ends)
        })
        .unwrap_or_else(|| panic!("{name}"))
        .clone()
}

fn bring_from(room: &mut Room, file: &str, name: &str) {
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    let placed = places::targets(&room.homes, &gated(&room.session, &ledger), &ledger);
    let one = placed
        .iter()
        .find(|one| one.target.at == Path::new(&room.at(name)))
        .unwrap_or_else(|| panic!("{name}"));
    let brought = agents::bring(&ledger, &one.target, 0).unwrap();
    let by = one.target.assistant.clone();
    let was = tisty_core::docs::read(&room.session.paths.docs(), file).unwrap();
    let body = agents::rendered(&brought)
        .and_then(|bytes| agents::brought(&was, &bytes))
        .unwrap();
    let twins = shared_skills::twins_of(&gated(&room.session, &ledger), file);
    rewritten_by(&mut room.session, file, &body, Some(by.clone())).unwrap();
    rewritten_twins(&mut room.session, &twins, file, &body, Some(by)).unwrap();
    round_here(&mut room.session, &room.homes, HERE).unwrap();
}

fn said_state(room: &Room, file: &str, name: &str) -> String {
    place_json(room, file, name)["said"]["state"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn a_copy_changed_outside_carries_its_differing_lines_and_the_print_of_the_file() {
    let (mut room, file) = global_room();
    changed_outside(
        &mut room,
        GLOBAL_SHARED,
        "Body.
Extra line.\n",
    );

    let changed = place_json(&room, &file, GLOBAL_SHARED);
    let alike = place_json(&room, &file, GLOBAL_CLAUDE);

    assert_eq!(changed["said"]["state"], "outside");
    let lines: Vec<(String, String)> = changed["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["side"].as_str().unwrap().to_string(),
                one["text"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert!(
        lines.contains(&("file".to_string(), "Extra line.".to_string())),
        "{lines:?}"
    );
    assert_eq!(changed["cut"], false);
    assert_eq!(
        changed["filePrint"],
        tisty_core::attach::printed(&std::fs::read(room.at(GLOBAL_SHARED)).unwrap())
    );
    assert_eq!(alike["said"]["state"], "synced");
    assert_eq!(alike["lines"].as_array().unwrap().len(), 0);
    assert!(alike["filePrint"].is_null());
    assert_eq!(alike["cut"], false);
}

#[test]
fn a_copy_over_two_thousand_lines_is_marked_cut() {
    let (mut room, file) = global_room();
    let long: String = (0..2100).map(|n| format!("line {n}\n")).collect();
    changed_outside(&mut room, GLOBAL_SHARED, &long);

    let changed = place_json(&room, &file, GLOBAL_SHARED);

    assert_eq!(changed["said"]["state"], "outside");
    assert_eq!(changed["cut"], true);
}

#[test]
fn bringing_a_global_skill_change_in_writes_it_to_every_copy_and_leaves_them_synced() {
    let (mut room, file) = global_room();
    changed_outside(&mut room, GLOBAL_SHARED, "Changed outside.\n");

    bring_from(&mut room, &file, GLOBAL_SHARED);

    assert!(text_of(&room, &file).contains("Changed outside."));
    assert_eq!(room.read(GLOBAL_SHARED), room.read(GLOBAL_CLAUDE));
    assert_eq!(room.read(GLOBAL_CLAUDE), "Changed outside.\n");
    assert_eq!(said_state(&room, &file, GLOBAL_SHARED), "synced");
    assert_eq!(said_state(&room, &file, GLOBAL_CLAUDE), "synced");
}

#[test]
fn bringing_one_copy_in_leaves_another_that_changed_differently_waiting_as_both() {
    let (mut room, file) = global_room();
    changed_outside(&mut room, GLOBAL_SHARED, "From the shared folder.\n");
    changed_outside(&mut room, GLOBAL_CLAUDE, "From Claude.\n");

    bring_from(&mut room, &file, GLOBAL_SHARED);

    assert!(text_of(&room, &file).contains("From the shared folder."));
    assert_eq!(said_state(&room, &file, GLOBAL_CLAUDE), "both");
    assert_eq!(room.read(GLOBAL_CLAUDE), "From Claude.\n");
}

#[test]
fn bringing_one_copy_in_settles_another_that_changed_to_the_same_bytes() {
    let (mut room, file) = global_room();
    changed_outside(&mut room, GLOBAL_SHARED, "Same change.\n");
    changed_outside(&mut room, GLOBAL_CLAUDE, "Same change.\n");

    bring_from(&mut room, &file, GLOBAL_SHARED);

    assert!(text_of(&room, &file).contains("Same change."));
    assert_eq!(said_state(&room, &file, GLOBAL_SHARED), "synced");
    assert_eq!(said_state(&room, &file, GLOBAL_CLAUDE), "synced");
    assert_eq!(room.read(GLOBAL_CLAUDE), "Same change.\n");
}
