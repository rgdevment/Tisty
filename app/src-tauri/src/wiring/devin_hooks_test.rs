use std::path::Path;

use serde_json::{Value, json};
use tisty_core::agents::{Event, Tools};

use super::*;
use crate::wiring::places::Os;
use crate::wiring::user_hooks::{self, Hook};

fn place(home: &Path, os: Os, command: &str) -> Place {
    Place {
        distro: None,
        os,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: Some(home.join("AppData").join("Roaming")),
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

const OTHER_KEYS: &str =
    "{\n  \"read_config_from\": { \"claude\": true },\n  \"permissions\": {}\n}\n";

const GUARD: Hook = Hook {
    name: "guard.sh",
    event: Event::BeforeTool,
    tools: Tools::Shell,
    timeout: 5,
    wsl: None,
};

#[test]
fn devin_keeps_its_file_in_appdata_on_windows_and_in_config_elsewhere() {
    let tmp = tempfile::tempdir().unwrap();
    let win = place(tmp.path(), Os::Windows, "C:\\tisty.exe");
    let mac = place(tmp.path(), Os::Macos, "/opt/tisty");
    let linux = place(tmp.path(), Os::Linux, "/opt/tisty");
    let wsl = Place {
        distro: Some("Ubuntu".to_string()),
        ..place(tmp.path(), Os::Windows, "/mnt/c/tisty")
    };

    assert_eq!(
        Kind::Devin.file(&win).unwrap(),
        tmp.path().join("AppData/Roaming/devin/config.json")
    );
    for here in [&mac, &linux, &wsl] {
        assert_eq!(
            Kind::Devin.file(here).unwrap(),
            tmp.path().join(".config/devin/config.json")
        );
    }
    assert!(!alone(Kind::Devin));
    assert_eq!(Kind::Devin.root(), Some("hooks"));
}

#[test]
fn devin_without_appdata_on_windows_has_no_file() {
    let tmp = tempfile::tempdir().unwrap();
    let win = Place {
        appdata: None,
        ..place(tmp.path(), Os::Windows, "C:\\tisty.exe")
    };

    assert_eq!(Kind::Devin.file(&win), None);
}

#[test]
fn devin_is_written_every_table_entry_with_its_matcher_command_and_seconds() {
    let (_tmp, here) = linux();

    let now = read(&with(Kind::Devin, "", &here).unwrap());

    let start = &now["hooks"]["SessionStart"];
    assert_eq!(start.as_array().unwrap().len(), 1);
    assert!(start[0].get("matcher").is_none());
    assert_eq!(
        start[0]["hooks"][0],
        json!({ "type": "command", "command": "'/opt/tisty' hook devin start", "timeout": 15 })
    );

    let pre = now["hooks"]["PreToolUse"].as_array().unwrap();
    assert_eq!(pre.len(), 1);
    assert_eq!(pre[0]["matcher"], "^(write|exec|apply_patch)$");
    assert_eq!(
        pre[0]["hooks"][0],
        json!({ "type": "command", "command": "'/opt/tisty' hook devin before", "timeout": 10 })
    );

    let post = now["hooks"]["PostToolUse"].as_array().unwrap();
    assert_eq!(post.len(), 3);
    assert_eq!(post[0]["matcher"], "^(write|edit|apply_patch)$");
    assert_eq!(
        post[0]["hooks"][0]["command"],
        "'/opt/tisty' hook devin tool"
    );
    assert_eq!(post[1]["matcher"], "^mcp__tisty__");
    assert_eq!(
        post[1]["hooks"][0]["command"],
        "'/opt/tisty' hook devin tool"
    );
    assert_eq!(post[2]["matcher"], "^exec$");
    assert_eq!(
        post[2]["hooks"][0]["command"],
        "'/opt/tisty' hook devin shell"
    );
    for one in post {
        assert_eq!(one["hooks"][0]["timeout"], 10);
        assert_eq!(one["hooks"][0]["type"], "command");
        assert!(one["hooks"][0].get("name").is_none());
    }

    let stop = &now["hooks"]["Stop"];
    assert_eq!(stop.as_array().unwrap().len(), 1);
    assert_eq!(
        stop[0]["hooks"][0]["command"],
        "'/opt/tisty' hook devin stop"
    );
    assert_eq!(stop[0]["hooks"][0]["timeout"], 10);
    assert_eq!(now.as_object().unwrap().len(), 1);
}

#[test]
fn devin_keeps_every_other_key_of_its_config_when_wired() {
    let (_tmp, here) = linux();

    let now = with(Kind::Devin, OTHER_KEYS, &here).unwrap();

    let told = read(&now);
    assert_eq!(told["read_config_from"], json!({ "claude": true }));
    assert_eq!(told["permissions"], json!({}));
    assert!(hooked(Kind::Devin, &now));
    assert!(!apart_here(Kind::Devin, &now, &here));
}

#[test]
fn devin_is_hooked_and_unhooked_leaving_the_other_keys_and_no_hook_of_tisty() {
    let (_tmp, here) = linux();
    let now = with(Kind::Devin, OTHER_KEYS, &here).unwrap();

    let back = without(Kind::Devin, &now).unwrap();

    assert!(!hooked(Kind::Devin, &back));
    let told = read(&back);
    assert_eq!(told["read_config_from"], json!({ "claude": true }));
    assert_eq!(told["permissions"], json!({}));
    assert_eq!(told["hooks"], json!({}));
}

#[test]
fn wiring_devin_twice_is_the_same_config() {
    let (_tmp, here) = linux();
    let once = with(Kind::Devin, OTHER_KEYS, &here).unwrap();

    let twice = with(Kind::Devin, &once, &here).unwrap();

    assert_eq!(read(&once), read(&twice));
}

#[test]
fn devin_quotes_for_cmd_on_windows_and_posix_elsewhere() {
    let tmp = tempfile::tempdir().unwrap();
    let win = place(
        tmp.path(),
        Os::Windows,
        "C:\\Program Files\\Tisty\\tisty.exe",
    );
    let mac = place(tmp.path(), Os::Macos, "/Apps/It's Tisty/tisty");
    let wsl = Place {
        distro: Some("Ubuntu".to_string()),
        ..place(tmp.path(), Os::Windows, "/mnt/c/tisty")
    };

    let on_win = read(&with(Kind::Devin, "", &win).unwrap());
    let on_mac = read(&with(Kind::Devin, "", &mac).unwrap());
    let on_wsl = read(&with(Kind::Devin, "", &wsl).unwrap());

    assert_eq!(
        on_win["hooks"]["Stop"][0]["hooks"][0]["command"],
        "\"C:\\Program Files\\Tisty\\tisty.exe\" hook devin stop"
    );
    assert_eq!(
        on_mac["hooks"]["Stop"][0]["hooks"][0]["command"],
        "'/Apps/It'\\''s Tisty/tisty' hook devin stop"
    );
    assert_eq!(
        on_wsl["hooks"]["Stop"][0]["hooks"][0]["command"],
        "'/mnt/c/tisty' hook devin stop"
    );
}

#[test]
fn what_tisty_wrote_for_devin_is_read_back_whatever_the_path() {
    let tmp = tempfile::tempdir().unwrap();
    for (os, command) in [
        (Os::Windows, "C:\\Users\\O'Neil & Co\\tisty.exe"),
        (Os::Linux, "/opt/it's/tisty"),
        (Os::Macos, "/Apps/Tisty App/tisty"),
    ] {
        let here = place(tmp.path(), os, command);
        let now = with(Kind::Devin, OTHER_KEYS, &here).unwrap();

        assert!(hooked(Kind::Devin, &now), "{command}");
        assert!(!apart(Kind::Devin, &now), "{command}");
    }
}

#[test]
fn devin_is_repointed_in_place_when_the_program_moved() {
    let tmp = tempfile::tempdir().unwrap();
    let old = place(tmp.path(), Os::Linux, "/opt/old/tisty");
    let here = place(tmp.path(), Os::Linux, "/opt/new/tisty");
    let was = with(Kind::Devin, OTHER_KEYS, &old).unwrap();

    let now = repointed(Kind::Devin, &was, &here, &["/opt/old/tisty".to_string()]).unwrap();

    assert_eq!(now, was.replace("/opt/old/tisty", "/opt/new/tisty"));
    let told = read(&now);
    assert_eq!(told["read_config_from"], json!({ "claude": true }));
    assert_eq!(told["hooks"]["Stop"][0]["hooks"][0]["timeout"], 10);
}

#[test]
fn devin_is_seen_on_with_its_file_and_nothing_missing_after_it_is_wired() {
    let (_tmp, here) = linux();
    let at = Kind::Devin.file(&here).unwrap();
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, with(Kind::Devin, OTHER_KEYS, &here).unwrap()).unwrap();

    let seen = seen(Kind::Devin, &here).unwrap();

    assert!(seen.on);
    assert!(!seen.apart);
    assert!(!seen.lacks_before);
    assert_eq!(seen.at, at.display().to_string());
}

#[test]
fn devin_is_apart_when_the_person_runs_tisty_her_own_way() {
    let (_tmp, here) = linux();
    let was = r#"{ "hooks": { "Stop": [ { "hooks": [ { "type": "command", "command": "quiet.exe tisty hook devin stop", "timeout": 5 } ] } ] } }"#;

    assert!(apart(Kind::Devin, was));
    assert!(apart_here(Kind::Devin, was, &here));
    assert_eq!(with(Kind::Devin, was, &here), None);
}

#[test]
fn devin_is_not_apart_while_the_person_keeps_hooks_of_her_own_beside_it() {
    let (_tmp, here) = linux();
    let was = "{\n  \"hooks\": {\n    \"Stop\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"say hi\" } ] } ]\n  }\n}\n";

    let now = with(Kind::Devin, was, &here).unwrap();

    assert!(!apart_here(Kind::Devin, &now, &here));
    assert_eq!(read(&now)["hooks"]["Stop"].as_array().unwrap().len(), 2);
    let back = without(Kind::Devin, &now).unwrap();
    assert_eq!(read(&back), read(was));
}

#[test]
fn devin_refuses_a_config_it_cannot_read() {
    let (_tmp, here) = linux();

    assert_eq!(with(Kind::Devin, "[1, 2]", &here), None);
    assert_eq!(with(Kind::Devin, "not json", &here), None);
    assert_eq!(with(Kind::Devin, "{ \"hooks\": [] }", &here), None);
}

#[test]
fn the_hooks_of_the_person_land_in_devin_at_the_right_event_and_matcher() {
    let (_tmp, here) = linux();
    for (event, tools, name, matcher) in [
        (
            Event::BeforeTool,
            Tools::Shell,
            "PreToolUse",
            Some("^exec$"),
        ),
        (
            Event::BeforeTool,
            Tools::Write,
            "PreToolUse",
            Some("^(write|edit|apply_patch)$"),
        ),
        (Event::AfterTool, Tools::Mcp, "PostToolUse", Some("^mcp__")),
        (Event::Prompt, Tools::Any, "UserPromptSubmit", None),
        (Event::Start, Tools::Any, "SessionStart", None),
        (Event::Stop, Tools::Any, "Stop", None),
    ] {
        let hook = Hook {
            event,
            tools,
            ..GUARD
        };

        let now = user_hooks::with(Kind::Devin, OTHER_KEYS, &here, &hook).unwrap();

        let told = read(&now);
        assert_eq!(told["permissions"], json!({}), "{name}");
        let placed = told["hooks"][name].as_array().unwrap();
        assert_eq!(placed.len(), 1, "{name}");
        assert_eq!(
            placed[0].get("matcher").and_then(Value::as_str),
            matcher,
            "{name}"
        );
        assert_eq!(placed[0]["hooks"][0]["type"], "command", "{name}");
        assert!(
            placed[0]["hooks"][0]["command"]
                .to_string()
                .contains("guard.sh"),
            "{now}"
        );
        let back = user_hooks::without(Kind::Devin, &now, "guard.sh").unwrap();
        assert_eq!(read(&back)["permissions"], json!({}), "{name}");
        assert!(read(&back)["hooks"].get(name).is_none(), "{back}");
    }
}

#[test]
fn the_hooks_of_the_person_and_tistys_live_together_in_devin_and_leave_apart() {
    let (_tmp, here) = linux();
    let own = with(Kind::Devin, OTHER_KEYS, &here).unwrap();
    let both = user_hooks::with(Kind::Devin, &own, &here, &GUARD).unwrap();

    assert!(hooked(Kind::Devin, &both));
    assert!(!apart(Kind::Devin, &both));
    let only_own = user_hooks::without(Kind::Devin, &both, "guard.sh").unwrap();
    assert_eq!(only_own, own);
    let only_user = without(Kind::Devin, &both).unwrap();
    assert_eq!(user_hooks::programs(Kind::Devin, &only_user).len(), 1);
    let none = user_hooks::without(Kind::Devin, &only_user, "guard.sh").unwrap();
    let told = read(&none);
    assert_eq!(told["read_config_from"], json!({ "claude": true }));
    assert_eq!(told["hooks"], json!({}));
}
