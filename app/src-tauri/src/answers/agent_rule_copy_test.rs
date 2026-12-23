use tisty_core::DeviceId;
use tisty_core::agents::{self, Card, GLOBAL, Kind, Ledger};

use crate::answers::agent_docs::card_of;
use crate::answers::agent_rule_copy::{CopyPlan, copy_plan, global_rule_made, rule_copied};
use crate::answers::agents_sync::tests::{HERE, Room, doc_here, put, room};
use crate::answers::agents_sync::{bodies, rewritten_by, round_now};

fn rooted() -> Room {
    let mut room = room();
    room.bring(&[".claude/CLAUDE.md"]);
    room
}

fn written(room: &mut Room, name: &str, said: &str) -> String {
    doc_here(room, GLOBAL, Kind::Rule, name, said)
}

fn codex_rule_of(room: &Room, only_here: bool) -> Option<String> {
    let me = DeviceId(room.session.store.device().0.clone());
    bodies(&room.session)
        .into_iter()
        .find(|(_, body)| {
            Card::of(body).is_some_and(|card| {
                card.level == "codex"
                    && card.kind == Kind::Rule
                    && match only_here {
                        true => card.computer.as_ref() == Some(&me),
                        false => card.computer.is_none(),
                    }
            })
        })
        .map(|(file, _)| file)
}

fn codex_rule_for_here(room: &mut Room, said: &str) -> String {
    let file = doc_here(room, "codex", Kind::Rule, "AGENTS.md", said);
    let me = DeviceId(room.session.store.device().0.clone());
    let body = text_of(room, &file);
    let mine = agents::meant_for(&body, Some(&me)).unwrap();
    rewritten_by(&mut room.session, &file, &mine, None).unwrap();
    file
}

fn text_of(room: &Room, file: &str) -> String {
    tisty_core::docs::read(&room.session.paths.docs(), file).unwrap()
}

fn round(room: &Room) {
    let mut ledger = Ledger::open(room.session.paths.data(), HERE);
    round_now(&room.session, &room.homes, &mut ledger);
}

fn refused(said: Result<tisty_core::docs::Doc, crate::Refusal>) -> &'static str {
    said.unwrap_err().code
}

fn copied_to(
    room: &mut Room,
    file: &str,
    to: &str,
) -> Result<tisty_core::docs::Doc, crate::Refusal> {
    let seen = copy_plan(&room.session, &room.homes, file, to)?.adds;
    rule_copied(&mut room.session, &room.homes, file, to, &seen)
}

fn rules_of(room: &Room, level: &str) -> Vec<String> {
    bodies(&room.session)
        .into_iter()
        .filter(|(_, body)| {
            Card::of(body).is_some_and(|card| card.level == level && card.kind == Kind::Rule)
        })
        .map(|(file, _)| file)
        .collect()
}

fn plan_of(room: &Room, file: &str, to: &str) -> CopyPlan {
    copy_plan(&room.session, &room.homes, file, to).unwrap()
}

fn set_codex_rule(room: &mut Room, file: &str, said: &str) {
    let body = agents::doc_of("codex", Kind::Rule, "AGENTS.md", said.as_bytes()).unwrap();
    rewritten_by(&mut room.session, file, &body, None).unwrap();
}

fn names_of(room: &Room) -> Vec<String> {
    let mut all: Vec<String> = bodies(&room.session)
        .iter()
        .filter_map(|(_, body)| Card::of(body))
        .filter(|card| card.level == GLOBAL && card.kind == Kind::Rule)
        .map(|card| card.name)
        .collect();
    all.sort();
    all
}

#[test]
fn the_first_rule_for_all_is_rule_md_and_the_next_ones_are_numbered() {
    let mut room = rooted();
    let first = global_rule_made(&mut room.session, HERE).unwrap();
    let second = global_rule_made(&mut room.session, HERE).unwrap();
    let third = global_rule_made(&mut room.session, HERE).unwrap();
    assert_eq!(names_of(&room), ["rule-2.md", "rule-3.md", "rule.md"]);
    for (made, name) in [
        (first, "rule.md"),
        (second, "rule-2.md"),
        (third, "rule-3.md"),
    ] {
        let card = Card::of(&text_of(&room, &made.id)).unwrap();
        assert_eq!((card.name.as_str(), card.computer), (name, None));
    }
}

#[test]
fn a_rule_for_all_that_cannot_be_applied_here_is_still_made_and_told_as_made() {
    let mut room = rooted();
    let ledger = agents::folder(room.session.paths.data()).join("ledger.json");
    std::fs::remove_file(&ledger).unwrap();
    std::fs::create_dir_all(ledger.join("in-the-way")).unwrap();

    let made = global_rule_made(&mut room.session, HERE).unwrap();

    assert_eq!(names_of(&room), ["rule.md"]);
    assert!(Card::of(&text_of(&room, &made.id)).is_some());
    assert!(!Ledger::open(room.session.paths.data(), HERE).rule_taken(&made.id));
}

#[test]
fn a_rule_for_all_that_is_made_is_applied_here_and_a_round_writes_its_text_in_claude() {
    let mut room = rooted();
    let made = global_rule_made(&mut room.session, HERE).unwrap();
    let ledger = Ledger::open(room.session.paths.data(), HERE);
    assert!(ledger.rule_taken(&made.id));
    let doc = card_of(&room.session, Some(&room.homes), HERE, &made.id)
        .unwrap()
        .unwrap();
    assert_eq!(serde_json::to_value(&doc).unwrap()["here"], "applied");

    let spoken = format!("{}Be kind.\n", text_of(&room, &made.id));
    rewritten_by(&mut room.session, &made.id, &spoken, None).unwrap();
    round(&room);
    assert_eq!(room.read(".claude/rules/rule.md"), "Be kind.\n");
}

#[test]
fn a_rule_copied_to_codex_is_added_to_the_rule_of_this_computer_before_the_one_for_all() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let for_all = doc_here(&mut room, "codex", Kind::Rule, "AGENTS.md", "For all.\n");
    let mine = codex_rule_for_here(&mut room, "Mine.\n");
    assert_eq!(codex_rule_of(&room, true).as_deref(), Some(mine.as_str()));
    assert_eq!(
        codex_rule_of(&room, false).as_deref(),
        Some(for_all.as_str())
    );

    let into = copied_to(&mut room, &global, "codex").unwrap();
    assert_eq!(into.id, mine);
    assert!(text_of(&room, &mine).ends_with("Mine.\n\nSpanish.\n"));
    assert!(!text_of(&room, &for_all).contains("Spanish."));
}

#[test]
fn without_a_rule_of_this_computer_it_is_added_to_the_one_for_all() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let for_all = doc_here(&mut room, "codex", Kind::Rule, "AGENTS.md", "For all.\n");
    let into = copied_to(&mut room, &global, "codex").unwrap();
    assert_eq!(into.id, for_all);
    assert!(text_of(&room, &for_all).ends_with("For all.\n\nSpanish.\n"));
    assert_eq!(codex_rule_of(&room, true), None);
}

#[test]
fn without_any_rule_of_the_agent_one_is_made_and_the_text_goes_in_it() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    assert_eq!(codex_rule_of(&room, false), None);
    let into = copied_to(&mut room, &global, "dsh").unwrap();
    let body = text_of(&room, &into.id);
    let card = Card::of(&body).unwrap();
    assert_eq!((card.level.as_str(), card.kind), ("dsh", Kind::Rule));
    assert!(body.ends_with("Spanish.\n"), "{body}");
    assert_eq!(body.matches("Spanish.").count(), 1);
}

#[test]
fn a_second_copy_is_refused_and_changes_nothing() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    std::fs::remove_file(room.at(".codex/AGENTS.md")).unwrap();
    let into = copied_to(&mut room, &global, "codex").unwrap().id;
    let before = text_of(&room, &into);
    let all = bodies(&room.session);
    assert_eq!(
        refused(copied_to(&mut room, &global, "codex")),
        "agentRuleCopied"
    );
    assert_eq!(text_of(&room, &into), before);
    assert_eq!(bodies(&room.session), all);
}

#[test]
fn a_copy_is_refused_to_an_agent_that_reads_it_already_for_a_file_that_is_no_rule_for_all_and_an_empty_rule()
 {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let claude = doc_here(&mut room, "claude", Kind::Rule, "CLAUDE.md", "Mine.\n");
    let skill = doc_here(&mut room, GLOBAL, Kind::Skill, "pdf/SKILL.md", "Skill.\n");
    let empty = written(&mut room, "empty.md", "");
    let before = bodies(&room.session);
    for to in ["claude", "cursor", "gemini", "global", ""] {
        assert_eq!(
            refused(copied_to(&mut room, &global, to)),
            "agentNoPlace",
            "{to}"
        );
    }
    for file in [&claude, &skill] {
        assert_eq!(refused(copied_to(&mut room, file, "codex")), "agentNoCard");
    }
    assert_eq!(refused(copied_to(&mut room, &empty, "codex")), "agentEmpty");
    assert_eq!(bodies(&room.session), before);
}

#[test]
fn a_round_after_the_copy_writes_the_added_text_in_the_codex_file() {
    let mut room = rooted();
    room.bring(&[".codex/AGENTS.md"]);
    let global = written(&mut room, "style.md", "Spanish.\n");
    copied_to(&mut room, &global, "codex").unwrap();
    round(&room);
    let said = room.read(".codex/AGENTS.md");
    assert!(said.starts_with("Codex rules."), "{said}");
    assert!(said.trim_end().ends_with("Spanish."), "{said}");
    assert_eq!(said.matches("Spanish.").count(), 1);
}

#[test]
fn a_global_rule_with_codex_deepseek_and_cursor_here_lists_where_it_can_be_copied() {
    let mut room = rooted();
    put(&room.home.join(".dsh/config.json"), "{}\n");
    put(&room.home.join(".cursor/settings.json"), "{}\n");
    let rule = written(&mut room, "style.md", "Spanish.\n");
    let skill = doc_here(&mut room, GLOBAL, Kind::Skill, "pdf/SKILL.md", "Skill.\n");
    let card = |file: &str| {
        serde_json::to_value(
            card_of(&room.session, Some(&room.homes), HERE, file)
                .unwrap()
                .unwrap(),
        )
        .unwrap()
    };
    let rule = card(&rule);
    assert_eq!(rule["copyTo"], serde_json::json!(["codex", "dsh"]));
    assert_eq!(rule["clipboard"], true);
    let skill = card(&skill);
    assert_eq!(skill["copyTo"], serde_json::json!([]));
    assert_eq!(skill["clipboard"], false);
}

#[test]
fn a_plan_writes_nothing_and_makes_no_document() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    codex_rule_for_here(&mut room, "Mine.\n");
    let before = bodies(&room.session);
    let files = std::fs::read_dir(room.session.paths.docs())
        .unwrap()
        .count();
    for to in ["codex", "dsh", "copilot"] {
        plan_of(&room, &global, to);
    }
    assert_eq!(bodies(&room.session), before);
    assert_eq!(
        std::fs::read_dir(room.session.paths.docs())
            .unwrap()
            .count(),
        files
    );
    assert_eq!(rules_of(&room, "dsh"), Vec::<String>::new());
}

#[test]
fn a_plan_says_it_will_make_the_rule_and_where_when_the_agent_has_none() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    std::fs::remove_file(room.at(".copilot/copilot-instructions.md")).unwrap();
    let plan = plan_of(&room, &global, "dsh");
    assert!(plan.made);
    assert!(!plan.already);
    assert_eq!(plan.adds, "Spanish.");
    let plan = plan_of(&room, &global, "copilot");
    assert!(plan.made);
    assert!(
        plan.path.ends_with("copilot-instructions.md"),
        "{}",
        plan.path
    );
}

#[test]
fn a_plan_for_a_file_that_exists_outside_tisty_says_so_and_makes_nothing() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    assert_eq!(codex_rule_of(&room, false), None);
    assert_eq!(codex_rule_of(&room, true), None);
    let plan = plan_of(&room, &global, "codex");
    assert!(plan.outside);
    assert!(!plan.made);
    assert!(!plan.already);
    assert_eq!(plan.adds, "Spanish.");
    assert!(
        plan.path.replace('\\', "/").ends_with(".codex/AGENTS.md"),
        "{}",
        plan.path
    );
}

#[test]
fn a_copy_to_a_file_that_exists_outside_tisty_is_refused_and_writes_nothing() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let before = bodies(&room.session);
    let files = std::fs::read(room.at(".codex/AGENTS.md")).unwrap();
    let docs = std::fs::read_dir(room.session.paths.docs())
        .unwrap()
        .count();
    let shown = plan_of(&room, &global, "codex").path;
    let said = copied_to(&mut room, &global, "codex").unwrap_err();
    assert_eq!(said.code, "agentBringFirst");
    assert_eq!(said.name.as_deref(), Some(shown.as_str()));
    assert_eq!(codex_rule_of(&room, false), None);
    assert_eq!(codex_rule_of(&room, true), None);
    assert_eq!(bodies(&room.session), before);
    assert_eq!(
        std::fs::read_dir(room.session.paths.docs())
            .unwrap()
            .count(),
        docs
    );
    assert_eq!(std::fs::read(room.at(".codex/AGENTS.md")).unwrap(), files);
}

#[test]
fn a_plan_without_a_file_on_disk_or_a_document_still_makes_the_rule() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    std::fs::remove_file(room.at(".codex/AGENTS.md")).unwrap();
    let plan = plan_of(&room, &global, "codex");
    assert!(plan.made);
    assert!(!plan.outside);
    assert!(!plan.already);
    let into = copied_to(&mut room, &global, "codex").unwrap();
    assert!(text_of(&room, &into.id).ends_with("Spanish.\n"));
}

#[test]
fn a_plan_over_a_brought_rule_is_not_outside_though_the_file_is_on_disk() {
    let mut room = rooted();
    room.bring(&[".codex/AGENTS.md"]);
    let global = written(&mut room, "style.md", "Spanish.\n");
    assert!(std::path::Path::new(&room.at(".codex/AGENTS.md")).exists());
    assert_eq!(rules_of(&room, "codex").len(), 1);
    let plan = plan_of(&room, &global, "codex");
    assert!(!plan.outside);
    assert!(!plan.made);
    assert!(!plan.already);
}

#[test]
fn a_plan_over_an_existing_rule_is_already_only_for_the_whole_block() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let rule = doc_here(&mut room, "codex", Kind::Rule, "AGENTS.md", "x\n");
    let cases = [
        ("Spanish.\n\nOther.\n", true),
        ("Intro.\n\nSpanish.\n\nOther.\n", true),
        ("Intro.\n\nSpanish.\n", true),
        ("Intro.\n\nSpanish.", true),
        ("\u{feff}Spanish.\n\nOther.\n", true),
        ("Mine.\n", false),
        ("Intro Spanish. and more words.\n", false),
        ("Spanish.\nOther line.\n", false),
        ("Intro.\nSpanish.\n\nOther.\n", false),
    ];
    for (said, already) in cases {
        set_codex_rule(&mut room, &rule, said);
        let plan = plan_of(&room, &global, "codex");
        assert!(!plan.made, "{said:?}");
        assert_eq!(plan.already, already, "{said:?}");
    }
}

#[test]
fn a_target_written_with_crlf_still_holds_the_block() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\nSecond line.\n");
    let rule = doc_here(&mut room, "codex", Kind::Rule, "AGENTS.md", "x\n");
    set_codex_rule(
        &mut room,
        &rule,
        "Intro.\r\n\r\nSpanish.\r\nSecond line.\r\n\r\nOther.\r\n",
    );
    assert!(plan_of(&room, &global, "codex").already);
    assert_eq!(
        refused(copied_to(&mut room, &global, "codex")),
        "agentRuleCopied"
    );
}

#[test]
fn a_copy_of_what_was_not_seen_is_refused_as_moved_and_writes_nothing() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let into = doc_here(&mut room, "codex", Kind::Rule, "AGENTS.md", "Mine.\n");
    let before = bodies(&room.session);
    for seen in ["Other.", "", "Spanish.\n"] {
        let said = rule_copied(&mut room.session, &room.homes, &global, "codex", seen);
        assert_eq!(refused(said), "agentRuleMoved", "{seen:?}");
    }
    assert_eq!(bodies(&room.session), before);
    assert!(!text_of(&room, &into).contains("Spanish."));
}

#[test]
fn a_rule_edited_after_the_plan_is_refused_as_moved() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let seen = plan_of(&room, &global, "dsh").adds;
    let body = agents::doc_of(GLOBAL, Kind::Rule, "style.md", b"English.\n").unwrap();
    rewritten_by(&mut room.session, &global, &body, None).unwrap();
    let said = rule_copied(&mut room.session, &room.homes, &global, "dsh", &seen);
    assert_eq!(refused(said), "agentRuleMoved");
    assert_eq!(rules_of(&room, "dsh"), Vec::<String>::new());
}

#[test]
fn copying_to_copilot_twice_lands_in_the_same_main_document_and_makes_no_instructions_file() {
    let mut room = rooted();
    room.bring(&[".copilot/copilot-instructions.md"]);
    let global = written(&mut room, "style.md", "Spanish.\n");
    let first = copied_to(&mut room, &global, "copilot").unwrap().id;
    let body = agents::doc_of(GLOBAL, Kind::Rule, "style.md", b"English.\n").unwrap();
    rewritten_by(&mut room.session, &global, &body, None).unwrap();
    let second = copied_to(&mut room, &global, "copilot").unwrap().id;
    assert_eq!(first, second);
    let said = text_of(&room, &second);
    assert!(
        said.contains("Spanish.") && said.contains("English."),
        "{said}"
    );
    assert_eq!(said.matches("Spanish.").count(), 1);
    let card = Card::of(&said).unwrap();
    assert_eq!(
        (card.level.as_str(), card.name.as_str()),
        ("copilot", "copilot-instructions.md")
    );
    let copilot = rules_of(&room, "copilot");
    assert_eq!(copilot.len(), 1, "{copilot:?}");
}

#[test]
fn copying_to_copilot_without_a_rule_makes_the_main_one() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    std::fs::remove_file(room.at(".copilot/copilot-instructions.md")).unwrap();
    let made = copied_to(&mut room, &global, "copilot").unwrap().id;
    let card = Card::of(&text_of(&room, &made)).unwrap();
    assert_eq!(
        (card.level.as_str(), card.name.as_str()),
        ("copilot", "copilot-instructions.md")
    );
}

#[test]
fn a_plan_to_an_unknown_target_or_a_file_that_is_no_rule_for_all_is_refused() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let skill = doc_here(&mut room, GLOBAL, Kind::Skill, "pdf/SKILL.md", "Skill.\n");
    for to in ["claude", "cursor", "gemini", "nobody", ""] {
        let said = copy_plan(&room.session, &room.homes, &global, to);
        assert_eq!(said.unwrap_err().code, "agentNoPlace", "{to}");
    }
    let said = copy_plan(&room.session, &room.homes, &skill, "codex");
    assert_eq!(said.unwrap_err().code, "agentNoCard");
}

#[test]
fn a_global_rule_with_a_copilot_place_lists_copilot_among_where_it_can_be_copied() {
    let mut room = rooted();
    room.bring(&[".copilot/copilot-instructions.md"]);
    let rule = global_rule_made(&mut room.session, HERE).unwrap().id;
    let spoken = format!(
        "{}Be kind.
",
        text_of(&room, &rule)
    );
    rewritten_by(&mut room.session, &rule, &spoken, None).unwrap();
    round(&room);
    let card = serde_json::to_value(
        card_of(&room.session, Some(&room.homes), HERE, &rule)
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(card["copyTo"], serde_json::json!(["codex", "copilot"]));
}
