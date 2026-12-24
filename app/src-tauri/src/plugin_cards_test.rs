use std::collections::BTreeMap;

use tisty_core::Op;
use tisty_core::agents::Kind;
use tisty_core::event::DocAdd;
use tisty_plugin::bridge::LOCKED;
use tisty_plugin::cards::PERMISSION;
use tisty_plugin::contributes::Contributes;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;
use crate::answers::agents_sync::tests::{Room, doc_here, room};
use crate::plugin_agents::named_places::place_named;

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach,
        within: None,
    }
}

fn over_agents() -> Vec<Grant> {
    vec![
        grant(PERMISSION, Reach::Everything),
        grant("docs.read", Reach::Root(Root::Agents)),
    ]
}

fn bringing(id: &str, provenance: Provenance, granted: Vec<Grant>) -> (Installed, Opened) {
    let record = Installed {
        id: id.to_owned(),
        name: format!("Name of {id}"),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    };
    let card = Card {
        id: "file".to_owned(),
        title: "Files".to_owned(),
        root: Root::Agents,
        entry: "card.html".to_owned(),
        ahead: Vec::new(),
    };
    let opened = Opened {
        id: id.to_owned(),
        print: "abc".to_owned(),
        name: format!("Name of {id}"),
        provenance: "reviewed",
        contributes: Contributes {
            cards: vec![card],
            ..Contributes::default()
        },
        files: BTreeMap::new(),
        draws_mermaid: false,
        lent_everywhere: false,
        sleeps: false,
        together: false,
        granted: vec![],
        off: vec![],
        locales: BTreeMap::new(),
        hears: vec![],
        theme: None,
        uses: vec![],
    };
    (record, opened)
}

fn community(id: &str) -> (Installed, Opened) {
    bringing(id, Provenance::Listed, over_agents())
}

fn official() -> (Installed, Opened) {
    bringing("agents", Provenance::ReviewedToChangeTisty, over_agents())
}

fn over(room: &Room, file: &str, keeper: &str, all: &[(Installed, Opened)]) -> Option<Mounted> {
    let (cards, approved) = (Cards::default(), Approved::default());
    cards.keep(all.iter().map(|(record, opened)| (record, opened)));
    for (record, _) in all {
        assert!(approved.open(record.clone()));
    }
    let state = &room.session.state;
    let kept = state.papers().find(|kept| kept.file == file).unwrap();
    cards.for_doc(&approved, keeper, state, kept)
}

fn with_a_rule() -> (Room, String) {
    let mut room = room();
    room.bring(&[]);
    let rule = doc_here(&mut room, "claude", Kind::Rule, "rules/a.md", "# Hours\n");
    (room, rule)
}

#[test]
fn a_document_of_the_agents_folder_gets_the_card_of_a_plugin_that_reads_it() {
    let (room, rule) = with_a_rule();

    let mounted = over(&room, &rule, "board", &[community("board")]).unwrap();

    assert_eq!(
        mounted,
        Mounted {
            plugin: "board".to_owned(),
            card: "file".to_owned(),
            entry: "card.html".to_owned(),
            official: false,
        }
    );
    assert!(over(&room, &rule, "board", &[]).is_none());
}

#[test]
fn a_document_out_of_that_folder_gets_none_whatever_the_plugin_reads() {
    let (mut room, _) = with_a_rule();
    let now = &mut room.session;
    let made = tisty_core::docs::create(&now.paths.docs(), &now.config.device_id, "Mine.").unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: None,
        file: made.id.clone(),
        order: made.id.clone(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    let id = Ulid::generate();
    now.commit(Op::DocAdd { id, d }).unwrap();
    let whole = vec![
        grant(PERMISSION, Reach::Everything),
        grant("docs.read", Reach::Everything),
    ];

    let all = [bringing("board", Provenance::Listed, whole)];

    assert!(over(&room, &made.id, "board", &all).is_none());
}

#[test]
fn a_plugin_that_may_not_show_it_or_read_the_document_gets_none() {
    let (room, rule) = with_a_rule();
    for lost in [PERMISSION, "docs.read"] {
        let mut granted = over_agents();
        granted.retain(|one| one.id != lost);
        let all = [bringing("board", Provenance::Listed, granted)];
        assert!(over(&room, &rule, "board", &all).is_none(), "{lost}");
    }
}

#[test]
fn a_locked_document_shows_it_only_to_a_plugin_that_may_open_those() {
    let (mut room, rule) = with_a_rule();
    let id = room.session.state.papers().find(|one| one.file == rule);
    let id = id.unwrap().id;
    room.session.commit(Op::DocLock { id }).unwrap();

    assert!(over(&room, &rule, "board", &[community("board")]).is_none());

    let mut granted = over_agents();
    granted.push(grant(LOCKED, Reach::Everything));
    let all = [bringing("board", Provenance::Listed, granted)];
    assert!(over(&room, &rule, "board", &all).is_some());
}

#[test]
fn only_the_card_of_the_keeper_is_given_in_whatever_order_they_open() {
    let (room, rule) = with_a_rule();

    for all in [
        [community("board"), official()],
        [official(), community("board")],
    ] {
        for (keeper, official) in [("agents", true), ("board", false)] {
            let mounted = over(&room, &rule, keeper, &all).unwrap();
            assert_eq!(
                (mounted.plugin.as_str(), mounted.official),
                (keeper, official)
            );
        }
    }
}

#[test]
fn a_keeper_that_cannot_give_its_card_leaves_no_room_for_another() {
    let (room, rule) = with_a_rule();
    let mut unread = over_agents();
    unread.retain(|one| one.id != "docs.read");
    let shut = bringing("agents", Provenance::ReviewedToChangeTisty, unread);
    let all = [shut, community("board")];

    assert!(over(&room, &rule, "agents", &all).is_none());
    assert!(over(&room, &rule, "gone", &all).is_none());
}

#[test]
fn a_place_is_found_by_how_the_plugin_was_told_it_and_only_among_those_of_the_document() {
    let room = room();
    let at = |rest: &str| room.home.join(rest).to_string_lossy().into_owned();
    let (skill, rule) = (at(".claude/skills/review/SKILL.md"), at(".codex/AGENTS.md"));
    let named = |at: &str| {
        let all = vec![rule.clone(), skill.clone()];
        place_told(&room.homes, at, all)
    };

    assert_eq!(
        named(&place_named(&room.homes, &skill)),
        Some(skill.clone())
    );
    assert_eq!(
        named(&place_named(&room.homes, &at(".gemini/GEMINI.md"))),
        None
    );
    assert_eq!(named("{home}"), None);
    assert_eq!(named("~/.claude/skills/review/SKILL.md"), None);
}
