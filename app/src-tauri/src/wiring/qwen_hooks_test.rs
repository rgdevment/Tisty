use std::path::Path;

use serde_json::{Value, json};

use super::*;
use crate::wiring::places::Os;

fn place(home: &Path, os: Os, command: &str) -> Place {
    Place {
        distro: None,
        os,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: Vec::new(),
        command: command.to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

fn linux() -> (tempfile::TempDir, Place) {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), Os::Linux, "/opt/tisty");
    (tmp, here)
}

fn read(text: &str) -> Value {
    json::value(text).unwrap()
}

#[test]
fn qwen_writes_milliseconds_names_and_matchers_into_settings_json() {
    let (tmp, here) = linux();
    assert_eq!(
        Kind::Qwen.file(&here).unwrap(),
        tmp.path().join(".qwen").join("settings.json")
    );
    assert!(!alone(Kind::Qwen));

    let now = read(&with(Kind::Qwen, "{\n  \"theme\": \"dark\"\n}\n", &here).unwrap());
    assert_eq!(now["theme"], "dark");
    assert_eq!(now["hooks"]["SessionStart"][0]["matcher"], "*");
    let start = &now["hooks"]["SessionStart"][0]["hooks"][0];
    assert_eq!(start["name"], "tisty-start");
    assert_eq!(start["type"], "command");
    assert_eq!(start["command"], "'/opt/tisty' hook qwen start");
    assert_eq!(start["timeout"], 15_000);

    let pre = &now["hooks"]["PreToolUse"][0];
    assert_eq!(pre["matcher"], "^(write_file|run_shell_command)$");
    assert_eq!(pre["hooks"][0]["name"], "tisty-before");
    assert_eq!(pre["hooks"][0]["timeout"], 10_000);
    assert_eq!(pre["hooks"][0]["command"], "'/opt/tisty' hook qwen before");

    let post = now["hooks"]["PostToolUse"].as_array().unwrap();
    assert_eq!(post.len(), 4);
    assert_eq!(post[0]["matcher"], "^(write_file|edit)$");
    assert_eq!(post[1]["matcher"], "^mcp__tisty__");
    assert_eq!(post[2]["matcher"], "^run_shell_command$");
    assert_eq!(post[2]["hooks"][0]["timeout"], 10_000);
    assert_eq!(post[2]["hooks"][0]["name"], "tisty-shell");
    assert_eq!(post[3]["matcher"], "^skill$");
    assert_eq!(post[3]["hooks"][0]["name"], "tisty-skill");
    assert_eq!(
        post[3]["hooks"][0]["command"],
        "'/opt/tisty' hook qwen skill"
    );

    let typed = now["hooks"]["UserPromptExpansion"].as_array().unwrap();
    assert_eq!(typed.len(), 1);
    assert!(typed[0].get("matcher").is_none());
    assert_eq!(typed[0]["hooks"][0]["name"], "tisty-typed");
    assert_eq!(
        typed[0]["hooks"][0]["command"],
        "'/opt/tisty' hook qwen typed"
    );

    assert_eq!(now["hooks"]["Stop"][0]["hooks"][0]["name"], "tisty-stop");
    assert_eq!(now["hooks"]["Stop"][0]["hooks"][0]["timeout"], 10_000);
}

#[test]
fn qwen_never_matches_the_replace_tool_of_gemini() {
    let (_tmp, here) = linux();

    let now = with(Kind::Qwen, "", &here).unwrap();

    assert!(!now.contains("replace"), "{now}");
    assert!(now.contains("^(write_file|edit)$"));
}

#[test]
fn qwen_and_factory_quote_for_cmd_on_windows_and_posix_elsewhere() {
    let tmp = tempfile::tempdir().unwrap();
    let win = place(tmp.path(), Os::Windows, "C:\\Users\\O'Neil & Co\\tisty.exe");
    let mac = place(tmp.path(), Os::Macos, "/Apps/It's Tisty/tisty");
    let wsl = Place {
        distro: Some("Ubuntu".to_string()),
        ..place(tmp.path(), Os::Windows, "/mnt/c/tisty")
    };

    let on_win = read(&with(Kind::Qwen, "", &win).unwrap());
    let on_mac = read(&with(Kind::Qwen, "", &mac).unwrap());
    let on_wsl = read(&with(Kind::Qwen, "", &wsl).unwrap());

    assert_eq!(
        on_win["hooks"]["Stop"][0]["hooks"][0]["command"],
        "\"C:\\Users\\O'Neil & Co\\tisty.exe\" hook qwen stop"
    );
    assert_eq!(
        on_mac["hooks"]["Stop"][0]["hooks"][0]["command"],
        "'/Apps/It'\\''s Tisty/tisty' hook qwen stop"
    );
    assert_eq!(
        on_wsl["hooks"]["Stop"][0]["hooks"][0]["command"],
        "'/mnt/c/tisty' hook qwen stop"
    );
}

#[test]
fn qwen_hooks_sit_beside_the_mcp_server_and_the_rest_of_settings_json() {
    let (_tmp, here) = linux();
    let was = "{\n  \"theme\": \"dark\",\n  \"mcpServers\": {\n    \"tisty\": { \"command\": \"/opt/tisty\", \"args\": [\"mcp\"] }\n  },\n  \"hooks\": {\n    \"Notification\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"say hi\" } ] } ]\n  }\n}\n";

    let now = with(Kind::Qwen, was, &here).unwrap();

    let told = read(&now);
    assert_eq!(told["mcpServers"]["tisty"]["args"][0], "mcp");
    assert_eq!(told["hooks"]["Notification"].as_array().unwrap().len(), 1);
    assert!(hooked(Kind::Qwen, &now));
    assert_eq!(without(Kind::Qwen, &now).unwrap(), was);
}

#[test]
fn disconnecting_the_hooks_of_qwen_leaves_its_mcp_server_in_the_same_file() {
    let (_tmp, here) = linux();
    let was = "{\n  \"mcpServers\": {\n    \"tisty\": { \"command\": \"/opt/tisty\", \"args\": [\"mcp\"] }\n  }\n}\n";
    let now = with(Kind::Qwen, was, &here).unwrap();

    let back = without(Kind::Qwen, &now).unwrap();

    assert!(!hooked(Kind::Qwen, &back));
    let told = read(&back);
    assert_eq!(told["mcpServers"], read(was)["mcpServers"]);
    assert_eq!(told["hooks"], json!({}));
}

#[test]
fn qwen_is_repointed_in_place_with_its_names_and_milliseconds_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let old = place(tmp.path(), Os::Linux, "/opt/old/tisty");
    let here = place(tmp.path(), Os::Linux, "/opt/new/tisty");
    let was = with(Kind::Qwen, "{\n  \"theme\": \"dark\"\n}\n", &old).unwrap();

    let now = repointed(Kind::Qwen, &was, &here, &["/opt/old/tisty".to_string()]).unwrap();

    assert_eq!(now, was.replace("/opt/old/tisty", "/opt/new/tisty"));
    assert_eq!(
        read(&now)["hooks"]["Stop"][0]["hooks"][0]["timeout"],
        json!(10_000)
    );
}

#[test]
fn qwen_is_not_apart_while_the_person_keeps_hooks_of_her_own_beside_it() {
    let (_tmp, here) = linux();
    let was = "{\n  \"hooks\": {\n    \"Stop\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"say hi\" } ] } ]\n  }\n}\n";

    let now = with(Kind::Qwen, was, &here).unwrap();

    assert!(!apart_here(Kind::Qwen, &now, &here));
    assert_eq!(read(&now)["hooks"]["Stop"].as_array().unwrap().len(), 2);
}
