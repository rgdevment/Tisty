use serde_json::{Value, json};

use super::*;

fn parsed(said: &str) -> Value {
    serde_json::from_str(said).unwrap()
}

fn heard(value: Value) -> Heard {
    Heard::read(value.to_string().as_bytes())
}

#[test]
fn each_client_is_told_its_context_in_its_own_shape() {
    let claude = parsed(&Client::ClaudeCode.started("hi"));
    let gemini = parsed(&Client::GeminiCli.started("hi"));
    let cursor = parsed(&Client::Cursor.started("hi"));
    let copilot = parsed(&Client::Copilot.started("hi"));

    for nested in [claude, gemini] {
        assert_eq!(
            nested["hookSpecificOutput"]["hookEventName"],
            "SessionStart"
        );
        assert_eq!(nested["hookSpecificOutput"]["additionalContext"], "hi");
    }
    assert_eq!(cursor, json!({ "additional_context": "hi" }));
    assert_eq!(copilot, json!({ "additionalContext": "hi" }));
}

#[test]
fn each_client_is_denied_the_call_in_its_own_shape() {
    assert_eq!(
        parsed(&Client::ClaudeCode.denied("why")),
        json!({ "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": "why",
        } })
    );
    assert_eq!(
        parsed(&Client::Cursor.denied("why")),
        json!({ "permission": "deny", "agent_message": "why" })
    );
    assert_eq!(
        parsed(&Client::GeminiCli.denied("why")),
        json!({ "decision": "deny", "reason": "why" })
    );
    assert_eq!(
        parsed(&Client::Copilot.denied("why")),
        json!({ "permissionDecision": "deny", "permissionDecisionReason": "why" })
    );
}

#[test]
fn each_client_is_handed_its_turn_back_in_its_own_shape() {
    for blocking in [Client::ClaudeCode, Client::GeminiCli, Client::Copilot] {
        assert_eq!(
            parsed(&blocking.handed_back("why")),
            json!({ "decision": "block", "reason": "why" })
        );
    }
    assert_eq!(
        parsed(&Client::Cursor.handed_back("why")),
        json!({ "followup_message": "why" })
    );
}

#[test]
fn every_client_names_its_session_its_own_way() {
    assert_eq!(heard(json!({ "session_id": "a" })).session(), "a");
    assert_eq!(heard(json!({ "sessionId": "b" })).session(), "b");
    assert_eq!(heard(json!({ "conversation_id": "c" })).session(), "c");
    assert_eq!(
        heard(json!({ "conversation_id": "d", "session_id": "d" })).session(),
        "d"
    );
    assert_eq!(heard(json!({})).session(), "");
    assert_eq!(Heard::read(b"not json").session(), "");
}

#[test]
fn what_an_edit_wrote_is_skipped_whatever_its_size() {
    let big = "x".repeat(4 * 1024 * 1024);
    let said = heard(json!({
        "session_id": "s",
        "tool_name": "Write",
        "tool_input": { "file_path": "a.txt", "content": big },
        "tool_response": { "content": big },
    }));
    assert_eq!(said.session(), "s");
    assert!(said.edits());
}

#[test]
fn a_tool_of_tisty_is_known_however_the_client_spells_it() {
    let tool = |value: Value| heard(value).tisty_tool().map(str::to_string);
    assert_eq!(
        tool(json!({ "tool_name": "mcp__tisty__task_edit_steps" })),
        Some("task_edit_steps".into())
    );
    assert_eq!(
        tool(json!({ "tool_name": "mcp__plugin_tisty_tisty__task_resolve" })),
        Some("task_resolve".into())
    );
    assert_eq!(
        tool(json!({ "tool_name": "task_note", "mcp_server_name": "tisty" })),
        Some("task_note".into())
    );
    assert_eq!(
        tool(json!({ "tool_name": "mcp_tisty_workspace_resume" })),
        Some("workspace_resume".into())
    );
    assert_eq!(
        tool(json!({ "toolName": "tisty-task_edit_steps" })),
        Some("task_edit_steps".into())
    );
    assert_eq!(
        tool(json!({ "tool_name": "MCP:task_resolve" })),
        Some("task_resolve".into())
    );
    assert_eq!(
        tool(json!({ "tool_name": "MCP:task_edit_steps" })),
        Some("task_edit_steps".into())
    );
}

#[test]
fn a_field_of_an_unexpected_kind_loses_only_itself() {
    let said = heard(json!({
        "session_id": "s",
        "source": { "kind": "startup" },
        "stop_hook_active": "false",
        "tool_name": 7,
        "toolName": "edit",
    }));
    assert_eq!(said.session(), "s");
    assert_eq!(said.source(), "startup");
    assert!(!said.again());
    assert!(said.edits());
}

#[test]
fn a_tool_of_another_server_is_not_tisty() {
    let tool = |value: Value| heard(value).tisty_tool().map(str::to_string);
    assert_eq!(tool(json!({ "tool_name": "mcp__sereno__note" })), None);
    assert_eq!(
        tool(json!({ "tool_name": "note", "mcp_server_name": "sereno" })),
        None
    );
    assert_eq!(tool(json!({ "tool_name": "MCP:fetch_page" })), None);
    assert_eq!(
        tool(json!({ "tool_name": "MCP:note" })),
        None,
        "a name any server could use"
    );
    assert_eq!(tool(json!({ "tool_name": "Edit" })), None);
    assert_eq!(tool(json!({ "tool_name": "mcp__tisty__" })), None);
    assert_eq!(tool(json!({ "toolName": "tisty-" })), None);
}

#[test]
fn the_edits_of_every_client_count_and_nothing_else_does() {
    for named in [
        "Edit",
        "Write",
        "NotebookEdit",
        "Create",
        "ApplyPatch",
        "write_file",
        "replace",
        "edit",
        "create",
    ] {
        assert!(heard(json!({ "tool_name": named })).edits(), "{named}");
    }
    assert!(heard(json!({ "toolName": "apply_patch" })).edits());
    for named in [
        "Read",
        "Bash",
        "Execute",
        "run_shell_command",
        "view",
        "grep",
        "mcp__tisty__task_edit_steps",
    ] {
        assert!(!heard(json!({ "tool_name": named })).edits(), "{named}");
    }
}

#[test]
fn only_a_client_saying_this_turn_already_continued_is_heard_as_again() {
    assert!(heard(json!({ "stop_hook_active": true })).again());
    assert!(!heard(json!({ "stop_hook_active": false })).again());
    assert!(!heard(json!({})).again());
    assert!(
        !heard(json!({ "loop_count": 3 })).again(),
        "Cursor counts follow-ups over the whole conversation"
    );
}

#[test]
fn hooks_run_by_cursor_from_claude_settings_speak_for_cursor() {
    assert_eq!(
        Client::ClaudeCode.hand(&heard(json!({ "cursor_version": "3.2" }))),
        "cursor"
    );
    assert_eq!(Client::ClaudeCode.hand(&heard(json!({}))), "claude-code");
    assert_eq!(Client::Copilot.hand(&Heard::default()), "copilot");
}

#[test]
fn every_client_id_reads_back() {
    for client in [
        Client::ClaudeCode,
        Client::Cursor,
        Client::GeminiCli,
        Client::Copilot,
        Client::Codex,
        Client::Antigravity,
        Client::Qwen,
        Client::Factory,
        Client::OpenCode,
        Client::Devin,
    ] {
        assert_eq!(Client::named(client.id()), Some(client));
    }
    assert_eq!(Client::Codex.id(), "codex");
    assert_eq!(Client::Antigravity.id(), "antigravity");
    assert_eq!(Client::Qwen.id(), "qwen");
    assert_eq!(Client::Factory.id(), "factory");
    assert_eq!(Client::OpenCode.id(), "opencode");
    assert_eq!(Client::named("opencode"), Some(Client::OpenCode));
    assert_eq!(Client::Devin.id(), "devin");
    assert_eq!(Client::named("devin"), Some(Client::Devin));
    assert_eq!(Client::named("windsurf"), None);
}

#[test]
fn codex_is_told_its_context_and_denied_the_call_like_claude_code() {
    assert_eq!(
        parsed(&Client::Codex.started("hi")),
        parsed(&Client::ClaudeCode.started("hi"))
    );
    assert_eq!(
        parsed(&Client::Codex.denied("why")),
        parsed(&Client::ClaudeCode.denied("why"))
    );
    assert_eq!(
        parsed(&Client::Codex.handed_back("why")),
        json!({ "decision": "block", "reason": "why" })
    );
}

#[test]
fn antigravity_is_told_its_context_as_a_step_to_inject() {
    assert_eq!(
        parsed(&Client::Antigravity.started("hi")),
        json!({ "injectSteps": [ { "systemMessage": { "systemMessage": "hi" } } ] })
    );
}

#[test]
fn antigravity_is_denied_the_call_and_kept_going_in_its_own_words() {
    assert_eq!(
        parsed(&Client::Antigravity.denied("why")),
        json!({ "decision": "deny", "reason": "why" })
    );
    assert_eq!(
        parsed(&Client::Antigravity.handed_back("why")),
        json!({ "decision": "continue", "reason": "why" })
    );
}

#[test]
fn antigravity_names_its_session_and_its_tool_in_its_own_fields() {
    let said = heard(json!({
        "conversationId": "conv-1",
        "toolCall": { "name": "write_to_file", "args": { "TargetFile": "a.md" } },
    }));

    assert_eq!(said.session(), "conv-1");
    assert_eq!(said.tool(), Some("write_to_file"));
    assert!(said.edits());
}

#[test]
fn the_tool_a_client_names_at_the_top_wins_over_the_one_inside_its_call() {
    let said = heard(json!({
        "tool_name": "Read",
        "toolCall": { "name": "write_to_file" },
    }));

    assert_eq!(said.tool(), Some("Read"));
    assert!(!said.edits());
}

#[test]
fn a_tool_call_without_a_readable_name_names_no_tool() {
    for value in [
        json!({ "toolCall": {} }),
        json!({ "toolCall": { "name": 4 } }),
        json!({ "toolCall": "write_to_file" }),
    ] {
        assert_eq!(heard(value.clone()).tool(), None, "{value}");
    }
}

#[test]
fn the_edits_of_antigravity_count_and_its_other_tools_do_not() {
    for named in [
        "write_to_file",
        "replace_file_content",
        "multi_replace_file_content",
    ] {
        let said = heard(json!({ "toolCall": { "name": named } }));
        assert!(said.edits(), "{named}");
    }
    for named in [
        "run_command",
        "view_file",
        "grep_search",
        "mcp_tisty_task_edit_steps",
    ] {
        let said = heard(json!({ "toolCall": { "name": named } }));
        assert!(!said.edits(), "{named}");
    }
}

#[test]
fn a_tool_of_tisty_is_known_as_antigravity_spells_it() {
    let said = heard(json!({ "toolCall": { "name": "mcp_tisty_task_resolve" } }));

    assert_eq!(said.tisty_tool(), Some("task_resolve"));
}

#[test]
fn the_hand_of_codex_and_antigravity_is_their_own_id() {
    assert_eq!(Client::Codex.hand(&Heard::default()), "codex");
    assert_eq!(Client::Antigravity.hand(&Heard::default()), "antigravity");
}

#[test]
fn only_claude_code_lets_a_slow_call_through_with_context_and_never_decides() {
    let said = Client::ClaudeCode.let_through("too slow").unwrap();
    assert_eq!(
        parsed(&said),
        json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "additionalContext": "too slow",
            }
        })
    );
    assert!(!said.contains("permissionDecision"));
    for silent in [
        Client::Cursor,
        Client::GeminiCli,
        Client::Copilot,
        Client::Codex,
        Client::Antigravity,
        Client::Qwen,
        Client::Factory,
        Client::OpenCode,
        Client::Devin,
    ] {
        assert_eq!(silent.let_through("too slow"), None, "{silent:?}");
    }
}

#[test]
fn only_claude_code_is_given_context_right_after_a_shell_command() {
    let said = Client::ClaudeCode.after_shell("did you finish?").unwrap();
    assert_eq!(
        parsed(&said),
        json!({
            "hookSpecificOutput": {
                "hookEventName": "PostToolUse",
                "additionalContext": "did you finish?",
            }
        })
    );
    for silent in [
        Client::Cursor,
        Client::GeminiCli,
        Client::Copilot,
        Client::Codex,
        Client::Antigravity,
        Client::Qwen,
        Client::Factory,
    ] {
        assert_eq!(silent.after_shell("did you finish?"), None, "{silent:?}");
    }
}

#[test]
fn qwen_and_factory_speak_in_hook_specific_output_and_block_at_stop() {
    for client in [Client::Qwen, Client::Factory] {
        assert_eq!(
            parsed(&client.started("hi")),
            parsed(&Client::ClaudeCode.started("hi")),
            "{client:?}"
        );
        assert_eq!(
            parsed(&client.denied("why")),
            parsed(&Client::ClaudeCode.denied("why")),
            "{client:?}"
        );
        assert_eq!(
            parsed(&client.handed_back("why")),
            json!({ "decision": "block", "reason": "why" }),
            "{client:?}"
        );
        assert_eq!(client.hand(&Heard::default()), client.id());
    }
}

#[test]
fn qwen_and_factory_tisty_mcp_tools_are_parsed_from_double_underscore_names() {
    let qwen_call = heard(json!({
        "session_id": "q1",
        "tool_name": "mcp__tisty__task_create",
    }));
    let factory_call = heard(json!({
        "session_id": "f1",
        "tool_name": "mcp__tisty__task_create",
    }));
    assert_eq!(qwen_call.tisty_tool(), Some("task_create"));
    assert_eq!(factory_call.tisty_tool(), Some("task_create"));
}

#[test]
fn factorys_own_names_for_tisty_tools_are_read_and_other_servers_are_not() {
    let tool = |named: &str| {
        heard(json!({ "session_id": "f", "tool_name": named }))
            .tisty_tool()
            .map(str::to_string)
    };

    assert_eq!(tool("tisty___task_create"), Some("task_create".to_string()));
    assert_eq!(
        tool("mcp__tisty__task_create"),
        Some("task_create".to_string())
    );
    assert_eq!(tool("other___tool"), None);
    assert_eq!(tool("Execute"), None);
    assert_eq!(tool("tisty___"), None);
}

#[test]
fn qwens_edit_and_factorys_create_edit_and_apply_patch_count_as_edits() {
    for named in ["edit", "write_file", "Create", "Edit", "ApplyPatch"] {
        let said = heard(json!({ "session_id": "q", "tool_name": named }));
        assert!(said.edits(), "{named}");
    }
    for named in ["Execute", "run_shell_command", "read_file", "Read"] {
        let said = heard(json!({ "session_id": "q", "tool_name": named }));
        assert!(!said.edits(), "{named}");
    }
}

#[test]
fn opencode_is_told_denied_and_handed_back_in_its_plain_shape() {
    assert_eq!(
        parsed(&Client::OpenCode.started("hi")),
        json!({ "context": "hi" })
    );
    assert_eq!(
        parsed(&Client::OpenCode.denied("why")),
        json!({ "deny": "why" })
    );
    assert_eq!(
        parsed(&Client::OpenCode.handed_back("why")),
        json!({ "followup": "why" })
    );
    assert_eq!(
        parsed(&Client::OpenCode.after_shell("did you finish?").unwrap()),
        json!({ "context": "did you finish?" })
    );
    assert_eq!(Client::OpenCode.hand(&Heard::default()), "opencode");
}

#[test]
fn opencodes_tisty_tools_are_read_by_their_single_underscore_names_and_only_real_ones() {
    let tool = |named: &str| {
        heard(json!({ "session_id": "o", "tool_name": named }))
            .tisty_tool()
            .map(str::to_string)
    };

    assert_eq!(
        tool("tisty_workspace_read"),
        Some("workspace_read".to_string())
    );
    assert_eq!(tool("tisty_task_create"), Some("task_create".to_string()));
    assert_eq!(tool("tisty_not_a_tool"), None);
    assert_eq!(tool("tisty_nonsense"), None);
    assert_eq!(tool("tisty_"), None);
    assert_eq!(tool("bash"), None);
}

#[test]
fn opencodes_lowercase_write_counts_as_an_edit_and_its_shell_does_not() {
    for named in ["write", "edit", "apply_patch"] {
        assert!(
            heard(json!({ "session_id": "o", "tool_name": named })).edits(),
            "{named}"
        );
    }
    assert!(!heard(json!({ "session_id": "o", "tool_name": "bash" })).edits());
}

#[test]
fn devin_is_told_denied_and_handed_back_in_its_own_shape() {
    assert_eq!(
        parsed(&Client::Devin.started("hi")),
        json!({ "hookSpecificOutput": {
            "hookEventName": "SessionStart",
            "additionalContext": "hi",
        } })
    );
    assert_eq!(
        parsed(&Client::Devin.denied("why")),
        json!({ "decision": "block", "reason": "why" })
    );
    assert_eq!(
        parsed(&Client::Devin.after_shell("did you finish?").unwrap()),
        json!({ "hookSpecificOutput": {
            "hookEventName": "PostToolUse",
            "additionalContext": "did you finish?",
        } })
    );
    assert_eq!(
        parsed(&Client::Devin.handed_back("why")),
        json!({ "decision": "block", "reason": "why" })
    );
}

fn hosted(client: Client, stdin: Value, set: &[&str]) -> Client {
    let set = set.to_vec();
    client.hosted(&heard(stdin), move |name| set.contains(&name))
}

#[test]
fn claude_code_inside_devin_is_devin_only_with_its_variable_none_of_claudes_and_no_transcript() {
    let devin_stdin = json!({ "session_id": "d", "tool_name": "exec" });
    let claude_stdin = json!({ "session_id": "d", "transcript_path": "/t.jsonl" });
    let both = ["DEVIN_PROJECT_DIR", "CLAUDE_PROJECT_DIR"];

    assert_eq!(
        hosted(
            Client::ClaudeCode,
            devin_stdin.clone(),
            &["DEVIN_PROJECT_DIR"]
        ),
        Client::Devin
    );
    assert_eq!(
        hosted(Client::ClaudeCode, devin_stdin.clone(), &[]),
        Client::ClaudeCode
    );
    assert_eq!(
        hosted(
            Client::ClaudeCode,
            devin_stdin.clone(),
            &["CLAUDE_PROJECT_DIR"]
        ),
        Client::ClaudeCode
    );
    assert_eq!(
        hosted(Client::ClaudeCode, devin_stdin, &both),
        Client::ClaudeCode
    );
    assert_eq!(
        hosted(
            Client::ClaudeCode,
            claude_stdin.clone(),
            &["DEVIN_PROJECT_DIR"]
        ),
        Client::ClaudeCode
    );
    assert_eq!(
        hosted(Client::ClaudeCode, claude_stdin, &both),
        Client::ClaudeCode
    );
}

#[test]
fn no_other_client_ever_becomes_devin() {
    for client in [
        Client::Cursor,
        Client::Copilot,
        Client::GeminiCli,
        Client::Codex,
        Client::Antigravity,
        Client::Qwen,
        Client::Factory,
        Client::OpenCode,
        Client::Devin,
    ] {
        let said = hosted(client, json!({ "session_id": "d" }), &["DEVIN_PROJECT_DIR"]);
        assert_eq!(said, client, "{}", client.id());
    }
}

#[test]
fn devins_tool_names_and_its_mcp_tools_are_read() {
    assert!(heard(json!({ "session_id": "d", "tool_name": "write" })).edits());
    assert!(!heard(json!({ "session_id": "d", "tool_name": "exec" })).edits());
    let tool = heard(json!({ "session_id": "d", "tool_name": "mcp__tisty__task_create" }));
    assert_eq!(tool.tisty_tool(), Some("task_create"));
    assert!(!heard(json!({ "session_id": "d" })).kept_a_transcript());
    assert!(heard(json!({ "transcript_path": "x" })).kept_a_transcript());
}

#[test]
fn a_subagent_is_known_by_its_trimmed_agent_id_and_the_main_agent_by_none() {
    assert_eq!(heard(json!({ "agent_id": " a1b2 " })).subagent(), "a1b2");
    assert_eq!(heard(json!({})).subagent(), "");
    assert_eq!(heard(json!({ "agent_id": null })).subagent(), "");
    assert_eq!(heard(json!({ "agent_id": 7 })).subagent(), "");
    assert_eq!(heard(json!({ "agent_id": "  " })).subagent(), "");
}

#[test]
fn a_subagent_is_read_from_agent_id_in_snake_or_camel_case() {
    assert_eq!(heard(json!({ "agentId": " c9 " })).subagent(), "c9");
    assert_eq!(heard(json!({ "agent_id": "s1" })).subagent(), "s1");
    assert_eq!(
        heard(json!({ "agent_id": "s1", "agentId": "c1" })).subagent(),
        "s1"
    );
    assert_eq!(
        heard(json!({ "agent_id": "", "agentId": "c1" })).subagent(),
        "c1"
    );
    assert_eq!(
        heard(json!({ "agent_id": "  ", "agentId": " " })).subagent(),
        ""
    );
    assert_eq!(heard(json!({ "agentId": 7 })).subagent(), "");
}

#[test]
fn a_nested_agent_names_a_parent_agent_in_snake_or_camel_case() {
    assert!(heard(json!({ "parent_agent_id": "p1" })).nested());
    assert!(heard(json!({ "parentAgentId": "p1" })).nested());
    assert!(heard(json!({ "parent_agent_id": "", "parentAgentId": "p1" })).nested());
    assert!(!heard(json!({})).nested());
    assert!(!heard(json!({ "parent_agent_id": "" })).nested());
    assert!(!heard(json!({ "parentAgentId": "   " })).nested());
    assert!(!heard(json!({ "parentAgentId": null })).nested());
    assert!(!heard(json!({ "agentId": "a1" })).nested());
}

#[test]
fn the_parent_session_is_read_from_parent_session_id_then_calling_session_id() {
    assert_eq!(heard(json!({ "parent_session_id": " p1 " })).parent(), "p1");
    assert_eq!(heard(json!({ "calling_session_id": "c1" })).parent(), "c1");
    assert_eq!(
        heard(json!({ "parent_session_id": "p1", "calling_session_id": "c1" })).parent(),
        "p1"
    );
    assert_eq!(
        heard(json!({ "parent_session_id": "", "calling_session_id": "c1" })).parent(),
        "c1"
    );
    assert_eq!(
        heard(json!({ "parent_session_id": " ", "calling_session_id": null })).parent(),
        ""
    );
    assert_eq!(heard(json!({})).parent(), "");
}

#[test]
fn the_new_antigravity_edit_tool_counts_as_an_edit_and_the_old_ones_still_do() {
    for named in [
        "edit_file",
        "write_file",
        "write_to_file",
        "replace_file_content",
    ] {
        let said = heard(json!({ "toolCall": { "name": named } }));
        assert!(said.edits(), "{named}");
    }
    let mcp = heard(json!({ "toolCall": { "name": "call_mcp_tool" } }));
    assert!(!mcp.edits());
}

fn mcp_call(args: Value) -> Heard {
    heard(json!({ "toolCall": { "name": "call_mcp_tool", "args": args } }))
}

#[test]
fn a_tool_of_tisty_called_through_call_mcp_tool_is_known_by_its_own_name() {
    for server in ["tisty", "Tisty", "plugin_tisty_tisty"] {
        let said = mcp_call(json!({
            "ServerName": server,
            "ToolName": "task_note",
            "Arguments": { "task": "X" },
        }));

        assert_eq!(said.tool(), Some("call_mcp_tool"), "{server}");
        assert_eq!(said.tisty_tool(), Some("task_note"), "{server}");
    }
}

#[test]
fn a_tool_of_another_server_called_through_call_mcp_tool_is_not_tisty() {
    let said = mcp_call(json!({ "ServerName": "github", "ToolName": "task_note" }));

    assert_eq!(said.tisty_tool(), None);
}

#[test]
fn a_call_mcp_tool_with_missing_or_wrong_arguments_names_no_tisty_tool_and_never_panics() {
    for args in [
        json!({}),
        json!({ "ServerName": "tisty" }),
        json!({ "ToolName": "task_note" }),
        json!({ "ServerName": "tisty", "ToolName": "" }),
        json!({ "ServerName": 4, "ToolName": "task_note" }),
        json!({ "ServerName": "tisty", "ToolName": 4 }),
        json!({ "ServerName": null, "ToolName": null }),
        json!("tisty"),
        json!(4),
        json!(null),
        json!([]),
    ] {
        assert_eq!(mcp_call(args.clone()).tisty_tool(), None, "{args}");
    }
    for value in [
        json!({ "toolCall": { "name": "call_mcp_tool" } }),
        json!({ "toolCall": { "name": "call_mcp_tool", "args": null } }),
        json!({ "tool_name": "call_mcp_tool" }),
    ] {
        assert_eq!(heard(value.clone()).tisty_tool(), None, "{value}");
    }
}

#[test]
fn the_old_antigravity_names_of_tisty_tools_still_work_next_to_the_new_one() {
    let old = heard(json!({ "toolCall": { "name": "mcp_tisty_task_note" } }));
    let new = mcp_call(json!({ "ServerName": "tisty", "ToolName": "task_note" }));

    assert_eq!(old.tisty_tool(), new.tisty_tool());
}

#[test]
fn a_client_still_calling_the_old_names_is_read_as_reading() {
    for old in ["workspace_catch_up", "workspace_guide"] {
        let said = heard(json!({ "session_id": "f", "tool_name": format!("mcp__tisty__{old}") }));
        assert_eq!(said.tisty_tool(), Some(old));
        assert!(!crate::mcp::writes(old), "{old}");
    }
}
