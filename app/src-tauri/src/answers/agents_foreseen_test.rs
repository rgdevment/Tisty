use std::collections::BTreeMap;
use std::path::Path;

use super::*;
use crate::answers::agent_docs::{global_made, take_here};
use crate::answers::agent_skills::{moving, rehomed, seeded, skill_made, whom_changed};
use crate::answers::agents_homes::tests::{ledger, rivals};
use crate::answers::agents_sync::tests::shared_rules_tests::{applied, made, round, rules_room};
use crate::answers::agents_sync::tests::{
    HERE, Room, doc_here, file_brought_from, from_another_computer_for, gemini_room, put, room,
    snapshot,
};
use crate::answers::agents_sync::{bodies, rewritten, round_here, waits_marked};
use crate::wiring::agents::GLOBAL_FOLDER;
use tisty_core::agents::{GLOBAL, Kind};

const CLAUDE: &str = ".claude/rules/style.md";
const COPILOT: &str = ".copilot/instructions/style.instructions.md";
const GEMINI: &str = ".gemini/shared-style.md";
const ANTIGRAVITY: &str = ".gemini/config/rules/style.md";
const MEMORY: &str = ".gemini/GEMINI.md";
const MAIN_CLAUDE: &str = ".claude/CLAUDE.md";
const PDF: &str = "pdf/SKILL.md";

type Files = BTreeMap<String, Vec<u8>>;
type Changes = BTreeMap<String, Option<Vec<u8>>>;

struct Choice {
    file: String,
    here: bool,
}

fn relative(room: &Room, at: &Path) -> String {
    let home: std::path::PathBuf = room.home.components().collect();
    let at: std::path::PathBuf = at.components().collect();
    at.strip_prefix(&home)
        .unwrap_or_else(|_| panic!("{} is outside the home", at.display()))
        .to_string_lossy()
        .replace('\\', "/")
}

fn home_of(room: &Room) -> Files {
    let mut all = BTreeMap::new();
    snapshot(&room.home, &mut all);
    all.into_iter()
        .map(|(at, bytes)| (relative(room, &at), bytes))
        .collect()
}

fn data_of(room: &Room) -> BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut all = BTreeMap::new();
    snapshot(room.session.paths.data(), &mut all);
    all
}

fn changed(before: &Files, after: &Files) -> Changes {
    before
        .keys()
        .chain(after.keys())
        .filter(|at| before.get(*at) != after.get(*at))
        .map(|at| (at.clone(), after.get(at).cloned()))
        .collect()
}

fn told(room: &Room, foreseen: &Foreseen) -> Changes {
    wills(room, &foreseen.touched)
}

fn wills(room: &Room, touched: &[Touched]) -> Changes {
    touched
        .iter()
        .map(|one| (relative(room, &one.at), one.will.clone()))
        .collect()
}

fn names(changes: &Changes) -> Vec<&str> {
    changes.keys().map(String::as_str).collect()
}

fn preview(room: &Room, choice: &Choice) -> Foreseen {
    let data = data_of(room);
    let home = home_of(room);
    let foreseen = here(
        &room.session,
        &room.homes,
        &ledger(room),
        &choice.file,
        choice.here,
    );
    assert_eq!(home_of(room), home, "the preview wrote in the home");
    assert_eq!(data_of(room), data, "the preview wrote in Tisty's data");
    for one in &foreseen.touched {
        assert_eq!(
            one.was.as_ref(),
            home.get(&relative(room, &one.at)),
            "{}",
            one.at.display()
        );
    }
    foreseen
}

fn applies_as_foreseen(setup: impl Fn() -> (Room, Choice), expected: &[&str]) -> (Room, Room) {
    let (ours, choice) = setup();
    let (twin, twin_choice) = setup();
    let before = home_of(&ours);
    assert_eq!(home_of(&twin), before, "the twins start apart");

    let foreseen = preview(&ours, &choice);
    let foretold = told(&ours, &foreseen);
    assert_eq!(names(&foretold), expected, "foreseen");

    let amiss = done(&ours.session, &ours.homes, HERE, foreseen).unwrap();
    let after = home_of(&ours);
    assert_eq!(changed(&before, &after), foretold, "done against foreseen");
    assert!(amiss.is_empty(), "{amiss:?}");

    take_here(
        &twin.session,
        Some(&twin.homes),
        HERE,
        &twin_choice.file,
        twin_choice.here,
    )
    .unwrap();
    assert_eq!(
        changed(&before, &home_of(&twin)),
        foretold,
        "native against foreseen"
    );
    (ours, twin)
}

fn waiting_global_rule() -> (Room, Choice) {
    let mut room = rules_room();
    let file = made(&mut room, "style.md", "Spanish.\n");
    round(&room);
    (room, Choice { file, here: true })
}

fn waiting_rule_of_claude() -> (Room, Choice) {
    let mut room = room();
    room.bring(&[MAIN_CLAUDE]);
    let file = from_another_computer_for(
        &mut room,
        "claude",
        Kind::Rule,
        "rules/style.md",
        "Spanish.\n",
    );
    round(&room);
    (room, Choice { file, here: true })
}

#[test]
fn accepting_a_waiting_global_rule_writes_every_copy_and_the_gemini_line_as_foreseen() {
    applies_as_foreseen(
        waiting_global_rule,
        &[CLAUDE, COPILOT, MEMORY, ANTIGRAVITY, GEMINI],
    );
}

#[test]
fn accepting_a_rule_of_one_assistant_writes_only_its_file_as_foreseen() {
    applies_as_foreseen(waiting_rule_of_claude, &[CLAUDE]);
}

#[test]
fn accepting_a_global_skill_writes_it_for_every_reader_as_foreseen() {
    applies_as_foreseen(
        || {
            let mut room = room();
            room.bring(&[MAIN_CLAUDE]);
            let file = from_another_computer_for(&mut room, GLOBAL, Kind::Skill, PDF, "pdf\n");
            round(&room);
            (room, Choice { file, here: true })
        },
        &[".agents/skills/pdf/SKILL.md", ".claude/skills/pdf/SKILL.md"],
    );
}

#[test]
fn leaving_an_applied_document_out_touches_no_file() {
    let (ours, _) = applies_as_foreseen(
        || {
            let mut room = rules_room();
            let file = applied(&mut room, "style.md", "Spanish.\n");
            (room, Choice { file, here: false })
        },
        &[],
    );
    assert_eq!(ours.read(CLAUDE), "Spanish.\n");
    assert_eq!(ours.read(MEMORY), "- remembered\n@shared-style.md\n");
}

fn two_rivals_with_the_second_chosen() -> (Room, Choice) {
    let mut room = room();
    let (_, file) = rivals(&mut room);
    (room, Choice { file, here: true })
}

#[test]
fn choosing_one_of_two_rivals_writes_the_contested_file_as_foreseen() {
    let (ours, _) = applies_as_foreseen(two_rivals_with_the_second_chosen, &[MAIN_CLAUDE]);
    assert_eq!(ours.read(MAIN_CLAUDE), "Spanish.\n");
}

#[test]
fn letting_go_of_the_chosen_rival_brings_the_other_in_as_foreseen() {
    let (ours, _) = applies_as_foreseen(
        || {
            let (room, choice) = two_rivals_with_the_second_chosen();
            take_here(&room.session, Some(&room.homes), HERE, &choice.file, true).unwrap();
            (
                room,
                Choice {
                    here: false,
                    ..choice
                },
            )
        },
        &[MAIN_CLAUDE],
    );
    assert_eq!(ours.read(MAIN_CLAUDE), "# Claude\nTests first.\n");
}

fn cursor_copy_of_a_skill_left_out() -> (Room, Choice) {
    let mut room = room();
    std::fs::create_dir_all(room.home.join(".cursor")).unwrap();
    room.bring(&[MAIN_CLAUDE]);
    let file = from_another_computer_for(&mut room, GLOBAL, Kind::Skill, PDF, "pdf\n");
    let at = [".cursor", "skills", "pdf", "SKILL.md"]
        .iter()
        .fold(room.home.clone(), |at, step| at.join(step));
    put(&at, "pdf\n");
    let mut kept = ledger(&room);
    kept.settle(&at, b"pdf\n");
    kept.applied_to(&at, [file.clone()]);
    kept.take(&file, false);
    kept.keep(room.session.paths.data()).unwrap();
    round(&room);
    assert!(at.is_file(), "the old copy waits for its twin");
    (room, Choice { file, here: true })
}

#[test]
fn an_old_cursor_copy_leaves_with_the_choice_that_settles_its_twin_as_foreseen() {
    applies_as_foreseen(
        cursor_copy_of_a_skill_left_out,
        &[
            ".agents/skills/pdf/SKILL.md",
            ".claude/skills/pdf/SKILL.md",
            ".cursor/skills/pdf/SKILL.md",
        ],
    );
}

#[test]
fn a_later_edit_of_a_document_whose_file_already_matched_is_written_as_after_the_native_yes() {
    let setup = || {
        let mut room = rules_room();
        std::fs::remove_dir_all(room.home.join(".gemini")).unwrap();
        std::fs::remove_dir_all(room.home.join(".copilot")).unwrap();
        put(Path::new(&room.at(CLAUDE)), "Spanish.\n");
        let file = made(&mut room, "style.md", "Spanish.\n");
        round(&room);
        (room, file)
    };
    let edit_and_round = |room: &mut Room, file: &str| {
        pending_edit(room, file, "Spanish.", "Spanish always.");
        round(room);
        room.read(CLAUDE)
    };
    let (mut ours, file) = setup();
    let (mut twin, twin_file) = setup();

    let foreseen = here(&ours.session, &ours.homes, &ledger(&ours), &file, true);
    assert!(foreseen.touched.is_empty(), "{:?}", foreseen.touched);
    done(&ours.session, &ours.homes, HERE, foreseen).unwrap();
    take_here(&twin.session, Some(&twin.homes), HERE, &twin_file, true).unwrap();

    assert_eq!(edit_and_round(&mut twin, &twin_file), "Spanish always.\n");
    assert_eq!(edit_and_round(&mut ours, &file), "Spanish always.\n");
}

fn pending_edit(room: &mut Room, file: &str, from: &str, to: &str) {
    let body = bodies(&room.session)
        .into_iter()
        .find(|(one, _)| one == file)
        .unwrap()
        .1
        .replace(from, to);
    rewritten(&mut room.session, file, &body).unwrap();
}

#[test]
fn a_pending_rule_of_another_document_is_neither_foreseen_nor_written() {
    let (mut room, choice) = waiting_rule_of_claude();
    doc_here(
        &mut room,
        "claude",
        Kind::Rule,
        "rules/other.md",
        "Other.\n",
    );
    let other = room.at(".claude/rules/other.md");

    let foreseen = preview(&room, &choice);
    assert_eq!(names(&told(&room, &foreseen)), [CLAUDE]);
    done(&room.session, &room.homes, HERE, foreseen).unwrap();
    assert!(!Path::new(&other).exists());

    round(&room);
    assert!(Path::new(&other).exists(), "it was pending all along");
}

#[test]
fn accepting_a_shared_rule_leaves_the_pending_edit_of_another_shared_rule_alone() {
    let mut room = rules_room();
    let other = applied(&mut room, "a.md", "A.\n");
    let file = made(&mut room, "style.md", "Spanish.\n");
    round(&room);
    pending_edit(&mut room, &other, "A.", "A, edited.");
    let before = home_of(&room);

    let foreseen = preview(&room, &Choice { file, here: true });
    let foretold = told(&room, &foreseen);
    done(&room.session, &room.homes, HERE, foreseen).unwrap();

    assert_eq!(changed(&before, &home_of(&room)), foretold);
    assert_eq!(
        names(&foretold),
        [CLAUDE, COPILOT, MEMORY, ANTIGRAVITY, GEMINI]
    );
}

#[test]
fn a_file_changed_by_hand_is_neither_foreseen_nor_overwritten() {
    let (mut room, choice) = waiting_rule_of_claude();
    doc_here(
        &mut room,
        "claude",
        Kind::Rule,
        "rules/outside.md",
        "Mine.\n",
    );
    doc_here(&mut room, "claude", Kind::Rule, "rules/both.md", "Ours.\n");
    round(&room);
    let both = file_brought_from(&room, "rules/both.md");
    pending_edit(&mut room, &both, "Ours.", "Ours, edited.");
    let by_hand = [".claude/rules/outside.md", ".claude/rules/both.md"];
    for name in by_hand {
        put(Path::new(&room.at(name)), "By hand.\n");
    }

    let foreseen = preview(&room, &choice);
    assert_eq!(names(&told(&room, &foreseen)), [CLAUDE]);
    done(&room.session, &room.homes, HERE, foreseen).unwrap();

    for name in by_hand {
        assert_eq!(room.read(name), "By hand.\n", "{name}");
    }
}

#[test]
fn accepting_over_a_hand_made_copy_writes_the_other_copies_and_leaves_that_one() {
    let (ours, _) = applies_as_foreseen(
        || {
            let (room, choice) = waiting_global_rule();
            put(Path::new(&room.at(CLAUDE)), "By hand.\n");
            (room, choice)
        },
        &[COPILOT, MEMORY, ANTIGRAVITY, GEMINI],
    );
    assert_eq!(ours.read(CLAUDE), "By hand.\n");
}

fn line_taken_out() -> Room {
    let (room, _) = gemini_room();
    put(Path::new(&room.at(MEMORY)), "- remembered\n");
    room
}

#[test]
fn putting_the_gemini_line_back_is_foreseen_without_writing_and_done_as_foreseen() {
    let ours = line_taken_out();
    let twin = line_taken_out();
    let (before, data) = (home_of(&ours), data_of(&ours));

    let foreseen = led_again(&ours.session, &ours.homes, &ledger(&ours));
    assert_eq!(home_of(&ours), before);
    assert_eq!(data_of(&ours), data);
    let foretold = told(&ours, &foreseen);
    assert_eq!(names(&foretold), [MEMORY]);
    assert_eq!(
        foretold[MEMORY].as_deref(),
        Some(b"- remembered\n@tisty-rules.md\n".as_slice())
    );

    assert!(
        done(&ours.session, &ours.homes, HERE, foreseen)
            .unwrap()
            .is_empty()
    );
    assert_eq!(changed(&before, &home_of(&ours)), foretold);
    crate::answers::agents_sync::led_again(&twin.session, &twin.homes, HERE).unwrap();
    assert_eq!(changed(&before, &home_of(&twin)), foretold);
}

#[test]
fn putting_the_line_back_also_foresees_the_rules_that_waited_for_it() {
    let setup = || {
        let mut room = line_taken_out();
        let file = file_brought_from(&room, "tisty-rules.md");
        pending_edit(&mut room, &file, "Spanish.", "Spanish always.");
        room
    };
    let (ours, twin) = (setup(), setup());
    let before = home_of(&ours);

    let foreseen = led_again(&ours.session, &ours.homes, &ledger(&ours));
    let foretold = told(&ours, &foreseen);
    assert_eq!(names(&foretold), [MEMORY, ".gemini/tisty-rules.md"]);
    assert!(
        done(&ours.session, &ours.homes, HERE, foreseen)
            .unwrap()
            .is_empty()
    );

    assert_eq!(changed(&before, &home_of(&ours)), foretold);
    crate::answers::agents_sync::led_again(&twin.session, &twin.homes, HERE).unwrap();
    assert_eq!(changed(&before, &home_of(&twin)), foretold);
}

#[test]
fn with_no_line_missing_there_is_nothing_to_put_back() {
    let (room, _) = gemini_room();

    let foreseen = led_again(&room.session, &room.homes, &ledger(&room));

    assert!(foreseen.touched.is_empty(), "{:?}", foreseen.touched);
}

#[test]
fn an_assistant_turned_off_gets_no_line_back() {
    let room = line_taken_out();
    let mut off = ledger(&room);
    off.turn("gemini", false);
    off.keep(room.session.paths.data()).unwrap();

    let foreseen = led_again(&room.session, &room.homes, &ledger(&room));

    assert!(foreseen.touched.is_empty(), "{:?}", foreseen.touched);
}

#[test]
fn doing_the_same_choice_again_changes_nothing() {
    let (room, choice) = waiting_global_rule();
    let first = preview(&room, &choice);
    assert!(first.files.contains(&choice.file), "{:?}", first.files);
    done(&room.session, &room.homes, HERE, first).unwrap();
    let before = home_of(&room);

    let second = preview(&room, &choice);
    assert!(second.touched.is_empty(), "{:?}", second.touched);
    assert!(second.files.contains(&choice.file), "{:?}", second.files);
    assert!(
        done(&room.session, &room.homes, HERE, second)
            .unwrap()
            .is_empty()
    );

    assert_eq!(home_of(&room), before);
}

#[test]
fn the_documents_a_choice_drags_along_are_named_with_it() {
    let mut room = room();
    let (standing, rival) = rivals(&mut room);

    let foreseen = here(&room.session, &room.homes, &ledger(&room), &rival, true);

    assert!(foreseen.files.contains(&rival), "{:?}", foreseen.files);
    assert!(foreseen.loses.contains(&standing), "{:?}", foreseen.loses);
    assert!(!foreseen.loses.contains(&rival), "{:?}", foreseen.loses);
}

#[test]
fn a_file_made_by_hand_after_the_preview_is_kept_and_reported() {
    let (room, choice) = waiting_global_rule();
    let foreseen = preview(&room, &choice);
    put(Path::new(&room.at(CLAUDE)), "By hand.\n");

    let amiss = done(&room.session, &room.homes, HERE, foreseen).unwrap();

    assert_eq!(room.read(CLAUDE), "By hand.\n");
    let amiss: Vec<String> = amiss.iter().map(|at| relative(&room, at)).collect();
    assert_eq!(amiss, [CLAUDE]);
    assert_eq!(room.read(GEMINI), "Spanish.\n");
}

#[test]
fn a_file_changed_by_hand_after_the_preview_is_kept_and_reported() {
    let (room, choice) = two_rivals_with_the_second_chosen();
    let foreseen = preview(&room, &choice);
    put(Path::new(&room.at(MAIN_CLAUDE)), "By hand.\n");

    let amiss = done(&room.session, &room.homes, HERE, foreseen).unwrap();

    assert_eq!(room.read(MAIN_CLAUDE), "By hand.\n");
    let amiss: Vec<String> = amiss.iter().map(|at| relative(&room, at)).collect();
    assert_eq!(amiss, [MAIN_CLAUDE]);
}

#[test]
fn an_old_cursor_copy_changed_after_the_preview_stays_and_is_reported() {
    const OLD: &str = ".cursor/skills/pdf/SKILL.md";
    let (room, choice) = cursor_copy_of_a_skill_left_out();
    let foreseen = preview(&room, &choice);
    put(Path::new(&room.at(OLD)), "Mine now.\n");

    let amiss = done(&room.session, &room.homes, HERE, foreseen).unwrap();

    assert_eq!(room.read(OLD), "Mine now.\n");
    let amiss: Vec<String> = amiss.iter().map(|at| relative(&room, at)).collect();
    assert_eq!(amiss, [OLD]);
}

#[test]
fn a_yes_over_a_book_changed_since_the_preview_is_refused_and_writes_nothing() {
    let (room, choice) = waiting_rule_of_claude();
    let foreseen = preview(&room, &choice);
    let mut off = ledger(&room);
    off.turn("claude", false);
    off.keep(room.session.paths.data()).unwrap();

    let refused = done(&room.session, &room.homes, HERE, foreseen).unwrap_err();

    assert_eq!(refused.code, "agentChanged");
    assert!(!ledger(&room).syncs("claude"), "the switch came back on");
    assert!(!Path::new(&room.at(CLAUDE)).exists());
}

fn written_as_said(room: &mut Room, expected: &Expected, approve: impl FnOnce(&mut Room)) {
    let before = home_of(room);
    let foretold = wills(room, &expected.touched);
    assert!(!foretold.is_empty());
    approve(room);
    assert_eq!(home_of(room), before, "approving the words wrote a file");

    let left = caught_up(&room.session, &room.homes, HERE, &expected.touched);

    assert!(left.is_empty(), "{left:?}");
    assert_eq!(changed(&before, &home_of(room)), foretold);
}

#[test]
fn the_forecast_of_new_words_for_a_document_is_what_catching_up_writes() {
    let mut room = rules_room();
    let file = applied(&mut room, "style.md", "Spanish.\n");
    let body = bodies(&room.session)
        .into_iter()
        .find(|(one, _)| *one == file)
        .unwrap()
        .1
        .replace("Spanish.", "Spanish always.");
    let (home, data) = (home_of(&room), data_of(&room));

    let drafts = Drafts::over(&room.session).rewritten(&file, &body);
    let foreseen = drafted(&room.session, &room.homes, &ledger(&room), &drafts);

    assert_eq!(home_of(&room), home);
    assert_eq!(data_of(&room), data);
    written_as_said(&mut room, &foreseen, |room| {
        rewritten(&mut room.session, &file, &body).unwrap();
    });
}

#[test]
fn the_forecast_of_a_document_still_to_be_made_is_what_catching_up_writes() {
    let mut room = room();
    std::fs::remove_file(room.at(".codex/AGENTS.md")).unwrap();
    room.bring(&[MAIN_CLAUDE]);
    let body =
        tisty_core::agents::doc_of("codex", Kind::Rule, "AGENTS.md", b"For Codex.\n").unwrap();
    let folder = global_made(&mut room.session).unwrap();
    let data = data_of(&room);

    let drafts = Drafts::over(&room.session).made(&body, folder);
    let foreseen = drafted(&room.session, &room.homes, &ledger(&room), &drafts);

    assert_eq!(data_of(&room), data);
    assert_eq!(
        names(&wills(&room, &foreseen.touched)),
        [".codex/AGENTS.md"]
    );
    written_as_said(&mut room, &foreseen, |room| {
        doc_here(room, "codex", Kind::Rule, "AGENTS.md", "For Codex.\n");
    });
}

#[test]
fn a_memory_changed_by_hand_in_the_lead_file_loses_nothing_when_the_line_is_put_back() {
    let mut room = room();
    put(Path::new(&room.at(MEMORY)), "- remembered\n");
    room.bring(&[MAIN_CLAUDE, MEMORY]);
    file_brought_from(&room, "GEMINI.md");
    doc_here(
        &mut room,
        "gemini",
        Kind::Rule,
        "tisty-rules.md",
        "Spanish.\n",
    );
    round(&room);
    assert_eq!(room.read(MEMORY), "- remembered\n@tisty-rules.md\n");
    put(Path::new(&room.at(MEMORY)), "- by hand\n");

    let foreseen = led_again(&room.session, &room.homes, &ledger(&room));

    assert_eq!(
        told(&room, &foreseen)[MEMORY].as_deref(),
        Some(b"- by hand\n@tisty-rules.md\n".as_slice())
    );
    assert!(foreseen.loses.is_empty(), "{:?}", foreseen.loses);
}

#[test]
fn a_line_added_beside_what_gemini_wrote_leaves_that_waiting_for_the_person() {
    let mut room = room();
    put(Path::new(&room.at(MEMORY)), "- remembered\n");
    room.bring(&[MAIN_CLAUDE, MEMORY]);
    let file = made(&mut room, "style.md", "Spanish.\n");
    round(&room);
    let at = room.at(MEMORY);
    put(Path::new(&at), "- remembered\n- noted by Gemini\n");
    let settled = ledger(&room).written(Path::new(&at)).map(str::to_string);
    assert!(settled.is_some(), "the memory was brought");

    let foreseen = preview(&room, &Choice { file, here: true });
    done(&room.session, &room.homes, HERE, foreseen).unwrap();

    assert_eq!(
        room.read(MEMORY),
        "- remembered\n- noted by Gemini\n@shared-style.md\n"
    );
    assert_eq!(
        ledger(&room).written(Path::new(&at)).map(str::to_string),
        settled,
        "what Gemini wrote was taken for Tisty's"
    );
}

fn moved_as_said(room: &mut Room, file: &str, to: &str, expected_files: &[&str]) {
    let (home, data) = (home_of(room), data_of(room));
    let drafts = moving_drafts(&room.session, file, to);
    let expected = drafted(&room.session, &room.homes, &ledger(room), &drafts);
    assert_eq!(home_of(room), home, "the forecast wrote in the home");
    assert_eq!(data_of(room), data, "the forecast wrote in Tisty's data");
    let foretold = wills(room, &expected.touched);
    assert_eq!(names(&foretold), expected_files, "foreseen for {to}");

    whom_changed(&mut room.session, file, to).unwrap();
    assert_eq!(home_of(room), home, "moving the words wrote a file");
    let left = caught_up(&room.session, &room.homes, HERE, &expected.touched);

    assert!(left.is_empty(), "{left:?}");
    assert_eq!(changed(&home, &home_of(room)), foretold);
}

fn moving_drafts<'a>(session: &'a crate::Session, file: &str, to: &str) -> Drafts<'a> {
    let one = moving(session, file, to).unwrap().unwrap();
    let ops = rehomed(session, &one, to);
    one.rewrites
        .iter()
        .fold(Drafts::over(session), |all, (doc, now)| {
            all.rewritten(doc, now)
        })
        .told(ops)
}

fn skill_of_two_files() -> (Room, String, String) {
    let mut room = room();
    room.bring(&[]);
    let one = doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    let two = doc_here(
        &mut room,
        "codex",
        Kind::Skill,
        "x/scripts/a.py",
        "print(1)\n",
    );
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    (room, one, two)
}

fn folder_of(room: &Room, file: &str) -> String {
    let state = &room.session.state;
    let kept = state.docs.values().find(|one| one.file == file).unwrap();
    state.folders[&kept.folder.unwrap()].name.clone()
}

#[test]
fn the_forecast_of_a_skill_still_to_be_made_is_what_catching_up_writes() {
    let mut room = room();
    room.bring(&[MAIN_CLAUDE]);
    let seed = seeded(&room.session, "pdf", "Reads PDF files.", GLOBAL, None).unwrap();
    let folder = global_made(&mut room.session).unwrap();
    let data = data_of(&room);

    let drafts = Drafts::over(&room.session).made(&seed, folder);
    let expected = drafted(&room.session, &room.homes, &ledger(&room), &drafts);

    assert_eq!(data_of(&room), data);
    assert!(expected.aside.is_empty(), "{:?}", expected.aside);
    assert_eq!(
        names(&wills(&room, &expected.touched)),
        [".agents/skills/pdf/SKILL.md", ".claude/skills/pdf/SKILL.md"]
    );
    written_as_said(&mut room, &expected, |room| {
        skill_made(&mut room.session, "pdf", "Reads PDF files.", GLOBAL, false).unwrap();
    });
}

#[test]
fn a_skill_of_several_files_moved_to_everyone_and_then_to_claude_is_written_as_foreseen() {
    let (mut room, one, two) = skill_of_two_files();

    moved_as_said(
        &mut room,
        &one,
        GLOBAL,
        &[".claude/skills/x/SKILL.md", ".claude/skills/x/scripts/a.py"],
    );
    moved_as_said(&mut room, &two, "claude", &[]);

    for name in [
        ".agents/skills/x/SKILL.md",
        ".agents/skills/x/scripts/a.py",
        ".claude/skills/x/SKILL.md",
        ".claude/skills/x/scripts/a.py",
    ] {
        assert!(Path::new(&room.at(name)).is_file(), "{name}");
    }
}

#[test]
fn a_skill_of_this_computer_alone_changes_folder_and_is_written_as_foreseen() {
    let mut room = room();
    room.bring(&[]);
    let file = skill_made(&mut room.session, "mine", "Mine.", "claude", true)
        .unwrap()
        .id;
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    let before = folder_of(&room, &file);

    moved_as_said(&mut room, &file, GLOBAL, &[".agents/skills/mine/SKILL.md"]);

    assert_ne!(folder_of(&room, &file), before);
    assert_eq!(folder_of(&room, &file), GLOBAL_FOLDER);
}

type Weighed = (BTreeMap<String, Seen>, BTreeMap<String, String>);

fn weighed(gate: &Gate, unmade: &str) -> Weighed {
    let named = |file: &str| match file == UNMADE {
        true => unmade.to_string(),
        false => file.to_string(),
    };
    (
        gate.all_seen()
            .map(|(file, seen)| (named(file), seen))
            .collect(),
        gate.admitted()
            .iter()
            .map(|one| (named(one.file()), one.body().to_string()))
            .collect(),
    )
}

fn drafted_gate(room: &Room, drafts: &Drafts, unmade: &str) -> Weighed {
    let mut book = ledger(room);
    drafts.marked(&mut book);
    weighed(&drafts.gate(&book), unmade)
}

fn real_gate(room: &Room) -> Weighed {
    weighed(&gated(&room.session, &ledger(room)), UNMADE)
}

#[test]
fn drafts_weigh_every_file_as_the_gate_does_once_the_skill_is_really_made() {
    let mut room = room();
    room.bring(&[MAIN_CLAUDE]);
    let seed = seeded(&room.session, "pdf", "Reads PDF files.", GLOBAL, None).unwrap();
    let folder = global_made(&mut room.session).unwrap();
    let drafts = Drafts::over(&room.session).made(&seed, folder);
    let mut book = ledger(&room);
    drafts.marked(&mut book);
    let gate = drafts.gate(&book);

    let made = skill_made(&mut room.session, "pdf", "Reads PDF files.", GLOBAL, false)
        .unwrap()
        .id;

    let drafted = weighed(&gate, &made);
    assert_eq!(drafted, real_gate(&room));
    assert_eq!(drafted.0[&made], Seen::Admitted);
}

#[test]
fn drafts_weigh_every_file_as_the_gate_does_once_the_skill_is_really_moved() {
    let (mut room, one, two) = skill_of_two_files();
    let drafts = drafted_gate(&room, &moving_drafts(&room.session, &one, "claude"), UNMADE);

    whom_changed(&mut room.session, &one, "claude").unwrap();

    assert_eq!(drafts, real_gate(&room));
    for file in [one, two] {
        assert_eq!(drafts.0[&file], Seen::Admitted);
        assert!(drafts.1[&file].contains("claude"), "{}", drafts.1[&file]);
    }
}

#[test]
fn drafts_do_not_admit_a_moved_skill_that_waits_here_from_another_computer() {
    let mut room = room();
    room.bring(&[]);
    let file = from_another_computer_for(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    round(&room);
    assert_eq!(real_gate(&room).0[&file], Seen::WaitingHere);

    let drafts = drafted_gate(
        &room,
        &moving_drafts(&room.session, &file, "claude"),
        UNMADE,
    );

    assert_eq!(drafts.0[&file], Seen::WaitingHere);
    assert!(!drafts.1.contains_key(&file), "{:?}", drafts.1);
    waits_marked(&room.session, HERE, &file);
    whom_changed(&mut room.session, &file, "claude").unwrap();
    assert_eq!(drafts, real_gate(&room));
}
