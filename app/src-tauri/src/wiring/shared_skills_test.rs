use super::*;
use crate::wiring::agents::gated::{ME, consented, gated, gated_in};
use tisty_core::agents::{Bundled, doc_of};
use tisty_core::event::DeviceId;

fn doc(level: &str, name: &str, said: &str) -> String {
    doc_of(level, Kind::Skill, name, said.as_bytes()).unwrap()
}

fn mine(body: &str) -> String {
    tisty_core::agents::meant_for(body, Some(&DeviceId(ME.into()))).unwrap()
}

fn files(pairs: &[(&str, &str, &str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(file, level, name, said)| (file.to_string(), doc(level, name, said)))
        .collect()
}

fn alike_ids(docs: &[(String, String)]) -> Vec<String> {
    let ledger = consented();
    let gated = gated(&ledger, docs);
    let set = alike(&gated.gate);
    let mut ids: Vec<String> = docs
        .iter()
        .map(|(name, _)| gated.id(name).to_string())
        .filter(|id| set.contains(id))
        .collect();
    ids.sort();
    ids
}

fn card(level: &str, kind: Kind, name: &str) -> Card {
    Card::of(&doc_of(level, kind, name, b"x\n").unwrap()).unwrap()
}

#[test]
fn a_harness_skill_reads_as_the_codex_address_and_everything_else_keeps_its_own() {
    assert_eq!(
        address_of("dsh", Kind::Skill, "x/SKILL.md"),
        "codex/skill/x/SKILL.md"
    );
    assert_eq!(
        address_of("codex", Kind::Skill, "x/SKILL.md"),
        "codex/skill/x/SKILL.md"
    );
    assert_eq!(
        address_of("dsh", Kind::Rule, "AGENTS.md"),
        "dsh/rule/AGENTS.md"
    );
    assert_eq!(
        address_of("claude", Kind::Skill, "x/SKILL.md"),
        "claude/skill/x/SKILL.md"
    );
    assert_eq!(
        address_of("gemini", Kind::Skill, "x/SKILL.md"),
        "gemini/skill/x/SKILL.md"
    );
}

#[test]
fn a_card_reads_the_same_address_as_its_parts() {
    let harness = card("dsh", Kind::Skill, "x/SKILL.md");
    let codex = card("codex", Kind::Skill, "x/SKILL.md");
    assert_eq!(address(&harness), address(&codex));
    assert_eq!(
        address(&card("dsh", Kind::Rule, "AGENTS.md")),
        "dsh/rule/AGENTS.md"
    );
    assert!(shared(&harness) && shared(&codex));
    assert!(!shared(&card("dsh", Kind::Rule, "AGENTS.md")));
    assert!(!shared(&card("claude", Kind::Skill, "x/SKILL.md")));
}

#[test]
fn identical_twins_of_codex_and_the_harness_are_one_source() {
    let docs = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("cb", "codex", "x/extra.md", "More\n"),
        ("da", "dsh", "x/SKILL.md", "Body\n"),
        ("db", "dsh", "x/extra.md", "More\n"),
    ]);
    assert_eq!(alike_ids(&docs).len(), 4);
}

#[test]
fn skill_folders_differing_only_in_case_are_compared_and_found_different() {
    let docs = files(&[
        (
            "ca",
            "codex",
            "X/SKILL.md",
            "Body
",
        ),
        (
            "da",
            "dsh",
            "x/SKILL.md",
            "Body
",
        ),
    ]);
    assert!(alike_ids(&docs).is_empty());
}

#[test]
fn twins_that_differ_in_a_byte_a_file_or_a_mark_are_not_alike() {
    let byte = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("cb", "codex", "x/extra.md", "More\n"),
        ("da", "dsh", "x/SKILL.md", "Body\n"),
        ("db", "dsh", "x/extra.md", "Mora\n"),
    ]);
    assert!(alike_ids(&byte).is_empty());
    let missing = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("cb", "codex", "x/extra.md", "More\n"),
        ("da", "dsh", "x/SKILL.md", "Body\n"),
    ]);
    assert!(alike_ids(&missing).is_empty());
    let mark = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("da", "dsh", "x/SKILL.md", "Body"),
    ]);
    assert!(alike_ids(&mark).is_empty());
    let bom = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("da", "dsh", "x/SKILL.md", "\u{feff}Body\n"),
    ]);
    assert!(alike_ids(&bom).is_empty());
    let crlf = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\nTwo\n"),
        ("da", "dsh", "x/SKILL.md", "Body\r\nTwo\r\n"),
    ]);
    assert!(alike_ids(&crlf).is_empty());
}

#[test]
fn a_skill_one_side_alone_has_no_twin() {
    let one = files(&[("ca", "codex", "x/SKILL.md", "Body\n")]);
    assert!(alike_ids(&one).is_empty());
    let other = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("da", "dsh", "y/SKILL.md", "Body\n"),
    ]);
    assert!(alike_ids(&other).is_empty());
    let two = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("da", "claude", "x/SKILL.md", "Body\n"),
    ]);
    assert!(alike_ids(&two).is_empty());
}

#[test]
fn rules_of_the_two_levels_are_never_twins() {
    let docs = vec![
        (
            "ca".to_string(),
            doc_of("codex", Kind::Rule, "AGENTS.md", b"Same\n").unwrap(),
        ),
        (
            "da".to_string(),
            doc_of("dsh", Kind::Rule, "AGENTS.md", b"Same\n").unwrap(),
        ),
    ];
    assert!(alike_ids(&docs).is_empty());
}

#[test]
fn twins_of_another_scope_are_not_alike() {
    let ledger = consented();
    let docs = vec![
        (
            "ca".to_string(),
            mine(&doc("codex", "x/SKILL.md", "Body\n")),
        ),
        ("da".to_string(), doc("dsh", "x/SKILL.md", "Body\n")),
    ];
    let gated = gated_in(&ledger, &docs, &[("ca", ME)]);
    assert!(alike(&gated.gate).is_empty());

    let both = vec![
        (
            "ca".to_string(),
            mine(&doc("codex", "x/SKILL.md", "Body\n")),
        ),
        ("da".to_string(), mine(&doc("dsh", "x/SKILL.md", "Body\n"))),
    ];
    let gated = gated_in(&ledger, &both, &[("ca", ME), ("da", ME)]);
    assert_eq!(alike(&gated.gate).len(), 2);
}

#[test]
fn a_twin_that_cannot_be_rendered_counts_as_different() {
    let good = doc("codex", "x/run.py", "print(1)\n");
    let whole = doc("dsh", "x/run.py", "print(1)\n");
    let broken = whole.replace("```", "");
    assert!(agents::rendered(&broken).is_err());
    let docs = vec![("ca".to_string(), good.clone()), ("da".to_string(), whole)];
    assert_eq!(alike_ids(&docs).len(), 2);
    let docs = vec![("ca".to_string(), good), ("da".to_string(), broken)];
    assert!(alike_ids(&docs).is_empty());
}

#[test]
fn tistys_own_skills_are_never_taken_for_twins() {
    let mut ledger = consented();
    ledger.take_tisty_skills(true);
    let mut gate = gated(&ledger, &[]).gate;
    let bundled = |level: &str| Bundled {
        skill: "x".into(),
        name: format!("{level}/x/SKILL.md"),
        body: doc(level, "x/SKILL.md", "Body\n"),
    };
    gate.admit_builtins(&ledger, &[bundled("codex"), bundled("dsh")]);
    assert!(
        gate.admitted()
            .iter()
            .any(|one| agents::builtin(one.file())),
        "the built-ins were admitted"
    );
    assert!(alike(&gate).is_empty());
}

fn twin_ids(docs: &[(String, String)], of: &str) -> Vec<String> {
    let ledger = consented();
    let gated = gated(&ledger, docs);
    let ids: Vec<String> = twins_of(&gated.gate, gated.id(of)).into_iter().collect();
    let mut named: Vec<String> = gated.named(&ids).into_iter().map(str::to_string).collect();
    named.sort();
    named
}

#[test]
fn the_twins_of_a_file_are_only_the_documents_of_its_name_in_both_levels() {
    let docs = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("cb", "codex", "x/scripts/a.py", "print(1)\n"),
        ("da", "dsh", "x/SKILL.md", "Body\n"),
        ("db", "dsh", "x/scripts/a.py", "print(1)\n"),
    ]);
    assert_eq!(twin_ids(&docs, "ca"), ["ca", "da"]);
    assert_eq!(twin_ids(&docs, "da"), ["ca", "da"]);
    assert_eq!(twin_ids(&docs, "db"), ["cb", "db"]);
}

#[test]
fn a_file_whose_twin_differs_has_no_twins() {
    let docs = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("da", "dsh", "x/SKILL.md", "Other\n"),
    ]);
    assert!(twin_ids(&docs, "ca").is_empty());
    assert!(twin_ids(&docs, "da").is_empty());
}

#[test]
fn twins_lists_each_identical_group_once_and_leaves_out_the_different_ones() {
    let ledger = consented();
    let docs = files(&[
        ("ca", "codex", "x/SKILL.md", "Body\n"),
        ("da", "dsh", "x/SKILL.md", "Body\n"),
        ("cb", "codex", "y/SKILL.md", "One\n"),
        ("db", "dsh", "y/SKILL.md", "Two\n"),
    ]);
    let gated = gated(&ledger, &docs);
    let groups = twins(&gated.gate);
    assert_eq!(groups.len(), 1, "{groups:?}");
    assert_eq!(groups[0].len(), 2);
}
