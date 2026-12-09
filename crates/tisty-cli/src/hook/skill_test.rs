use super::*;

fn named_in(text: &str, by: By) -> Option<String> {
    named(text.as_bytes(), by)
}

#[test]
fn the_moment_says_who_used_the_skill() {
    assert_eq!(by(SKILL), Some(By::Agent));
    assert_eq!(by(TYPED), Some(By::Person));
    for other in ["start", "tool", "edit", "shell", "stop", "before", ""] {
        assert_eq!(by(other), None, "{other}");
    }
}

#[test]
fn a_skill_tool_call_names_its_skill_and_not_its_args() {
    let said = r#"{"tool_name":"Skill","tool_input":{"skill":"tisty-handoff","args":"secret"}}"#;
    assert_eq!(named_in(said, By::Agent), Some("tisty-handoff".to_string()));
}

#[test]
fn geminis_activate_skill_names_its_skill_by_name() {
    let said = r#"{"tool_input":{"name":"x"}}"#;
    assert_eq!(named_in(said, By::Agent), Some("x".to_string()));
}

#[test]
fn a_typed_command_names_its_command() {
    let said = r#"{"hook_event_name":"UserPromptExpansion","expansion_type":"slash_command","command_name":"my-plugin:review","command_args":"secret","prompt":"/my-plugin:review secret"}"#;
    assert_eq!(
        named_in(said, By::Person),
        Some("my-plugin:review".to_string())
    );
}

#[test]
fn a_typed_mcp_prompt_names_nothing() {
    let said = r#"{"expansion_type":"mcp_prompt","command_name":"server:thing"}"#;
    assert_eq!(named_in(said, By::Person), None);
}

#[test]
fn an_empty_or_blank_name_names_nothing() {
    for said in [
        r#"{"tool_input":{"skill":""}}"#,
        r#"{"tool_input":{"skill":"   "}}"#,
        r#"{"tool_input":{}}"#,
        r#"{"tool_name":"Skill"}"#,
    ] {
        assert_eq!(named_in(said, By::Agent), None, "{said}");
    }
    for said in [r#"{"command_name":""}"#, r#"{"command_name":" "}"#, "{}"] {
        assert_eq!(named_in(said, By::Person), None, "{said}");
    }
}

#[test]
fn garbage_names_nothing() {
    for said in ["", "not json", "[1,2]", "null", r#"{"tool_input":3}"#] {
        assert_eq!(named_in(said, By::Agent), None, "{said}");
        assert_eq!(named_in(said, By::Person), None, "{said}");
    }
}

#[test]
fn each_moment_reads_only_its_own_field() {
    let skill = r#"{"tool_input":{"skill":"a"},"command_name":"b"}"#;
    assert_eq!(named_in(skill, By::Agent), Some("a".to_string()));
    assert_eq!(named_in(skill, By::Person), Some("b".to_string()));
}

#[test]
fn a_kept_use_is_one_bounded_line_by_who_used_it() {
    let cache = tempfile::tempdir().unwrap();
    let at = jiff::Timestamp::now().as_nanosecond();
    kept(
        cache.path(),
        "claude-code",
        br#"{"command_name":"/my plugin"}"#,
        By::Person,
        at,
    );
    kept(cache.path(), "claude-code", b"{}", By::Agent, at);
    let runs = skill_runs::read(
        cache.path(),
        jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1),
    );
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].skill, "myplugin");
    assert_eq!(runs[0].by, By::Person);
    assert_eq!(runs[0].agent, "claude-code");
}

#[test]
fn copilots_tool_args_as_an_object_name_the_skill() {
    let said = r#"{"toolName":"skill","toolArgs":{"skill":"zebra-ledger"}}"#;
    assert_eq!(named_in(said, By::Agent), Some("zebra-ledger".to_string()));
    let said = r#"{"toolName":"skill","toolArgs":{"name":"zebra-ledger"}}"#;
    assert_eq!(named_in(said, By::Agent), Some("zebra-ledger".to_string()));
}

#[test]
fn copilots_tool_args_as_json_inside_a_string_name_the_skill() {
    let said = r#"{"toolName":"skill","toolArgs":"{\"skill\":\"zebra-ledger\"}"}"#;
    assert_eq!(named_in(said, By::Agent), Some("zebra-ledger".to_string()));
    let said = r#"{"toolName":"skill","toolArgs":"{\"name\":\"zebra-ledger\"}"}"#;
    assert_eq!(named_in(said, By::Agent), Some("zebra-ledger".to_string()));
}

#[test]
fn tool_input_wins_over_tool_args() {
    let said = r#"{"tool_input":{"skill":"first"},"toolArgs":{"skill":"second"}}"#;
    assert_eq!(named_in(said, By::Agent), Some("first".to_string()));
}

#[test]
fn tool_args_are_read_for_the_agent_alone() {
    let said = r#"{"toolArgs":{"skill":"zebra-ledger"}}"#;
    assert_eq!(named_in(said, By::Person), None);
}

#[test]
fn tool_args_that_are_not_a_skill_name_nothing() {
    for said in [
        r#"{"toolArgs":3}"#,
        r#"{"toolArgs":null}"#,
        r#"{"toolArgs":"just words"}"#,
        r#"{"toolArgs":"[1,2]"}"#,
        r#"{"toolArgs":"{\"skill\":"}"#,
        r#"{"toolArgs":[{"skill":"x"}]}"#,
        r#"{"toolArgs":{"skill":3}}"#,
        r#"{"toolArgs":{}}"#,
        r#"{"toolArgs":{"skill":""}}"#,
        r#"{"toolArgs":{"skill":"   "}}"#,
        r#"{"toolArgs":"{\"skill\":\"  \"}"}"#,
    ] {
        assert_eq!(named_in(said, By::Agent), None, "{said}");
    }
}

#[test]
fn a_call_to_another_tool_names_no_skill_even_with_a_name_argument() {
    for said in [
        r#"{"tool_name":"run_shell_command","tool_input":{"name":"x"}}"#,
        r#"{"toolName":"bash","toolArgs":{"name":"x"}}"#,
        r#"{"tool_name":"read","tool_input":{"skill":"x"}}"#,
    ] {
        assert_eq!(named_in(said, By::Agent), None, "{said}");
    }
    for (said, tool) in [
        (
            r#"{"tool_name":"Skill","tool_input":{"skill":"x"}}"#,
            "Skill",
        ),
        (
            r#"{"tool_name":"activate_skill","tool_input":{"name":"x"}}"#,
            "activate_skill",
        ),
        (r#"{"toolName":"skill","toolArgs":{"skill":"x"}}"#, "skill"),
        (
            r#"{"tool_name":"skill","tool_input":{"name":"x"}}"#,
            "skill",
        ),
    ] {
        assert_eq!(named_in(said, By::Agent), Some("x".to_string()), "{tool}");
    }
}

fn project_with(skills: &[&str]) -> tempfile::TempDir {
    let project = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(project.path().join(".git")).unwrap();
    for name in skills {
        let at = project.path().join(".agents").join("skills").join(name);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("SKILL.md"), "---\n---\n").unwrap();
    }
    project
}

fn codex_said(project: &tempfile::TempDir, prompt: &str) -> Vec<String> {
    let heard = serde_json::json!({ "cwd": project.path(), "prompt": prompt });
    typed(CODEX, heard.to_string().as_bytes())
}

fn copilot_said(project: &tempfile::TempDir, prompt: &str) -> Vec<String> {
    let heard = serde_json::json!({ "cwd": project.path(), "prompt": prompt });
    typed(COPILOT, heard.to_string().as_bytes())
}

fn expanded(name: &str) -> String {
    format!(
        "The user explicitly invoked the \"/{name}\" skill. Follow its instructions now.\n\n<skill-context name=\"{name}\">\nBase directory for this skill: /x\n</skill-context>"
    )
}

#[test]
fn a_message_with_no_sigil_is_not_worth_reading_for_codex_and_copilot() {
    assert!(!worth_reading(CODEX, TYPED, br#"{"prompt":"no sigil"}"#));
    assert!(worth_reading(CODEX, TYPED, br#"{"prompt":"use $x"}"#));
    assert!(!worth_reading(COPILOT, TYPED, br#"{"prompt":"/x please"}"#));
    let raw = serde_json::json!({ "prompt": expanded("x") }).to_string();
    assert!(worth_reading(COPILOT, TYPED, raw.as_bytes()));
}

#[test]
fn every_other_agent_and_moment_is_always_worth_reading() {
    for agent in ["claude-code", "qwen", "gemini-cli", "opencode", "nope"] {
        assert!(worth_reading(agent, TYPED, b"no sigil"), "{agent}");
    }
    for moment in ["skill", "shell", "start", "stop", "before", "tool"] {
        assert!(worth_reading(CODEX, moment, b"no sigil"), "{moment}");
        assert!(worth_reading(COPILOT, moment, b"no sigil"), "{moment}");
    }
}

#[test]
fn codex_counts_an_installed_skill_named_mid_text() {
    let project = project_with(&["zebra-ledger"]);
    assert_eq!(
        codex_said(&project, "please use $zebra-ledger now"),
        ["zebra-ledger"]
    );
    assert_eq!(codex_said(&project, "$zebra-ledger"), ["zebra-ledger"]);
    assert_eq!(
        codex_said(&project, "(\"$zebra-ledger\")"),
        ["zebra-ledger"]
    );
}

#[test]
fn codex_counts_nothing_for_a_dollar_that_is_not_an_installed_skill() {
    let project = project_with(&["zebra-ledger"]);
    for prompt in [
        "use $not-installed",
        "$PATH",
        "$HOME",
        "$5",
        "a$zebra-ledger",
        "$$zebra-ledger",
        "$-zebra-ledger",
        "$_zebra-ledger",
        "$../zebra-ledger",
        "$..\\zebra-ledger",
        "$ zebra-ledger",
        "$",
        "",
    ] {
        assert!(codex_said(&project, prompt).is_empty(), "{prompt}");
    }
}

#[test]
fn codex_counts_each_skill_once_and_at_most_four() {
    let project = project_with(&["a", "b", "c", "d", "e", "f"]);
    assert_eq!(codex_said(&project, "$a $b"), ["a", "b"]);
    assert_eq!(codex_said(&project, "$a $a $b $a"), ["a", "b"]);
    assert_eq!(
        codex_said(&project, "$a $b $c $d $e $f"),
        ["a", "b", "c", "d"]
    );
}

#[test]
fn a_name_longer_than_the_limit_counts_nothing() {
    let long = "a".repeat(NAME_AT_MOST + 1);
    let fits_exactly = "a".repeat(NAME_AT_MOST);
    let project = project_with(&[&long, &fits_exactly]);
    assert_eq!(
        codex_said(&project, &format!("${long}")),
        Vec::<String>::new()
    );
    assert_eq!(
        codex_said(&project, &format!("${fits_exactly}")),
        [fits_exactly]
    );
}

#[test]
fn copilot_counts_the_expanded_form_of_an_installed_skill() {
    let project = project_with(&["zebra-ledger"]);
    assert_eq!(
        copilot_said(&project, &expanded("zebra-ledger")),
        ["zebra-ledger"]
    );
}

#[test]
fn copilot_counts_nothing_for_a_pasted_context_a_literal_slash_or_an_unknown_skill() {
    let project = project_with(&["zebra-ledger"]);
    let pasted = format!(
        "look at this:\n<skill-context name=\"zebra-ledger\">\nx\n</skill-context>\n{}",
        expanded("zebra-ledger")
            .replace("The user explicitly invoked", "the user explicitly invoked")
    );
    for prompt in [
        pasted,
        "/zebra-ledger please".to_string(),
        "<skill-context name=\"zebra-ledger\">".to_string(),
        format!("notes: {}", expanded("zebra-ledger")),
        expanded("not-installed"),
        expanded("../zebra-ledger"),
        expanded(""),
        "The user explicitly invoked the \"/zebra-ledger\" tool".to_string(),
    ] {
        assert!(copilot_said(&project, &prompt).is_empty(), "{prompt}");
    }
}

#[test]
fn copilot_takes_one_name_even_when_the_body_names_others() {
    let project = project_with(&["a", "b"]);
    let prompt = format!("{} $b", expanded("a"));
    assert_eq!(copilot_said(&project, &prompt), ["a"]);
}

#[test]
fn a_skill_is_found_in_the_project_up_to_the_repository_root_and_not_beyond() {
    let outer = tempfile::tempdir().unwrap();
    let repo = outer.path().join("repo");
    let deep = repo.join("a").join("b");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::create_dir_all(&deep).unwrap();
    for (folder, name) in [
        (repo.join(".codex"), "in-codex"),
        (repo.join(".agents"), "in-agents"),
        (outer.path().join(".agents"), "above-root"),
    ] {
        let at = folder.join("skills").join(name);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("SKILL.md"), "x").unwrap();
    }
    let heard = serde_json::json!({
        "cwd": deep,
        "prompt": "$in-codex $in-agents $above-root"
    });
    assert_eq!(
        typed(CODEX, heard.to_string().as_bytes()),
        ["in-codex", "in-agents"]
    );
}

#[test]
fn copilot_looks_in_github_claude_and_agents_project_folders() {
    let project = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(project.path().join(".git")).unwrap();
    for (folder, name) in [(".github", "one"), (".claude", "two"), (".agents", "three")] {
        let at = project.path().join(folder).join("skills").join(name);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("SKILL.md"), "x").unwrap();
    }
    for name in ["one", "two", "three"] {
        assert_eq!(copilot_said(&project, &expanded(name)), [name]);
    }
}

#[test]
fn a_skill_folder_without_its_file_does_not_count() {
    let project = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(project.path().join(".git")).unwrap();
    std::fs::create_dir_all(project.path().join(".agents/skills/empty-one/SKILL.md")).unwrap();
    std::fs::create_dir_all(project.path().join(".agents/skills/no-file")).unwrap();
    assert!(codex_said(&project, "$empty-one $no-file").is_empty());
}

#[test]
fn a_relative_or_missing_working_folder_finds_no_project_skill() {
    let heard = br#"{"cwd":"relative/path","prompt":"$zebra-ledger-nowhere"}"#;
    assert!(typed(CODEX, heard).is_empty());
    assert!(typed(CODEX, br#"{"prompt":"$zebra-ledger-nowhere"}"#).is_empty());
}

#[test]
fn garbage_for_codex_and_copilot_names_nothing() {
    for agent in [CODEX, COPILOT] {
        for raw in [
            &b""[..],
            b"not json",
            b"[1]",
            b"null",
            br#"{"prompt":3}"#,
            b"{}",
        ] {
            assert!(typed(agent, raw).is_empty(), "{agent}");
        }
    }
}

#[test]
fn another_agent_keeps_reading_its_command_name() {
    let said = br#"{"command_name":"review"}"#;
    assert_eq!(typed("qwen", said), ["review"]);
}

#[test]
fn a_kept_codex_use_writes_the_skill_name_and_never_the_message() {
    let project = project_with(&["zebra-ledger"]);
    let cache = tempfile::tempdir().unwrap();
    let heard = serde_json::json!({
        "cwd": project.path(),
        "prompt": "secret-words $zebra-ledger more-secret-words"
    });
    let at = jiff::Timestamp::now().as_nanosecond();
    kept(
        cache.path(),
        CODEX,
        heard.to_string().as_bytes(),
        By::Person,
        at,
    );
    let runs = skill_runs::read(
        cache.path(),
        jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1),
    );
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].skill, "zebra-ledger");
    assert_eq!(runs[0].by, By::Person);
    let text = format!("{runs:?}");
    assert!(!text.contains("secret"), "{text}");
}

#[test]
fn a_codex_plugin_skill_is_not_counted_as_its_plugin() {
    assert!(dollar_named("run $review:deep now").is_empty());
    assert_eq!(
        dollar_named("$review:deep and $review"),
        vec!["review".to_string()]
    );
}
