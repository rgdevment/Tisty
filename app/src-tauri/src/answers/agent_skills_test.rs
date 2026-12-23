use std::path::Path;

use tisty_core::agents::{self, Card, Kind};

use crate::Session;
use crate::answers::agent_rewrite::approved;
use crate::answers::agent_skills::{
    PlanRow, Was, name_fits, plan, short_of_claude, skill_made, whole, whom_changed,
};
use crate::answers::agents_sync::tests::{HERE, Room, doc_here, loose, put, room};
use crate::answers::agents_sync::{bodies, rewritten, round_here};
use crate::wiring::agents::{GLOBAL_FOLDER, Homes, Readers};

fn shown(path: &str) -> String {
    path.split('/')
        .fold(Path::new("~").to_path_buf(), |at, step| at.join(step))
        .to_string_lossy()
        .into_owned()
}

fn changes(rows: &[PlanRow]) -> Vec<(String, &'static str)> {
    let mut all: Vec<(String, &'static str)> = rows
        .iter()
        .map(|one| (one.folder.clone(), one.change))
        .collect();
    all.sort();
    all
}

fn opened() -> Room {
    let mut room = room();
    room.bring(&[]);
    room
}

fn body_of(session: &Session, file: &str) -> String {
    bodies(session)
        .into_iter()
        .find(|(one, _)| one == file)
        .unwrap()
        .1
}

fn card_of(session: &Session, file: &str) -> Card {
    Card::of(&body_of(session, file)).unwrap()
}

fn skill_of(session: &Session, file: &str) -> String {
    String::from_utf8(agents::rendered(&body_of(session, file)).unwrap()).unwrap()
}

fn folder_name_of(session: &Session, file: &str) -> String {
    let doc = session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .unwrap();
    session.state.folders[&doc.folder.unwrap()].name.clone()
}

#[test]
fn a_name_fits_with_lowercase_digits_and_inner_hyphens_up_to_64() {
    for name in ["a", "x", "pdf-forms", "a1", "1", "a-b-c", &"a".repeat(64)] {
        assert!(name_fits(name), "{name}");
    }
    for name in [
        "",
        "-a",
        "a-",
        "-",
        "A",
        "aB",
        "a b",
        "a_b",
        "a/b",
        "a.b",
        "ñ",
        &"a".repeat(65),
    ] {
        assert!(!name_fits(name), "{name}");
    }
}

#[test]
fn from_the_shared_folder_to_everyone_adds_claude_and_keeps_the_shared_copy() {
    let room = opened();
    let rows = plan(&room.homes, &Readers::new(), "x", Some("codex"), "global");
    let added = rows.iter().find(|one| one.change == "+").unwrap();
    assert_eq!(added.folder, shown(".claude/skills/x"));
    assert!(
        added.readers.iter().any(|one| one.contains("Claude")),
        "{rows:?}"
    );
    let kept = rows.iter().find(|one| one.change == "=").unwrap();
    assert_eq!(kept.folder, shown(".agents/skills/x"));
    assert!(rows.iter().all(|one| one.change != "-"), "{rows:?}");
    assert!(
        rows.iter().all(|one| one.folder.starts_with('~')),
        "{rows:?}"
    );
}

#[test]
fn from_everyone_to_claude_alone_drops_the_shared_copy() {
    let room = opened();
    let rows = plan(&room.homes, &Readers::new(), "x", Some("global"), "claude");
    assert_eq!(
        changes(&rows),
        [
            (shown(".agents/skills/x"), "-"),
            (shown(".claude/skills/x"), "="),
        ]
    );
}

#[test]
fn from_nothing_every_landing_is_new_and_the_same_level_keeps_all() {
    let room = opened();
    let rows = plan(&room.homes, &Readers::new(), "x", None, "global");
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|one| one.change == "+"), "{rows:?}");
    let same = plan(&room.homes, &Readers::new(), "x", Some("global"), "global");
    assert!(same.iter().all(|one| one.change == "="), "{same:?}");
}

#[test]
fn a_skill_made_for_everyone_goes_to_global_with_its_name_and_description() {
    let mut room = opened();
    let made = skill_made(
        &mut room.session,
        "pdf-forms",
        "Fills forms",
        "global",
        false,
    )
    .unwrap();
    let card = card_of(&room.session, &made.id);
    assert_eq!(card.level, "global");
    assert_eq!(card.kind, Kind::Skill);
    assert_eq!(card.name, "pdf-forms/SKILL.md");
    assert!(card.computer.is_none());
    assert_eq!(folder_name_of(&room.session, &made.id), GLOBAL_FOLDER);
    let skill = skill_of(&room.session, &made.id);
    assert!(skill.contains("name: pdf-forms\n"), "{skill}");
    assert!(skill.contains("description: Fills forms\n"), "{skill}");
}

#[test]
fn a_skill_made_for_this_computer_sits_in_its_folder_with_the_mark() {
    let mut room = opened();
    let made = skill_made(&mut room.session, "mine", "Only here", "claude", true).unwrap();
    let card = card_of(&room.session, &made.id);
    assert_eq!(card.level, "claude");
    assert_eq!(card.computer.as_ref(), Some(room.session.store.device()));
    let doc = room
        .session
        .state
        .docs
        .values()
        .find(|one| one.file == made.id)
        .unwrap();
    let folder = &room.session.state.folders[&doc.folder.unwrap()];
    assert_ne!(folder.name, GLOBAL_FOLDER);
    let own = &room.session.state.folders[&folder.parent.unwrap()];
    assert_eq!(own.computer.as_ref(), Some(room.session.store.device()));
}

#[test]
fn only_global_claude_or_the_shared_folder_are_accepted_and_the_name_must_fit() {
    let mut room = opened();
    for level in ["gemini", "copilot", "", "Global"] {
        let refused = skill_made(&mut room.session, "x", "d", level, false).unwrap_err();
        assert_eq!(refused.code, "agentSkillName", "{level}");
    }
    for name in ["", "X", "-x", "a b", &"a".repeat(65)] {
        let refused = skill_made(&mut room.session, name, "d", "global", false).unwrap_err();
        assert_eq!(refused.code, "agentSkillName", "{name}");
    }
    assert!(skill_made(&mut room.session, "x", "d", "codex", false).is_ok());
    assert!(skill_made(&mut room.session, "y", "d", "claude", false).is_ok());
}

#[test]
fn a_name_already_taken_in_the_same_scope_is_refused_whatever_its_case_or_level() {
    let mut room = opened();
    doc_here(
        &mut room,
        "codex",
        Kind::Skill,
        "Taken/SKILL.md",
        "---\nname: Taken\n---\n",
    );
    let again = skill_made(&mut room.session, "taken", "d", "global", false).unwrap_err();
    assert_eq!(again.code, "agentSkillTaken");
    skill_made(&mut room.session, "free", "d", "global", false).unwrap();
    let twice = skill_made(&mut room.session, "free", "d", "claude", false).unwrap_err();
    assert_eq!(twice.code, "agentSkillTaken");
}

#[test]
fn a_name_taken_for_everyone_is_still_free_for_this_computer() {
    let mut room = opened();
    skill_made(&mut room.session, "both", "d", "global", false).unwrap();
    skill_made(&mut room.session, "both", "d", "global", true).unwrap();
    let again = skill_made(&mut room.session, "both", "d", "claude", true).unwrap_err();
    assert_eq!(again.code, "agentSkillTaken");
}

#[test]
fn a_skill_made_with_a_blank_description_is_refused() {
    let mut room = opened();
    for about in ["", "   ", "\n\t "] {
        let refused = skill_made(&mut room.session, "blank", about, "global", false).unwrap_err();
        assert_eq!(refused.code, "agentSkillAbout", "{about:?}");
    }
    assert!(skill_made(&mut room.session, "blank", "d", "global", false).is_ok());
}

fn description_of(about: &str) -> String {
    let mut room = opened();
    let made = skill_made(&mut room.session, "d", about, "global", false).unwrap();
    skill_of(&room.session, &made.id)
        .lines()
        .find_map(|line| line.strip_prefix("description: "))
        .unwrap()
        .to_string()
}

#[test]
fn a_description_with_special_characters_goes_in_single_quotes_with_doubled_ones() {
    assert_eq!(description_of("Plain words"), "Plain words");
    assert_eq!(description_of("Árbol de pasos"), "Árbol de pasos");
    assert_eq!(description_of("Use when: forms"), "'Use when: forms'");
    assert_eq!(description_of("About #1"), "'About #1'");
    assert_eq!(description_of("It's \"it\""), "'It''s \"it\"'");
    assert_eq!(description_of(r"a\b"), r"'a\b'");
    assert_eq!(description_of("- list"), "'- list'");
    assert_eq!(
        description_of(
            "two
lines  here"
        ),
        "two lines here"
    );
}

#[test]
fn a_description_that_yaml_would_read_as_another_type_is_quoted() {
    for about in [
        "yes",
        "No",
        "null",
        "~",
        "123",
        "1.5",
        "0x1F",
        ".inf",
        "2026-11-30",
    ] {
        assert_eq!(description_of(about), format!("'{about}'"), "{about}");
    }
    assert_eq!(description_of("it's done"), "'it''s done'");
    assert_eq!(description_of("say \"hi\""), "'say \"hi\"'");
    assert_eq!(description_of(r"back\slash"), r"'back\slash'");
    assert_eq!(description_of("Yes please"), "Yes please");
    assert_eq!(
        description_of("Fills forms and checks them"),
        "Fills forms and checks them"
    );
}

fn name_line_of(name: &str) -> String {
    let mut room = opened();
    let made = skill_made(&mut room.session, name, "d", "global", false).unwrap();
    skill_of(&room.session, &made.id)
        .lines()
        .find_map(|line| line.strip_prefix("name: "))
        .unwrap()
        .to_string()
}

#[test]
fn a_name_yaml_would_read_as_another_type_is_written_quoted() {
    assert_eq!(name_line_of("yes"), "'yes'");
    assert_eq!(name_line_of("null"), "'null'");
    assert_eq!(name_line_of("123"), "'123'");
    assert_eq!(name_line_of("review"), "review");
}

#[test]
fn what_is_written_quoted_is_read_back_exactly() {
    for about in ["it's done", "say \"hi\"", r"back\slash"] {
        let mut room = opened();
        let made = skill_made(&mut room.session, "yes", about, "global", false).unwrap();
        let body = body_of(&room.session, &made.id);
        assert_eq!(agents::own_front(&body).about.as_deref(), Some(about));
        assert_eq!(agents::shown(&body).unwrap().label, "yes");
    }
}

fn claude_x_and_global_x() -> (Room, String, String) {
    let mut room = opened();
    let claude = doc_here(
        &mut room,
        "claude",
        Kind::Skill,
        "x/SKILL.md",
        "Mine.
",
    );
    let global = doc_here(
        &mut room,
        "global",
        Kind::Skill,
        "x/SKILL.md",
        "All.
",
    );
    (room, claude, global)
}

#[test]
fn a_skill_for_everyone_cannot_become_claudes_when_claude_has_one_of_that_name() {
    let (mut room, claude, global) = claude_x_and_global_x();
    let before = bodies(&room.session);
    let refused = whom_changed(&mut room.session, &global, "claude").unwrap_err();
    assert_eq!(refused.code, "agentSkillTaken");
    assert_eq!(bodies(&room.session), before);
    assert_eq!(card_of(&room.session, &claude).level, "claude");
    assert_eq!(card_of(&room.session, &global).level, "global");
}

#[test]
fn a_shared_skill_cannot_become_everyones_when_claude_has_one_of_that_name() {
    let mut room = opened();
    let shared = doc_here(
        &mut room,
        "codex",
        Kind::Skill,
        "x/SKILL.md",
        "Shared.
",
    );
    let claude = doc_here(
        &mut room,
        "claude",
        Kind::Skill,
        "X/SKILL.md",
        "Mine.
",
    );
    let before = bodies(&room.session);
    let refused = whom_changed(&mut room.session, &shared, "global").unwrap_err();
    assert_eq!(refused.code, "agentSkillTaken");
    assert_eq!(bodies(&room.session), before);
    assert_eq!(card_of(&room.session, &claude).level, "claude");
}

#[test]
fn a_skill_for_everyone_can_become_shared_when_only_claude_has_one_of_that_name() {
    let (mut room, claude, global) = claude_x_and_global_x();
    whom_changed(&mut room.session, &global, "codex").unwrap();
    assert_eq!(card_of(&room.session, &global).level, "codex");
    assert_eq!(card_of(&room.session, &claude).level, "claude");
}

#[test]
fn a_claude_skill_cannot_become_shared_when_the_shared_folder_has_one_of_that_name() {
    let mut room = opened();
    let claude = doc_here(
        &mut room,
        "claude",
        Kind::Skill,
        "x/SKILL.md",
        "Mine.
",
    );
    let codex = doc_here(
        &mut room,
        "codex",
        Kind::Skill,
        "x/SKILL.md",
        "Shared.
",
    );
    let before = bodies(&room.session);
    let refused = whom_changed(&mut room.session, &claude, "dsh").unwrap_err();
    assert_eq!(refused.code, "agentSkillTaken");
    assert_eq!(bodies(&room.session), before);
    assert_eq!(card_of(&room.session, &codex).level, "codex");
}

#[test]
fn a_skill_of_the_same_name_for_another_scope_does_not_block_the_change() {
    let mut room = opened();
    let here = skill_made(&mut room.session, "x", "d", "claude", true).unwrap();
    let global = doc_here(
        &mut room,
        "global",
        Kind::Skill,
        "x/SKILL.md",
        "All.
",
    );
    whom_changed(&mut room.session, &global, "claude").unwrap();
    assert_eq!(card_of(&room.session, &global).level, "claude");
    assert_eq!(card_of(&room.session, &here.id).level, "claude");
}

#[test]
fn the_round_after_making_a_skill_writes_it_for_claude() {
    let mut room = opened();
    skill_made(
        &mut room.session,
        "pdf-forms",
        "Fills forms: all",
        "global",
        false,
    )
    .unwrap();
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    let written = room.read(".claude/skills/pdf-forms/SKILL.md");
    assert!(written.contains("name: pdf-forms"), "{written}");
    assert!(
        written.contains("description: 'Fills forms: all'"),
        "{written}"
    );
    assert!(Path::new(&room.at(".agents/skills/pdf-forms/SKILL.md")).exists());
}

#[test]
fn a_skill_made_for_claude_alone_is_not_written_to_the_shared_folder() {
    let mut room = opened();
    skill_made(&mut room.session, "solo", "d", "claude", false).unwrap();
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    assert!(Path::new(&room.at(".claude/skills/solo/SKILL.md")).exists());
    assert!(!Path::new(&room.at(".agents/skills/solo/SKILL.md")).exists());
}

fn two_shared_files(room: &mut Room, name: &str) -> (String, String) {
    let one = doc_here(
        room,
        "codex",
        Kind::Skill,
        &format!("{name}/SKILL.md"),
        "Body.\n",
    );
    let two = doc_here(
        room,
        "codex",
        Kind::Skill,
        &format!("{name}/scripts/a.py"),
        "print(1)\n",
    );
    (one, two)
}

#[test]
fn a_skill_of_two_shared_files_goes_whole_to_everyone() {
    let mut room = opened();
    let (one, two) = two_shared_files(&mut room, "x");
    let other = doc_here(&mut room, "codex", Kind::Skill, "y/SKILL.md", "Other.\n");
    whom_changed(&mut room.session, &one, "global").unwrap();
    assert_eq!(card_of(&room.session, &one).level, "global");
    assert_eq!(card_of(&room.session, &two).level, "global");
    assert_eq!(card_of(&room.session, &other).level, "codex");
}

#[test]
fn a_twin_of_the_shared_folder_counts_as_the_same_skill() {
    let mut room = opened();
    let codex = doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    let dsh = doc_here(&mut room, "dsh", Kind::Skill, "x/SKILL.md", "Body.\n");
    whom_changed(&mut room.session, &dsh, "claude").unwrap();
    assert_eq!(card_of(&room.session, &codex).level, "claude");
    assert_eq!(card_of(&room.session, &dsh).level, "claude");
}

#[test]
fn the_same_level_changes_nothing_and_an_unknown_level_or_file_is_refused() {
    let mut room = opened();
    let (one, _) = two_shared_files(&mut room, "x");
    let before = bodies(&room.session);
    whom_changed(&mut room.session, &one, "codex").unwrap();
    whom_changed(&mut room.session, &one, "dsh").unwrap();
    assert_eq!(bodies(&room.session), before);
    let refused = whom_changed(&mut room.session, &one, "gemini").unwrap_err();
    assert_eq!(refused.code, "agentSkillName");
    let none = whom_changed(&mut room.session, "nope", "global").unwrap_err();
    assert_eq!(none.code, "agentNoCard");
    let rule = doc_here(&mut room, "claude", Kind::Rule, "a.md", "A.\n");
    let not_skill = whom_changed(&mut room.session, &rule, "global").unwrap_err();
    assert_eq!(not_skill.code, "agentNoCard");
}

#[test]
fn a_skill_of_this_computer_moves_to_the_folder_of_its_new_level() {
    let mut room = opened();
    let made = skill_made(&mut room.session, "mine", "d", "claude", true).unwrap();
    let before = folder_name_of(&room.session, &made.id);
    whom_changed(&mut room.session, &made.id, "global").unwrap();
    let after = folder_name_of(&room.session, &made.id);
    assert_ne!(before, after);
    assert_eq!(after, GLOBAL_FOLDER);
    let card = card_of(&room.session, &made.id);
    assert_eq!(card.level, "global");
    assert_eq!(card.computer.as_ref(), Some(room.session.store.device()));
}

#[test]
fn a_skill_for_everyone_stays_in_its_folder_when_its_level_changes() {
    let mut room = opened();
    let made = skill_made(&mut room.session, "all", "d", "global", false).unwrap();
    let before = folder_name_of(&room.session, &made.id);
    whom_changed(&mut room.session, &made.id, "claude").unwrap();
    assert_eq!(folder_name_of(&room.session, &made.id), before);
    assert_eq!(card_of(&room.session, &made.id).level, "claude");
}

#[test]
fn the_round_after_a_change_writes_the_new_copy_and_leaves_the_old_one_loose() {
    let mut room = opened();
    let (one, _) = two_shared_files(&mut room, "x");
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    assert!(Path::new(&room.at(".agents/skills/x/SKILL.md")).exists());
    assert!(!Path::new(&room.at(".claude/skills/x/SKILL.md")).exists());
    whom_changed(&mut room.session, &one, "claude").unwrap();
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    assert!(Path::new(&room.at(".claude/skills/x/SKILL.md")).exists());
    assert!(Path::new(&room.at(".agents/skills/x/SKILL.md")).exists());
    let old = room.at(".agents/skills/x/SKILL.md");
    assert!(loose(&room).contains(&old), "{:?}", loose(&room));
}

fn bare_homes() -> (tempfile::TempDir, Homes) {
    let tmp = tempfile::tempdir().unwrap();
    put(&tmp.path().join(".codex/AGENTS.md"), "x\n");
    let homes = Homes::with(tmp.path(), &[]);
    (tmp, homes)
}

#[test]
fn nothing_is_short_without_claude_code_on_the_computer() {
    let mut room = opened();
    doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    let (_tmp, homes) = bare_homes();
    assert!(short_of_claude(&room.session, &homes).is_empty());
}

#[test]
fn the_shared_skills_claude_does_not_have_are_short_one_per_name() {
    let mut room = opened();
    let one = doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    doc_here(
        &mut room,
        "codex",
        Kind::Skill,
        "x/scripts/a.py",
        "print(1)\n",
    );
    let twin = doc_here(&mut room, "dsh", Kind::Skill, "x/SKILL.md", "Body.\n");
    let two = doc_here(&mut room, "dsh", Kind::Skill, "w/SKILL.md", "Body.\n");
    doc_here(&mut room, "claude", Kind::Skill, "own/SKILL.md", "Own.\n");
    let short = short_of_claude(&room.session, &room.homes);
    let mut names: Vec<&str> = short.iter().map(|one| one.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["w", "x"]);
    let x = short.iter().find(|one| one.name == "x").unwrap();
    assert!(x.file == one || x.file == twin, "{x:?}");
    assert_eq!(card_of(&room.session, &x.file).name, "x/SKILL.md");
    let w = short.iter().find(|one| one.name == "w").unwrap();
    assert_eq!(w.file, two);
    assert!(!x.readers.is_empty());
}

#[test]
fn a_skill_with_one_of_claudes_own_by_the_same_name_is_not_short() {
    let mut room = opened();
    doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    doc_here(&mut room, "claude", Kind::Skill, "X/SKILL.md", "Own.\n");
    assert!(short_of_claude(&room.session, &room.homes).is_empty());
}

#[test]
fn skills_for_everyone_or_for_one_computer_are_never_short() {
    let mut room = opened();
    doc_here(&mut room, "global", Kind::Skill, "g/SKILL.md", "Body.\n");
    let mine = skill_made(&mut room.session, "m", "d", "codex", true).unwrap();
    assert_eq!(card_of(&room.session, &mine.id).level, "codex");
    assert!(short_of_claude(&room.session, &room.homes).is_empty());
}

fn three_shared_files(room: &mut Room) -> Vec<(String, String)> {
    let (one, two) = two_shared_files(room, "x");
    let three = doc_here(room, "codex", Kind::Skill, "x/notes.md", "Notes.\n");
    let files = [one, two, three];
    bodies(&room.session)
        .into_iter()
        .filter(|(file, _)| files.contains(file))
        .collect()
}

fn as_they_were(room: &Room, docs: &[(String, String)]) -> Vec<Was> {
    docs.iter()
        .map(|one| {
            let now = agents::leveled(&one.1, "global").unwrap();
            Was::of(&room.session, one, &now)
        })
        .collect()
}

fn agreed_of(room: &Room) -> Vec<(String, Option<String>)> {
    let docs = room.session.state.docs.values();
    let mut all: Vec<_> = docs
        .map(|one| (one.file.clone(), one.agreed.clone()))
        .collect();
    all.sort();
    all
}

#[test]
fn a_skill_whose_second_file_cannot_be_written_stays_as_it_was_and_the_next_try_works() {
    let mut room = opened();
    let docs = three_shared_files(&mut room);
    assert_eq!(docs.len(), 3);
    let (before, agreed) = (bodies(&room.session), agreed_of(&room));
    let was = as_they_were(&room, &docs);

    let refused = whole(&mut room.session, &was, |session| {
        let now = agents::leveled(&docs[0].1, "global").unwrap();
        rewritten(session, &docs[0].0, &now)?;
        Err(crate::Refusal::of("cannotWrite"))
    })
    .unwrap_err();

    assert_eq!(refused.code, "cannotWrite");
    assert_eq!(bodies(&room.session), before);
    assert_eq!(agreed_of(&room), agreed);

    whom_changed(&mut room.session, &docs[1].0, "global").unwrap();
    for (file, _) in &docs {
        assert_eq!(card_of(&room.session, file).level, "global");
    }
}

#[test]
fn a_file_of_a_skill_that_was_not_approved_goes_back_without_being_approved() {
    let mut room = opened();
    let docs = three_shared_files(&mut room);
    let (file, body) = docs[0].clone();
    let slipped = format!("{body}Slipped in.\n");
    let folder = room.session.paths.docs();
    tisty_core::docs::write(&folder, &file, &slipped).unwrap();
    room.session.retell(&file, &slipped, None);
    assert!(!approved(&room.session, &file, &slipped));
    let was = as_they_were(&room, &[(file.clone(), slipped.clone())]);

    whole(&mut room.session, &was, |session| {
        let now = agents::leveled(&slipped, "global").unwrap();
        rewritten(session, &file, &now)?;
        Err(crate::Refusal::of("cannotWrite"))
    })
    .unwrap_err();

    assert_eq!(tisty_core::docs::read(&folder, &file).unwrap(), slipped);
    assert!(!approved(&room.session, &file, &slipped));
}

#[test]
fn what_someone_else_wrote_while_a_skill_was_moved_is_kept_when_the_move_fails() {
    let mut room = opened();
    let docs = three_shared_files(&mut room);
    let was = as_they_were(&room, &docs);
    let folder = room.session.paths.docs();
    let theirs = format!("{}Written meanwhile.\n", docs[1].1);

    whole(&mut room.session, &was, |session| {
        let now = agents::leveled(&docs[0].1, "global").unwrap();
        rewritten(session, &docs[0].0, &now)?;
        tisty_core::docs::write(&folder, &docs[1].0, &theirs).unwrap();
        Err(crate::Refusal::of("documentMoved"))
    })
    .unwrap_err();

    let read = |file: &str| tisty_core::docs::read(&folder, file).unwrap();
    assert_eq!(read(&docs[0].0), docs[0].1);
    assert_eq!(read(&docs[1].0), theirs);
}
