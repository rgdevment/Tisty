use serde_json::{Value, json};

use super::world::{World, text_of};
use super::*;
use tisty_core::model::RecordStage;

struct Home {
    _tmp: tempfile::TempDir,
    paths: Paths,
}

fn home(settings: &str) -> Home {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.config_file().parent().unwrap()).unwrap();
    std::fs::write(paths.config_file(), settings).unwrap();
    Home { _tmp: tmp, paths }
}

const LET_IN: &str = "agent_id = \"dev_agent01\"\n";

fn said(home: &Home, moment: &str, heard: Value, at: i128) -> Option<String> {
    answered(
        &home.paths,
        Client::ClaudeCode,
        moment,
        heard.to_string().as_bytes(),
        at,
    )
}

fn said_by(home: &Home, client: Client, moment: &str, heard: Value, at: i128) -> Option<String> {
    answered(
        &home.paths,
        client,
        moment,
        heard.to_string().as_bytes(),
        at,
    )
}

fn edit(home: &Home, at: i128) {
    let heard = json!({ "session_id": "s1", "tool_name": "Edit" });
    assert_eq!(said(home, "tool", heard, at), None);
}

fn stop(home: &Home, at: i128) -> Option<String> {
    said(
        home,
        "stop",
        json!({ "session_id": "s1", "stop_hook_active": false }),
        at,
    )
}

#[test]
fn a_turn_that_edited_without_writing_in_tisty_is_handed_back_once() {
    let home = home(LET_IN);
    edit(&home, 10);

    let handed: Value = serde_json::from_str(&stop(&home, 20).unwrap()).unwrap();

    assert_eq!(handed["decision"], "block");
    assert_eq!(handed["reason"], crate::mcp::TURN_LEFT_UNWRITTEN);
    assert_eq!(stop(&home, 30), None);
}

#[test]
fn a_write_in_tisty_after_the_edits_lets_the_turn_end() {
    let home = home(LET_IN);
    edit(&home, 10);
    let tick = json!({ "session_id": "s1", "tool_name": "mcp__tisty__task_edit_steps" });
    assert_eq!(said(&home, "tool", tick, 15), None);

    assert_eq!(stop(&home, 20), None);
}

#[test]
fn a_tool_of_tisty_in_a_plugin_counts_as_tisty() {
    let home = home(LET_IN);
    edit(&home, 10);
    let read =
        json!({ "session_id": "s1", "tool_name": "mcp__plugin_tisty_tisty__workspace_read" });
    said(&home, "tool", read, 12);
    assert!(stop(&home, 20).is_some(), "a read is no write");

    edit(&home, 30);
    let done = json!({ "session_id": "s1", "tool_name": "mcp__plugin_tisty_tisty__task_resolve" });
    said(&home, "tool", done, 35);
    assert_eq!(stop(&home, 40), None);
}

#[test]
fn a_closed_door_never_hands_a_turn_back() {
    let home = home("");
    edit(&home, 10);

    assert_eq!(stop(&home, 20), None);
}

#[test]
fn the_switch_turned_off_silences_every_moment() {
    let home = home(&format!("{LET_IN}turn_hooks = false\n"));
    edit(&home, 10);

    assert_eq!(stop(&home, 20), None);
    assert_eq!(
        said(&home, "start", json!({ "session_id": "s1" }), 30),
        None
    );
    let marks = Session::of(home.paths.cache(), "s1").marks();
    assert_eq!(marks, marks::Marks::default());
}

#[test]
fn the_client_continuing_already_lets_the_turn_end() {
    let home = home(LET_IN);
    edit(&home, 10);

    let again = json!({ "session_id": "s1", "stop_hook_active": true });
    assert_eq!(said(&home, "stop", again, 20), None);
}

#[test]
fn hooks_installed_twice_hand_a_turn_back_once() {
    let home = home(LET_IN);
    edit(&home, 10);
    let marks = Session::of(home.paths.cache(), "s1").marks();
    let session = Session::of(home.paths.cache(), "s1");
    assert!(session.claim(&format!("stop-{}", marks.edited.unwrap())));

    assert_eq!(stop(&home, 20), None);
}

#[test]
fn a_start_behind_a_closed_door_says_nothing() {
    let home = home("");
    assert_eq!(
        said(&home, "start", json!({ "session_id": "s1" }), 30),
        None
    );
}

#[test]
fn an_unknown_moment_or_shape_says_nothing() {
    let home = home(LET_IN);
    assert_eq!(said(&home, "later", json!({}), 1), None);
    assert_eq!(said(&home, "stop", Value::Null, 2), None);
    assert_eq!(said(&home, "tool", json!([1, 2]), 3), None);
}

#[test]
fn a_call_without_its_session_leaves_no_mark_to_mix_with_others() {
    let home = home(LET_IN);
    assert_eq!(
        said(&home, "tool", json!({ "tool_name": "Edit" }), 10),
        None
    );
    assert_eq!(said(&home, "stop", json!({}), 20), None);
    assert!(!home.paths.cache().join("turns").exists());
}

fn nowhere() -> std::path::PathBuf {
    match cfg!(windows) {
        true => std::path::PathBuf::from(r"X:\Nowhere\Person"),
        false => std::path::PathBuf::from("/nowhere/person"),
    }
}

fn writing(session: &str, folder: &str) -> Value {
    let at = nowhere().join(folder).join("notes.md");
    json!({
        "session_id": session,
        "tool_name": "Write",
        "tool_input": { "file_path": at.display().to_string(), "content": "x" },
    })
}

fn before(home: &Home, heard: Value, at: i128) -> Option<String> {
    said(home, "before", heard, at)
}

#[test]
fn a_new_text_file_outside_is_asked_about_once() {
    let home = home(LET_IN);

    let first: Value =
        serde_json::from_str(&before(&home, writing("s1", "Docs"), 1).unwrap()).unwrap();
    let again = before(&home, writing("s1", "Docs"), 2);

    let decision = &first["hookSpecificOutput"];
    assert_eq!(decision["permissionDecision"], "deny");
    assert_eq!(
        decision["permissionDecisionReason"],
        crate::mcp::FILE_LEFT_OUTSIDE
    );
    assert_eq!(again, None);
    assert_eq!(Session::of(home.paths.cache(), "s1").marks().asked, Some(1));
}

#[test]
fn a_file_that_needs_no_question_is_let_through_silently() {
    let home = home(LET_IN);
    let at = nowhere().join("Docs").join("main.rs");
    let heard = json!({
        "session_id": "s1",
        "tool_name": "Write",
        "tool_input": { "file_path": at.display().to_string() },
    });

    assert_eq!(before(&home, heard, 1), None);
    assert_eq!(Session::of(home.paths.cache(), "s1").marks().asked, None);
}

#[test]
fn a_closed_door_or_the_switch_off_never_asks() {
    for settings in [
        String::new(),
        "agent_id = \"  \"\n".to_string(),
        format!("{LET_IN}turn_hooks = false\n"),
    ] {
        let home = home(&settings);

        assert_eq!(
            before(&home, writing("s1", "Docs"), 1),
            None,
            "{settings:?}"
        );
        assert!(!home.paths.cache().join("turns").exists(), "{settings:?}");
    }
}

#[test]
fn claude_codes_entry_run_inside_cursor_is_silent_and_claims_nothing() {
    let home = home(LET_IN);
    let mut inside = writing("s1", "Docs");
    inside["cursor_version"] = json!("3.2");

    assert_eq!(before(&home, inside, 1), None);
    assert_eq!(Session::of(home.paths.cache(), "s1").marks().asked, None);
    assert!(before(&home, writing("s1", "Docs"), 2).is_some());
}

#[test]
fn a_call_with_no_session_is_never_asked_about() {
    let home = home(LET_IN);
    let mut heard = writing("s1", "Docs");
    heard.as_object_mut().unwrap().remove("session_id");

    assert_eq!(before(&home, heard, 1), None);
    assert!(!home.paths.cache().join("turns").exists());
}

#[test]
fn settings_that_cannot_be_read_never_ask() {
    for bytes in [
        &b"not = [ toml"[..],
        b"agent_id = \xff\xfe",
        b"agent_id = 4\n",
    ] {
        let home = home("");
        std::fs::write(home.paths.config_file(), bytes).unwrap();

        assert_eq!(before(&home, writing("s1", "Docs"), 1), None, "{bytes:?}");
    }
}

#[test]
fn a_payload_that_cannot_be_read_never_asks_and_never_panics() {
    let home = home(LET_IN);
    for raw in [&b""[..], b"not json", b"[1]", b"{\"session_id\":\"s1\"}"] {
        let said = answered(&home.paths, Client::ClaudeCode, "before", raw, 1);
        assert_eq!(said, None, "{raw:?}");
    }
}

#[test]
fn a_turn_that_was_asked_about_is_not_handed_back_and_the_next_edited_turn_is() {
    let home = home(LET_IN);
    edit(&home, 10);
    assert!(before(&home, writing("s1", "Docs"), 15).is_some());

    assert_eq!(stop(&home, 20), None);

    edit(&home, 30);
    let handed: Value = serde_json::from_str(&stop(&home, 40).unwrap()).unwrap();
    assert_eq!(handed["decision"], "block");
}

fn parsed(said: Option<String>) -> Value {
    serde_json::from_str(&said.unwrap()).unwrap()
}

fn antigravity_writing(conversation: &str, folder: &str) -> Value {
    let at = nowhere().join(folder).join("notes.md");
    json!({
        "conversationId": conversation,
        "toolCall": {
            "name": "write_to_file",
            "args": { "TargetFile": at.display().to_string(), "CodeContent": "x" },
        },
    })
}

#[test]
fn a_new_text_file_outside_is_asked_about_once_in_antigravity() {
    let home = home(LET_IN);
    let ask = |at| {
        let heard = antigravity_writing("c1", "Docs");
        said_by(&home, Client::Antigravity, "before", heard, at)
    };

    let first = parsed(ask(1));

    assert_eq!(first["decision"], "deny");
    assert_eq!(first["reason"], crate::mcp::FILE_LEFT_OUTSIDE);
    assert_eq!(ask(2), None);
    assert_eq!(Session::of(home.paths.cache(), "c1").marks().asked, Some(1));
}

#[test]
fn a_command_antigravity_runs_that_leaves_a_file_outside_is_asked_about() {
    let home = home(LET_IN);
    let at = nowhere().join("Docs").join("notes.md");
    let heard = json!({
        "conversationId": "c1",
        "toolCall": {
            "name": "run_command",
            "args": {
                "CommandLine": format!("echo x > \"{}\"", at.display()),
                "Cwd": nowhere().display().to_string(),
            },
        },
    });

    let first = said_by(&home, Client::Antigravity, "before", heard, 1);

    assert_eq!(parsed(first)["decision"], "deny");
}

#[test]
fn an_antigravity_session_that_edited_without_writing_in_tisty_is_kept_going_once() {
    let home = home(LET_IN);
    let edited = json!({
        "conversationId": "c1",
        "toolCall": { "name": "replace_file_content", "args": {} },
    });
    assert_eq!(
        said_by(&home, Client::Antigravity, "tool", edited, 10),
        None
    );
    let ending = |at| {
        let heard = json!({ "conversationId": "c1" });
        said_by(&home, Client::Antigravity, "stop", heard, at)
    };

    let handed = parsed(ending(20));

    assert_eq!(handed["decision"], "continue");
    assert_eq!(handed["reason"], crate::mcp::TURN_LEFT_UNWRITTEN);
    assert_eq!(ending(30), None);
}

#[test]
fn a_write_in_tisty_from_antigravity_lets_its_session_end() {
    let home = home(LET_IN);
    let edited = json!({ "conversationId": "c1", "toolCall": { "name": "write_to_file" } });
    let tick =
        json!({ "conversationId": "c1", "toolCall": { "name": "mcp_tisty_task_edit_steps" } });
    said_by(&home, Client::Antigravity, "tool", edited, 10);
    said_by(&home, Client::Antigravity, "tool", tick, 15);

    let heard = json!({ "conversationId": "c1" });
    let ended = said_by(&home, Client::Antigravity, "stop", heard, 20);

    assert_eq!(ended, None);
}

#[test]
fn a_patch_of_codex_that_adds_a_file_outside_is_asked_about_once() {
    let home = home(LET_IN);
    let at = nowhere().join("Docs").join("notes.md");
    let patch = format!(
        "*** Begin Patch\n*** Add File: {}\n+hi\n*** End Patch",
        at.display()
    );
    let heard = json!({
        "session_id": "s1",
        "tool_name": "apply_patch",
        "tool_input": { "command": patch },
    });
    let ask = |at| said_by(&home, Client::Codex, "before", heard.clone(), at);

    let first = parsed(ask(1));

    let decision = &first["hookSpecificOutput"];
    assert_eq!(decision["permissionDecision"], "deny");
    assert_eq!(
        decision["permissionDecisionReason"],
        crate::mcp::FILE_LEFT_OUTSIDE
    );
    assert_eq!(ask(2), None);
}

#[test]
fn a_patch_of_codex_that_only_updates_files_is_let_through() {
    let home = home(LET_IN);
    let patch = "*** Begin Patch\n*** Update File: a.rs\n@@\n-a\n+b\n*** End Patch";
    let heard = json!({
        "session_id": "s1",
        "tool_name": "apply_patch",
        "tool_input": { "command": patch },
    });

    assert_eq!(said_by(&home, Client::Codex, "before", heard, 1), None);
}

#[test]
fn codex_is_handed_its_turn_back_as_claude_code_is() {
    let home = home(LET_IN);
    let patch = json!({ "session_id": "s1", "tool_name": "apply_patch" });
    assert_eq!(said_by(&home, Client::Codex, "tool", patch, 10), None);

    let ending = json!({ "session_id": "s1", "stop_hook_active": false });
    let handed = parsed(said_by(&home, Client::Codex, "stop", ending, 20));

    assert_eq!(handed["decision"], "block");
    assert_eq!(handed["reason"], crate::mcp::TURN_LEFT_UNWRITTEN);
}

#[test]
fn qwen_asks_before_write_file_and_run_shell_command_and_hands_back_unwritten_turns() {
    let home = home(LET_IN);
    let at = nowhere().join("Docs").join("notes.md");
    let write = json!({
        "session_id": "q1",
        "tool_name": "write_file",
        "tool_input": { "file_path": at.display().to_string(), "content": "x" },
    });
    let first = parsed(said_by(&home, Client::Qwen, "before", write.clone(), 1));
    assert_eq!(first["hookSpecificOutput"]["permissionDecision"], "deny");
    assert_eq!(
        first["hookSpecificOutput"]["permissionDecisionReason"],
        crate::mcp::FILE_LEFT_OUTSIDE
    );
    assert_eq!(said_by(&home, Client::Qwen, "before", write, 2), None);

    let shell = json!({
        "session_id": "q2",
        "tool_name": "run_shell_command",
        "tool_input": { "command": format!("echo x > \"{}\"", at.display()) },
        "cwd": nowhere().display().to_string(),
    });
    let shell_ask = parsed(said_by(&home, Client::Qwen, "before", shell, 3));
    assert_eq!(
        shell_ask["hookSpecificOutput"]["permissionDecision"],
        "deny"
    );

    let edit = json!({ "session_id": "q3", "tool_name": "replace" });
    assert_eq!(said_by(&home, Client::Qwen, "tool", edit, 10), None);
    let ending = json!({ "session_id": "q3", "stop_hook_active": false });
    let handed = parsed(said_by(&home, Client::Qwen, "stop", ending, 20));
    assert_eq!(handed["decision"], "block");
    assert_eq!(handed["reason"], crate::mcp::TURN_LEFT_UNWRITTEN);

    let write_tisty = json!({ "session_id": "q3", "tool_name": "mcp__tisty__task_create" });
    assert_eq!(said_by(&home, Client::Qwen, "tool", write_tisty, 25), None);
    let ending2 = json!({ "session_id": "q3", "stop_hook_active": false });
    assert_eq!(said_by(&home, Client::Qwen, "stop", ending2, 30), None);
}

#[test]
fn factory_asks_before_create_and_execute_and_hands_back_unwritten_turns() {
    let home = home(LET_IN);
    let at = nowhere().join("Docs").join("notes.md");
    let create = json!({
        "session_id": "f1",
        "tool_name": "Create",
        "tool_input": { "file_path": at.display().to_string(), "content": "x" },
    });
    let first = parsed(said_by(&home, Client::Factory, "before", create.clone(), 1));
    assert_eq!(first["hookSpecificOutput"]["permissionDecision"], "deny");
    assert_eq!(
        first["hookSpecificOutput"]["permissionDecisionReason"],
        crate::mcp::FILE_LEFT_OUTSIDE
    );
    assert_eq!(said_by(&home, Client::Factory, "before", create, 2), None);

    let execute = json!({
        "session_id": "f2",
        "tool_name": "Execute",
        "tool_input": { "command": format!("echo x > \"{}\"", at.display()) },
        "cwd": nowhere().display().to_string(),
    });
    let exec_ask = parsed(said_by(&home, Client::Factory, "before", execute, 3));
    assert_eq!(exec_ask["hookSpecificOutput"]["permissionDecision"], "deny");

    let edit = json!({ "session_id": "f3", "tool_name": "ApplyPatch" });
    assert_eq!(said_by(&home, Client::Factory, "tool", edit, 10), None);
    let ending = json!({ "session_id": "f3", "stop_hook_active": false });
    let handed = parsed(said_by(&home, Client::Factory, "stop", ending, 20));
    assert_eq!(handed["decision"], "block");
    assert_eq!(handed["reason"], crate::mcp::TURN_LEFT_UNWRITTEN);

    let write_tisty = json!({ "session_id": "f3", "tool_name": "mcp__tisty__task_create" });
    assert_eq!(
        said_by(&home, Client::Factory, "tool", write_tisty, 25),
        None
    );
    let ending2 = json!({ "session_id": "f3", "stop_hook_active": false });
    assert_eq!(said_by(&home, Client::Factory, "stop", ending2, 30), None);
}

#[test]
fn opencode_asks_before_write_and_bash_and_hands_back_unwritten_turns() {
    let home = home(LET_IN);
    let at = nowhere().join("Docs").join("notes.md");
    let write = json!({
        "session_id": "o1",
        "tool_name": "write",
        "tool_input": { "filePath": at.display().to_string(), "content": "x" },
    });
    let first = parsed(said_by(&home, Client::OpenCode, "before", write.clone(), 1));
    assert_eq!(first, json!({ "deny": crate::mcp::FILE_LEFT_OUTSIDE }));
    assert_eq!(said_by(&home, Client::OpenCode, "before", write, 2), None);

    let shell = json!({
        "session_id": "o2",
        "tool_name": "bash",
        "tool_input": { "command": format!("echo x > \"{}\"", at.display()), "workdir": "." },
        "cwd": nowhere().display().to_string(),
    });
    let shell_ask = parsed(said_by(&home, Client::OpenCode, "before", shell, 3));
    assert!(shell_ask["deny"].is_string(), "{shell_ask}");

    let edit = json!({ "session_id": "o3", "tool_name": "write" });
    assert_eq!(said_by(&home, Client::OpenCode, "tool", edit, 10), None);
    let ending = json!({ "session_id": "o3", "stop_hook_active": false });
    let handed = parsed(said_by(&home, Client::OpenCode, "stop", ending, 20));
    assert_eq!(
        handed,
        json!({ "followup": crate::mcp::TURN_LEFT_UNWRITTEN })
    );

    let write_tisty = json!({ "session_id": "o3", "tool_name": "tisty_task_create" });
    assert_eq!(
        said_by(&home, Client::OpenCode, "tool", write_tisty, 25),
        None
    );
    let ending2 = json!({ "session_id": "o3", "stop_hook_active": false });
    assert_eq!(said_by(&home, Client::OpenCode, "stop", ending2, 30), None);
}

#[test]
fn opencode_is_told_right_after_a_push_once_per_turn_when_a_task_was_written() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::OpenCode, "o4", &task, 0);
    let push = world.shell(Client::OpenCode, "o4", "git push", None);

    let first = text_of(world.run(Client::OpenCode, "shell", &push, 1));
    let again = world.run(Client::OpenCode, "shell", &push, 2);

    assert!(first.starts_with("You pushed `feat/x` at `"), "{first}");
    assert!(first.contains("\"Ship the export\""), "{first}");
    assert_eq!(again, None);
    assert_eq!(world.stop(Client::OpenCode, "o4", 20), None);
}

#[test]
fn opencode_says_nothing_after_a_command_that_does_not_publish() {
    let home = home(LET_IN);
    let status = json!({
        "session_id": "o5",
        "tool_name": "bash",
        "tool_input": { "command": "git status" },
    });

    assert_eq!(said_by(&home, Client::OpenCode, "shell", status, 1), None);
}

#[test]
fn opencode_reading_in_tisty_does_not_count_as_writing_so_the_edited_turn_is_handed_back() {
    let home = home(LET_IN);
    let edit = json!({ "session_id": "o6", "tool_name": "edit" });
    assert_eq!(said_by(&home, Client::OpenCode, "tool", edit, 10), None);
    let read = json!({ "session_id": "o6", "tool_name": "tisty_workspace_read" });
    assert_eq!(said_by(&home, Client::OpenCode, "tool", read, 15), None);

    let ending = json!({ "session_id": "o6", "stop_hook_active": false });
    let handed = parsed(said_by(&home, Client::OpenCode, "stop", ending, 20));

    assert_eq!(handed["followup"], crate::mcp::TURN_LEFT_UNWRITTEN);
}

#[test]
fn opencode_is_silent_with_the_switch_off_or_the_door_closed() {
    let push = json!({
        "session_id": "o7",
        "tool_name": "bash",
        "tool_input": { "command": "git push" },
    });
    let at = nowhere().join("Docs").join("notes.md");
    let write = json!({
        "session_id": "o7",
        "tool_name": "write",
        "tool_input": { "filePath": at.display().to_string(), "content": "x" },
    });
    for settings in [format!("{LET_IN}turn_hooks = false\n"), String::new()] {
        let home = home(&settings);
        let edit = json!({ "session_id": "o7", "tool_name": "write" });
        assert_eq!(said_by(&home, Client::OpenCode, "tool", edit, 1), None);
        assert_eq!(
            said_by(&home, Client::OpenCode, "shell", push.clone(), 2),
            None
        );
        assert_eq!(
            said_by(&home, Client::OpenCode, "before", write.clone(), 3),
            None
        );
        let ending = json!({ "session_id": "o7", "stop_hook_active": false });
        assert_eq!(said_by(&home, Client::OpenCode, "stop", ending, 4), None);
    }
}

const SECOND: i128 = 1_000_000_000;
const MINUTE: i128 = 60 * SECOND;

fn devin_stop(session: &str, again: bool) -> Value {
    json!({ "session_id": session, "stop_hook_active": again })
}

fn devin_edit(home: &Home, session: &str, at: i128) {
    let edit = json!({ "session_id": session, "tool_name": "write" });
    assert_eq!(said_by(home, Client::Devin, "tool", edit, at), None);
}

#[test]
fn devin_asks_before_write_and_exec_and_hands_back_unwritten_turns() {
    let home = home(LET_IN);
    let at = nowhere().join("Docs").join("notes.md");
    let write = json!({
        "session_id": "d1",
        "tool_name": "write",
        "tool_input": { "file_path": at.display().to_string(), "content": "x" },
    });
    let first = parsed(said_by(&home, Client::Devin, "before", write.clone(), 1));
    assert_eq!(
        first,
        json!({ "decision": "block", "reason": crate::mcp::FILE_LEFT_OUTSIDE })
    );
    assert_eq!(said_by(&home, Client::Devin, "before", write, 2), None);

    let shell = json!({
        "session_id": "d2",
        "tool_name": "exec",
        "tool_input": { "command": format!("echo x > \"{}\"", at.display()) },
        "cwd": nowhere().display().to_string(),
    });
    let shell_ask = parsed(said_by(&home, Client::Devin, "before", shell, 3));
    assert_eq!(shell_ask["decision"], "block");
    assert!(shell_ask["reason"].is_string(), "{shell_ask}");

    devin_edit(&home, "d3", 10);
    let handed = parsed(said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("d3", false),
        20,
    ));
    assert_eq!(
        handed,
        json!({ "decision": "block", "reason": crate::mcp::TURN_LEFT_UNWRITTEN })
    );

    let write_tisty = json!({ "session_id": "d3", "tool_name": "mcp__tisty__task_create" });
    assert_eq!(said_by(&home, Client::Devin, "tool", write_tisty, 25), None);
    let ended = said_by(&home, Client::Devin, "stop", devin_stop("d3", false), 30);
    assert_eq!(ended, None);
}

#[test]
fn devin_writing_in_tisty_after_an_edit_lets_the_turn_end() {
    let home = home(LET_IN);
    devin_edit(&home, "d4", 10);
    let write_tisty = json!({ "session_id": "d4", "tool_name": "mcp__tisty__task_create" });
    assert_eq!(said_by(&home, Client::Devin, "tool", write_tisty, 15), None);

    assert_eq!(
        said_by(&home, Client::Devin, "stop", devin_stop("d4", false), 20),
        None
    );
}

#[test]
fn devin_is_told_right_after_a_push_once_per_turn_when_a_task_was_written() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::Devin, "d5", &task, 0);
    let push = world.shell(Client::Devin, "d5", "git push", None);

    let told = parsed(world.run(Client::Devin, "shell", &push, 1));

    assert_eq!(told["hookSpecificOutput"]["hookEventName"], "PostToolUse");
    let said = told["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(said.starts_with("You pushed `feat/x` at `"), "{said}");
    assert_eq!(world.run(Client::Devin, "shell", &push, 2), None);
    assert_eq!(world.stop(Client::Devin, "d5", 20), None);
}

#[test]
fn devin_says_nothing_after_an_exec_that_does_not_publish() {
    let home = home(LET_IN);
    let status = json!({
        "session_id": "d6",
        "tool_name": "exec",
        "tool_input": { "command": "git status" },
    });

    assert_eq!(said_by(&home, Client::Devin, "shell", status, 1), None);
}

#[test]
fn a_stop_run_by_two_hooks_for_one_event_hands_back_once_and_does_not_end_the_turn() {
    let home = home(LET_IN);
    devin_edit(&home, "r1", 10);

    let winner = said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("r1", false),
        20 * SECOND,
    );
    let loser = said_by(
        &home,
        Client::ClaudeCode,
        "stop",
        devin_stop("r1", false),
        20 * SECOND + 1_000_000,
    );

    let handed = parsed(winner);
    assert_eq!(handed["decision"], "block");
    assert_eq!(handed["reason"], crate::mcp::TURN_LEFT_UNWRITTEN);
    assert_eq!(loser, None);
    let marks = Session::of(home.paths.cache(), "r1").marks();
    assert_eq!(marks.ended, None);
    assert_eq!(marks.handed, Some(20 * SECOND));
}

#[test]
fn the_loser_of_the_race_reading_marks_before_the_winner_marked_does_not_end_the_turn() {
    let home = home(LET_IN);
    devin_edit(&home, "r2", 10);
    let session = Session::of(home.paths.cache(), "r2");
    let edited = session.marks().edited.unwrap();
    assert!(session.claim(&format!("stop-{edited}")));

    let loser = said_by(
        &home,
        Client::ClaudeCode,
        "stop",
        devin_stop("r2", false),
        20 * SECOND,
    );

    assert_eq!(loser, None);
    assert_eq!(session.marks().ended, None);
}

#[test]
fn the_loser_of_the_race_reading_marks_after_the_winner_marked_handed_does_not_end_the_turn() {
    let home = home(LET_IN);
    devin_edit(&home, "r3", 10);
    let session = Session::of(home.paths.cache(), "r3");
    session.mark(Mark::Handed, 20 * SECOND);

    let loser = said_by(
        &home,
        Client::ClaudeCode,
        "stop",
        devin_stop("r3", false),
        20 * SECOND + 1_000_000,
    );

    assert_eq!(loser, None);
    assert_eq!(session.marks().ended, None);
}

#[test]
fn a_stop_that_continues_right_after_the_hand_back_still_ends_the_turn() {
    let home = home(LET_IN);
    devin_edit(&home, "r4", 10);
    let handed = said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("r4", false),
        20 * SECOND,
    );
    assert!(handed.is_some());

    let again = said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("r4", true),
        20 * SECOND + 1_000_000,
    );

    assert_eq!(again, None);
    let marks = Session::of(home.paths.cache(), "r4").marks();
    assert_eq!(marks.ended, Some(20 * SECOND + 1_000_000));
}

#[test]
fn a_stop_ten_seconds_after_the_hand_back_is_not_silenced_and_ends_the_turn() {
    let home = home(LET_IN);
    devin_edit(&home, "r5", 10);
    let handed = said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("r5", false),
        20 * SECOND,
    );
    assert!(handed.is_some());

    let later = 30 * SECOND;
    let late = said_by(&home, Client::Devin, "stop", devin_stop("r5", false), later);

    assert_eq!(late, None);
    let marks = Session::of(home.paths.cache(), "r5").marks();
    assert_eq!(marks.ended, Some(later));
}

#[test]
fn a_stop_just_inside_ten_seconds_after_the_hand_back_is_silenced_without_ending_the_turn() {
    let home = home(LET_IN);
    devin_edit(&home, "r6", 10);
    said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("r6", false),
        20 * SECOND,
    );

    let near = 30 * SECOND - 1;
    assert_eq!(
        said_by(&home, Client::Devin, "stop", devin_stop("r6", false), near),
        None
    );
    assert_eq!(Session::of(home.paths.cache(), "r6").marks().ended, None);
}

#[test]
fn a_second_stop_seconds_after_the_hand_back_ends_the_turn_for_clients_without_the_race() {
    for (client, session) in [(Client::Cursor, "c1"), (Client::Copilot, "c2")] {
        let home = home(LET_IN);
        let edit = json!({ "session_id": session, "tool_name": "write" });
        assert_eq!(said_by(&home, client, "tool", edit, 10), None);
        let handed = said_by(
            &home,
            client,
            "stop",
            json!({ "session_id": session }),
            20 * SECOND,
        );
        assert!(handed.is_some(), "{client:?}");

        let later = 24 * SECOND;
        let second = said_by(
            &home,
            client,
            "stop",
            json!({ "session_id": session }),
            later,
        );

        assert_eq!(second, None, "{client:?}");
        let marks = Session::of(home.paths.cache(), session).marks();
        assert_eq!(marks.ended, Some(later), "{client:?}");
    }
}

#[test]
fn a_second_stop_seconds_after_the_hand_back_is_silenced_for_claude_code_and_devin() {
    for (client, session) in [(Client::ClaudeCode, "c3"), (Client::Devin, "c4")] {
        let home = home(LET_IN);
        let edit = json!({ "session_id": session, "tool_name": "write" });
        assert_eq!(said_by(&home, client, "tool", edit, 10), None);
        said_by(
            &home,
            client,
            "stop",
            devin_stop(session, false),
            20 * SECOND,
        );

        let second = said_by(
            &home,
            client,
            "stop",
            devin_stop(session, false),
            24 * SECOND,
        );

        assert_eq!(second, None, "{client:?}");
        let marks = Session::of(home.paths.cache(), session).marks();
        assert_eq!(marks.ended, None, "{client:?}");
    }
}

#[test]
fn a_hand_back_of_an_earlier_turn_does_not_silence_the_stop_of_the_next() {
    let home = home(LET_IN);
    devin_edit(&home, "r7", 10);
    said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("r7", false),
        20 * SECOND,
    );
    said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("r7", true),
        21 * SECOND,
    );
    let read = json!({ "session_id": "r7", "tool_name": "mcp__tisty__workspace_read" });
    said_by(
        &home,
        Client::Devin,
        "tool",
        read,
        21 * SECOND + 500_000_000,
    );

    devin_edit(&home, "r7", 22 * SECOND);
    let next = said_by(
        &home,
        Client::Devin,
        "stop",
        devin_stop("r7", false),
        23 * SECOND,
    );

    assert_eq!(parsed(next)["decision"], "block");
}

#[test]
fn two_starts_of_one_session_and_source_in_the_same_half_minute_claim_one_context() {
    let home = home(LET_IN);
    let start = json!({ "session_id": "t1", "source": "startup" });
    let session = Session::of(home.paths.cache(), "t1");
    assert!(!session.claimed("start-startup-0"));

    said_by(&home, Client::Devin, "start", start.clone(), 5 * SECOND);
    assert!(session.claimed("start-startup-0"));
    let second = said_by(&home, Client::ClaudeCode, "start", start, 6 * SECOND);

    assert_eq!(second, None);
    assert!(!session.claimed("start-resume-0"));
    let resumed = json!({ "session_id": "t1", "source": "resume" });
    said_by(&home, Client::Devin, "start", resumed, 7 * SECOND);
    assert!(session.claimed("start-resume-0"));
}

fn relative_write(session: &str) -> Value {
    json!({
        "session_id": session,
        "tool_name": "write",
        "tool_input": { "file_path": "notes.md", "content": "x" },
    })
}

fn rooted_json(heard: &Value, client: Client, root: Option<&str>) -> Vec<u8> {
    rooted(
        heard.to_string().into_bytes(),
        client,
        root.map(str::to_string),
    )
}

fn outside_root() -> String {
    nowhere().join("Docs").display().to_string()
}

#[test]
fn rooted_places_the_root_as_the_cwd_of_devin_when_it_names_none() {
    let heard = relative_write("r1");
    let out = rooted_json(&heard, Client::Devin, Some("/some/root"));
    let placed: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(placed["cwd"], "/some/root");
    assert_eq!(placed["tool_name"], "write");
    assert_eq!(placed["session_id"], "r1");
    assert_eq!(placed["tool_input"]["file_path"], "notes.md");
}

#[test]
fn rooted_replaces_a_blank_cwd_of_devin() {
    for blank in [json!(""), json!("   "), json!(null), json!(7)] {
        let mut heard = relative_write("r2");
        heard["cwd"] = blank;
        let out = rooted_json(&heard, Client::Devin, Some("/some/root"));
        let placed: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(placed["cwd"], "/some/root");
    }
}

#[test]
fn rooted_keeps_the_cwd_devin_names() {
    let mut heard = relative_write("r3");
    heard["cwd"] = json!("/its/own");
    let raw = heard.to_string().into_bytes();
    assert_eq!(
        rooted(raw.clone(), Client::Devin, Some("/some/root".to_string())),
        raw
    );
}

#[test]
fn rooted_leaves_every_other_client_alone() {
    let raw = relative_write("r4").to_string().into_bytes();
    for client in [Client::ClaudeCode, Client::Qwen, Client::OpenCode] {
        assert_eq!(
            rooted(raw.clone(), client, Some("/some/root".to_string())),
            raw
        );
    }
}

#[test]
fn rooted_leaves_the_bytes_alone_without_a_usable_root() {
    let raw = relative_write("r5").to_string().into_bytes();
    for root in [None, Some(String::new()), Some("  ".to_string())] {
        assert_eq!(rooted(raw.clone(), Client::Devin, root), raw);
    }
}

#[test]
fn rooted_leaves_invalid_and_non_object_json_alone() {
    for raw in [&b"not json"[..], b"", b"[1,2]", b"\"text\"", b"7", b"null"] {
        assert_eq!(
            rooted(raw.to_vec(), Client::Devin, Some("/some/root".to_string())),
            raw
        );
    }
}

#[test]
fn devin_reads_a_relative_path_against_its_project_folder_when_it_names_no_cwd() {
    let home = home(LET_IN);
    let heard = relative_write("r6");
    let raw = rooted_json(&heard, Client::Devin, Some(&outside_root()));
    let asked = parsed(answered(&home.paths, Client::Devin, "before", &raw, 1));
    assert_eq!(asked["decision"], "block");

    let bare = rooted_json(&heard, Client::Devin, None);
    assert_eq!(
        answered(&home.paths, Client::Devin, "before", &bare, 2),
        None
    );
}

#[test]
fn devin_judges_an_absolute_path_the_same_with_or_without_the_project_folder() {
    let at = nowhere().join("Docs").join("notes.md");
    let heard = json!({
        "session_id": "r7",
        "tool_name": "write",
        "tool_input": { "file_path": at.display().to_string(), "content": "x" },
    });
    let with = home(LET_IN);
    let without = home(LET_IN);
    let rooted_raw = rooted_json(&heard, Client::Devin, Some(&outside_root()));
    let bare = rooted_json(&heard, Client::Devin, None);
    let asked = parsed(answered(
        &with.paths,
        Client::Devin,
        "before",
        &rooted_raw,
        1,
    ));
    assert_eq!(asked["decision"], "block");
    let asked = parsed(answered(&without.paths, Client::Devin, "before", &bare, 1));
    assert_eq!(asked["decision"], "block");
}

#[test]
fn a_cwd_devin_names_wins_over_its_project_folder() {
    let home = home(LET_IN);
    let inside = tempfile::tempdir().unwrap();
    let mut heard = relative_write("r8");
    heard["cwd"] = json!(inside.path().display().to_string());
    let raw = rooted_json(&heard, Client::Devin, Some(&outside_root()));
    let said = answered(&home.paths, Client::Devin, "before", &raw, 1);
    let expected = answered(
        &home.paths,
        Client::Devin,
        "before",
        heard.to_string().as_bytes(),
        2,
    );
    assert_eq!(said, expected);
}

fn tail_of(said: &str) -> bool {
    said.contains("Then leave") || said.contains("If it was a step of a Tisty task")
}

#[test]
fn a_push_and_a_pull_request_two_minutes_later_in_the_same_turn_leave_the_tail_once() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::OpenCode, "m1", &task, 0);
    let push = world.shell(Client::OpenCode, "m1", "git push", None);
    let pr = world.shell(Client::OpenCode, "m1", "gh pr create --fill", None);

    let first = text_of(world.run(Client::OpenCode, "shell", &push, MINUTE));
    let second = text_of(world.run(Client::OpenCode, "shell", &pr, 3 * MINUTE));

    assert!(tail_of(&first), "{first}");
    assert!(
        second.starts_with("If a pull request was opened from `feat/x`"),
        "{second}"
    );
    assert!(!tail_of(&second), "{second}");
}

#[test]
fn a_push_with_no_stop_is_told_again_with_its_tail_fifteen_minutes_later() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::OpenCode, "m2", &task, 0);
    let push = world.shell(Client::OpenCode, "m2", "git push", None);

    let first = world.run(Client::OpenCode, "shell", &push, MINUTE);
    let soon = world.run(Client::OpenCode, "shell", &push, 2 * MINUTE);
    let later = text_of(world.run(Client::OpenCode, "shell", &push, 16 * MINUTE));

    assert!(first.is_some());
    assert_eq!(soon, None);
    assert!(tail_of(&later), "{later}");
}

#[test]
fn a_push_in_the_next_turn_after_a_stop_is_told_again_with_its_tail() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::OpenCode, "m3", &task, 0);
    let push = world.shell(Client::OpenCode, "m3", "git push", None);

    let first = world.run(Client::OpenCode, "shell", &push, MINUTE);
    assert_eq!(world.stop(Client::OpenCode, "m3", 2 * MINUTE), None);
    let next = text_of(world.run(Client::OpenCode, "shell", &push, 3 * MINUTE));

    assert!(first.is_some());
    assert!(tail_of(&next), "{next}");
}

fn a_repo() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join(".git")).unwrap();
    tmp
}

fn folder_marks(home: &Home, repo: &std::path::Path) -> crate::hook::marks::Marks {
    let key = places::of(repo.to_str().unwrap()).folder.unwrap();
    Session::of(home.paths.cache(), &key).marks()
}

#[test]
fn an_edit_leaves_the_mark_under_the_folder_too() {
    let home = home(LET_IN);
    let repo = a_repo();
    let heard = json!({ "session_id": "s1", "cwd": repo.path().to_str().unwrap() });

    assert_eq!(said(&home, "edit", heard, 77), None);

    assert_eq!(
        Session::of(home.paths.cache(), "s1").marks().edited,
        Some(77)
    );
    assert_eq!(folder_marks(&home, repo.path()).edited, Some(77));
}

#[test]
fn an_edit_through_a_tool_leaves_the_mark_under_the_folder_too() {
    let home = home(LET_IN);
    let repo = a_repo();
    let heard = json!({
        "session_id": "s1",
        "tool_name": "Edit",
        "cwd": repo.path().to_str().unwrap(),
    });

    assert_eq!(said(&home, "tool", heard, 55), None);

    assert_eq!(folder_marks(&home, repo.path()).edited, Some(55));
}

#[test]
fn a_cwd_that_is_no_repo_leaves_the_mark_under_the_session_only() {
    let home = home(LET_IN);
    let plain = tempfile::tempdir().unwrap();
    let heard = json!({ "session_id": "s1", "cwd": plain.path().to_str().unwrap() });

    assert_eq!(said(&home, "edit", heard, 88), None);

    assert_eq!(
        Session::of(home.paths.cache(), "s1").marks().edited,
        Some(88)
    );
    assert!(!home.paths.cache().join("turns").join("folder").exists());
}

#[test]
fn another_session_in_the_same_folder_sees_the_edit_as_ours_here() {
    let home = home(LET_IN);
    let repo = a_repo();
    let cwd = repo.path().to_str().unwrap();
    let at = 1_700_000_000_000_000_000_i128;
    assert_eq!(
        said(&home, "edit", json!({ "session_id": "s1", "cwd": cwd }), at),
        None
    );

    let other = ours(&home.paths, &Session::of(home.paths.cache(), "s2"), cwd);

    assert_eq!(other.edited_here, jiff::Timestamp::from_nanosecond(at).ok());
}

#[test]
fn a_session_with_no_edits_has_none_here() {
    let home = home(LET_IN);
    let repo = a_repo();

    let none = ours(
        &home.paths,
        &Session::of(home.paths.cache(), "s9"),
        repo.path().to_str().unwrap(),
    );

    assert_eq!(none.edited_here, None);
    #[cfg(tisty_flag = "relay")]
    assert_eq!(none.git, None);
}

#[test]
fn the_newer_of_the_session_and_the_folder_edit_wins() {
    let home = home(LET_IN);
    let repo = a_repo();
    let cwd = repo.path().to_str().unwrap();
    let older = 1_700_000_000_000_000_000_i128;
    let newer = older + 5_000_000_000;
    said(
        &home,
        "edit",
        json!({ "session_id": "s2", "cwd": cwd }),
        older,
    );
    said(
        &home,
        "edit",
        json!({ "session_id": "s1", "cwd": cwd }),
        newer,
    );

    let seen = ours(&home.paths, &Session::of(home.paths.cache(), "s2"), cwd);

    assert_eq!(
        seen.edited_here,
        jiff::Timestamp::from_nanosecond(newer).ok()
    );
}

#[test]
fn a_shell_command_that_writes_nothing_leaves_at_once_without_touching_the_cache() {
    let home = home(LET_IN);
    let heard = json!({
        "session_id": "s1",
        "tool_name": "Bash",
        "tool_input": { "command": "git status" },
        "cwd": nowhere().display().to_string(),
    });

    assert_eq!(before(&home, heard, 1), None);
    assert!(!home.paths.cache().join("turns").exists());
}

#[test]
fn a_relay_table_that_cannot_be_read_leaves_the_rest_of_the_settings_alone() {
    let home = home("agent_id = \"dev_agent01\"\ndevice_id = \"dev_a\"\n[relay]\nsince = \"x\"\n");
    let settings = Settings::of(&home.paths);
    assert!(settings.door_open());
    #[cfg(tisty_flag = "relay")]
    {
        assert!(settings.seat().is_none());
        assert_eq!(settings.device_id.as_deref(), Some("dev_a"));
    }
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_relay_table_that_reads_gives_a_seat() {
    let home = home(
        "agent_id = \"dev_agent01\"\ndevice_id = \"dev_a\"\n[relay]\nsince = \"2026-12-01T00:00:00Z\"\nsends = [\"github.com/a/b\"]\n",
    );
    let settings = Settings::of(&home.paths);
    let seat = settings.seat().unwrap();
    assert_eq!(seat.device, "dev_a");
    assert!(seat.consent.travels("github.com/a/b"));
}

#[test]
fn a_relay_with_a_wrong_kind_of_value_is_also_no_relay() {
    let home = home("agent_id = \"dev_agent01\"\nrelay = 3\n");
    let settings = Settings::of(&home.paths);
    assert!(settings.door_open());
    #[cfg(tisty_flag = "relay")]
    assert!(settings.seat().is_none());
}

const OPENED_URL: &str = "https://github.com/owner/repo/pull/7";

fn created(world: &World, client: Client, session: &str) -> Value {
    let stdout = format!("Creating pull request\n{OPENED_URL}\n");
    world.shell(client, session, "gh pr create --fill", Some(&stdout))
}

#[test]
fn claude_code_hears_the_url_of_a_pull_request_it_opened_right_after_opening_it() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p1", &task, 0);

    let told = parsed(world.run(
        Client::ClaudeCode,
        "shell",
        &created(&world, Client::ClaudeCode, "p1"),
        SECOND,
    ));

    assert_eq!(told["hookSpecificOutput"]["hookEventName"], "PostToolUse");
    let said = told["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(
        said.starts_with(&format!(
            "You opened the pull request {OPENED_URL} from `feat/x` at `"
        )),
        "{said}"
    );
    assert!(said.contains("Then leave the task it belongs to (the last written from this session is \"Ship the export\")"), "{said}");
}

#[test]
fn opencode_and_devin_hear_the_conditional_sentence_since_their_stdout_is_not_known() {
    for client in [Client::OpenCode, Client::Devin] {
        let world = World::new();
        let task = world.task("Ship the export");
        world.writes_on(client, "p2", &task, 0);
        let heard = world.shell(client, "p2", "gh pr create --fill", None);

        let said = text_of(world.run(client, "shell", &heard, SECOND));

        assert!(
            said.starts_with("If a pull request was opened from `feat/x`"),
            "{client:?}: {said}"
        );
        assert!(!said.contains(OPENED_URL), "{client:?}");
    }
}

#[test]
fn a_session_that_never_wrote_hears_nothing_when_no_record_matches() {
    for client in [Client::ClaudeCode, Client::OpenCode, Client::Devin] {
        let world = World::new();
        world.task("Ship the export");

        let opened = world.run(client, "shell", &created(&world, client, "p3"), SECOND);
        let pushed = world.run(
            client,
            "shell",
            &world.shell(client, "p3", "git push", None),
            2 * SECOND,
        );

        assert_eq!(opened, None, "{client:?}");
        assert_eq!(pushed, None, "{client:?}");
    }
}

#[test]
fn a_session_that_never_wrote_still_hears_of_a_pull_request_a_record_holds() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.pr(&task, Some(OPENED_URL), RecordStage::Open);

    let said = text_of(world.run(
        Client::ClaudeCode,
        "shell",
        &world.shell(Client::ClaudeCode, "p4", "gh pr merge 7 --squash", None),
        SECOND,
    ));

    assert!(
        said.starts_with(&format!("You merged the pull request {OPENED_URL}.")),
        "{said}"
    );
    assert!(said.contains("`stage: \"merged\"`"), "{said}");
}

#[test]
fn a_hidden_task_touched_last_is_never_told_about() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p5", &task, 0);
    world.hide(&task);

    let said = world.run(
        Client::ClaudeCode,
        "shell",
        &world.shell(Client::ClaudeCode, "p5", "git push", None),
        SECOND,
    );

    assert_eq!(said, None);
}

#[test]
fn codex_and_copilot_hear_the_waiting_notices_together_at_the_stop_once() {
    for client in [Client::Codex, Client::Copilot] {
        let world = World::new();
        let task = world.task("Ship the export");
        world.writes_on(client, "p6", &task, 0);
        let push = world.shell(client, "p6", "git push", None);
        let open = world.shell(client, "p6", "gh pr create --fill", None);

        assert_eq!(
            world.run(client, "shell", &push, SECOND),
            None,
            "{client:?}"
        );
        assert_eq!(
            world.run(client, "shell", &open, 2 * SECOND),
            None,
            "{client:?}"
        );
        let said = text_of(world.stop(client, "p6", 20 * SECOND));

        let pushed = said.find("You pushed `feat/x`").unwrap_or(usize::MAX);
        let opened = said
            .find("If a pull request was opened")
            .unwrap_or(usize::MAX);
        assert!(pushed < opened, "{client:?}: {said}");
        assert_eq!(said.matches("Then leave").count(), 1, "{client:?}: {said}");
        assert_eq!(world.stop(client, "p6", 40 * SECOND), None, "{client:?}");
    }
}

#[test]
fn a_stop_that_hands_back_carries_the_notices_and_the_unwritten_turn_in_one_text() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.pr(&task, Some(OPENED_URL), RecordStage::Open);
    let push = world.shell(Client::Codex, "p7", "git push", None);
    assert_eq!(world.run(Client::Codex, "shell", &push, SECOND), None);
    let edit = json!({ "session_id": "p7", "tool_name": "apply_patch" });
    assert_eq!(
        world.run(
            Client::Codex,
            "tool",
            &json!({ "session_id": "p7", "tool_name": "Edit" }),
            2 * SECOND
        ),
        None
    );
    let _ = edit;

    let handed = parsed(world.stop(Client::Codex, "p7", 20 * SECOND));

    assert_eq!(handed["decision"], "block");
    let said = handed["reason"].as_str().unwrap();
    assert!(said.starts_with("You pushed `feat/x` at `"), "{said}");
    assert!(said.contains("Record the new commit"), "{said}");
    assert!(said.ends_with(crate::mcp::TURN_LEFT_UNWRITTEN), "{said}");
    assert_eq!(said.matches(crate::mcp::TURN_LEFT_UNWRITTEN).count(), 1);
    assert!(!said.contains("Then leave"), "{said}");
    assert_eq!(world.stop(Client::Codex, "p7", 40 * SECOND), None);
}

#[test]
fn a_stop_that_hands_back_with_nothing_waiting_says_only_the_unwritten_turn() {
    let world = World::new();
    let edit = json!({ "session_id": "p8", "tool_name": "Edit" });
    assert_eq!(world.run(Client::Codex, "tool", &edit, SECOND), None);

    let handed = parsed(world.stop(Client::Codex, "p8", 20 * SECOND));

    assert_eq!(handed["reason"], crate::mcp::TURN_LEFT_UNWRITTEN);
}

#[test]
fn the_same_pull_request_opened_twice_is_told_once() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p9", &task, 0);
    let open = created(&world, Client::ClaudeCode, "p9");

    let first = world.run(Client::ClaudeCode, "shell", &open, SECOND);
    let again = world.run(Client::ClaudeCode, "shell", &open, 20 * MINUTE);

    assert!(first.is_some());
    assert_eq!(again, None);
}

#[test]
fn a_push_and_then_a_pull_request_within_ten_minutes_tell_the_tail_only_the_first_time() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p10", &task, 0);
    let push = world.shell(Client::ClaudeCode, "p10", "git push", None);

    let first = text_of(world.run(Client::ClaudeCode, "shell", &push, MINUTE));
    let second = text_of(world.run(
        Client::ClaudeCode,
        "shell",
        &created(&world, Client::ClaudeCode, "p10"),
        4 * MINUTE,
    ));

    assert!(first.contains("Then leave"), "{first}");
    assert!(
        second.starts_with(&format!("You opened the pull request {OPENED_URL}")),
        "{second}"
    );
    assert!(!second.contains("Then leave"), "{second}");
}

#[test]
fn a_pull_request_opened_and_armed_in_one_command_says_nothing_of_arming() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p11", &task, 0);
    let stdout = format!("{OPENED_URL}\n");
    let both = world.shell(
        Client::ClaudeCode,
        "p11",
        "gh pr create --fill && gh pr merge --auto --squash",
        Some(&stdout),
    );

    let said = text_of(world.run(Client::ClaudeCode, "shell", &both, SECOND));

    assert!(
        said.contains(&format!("You opened the pull request {OPENED_URL}")),
        "{said}"
    );
    assert!(!said.contains("You asked to merge"), "{said}");
    assert!(!said.contains("If you asked to merge"), "{said}");
}

#[test]
fn arming_a_merge_alone_for_a_task_touched_says_it_may_not_be_merged_yet() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p12", &task, 0);
    let arm = world.shell(
        Client::ClaudeCode,
        "p12",
        "gh pr merge 7 --auto --squash",
        None,
    );

    let said = text_of(world.run(Client::ClaudeCode, "shell", &arm, SECOND));

    assert!(
        said.starts_with(&format!(
            "You asked to merge {OPENED_URL} once its checks pass; it may not be merged yet."
        )),
        "{said}"
    );
}

#[test]
fn a_pull_request_opened_after_arming_in_an_earlier_command_is_not_armed_again() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p13", &task, 0);
    let first = world.run(
        Client::ClaudeCode,
        "shell",
        &created(&world, Client::ClaudeCode, "p13"),
        SECOND,
    );
    let arm = world.shell(
        Client::ClaudeCode,
        "p13",
        "gh pr merge 7 --auto --squash",
        None,
    );

    let armed = world.run(Client::ClaudeCode, "shell", &arm, 2 * SECOND);

    assert!(first.is_some());
    assert_eq!(armed, None);
}

#[test]
fn a_failed_command_says_nothing() {
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p14", &task, 0);
    let mut heard = world.shell(Client::ClaudeCode, "p14", "git push", None);
    heard["tool_response"] =
        json!({ "stdout": "", "stderr": "rejected", "interrupted": false, "exit_code": 1 });

    assert_eq!(world.run(Client::ClaudeCode, "shell", &heard, SECOND), None);
}

#[test]
fn a_push_of_a_closed_last_task_says_it_with_the_step_tail_and_an_open_pull_request_by_branch_wins()
{
    let world = World::new();
    let task = world.task("Ship the export");
    world.writes_on(Client::ClaudeCode, "p15", &task, 0);
    world.close(&task);

    let said = text_of(world.run(
        Client::ClaudeCode,
        "shell",
        &world.shell(Client::ClaudeCode, "p15", "git push", None),
        SECOND,
    ));

    assert!(said.starts_with("You pushed `feat/x`."), "{said}");
    assert!(
        said.contains("If it was a step of a Tisty task, leave it"),
        "{said}"
    );
}

const CODEX_READ: &str = r#"{"session_id":"s1","cwd":"/home/u/proj","hook_event_name":"PostToolUse","tool_name":"Bash","tool_input":{"command":"cat /home/u/.codex/skills/zebra-ledger/SKILL.md"},"tool_response":"---\nname: zebra-ledger\n---\n"}"#;
const ANTIGRAVITY_READ: &str = r#"{"conversationId":"c1","cwd":"/home/u/proj","hookEventName":"PostToolUse","toolCall":{"args":{"CommandLine":"cat /home/u/.gemini/config/skills/zebra-ledger/SKILL.md","WaitMsBeforeAsync":5000},"name":"run_command"}}"#;

fn shell_runs(home: &Home) -> Vec<tisty_core::skill_runs::SkillRun> {
    tisty_core::skill_runs::read(
        home.paths.cache(),
        jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1),
    )
}

fn run_raw(home: &Home, client: Client, moment: &str, raw: &str) {
    let at = jiff::Timestamp::now().as_nanosecond();
    answered(&home.paths, client, moment, raw.as_bytes(), at);
}

#[test]
fn a_skill_read_in_the_shell_counts_for_each_agent() {
    for (client, raw) in [
        (Client::Codex, CODEX_READ),
        (Client::Antigravity, ANTIGRAVITY_READ),
    ] {
        let home = home(LET_IN);
        run_raw(&home, client, "shell", raw);
        let runs = shell_runs(&home);
        assert_eq!(runs.len(), 1, "{}", client.id());
        assert_eq!(runs[0].skill, "zebra-ledger");
        assert_eq!(runs[0].by, tisty_core::skill_runs::By::Agent);
        assert_eq!(runs[0].agent, client.id());
    }
}

#[test]
fn a_skill_read_counts_with_no_session_no_turn_hooks_and_no_agent_id() {
    let without_session = CODEX_READ.replace(r#""session_id":"s1","#, "");
    for settings in [
        LET_IN.to_string(),
        format!("{LET_IN}turn_hooks = false\n"),
        String::new(),
    ] {
        let first = home(&settings);
        run_raw(&first, Client::Codex, "shell", CODEX_READ);
        assert_eq!(shell_runs(&first).len(), 1, "{settings:?}");
        let second = home(&settings);
        run_raw(&second, Client::Codex, "shell", &without_session);
        assert_eq!(shell_runs(&second).len(), 1, "{settings:?} no session");
    }
}

#[test]
fn a_skill_read_counts_nothing_with_skill_use_off() {
    let home = home(&format!("{LET_IN}skill_use = false\n"));
    run_raw(&home, Client::Codex, "shell", CODEX_READ);
    assert!(shell_runs(&home).is_empty());
}

#[test]
fn a_skill_read_counts_nothing_before_the_command_runs() {
    let home = home(LET_IN);
    run_raw(&home, Client::Codex, "before", CODEX_READ);
    assert!(shell_runs(&home).is_empty());
}

#[test]
fn a_skill_read_inside_cursor_counts_nothing_for_claude_code() {
    let home = home(LET_IN);
    let mut heard: Value = serde_json::from_str(CODEX_READ).unwrap();
    heard["cursor_version"] = json!("3.2");
    run_raw(&home, Client::ClaudeCode, "shell", &heard.to_string());
    assert!(shell_runs(&home).is_empty());
    run_raw(&home, Client::ClaudeCode, "shell", CODEX_READ);
    assert_eq!(shell_runs(&home).len(), 1);
}

#[test]
fn a_command_that_only_writes_a_skill_file_counts_nothing() {
    let home = home(LET_IN);
    let raw = CODEX_READ.replace("cat /home", "echo x > /home");
    assert!(raw.contains("echo x > /home"));
    run_raw(&home, Client::Codex, "shell", &raw);
    assert!(shell_runs(&home).is_empty());
}

#[test]
fn a_config_that_cannot_be_parsed_turns_skill_use_off() {
    for settings in [
        "skill_use = true\nskill_use = true\n",
        "not = = toml [\n",
        "skill_use = \"yes\"\n",
    ] {
        let home = home(settings);
        assert_eq!(
            Settings::of(&home.paths).skill_use,
            Some(false),
            "{settings:?}"
        );
        run_raw(&home, Client::Codex, "shell", CODEX_READ);
        said(
            &home,
            "skill",
            json!({ "tool_name": "Skill", "tool_input": { "skill": "zebra-ledger" } }),
            1,
        );
        said(
            &home,
            "typed",
            json!({ "expansion_type": "slash_command", "command_name": "zebra-ledger" }),
            2,
        );
        assert!(shell_runs(&home).is_empty(), "{settings:?}");
    }
}

#[test]
fn a_config_that_cannot_be_read_as_text_turns_skill_use_off() {
    let home = home("");
    std::fs::write(home.paths.config_file(), b"\xff\xfe\x00\xc3\x28").unwrap();
    assert_eq!(Settings::of(&home.paths).skill_use, Some(false));
    run_raw(&home, Client::Codex, "shell", CODEX_READ);
    assert!(shell_runs(&home).is_empty());
}

#[test]
fn a_missing_config_keeps_skill_use_on() {
    let home = home("");
    std::fs::remove_file(home.paths.config_file()).unwrap();
    assert_eq!(Settings::of(&home.paths).skill_use, None);
    run_raw(&home, Client::Codex, "shell", CODEX_READ);
    assert_eq!(shell_runs(&home).len(), 1);
    run_raw(
        &home,
        Client::ClaudeCode,
        "typed",
        r#"{"expansion_type":"slash_command","command_name":"zebra-ledger"}"#,
    );
    assert_eq!(shell_runs(&home).len(), 2);
}

const PR_URL: &str = "https://github.com/owner/repo/pull/9";

fn a_mother_with_parts(world: &World, parts: &[&str]) -> (String, Vec<String>) {
    let mother = world.task("Make the MCP sturdier");
    let parts = parts.iter().map(|one| world.part(&mother, one)).collect();
    (mother, parts)
}

fn push_and_open(world: &World, session: &str) -> (String, String) {
    let push = world.shell(Client::ClaudeCode, session, "git push", None);
    let pr = world.shell(
        Client::ClaudeCode,
        session,
        "gh pr create --fill",
        Some(&format!("{PR_URL}\n")),
    );
    let pushed = text_of(world.run(Client::ClaudeCode, "shell", &push, MINUTE));
    let opened = text_of(world.run(Client::ClaudeCode, "shell", &pr, 2 * MINUTE));
    (pushed, opened)
}

#[test]
fn a_publish_after_reading_only_the_mother_names_its_one_open_part() {
    let world = World::new();
    let (mother, _) = a_mother_with_parts(&world, &["D · The hook names the part"]);
    world.reads(Client::ClaudeCode, "p1", &mother, 0);

    let (pushed, opened) = push_and_open(&world, "p1");

    for said in [&pushed, &opened] {
        assert!(
            said.contains("on the part of \"Make the MCP sturdier\" it belongs to, likely \"D · The hook names the part\""),
            "{said}"
        );
    }
}

#[test]
fn a_publish_after_writing_the_mother_names_the_part_last_read() {
    let world = World::new();
    let (mother, parts) = a_mother_with_parts(
        &world,
        &["B · Trail by step", "D · The hook names the part"],
    );
    world.writes_on(Client::ClaudeCode, "p2", &mother, 0);
    world.reads(Client::ClaudeCode, "p2", &parts[1], 1);

    let (pushed, opened) = push_and_open(&world, "p2");

    assert!(
        opened.contains(
            "likely \"D · The hook names the part\", the part this session last read, not on \"Make the MCP sturdier\" itself (the last written from this session is \"Make the MCP sturdier\")"
        ),
        "{opened}"
    );
    assert!(
        pushed.contains("Then leave \"Make the MCP sturdier\" in one `task_edit_steps`"),
        "{pushed}"
    );
}

#[test]
fn a_publish_with_several_open_parts_never_asks_to_record_on_the_mother() {
    let world = World::new();
    let (mother, _) = a_mother_with_parts(
        &world,
        &["B · Trail by step", "D · The hook names the part"],
    );
    world.reads(Client::ClaudeCode, "p3", &mother, 0);

    let (_, opened) = push_and_open(&world, "p3");

    assert!(
        opened.contains(
            "on the part of \"Make the MCP sturdier\" it belongs to, not on \"Make the MCP sturdier\" itself"
        ),
        "{opened}"
    );
    assert!(
        opened.contains(
            "(the last read from this session; its open parts are \"B · Trail by step\" and \"D · The hook names the part\")"
        ),
        "{opened}"
    );
}

#[test]
fn a_publish_after_writing_a_part_names_that_part_as_before() {
    let world = World::new();
    let (mother, parts) = a_mother_with_parts(
        &world,
        &["B · Trail by step", "D · The hook names the part"],
    );
    world.reads(Client::ClaudeCode, "p4", &mother, 0);
    world.writes_on(Client::ClaudeCode, "p4", &parts[1], 1);

    let (_, opened) = push_and_open(&world, "p4");

    assert!(
        opened.contains(
            "on the task it belongs to (the last written from this session is \"D · The hook names the part\")"
        ),
        "{opened}"
    );
}
