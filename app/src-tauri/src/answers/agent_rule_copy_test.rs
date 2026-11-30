use tisty_core::DeviceId;
use tisty_core::agents::{self, Card, GLOBAL, Kind, Ledger};

use crate::answers::agent_docs::card_of;
use crate::answers::agent_rule_copy::{global_rule_made, rule_copied};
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

    let into = rule_copied(&mut room.session, &global, "codex").unwrap();
    assert_eq!(into.id, mine);
    assert!(text_of(&room, &mine).ends_with("Mine.\n\nSpanish.\n"));
    assert!(!text_of(&room, &for_all).contains("Spanish."));
}

#[test]
fn without_a_rule_of_this_computer_it_is_added_to_the_one_for_all() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    let for_all = doc_here(&mut room, "codex", Kind::Rule, "AGENTS.md", "For all.\n");
    let into = rule_copied(&mut room.session, &global, "codex").unwrap();
    assert_eq!(into.id, for_all);
    assert!(text_of(&room, &for_all).ends_with("For all.\n\nSpanish.\n"));
    assert_eq!(codex_rule_of(&room, true), None);
}

#[test]
fn without_any_rule_of_the_agent_one_is_made_and_the_text_goes_in_it() {
    let mut room = rooted();
    let global = written(&mut room, "style.md", "Spanish.\n");
    assert_eq!(codex_rule_of(&room, false), None);
    let into = rule_copied(&mut room.session, &global, "dsh").unwrap();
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
    let into = rule_copied(&mut room.session, &global, "codex").unwrap().id;
    let before = text_of(&room, &into);
    let all = bodies(&room.session);
    assert_eq!(
        refused(rule_copied(&mut room.session, &global, "codex")),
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
    for to in ["claude", "cursor", "copilot", "gemini", "global", ""] {
        assert_eq!(
            refused(rule_copied(&mut room.session, &global, to)),
            "agentNoPlace",
            "{to}"
        );
    }
    for file in [&claude, &skill] {
        assert_eq!(
            refused(rule_copied(&mut room.session, file, "codex")),
            "agentNoCard"
        );
    }
    assert_eq!(
        refused(rule_copied(&mut room.session, &empty, "codex")),
        "agentEmpty"
    );
    assert_eq!(bodies(&room.session), before);
}

#[test]
fn a_round_after_the_copy_writes_the_added_text_in_the_codex_file() {
    let mut room = rooted();
    room.bring(&[".codex/AGENTS.md"]);
    let global = written(&mut room, "style.md", "Spanish.\n");
    rule_copied(&mut room.session, &global, "codex").unwrap();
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
