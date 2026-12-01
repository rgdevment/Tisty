use super::*;
use crate::agents::GLOBAL;

fn global_rule(said: &str) -> String {
    doc_of(GLOBAL, Kind::Rule, "style.md", said.as_bytes()).unwrap()
}

#[test]
fn a_global_rule_the_person_wrote_here_waits_until_applied_here() {
    let mut world = world();
    let (_, file) = world.made(HERE, &global_rule("Spanish.\n"), true);

    assert_eq!(world.gate().seen(&file), Some(Seen::WaitingHere));
    assert!(world.gate().admitted().is_empty());

    world.ledger.take_rule(&file, true);
    assert_eq!(world.gate().seen(&file), Some(Seen::Admitted));
    assert_eq!(world.gate().admitted().len(), 1);

    world.ledger.take_rule(&file, false);
    assert_eq!(world.gate().seen(&file), Some(Seen::WaitingHere));
}

#[test]
fn taking_a_global_rule_the_usual_way_does_not_apply_it() {
    let mut world = world();
    let (_, file) = world.made(HERE, &global_rule("Spanish.\n"), true);

    world.ledger.take(&file, true);
    assert!(world.ledger.took(&file));
    assert_eq!(world.gate().seen(&file), Some(Seen::WaitingHere));
    assert!(world.gate().admitted().is_empty());
}

#[test]
fn a_global_rule_applied_on_another_computer_still_waits_on_this_one() {
    let mut world = world();
    let (_, file) = world.made(HERE, &global_rule("Spanish.\n"), true);
    world.ledger.take_rule(&file, true);
    assert_eq!(world.gate().seen(&file), Some(Seen::Admitted));

    let mut other = Ledger::fresh("machine-other");
    other.consent(true);
    world.ledger = other;
    assert_eq!(world.gate().seen(&file), Some(Seen::WaitingHere));
}

#[test]
fn a_rule_of_one_agent_is_never_held_back_by_this_gate() {
    let mut world = world();
    let (_, file) = world.made(HERE, &rule("Tests first.\n"), true);

    assert_eq!(world.gate().seen(&file), Some(Seen::Admitted));
    assert!(!world.ledger.rule_taken(&file));
}

#[test]
fn a_global_skill_is_not_held_back_by_the_rule_gate() {
    let mut world = world();
    let body = doc_of(GLOBAL, Kind::Skill, "pdf/SKILL.md", b"pdf\n").unwrap();
    let (_, file) = world.made(HERE, &body, true);

    assert_eq!(world.gate().seen(&file), Some(Seen::Admitted));
}

#[test]
fn a_global_rule_left_on_this_computer_stays_declined_whatever_was_applied() {
    let mut world = world();
    let (_, file) = world.made(HERE, &global_rule("Spanish.\n"), true);
    world.ledger.take_rule(&file, true);
    world.ledger.take(&file, false);

    assert_eq!(world.gate().seen(&file), Some(Seen::DeclinedHere));
}
