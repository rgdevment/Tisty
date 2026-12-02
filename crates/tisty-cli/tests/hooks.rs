use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

fn tisty(home: &TempDir, args: &[&str]) -> Output {
    let root = home.path();
    Command::new(env!("CARGO_BIN_EXE_tisty"))
        .args(args)
        .env("TISTY_DATA", root.join("data"))
        .env("TISTY_CONFIG", root.join("config"))
        .env("TISTY_CACHE", root.join("cache"))
        .env("LANG", "en_US.UTF-8")
        .env_remove("LC_ALL")
        .output()
        .unwrap()
}

fn printed(target: &str) -> (Output, String) {
    let home = tempfile::tempdir().unwrap();
    let out = tisty(&home, &["hooks", target]);
    let said = String::from_utf8(out.stdout.clone()).unwrap();
    (out, said)
}

fn json_of(target: &str) -> Value {
    let (out, said) = printed(target);
    assert!(out.status.success());
    serde_json::from_str(&said).unwrap()
}

#[test]
fn the_claude_plugin_hooks_are_json_and_stay_frozen() {
    insta::assert_json_snapshot!(json_of("claude-plugin"));
}

#[test]
fn the_gemini_extension_hooks_are_json_and_stay_frozen() {
    insta::assert_json_snapshot!(json_of("gemini-extension"));
}

#[test]
fn the_claude_session_start_runs_the_plugin_hook_for_fifteen_seconds() {
    let hooks = json_of("claude-plugin");
    let run = &hooks["SessionStart"][0]["hooks"][0];
    assert_eq!(
        run["command"],
        "node \"${CLAUDE_PLUGIN_ROOT}/server/hook.mjs\" claude-code start"
    );
    assert_eq!(run["timeout"], 15);
    assert_eq!(run["type"], "command");
}

#[test]
fn the_gemini_before_hook_is_named_and_timed_in_milliseconds() {
    let hooks = json_of("gemini-extension");
    let run = &hooks["BeforeTool"][0]["hooks"][0];
    assert_eq!(run["name"], "tisty-before");
    assert_eq!(run["timeout"], 10000);
    assert_eq!(
        run["command"],
        "node \"${extensionPath}${/}plugins${/}tisty${/}server${/}hook.mjs\" gemini-cli before"
    );
}

#[test]
fn the_cursor_plugin_prints_an_empty_object() {
    let (out, said) = printed("cursor-plugin");
    assert!(out.status.success());
    assert_eq!(said, "{}\n");
}

#[test]
fn an_unknown_target_is_refused_on_stderr() {
    let (out, said) = printed("nowhere");
    assert_eq!(out.status.code(), Some(1));
    assert!(said.is_empty());
    assert!(!out.stderr.is_empty());
}

#[test]
fn no_target_is_refused_on_stderr() {
    let home = tempfile::tempdir().unwrap();
    let out = tisty(&home, &["hooks"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(!out.stderr.is_empty());
}

#[test]
fn two_targets_are_refused_on_stderr() {
    let home = tempfile::tempdir().unwrap();
    let out = tisty(&home, &["hooks", "claude-plugin", "gemini-extension"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(!out.stderr.is_empty());
}

#[test]
fn the_help_lists_hooks_indented() {
    let home = tempfile::tempdir().unwrap();
    let out = tisty(&home, &["--help"]);
    assert!(out.status.success());
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.lines().any(|line| line.starts_with("  hooks ")),
        "{said:?}"
    );
}
