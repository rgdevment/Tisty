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
