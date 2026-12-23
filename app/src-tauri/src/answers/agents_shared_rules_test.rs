use std::path::Path;

use tisty_core::agents::{GLOBAL, Kind, Ledger, Seen};

use crate::answers::agent_docs::{card_of, take_here};
use crate::answers::agents_sync::tests::{HERE, Room, answered, doc_here, doc_of_file, put, room};
use crate::answers::agents_sync::{Rounded, gated, round_now};
use crate::answers::agents_takeable::takeable;

const COPILOT_HEAD: &str = "---\napplyTo: \"**\"\n---\n";
const ANTIGRAVITY_HEAD: &str = "---\ntrigger: always_on\n---\n";

const CLAUDE: &str = ".claude/rules/style.md";
const COPILOT: &str = ".copilot/instructions/style.instructions.md";
const GEMINI: &str = ".gemini/shared-style.md";
const ANTIGRAVITY: &str = ".gemini/config/rules/style.md";
const MEMORY: &str = ".gemini/GEMINI.md";

pub(crate) fn rules_room() -> Room {
    let mut room = room();
    put(&room.home.join(MEMORY), "- remembered\n");
    std::fs::create_dir_all(room.home.join(".gemini/config")).unwrap();
    room.bring(&[".claude/CLAUDE.md"]);
    room
}

pub(crate) fn made(room: &mut Room, name: &str, said: &str) -> String {
    doc_here(room, GLOBAL, Kind::Rule, name, said)
}

pub(crate) fn applied(room: &mut Room, name: &str, said: &str) -> String {
    let file = made(room, name, said);
    take_here(&room.session, Some(&room.homes), HERE, &file, true).unwrap();
    file
}

pub(crate) fn round(room: &Room) -> Rounded {
    let mut ledger = Ledger::open(room.session.paths.data(), HERE);
    round_now(&room.session, &room.homes, &mut ledger)
}

fn exists(room: &Room, name: &str) -> bool {
    Path::new(&room.at(name)).exists()
}

fn bytes(room: &Room, name: &str) -> Vec<u8> {
    std::fs::read(room.at(name)).unwrap()
}

fn state_of(room: &Room, file: &str, assistant: &str) -> String {
    let card = card_of(&room.session, Some(&room.homes), HERE, file)
        .unwrap()
        .unwrap();
    let card = serde_json::to_value(card).unwrap();
    let place = card["places"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["assistant"] == assistant)
        .unwrap_or_else(|| panic!("{assistant} in {card}"))
        .clone();
    place["said"]["state"].as_str().unwrap().to_string()
}

fn every_copy() -> [&'static str; 4] {
    [CLAUDE, COPILOT, GEMINI, ANTIGRAVITY]
}

#[test]
fn a_global_rule_is_written_in_every_reader_with_its_own_bytes_once_applied_here() {
    let mut room = rules_room();
    applied(&mut room, "style.md", "Spanish.\n");

    assert_eq!(bytes(&room, CLAUDE), b"Spanish.\n");
    assert_eq!(
        bytes(&room, COPILOT),
        format!("{COPILOT_HEAD}Spanish.\n").into_bytes()
    );
    assert_eq!(bytes(&room, GEMINI), b"Spanish.\n");
    assert_eq!(
        bytes(&room, ANTIGRAVITY),
        format!("{ANTIGRAVITY_HEAD}Spanish.\n").into_bytes()
    );
    assert_eq!(
        room.read(MEMORY),
        "- remembered\n@shared-style.md\n",
        "Gemini reads it through its line"
    );
    assert_eq!(room.read(".claude/CLAUDE.md"), "# Claude\nTests first.\n");
    let again = round(&room);
    assert!(
        again.told.iter().all(|one| one.standing != "wrote"),
        "{:?}",
        again.told
    );
}

#[test]
fn without_the_config_folder_antigravity_gets_nothing() {
    let mut room = rules_room();
    std::fs::remove_dir_all(room.home.join(".gemini/config")).unwrap();
    applied(&mut room, "style.md", "Spanish.\n");

    assert_eq!(bytes(&room, CLAUDE), b"Spanish.\n");
    assert!(!room.home.join(".gemini/config").exists());
}

#[test]
fn a_global_rule_approved_here_or_taken_is_dormant_until_applied_here() {
    let mut room = rules_room();
    let file = made(&mut room, "style.md", "Spanish.\n");
    round(&room);
    for name in every_copy() {
        assert!(!exists(&room, name), "{name}");
    }

    let mut ledger = Ledger::open(room.session.paths.data(), HERE);
    ledger.take(&file, true);
    ledger.keep(room.session.paths.data()).unwrap();
    round(&room);
    let gate = gated(
        &room.session,
        &Ledger::open(room.session.paths.data(), HERE),
    );
    assert_eq!(gate.seen(&file), Some(Seen::WaitingHere));
    for name in every_copy() {
        assert!(!exists(&room, name), "{name}");
    }
    assert_eq!(room.read(MEMORY), "- remembered\n");

    room.bring(&[".claude/rules/tone.md"]);
    for name in every_copy() {
        assert!(!exists(&room, name), "{name}");
    }

    take_here(&room.session, Some(&room.homes), HERE, &file, true).unwrap();
    for name in every_copy() {
        assert!(exists(&room, name), "{name}");
    }
}

#[test]
fn moving_a_dormant_global_rule_does_not_apply_it() {
    let mut room = rules_room();
    let file = made(&mut room, "style.md", "Spanish.\n");
    crate::answers::agents_sync::tests::moved_out(&mut room, &file);
    round(&room);
    for name in every_copy() {
        assert!(!exists(&room, name), "{name}");
    }
}

#[test]
fn applying_is_for_this_computer_alone() {
    let mut room = rules_room();
    let file = applied(&mut room, "style.md", "Spanish.\n");
    let data = room.session.paths.data();

    assert!(Ledger::open(data, HERE).rule_taken(&file));
    let other = Ledger::of_distro(data, HERE, "{abc-123}").unwrap();
    assert!(!other.rule_taken(&file));

    take_here(&room.session, Some(&room.homes), HERE, &file, false).unwrap();
    assert!(!Ledger::open(data, HERE).rule_taken(&file));
}

#[test]
fn a_name_an_agent_cannot_use_reaches_nobody() {
    let mut room = rules_room();
    for name in [
        "my style.md",
        "@style.md",
        "`style`.md",
        "Style.md",
        "a..md",
    ] {
        let file = applied(&mut room, name, "Spanish.\n");
        assert!(
            state_of_any(&room, &file),
            "{name} writes nowhere, so its card has no copy"
        );
    }
    for name in every_copy() {
        assert!(!exists(&room, name), "{name}");
    }
    assert_eq!(room.read(MEMORY), "- remembered\n");
}

fn state_of_any(room: &Room, file: &str) -> bool {
    let card = card_of(&room.session, Some(&room.homes), HERE, file)
        .unwrap()
        .unwrap();
    serde_json::to_value(card).unwrap()["places"]
        .as_array()
        .unwrap()
        .is_empty()
}

fn gemini_with_old_rules(room: &mut Room) {
    doc_here(room, "gemini", Kind::Rule, "tisty-rules.md", "Old rules.\n");
    round(room);
    assert_eq!(room.read(MEMORY), "- remembered\n@tisty-rules.md\n");
}

#[test]
fn each_global_rule_gets_its_own_line_and_the_old_line_stays() {
    let mut room = rules_room();
    gemini_with_old_rules(&mut room);
    applied(&mut room, "a.md", "A.\n");
    applied(&mut room, "b.md", "B.\n");

    assert_eq!(
        room.read(MEMORY),
        "- remembered\n@tisty-rules.md\n@shared-a.md\n@shared-b.md\n"
    );
    assert_eq!(room.read(".gemini/shared-a.md"), "A.\n");
    assert_eq!(room.read(".gemini/shared-b.md"), "B.\n");
    assert_eq!(room.read(".gemini/tisty-rules.md"), "Old rules.\n");
    assert!(round(&room).unled.is_empty());
}

#[test]
fn a_new_line_is_added_to_a_memory_file_that_already_holds_the_old_line() {
    let mut room = rules_room();
    gemini_with_old_rules(&mut room);
    let before = room.kept(MEMORY);

    applied(&mut room, "style.md", "Spanish.\n");

    assert_eq!(room.read(GEMINI), "Spanish.\n");
    assert_eq!(
        room.read(MEMORY),
        "- remembered\n@tisty-rules.md\n@shared-style.md\n"
    );
    let told = round(&room);
    assert!(told.unled.is_empty(), "{told:?}");
    assert_eq!(room.kept(MEMORY), before + 1);
}

#[test]
fn a_ledger_of_an_earlier_build_with_the_old_mark_still_reads_as_the_old_line() {
    let mut room = rules_room();
    gemini_with_old_rules(&mut room);
    let memory = room.at(MEMORY);
    let data = room.session.paths.data().to_path_buf();
    let mut ledger = Ledger::open(&data, HERE);
    assert!(ledger.led(Path::new(&memory), None));
    assert!(!ledger.led(Path::new(&memory), Some("@shared-style.md")));

    put(Path::new(&memory), "- remembered\n");
    let told = round_now(&room.session, &room.homes, &mut ledger);
    assert_eq!(told.unled, ["gemini"]);
    assert_eq!(room.read(MEMORY), "- remembered\n");

    applied(&mut room, "style.md", "Spanish.\n");
    assert_eq!(
        room.read(MEMORY),
        "- remembered\n@shared-style.md\n",
        "the line of the old file stays out and the new one comes in"
    );
}

#[test]
fn a_line_the_person_takes_out_pauses_only_its_own_rule() {
    let mut room = rules_room();
    gemini_with_old_rules(&mut room);
    let a = applied(&mut room, "a.md", "A.\n");
    let b = applied(&mut room, "b.md", "B.\n");
    let old = crate::answers::agents_sync::tests::file_brought_from(&room, "tisty-rules.md");

    put(
        Path::new(&room.at(MEMORY)),
        "- remembered\n@tisty-rules.md\n@shared-b.md\n",
    );
    let told = round(&room);
    assert_eq!(told.unled, ["gemini"]);
    assert_eq!(state_of(&room, &a, "gemini"), "unled");
    assert_ne!(state_of(&room, &b, "gemini"), "unled");
    assert_ne!(state_of(&room, &old, "gemini"), "unled");
    assert_eq!(
        room.read(MEMORY),
        "- remembered\n@tisty-rules.md\n@shared-b.md\n"
    );
}

#[test]
fn a_paused_rule_keeps_its_file_and_comes_back_with_its_line_when_the_person_agrees() {
    let mut room = rules_room();
    let a = applied(&mut room, "a.md", "A.\n");
    applied(&mut room, "b.md", "B.\n");
    put(Path::new(&room.at(MEMORY)), "- remembered\n@shared-b.md\n");
    round(&room);
    assert_eq!(state_of(&room, &a, "gemini"), "unled");
    assert_eq!(room.read(".gemini/shared-a.md"), "A.\n");

    let again = crate::answers::agents_sync::led_again(&room.session, &room.homes, HERE).unwrap();
    assert!(again.unled.is_empty());
    assert_eq!(
        room.read(MEMORY),
        "- remembered\n@shared-b.md\n@shared-a.md\n"
    );
}

#[test]
fn a_line_inside_a_code_block_is_not_the_line_and_the_round_adds_it_outside() {
    let mut room = rules_room();
    put(
        Path::new(&room.at(MEMORY)),
        "- remembered\n```\n@shared-style.md\n```\n",
    );
    applied(&mut room, "style.md", "Spanish.\n");

    assert_eq!(
        room.read(MEMORY),
        "- remembered\n```\n@shared-style.md\n```\n@shared-style.md\n"
    );
    assert!(round(&room).unled.is_empty());
}

#[test]
fn taking_a_rule_away_takes_only_its_line_out_of_geminis_memory() {
    let mut room = rules_room();
    gemini_with_old_rules(&mut room);
    let a = applied(&mut room, "a.md", "A.\n");
    applied(&mut room, "b.md", "B.\n");

    room.session
        .drop_doc(&doc_of_file(&room, &a).to_string())
        .unwrap();
    let told = round(&room);
    assert!(
        told.loose
            .iter()
            .any(|one| one.at == room.at(".gemini/shared-a.md")),
        "{told:?}"
    );
    answered(&mut room, ".gemini/shared-a.md", true);

    assert!(!exists(&room, ".gemini/shared-a.md"));
    assert_eq!(
        room.read(MEMORY),
        "- remembered\n@tisty-rules.md\n@shared-b.md\n"
    );
    assert_eq!(room.read(".gemini/shared-b.md"), "B.\n");
    assert!(room.look().unled.is_empty());
}

#[test]
fn a_body_with_its_own_front_matter_is_written_only_where_no_envelope_goes_on() {
    let mut room = rules_room();
    let said = "---\nname: mine\n---\nSpanish.\n";
    let file = applied(&mut room, "style.md", said);

    assert_eq!(bytes(&room, CLAUDE), said.as_bytes());
    assert_eq!(bytes(&room, GEMINI), said.as_bytes());
    assert!(!exists(&room, COPILOT));
    assert!(!exists(&room, ANTIGRAVITY));
    assert_eq!(state_of(&room, &file, "copilot"), "fronted");
    assert_eq!(state_of(&room, &file, "antigravity"), "fronted");
    assert_eq!(state_of(&room, &file, "claude"), "synced");
}

#[test]
fn a_rule_of_gemini_and_one_of_copilot_are_written_as_before() {
    let mut room = rules_room();
    doc_here(
        &mut room,
        "gemini",
        Kind::Rule,
        "tisty-rules.md",
        "Gemini only.\n",
    );
    room.bring(&[".copilot/copilot-instructions.md"]);
    round(&room);
    round(&room);

    assert_eq!(bytes(&room, ".gemini/tisty-rules.md"), b"Gemini only.\n");
    assert_eq!(
        bytes(&room, ".copilot/copilot-instructions.md"),
        b"Be brief.\n"
    );
    assert_eq!(room.read(MEMORY), "- remembered\n@tisty-rules.md\n");
    assert!(!exists(&room, ".gemini/config/rules/tisty-rules.md"));
}

#[test]
fn the_copies_tisty_wrote_are_not_offered_as_new() {
    let mut room = rules_room();
    let before = takeable(&room.session, &room.homes, HERE).unwrap();
    for name in every_copy() {
        assert!(!before.contains(&room.at(name)), "{name}");
    }
    applied(&mut room, "style.md", "Spanish.\n");
    let all = takeable(&room.session, &room.homes, HERE).unwrap();
    for name in every_copy() {
        assert!(!all.contains(&room.at(name)), "{name} in {all:?}");
    }
    assert_eq!(all, before);
}

#[test]
fn a_hand_made_copy_that_differs_is_left_as_it_is_and_asked_about() {
    for (name, head) in [
        (CLAUDE, ""),
        (COPILOT, COPILOT_HEAD),
        (GEMINI, ""),
        (ANTIGRAVITY, ANTIGRAVITY_HEAD),
    ] {
        let mut room = rules_room();
        let theirs = format!("{head}By hand.\n");
        put(Path::new(&room.at(name)), &theirs);
        let file = applied(&mut room, "style.md", "Spanish.\n");
        round(&room);

        assert_eq!(bytes(&room, name), theirs.as_bytes(), "{name}");
        assert_eq!(room.kept(name), 0, "{name}");
        let assistant = match name {
            CLAUDE => "claude",
            COPILOT => "copilot",
            GEMINI => "gemini",
            _ => "antigravity",
        };
        assert_eq!(state_of(&room, &file, assistant), "both", "{name}");
        assert!(!room.look().both.is_empty(), "{name}");
    }
}

#[test]
fn a_hand_made_copy_equal_to_what_tisty_would_write_is_taken_without_a_rewrite() {
    for (name, head) in [
        (CLAUDE, ""),
        (COPILOT, COPILOT_HEAD),
        (GEMINI, ""),
        (ANTIGRAVITY, ANTIGRAVITY_HEAD),
    ] {
        let mut room = rules_room();
        let same = format!("{head}Spanish.\n");
        put(Path::new(&room.at(name)), &same);
        let file = applied(&mut room, "style.md", "Spanish.\n");
        round(&room);

        assert_eq!(bytes(&room, name), same.as_bytes(), "{name}");
        assert_eq!(room.kept(name), 0, "{name} was not rewritten");
        let assistant = match name {
            CLAUDE => "claude",
            COPILOT => "copilot",
            GEMINI => "gemini",
            _ => "antigravity",
        };
        assert_eq!(state_of(&room, &file, assistant), "synced", "{name}");
        assert!(room.look().both.is_empty(), "{name}");
    }
}

fn homed_room() -> Room {
    let room = rules_room();
    let mut ledger = Ledger::open(room.session.paths.data(), HERE);
    ledger.home_all(std::collections::BTreeSet::new());
    ledger.keep(room.session.paths.data()).unwrap();
    assert!(Ledger::open(room.session.paths.data(), HERE).homed());
    room
}

fn settled_rounds(room: &mut Room) {
    for _ in 0..3 {
        let mut ledger = Ledger::open(room.session.paths.data(), HERE);
        crate::answers::agents_homes::settled_in(&mut room.session, &room.homes, &mut ledger);
        round(room);
    }
}

#[test]
fn a_global_rule_already_written_is_never_made_a_new_document_by_later_rounds() {
    let mut room = homed_room();
    let file = applied(&mut room, "style.md", "Spanish.\n");
    let docs = crate::answers::agents_sync::bodies(&room.session).len();

    settled_rounds(&mut room);

    assert_eq!(
        crate::answers::agents_sync::bodies(&room.session).len(),
        docs
    );
    for body in crate::answers::agents_sync::bodies(&room.session) {
        let address = tisty_core::agents::Card::of(&body.1).unwrap().address();
        assert!(
            !address.contains("rule/rules/style.md")
                && !address.contains("instructions/style.instructions.md"),
            "{address}"
        );
    }
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    for name in [CLAUDE, COPILOT] {
        assert_eq!(ledger.chosen(&room.at(name)), None, "{name}");
        assert_eq!(
            ledger
                .applied_at(Path::new(&room.at(name)))
                .collect::<Vec<_>>(),
            [file.as_str()],
            "{name}"
        );
    }
    assert_eq!(room.read(CLAUDE), "Spanish.\n");
}

#[test]
fn an_edit_of_a_global_rule_after_those_rounds_reaches_all_four_copies() {
    let mut room = homed_room();
    let file = applied(&mut room, "style.md", "Spanish.\n");
    settled_rounds(&mut room);

    let body =
        tisty_core::agents::doc_of(GLOBAL, Kind::Rule, "style.md", b"Spanish always.\n").unwrap();
    crate::answers::agents_sync::rewritten(&mut room.session, &file, &body).unwrap();
    settled_rounds(&mut room);

    assert_eq!(bytes(&room, CLAUDE), b"Spanish always.\n");
    assert_eq!(
        bytes(&room, COPILOT),
        format!("{COPILOT_HEAD}Spanish always.\n").into_bytes()
    );
    assert_eq!(bytes(&room, GEMINI), b"Spanish always.\n");
    assert_eq!(
        bytes(&room, ANTIGRAVITY),
        format!("{ANTIGRAVITY_HEAD}Spanish always.\n").into_bytes()
    );
}
