use std::path::Path;

use tisty_core::agents::{self, Kind, Ledger};

use crate::answers::agents_readers::{reader_let, readers_said, theirs_chosen};
use crate::answers::agents_sync::round_here;
use crate::answers::agents_sync::tests::{HERE, Room, doc_here, put, room};
use crate::answers::agents_sync::turned;
use crate::making_links::link;

const KIRO: &str = ".kiro/skills/x";
const CLAUDE: &str = ".claude/skills/x";

fn kiro_room() -> Room {
    let mut room = room();
    std::fs::create_dir_all(room.home.join(".kiro")).unwrap();
    room.bring(&[]);
    room
}

fn the_persons_skill(room: &mut Room) {
    doc_here(room, "global", Kind::Skill, "x/SKILL.md", "Body.\n");
    doc_here(room, "global", Kind::Skill, "x/scripts/a.py", "print(1)\n");
}

fn by_hand(room: &Room) {
    put(Path::new(&room.at(".kiro/skills/x/SKILL.md")), "By hand.\n");
    put(
        Path::new(&room.at(".kiro/skills/x/extra.sh")),
        "echo hand\n",
    );
}

fn said_of(room: &Room, id: &str) -> Option<&'static str> {
    readers_said(&room.session, &room.homes, HERE)
        .into_iter()
        .find(|one| one.id == id)
        .map(|one| one.said)
}

fn exists(room: &Room, name: &str) -> bool {
    Path::new(&room.at(name)).exists()
}

fn round(room: &mut Room) {
    round_here(&mut room.session, &room.homes, HERE).unwrap();
}

#[test]
fn nothing_is_asked_without_the_computers_yes_or_without_a_skill_of_the_person() {
    let mut room = room();
    std::fs::create_dir_all(room.home.join(".kiro")).unwrap();
    assert!(readers_said(&room.session, &room.homes, HERE).is_empty());

    room.bring(&[]);
    assert!(readers_said(&room.session, &room.homes, HERE).is_empty());

    doc_here(&mut room, "claude", Kind::Rule, "rules/a.md", "A.\n");
    assert!(readers_said(&room.session, &room.homes, HERE).is_empty());

    the_persons_skill(&mut room);
    assert_eq!(said_of(&room, "kiro"), Some("unasked"));

    let other = "another-computer";
    assert!(readers_said(&room.session, &room.homes, other).is_empty());
}

#[test]
fn only_the_dedicated_readers_found_are_listed_with_their_name_and_folder() {
    let mut room = room();
    for folder in [".kiro", ".cline", ".gemini/antigravity", ".config/opencode"] {
        std::fs::create_dir_all(room.home.join(folder)).unwrap();
    }
    room.bring(&[]);
    the_persons_skill(&mut room);

    let all = readers_said(&room.session, &room.homes, HERE);
    let mut ids: Vec<&str> = all.iter().map(|one| one.id.as_str()).collect();
    ids.sort();
    assert_eq!(ids, ["antigravity", "cline", "kiro"]);
    let kiro = all.iter().find(|one| one.id == "kiro").unwrap();
    assert_eq!(kiro.named, "Kiro");
    assert!(
        kiro.folder.replace('\\', "/").ends_with(".kiro/skills"),
        "{kiro:?}"
    );
    assert!(
        all.iter()
            .all(|one| one.said == "unasked" && one.clashes.is_empty())
    );
}

#[test]
fn yes_writes_the_persons_skill_into_the_readers_folder_and_not_now_leaves_it_out() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    round(&mut room);
    assert!(!exists(&room, ".kiro/skills"));
    assert!(exists(&room, CLAUDE));

    let said = reader_let(&room.session, &room.homes, HERE, "kiro", false).unwrap();
    assert_eq!(said[0].said, "notNow");
    assert!(!exists(&room, ".kiro/skills"));
    round(&mut room);
    assert!(!exists(&room, ".kiro/skills"));

    let said = reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    assert_eq!(said[0].said, "yes");
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
    assert_eq!(room.read(".kiro/skills/x/scripts/a.py"), "print(1)\n");
    assert_eq!(room.read(".claude/skills/x/SKILL.md"), "Body.\n");
}

#[test]
fn a_reader_that_is_not_dedicated_cannot_be_let() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    for id in ["claude", "codex", "opencode", "nobody", ""] {
        assert!(
            reader_let(&room.session, &room.homes, HERE, id, true).is_err(),
            "{id}"
        );
    }
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    assert!(ledger.readers().is_empty());
    assert_eq!(ledger.reader_said("claude"), None);
    round(&mut room);
    assert!(!exists(&room, ".kiro/skills"));
}

#[test]
fn tistys_own_skill_reaches_the_reader_without_the_persons_yes() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    let shipped = vec![agents::Bundled {
        skill: "tisty-idea".into(),
        name: "tisty-idea/SKILL.md".into(),
        body: agents::doc_of(
            "global",
            Kind::Skill,
            "tisty-idea/SKILL.md",
            b"Tisty.
",
        )
        .unwrap(),
    }];
    crate::answers::tisty_skills::taken_from(&room.session, &room.homes, HERE, true, &shipped)
        .unwrap();
    round(&mut room);

    assert!(exists(&room, ".kiro/skills/tisty-idea/SKILL.md"));
    assert!(!exists(&room, KIRO));
}

#[test]
fn a_paused_reader_gets_nothing_until_it_is_resumed() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    turned(&room.session, &room.homes, HERE, Some("kiro"), false).unwrap();
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    round(&mut room);
    assert!(!exists(&room, KIRO));
    assert!(exists(&room, CLAUDE));

    turned(&room.session, &room.homes, HERE, Some("kiro"), true).unwrap();
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
}

#[test]
fn a_hand_made_skill_holds_every_file_of_the_persons_and_stays_untouched() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    by_hand(&room);

    let said = reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    round(&mut room);

    assert_eq!(said[0].clashes, ["x"]);
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "By hand.\n");
    assert_eq!(room.read(".kiro/skills/x/extra.sh"), "echo hand\n");
    assert!(!exists(&room, ".kiro/skills/x/scripts/a.py"));
    assert_eq!(room.read(".claude/skills/x/SKILL.md"), "Body.\n");
    assert_eq!(room.read(".claude/skills/x/scripts/a.py"), "print(1)\n");
    assert_eq!(room.kept(".kiro/skills/x/SKILL.md"), 0);
}

#[test]
fn keeping_theirs_marks_it_and_writes_nothing_and_the_clash_goes() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    by_hand(&room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");

    theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), true).unwrap();
    round(&mut room);

    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "By hand.\n");
    assert!(!exists(&room, ".kiro/skills/x/scripts/a.py"));
    assert_eq!(room.read(".kiro/skills/x/extra.sh"), "echo hand\n");
    let said = readers_said(&room.session, &room.homes, HERE);
    assert!(said[0].clashes.is_empty(), "{said:?}");
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    let folder = room.home.join(".kiro/skills/x");
    assert_eq!(ledger.kept_theirs(&folder), Some(true));
}

#[test]
fn writing_the_persons_over_theirs_leaves_exactly_the_persons_files_with_a_backup() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    by_hand(&room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");

    theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), false).unwrap();

    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
    assert_eq!(room.read(".kiro/skills/x/scripts/a.py"), "print(1)\n");
    assert!(!exists(&room, ".kiro/skills/x/extra.sh"));
    let data = room.session.paths.data();
    assert!(!agents::kept(data, Path::new(&at)).is_empty());
    let extra = room.at(".kiro/skills/x/extra.sh");
    assert!(!agents::kept(data, Path::new(&extra)).is_empty());
    assert!(
        readers_said(&room.session, &room.homes, HERE)[0]
            .clashes
            .is_empty()
    );

    round(&mut room);
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
    assert!(!exists(&room, ".kiro/skills/x/extra.sh"));
}

#[test]
fn writing_over_after_keeping_changes_the_mind_and_overwrites() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    by_hand(&room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");

    theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), true).unwrap();
    theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), false).unwrap();

    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
    assert!(!exists(&room, ".kiro/skills/x/extra.sh"));
}

#[test]
fn a_paused_reader_refuses_to_be_written_over_and_nothing_is_touched() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    by_hand(&room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    turned(&room.session, &room.homes, HERE, Some("kiro"), false).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");

    let refused = theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), false);

    assert!(refused.is_err());
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "By hand.\n");
    assert_eq!(room.read(".kiro/skills/x/extra.sh"), "echo hand\n");
    assert!(!exists(&room, ".kiro/skills/x/scripts/a.py"));
    assert_eq!(room.kept(".kiro/skills/x/SKILL.md"), 0);
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    assert_eq!(ledger.kept_theirs(&room.home.join(".kiro/skills/x")), None);
}

#[test]
fn a_choice_over_a_file_that_is_not_a_clash_is_refused() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let ours = room.at(".kiro/skills/x/SKILL.md");
    let elsewhere = room.at(".claude/skills/x/SKILL.md");
    for at in [ours, elsewhere, room.at(".kiro/skills/none/SKILL.md")] {
        assert!(theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), false).is_err());
        assert!(theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), true).is_err());
    }
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
}

#[test]
fn an_empty_folder_of_the_reader_is_no_clash_and_the_persons_skill_is_written() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    std::fs::create_dir_all(room.home.join(".kiro/skills/x")).unwrap();

    let said = reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();

    assert!(said[0].clashes.is_empty());
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
}

#[test]
fn a_folder_tisty_already_wrote_is_no_clash_when_the_person_adds_a_file_there() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    put(Path::new(&room.at(".kiro/skills/x/notes.md")), "mine\n");

    let said = readers_said(&room.session, &room.homes, HERE);
    assert!(said[0].clashes.is_empty(), "{said:?}");
    round(&mut room);
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
    assert_eq!(room.read(".kiro/skills/x/notes.md"), "mine\n");
}

#[test]
fn a_kept_folder_the_person_deletes_receives_the_skill_and_is_not_held_the_next_round() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    by_hand(&room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");
    theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), true).unwrap();
    round(&mut room);
    assert!(!exists(&room, ".kiro/skills/x/scripts/a.py"));

    std::fs::remove_dir_all(room.home.join(".kiro/skills/x")).unwrap();
    round(&mut room);
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
    assert_eq!(room.read(".kiro/skills/x/scripts/a.py"), "print(1)\n");

    round(&mut room);
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "Body.\n");
    let said = readers_said(&room.session, &room.homes, HERE);
    assert!(said[0].clashes.is_empty(), "{said:?}");
}

#[test]
fn antigravity_beside_gemini_receives_the_persons_skill_in_its_own_folder() {
    let mut room = room();
    std::fs::create_dir_all(room.home.join(".gemini/antigravity")).unwrap();
    room.bring(&[]);
    the_persons_skill(&mut room);
    std::fs::remove_dir_all(room.home.join(".gemini/antigravity/skills")).ok();

    reader_let(&room.session, &room.homes, HERE, "antigravity", true).unwrap();

    assert_eq!(
        room.read(".gemini/antigravity/skills/x/SKILL.md"),
        "Body.\n"
    );
    assert!(exists(&room, ".agents/skills/x/SKILL.md"));
    assert!(!exists(&room, ".gemini/skills"));
}

fn rival_skill(room: &mut Room) {
    use crate::answers::agents_homes::tests::{me, mine_in, my_folder};
    doc_here(
        room,
        "global",
        Kind::Skill,
        "x/SKILL.md",
        "Body A.
",
    );
    let plain = agents::doc_of(
        "global",
        Kind::Skill,
        "x/SKILL.md",
        b"Body B.
",
    )
    .unwrap();
    let body = agents::meant_for(&plain, Some(&me(room))).unwrap();
    let folder = my_folder(room);
    mine_in(room, folder, &body);
}

fn untouched_by_hand(room: &Room) {
    assert_eq!(room.read(".kiro/skills/x/SKILL.md"), "By hand.\n");
    assert_eq!(room.read(".kiro/skills/x/extra.sh"), "echo hand\n");
    assert!(!exists(room, ".kiro/skills/x/scripts/a.py"));
    assert_eq!(room.kept(".kiro/skills/x/SKILL.md"), 0);
    assert_eq!(room.kept(".kiro/skills/x/extra.sh"), 0);
}

#[test]
fn writing_over_is_refused_while_a_second_document_holds_the_same_skill_and_nothing_is_marked() {
    let mut room = kiro_room();
    rival_skill(&mut room);
    by_hand(&room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");
    let folder = room.home.join(".kiro/skills/x");

    let refused = theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), false);

    assert_eq!(refused.unwrap_err().code, "agentHeld");
    untouched_by_hand(&room);
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    assert_eq!(ledger.kept_theirs(&folder), None);
    round(&mut room);
    untouched_by_hand(&room);
    let said = readers_said(&room.session, &room.homes, HERE);
    assert_eq!(said[0].clashes, ["x"]);
}

#[test]
fn keeping_theirs_is_still_allowed_while_a_second_document_holds_the_same_skill() {
    let mut room = kiro_room();
    rival_skill(&mut room);
    by_hand(&room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");

    theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), true).unwrap();

    let ledger = Ledger::open(room.session.paths.data(), HERE);
    assert_eq!(
        ledger.kept_theirs(&room.home.join(".kiro/skills/x")),
        Some(true)
    );
    untouched_by_hand(&room);
}

#[test]
fn writing_over_is_refused_when_the_folder_holds_a_link_and_nothing_is_touched() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    by_hand(&room);
    let outside = room.home.join("elsewhere");
    put(&outside.join("keep.txt"), "not ours\n");
    if !link(&outside, Path::new(&room.at(".kiro/skills/x/linked"))) {
        return;
    }
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");

    let refused = theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), false);

    assert_eq!(refused.unwrap_err().code, "agentLinked");
    untouched_by_hand(&room);
    assert_eq!(
        std::fs::read_to_string(outside.join("keep.txt")).unwrap(),
        "not ours\n"
    );
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    assert_eq!(ledger.kept_theirs(&room.home.join(".kiro/skills/x")), None);
}

#[test]
fn writing_over_theirs_is_refused_while_agents_is_gone_and_leaves_their_files() {
    let mut room = kiro_room();
    the_persons_skill(&mut room);
    by_hand(&room);
    reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    let at = room.at(".kiro/skills/x/SKILL.md");
    let gone = room
        .session
        .paths
        .plugins()
        .join(tisty_plugin::record::REMOVED);
    std::fs::create_dir_all(&gone).unwrap();
    std::fs::write(gone.join(crate::plugin_native::AGENTS), b"").unwrap();

    let refused = theirs_chosen(&room.session, &room.homes, HERE, Path::new(&at), false);

    if crate::plugin_native::plugins_run_here() {
        assert_eq!(refused.unwrap_err().code, "pluginWentAgents");
        untouched_by_hand(&room);
    }
}
