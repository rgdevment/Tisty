use std::collections::BTreeSet;

use super::*;

#[test]
fn every_id_of_the_table_is_unique() {
    let ids: BTreeSet<&str> = TABLE.iter().map(|one| one.id).collect();

    assert_eq!(ids.len(), TABLE.len());
}

#[test]
fn a_known_id_finds_its_rule_and_an_unknown_one_does_not() {
    assert_eq!(
        rule_of("network.fetch").map(|one| one.class),
        Some(Class::Risky)
    );
    assert_eq!(rule_of("tasks.read").map(|one| one.id), Some("tasks.read"));
    assert!(rule_of("tasks.delete").is_none());
    assert!(rule_of("").is_none());
}

#[test]
fn locked_docs_notices_and_who_worked_can_only_be_optional() {
    let optional: Vec<&str> = TABLE
        .iter()
        .filter(|one| one.optional_only)
        .map(|one| one.id)
        .collect();

    assert_eq!(optional, ["docs.locked", "notices.show", "agents.sessions"]);
    assert_eq!(
        rule_of("notices.show").map(|one| one.class),
        Some(Class::Medium)
    );
}

#[test]
fn the_two_permissions_that_change_tisty_are_critical() {
    for id in ["settings.tisty", "docs.protect"] {
        let rule = rule_of(id).unwrap();
        assert_eq!(rule.class, Class::Critical, "{id}");
        assert!(rule.changes_tisty, "{id}");
    }
    assert_eq!(TABLE.iter().filter(|one| one.changes_tisty).count(), 2);
}

#[test]
fn classes_grow_from_minimal_to_critical() {
    assert!(Class::Minimal < Class::Medium);
    assert!(Class::Medium < Class::Risky);
    assert!(Class::Risky < Class::Critical);
}

#[test]
fn a_class_name_reads_back_to_the_same_class() {
    for class in [Class::Minimal, Class::Medium, Class::Risky, Class::Critical] {
        assert_eq!(Class::named(class.name()), Some(class));
    }
}

#[test]
fn a_word_that_is_not_a_class_name_reads_as_none() {
    assert_eq!(Class::named("opcional"), None);
    assert_eq!(Class::named("Minimal"), None);
}

#[test]
fn the_ui_permissions_are_minimal_and_take_no_narrowing() {
    for id in ["ui.commands", "ui.views", "ui.bars", "ui.blocks", "ui.open"] {
        let rule = rule_of(id).unwrap_or_else(|| panic!("{id} is not in the table"));
        assert_eq!(rule.class, Class::Minimal, "{id}");
        assert_eq!(rule.narrowing, Narrowing::Nothing, "{id}");
        assert!(!rule.optional_only, "{id}");
        assert!(!rule.changes_tisty, "{id}");
    }
}

#[test]
fn writing_a_block_back_is_medium_takes_no_narrowing_and_is_served_elsewhere() {
    let rule = rule_of("blocks.write").expect("blocks.write is in the table");

    assert_eq!(rule.class, Class::Medium);
    assert_eq!(rule.narrowing, Narrowing::Nothing);
    assert!(!rule.changes_tisty);
    assert!(crate::bridge::ELSEWHERE.contains(&"blocks.write"));
}

#[test]
fn agents_status_is_medium_takes_no_narrowing_and_changes_nothing_in_tisty() {
    let rule = rule_of("agents.read").expect("agents.read is in the table");

    assert_eq!(rule.class, Class::Medium);
    assert_eq!(rule.narrowing, Narrowing::Nothing);
    assert!(!rule.optional_only);
    assert!(!rule.changes_tisty);
}

#[test]
fn taking_what_is_captured_is_risky_takes_no_narrowing_and_is_served_elsewhere() {
    let rule = rule_of("ui.capture").expect("ui.capture is in the table");

    assert_eq!(rule.class, Class::Risky);
    assert_eq!(rule.narrowing, Narrowing::Nothing);
    assert!(!rule.changes_tisty);
    assert!(crate::bridge::ELSEWHERE.contains(&"ui.capture"));
}

#[test]
fn resolving_an_agents_file_is_critical_takes_no_narrowing_and_changes_nothing_in_tisty() {
    let rule = rule_of("agents.resolve").expect("agents.resolve is in the table");

    assert_eq!(rule.class, Class::Critical);
    assert_eq!(rule.narrowing, Narrowing::Nothing);
    assert!(!rule.optional_only);
    assert!(!rule.changes_tisty);
    assert!(!crate::trust::Provenance::Loose.allows(rule));
    assert!(crate::trust::Provenance::Reviewed.allows(rule));
}

#[test]
fn saving_a_file_is_medium_takes_no_narrowing_and_is_served_elsewhere() {
    let rule = rule_of("ui.save").expect("ui.save is in the table");

    assert_eq!(rule.class, Class::Medium);
    assert_eq!(rule.narrowing, Narrowing::Nothing);
    assert!(!rule.changes_tisty);
    assert!(crate::bridge::ELSEWHERE.contains(&"ui.save"));
}

#[test]
fn the_journal_is_medium_narrows_to_one_list_and_a_loose_plugin_may_ask_for_it() {
    let rule = rule_of("tasks.journal").expect("tasks.journal is in the table");

    assert_eq!(rule.class, Class::Medium);
    assert_eq!(rule.narrowing, Narrowing::OptionalList);
    assert!(!rule.optional_only);
    assert!(!rule.changes_tisty);
    assert!(crate::trust::Provenance::Loose.allows(rule));
}

#[test]
fn agents_sessions_is_medium_takes_no_narrowing_and_is_optional_only() {
    let rule = rule_of("agents.sessions").expect("agents.sessions is in the table");

    assert_eq!(rule.class, Class::Medium);
    assert_eq!(rule.narrowing, Narrowing::Nothing);
    assert!(rule.optional_only);
    assert!(!rule.changes_tisty);
    assert!(crate::trust::Provenance::Loose.allows(rule));
}
