use std::path::Path;

use serde_json::{Value, json};
use tisty_core::agents::{Event, Tools};

use crate::wiring::places::Os;
use crate::wiring::user_hooks::{self, Hook};
use crate::wiring::{hooks, json as text_json};

use super::super::{Shadow, Why};
use super::*;

const BOM: &str = "\u{feff}";
const FOREIGN: &str = r#"{ "hooks": [ { "type": "command", "command": "say hi" } ] }"#;
const OTHER: &str = r#"{ "type": "command", "command": "other.sh" }"#;
const GUARD: Hook = Hook {
    name: "guard.sh",
    event: Event::BeforeTool,
    tools: Tools::Shell,
    timeout: 5,
    wsl: None,
};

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

fn put(home: &Path, rel: &str, text: &str) {
    let at = home.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn read(text: &str) -> Value {
    text_json::value(text).unwrap()
}

fn connect(text: &str, here: &Place) -> String {
    hooks::with(Kind::Factory, text, here).unwrap()
}

fn disconnect(text: &str) -> String {
    hooks::without(Kind::Factory, text).unwrap()
}

fn settings_with(event: &str, entry: &str) -> String {
    format!("{{\n  \"hooks\": {{\n    \"{event}\": [ {{ \"hooks\": [ {entry} ] }} ]\n  }}\n}}\n")
}

fn refused(text: &str, here: &Place) -> bool {
    hooks::with(Kind::Factory, text, here).is_none() && hooks::apart_here(Kind::Factory, text, here)
}

#[test]
fn factory_writes_its_hooks_at_the_top_of_hooks_json_in_seconds() {
    let (tmp, here) = linux();
    assert_eq!(
        Kind::Factory.file(&here).unwrap(),
        tmp.path().join(".factory").join("hooks.json")
    );
    assert!(!hooks::alone(Kind::Factory));

    let now = read(&connect("", &here));

    assert!(now.get("hooks").is_none());
    assert_eq!(now["SessionStart"][0].get("matcher"), None);
    let start = &now["SessionStart"][0]["hooks"][0];
    assert_eq!(start.get("name"), None);
    assert_eq!(start["type"], "command");
    assert_eq!(start["command"], "'/opt/tisty' hook factory start");
    assert_eq!(start["timeout"], 15);

    let pre = &now["PreToolUse"][0];
    assert_eq!(pre["matcher"], "^(Create|Execute)$");
    assert_eq!(pre["hooks"][0]["timeout"], 10);
    assert_eq!(
        pre["hooks"][0]["command"],
        "'/opt/tisty' hook factory before"
    );

    let post = now["PostToolUse"].as_array().unwrap();
    assert_eq!(post.len(), 3);
    assert_eq!(post[0]["matcher"], "^(Create|Edit|ApplyPatch)$");
    assert_eq!(post[1]["matcher"], "^(tisty___|mcp__tisty__)");
    assert_eq!(post[2]["matcher"], "^Execute$");
    assert_eq!(post[2]["hooks"][0]["timeout"], 10);

    assert_eq!(now["Stop"][0]["hooks"][0]["timeout"], 10);
}

#[test]
fn factory_quotes_the_program_for_cmd_on_windows_and_for_posix_elsewhere() {
    let tmp = tempfile::tempdir().unwrap();
    let win = place(tmp.path(), Os::Windows, "C:\\Users\\O'Neil & Co\\tisty.exe");
    let mac = place(tmp.path(), Os::Macos, "/Apps/It's Tisty/tisty");

    let on_win = read(&connect("", &win));
    let on_mac = read(&connect("", &mac));

    assert_eq!(
        on_win["Stop"][0]["hooks"][0]["command"],
        "\"C:\\Users\\O'Neil & Co\\tisty.exe\" hook factory stop"
    );
    assert_eq!(
        on_mac["Stop"][0]["hooks"][0]["command"],
        "'/Apps/It'\\''s Tisty/tisty' hook factory stop"
    );
}

#[test]
fn connecting_into_an_empty_file_or_an_empty_object_writes_a_flat_file() {
    let (_tmp, here) = linux();
    for was in ["", "  \n", "{}", "{\n}\n", "\u{feff}{}"] {
        let now = connect(was, &here);

        let told = read(&now);
        assert!(told.get("hooks").is_none(), "{was:?}");
        assert_eq!(told.as_object().unwrap().len(), 4, "{was:?} {now}");
        assert!(hooks::hooked(Kind::Factory, &now), "{was:?}");
        assert!(!hooks::apart_here(Kind::Factory, &now, &here), "{was:?}");
    }
}

#[test]
fn a_missing_hooks_json_is_seen_as_not_connected_and_not_apart() {
    let (tmp, here) = linux();

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(!seen.on && !seen.apart && !seen.unread);
    assert!(seen.at.ends_with("hooks.json"));
    assert!(!tmp.path().join(".factory").exists());
}

#[test]
fn a_round_trip_returns_the_file_byte_for_byte() {
    let (_tmp, here) = linux();
    let files = [
        format!(
            "{BOM}{{\n  // my note\n  \"hooksDisabled\": true,\n  \"Notification\": [ {FOREIGN} ],\n  /* tail */\n  \"Other\": 1\n}}\n"
        ),
        format!("{{\n  \"Notification\": [ {FOREIGN} ]\n}}\n"),
        format!("{{\n  \"Stop\": [ {FOREIGN} ],\n  \"hooksDisabled\": false\n}}\n"),
        format!("{BOM}{{\n  \"Stop\": [\n    // keep\n    {FOREIGN}\n  ]\n}}\n"),
    ];
    for was in files {
        let now = connect(&was, &here);
        assert_ne!(now, was);
        assert!(hooks::hooked(Kind::Factory, &now), "{was}");

        let back = disconnect(&now);

        assert_eq!(back, was, "{now}");
    }
}

#[test]
fn a_round_trip_into_an_empty_file_leaves_no_event_behind() {
    let (_tmp, here) = linux();

    let back = disconnect(&connect("", &here));

    assert_eq!(read(&back), json!({}), "{back}");
    assert!(!hooks::hooked(Kind::Factory, &back));
}

#[test]
fn hooks_disabled_and_the_byte_order_mark_survive_connecting_and_disconnecting() {
    let (_tmp, here) = linux();
    let was = format!("{BOM}{{\n  \"hooksDisabled\": true\n}}\n");

    let now = connect(&was, &here);

    assert!(now.starts_with(BOM), "{now}");
    assert_eq!(read(&now)["hooksDisabled"], true);
    let back = disconnect(&now);
    assert!(back.starts_with(BOM), "{back}");
    assert_eq!(read(&back), json!({ "hooksDisabled": true }));
}

#[test]
fn connecting_twice_writes_each_event_once() {
    let (_tmp, here) = linux();
    let once = connect("", &here);

    let twice = connect(&once, &here);

    assert_eq!(read(&twice), read(&once));
    assert_eq!(read(&twice)["PostToolUse"].as_array().unwrap().len(), 3);
}

#[test]
fn an_event_already_in_hooks_json_keeps_the_persons_entry_and_gains_ours() {
    let (tmp, here) = linux();
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("Stop", OTHER),
    );
    let was = format!("{{\n  \"Stop\": [ {FOREIGN} ]\n}}\n");

    let now = connect(&was, &here);

    let stop = read(&now)["Stop"].as_array().unwrap().clone();
    assert_eq!(stop.len(), 2);
    assert_eq!(stop[0], read(FOREIGN));
    assert_eq!(
        stop[1]["hooks"][0]["command"],
        "'/opt/tisty' hook factory stop"
    );
    assert!(!hooks::apart_here(Kind::Factory, &now, &here));
    assert_eq!(disconnect(&now), was);
}

#[test]
fn an_event_that_settings_json_holds_of_ours_alone_is_no_refusal() {
    let (tmp, here) = linux();
    for ours in [
        r#"{ "type": "command", "command": "'/old/tisty' hook factory stop" }"#,
        r#"{ "type": "command", "command": "'/old/tisty' run-hook --name guard.sh --agent factory" }"#,
    ] {
        put(
            tmp.path(),
            ".factory/settings.json",
            &settings_with("Stop", ours),
        );

        assert!(hooks::with(Kind::Factory, "", &here).is_some(), "{ours}");
    }
}

#[test]
fn an_event_that_settings_json_holds_of_the_persons_would_be_replaced_so_nothing_is_written() {
    let (tmp, here) = linux();
    for event in ["SessionStart", "PreToolUse", "PostToolUse", "Stop"] {
        put(
            tmp.path(),
            ".factory/settings.json",
            &settings_with(event, OTHER),
        );

        assert!(refused("", &here), "{event}");
        assert!(refused("{}", &here), "{event}");
        assert!(refused("{\n  \"Notification\": []\n}\n", &here), "{event}");
    }
}

#[test]
fn a_foreign_entry_in_settings_json_counts_beside_ours_in_the_same_event() {
    let (tmp, here) = linux();
    let both = r#"{ "hooks": { "Stop": [
        { "hooks": [ { "type": "command", "command": "'/x/tisty' hook factory stop" } ] },
        { "hooks": [ { "type": "command", "command": "other.sh" } ] }
    ] } }"#;
    put(tmp.path(), ".factory/settings.json", both);

    assert!(refused("", &here));
}

#[test]
fn a_bare_foreign_hook_in_settings_json_counts_too() {
    let (tmp, here) = linux();
    put(
        tmp.path(),
        ".factory/settings.json",
        r#"{ "hooks": { "Stop": [ { "type": "command", "command": "other.sh" } ] } }"#,
    );

    assert!(refused("", &here));
}

#[test]
fn events_that_settings_json_holds_outside_the_four_of_tisty_are_no_refusal() {
    let (tmp, here) = linux();
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("Notification", OTHER),
    );

    assert!(hooks::with(Kind::Factory, "", &here).is_some());
    assert!(!hooks::apart_here(Kind::Factory, "", &here));
}

#[test]
fn a_settings_json_without_hooks_or_with_an_empty_event_is_no_refusal() {
    let (tmp, here) = linux();
    for settings in [
        "",
        "{}",
        "{ \"model\": \"x\" }",
        "{ \"hooks\": {} }",
        "{ \"hooks\": { \"Stop\": [] } }",
    ] {
        put(tmp.path(), ".factory/settings.json", settings);

        assert!(
            hooks::with(Kind::Factory, "", &here).is_some(),
            "{settings:?}"
        );
    }
}

#[test]
fn a_settings_json_that_cannot_be_read_is_no_refusal() {
    let (tmp, here) = linux();
    std::fs::create_dir_all(tmp.path().join(".factory/settings.json")).unwrap();

    assert!(hooks::with(Kind::Factory, "", &here).is_some());
    assert!(!hooks::apart_here(Kind::Factory, "", &here));
}

#[test]
fn a_legacy_hooks_file_alone_refuses_while_hooks_json_is_missing() {
    let (tmp, here) = linux();
    put(tmp.path(), ".factory/hooks/hooks.json", "{ }");

    assert!(refused("", &here));
    let seen = hooks::seen(Kind::Factory, &here).unwrap();
    assert!(seen.apart && !seen.on);
}

#[test]
fn a_legacy_hooks_file_is_no_refusal_once_hooks_json_exists() {
    let (tmp, here) = linux();
    put(tmp.path(), ".factory/hooks/hooks.json", "{ }");
    put(tmp.path(), ".factory/hooks.json", "{}");

    assert!(hooks::with(Kind::Factory, "{}", &here).is_some());
    assert!(!hooks::seen(Kind::Factory, &here).unwrap().apart);
}

#[test]
fn an_event_that_hooks_json_holds_as_an_empty_list_refuses() {
    let (_tmp, here) = linux();
    for event in ["SessionStart", "PreToolUse", "PostToolUse", "Stop"] {
        assert!(
            refused(&format!("{{\n  \"{event}\": []\n}}\n"), &here),
            "{event}"
        );
        assert!(
            refused(&format!("{{\n  \"{event}\": [ /* none */ ]\n}}\n"), &here),
            "{event}"
        );
    }
}

#[test]
fn an_empty_list_on_disk_is_seen_as_apart() {
    let (tmp, here) = linux();
    put(tmp.path(), ".factory/hooks.json", "{ \"Stop\": [] }");

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(seen.apart && !seen.on);
}

#[test]
fn an_empty_list_of_an_event_tisty_does_not_use_is_no_refusal() {
    let (_tmp, here) = linux();
    let was = "{\n  \"Notification\": []\n}\n";

    let now = connect(was, &here);

    assert_eq!(read(&now)["Notification"], json!([]));
    assert_eq!(disconnect(&now), was);
}

#[test]
fn connected_factory_is_not_apart_even_beside_a_foreign_settings_json() {
    let (tmp, here) = linux();
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("Stop", OTHER),
    );
    let text = connect(&format!("{{\n  \"Stop\": [ {FOREIGN} ]\n}}\n"), &here);
    put(tmp.path(), ".factory/hooks.json", &text);

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(seen.on && !seen.apart && !seen.lacks_before);
}

#[test]
fn disconnecting_never_leaves_an_empty_list_even_with_a_comment_inside() {
    let tisty = r#"{ "hooks": [ { "type": "command", "command": "'/opt/tisty' hook factory stop", "timeout": 5 } ] }"#;
    for list in [
        format!("[\n    // mine\n    {tisty}\n  ]"),
        format!("[ {tisty} /* tail */ ]"),
        format!("[ /* head */ {tisty} ]"),
        format!("[ {tisty} ]"),
    ] {
        let was = format!("{{\n  \"Stop\": {list},\n  \"hooksDisabled\": true\n}}\n");

        let now = disconnect(&was);

        assert!(read(&now).get("Stop").is_none(), "{now}");
        assert!(!now.contains("[]") && !now.contains("[ ]"), "{now}");
        assert_eq!(read(&now)["hooksDisabled"], true);
    }
}

#[test]
fn disconnecting_leaves_the_persons_entries_of_the_event_alone() {
    let (_tmp, here) = linux();
    let was = format!("{{\n  \"Stop\": [ {FOREIGN} ]\n}}\n");
    let now = connect(&was, &here);

    let back = read(&disconnect(&now));

    assert_eq!(back["Stop"], json!([read(FOREIGN)]));
    assert!(back.get("PreToolUse").is_none());
}

#[test]
fn disconnecting_a_file_that_was_never_connected_changes_nothing() {
    let was = format!("{BOM}{{\n  // mine\n  \"Stop\": []\n}}\n");

    assert_eq!(disconnect(&was), was);
}

#[test]
fn nothing_is_written_to_a_list_that_is_not_a_list_or_to_a_file_that_is_not_an_object() {
    let (_tmp, here) = linux();

    assert_eq!(hooks::with(Kind::Factory, "{ \"Stop\": 3 }", &here), None);
    assert_eq!(hooks::with(Kind::Factory, "[]", &here), None);
    assert_eq!(hooks::with(Kind::Factory, "not json", &here), None);
}

#[test]
fn fixing_the_program_repoints_the_flat_file_and_nothing_else() {
    let tmp = tempfile::tempdir().unwrap();
    let old = place(tmp.path(), Os::Linux, "/opt/old/tisty");
    let here = place(tmp.path(), Os::Linux, "/opt/new/tisty");
    let was = format!("{BOM}{{\n  // mine\n  \"Notification\": [ {FOREIGN} ]\n}}\n");
    let text = connect(&was, &old);

    let now = hooks::repointed(Kind::Factory, &text, &here, &["/opt/old/tisty".to_string()]);

    let now = now.unwrap();
    assert_eq!(now, text.replace("/opt/old/tisty", "/opt/new/tisty"));
    assert!(now.starts_with(BOM));
    assert_eq!(disconnect(&now), was);
}

#[test]
fn taking_out_only_the_hooks_that_lead_astray_leaves_the_rest_of_the_flat_file() {
    let tmp = tempfile::tempdir().unwrap();
    let old = place(tmp.path(), Os::Linux, "/opt/old/tisty");
    let here = place(tmp.path(), Os::Linux, "/opt/new/tisty");
    let was = format!("{{\n  \"Stop\": [ {FOREIGN} ]\n}}\n");
    let text = connect(&was, &old);

    let none = hooks::without_those(
        Kind::Factory,
        &text,
        &here,
        &["/elsewhere/tisty".to_string()],
        None,
    );
    let all = hooks::without_those(
        Kind::Factory,
        &text,
        &here,
        &["/opt/old/tisty".to_string()],
        None,
    );

    assert_eq!(none.unwrap(), text);
    assert_eq!(all.unwrap(), was);
}

#[test]
fn user_hooks_sit_beside_turn_hooks_on_the_flat_root_and_leave_one_at_a_time() {
    let (_tmp, here) = linux();
    let turn = connect("", &here);

    let both = user_hooks::with(Kind::Factory, &turn, &here, &GUARD).unwrap();

    let told = read(&both);
    assert!(told.get("hooks").is_none());
    let before = told["PreToolUse"].as_array().unwrap();
    assert_eq!(before.len(), 2);
    assert_eq!(before[1]["matcher"], "^Execute$");
    let run = &before[1]["hooks"][0];
    assert_eq!(run["timeout"], 7);
    assert_eq!(
        run["command"],
        "'/opt/tisty' run-hook --name guard.sh --agent factory"
    );
    assert!(hooks::hooked(Kind::Factory, &both));
    assert!(!hooks::apart(Kind::Factory, &both));
    let user_gone = user_hooks::without(Kind::Factory, &both, "guard.sh").unwrap();
    assert_eq!(user_gone, turn);
    let turn_gone = hooks::without(Kind::Factory, &both).unwrap();
    let left = read(&turn_gone);
    assert_eq!(left["PreToolUse"].as_array().unwrap().len(), 1);
    assert_eq!(left.as_object().unwrap().len(), 1);
}

#[test]
fn a_user_hook_alone_on_the_flat_root_leaves_no_event_when_it_goes() {
    let (_tmp, here) = linux();
    let was = "{\n  \"hooksDisabled\": true\n}\n";

    let with = user_hooks::with(Kind::Factory, was, &here, &GUARD).unwrap();
    let back = user_hooks::without(Kind::Factory, &with, "guard.sh").unwrap();

    assert!(read(&with)["PreToolUse"].is_array());
    assert_eq!(back, was);
}

#[test]
fn a_user_hook_registered_twice_is_written_once() {
    let (_tmp, here) = linux();
    let once = user_hooks::with(Kind::Factory, "", &here, &GUARD).unwrap();

    let twice = user_hooks::with(Kind::Factory, &once, &here, &GUARD).unwrap();

    assert_eq!(twice, once);
}

#[test]
fn a_user_hook_is_refused_where_the_turn_hooks_would_be() {
    let (tmp, here) = linux();

    assert!(user_hooks::with(Kind::Factory, "{ \"PreToolUse\": [] }", &here, &GUARD).is_none());
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("PreToolUse", OTHER),
    );
    assert!(user_hooks::with(Kind::Factory, "", &here, &GUARD).is_none());
    assert!(user_hooks::with(Kind::Factory, "{}", &here, &GUARD).is_none());
    let present = format!("{{ \"PreToolUse\": [ {FOREIGN} ] }}");
    assert!(user_hooks::with(Kind::Factory, &present, &here, &GUARD).is_some());
}

#[test]
fn a_user_hook_is_refused_while_only_the_legacy_file_exists() {
    let (tmp, here) = linux();
    put(tmp.path(), ".factory/hooks/hooks.json", "{}");

    assert!(user_hooks::with(Kind::Factory, "", &here, &GUARD).is_none());
}

#[test]
fn fixing_the_program_repoints_a_user_hook_on_the_flat_root() {
    let tmp = tempfile::tempdir().unwrap();
    let old = place(tmp.path(), Os::Linux, "/opt/old/tisty");
    let here = place(tmp.path(), Os::Linux, "/opt/new/tisty");
    let text = user_hooks::with(Kind::Factory, &connect("", &old), &old, &GUARD).unwrap();

    let moved = ["/opt/old/tisty".to_string()];

    let now = user_hooks::repointed(Kind::Factory, &text, &here, &moved).unwrap();

    assert!(now.contains("'/opt/new/tisty' run-hook --name guard.sh --agent factory"));
    assert!(now.contains("'/opt/old/tisty' hook factory stop"));
    assert_eq!(user_hooks::programs(Kind::Factory, &now).len(), 1);
    let all = hooks::repointed(Kind::Factory, &now, &here, &moved).unwrap();
    assert!(!all.contains("/opt/old/"));
}

#[test]
fn other_agents_keep_their_roots_beside_the_flat_one() {
    let (_tmp, here) = linux();

    let claude = read(&hooks::with(Kind::Claude, "", &here).unwrap());
    let codex = read(&hooks::with(Kind::Codex, "", &here).unwrap());
    let anti = read(&hooks::with(Kind::Antigravity, "", &here).unwrap());
    let flat = read(&connect("", &here));

    assert!(claude["hooks"]["Stop"].is_array() && claude.get("Stop").is_none());
    assert!(codex["hooks"]["Stop"].is_array() && codex.get("Stop").is_none());
    assert!(anti["tisty"]["Stop"].is_array() && anti.get("hooks").is_none());
    assert!(flat["Stop"].is_array() && flat.get("hooks").is_none());
}

#[test]
fn claude_codex_and_antigravity_connect_disconnect_and_repoint_as_before() {
    let tmp = tempfile::tempdir().unwrap();
    let old = place(tmp.path(), Os::Linux, "/opt/old/tisty");
    let here = place(tmp.path(), Os::Linux, "/opt/new/tisty");
    let moved_from = ["/opt/old/tisty".to_string()];
    let mine = "{\n  \"model\": \"x\",\n  \"hooks\": {\n    \"Notification\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"say hi\" } ] } ]\n  }\n}\n";
    for kind in [Kind::Claude, Kind::Codex] {
        let on = hooks::with(kind, mine, &old).unwrap();
        assert!(hooks::hooked(kind, &on) && !hooks::apart_here(kind, &on, &old));
        let moved = hooks::repointed(kind, &on, &here, &moved_from).unwrap();
        assert_eq!(
            moved,
            on.replace("/opt/old/tisty", "/opt/new/tisty"),
            "{kind:?}"
        );
        assert_eq!(hooks::without(kind, &moved).unwrap(), mine, "{kind:?}");
    }
    let named = "{\n  \"mine\": { \"PreToolUse\": [] }\n}\n";
    let on = hooks::with(Kind::Antigravity, named, &old).unwrap();
    assert!(read(&on)["tisty"]["Stop"].is_array());
    assert!(hooks::hooked(Kind::Antigravity, &on));
    let moved = hooks::repointed(Kind::Antigravity, &on, &here, &moved_from).unwrap();
    assert_eq!(moved, on.replace("/opt/old/tisty", "/opt/new/tisty"));
    let back = hooks::without(Kind::Antigravity, &moved).unwrap();
    assert_eq!(read(&back), read(named));
    assert!(read(&back).get("tisty").is_none());
}

fn shadow_of(why: Why, event: &str) -> Option<Shadow> {
    Some(Shadow {
        why,
        event: event.to_string(),
    })
}

#[test]
fn a_foreign_event_in_settings_json_is_told_as_a_shadow_of_that_event() {
    let (tmp, here) = linux();
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("Stop", OTHER),
    );

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(seen.apart);
    assert_eq!(seen.shadow, shadow_of(Why::Settings, "Stop"));
    assert_eq!(
        serde_json::to_value(&seen.shadow).unwrap(),
        json!({ "why": "settings", "event": "Stop" })
    );
}

#[test]
fn a_legacy_file_is_told_as_a_shadow_without_an_event() {
    let (tmp, here) = linux();
    put(tmp.path(), ".factory/hooks/hooks.json", "{}");

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(seen.apart);
    assert_eq!(seen.shadow, shadow_of(Why::Legacy, ""));
    assert_eq!(
        serde_json::to_value(&seen.shadow).unwrap(),
        json!({ "why": "legacy", "event": "" })
    );
}

#[test]
fn an_empty_list_is_told_as_a_shadow_of_its_event() {
    let (tmp, here) = linux();
    put(tmp.path(), ".factory/hooks.json", "{ \"PostToolUse\": [] }");

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(seen.apart);
    assert_eq!(seen.shadow, shadow_of(Why::Emptied, "PostToolUse"));
}

#[test]
fn a_connected_or_untouched_factory_has_no_shadow() {
    let (tmp, here) = linux();
    assert_eq!(hooks::seen(Kind::Factory, &here).unwrap().shadow, None);
    put(tmp.path(), ".factory/hooks.json", &connect("", &here));

    assert_eq!(hooks::seen(Kind::Factory, &here).unwrap().shadow, None);
}

#[test]
fn hooks_written_by_hand_are_apart_without_a_shadow() {
    let (tmp, here) = linux();
    let by_hand = r#"{ "Stop": [ { "hooks": [ { "type": "command", "command": "'/old/tisty' hook factory stop", "commandWindows": "my-own-hook.cmd" } ] } ] }"#;
    put(tmp.path(), ".factory/hooks.json", by_hand);
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("PreToolUse", OTHER),
    );

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(seen.apart, "{seen:?}");
    assert_eq!(seen.shadow, None, "{seen:?}");
}

#[test]
fn moving_the_persons_event_into_hooks_json_lets_tisty_connect_and_keeps_it() {
    let (tmp, here) = linux();
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("Stop", OTHER),
    );
    assert!(refused("", &here));

    let moved = format!(
        "{{
  \"Stop\": [ {FOREIGN} ]
}}
"
    );
    put(tmp.path(), ".factory/settings.json", "{}");
    put(tmp.path(), ".factory/hooks.json", &moved);
    let now = connect(&moved, &here);

    let stop = read(&now)["Stop"].as_array().unwrap().clone();
    assert_eq!(stop[0], read(FOREIGN));
    assert_eq!(stop.len(), 2);
    assert_eq!(hooks::seen(Kind::Factory, &here).unwrap().shadow, None);
}

#[test]
fn copying_the_persons_event_into_hooks_json_lets_tisty_connect_while_settings_json_keeps_it() {
    let (tmp, here) = linux();
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("Stop", OTHER),
    );
    let copied = format!(
        "{{
  \"Stop\": [ {OTHER} ]
}}
"
    );
    put(tmp.path(), ".factory/hooks.json", &copied);

    assert!(!hooks::apart_here(Kind::Factory, &copied, &here));
    let now = connect(&copied, &here);

    let stop = read(&now)["Stop"].as_array().unwrap().clone();
    assert_eq!(stop[0], read(OTHER));
    assert_eq!(stop.len(), 2);
    assert_eq!(disconnect(&now), copied);
}

#[test]
fn a_persons_event_that_appears_in_settings_json_after_tisty_connected_is_told_as_a_shadow() {
    let (tmp, here) = linux();
    put(tmp.path(), ".factory/hooks.json", &connect("", &here));
    assert_eq!(hooks::seen(Kind::Factory, &here).unwrap().shadow, None);
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("Stop", OTHER),
    );

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(seen.apart && seen.on, "{seen:?}");
    let shadow = seen.shadow.unwrap();
    assert_eq!(shadow.why, Why::Settings);
    assert!(shadow.event.contains("Stop"), "{shadow:?}");
}

#[test]
fn that_shadow_goes_once_hooks_json_holds_the_persons_entry_of_the_event_too() {
    let (tmp, here) = linux();
    put(
        tmp.path(),
        ".factory/settings.json",
        &settings_with("Stop", OTHER),
    );
    let was = format!(
        "{{
  \"Stop\": [ {{ \"hooks\": [ {OTHER} ] }} ]
}}
"
    );
    put(tmp.path(), ".factory/hooks.json", &connect(&was, &here));

    let seen = hooks::seen(Kind::Factory, &here).unwrap();

    assert!(seen.on && !seen.apart, "{seen:?}");
    assert_eq!(seen.shadow, None);
}
