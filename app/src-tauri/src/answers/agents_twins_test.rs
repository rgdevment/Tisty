use std::path::Path;

use tisty_core::agents::{self, Card, Kind, Ledger};

use crate::answers::agent_docs::{Brought, card_of, kept_in};
use crate::answers::agents_sync::tests::{HERE, Room, doc_here, put, room};
use crate::answers::agents_sync::{bodies, gated, kept_side, round_here, round_now, turned};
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
