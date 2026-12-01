use super::gated::{ME, consented, gated, gated_in, id_of};
use super::*;
use crate::wiring::skill_readers;
use tisty_core::agents::{doc_of, found};
use tisty_core::event::DeviceId;

fn put(at: &Path, said: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, said).unwrap();
}

fn card(level: &str, kind: Kind, name: &str) -> Card {
    Card::of(&doc_of(level, kind, name, b"x\n").unwrap()).unwrap()
}

fn seeded() -> (tempfile::TempDir, Homes) {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    put(&home.join(".claude/CLAUDE.md"), "# Claude\n");
    put(&home.join(".claude/rules/CLAUDE.md"), "Not the main one.\n");
    put(&home.join(".claude/rules/style/tone.md"), "Short.\n");
    put(
        &home.join(".claude/skills/pr/SKILL.md"),
        "---\nname: pr\n---\n",
    );
    put(
        &home.join(".claude/projects/repo/memory/MEMORY.md"),
        "- a fact\n",
    );
    put(&home.join(".claude/projects/repo/1234.jsonl"), "{}\n");
    put(&home.join(".claude/settings.json"), "{}\n");
    put(&home.join(".codex/AGENTS.md"), "Tests first.\n");
    put(&home.join(".agents/skills/lint/SKILL.md"), "lint\n");
    put(
        &home.join(".copilot/copilot-instructions.md"),
        "Be brief.\n",
    );
    put(
        &home.join(".copilot/instructions/rust.instructions.md"),
        "Clippy.\n",
    );
    put(&home.join(".gemini/GEMINI.md"), "Remembered.\n");
    let homes = Homes::with(home, &[]);
    (tmp, homes)
}

#[test]
fn every_file_found_is_written_back_to_the_very_path_it_came_from() {
    let (_tmp, homes) = seeded();
    let spots: Vec<Spot> = homes
        .detected()
        .into_iter()
        .flat_map(|one| spots(&homes, one))
        .collect();
    let all = found(&spots);
    let names: Vec<String> = all
        .iter()
        .map(|one| format!("{}/{}", one.assistant, one.name))
        .collect();
    for wanted in [
        "claude/CLAUDE.md",
        "claude/rules/CLAUDE.md",
        "claude/rules/style/tone.md",
        "claude/pr/SKILL.md",
        "claude/projects/repo/memory/MEMORY.md",
        "codex/AGENTS.md",
        "codex/lint/SKILL.md",
        "copilot/copilot-instructions.md",
        "copilot/instructions/rust.instructions.md",
        "gemini/GEMINI.md",
    ] {
        assert!(names.contains(&wanted.to_string()), "{wanted} in {names:?}");
    }
    assert!(
        !names.iter().any(|one| one.ends_with(".jsonl")),
        "{names:?}"
    );
    assert!(!names.iter().any(|one| one.ends_with("settings.json")));
    for one in all.iter().filter(|one| one.skip.is_none()) {
        let card = card(&one.assistant, one.kind, &one.name);
        let (root, at) = target_of(&homes, &card).unwrap_or_else(|| panic!("{one:?}"));
        assert_eq!(at, one.at, "{}", one.name);
        assert!(at.starts_with(&root));
    }
}

#[test]
fn the_variables_that_move_an_assistant_are_honoured() {
    let tmp = tempfile::tempdir().unwrap();
    let elsewhere = tmp.path().join("elsewhere");
    let homes = Homes::with(
        &tmp.path().join("home"),
        &[
            ("CLAUDE_CONFIG_DIR", &elsewhere.join("claude")),
            ("CODEX_HOME", &elsewhere.join("codex")),
            ("COPILOT_HOME", &elsewhere.join("copilot")),
            ("GEMINI_CLI_HOME", &elsewhere.join("g")),
        ],
    );
    assert_eq!(homes.root("claude"), Some(elsewhere.join("claude")));
    assert_eq!(homes.root("codex"), Some(elsewhere.join("codex")));
    assert_eq!(homes.root("copilot"), Some(elsewhere.join("copilot")));
    assert_eq!(
        homes.root("gemini"),
        Some(elsewhere.join("g").join(".gemini"))
    );
    assert_eq!(
        homes.root("cursor"),
        Some(tmp.path().join("home").join(".cursor"))
    );
}

#[test]
fn only_assistants_with_a_folder_here_are_detected() {
    let (_tmp, homes) = seeded();
    let ids: Vec<&str> = homes.detected().iter().map(|one| one.id).collect();
    assert_eq!(ids, ["claude", "codex", "copilot", "gemini"]);
}

#[test]
fn the_harness_alone_owns_the_shared_skills_folder() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("home/.dsh")).unwrap();
    let homes = Homes::with(&tmp.path().join("home"), &[]);
    let ids: Vec<&str> = homes.detected().iter().map(|one| one.id).collect();
    assert_eq!(ids, ["dsh"]);

    let ledger = consented();
    let docs = vec![(
        "a".to_string(),
        doc(GLOBAL, Kind::Skill, "pr/SKILL.md", "pr\n"),
    )];
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    let skills: Vec<&Placed> = placed
        .iter()
        .filter(|one| one.target.assistant == "dsh")
        .collect();
    assert_eq!(skills.len(), 1);
    assert_eq!(
        skills[0].target.at,
        tmp.path().join("home/.agents/skills/pr/SKILL.md")
    );
}

#[test]
fn a_rule_outside_what_the_assistant_reads_has_no_target() {
    let (_tmp, homes) = seeded();
    assert!(target_of(&homes, &card("claude", Kind::Rule, "notes.md")).is_none());
    assert!(target_of(&homes, &card("codex", Kind::Rule, "rules/a.md")).is_none());
    assert!(target_of(&homes, &card("claude", Kind::Memory, "MEMORY.md")).is_none());
    assert!(target_of(&homes, &card("nobody", Kind::Rule, "CLAUDE.md")).is_none());
}

fn doc(level: &str, kind: Kind, name: &str, said: &str) -> String {
    doc_of(level, kind, name, said.as_bytes()).unwrap()
}

#[test]
fn a_global_rule_lands_in_no_file_and_global_skills_land_once_where_they_are_shared() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        (
            "a".to_string(),
            doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
        ),
        (
            "b".to_string(),
            doc(GLOBAL, Kind::Rule, "style.md", "Spanish.\n"),
        ),
        (
            "c".to_string(),
            doc(GLOBAL, Kind::Skill, "pr/SKILL.md", "pr\n"),
        ),
        (
            "d".to_string(),
            doc("cursor", Kind::Skill, "x/SKILL.md", "x\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    let claude = placed
        .iter()
        .find(|one| one.target.at == homes.root("claude").unwrap().join("CLAUDE.md"))
        .unwrap();
    assert_eq!(gated.named(&claude.files), ["a"]);
    for (id, main) in [("codex", "AGENTS.md"), ("gemini", GEMINI_RULES)] {
        let at = homes.root(id).unwrap().join(main);
        assert!(
            !placed.iter().any(|one| one.target.at == at),
            "no Global rule is written in {at:?}"
        );
    }
    assert!(placed.iter().all(|one| one.lead_in.is_none()));
    assert!(
        !placed
            .iter()
            .any(|one| gated.named(&one.files).contains(&"b")),
        "a Global rule is written nowhere"
    );
    let skills: Vec<&Placed> = placed
        .iter()
        .filter(|one| one.target.at.ends_with(Path::new("pr").join("SKILL.md")))
        .collect();
    let mut owners: Vec<&str> = skills
        .iter()
        .map(|one| one.target.assistant.as_str())
        .collect();
    owners.sort_unstable();
    assert_eq!(owners, ["claude", "codex"], "{skills:?}");
    assert!(
        !placed.iter().any(|one| one.target.assistant == "cursor"),
        "Cursor is not here, so nothing is written for it"
    );
}

#[test]
fn a_document_without_a_card_is_never_placed() {
    let (_tmp, homes) = seeded();
    let docs = vec![("a".to_string(), "# Just notes\n".to_string())];
    let ledger = consented();
    assert!(targets(&homes, &gated(&ledger, &docs).gate, &ledger).is_empty());
}

#[test]
fn a_global_rule_is_not_written_in_the_codex_override_either() {
    let (_tmp, homes) = seeded();
    let override_md = homes.root("codex").unwrap().join(CODEX_OVERRIDE);
    put(&override_md, "Override.\n");
    let docs = vec![
        (
            "g".to_string(),
            doc(GLOBAL, Kind::Rule, "style.md", "Spanish.\n"),
        ),
        (
            "o".to_string(),
            doc("codex", Kind::Rule, CODEX_OVERRIDE, "Mine.\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    let codex: Vec<&Placed> = placed
        .iter()
        .filter(|one| one.target.assistant == "codex")
        .collect();
    let [only] = codex.as_slice() else {
        panic!("{codex:?}");
    };
    assert_eq!(only.target.at, override_md);
    assert_eq!(gated.named(&only.files), ["o"]);
}

fn twice() -> Vec<(String, String)> {
    let body = doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n");
    vec![("b".to_string(), body.clone()), ("a".to_string(), body)]
}

fn claude_main(homes: &Homes) -> PathBuf {
    homes.root("claude").unwrap().join("CLAUDE.md")
}

fn written(ledger: &mut Ledger, homes: &Homes, docs: &[(String, String)], names: &[&str]) {
    let ids: Vec<String> = names
        .iter()
        .map(|name| gated(ledger, docs).id(name).to_string())
        .collect();
    ledger.applied_to(&claude_main(homes), ids);
}

#[test]
fn two_documents_for_the_same_file_hold_the_place_and_nothing_is_written() {
    let (_tmp, homes) = seeded();
    let docs = twice();
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    let claude = placed
        .iter()
        .find(|one| one.target.assistant == "claude")
        .unwrap();
    assert!(claude.target.held());
    assert_eq!(gated.named(&claude.files), ["a", "b"]);
}

#[test]
fn the_side_this_computer_already_wrote_no_longer_goes_on_when_another_arrives_and_the_place_is_held()
 {
    let (_tmp, homes) = seeded();
    let docs = twice();
    let mut ledger = consented();
    written(&mut ledger, &homes, &docs, &["b"]);
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    let claude = placed
        .iter()
        .find(|one| one.target.at == claude_main(&homes))
        .unwrap();
    let mut named = gated.named(&claude.files);
    named.sort_unstable();
    assert_eq!(named, ["a", "b"]);
    assert!(claude.target.held());
}

#[test]
fn with_both_sides_already_written_the_place_is_held() {
    let (_tmp, homes) = seeded();
    let docs = twice();
    let mut ledger = consented();
    written(&mut ledger, &homes, &docs, &["a", "b"]);
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    let claude = placed
        .iter()
        .find(|one| one.target.at == claude_main(&homes))
        .unwrap();
    assert!(claude.target.held());
    assert_eq!(claude.files.len(), 2);
}

fn ids(gated: &super::gated::Gated, files: &BTreeSet<String>) -> Vec<String> {
    gated
        .named(&files.iter().cloned().collect::<Vec<_>>())
        .into_iter()
        .map(str::to_string)
        .collect()
}

#[test]
fn files_of_one_skill_stand_together_and_another_document_for_its_folder_is_a_rival() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        (
            "a".to_string(),
            doc("claude", Kind::Skill, "tidy/SKILL.md", "tidy\n"),
        ),
        (
            "b".to_string(),
            doc("claude", Kind::Skill, "tidy/notes.md", "notes\n"),
        ),
        (
            "c".to_string(),
            doc(GLOBAL, Kind::Skill, "tidy/SKILL.md", "other tidy\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let sides = sides(&homes, &gated.gate, gated.id("a"));
    assert_eq!(ids(&gated, &sides.mine), ["a", "b"]);
    assert_eq!(ids(&gated, &sides.rival_files()), ["c"]);
}

#[test]
fn documents_that_share_nothing_are_never_rivals() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        (
            "a".to_string(),
            doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
        ),
        (
            "b".to_string(),
            doc("claude", Kind::Rule, "rules/tone.md", "Short.\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let sides = sides(&homes, &gated.gate, gated.id("a"));
    assert!(sides.rivals.is_empty());
    assert_eq!(sides.mine.len(), 1);
}

#[test]
fn a_document_still_waiting_here_awaits_the_files_it_would_write() {
    let (_tmp, homes) = seeded();
    let docs = vec![(
        "a".to_string(),
        doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
    )];
    let mut ledger = consented();
    assert!(awaited(&homes, &gated(&ledger, &docs).gate).is_empty());
    ledger.wait_all([gated(&ledger, &docs).id("a")]);
    let gated = gated(&ledger, &docs);
    assert_eq!(
        gated.gate.seen(gated.id("a")),
        Some(agents::Seen::WaitingHere)
    );
    assert_eq!(
        awaited(&homes, &gated.gate),
        BTreeSet::from([agents::path_key(&claude_main(&homes))])
    );
    assert!(targets(&homes, &gated.gate, &ledger).is_empty());
}

fn computers_doc(level: &str, kind: Kind, name: &str, device: &str) -> String {
    let body = doc(level, kind, name, "Words.\n");
    tisty_core::agents::meant_for(&body, Some(&DeviceId(device.into()))).unwrap()
}

#[test]
fn two_computers_each_with_its_own_claude_file_never_write_each_others() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        (
            "a".to_string(),
            computers_doc("claude", Kind::Rule, "CLAUDE.md", ME),
        ),
        (
            "b".to_string(),
            computers_doc("claude", Kind::Rule, "CLAUDE.md", "dev_there"),
        ),
    ];
    let ledger = consented();
    let gated = gated_in(&ledger, &docs, &[("a", ME), ("b", "dev_there")]);
    let placed = targets(&homes, &gated.gate, &ledger);
    let [only] = placed.as_slice() else {
        panic!("{placed:?}");
    };
    assert_eq!(gated.named(&only.files), ["a"]);
    assert!(!only.target.held());
    assert_eq!(
        gated.gate.seen(gated.id("b")),
        Some(agents::Seen::OtherComputer)
    );
    assert!(gated.gate.elsewhere(gated.id("b")));
    assert!(sides(&homes, &gated.gate, gated.id("a")).rivals.is_empty());
}

#[test]
fn a_document_in_another_computers_folder_is_never_a_rival_nor_awaited() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        (
            "a".to_string(),
            doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
        ),
        (
            "b".to_string(),
            computers_doc("claude", Kind::Rule, "CLAUDE.md", "dev_there"),
        ),
    ];
    let mut ledger = consented();
    ledger.wait_all([gated(&ledger, &docs).id("b")]);
    let gated = gated_in(&ledger, &docs, &[("b", "dev_there")]);
    assert!(sides(&homes, &gated.gate, gated.id("a")).rivals.is_empty());
    assert!(awaited(&homes, &gated.gate).is_empty());
    let placed = targets(&homes, &gated.gate, &ledger);
    assert_eq!(placed.len(), 1);
    assert_eq!(gated.named(&placed[0].files), ["a"]);
}

#[test]
fn a_folder_and_a_text_naming_different_computers_place_nothing() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        (
            "a".to_string(),
            computers_doc("claude", Kind::Rule, "CLAUDE.md", "dev_there"),
        ),
        (
            "b".to_string(),
            computers_doc("claude", Kind::Rule, "rules/tone.md", ME),
        ),
    ];
    let ledger = consented();
    let gated = gated_in(&ledger, &docs, &[("a", ME)]);
    assert_eq!(gated.gate.seen(gated.id("a")), Some(agents::Seen::Apart));
    assert_eq!(
        gated.gate.seen(gated.id("b")),
        Some(agents::Seen::Apart),
        "in root with a computer's name"
    );
    assert!(targets(&homes, &gated.gate, &ledger).is_empty());
}

#[test]
fn a_computer_without_the_assistant_writes_nothing_for_it() {
    let tmp = tempfile::tempdir().unwrap();
    put(&tmp.path().join(".codex/AGENTS.md"), "Codex rules.\n");
    let homes = Homes::with(tmp.path(), &[]);
    let docs = vec![
        (
            "a".to_string(),
            doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
        ),
        (
            "b".to_string(),
            doc("codex", Kind::Rule, "AGENTS.md", "Codex.\n"),
        ),
        (
            "c".to_string(),
            doc(GLOBAL, Kind::Skill, "pr/SKILL.md", "pr\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let claude = gated.gate.card_here(gated.id("a")).unwrap();
    assert!(!lands_here(&homes, &Readers::new(), claude));
    let placed = targets(&homes, &gated.gate, &ledger);
    let names: Vec<&str> = placed
        .iter()
        .flat_map(|one| gated.named(&one.files))
        .collect();
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"b") && names.contains(&"c"));
}

#[test]
fn card_at_names_the_rule_or_skill_each_assistant_reads_at_a_path() {
    let (tmp, homes) = seeded();
    let override_md = homes.root("codex").unwrap().join(CODEX_OVERRIDE);
    put(&override_md, "Override.\n");
    let in_claude = |name: &str| homes.root("claude").unwrap().join(name);
    assert_eq!(
        card_at(&homes, &in_claude("CLAUDE.md")),
        Some(("claude", Kind::Rule, "CLAUDE.md".to_string()))
    );
    assert_eq!(
        card_at(&homes, &in_claude("rules/style/tone.md")),
        Some(("claude", Kind::Rule, "rules/style/tone.md".to_string()))
    );
    assert_eq!(
        card_at(&homes, &override_md),
        Some(("codex", Kind::Rule, CODEX_OVERRIDE.to_string()))
    );
    assert_eq!(
        card_at(&homes, &in_claude("skills/pr/SKILL.md")),
        Some(("claude", Kind::Skill, "pr/SKILL.md".to_string()))
    );
    let shared = tmp.path().join(".agents/skills/lint/SKILL.md");
    assert_eq!(
        card_at(&homes, &shared),
        Some(("codex", Kind::Skill, "lint/SKILL.md".to_string()))
    );
}

#[test]
fn card_at_names_nothing_for_what_no_assistant_reads_as_a_rule() {
    let (_tmp, homes) = seeded();
    let claude = homes.root("claude").unwrap();
    for name in [
        "settings.json",
        "projects/repo/memory/MEMORY.md",
        "notes.md",
    ] {
        assert_eq!(card_at(&homes, &claude.join(name)), None, "{name}");
    }
}

#[test]
fn a_relative_folder_named_by_a_variable_counts_as_never_named() {
    let tmp = tempfile::tempdir().unwrap();
    let homes = Homes::with(
        tmp.path(),
        &[
            ("CLAUDE_CONFIG_DIR", Path::new(".claude2")),
            ("CODEX_HOME", &tmp.path().join("codex-here")),
        ],
    );
    assert_eq!(homes.root("claude"), Some(tmp.path().join(".claude")));
    assert_eq!(homes.root("codex"), Some(tmp.path().join("codex-here")));
    assert!(Homes::told(PathBuf::from("home"), []).is_none());
}

#[test]
fn every_assistant_the_app_writes_is_one_whose_folder_the_core_guards() {
    let ids: Vec<&str> = ASSISTANTS.iter().map(|one| one.id).collect();
    assert_eq!(ids, tisty_core::agents::KNOWN);
}

const TISTY_PLUGIN: &str =
    r#"{"version":2,"plugins":{"tisty@rgdevment":[{"scope":"user","version":"1.5.0"}]}}"#;

fn tistys_own(ledger: &mut Ledger) -> Gate {
    ledger.take_tisty_skills(true);
    let mut gate = gated(ledger, &[]).gate;
    let body = doc_of(GLOBAL, Kind::Skill, "tisty/SKILL.md", b"Tisty.\n").unwrap();
    gate.admit_builtins(
        ledger,
        &[agents::Bundled {
            skill: "tisty".into(),
            name: "tisty/SKILL.md".into(),
            body,
        }],
    );
    gate
}

fn shipped_to(homes: &Homes, gate: &Gate, ledger: &Ledger) -> Vec<String> {
    targets(homes, gate, ledger)
        .into_iter()
        .filter(|one| one.target.shipped())
        .map(|one| one.target.assistant)
        .collect()
}

#[test]
fn tistys_own_skills_reach_every_agent_and_the_shared_folder_once() {
    let (_tmp, homes) = seeded();
    let mut ledger = consented();
    let gate = tistys_own(&mut ledger);
    let mut reached = shipped_to(&homes, &gate, &ledger);
    reached.sort();
    assert_eq!(reached.len(), 2, "{reached:?}");
    assert!(reached.contains(&"claude".to_string()));
}

#[test]
fn claude_codes_tisty_plugin_no_longer_keeps_tistys_copies_out_of_its_folder() {
    let (tmp, homes) = seeded();
    put(
        &tmp.path().join(".claude/plugins/installed_plugins.json"),
        TISTY_PLUGIN,
    );
    let mut ledger = consented();
    let gate = tistys_own(&mut ledger);
    assert_eq!(homes.plugin_brings_hooks(), Ok(true));
    let mut reached = shipped_to(&homes, &gate, &ledger);
    reached.sort();
    assert_eq!(reached.len(), 2, "{reached:?}");
    assert!(reached.contains(&"claude".to_string()));
}

#[test]
fn a_plugin_turned_off_installed_for_one_project_or_unreadable_brings_no_hooks() {
    let (tmp, homes) = seeded();
    let installed = tmp.path().join(".claude/plugins/installed_plugins.json");
    let settings = tmp.path().join(".claude/settings.json");
    assert_eq!(
        homes.plugin_brings_hooks(),
        Ok(false),
        "no records, no plugin"
    );

    put(&installed, TISTY_PLUGIN);
    put(&settings, r#"{"enabledPlugins":{"tisty@rgdevment":false}}"#);
    assert_eq!(homes.plugin_brings_hooks(), Ok(false), "turned off");

    put(&settings, r#"{"enabledPlugins":{"tisty@rgdevment":true}}"#);
    assert_eq!(homes.plugin_brings_hooks(), Ok(true));

    put(&installed, &TISTY_PLUGIN.replace("\"user\"", "\"project\""));
    assert_eq!(homes.plugin_brings_hooks(), Ok(false), "one project only");

    put(&installed, &TISTY_PLUGIN.replace("tisty@", "other@"));
    assert_eq!(homes.plugin_brings_hooks(), Ok(false), "another plugin");

    put(
        &installed,
        &TISTY_PLUGIN.replace("tisty@rgdevment", "tisty@team/m~1"),
    );
    put(&settings, r#"{"enabledPlugins":{"tisty@team/m~1":false}}"#);
    assert_eq!(
        homes.plugin_brings_hooks(),
        Ok(false),
        "turned off, whatever its key holds"
    );

    put(&installed, "not json");
    assert_eq!(homes.plugin_brings_hooks(), Err(installed.clone()));
}

#[test]
fn without_their_own_yes_no_target_carries_them_and_with_it_agents_yes_is_not_needed() {
    let (tmp, homes) = seeded();
    put(
        &tmp.path().join(".claude/plugins/installed_plugins.json"),
        TISTY_PLUGIN,
    );
    let mut ledger = consented();
    let switched_off = gated(&ledger, &[]).gate;
    assert!(shipped_to(&homes, &switched_off, &ledger).is_empty());
    ledger.consent(false);
    let skills_alone = tistys_own(&mut ledger);
    let reached = shipped_to(&homes, &skills_alone, &ledger);
    assert_eq!(reached.len(), 2, "{reached:?}");
    assert!(
        reached.contains(&"claude".to_string()),
        "the plugin does not count"
    );
}

fn skill(level: &str) -> String {
    doc(level, Kind::Skill, "pr/SKILL.md", "pr\n")
}

fn claude_skill(placed: &[Placed], homes: &Homes) -> Vec<Placed> {
    let at = homes.root("claude").unwrap().join("skills/pr/SKILL.md");
    placed
        .iter()
        .filter(|one| one.target.at == at)
        .cloned()
        .collect()
}

#[test]
fn one_skill_brought_twice_in_the_same_place_is_written_once_from_the_smaller_id() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        ("b".to_string(), skill("claude")),
        ("a".to_string(), skill("claude")),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);

    let written = claude_skill(&targets(&homes, &gated.gate, &ledger), &homes);

    let [one] = written.as_slice() else {
        panic!("{written:?}");
    };
    assert_eq!(gated.named(&one.files), ["a"]);
    assert!(!one.target.held());
}

#[test]
fn a_skill_with_a_real_rival_is_still_held() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        ("a".to_string(), skill("claude")),
        ("b".to_string(), skill(GLOBAL)),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);

    let written = claude_skill(&targets(&homes, &gated.gate, &ledger), &homes);

    let [one] = written.as_slice() else {
        panic!("{written:?}");
    };
    assert!(one.target.held());
    assert_eq!(one.files.len(), 2);
}

fn side_of(
    homes: &Homes,
    gated: &super::gated::Gated,
    file: &str,
    other: &str,
) -> (Vec<(String, String)>, String) {
    let sides = sides(homes, &gated.gate, gated.id(file));
    let wanted = gated.id(other).to_string();
    let side = sides
        .rivals
        .iter()
        .find(|(_, files)| files.contains(&wanted))
        .map(|(side, _)| side.clone())
        .expect("the other document is a rival");
    (sides.places, side)
}

fn choose_over(ledger: &mut Ledger, places: &[(String, String)], side: &str) {
    for (place, over) in places {
        ledger.choose(place, side, [over.clone()]);
    }
}

#[test]
fn a_recorded_choice_wins_over_what_was_written_and_puts_the_other_aside() {
    let (_tmp, homes) = seeded();
    let docs = twice();
    let mut ledger = consented();
    written(&mut ledger, &homes, &docs, &["a"]);
    let (place, side) = side_of(&homes, &gated(&ledger, &docs), "a", "b");
    choose_over(&mut ledger, &place, &side);
    let gated = gated(&ledger, &docs);

    let placed = targets(&homes, &gated.gate, &ledger);

    let claude = placed
        .iter()
        .find(|one| one.target.at == claude_main(&homes))
        .unwrap();
    assert_eq!(gated.named(&claude.files), ["b"]);
    assert!(!claude.target.held());
    assert_eq!(
        stance(&homes, &gated.gate, &ledger, gated.id("b")),
        Stance::Goes
    );
    assert_eq!(
        stance(&homes, &gated.gate, &ledger, gated.id("a")),
        Stance::Aside
    );
}

#[test]
fn a_document_disjoint_from_what_was_written_never_takes_over_even_alone() {
    let (_tmp, homes) = seeded();
    let docs = vec![(
        "a".to_string(),
        doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
    )];
    let mut ledger = consented();
    ledger.applied_to(&claude_main(&homes), ["gone-document".to_string()]);
    let gated = gated(&ledger, &docs);

    let placed = targets(&homes, &gated.gate, &ledger);

    let claude = placed
        .iter()
        .find(|one| one.target.at == claude_main(&homes))
        .unwrap();
    assert!(claude.target.held());
    assert_eq!(
        stance(&homes, &gated.gate, &ledger, gated.id("a")),
        Stance::Asks
    );
}

#[test]
fn with_nothing_written_one_side_goes_and_several_ask() {
    let (_tmp, homes) = seeded();
    let ledger = consented();
    let alone = vec![(
        "a".to_string(),
        doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
    )];
    let one = gated(&ledger, &alone);
    assert_eq!(
        stance(&homes, &one.gate, &ledger, one.id("a")),
        Stance::Goes
    );

    let docs = twice();
    let several = gated(&ledger, &docs);
    assert_eq!(
        stance(&homes, &several.gate, &ledger, several.id("a")),
        Stance::Asks
    );
    assert_eq!(
        stance(&homes, &several.gate, &ledger, several.id("b")),
        Stance::Asks
    );
}

#[test]
fn a_written_side_with_a_newcomer_asks_on_both_sides_until_one_is_chosen() {
    let (_tmp, homes) = seeded();
    let docs = twice();
    let mut ledger = consented();
    written(&mut ledger, &homes, &docs, &["b"]);
    let gated = gated(&ledger, &docs);

    assert_eq!(
        stance(&homes, &gated.gate, &ledger, gated.id("b")),
        Stance::Asks
    );
    assert_eq!(
        stance(&homes, &gated.gate, &ledger, gated.id("a")),
        Stance::Asks
    );
}

#[test]
fn a_choice_made_over_the_other_side_stands_and_one_made_over_nobody_else_does_not() {
    let (_tmp, homes) = seeded();
    let docs = twice();
    let mut ledger = consented();
    let (place, side) = side_of(&homes, &gated(&ledger, &docs), "a", "b");
    choose_over(&mut ledger, &place, &side);
    let chosen = gated(&ledger, &docs);
    assert_eq!(
        stance(&homes, &chosen.gate, &ledger, chosen.id("b")),
        Stance::Goes
    );
    assert_eq!(
        stance(&homes, &chosen.gate, &ledger, chosen.id("a")),
        Stance::Aside
    );

    let mut forgotten = consented();
    for (place, _) in &place {
        forgotten.choose(place, &side, Vec::<String>::new());
    }
    let unweighed = gated(&forgotten, &docs);
    assert_eq!(
        stance(&homes, &unweighed.gate, &forgotten, unweighed.id("b")),
        Stance::Asks
    );
    assert_eq!(
        stance(&homes, &unweighed.gate, &forgotten, unweighed.id("a")),
        Stance::Asks
    );
}

#[test]
fn a_global_skill_put_aside_in_claude_keeps_writing_in_the_shared_folder() {
    let (_tmp, homes) = seeded();
    let docs = vec![
        ("a".to_string(), skill("claude")),
        ("b".to_string(), skill(GLOBAL)),
    ];
    let mut ledger = consented();
    let (place, side) = side_of(&homes, &gated(&ledger, &docs), "b", "a");
    choose_over(&mut ledger, &place, &side);
    let gated = gated(&ledger, &docs);

    let placed = targets(&homes, &gated.gate, &ledger);

    let in_claude = claude_skill(&placed, &homes);
    assert_eq!(gated.named(&in_claude[0].files), ["a"]);
    let shared = homes
        .root("codex")
        .unwrap()
        .parent()
        .unwrap()
        .join(".agents/skills/pr/SKILL.md");
    let in_shared = placed.iter().find(|one| one.target.at == shared).unwrap();
    assert_eq!(gated.named(&in_shared.files), ["b"]);
    assert!(!in_shared.target.held());
}

fn home_of(folders: &[&str]) -> (tempfile::TempDir, Homes) {
    let tmp = tempfile::tempdir().unwrap();
    for one in folders {
        std::fs::create_dir_all(tmp.path().join("home").join(one)).unwrap();
    }
    let homes = Homes::with(&tmp.path().join("home"), &[]);
    (tmp, homes)
}

fn landings_of(homes: &Homes, level: &str) -> Vec<(String, PathBuf)> {
    let docs = vec![(
        "a".to_string(),
        doc(level, Kind::Skill, "pdf/SKILL.md", "pdf\n"),
    )];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let mut all: Vec<(String, PathBuf)> = targets(homes, &gated.gate, &ledger)
        .into_iter()
        .map(|one| (one.target.assistant, one.target.at))
        .collect();
    all.sort();
    all
}

#[test]
fn a_global_skill_with_cursor_and_codex_lands_once_in_the_shared_folder_owned_by_codex() {
    let (tmp, homes) = home_of(&[".cursor", ".codex"]);
    let home = tmp.path().join("home");
    assert_eq!(
        landings_of(&homes, GLOBAL),
        [(
            "codex".to_string(),
            home.join(".agents/skills/pdf/SKILL.md")
        )]
    );
    assert!(!home.join(".cursor/skills").exists());
}

#[test]
fn a_global_skill_with_only_cursor_and_claude_lands_in_the_shared_folder_and_claudes() {
    let (tmp, homes) = home_of(&[".cursor", ".claude"]);
    let home = tmp.path().join("home");
    assert_eq!(
        landings_of(&homes, GLOBAL),
        [
            (
                "claude".to_string(),
                home.join(".claude/skills/pdf/SKILL.md")
            ),
            (
                "cursor".to_string(),
                home.join(".agents/skills/pdf/SKILL.md")
            ),
        ]
    );
}

#[test]
fn a_global_skill_with_only_claude_lands_only_in_claudes_folder() {
    let (tmp, homes) = home_of(&[".claude"]);
    assert_eq!(
        landings_of(&homes, GLOBAL),
        [(
            "claude".to_string(),
            tmp.path().join("home/.claude/skills/pdf/SKILL.md")
        )]
    );
}

#[test]
fn a_cursor_level_skill_still_lands_in_cursors_own_folder() {
    let (tmp, homes) = home_of(&[".cursor", ".codex"]);
    assert_eq!(
        landings_of(&homes, "cursor"),
        [(
            "cursor".to_string(),
            tmp.path().join("home/.cursor/skills/pdf/SKILL.md")
        )]
    );
}

#[test]
fn cursor_reads_the_shared_skills_folder_with_the_others() {
    let (tmp, homes) = home_of(&[".cursor", ".codex", ".gemini"]);
    let shared = tmp.path().join("home/.agents/skills/pdf/SKILL.md");
    let readers = readers_of(&homes, &shared, "codex");
    assert!(readers.contains(&"cursor"), "{readers:?}");
    assert!(readers.contains(&"gemini"), "{readers:?}");
}

#[test]
fn cursor_twin_maps_a_file_in_cursors_skills_to_its_shared_copy_and_nothing_else() {
    let (tmp, homes) = home_of(&[".cursor", ".codex"]);
    let home = tmp.path().join("home");
    assert_eq!(
        cursor_twin(&homes, &home.join(".cursor/skills/pdf/scripts/x.py")),
        Some((
            home.join(".cursor/skills/pdf"),
            home.join(".agents/skills/pdf/scripts/x.py")
        ))
    );
    assert_eq!(
        cursor_twin(&homes, &home.join(".agents/skills/pdf/SKILL.md")),
        None
    );
    assert_eq!(cursor_twin(&homes, &home.join(".cursor/AGENTS.md")), None);
    assert_eq!(cursor_twin(&homes, &home.join(".cursor/skills")), None);
}

#[test]
fn only_a_global_skill_is_left_for_the_shared_folder_in_cursors() {
    let (tmp, homes) = home_of(&[".cursor", ".codex"]);
    let home = tmp.path().join("home");
    let at = home.join(".cursor/skills/pdf/SKILL.md");
    assert!(left_for_shared(
        &homes,
        &card(GLOBAL, Kind::Skill, "pdf/SKILL.md"),
        &at
    ));
    assert!(!left_for_shared(
        &homes,
        &card("cursor", Kind::Skill, "pdf/SKILL.md"),
        &at
    ));
    assert!(!left_for_shared(
        &homes,
        &card(GLOBAL, Kind::Rule, "pdf.md"),
        &at
    ));
    let elsewhere = home.join(".claude/skills/pdf/SKILL.md");
    assert!(!left_for_shared(
        &homes,
        &card(GLOBAL, Kind::Skill, "pdf/SKILL.md"),
        &elsewhere
    ));
}

fn fenced(tmp: &Path, told: &[(&'static str, &Path)]) -> Homes {
    let root = tmp.join("distro");
    let home = root.join("home").join("mario");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    Homes {
        fence: Some(root),
        ..Homes::with(&home, told)
    }
}

#[test]
fn a_home_outside_the_distro_root_has_no_homes_there() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("distro");
    assert!(Homes::in_distro(&root.join("home").join("mario"), &root).is_some());
    assert!(Homes::in_distro(&tmp.path().join("elsewhere"), &root).is_none());
    assert!(Homes::in_distro(Path::new("relative"), Path::new("relative")).is_none());
}

// The process's own variables name this computer's folders, never the distro's.
#[test]
fn a_distros_homes_never_read_the_variables_of_this_process() {
    const CHILD: &str = "TISTY_TEST_DISTRO_CHILD";
    let tmp = tempfile::tempdir().unwrap();
    let base = std::env::var_os(CHILD).map_or_else(|| tmp.path().to_path_buf(), PathBuf::from);
    let root = base.join("distro");
    let home = root.join("home").join("mario");
    let elsewhere = base.join("elsewhere");
    if std::env::var_os(CHILD).is_none() {
        let name =
            "wiring::agents::tests::a_distros_homes_never_read_the_variables_of_this_process";
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture"])
            .env(CHILD, tmp.path())
            .env("CLAUDE_CONFIG_DIR", &elsewhere)
            .env("USERPROFILE", &home)
            .env("HOME", &home)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "{said}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(said.contains("1 passed") || said.contains("ok"), "{said}");
        return;
    }
    let here = Homes::here().unwrap();
    assert_eq!(
        here.root("claude"),
        Some(elsewhere),
        "the variable moves this computer's Claude"
    );
    let distro = Homes::in_distro(&home, &root).unwrap();
    assert_eq!(distro.root("claude"), Some(home.join(".claude")));
    assert!(distro.told.is_empty());
}

#[test]
fn a_distro_target_is_marked_and_nothing_lands_outside_the_fence() {
    let tmp = tempfile::tempdir().unwrap();
    let elsewhere = tmp.path().join("windows-codex");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let homes = fenced(tmp.path(), &[("CODEX_HOME", &elsewhere)]);
    let docs = vec![
        (
            "a".to_string(),
            doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
        ),
        (
            "b".to_string(),
            doc("codex", Kind::Rule, "AGENTS.md", "# Codex\n"),
        ),
        (
            "c".to_string(),
            doc(GLOBAL, Kind::Skill, "pr/SKILL.md", "pr\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    assert!(!placed.is_empty());
    let fence = homes.fence.clone().unwrap();
    for one in &placed {
        assert!(one.target.distro, "{:?}", one.target.at);
        assert!(one.target.at.starts_with(&fence), "{:?}", one.target.at);
    }
    let claude = homes.root("claude").unwrap().join("CLAUDE.md");
    assert!(placed.iter().any(|one| one.target.at == claude));
    assert!(
        !placed
            .iter()
            .any(|one| one.target.assistant == "codex" && one.target.at.starts_with(&elsewhere)),
        "codex moved out of the distro is out of reach"
    );
    assert!(
        !placed
            .iter()
            .any(|one| gated.named(&one.files).contains(&"b"))
    );
}

#[test]
fn a_computers_own_targets_are_not_marked_as_a_distros() {
    let (_tmp, homes) = seeded();
    let docs = vec![(
        "a".to_string(),
        doc("claude", Kind::Rule, "CLAUDE.md", "# Claude\n"),
    )];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    assert!(!placed.is_empty() && placed.iter().all(|one| !one.target.distro));
}

#[test]
fn a_hook_reaches_no_distro() {
    let tmp = tempfile::tempdir().unwrap();
    let homes = fenced(tmp.path(), &[]);
    let trigger = agents::Trigger {
        event: agents::Event::BeforeTool,
        tools: agents::Tools::Shell,
        timeout: 5,
        agents: vec!["claude-code".into()],
    };
    let body = agents::hook_doc("guard.sh", None, &trigger, "exit 2\n").unwrap();
    let mut ledger = consented();
    let (yes, _) = agents::yes_of(&body).unwrap();
    let file = id_of("h");
    ledger.register_hook(&file, yes);
    ledger.take(&file, true);
    let gated = gated(&ledger, &[("h".to_string(), body)]);
    let landed = placed(&homes, &gated.gate, &ledger);
    assert!(landed.is_empty(), "{landed:?}");
}

fn shipped_at(homes: &Homes, gate: &Gate, ledger: &Ledger) -> Vec<(String, PathBuf)> {
    let mut all: Vec<(String, PathBuf)> = targets(homes, gate, ledger)
        .into_iter()
        .filter(|one| one.target.shipped())
        .map(|one| (one.target.assistant, one.target.at))
        .collect();
    all.sort();
    all
}

fn shipped_in(folders: &[&str]) -> (tempfile::TempDir, Homes, Vec<(String, PathBuf)>) {
    let (tmp, homes) = home_of(folders);
    let mut ledger = consented();
    let gate = tistys_own(&mut ledger);
    let at = shipped_at(&homes, &gate, &ledger);
    (tmp, homes, at)
}

#[test]
fn only_opencode_gets_tistys_skills_in_the_shared_folder() {
    let (tmp, homes, at) = shipped_in(&[".config/opencode"]);
    let shared = tmp.path().join("home/.agents/skills/tisty/SKILL.md");
    assert_eq!(at, [("opencode".to_string(), shared.clone())]);
    assert_eq!(readers_of(&homes, &shared, "opencode"), ["opencode"]);
}

#[test]
fn every_shared_only_reader_alone_gets_the_shared_folder_and_names_itself() {
    for (folder, id) in [
        (".config/opencode", "opencode"),
        (".config/kilo", "kilo"),
        (".kilo", "kilo"),
        (".factory", "factory"),
        (".config/amp", "amp"),
        (".qwen", "qwen"),
        (".roo", "roo"),
        (".codeium/windsurf", "windsurf"),
        (".config/devin", "devin"),
        ("AppData/Roaming/devin", "devin"),
    ] {
        let (tmp, homes, at) = shipped_in(&[folder]);
        let shared = tmp.path().join("home/.agents/skills/tisty/SKILL.md");
        assert_eq!(at, [(id.to_string(), shared.clone())], "{folder}");
        assert_eq!(readers_of(&homes, &shared, id), [id], "{folder}");
    }
}

#[test]
fn kiro_and_cline_alone_get_a_folder_of_their_own_and_the_shared_one_stays_untouched() {
    for (folder, id) in [(".kiro", "kiro"), (".cline", "cline")] {
        let (tmp, homes, at) = shipped_in(&[folder]);
        let own = tmp
            .path()
            .join("home")
            .join(folder)
            .join("skills/tisty/SKILL.md");
        assert_eq!(at, [(id.to_string(), own.clone())], "{folder}");
        assert_eq!(readers_of(&homes, &own, id), [id], "{folder}");
        assert!(!tmp.path().join("home/.agents").exists());
    }
}

#[test]
fn antigravity_lands_in_its_config_folder_and_owns_it_even_beside_gemini() {
    for folder in [".gemini/config", ".gemini/antigravity"] {
        let (tmp, homes, at) = shipped_in(&[folder]);
        let home = tmp.path().join("home");
        let own = home.join(folder).join("skills/tisty/SKILL.md");
        assert!(homes.detected().iter().any(|one| one.id == "gemini"));
        assert!(
            at.contains(&("antigravity".to_string(), own.clone())),
            "{folder}: {at:?}"
        );
        assert!(
            at.contains(&(
                "gemini".to_string(),
                home.join(".agents/skills/tisty/SKILL.md")
            )),
            "{folder}: {at:?}"
        );
        let (owner, root) = owner_any(&homes, &own).unwrap();
        assert_eq!(owner, "antigravity", "{folder}");
        assert_eq!(root, home.join(folder));
        assert_eq!(readers_of(&homes, &own, "antigravity"), ["antigravity"]);
    }
}

#[test]
fn geminis_own_folder_is_still_geminis_when_antigravity_is_absent() {
    let (tmp, homes) = home_of(&[".gemini"]);
    let at = tmp.path().join("home/.gemini/skills/x/SKILL.md");
    assert_eq!(owner_any(&homes, &at).unwrap().0, "gemini");
}

#[test]
fn a_copy_stays_its_agents_to_take_away_after_the_agents_folder_is_gone() {
    let (tmp, homes) = home_of(&[]);
    let home = tmp.path().join("home");
    let owner = |rel: &str| owner_any(&homes, &home.join(rel)).unwrap().0;
    assert_eq!(owner(".kiro/skills/tisty/SKILL.md"), "kiro");
    assert_eq!(owner(".cline/skills/tisty/SKILL.md"), "cline");
    assert_eq!(owner(".gemini/config/skills/tisty/SKILL.md"), "antigravity");
    assert_eq!(owner(".agents/skills/tisty/SKILL.md"), "codex");
}

#[test]
fn a_shared_copy_with_only_a_shared_only_reader_left_belongs_to_that_reader() {
    let (tmp, homes) = home_of(&[".config/opencode"]);
    let at = tmp.path().join("home/.agents/skills/tisty/SKILL.md");
    assert_eq!(owner_any(&homes, &at).unwrap().0, "opencode");
}

#[test]
fn codex_and_opencode_share_one_copy_owned_by_codex_that_both_read() {
    let (tmp, homes, at) = shipped_in(&[".codex", ".config/opencode"]);
    let shared = tmp.path().join("home/.agents/skills/tisty/SKILL.md");
    assert_eq!(at, [("codex".to_string(), shared.clone())]);
    let readers = readers_of(&homes, &shared, "codex");
    assert!(
        readers.contains(&"codex") && readers.contains(&"opencode"),
        "{readers:?}"
    );
    assert_eq!(owner_any(&homes, &shared).unwrap().0, "codex");
}

#[test]
fn readers_of_a_shared_copy_lists_every_shared_only_reader_found() {
    let (tmp, homes) = home_of(&[".codex", ".config/opencode", ".roo", ".kiro"]);
    let home = tmp.path().join("home");
    let shared = home.join(".agents/skills/tisty/SKILL.md");
    let readers = readers_of(&homes, &shared, "codex");
    for id in ["codex", "opencode", "roo"] {
        assert!(readers.contains(&id), "{id}: {readers:?}");
    }
    assert!(!readers.contains(&"kiro"), "{readers:?}");
    assert_eq!(
        readers_of(&homes, &home.join(".kiro/skills/tisty/SKILL.md"), "kiro"),
        ["kiro"]
    );
    assert!(readers_of(&homes, &home.join(".somewhere/skills/x/SKILL.md"), "nobody").is_empty());
}

#[test]
fn a_persons_global_skill_lands_for_a_shared_only_reader_alone_and_it_owns_the_copy() {
    for (folders, owner) in [
        (&[".config/opencode"][..], "opencode"),
        (&[".qwen"], "qwen"),
        (&[".roo", ".qwen", ".factory"], "factory"),
    ] {
        let (tmp, homes) = home_of(folders);
        let shared = tmp.path().join("home/.agents/skills/pdf/SKILL.md");
        assert_eq!(
            landings_of(&homes, GLOBAL),
            [(owner.to_string(), shared.clone())],
            "{folders:?}"
        );
        assert_eq!(readers_of(&homes, &shared, owner)[0], owner, "{folders:?}");
    }
}

#[test]
fn a_persons_global_skill_lands_for_no_dedicated_reader() {
    for folder in [".kiro", ".cline", ".gemini/antigravity"] {
        let (tmp, homes) = home_of(&[folder]);
        let landed: Vec<(String, PathBuf)> = landings_of(&homes, GLOBAL)
            .into_iter()
            .filter(|(assistant, _)| assistant != "gemini")
            .collect();
        assert!(landed.is_empty(), "{folder}: {landed:?}");
        assert!(!tmp.path().join("home/.kiro/skills").exists(), "{folder}");
        assert!(!tmp.path().join("home/.cline/skills").exists(), "{folder}");
    }
}

#[test]
fn a_global_skill_beside_a_classic_reader_and_a_shared_only_one_lands_once_owned_by_the_classic() {
    let (tmp, homes) = home_of(&[".config/opencode", ".kiro", ".codex"]);
    assert_eq!(
        landings_of(&homes, GLOBAL),
        [(
            "codex".to_string(),
            tmp.path().join("home/.agents/skills/pdf/SKILL.md")
        )]
    );
}

#[test]
fn a_skill_of_the_codex_or_harness_level_lands_in_the_shared_folder_for_a_shared_only_reader_alone()
{
    for level in ["codex", "dsh"] {
        let (tmp, homes) = home_of(&[".config/opencode"]);
        assert_eq!(
            landings_of(&homes, level),
            [(
                "opencode".to_string(),
                tmp.path().join("home/.agents/skills/pdf/SKILL.md")
            )],
            "{level}"
        );
    }
}

#[test]
fn a_rule_of_the_codex_level_lands_nowhere_for_a_shared_only_reader_alone() {
    let (tmp, homes) = home_of(&[".config/opencode"]);
    let docs = vec![(
        "a".to_string(),
        doc("codex", Kind::Rule, "AGENTS.md", "Rules.\n"),
    )];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    assert!(targets(&homes, &gated.gate, &ledger).is_empty());
    assert!(!tmp.path().join("home/.codex").exists());
    assert!(!tmp.path().join("home/.agents").exists());
}

#[test]
fn tistys_skills_beside_a_shared_only_reader_alone_land_once_in_the_shared_folder() {
    let (tmp, _homes, at) = shipped_in(&[".config/opencode", ".kiro"]);
    let home = tmp.path().join("home");
    assert_eq!(
        at,
        [
            ("kiro".to_string(), home.join(".kiro/skills/tisty/SKILL.md")),
            (
                "opencode".to_string(),
                home.join(".agents/skills/tisty/SKILL.md")
            ),
        ]
    );
}

#[test]
fn tistys_skills_reach_every_dedicated_reader_and_the_shared_folder_once_beside_a_shared_only_one()
{
    let (tmp, _homes, at) = shipped_in(&[".config/opencode", ".kiro", ".cline", ".roo"]);
    let home = tmp.path().join("home");
    let shared = home.join(".agents/skills/tisty/SKILL.md");
    let in_shared: Vec<&String> = at
        .iter()
        .filter(|(_, file)| *file == shared)
        .map(|(who, _)| who)
        .collect();
    assert_eq!(in_shared, ["opencode"], "{at:?}");
    for (who, folder) in [("kiro", ".kiro"), ("cline", ".cline")] {
        let own = home.join(folder).join("skills/tisty/SKILL.md");
        assert!(at.contains(&(who.to_string(), own)), "{at:?}");
    }
    assert_eq!(at.len(), 3, "{at:?}");
}

#[test]
fn owner_and_card_of_a_file_in_the_shared_folder_are_the_shared_only_reader_here() {
    let (tmp, homes) = home_of(&[".roo", ".qwen"]);
    let home = tmp.path().join("home");
    let shared = home.join(".agents/skills/lint/SKILL.md");
    let (owner, root) = owner_of(&homes, &shared).unwrap();
    assert_eq!(owner, "qwen");
    assert_eq!(root, homes.shared());
    assert_eq!(
        card_at(&homes, &shared),
        Some(("codex", Kind::Skill, "lint/SKILL.md".to_string()))
    );
    assert_eq!(
        card_at(&homes, &home.join(".agents/skills/lint/notes.md")),
        Some(("codex", Kind::Skill, "lint/notes.md".to_string()))
    );
    assert_eq!(
        card_at(&homes, &home.join(".agents/other/lint/SKILL.md")),
        None
    );
}

#[test]
fn owner_and_card_of_a_file_in_the_shared_folder_are_nothing_for_a_dedicated_reader_alone() {
    let (tmp, homes) = home_of(&[".kiro"]);
    let shared = tmp.path().join("home/.agents/skills/lint/SKILL.md");
    assert_eq!(owner_of(&homes, &shared), None);
    assert_eq!(card_at(&homes, &shared), None);
}

#[test]
fn the_classic_reader_still_owns_a_shared_file_beside_a_shared_only_one() {
    let (tmp, homes) = home_of(&[".config/opencode", ".codex"]);
    let shared = tmp.path().join("home/.agents/skills/lint/SKILL.md");
    assert_eq!(owner_of(&homes, &shared).unwrap().0, "codex");
    assert_eq!(
        card_at(&homes, &shared),
        Some(("codex", Kind::Skill, "lint/SKILL.md".to_string()))
    );
}

fn shared_skill_spots(homes: &Homes) -> Vec<Spot> {
    spots_here(homes)
        .into_iter()
        .filter(|one| one.kind == Kind::Skill && one.at == homes.shared().join("skills"))
        .collect()
}

#[test]
fn spots_here_adds_the_shared_skills_folder_for_shared_only_readers_alone() {
    let (tmp, homes) = home_of(&[".config/opencode"]);
    let all = shared_skill_spots(&homes);
    let [one] = all.as_slice() else {
        panic!("{all:?}");
    };
    assert_eq!(one.assistant, "codex");
    assert_eq!(one.at, tmp.path().join("home/.agents/skills"));
    assert!(one.name.is_empty());
}

#[test]
fn spots_here_does_not_repeat_the_shared_skills_folder_beside_a_classic_reader() {
    for folders in [&[".codex"][..], &[".codex", ".config/opencode"]] {
        let (_tmp, homes) = home_of(folders);
        let all = shared_skill_spots(&homes);
        let [one] = all.as_slice() else {
            panic!("{folders:?}: {all:?}");
        };
        assert_eq!(one.assistant, "codex", "{folders:?}");
    }
}

#[test]
fn spots_here_is_empty_without_agents_and_has_no_shared_folder_for_a_dedicated_reader() {
    let (_tmp, homes) = home_of(&[]);
    assert!(spots_here(&homes).is_empty());
    let (_tmp, homes) = home_of(&[".kiro"]);
    assert!(shared_skill_spots(&homes).is_empty());
}

#[test]
fn readers_here_lists_the_shared_only_owner_only_when_no_classic_reader_is_here() {
    let (_tmp, homes) = home_of(&[".config/opencode"]);
    assert_eq!(readers_here(&homes, &Readers::new()), ["opencode"]);

    let (_tmp, homes) = home_of(&[".kiro"]);
    assert!(readers_here(&homes, &Readers::new()).is_empty());

    let (_tmp, homes) = home_of(&[".codex", ".config/opencode"]);
    assert_eq!(readers_here(&homes, &Readers::new()), ["codex"]);

    let (_tmp, homes) = home_of(&[]);
    assert!(readers_here(&homes, &Readers::new()).is_empty());
}

#[test]
fn a_global_skill_of_a_person_with_codex_lands_once_beside_a_reader() {
    let (tmp, homes) = home_of(&[".codex", ".config/opencode", ".kiro"]);
    assert_eq!(
        landings_of(&homes, GLOBAL),
        [(
            "codex".to_string(),
            tmp.path().join("home/.agents/skills/pdf/SKILL.md")
        )]
    );
}

#[test]
fn nothing_shipped_lands_outside_the_distro_and_readers_inside_it_are_served() {
    let tmp = tempfile::tempdir().unwrap();
    let elsewhere = tmp.path().join("windows-agents");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let homes = fenced(tmp.path(), &[]);
    let home = homes.home().to_path_buf();
    std::fs::remove_dir_all(home.join(".codex")).unwrap();
    std::fs::create_dir_all(home.join(".config/opencode")).unwrap();
    std::fs::create_dir_all(home.join(".kiro")).unwrap();
    let mut ledger = consented();
    let gate = tistys_own(&mut ledger);
    let at = shipped_at(&homes, &gate, &ledger);
    let fence = homes.fence.clone().unwrap();
    assert!(at.iter().all(|(_, at)| at.starts_with(&fence)), "{at:?}");
    assert!(at.iter().any(|(who, _)| who == "kiro"), "{at:?}");
    assert!(at.iter().any(|(who, _)| who == "opencode"), "{at:?}");

    let out = Homes {
        told: [("DSH_AGENTS_HOME", elsewhere.clone())]
            .into_iter()
            .collect(),
        ..homes.clone()
    };
    let at = shipped_at(&out, &gate, &ledger);
    assert!(at.iter().all(|(_, at)| at.starts_with(&fence)), "{at:?}");
    assert!(!at.iter().any(|(who, _)| who == "opencode"), "{at:?}");
    assert!(at.iter().any(|(who, _)| who == "kiro"), "{at:?}");
    assert!(!elsewhere.join("skills").exists());
}

#[test]
fn a_reader_outside_the_fence_is_not_detected() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tmp.path().join("outside-home");
    for folder in [".config/opencode", ".kiro", ".gemini/config"] {
        std::fs::create_dir_all(outside.join(folder)).unwrap();
    }
    let homes = Homes {
        fence: Some(tmp.path().join("distro")),
        ..Homes::with(&outside, &[])
    };
    assert!(skill_readers::detected_shared_all(&homes).is_empty());
    assert!(skill_readers::detected_shared(&homes).is_none());
    assert!(skill_readers::detected_dedicated(&homes).is_empty());
    assert!(
        skill_readers::dedicated_owner(&homes, &outside.join(".kiro/skills/x/SKILL.md")).is_none()
    );
    let free = Homes::with(&outside, &[]);
    assert_eq!(skill_readers::detected_shared_all(&free), ["opencode"]);
    assert_eq!(skill_readers::detected_shared(&free), Some("opencode"));
    let found: Vec<&str> = skill_readers::detected_dedicated(&free)
        .into_iter()
        .map(|(id, _, _)| id)
        .collect();
    assert_eq!(found, ["kiro", "antigravity"]);
}

#[test]
fn the_reader_ids_are_known_and_a_stranger_is_not() {
    for id in [
        "opencode",
        "kilo",
        "factory",
        "amp",
        "qwen",
        "roo",
        "windsurf",
        "devin",
        "kiro",
        "cline",
        "antigravity",
    ] {
        assert_eq!(skill_readers::reader_id(id), Some(id));
    }
    assert_eq!(skill_readers::reader_id("claude"), None);
    assert_eq!(skill_readers::reader_id(""), None);
}

#[test]
fn the_first_folder_found_of_a_reader_with_two_is_its_root() {
    let (tmp, homes) = home_of(&[
        ".kilo",
        ".config/kilo",
        ".gemini/antigravity",
        ".gemini/config",
    ]);
    let home = tmp.path().join("home");
    assert_eq!(skill_readers::detected_shared_all(&homes), ["kilo"]);
    let dedicated = skill_readers::detected_dedicated(&homes);
    assert_eq!(dedicated.len(), 1);
    assert_eq!(dedicated[0].1, home.join(".gemini/config"));
    assert_eq!(dedicated[0].2, home.join(".gemini/config/skills"));
    assert_eq!(
        skill_readers::dedicated_owner(&homes, &home.join(".gemini/antigravity/skills/x")),
        Some(("antigravity", home.join(".gemini/antigravity")))
    );
    assert_eq!(
        skill_readers::dedicated_owner(&homes, &home.join(".gemini/config/other/x")),
        None
    );
}

fn twin(level: &str, name: &str, said: &str) -> String {
    doc(level, Kind::Skill, name, said)
}

fn computers_twin(level: &str, name: &str, said: &str) -> String {
    tisty_core::agents::meant_for(&twin(level, name, said), Some(&DeviceId(ME.into()))).unwrap()
}

fn twins_of(codex: [&str; 2], dsh: [&str; 2]) -> Vec<(String, String)> {
    vec![
        ("ca".to_string(), twin("codex", "x/SKILL.md", codex[0])),
        ("cb".to_string(), twin("codex", "x/extra.md", codex[1])),
        ("da".to_string(), twin("dsh", "x/SKILL.md", dsh[0])),
        ("db".to_string(), twin("dsh", "x/extra.md", dsh[1])),
    ]
}

fn stances_of(homes: &Homes, gated: &super::gated::Gated, ledger: &Ledger) -> Vec<Stance> {
    ["ca", "cb", "da", "db"]
        .iter()
        .map(|one| stance(homes, &gated.gate, ledger, gated.id(one)))
        .collect()
}

#[test]
fn identical_skill_twins_of_codex_and_the_harness_go_once_with_no_question() {
    let (tmp, homes) = home_of(&[".codex", ".dsh"]);
    let docs = twins_of(["Body\n", "More\n"], ["Body\n", "More\n"]);
    let ledger = consented();
    let gated = gated(&ledger, &docs);

    assert_eq!(stances_of(&homes, &gated, &ledger), [Stance::Goes; 4]);
    let placed = targets(&homes, &gated.gate, &ledger);
    assert_eq!(placed.len(), 2, "{placed:?}");
    for one in &placed {
        assert!(!one.target.held(), "{one:?}");
        assert_eq!(one.files.len(), 1, "{one:?}");
        assert!(["ca", "cb"].contains(&gated.named(&one.files)[0]));
    }
    let shared = tmp.path().join("home/.agents/skills/x");
    assert!(
        placed
            .iter()
            .any(|one| one.target.at == shared.join("SKILL.md"))
    );
    assert!(
        placed
            .iter()
            .any(|one| one.target.at == shared.join("extra.md"))
    );
}

#[test]
fn identical_skill_twins_for_this_computer_go_once_with_no_question() {
    let (_tmp, homes) = home_of(&[".codex", ".dsh"]);
    let docs = vec![
        (
            "ca".to_string(),
            computers_twin("codex", "x/SKILL.md", "Body\n"),
        ),
        (
            "da".to_string(),
            computers_twin("dsh", "x/SKILL.md", "Body\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated_in(&ledger, &docs, &[("ca", ME), ("da", ME)]);

    for one in ["ca", "da"] {
        assert_eq!(
            stance(&homes, &gated.gate, &ledger, gated.id(one)),
            Stance::Goes
        );
    }
    let placed = targets(&homes, &gated.gate, &ledger);
    assert_eq!(placed.len(), 1, "{placed:?}");
    assert!(!placed[0].target.held());
    assert_eq!(gated.named(&placed[0].files), ["ca"]);
}

#[test]
fn skill_twins_differing_in_one_byte_of_a_secondary_file_still_ask() {
    let (_tmp, homes) = home_of(&[".codex", ".dsh"]);
    let docs = twins_of(["Body\n", "More\n"], ["Body\n", "Mora\n"]);
    let ledger = consented();
    let gated = gated(&ledger, &docs);

    assert_eq!(stances_of(&homes, &gated, &ledger), [Stance::Asks; 4]);
    assert!(
        targets(&homes, &gated.gate, &ledger)
            .iter()
            .any(|one| one.target.held())
    );
}

#[test]
fn skill_twins_with_the_same_words_but_another_mark_still_ask() {
    let (_tmp, homes) = home_of(&[".codex", ".dsh"]);
    let docs = vec![
        ("ca".to_string(), twin("codex", "x/SKILL.md", "Body\n")),
        (
            "da".to_string(),
            twin("dsh", "x/SKILL.md", "\u{feff}Body\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated(&ledger, &docs);

    for one in ["ca", "da"] {
        assert_eq!(
            stance(&homes, &gated.gate, &ledger, gated.id(one)),
            Stance::Asks
        );
    }
}

#[test]
fn skill_twins_for_different_scopes_still_ask() {
    let (_tmp, homes) = home_of(&[".codex", ".dsh"]);
    let docs = vec![
        ("ca".to_string(), twin("codex", "x/SKILL.md", "Body\n")),
        (
            "da".to_string(),
            computers_twin("dsh", "x/SKILL.md", "Body\n"),
        ),
    ];
    let ledger = consented();
    let gated = gated_in(&ledger, &docs, &[("da", ME)]);

    for one in ["ca", "da"] {
        assert_eq!(
            stance(&homes, &gated.gate, &ledger, gated.id(one)),
            Stance::Asks
        );
    }
}

#[test]
fn a_choice_stored_between_codex_and_harness_skills_still_decides_once_they_differ() {
    let (_tmp, homes) = home_of(&[".codex", ".dsh"]);
    let docs = vec![
        ("ca".to_string(), twin("codex", "x/SKILL.md", "Body\n")),
        ("da".to_string(), twin("dsh", "x/SKILL.md", "Other\n")),
    ];
    let mut ledger = consented();
    let (place, side) = side_of(&homes, &gated(&ledger, &docs), "ca", "da");
    choose_over(&mut ledger, &place, &side);
    let chosen = gated(&ledger, &docs);

    assert_eq!(
        stance(&homes, &chosen.gate, &ledger, chosen.id("da")),
        Stance::Goes
    );
    assert_eq!(
        stance(&homes, &chosen.gate, &ledger, chosen.id("ca")),
        Stance::Aside
    );
    let placed = targets(&homes, &chosen.gate, &ledger);
    let [one] = placed.as_slice() else {
        panic!("{placed:?}");
    };
    assert_eq!(chosen.named(&one.files), ["da"]);
    assert!(!one.target.held());
}

#[test]
fn a_codex_skill_lands_in_the_shared_folder_for_the_first_reader_when_codex_is_absent() {
    let (tmp, homes) = home_of(&[".gemini", ".dsh"]);
    let shared = tmp.path().join("home/.agents/skills/pdf/SKILL.md");
    assert_eq!(
        landings_of(&homes, "codex"),
        [("gemini".to_string(), shared.clone())]
    );
    assert_eq!(landings_of(&homes, "dsh"), [("dsh".to_string(), shared)]);
}

#[test]
fn a_codex_rule_has_no_landing_while_codex_is_absent_and_a_skill_none_without_any_reader() {
    let (_tmp, homes) = home_of(&[".gemini"]);
    let rule = card("codex", Kind::Rule, "AGENTS.md");
    assert!(!lands_here(&homes, &Readers::new(), &rule));
    let (_tmp, bare) = home_of(&[".claude"]);
    assert!(!lands_here(
        &bare,
        &Readers::new(),
        &card("codex", Kind::Skill, "pdf/SKILL.md")
    ));
    assert_eq!(
        reader_of(&bare, &card("codex", Kind::Skill, "pdf/SKILL.md")),
        None
    );
    assert_eq!(
        reader_of(&homes, &card("codex", Kind::Skill, "pdf/SKILL.md")),
        Some("gemini")
    );
}

#[test]
fn room_of_names_the_global_folder_and_each_assistant_and_nothing_else() {
    assert_eq!(room_of(GLOBAL), Some(GLOBAL_FOLDER));
    assert_eq!(room_of("codex"), assistant("codex").map(|one| one.name));
    assert_eq!(room_of("kiro"), None);
}

#[test]
fn a_skill_of_codex_or_the_harness_is_own_to_any_target_and_a_rule_only_to_its_level() {
    assert!(own(&card("codex", Kind::Skill, "a/SKILL.md"), "gemini"));
    assert!(own(&card("dsh", Kind::Skill, "a/SKILL.md"), "gemini"));
    assert!(!own(&card("claude", Kind::Skill, "a/SKILL.md"), "gemini"));
    assert!(!own(&card("codex", Kind::Rule, "AGENTS.md"), "gemini"));
    assert!(own(&card("codex", Kind::Rule, "AGENTS.md"), "codex"));
}

fn readers_said_yes(ids: &[&str]) -> Ledger {
    let mut ledger = consented();
    for id in ids {
        ledger.let_read(id, true);
    }
    ledger
}

fn skill_files(files: &[&str]) -> Vec<(String, String)> {
    files
        .iter()
        .enumerate()
        .map(|(n, name)| {
            (
                format!("d{n}"),
                doc(GLOBAL, Kind::Skill, name, &format!("{name}\n")),
            )
        })
        .collect()
}

type Landed = (String, PathBuf, bool);

fn placed_with(homes: &Homes, ledger: &Ledger, files: &[&str]) -> Vec<Landed> {
    let docs = skill_files(files);
    let gated = gated(ledger, &docs);
    let mut all: Vec<Landed> = targets(homes, &gated.gate, ledger)
        .into_iter()
        .map(|one| {
            (
                one.target.assistant.clone(),
                one.target.at.clone(),
                one.target.held(),
            )
        })
        .collect();
    all.sort();
    all
}

fn reached(all: &[Landed], who: &str, at: &Path) -> bool {
    all.iter().any(|(one, to, _)| one == who && to == at)
}

#[test]
fn a_global_skill_reaches_a_dedicated_reader_only_with_its_yes() {
    for (folder, id, own) in [
        (".kiro", "kiro", ".kiro/skills/x/SKILL.md"),
        (".cline", "cline", ".cline/skills/x/SKILL.md"),
        (
            ".gemini/antigravity",
            "antigravity",
            ".gemini/antigravity/skills/x/SKILL.md",
        ),
    ] {
        let (tmp, homes) = home_of(&[folder]);
        let at = tmp.path().join("home").join(own);

        let none = placed_with(&homes, &consented(), &["x/SKILL.md"]);
        assert!(!reached(&none, id, &at), "{folder}: {none:?}");

        let mut no = consented();
        no.let_read(id, false);
        let not_now = placed_with(&homes, &no, &["x/SKILL.md"]);
        assert!(!reached(&not_now, id, &at), "{folder}: {not_now:?}");

        let yes = placed_with(&homes, &readers_said_yes(&[id]), &["x/SKILL.md"]);
        assert!(reached(&yes, id, &at), "{folder}: {yes:?}");
    }
}

#[test]
fn the_yes_of_one_reader_does_not_open_the_folder_of_another() {
    let (tmp, homes) = home_of(&[".kiro", ".cline"]);
    let all = placed_with(&homes, &readers_said_yes(&["kiro"]), &["x/SKILL.md"]);
    let kiro = tmp.path().join("home/.kiro/skills/x/SKILL.md");
    assert!(reached(&all, "kiro", &kiro), "{all:?}");
    assert!(!all.iter().any(|(who, _, _)| who == "cline"), "{all:?}");
}

#[test]
fn a_yes_without_the_computers_consent_opens_nothing() {
    let (_tmp, homes) = home_of(&[".kiro"]);
    let mut ledger = Ledger::fresh("machine-here");
    ledger.let_read("kiro", true);
    let docs = skill_files(&["x/SKILL.md"]);
    let gated = gated(&ledger, &docs);
    assert!(gated.gate.readers().is_empty());
    let skill = card(GLOBAL, Kind::Skill, "x/SKILL.md");
    assert!(!lands_here(&homes, gated.gate.readers(), &skill));
}

#[test]
fn a_reader_that_is_not_installed_gets_nothing_even_with_a_yes() {
    let (_tmp, homes) = home_of(&[".codex"]);
    let ledger = readers_said_yes(&["kiro", "cline"]);
    let all = placed_with(&homes, &ledger, &["x/SKILL.md"]);
    assert!(all.iter().all(|(who, _, _)| who == "codex"), "{all:?}");
}

#[test]
fn a_global_skill_lands_here_for_kiro_alone_only_with_its_yes() {
    let (_tmp, homes) = home_of(&[".kiro"]);
    let skill = card(GLOBAL, Kind::Skill, "x/SKILL.md");
    let said: Readers = ["kiro".to_string()].into();
    assert!(lands_here(&homes, &said, &skill));
    assert!(!lands_here(&homes, &Readers::new(), &skill));
    let other: Readers = ["cline".to_string()].into();
    assert!(!lands_here(&homes, &other, &skill));
    let rule = card(GLOBAL, Kind::Rule, "style.md");
    assert!(!lands_here(&homes, &said, &rule));
}

#[test]
fn readers_here_adds_a_dedicated_reader_only_with_its_yes() {
    let (_tmp, homes) = home_of(&[".kiro", ".cline"]);
    let said: Readers = ["kiro".to_string()].into();
    assert_eq!(readers_here(&homes, &said), ["kiro"]);
    assert!(readers_here(&homes, &Readers::new()).is_empty());
    let (_tmp, homes) = home_of(&[".codex", ".kiro"]);
    assert_eq!(readers_here(&homes, &said), ["codex", "kiro"]);
}

#[test]
fn tistys_skills_do_not_double_for_a_reader_that_said_yes() {
    let (tmp, homes) = home_of(&[".kiro"]);
    let mut ledger = readers_said_yes(&["kiro"]);
    let gate = tistys_own(&mut ledger);
    let at = shipped_at(&homes, &gate, &ledger);
    assert_eq!(
        at,
        [(
            "kiro".to_string(),
            tmp.path().join("home/.kiro/skills/tisty/SKILL.md")
        )]
    );
}

#[test]
fn antigravity_beside_gemini_gets_the_persons_skill_in_its_own_folder_and_owns_it() {
    for folder in [".gemini/config", ".gemini/antigravity"] {
        let (tmp, homes) = home_of(&[folder]);
        let home = tmp.path().join("home");
        let ledger = readers_said_yes(&["antigravity"]);
        let all = placed_with(&homes, &ledger, &["x/SKILL.md"]);
        let own = home.join(folder).join("skills/x/SKILL.md");
        let shared = home.join(".agents/skills/x/SKILL.md");
        assert!(reached(&all, "antigravity", &own), "{folder}: {all:?}");
        assert!(reached(&all, "gemini", &shared), "{folder}: {all:?}");
        assert_eq!(owner_of(&homes, &own).unwrap().0, "antigravity", "{folder}");
        assert_eq!(owner_of(&homes, &shared).unwrap().0, "gemini", "{folder}");
    }
}

fn kiro_with_hand_made_x() -> (tempfile::TempDir, Homes, PathBuf) {
    let (tmp, homes) = home_of(&[".kiro"]);
    let folder = tmp.path().join("home/.kiro/skills/x");
    put(&folder.join("SKILL.md"), "By hand.\n");
    put(&folder.join("extra.sh"), "echo hand\n");
    (tmp, homes, folder)
}

#[test]
fn a_hand_made_skill_folder_holds_every_file_of_the_persons_skill_of_the_same_name() {
    let (_tmp, homes, folder) = kiro_with_hand_made_x();
    let ledger = readers_said_yes(&["kiro"]);
    let all = placed_with(&homes, &ledger, &["x/SKILL.md", "x/scripts/a.py"]);
    let kiro: Vec<&Landed> = all.iter().filter(|(who, _, _)| who == "kiro").collect();
    assert_eq!(kiro.len(), 2, "{all:?}");
    assert!(
        kiro.iter()
            .all(|(_, at, held)| *held && at.starts_with(&folder)),
        "{kiro:?}"
    );
    assert!(
        kiro.iter()
            .any(|(_, at, _)| *at == folder.join("scripts/a.py"))
    );
}

#[test]
fn a_hand_made_folder_of_kiro_holds_nothing_for_claude() {
    let (tmp, homes, _folder) = kiro_with_hand_made_x();
    std::fs::create_dir_all(tmp.path().join("home/.claude")).unwrap();
    let ledger = readers_said_yes(&["kiro"]);
    let all = placed_with(&homes, &ledger, &["x/SKILL.md"]);
    let claude: Vec<&Landed> = all.iter().filter(|(who, _, _)| who == "claude").collect();
    assert_eq!(claude.len(), 1, "{all:?}");
    assert!(claude.iter().all(|(_, _, held)| !*held), "{claude:?}");
}

#[test]
fn a_hand_made_folder_asks_then_keeps_or_gives_way_to_what_the_person_chose() {
    let (_tmp, _homes, folder) = kiro_with_hand_made_x();
    let skill = card(GLOBAL, Kind::Skill, "x/SKILL.md");
    let at = folder.join("SKILL.md");
    let mut ledger = readers_said_yes(&["kiro"]);

    assert_eq!(
        theirs_of(&ledger, &skill, &at, "kiro"),
        Some((folder.clone(), Theirs::Asks))
    );
    assert_eq!(theirs_of(&ledger, &skill, &at, "claude"), None);
    let rule = card(GLOBAL, Kind::Rule, "a.md");
    assert_eq!(theirs_of(&ledger, &rule, &at, "kiro"), None);

    ledger.keep_theirs(&folder, true);
    assert_eq!(
        theirs_of(&ledger, &skill, &at, "kiro"),
        Some((folder.clone(), Theirs::Kept))
    );

    ledger.keep_theirs(&folder, false);
    assert_eq!(theirs_of(&ledger, &skill, &at, "kiro"), None);
}

#[test]
fn an_empty_folder_or_one_tisty_already_wrote_is_no_clash_even_when_kept() {
    let (tmp, _homes) = home_of(&[".kiro"]);
    let folder = tmp.path().join("home/.kiro/skills/x");
    let at = folder.join("SKILL.md");
    let skill = card(GLOBAL, Kind::Skill, "x/SKILL.md");
    let mut ledger = readers_said_yes(&["kiro"]);
    assert_eq!(theirs_of(&ledger, &skill, &at, "kiro"), None);

    std::fs::create_dir_all(&folder).unwrap();
    assert_eq!(theirs_of(&ledger, &skill, &at, "kiro"), None);
    ledger.keep_theirs(&folder, true);
    assert_eq!(theirs_of(&ledger, &skill, &at, "kiro"), None);

    put(&folder.join("extra.sh"), "echo hand\n");
    assert_eq!(
        theirs_of(&ledger, &skill, &at, "kiro"),
        Some((folder.clone(), Theirs::Kept))
    );

    ledger.applied_to(&at, ["d0".to_string()]);
    assert_eq!(theirs_of(&ledger, &skill, &at, "kiro"), None);
}

#[test]
fn a_folder_kept_as_theirs_stops_being_held_once_the_person_deletes_it() {
    let (_tmp, homes, folder) = kiro_with_hand_made_x();
    let mut ledger = readers_said_yes(&["kiro"]);
    ledger.keep_theirs(&folder, true);
    let held = placed_with(&homes, &ledger, &["x/SKILL.md"]);
    assert!(
        held.iter().any(|(who, _, held)| who == "kiro" && *held),
        "{held:?}"
    );

    std::fs::remove_dir_all(&folder).unwrap();
    let free = placed_with(&homes, &ledger, &["x/SKILL.md"]);
    assert!(
        free.iter().any(|(who, _, held)| who == "kiro" && !*held),
        "{free:?}"
    );
}

#[test]
fn only_the_dedicated_agents_meet_their_own_skills() {
    let (tmp, _homes) = home_of(&[".kiro", ".codex"]);
    let shared = tmp.path().join("home/.agents/skills/x/SKILL.md");
    put(&shared, "hand\n");
    let ledger = readers_said_yes(&["kiro"]);
    let skill = card(GLOBAL, Kind::Skill, "x/SKILL.md");
    assert_eq!(theirs_of(&ledger, &skill, &shared, "codex"), None);
}

#[test]
fn theirs_in_names_the_persons_global_skills_that_meet_a_hand_made_folder() {
    let (tmp, homes, folder) = kiro_with_hand_made_x();
    put(
        &tmp.path().join("home/.kiro/skills/z/SKILL.md"),
        "z by hand\n",
    );
    let ledger = readers_said_yes(&["kiro"]);
    let docs = skill_files(&["x/SKILL.md", "x/scripts/a.py", "w/SKILL.md"]);
    let gated = gated(&ledger, &docs);
    assert_eq!(theirs_in(&homes, &gated.gate, &ledger, "kiro"), ["x"]);
    assert!(theirs_in(&homes, &gated.gate, &ledger, "cline").is_empty());
    assert!(theirs_in(&homes, &gated.gate, &ledger, "claude").is_empty());

    let mut kept = ledger.clone();
    kept.keep_theirs(&folder, true);
    assert!(theirs_in(&homes, &gated.gate, &kept, "kiro").is_empty());
}

fn memory_found(assistant: &str, at: std::path::PathBuf) -> agents::Found {
    agents::Found {
        assistant: assistant.to_string(),
        kind: Kind::Memory,
        at,
        name: "GEMINI.md".to_string(),
        skip: None,
    }
}

#[test]
fn a_gemini_memory_with_only_the_lead_in_line_says_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("GEMINI.md");
    put(&at, &format!("\u{feff}\n  {}  \n\n", lead_in_line()));
    assert!(!memory_said(&memory_found("gemini", at.clone())));

    put(&at, &format!("{}\n- a fact\n", lead_in_line()));
    assert!(memory_said(&memory_found("gemini", at.clone())));

    assert!(memory_said(&memory_found(
        "gemini",
        tmp.path().join("missing.md")
    )));
    put(&at, &format!("{}\n", lead_in_line()));
    assert!(memory_said(&memory_found("claude", at)));
}

#[test]
fn a_gemini_memory_with_only_tisty_shared_rule_lines_says_nothing_and_a_persons_line_does() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("GEMINI.md");
    let said = |text: &str| {
        put(&at, text);
        memory_said(&memory_found("gemini", at.clone()))
    };

    assert!(!said(&format!(
        "\u{feff}\n  @shared-code-style.md  \n\n{}\n",
        lead_in_line()
    )));
    assert!(said("@shared-code-style.md\n- a fact\n"));
    assert!(said("@shared-code-style.md\n@my-notes.md\n"));
    assert!(said("@shared-Bad Name.md\n"));
}

fn skill_card(level: &str) -> Card {
    card(level, Kind::Skill, "x/SKILL.md")
}

#[test]
fn a_codex_skill_is_missed_by_claude_which_reads_only_its_own_folder() {
    let (_tmp, homes) = home_of(&[".claude", ".kiro"]);
    let found = reach(&homes, &Readers::new(), &skill_card("codex"));
    assert!(found.missed.contains(&"claude"), "{found:?}");
}

#[test]
fn a_global_skill_waits_for_the_yes_of_a_dedicated_reader_and_names_the_ones_not_here() {
    let (_tmp, homes) = home_of(&[".claude", ".kiro"]);
    let found = reach(&homes, &Readers::new(), &skill_card(GLOBAL));
    assert_eq!(found.unasked, ["kiro"]);
    assert!(found.absent.contains(&"cline"), "{found:?}");
    assert!(found.absent.contains(&"antigravity"), "{found:?}");
    assert!(!found.absent.contains(&"claude"), "{found:?}");
    assert!(!found.absent.contains(&"kiro"), "{found:?}");
    assert!(!found.missed.contains(&"kiro"), "{found:?}");
}

#[test]
fn a_dedicated_reader_that_said_yes_is_no_longer_waited_for() {
    let (_tmp, homes) = home_of(&[".claude", ".kiro"]);
    let yes = readers_said_yes(&["kiro"]).readers();
    let found = reach(&homes, &yes, &skill_card(GLOBAL));
    assert!(found.unasked.is_empty(), "{found:?}");
    assert!(!found.missed.contains(&"kiro"), "{found:?}");
}

#[test]
fn only_a_global_skill_waits_for_a_yes_or_names_agents_that_are_not_here() {
    let (_tmp, homes) = home_of(&[".claude", ".kiro"]);
    let found = reach(&homes, &Readers::new(), &skill_card("claude"));
    assert!(
        found.unasked.is_empty() && found.absent.is_empty(),
        "{found:?}"
    );
}

#[test]
fn a_memory_or_a_rule_of_one_agent_reaches_nobody_and_misses_nobody() {
    let (_tmp, homes) = home_of(&[".claude", ".kiro"]);
    for one in [
        card(GLOBAL, Kind::Memory, "AGENTS.md"),
        card("claude", Kind::Rule, "style.md"),
    ] {
        assert_eq!(reach(&homes, &Readers::new(), &one), Reach::default());
    }
}

#[test]
fn a_skills_folder_is_the_folder_of_the_skill_and_a_rules_is_its_file() {
    let at = Path::new("/h/.agents/skills/x/SKILL.md");
    assert_eq!(
        folder_of(&skill_card("codex"), at),
        Path::new("/h/.agents/skills/x")
    );
    let nested = card("codex", Kind::Skill, "cat/x/SKILL.md");
    assert_eq!(
        folder_of(&nested, Path::new("/h/.agents/skills/cat/x/SKILL.md")),
        Path::new("/h/.agents/skills/cat")
    );
    let rule = card("codex", Kind::Rule, "AGENTS.md");
    assert_eq!(
        folder_of(&rule, Path::new("/h/.codex/AGENTS.md")),
        Path::new("/h/.codex/AGENTS.md")
    );
}

#[test]
fn the_shared_copy_lists_codex_and_opencode_as_its_readers() {
    let (tmp, homes) = home_of(&[".codex", ".config/opencode"]);
    let shared = tmp.path().join("home/.agents/skills/x/SKILL.md");
    assert_eq!(readers_of(&homes, &shared, "codex"), ["codex", "opencode"]);
}

#[test]
fn pausing_a_twin_agent_hands_the_shared_copy_to_that_agent_and_an_absent_one_changes_nothing() {
    let (_tmp, homes) = home_of(&[".codex", ".dsh"]);
    let docs = vec![
        ("ca".to_string(), twin("codex", "x/SKILL.md", "Body\n")),
        ("da".to_string(), twin("dsh", "x/SKILL.md", "Body\n")),
    ];
    let owners = |ledger: &Ledger| -> Vec<String> {
        let gated = gated(ledger, &docs);
        targets(&homes, &gated.gate, ledger)
            .into_iter()
            .map(|one| one.target.assistant)
            .collect()
    };
    assert_eq!(owners(&consented()), ["codex"]);

    let mut dsh = consented();
    dsh.turn("dsh", false);
    assert_eq!(owners(&dsh), ["dsh"]);

    let mut codex = consented();
    codex.turn("codex", false);
    assert_eq!(owners(&codex), ["codex"]);

    let mut kiro = consented();
    kiro.turn("kiro", false);
    assert_eq!(owners(&kiro), ["codex"]);
}

#[test]
fn copies_name_the_folder_and_the_readers_of_each_landing_of_a_skill() {
    let (_tmp, homes) = seeded();
    let copies = copies(
        &homes,
        &Readers::new(),
        &card(GLOBAL, Kind::Skill, "x/SKILL.md"),
    );
    let folders: Vec<PathBuf> = copies.iter().map(|one| one.0.clone()).collect();
    assert!(folders.contains(&homes.home().join(".claude").join("skills").join("x")));
    assert!(folders.contains(&homes.home().join(".agents").join("skills").join("x")));
    let claude = copies
        .iter()
        .find(|one| one.0.ends_with(Path::new(".claude/skills/x")))
        .unwrap();
    assert_eq!(claude.1, ["claude"]);
    assert!(copies.iter().all(|one| !one.1.is_empty()));
}

#[test]
fn a_rule_whose_name_fits_no_agent_has_no_copies_as_a_skill_does() {
    let (_tmp, homes) = seeded();
    assert!(copies(&homes, &Readers::new(), &card(GLOBAL, Kind::Rule, "A.md")).is_empty());
}

#[test]
fn shown_home_swaps_the_home_for_a_tilde_and_leaves_other_paths() {
    let (_tmp, homes) = seeded();
    let inside = homes.home().join(".claude").join("skills").join("x");
    assert_eq!(
        Path::new(&shown_home(&homes, &inside)),
        Path::new("~").join(".claude").join("skills").join("x")
    );
    let outside = std::env::temp_dir().join("elsewhere").join("x");
    assert_eq!(
        shown_home(&homes, &outside),
        outside.to_string_lossy().into_owned()
    );
}

#[path = "agents_rules_test.rs"]
mod rules_tests;
