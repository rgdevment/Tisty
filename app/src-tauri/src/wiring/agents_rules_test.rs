use super::*;

fn style_docs(name: &str) -> Vec<(String, String)> {
    vec![("r".to_string(), doc(GLOBAL, Kind::Rule, name, "Spanish.\n"))]
}

fn placed_for(homes: &Homes, name: &str, taken: bool) -> Vec<Placed> {
    let mut ledger = consented();
    if taken {
        ledger.take_rule(&id_of("r"), true);
    }
    let gated = gated(&ledger, &style_docs(name));
    targets(homes, &gated.gate, &ledger)
}

fn rules_of(placed: &[Placed]) -> Vec<(String, PathBuf, Option<&'static str>)> {
    let mut all: Vec<_> = placed
        .iter()
        .map(|one| {
            (
                one.target.assistant.clone(),
                one.target.at.clone(),
                one.target.envelope,
            )
        })
        .collect();
    all.sort();
    all
}

#[test]
fn a_rule_name_is_a_lowercase_stem_with_dashes_and_digits_then_md() {
    assert_eq!(rule_stem("style.md"), Some("style"));
    assert_eq!(rule_stem("a-1-b.md"), Some("a-1-b"));
    let longest = format!("{}.md", "a".repeat(64));
    assert_eq!(rule_stem(&longest), Some(&longest[..64]));
    for bad in [
        "",
        ".md",
        "style",
        "style.txt",
        "my style.md",
        "@style.md",
        "`style`.md",
        "a/b.md",
        "..md",
        "../x.md",
        "a.b.md",
        "Style.md",
        "estil\u{e9}.md",
        "sub/style.md",
    ] {
        assert_eq!(rule_stem(bad), None, "{bad}");
    }
    assert_eq!(rule_stem(&format!("{}.md", "a".repeat(65))), None);
}

#[test]
fn a_global_rule_not_yet_applied_here_lands_nowhere() {
    let (_tmp, homes) = home_of(&[".claude", ".copilot", ".gemini", ".gemini/config"]);
    assert!(placed_for(&homes, "style.md", false).is_empty());
}

#[test]
fn an_applied_global_rule_lands_in_each_reader_with_its_own_envelope() {
    let (tmp, homes) = home_of(&[".claude", ".copilot", ".gemini", ".gemini/config"]);
    let home = tmp.path().join("home");
    let placed = placed_for(&homes, "style.md", true);
    assert_eq!(
        rules_of(&placed),
        [
            (
                "antigravity".to_string(),
                home.join(".gemini/config/rules/style.md"),
                Some("---\ntrigger: always_on\n---\n")
            ),
            (
                "claude".to_string(),
                home.join(".claude/rules/style.md"),
                None
            ),
            (
                "copilot".to_string(),
                home.join(".copilot/instructions/style.instructions.md"),
                Some("---\napplyTo: \"**\"\n---\n")
            ),
            (
                "gemini".to_string(),
                home.join(".gemini/shared-style.md"),
                None
            ),
        ]
    );
}

#[test]
fn antigravity_gets_a_rule_only_when_its_config_folder_exists() {
    let (_tmp, homes) = home_of(&[".claude", ".gemini"]);
    let placed = placed_for(&homes, "style.md", true);
    assert!(
        placed
            .iter()
            .all(|one| one.target.assistant != "antigravity"),
        "{:?}",
        rules_of(&placed)
    );
    assert!(!homes.root("gemini").unwrap().join("config").exists());
}

#[test]
fn a_rule_reaches_only_the_agents_that_are_here() {
    let (tmp, homes) = home_of(&[".copilot"]);
    let placed = placed_for(&homes, "style.md", true);
    assert_eq!(
        rules_of(&placed),
        [(
            "copilot".to_string(),
            tmp.path()
                .join("home/.copilot/instructions/style.instructions.md"),
            Some("---\napplyTo: \"**\"\n---\n")
        )]
    );
}

#[test]
fn a_global_rule_with_a_name_that_fits_no_agent_lands_nowhere() {
    let (_tmp, homes) = home_of(&[".claude", ".copilot", ".gemini", ".gemini/config"]);
    for name in [
        "my style.md",
        "@style.md",
        "`style`.md",
        "a/b.md",
        "..md",
        "Style.md",
        "style.txt",
    ] {
        assert!(placed_for(&homes, name, true).is_empty(), "{name}");
    }
}

#[test]
fn geminis_copy_of_a_rule_gets_its_own_line_and_the_old_rules_file_the_old_one() {
    let (_tmp, homes) = home_of(&[".gemini"]);
    let placed = placed_for(&homes, "style.md", true);
    let lead = placed[0].lead_in.as_ref().unwrap();
    assert_eq!(lead.line, "@shared-style.md");
    assert_eq!(lead.key(), Some("@shared-style.md"));
    assert_eq!(
        lead.target.at,
        homes.root("gemini").unwrap().join("GEMINI.md")
    );
    assert!(lead.target.envelope.is_none());

    let docs = vec![(
        "g".to_string(),
        doc("gemini", Kind::Rule, "tisty-rules.md", "Spanish.\n"),
    )];
    let ledger = consented();
    let gated = gated(&ledger, &docs);
    let placed = targets(&homes, &gated.gate, &ledger);
    let lead = placed[0].lead_in.as_ref().unwrap();
    assert_eq!(lead.line, "@tisty-rules.md");
    assert_eq!(lead.key(), None);
}

#[test]
fn lead_of_knows_only_geminis_two_kinds_of_file() {
    let (_tmp, homes) = home_of(&[".gemini", ".claude"]);
    let gemini = homes.root("gemini").unwrap();
    let claude = homes.root("claude").unwrap();
    let ledger = consented();
    let docs = vec![("x".to_string(), doc("claude", Kind::Rule, "x.md", "x\n"))];
    let gated = gated(&ledger, &docs);
    let target = |assistant: &'static str, root: &Path, at: PathBuf| {
        gated
            .gate
            .target(&ledger, root.to_path_buf(), at, assistant)
    };
    let kept = lead_of(&target("gemini", &gemini, gemini.join("shared-a-1.md"))).unwrap();
    assert_eq!(kept.line, "@shared-a-1.md");
    let old = lead_of(&target("gemini", &gemini, gemini.join("tisty-rules.md"))).unwrap();
    assert_eq!((old.line.as_str(), old.key()), ("@tisty-rules.md", None));
    for at in [
        gemini.join("shared-Bad.md"),
        gemini.join("shared-.txt"),
        gemini.join("shared-a b.md"),
        gemini.join("GEMINI.md"),
        gemini.join("rules/shared-a.md"),
        gemini.join("other.md"),
    ] {
        assert!(
            lead_of(&target("gemini", &gemini, at.clone())).is_none(),
            "{at:?}"
        );
    }
    assert!(lead_of(&target("claude", &claude, claude.join("shared-a.md"))).is_none());
}

#[test]
fn a_global_rule_names_the_agents_that_do_not_get_a_copy() {
    let (_tmp, homes) = home_of(&[".claude", ".codex", ".cursor"]);
    let found = reach(
        &homes,
        &Readers::new(),
        &card(GLOBAL, Kind::Rule, "style.md"),
    );
    assert!(found.missed.contains(&"codex"), "{found:?}");
    assert!(found.missed.contains(&"cursor"), "{found:?}");
    assert!(!found.missed.contains(&"claude"), "{found:?}");
    assert!(
        found.unasked.is_empty() && found.absent.is_empty(),
        "{found:?}"
    );
}

#[test]
fn a_global_rule_with_an_unfit_name_misses_every_agent_that_is_here() {
    let (_tmp, homes) = home_of(&[".claude", ".codex"]);
    let found = reach(
        &homes,
        &Readers::new(),
        &card(GLOBAL, Kind::Rule, "Style.md"),
    );
    assert!(found.missed.contains(&"claude"), "{found:?}");
    assert!(found.missed.contains(&"codex"), "{found:?}");
}

#[test]
fn antigravity_is_missed_only_when_its_config_folder_is_here_and_it_gets_no_copy() {
    let (_tmp, homes) = home_of(&[".gemini", ".gemini/config"]);
    let unfit = card(GLOBAL, Kind::Rule, "Style.md");
    let found = reach(&homes, &Readers::new(), &unfit);
    assert!(found.missed.contains(&"antigravity"), "{found:?}");
    let fits = card(GLOBAL, Kind::Rule, "style.md");
    let found = reach(&homes, &Readers::new(), &fits);
    assert!(!found.missed.contains(&"antigravity"), "{found:?}");
    let (_tmp, without) = home_of(&[".gemini"]);
    let found = reach(&without, &Readers::new(), &unfit);
    assert!(!found.missed.contains(&"antigravity"), "{found:?}");
}

#[test]
fn a_file_in_antigravitys_rules_folder_is_antigravitys_and_not_geminis() {
    let (_tmp, homes) = home_of(&[".gemini", ".gemini/config"]);
    let gemini = homes.root("gemini").unwrap();
    let own = gemini.join("config/rules/x.md");
    assert_eq!(owner_of(&homes, &own).unwrap().0, "antigravity");
    assert_eq!(
        owner_of(&homes, &gemini.join("shared-x.md")).unwrap().0,
        "gemini"
    );
}
