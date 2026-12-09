use std::collections::BTreeSet;
use std::process::Command;

use serde_json::{Value, json};

use super::*;

const CHILD: &str = "wiring::round_tests::hooks_round_child";
const ACTING: &str = "wiring::round_tests::acting_child";
const ACT: &str = "TISTY_ROUND_ACT";
const SANDBOX: &str = "TISTY_ROUND_SANDBOX";
const PLUGIN_READ: &str = "TISTY_ROUND_PLUGIN_READ";
const COMMAND: &str = "/opt/tisty";
const MOVED: [&str; 6] = [
    "CLAUDE_CONFIG_DIR",
    "CODEX_HOME",
    "COPILOT_HOME",
    "DSH_AGENTS_HOME",
    "DSH_HOME",
    "GEMINI_CLI_HOME",
];

fn readable(on: bool) -> BTreeSet<&'static str> {
    match on {
        true => bringers().collect(),
        false => BTreeSet::new(),
    }
}

fn client(id: &str) -> Client {
    catalog::all().into_iter().find(|it| it.id == id).unwrap()
}

fn installs(home: &Path, ids: &[&str], windows: bool) {
    let bins = home.join("bin");
    std::fs::create_dir_all(&bins).unwrap();
    for id in ids {
        let name = match *id {
            "gemini-cli" => "gemini",
            "claude-code" => "claude",
            other => other,
        };
        let file = match windows {
            true => format!("{name}.exe"),
            false => name.to_string(),
        };
        std::fs::write(bins.join(file), b"").unwrap();
    }
}

fn place(home: &Path, distro: Option<&str>) -> Place {
    place_with(home, distro, &["gemini-cli", "claude-code"])
}

fn place_with(home: &Path, distro: Option<&str>, ids: &[&str]) -> Place {
    installs(home, ids, false);
    Place {
        distro: distro.map(str::to_string),
        os: places::Os::Linux,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: vec![home.join("bin")],
        command: COMMAND.to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

fn quoted(cmd: &str, client: &str, moment: &str) -> String {
    match (cfg!(windows) && cmd != COMMAND, client) {
        (true, "codex") => format!("\"{cmd}\" hook {client} {moment}"),
        (true, _) => format!("& '{}' hook {client} {moment}", cmd.replace('\'', "''")),
        (false, _) => format!("'{}' hook {client} {moment}", cmd.replace('\'', "'\\''")),
    }
}

fn codex_first_release(cmd: &str) -> String {
    let run = |moment: &str, seconds: u64| json!({ "type": "command", "command": quoted(cmd, "codex", moment), "timeout": seconds });
    json!({
        "hooks": {
            "SessionStart": [{ "hooks": [run("start", 15)] }],
            "PreToolUse": [{ "matcher": "^(Bash|apply_patch)$", "hooks": [run("before", 3)] }],
            "PostToolUse": [
                { "matcher": "^apply_patch$", "hooks": [run("tool", 5)] },
                { "matcher": "^mcp__tisty__", "hooks": [run("tool", 5)] },
            ],
            "Stop": [{ "hooks": [run("stop", 5)] }],
        }
    })
    .to_string()
}

fn cursor_first_release(cmd: &str) -> String {
    json!({
        "version": 1,
        "hooks": {
            "sessionStart": [{ "command": quoted(cmd, "cursor", "start"), "timeout": 15 }],
            "afterFileEdit": [{ "command": quoted(cmd, "cursor", "edit"), "timeout": 5 }],
            "afterMCPExecution": [{ "command": quoted(cmd, "cursor", "tool"), "timeout": 5 }],
            "stop": [{ "command": quoted(cmd, "cursor", "stop"), "timeout": 5, "loop_limit": null }],
        }
    })
    .to_string()
}

fn gemini_run(cmd: &str, moment: &str, seconds: u64) -> Value {
    json!({
        "name": format!("tisty-{moment}"), "type": "command",
        "command": quoted(cmd, "gemini-cli", moment), "timeout": seconds * 1000
    })
}

fn gemini_first_release(cmd: &str) -> Value {
    json!({
        "hooks": {
            "SessionStart": [{ "matcher": "*", "hooks": [gemini_run(cmd, "start", 15)] }],
            "AfterTool": [
                { "matcher": "^(write_file|replace)$", "hooks": [gemini_run(cmd, "tool", 5)] },
                { "matcher": "^mcp_tisty_", "hooks": [gemini_run(cmd, "tool", 5)] },
            ],
            "AfterAgent": [{ "hooks": [gemini_run(cmd, "stop", 5)] }],
        }
    })
}

fn claude_run(cmd: &str, moment: &str, seconds: u64) -> Value {
    json!({
        "type": "command", "command": cmd,
        "args": ["hook", "claude-code", moment], "timeout": seconds
    })
}

fn claude_first_release(cmd: &str) -> String {
    json!({
        "model": "opus",
        "hooks": {
            "SessionStart": [{ "hooks": [claude_run(cmd, "start", 15)] }],
            "PostToolUse": [
                { "matcher": "Edit|Write|MultiEdit|NotebookEdit", "hooks": [claude_run(cmd, "tool", 5)] },
                {
                    "matcher": "^(mcp__(tisty|plugin_tisty_tisty)__|MCP:)",
                    "hooks": [claude_run(cmd, "tool", 5)]
                },
            ],
            "Stop": [{ "hooks": [claude_run(cmd, "stop", 5)] }],
        }
    })
    .to_string()
}

fn hooks_file(id: &str, here: &Place) -> PathBuf {
    Hooked::of(id).unwrap().file(here).unwrap()
}

fn put(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn read(at: &Path) -> String {
    std::fs::read_to_string(at).unwrap()
}

#[test]
fn a_file_an_older_tisty_left_is_brought_up_to_date_and_its_agent_counted() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place_with(tmp.path(), None, &["cursor"]);
    let cursor = client("cursor");
    let at = hooks_file("cursor", &here);
    put(&at, &cursor_first_release(COMMAND));
    let was = read(&at);

    assert!(refreshed_at(&cursor, &here, &readable(false)));

    let now = read(&at);
    assert_ne!(now, was);
    assert!(now.contains("afterShellExecution"), "{now}");
    assert!(now.contains("beforeShellExecution"), "{now}");
    assert!(!refreshed_at(&cursor, &here, &readable(false)));
    assert_eq!(read(&at), now);
}

#[test]
fn a_file_the_person_touched_is_left_exactly_as_it_is() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), None);
    let gemini = client("gemini-cli");
    let at = hooks_file("gemini-cli", &here);
    let mut touched = gemini_first_release(COMMAND);
    touched["hooks"]["AfterAgent"][0]["hooks"][0]["timeout"] = json!(99);
    let text = serde_json::to_string_pretty(&touched).unwrap();
    put(&at, &text);

    assert!(!refreshed_at(&gemini, &here, &readable(true)));

    assert_eq!(read(&at), text);
}

#[test]
fn the_same_file_untouched_is_refreshed() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), None);
    let gemini = client("gemini-cli");
    let at = hooks_file("gemini-cli", &here);
    put(&at, &gemini_first_release(COMMAND).to_string());

    assert!(refreshed_at(&gemini, &here, &readable(true)));

    assert!(read(&at).contains("^(write_file|run_shell_command)$"));
}

#[test]
fn a_file_already_as_tisty_writes_it_now_is_not_written_again() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place_with(tmp.path(), None, &["cursor"]);
    let cursor = client("cursor");
    let at = hooks_file("cursor", &here);
    hook_at(&cursor, &here).unwrap();
    let written = read(&at);

    assert!(!refreshed_at(&cursor, &here, &readable(true)));

    assert_eq!(read(&at), written);
}

#[test]
fn an_agent_with_no_file_is_never_given_one() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), None);

    for client in catalog::all() {
        assert!(
            !refreshed_at(&client, &here, &readable(true)),
            "{}",
            client.id
        );
    }

    for client in catalog::all() {
        if let Ok((_, at)) = hooks_of(&client, &here) {
            assert!(!at.exists(), "{}", client.id);
        }
    }
}

#[test]
fn a_leftover_file_of_an_agent_that_is_not_installed_is_left_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), None);
    let cursor = client("cursor");
    assert!(!cursor.installed(&here));
    let at = hooks_file("cursor", &here);
    put(&at, &cursor_first_release(COMMAND));
    let was = read(&at);
    let hooks = hooks::kind("cursor").unwrap();
    assert!(hooks::refreshed(hooks, &was, &here).is_some());

    assert!(!refreshed_at(&cursor, &here, &readable(true)));
    assert_eq!(read(&at), was);

    installs(tmp.path(), &["cursor"], false);
    assert!(cursor.installed(&here));
    assert!(refreshed_at(&cursor, &here, &readable(true)));
    assert!(read(&at).contains("afterShellExecution"));
}

#[test]
fn an_agent_counts_as_installed_through_another_client_that_runs_it() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), None);
    let codex = client("codex");
    let at = hooks_file("codex", &here);
    put(&at, &codex_first_release(COMMAND));
    installs(tmp.path(), &["cursor"], false);
    assert!(codex.installed(&here));

    assert!(refreshed_at(&codex, &here, &readable(true)));

    assert!(read(&at).contains("^Bash$"));
}

#[test]
fn a_file_with_no_hooks_of_tisty_in_it_is_never_counted() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place_with(tmp.path(), None, &["cursor"]);
    let cursor = client("cursor");
    let at = hooks_file("cursor", &here);
    put(&at, "{ \"version\": 1 }");

    assert!(!refreshed_at(&cursor, &here, &readable(true)));

    assert_eq!(read(&at), "{ \"version\": 1 }");
}

#[test]
fn a_file_that_cannot_be_read_is_left_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place_with(tmp.path(), None, &["cursor"]);
    let cursor = client("cursor");
    let at = hooks_file("cursor", &here);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, [0xFF, 0xFE, 0x00, 0x7B]).unwrap();

    assert!(!refreshed_at(&cursor, &here, &readable(true)));

    assert_eq!(std::fs::read(&at).unwrap(), [0xFF, 0xFE, 0x00, 0x7B]);
}

#[test]
fn claudes_settings_are_left_alone_unless_the_plugin_records_were_read() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), Some("Ubuntu"));
    let claude = client("claude-code");
    let at = hooks_file("claude-code", &here);
    put(&at, &claude_first_release(COMMAND));
    let was = read(&at);

    assert!(!refreshed_at(&claude, &here, &readable(false)));
    assert_eq!(read(&at), was);

    assert!(refreshed_at(&claude, &here, &readable(true)));
    let now = read(&at);
    assert!(now.contains("\"model\""), "{now}");
    assert!(now.contains("PreToolUse"), "{now}");
    assert!(now.contains("^(Bash|PowerShell)$"), "{now}");
}

#[test]
fn claudes_settings_are_left_alone_when_the_plugin_brings_the_hooks() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), Some("Ubuntu"));
    let claude = client("claude-code");
    let at = hooks_file("claude-code", &here);
    put(&at, &claude_first_release(COMMAND));
    let was = read(&at);
    put(
        &tmp.path().join(".claude/plugins/installed_plugins.json"),
        "{\"plugins\":{\"tisty@x\":[{\"scope\":\"user\"}]}}",
    );

    assert!(!refreshed_at(&claude, &here, &readable(true)));

    assert_eq!(read(&at), was);
}

#[test]
fn claudes_settings_are_left_alone_when_the_plugin_records_cannot_be_read() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path(), Some("Ubuntu"));
    let claude = client("claude-code");
    let at = hooks_file("claude-code", &here);
    put(&at, &claude_first_release(COMMAND));
    let was = read(&at);
    put(
        &tmp.path().join(".claude/plugins/installed_plugins.json"),
        "{ not read",
    );

    assert!(!refreshed_at(&claude, &here, &readable(true)));

    assert_eq!(read(&at), was);
}

#[test]
fn the_agents_that_are_not_claude_do_not_wait_for_the_plugin_records() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place_with(tmp.path(), Some("Ubuntu"), &["cursor"]);
    put(
        &tmp.path().join(".claude/plugins/installed_plugins.json"),
        "{ not read",
    );
    let cursor = client("cursor");
    put(&hooks_file("cursor", &here), &cursor_first_release(COMMAND));

    assert!(refreshed_at(&cursor, &here, &readable(false)));
}

const ASK: &str = "TISTY_ROUND_ASK";

fn in_a_child(home: &Path, plugin_read: bool, ask: bool) -> String {
    let mut child = sandboxed(home, CHILD);
    for named in MOVED {
        child.env_remove(named);
    }
    if plugin_read {
        child.env(PLUGIN_READ, "1");
    }
    if ask {
        child.env(ASK, "1");
    }
    finished(child)
}

fn acting_in_a_child(home: &Path, act: &str) -> String {
    let mut child = sandboxed(home, ACTING);
    for named in MOVED {
        child.env_remove(named);
    }
    child.env(ACT, act);
    finished(child)
}

fn sandboxed(home: &Path, test: &str) -> Command {
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args([
            "--exact",
            test,
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(SANDBOX, home)
        .env("PATH", home.join("bin"))
        .env("USERPROFILE", home)
        .env("HOME", home)
        .env("APPDATA", home.join("AppData").join("Roaming"))
        .env("LOCALAPPDATA", home.join("AppData").join("Local"))
        .env("XDG_CONFIG_HOME", home.join(".config"));
    child
}

fn finished(mut child: Command) -> String {
    let out = child.output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{said}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    said
}

fn told_by(said: &str, prefix: &str) -> String {
    said.lines()
        .find_map(|line| line.strip_prefix(prefix))
        .unwrap_or_else(|| panic!("{said}"))
        .to_string()
}

fn names_of_a_round(plugin_read: bool) -> (Vec<(String, String)>, tempfile::TempDir) {
    names_of_a_round_after(plugin_read, |_| {})
}

fn names_of_a_round_after(
    plugin_read: bool,
    before: impl FnOnce(&Path),
) -> (Vec<(String, String)>, tempfile::TempDir) {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    installs(home, &["gemini-cli", "claude-code"], cfg!(windows));
    let command = told_by(&in_a_child(home, false, true), "COMMAND:");
    let here = place(home, None);
    put(
        &hooks_file("cursor", &here),
        &cursor_first_release(&command),
    );
    put(
        &hooks_file("gemini-cli", &here),
        &gemini_first_release(&command).to_string(),
    );
    put(
        &hooks_file("claude-code", &here),
        &claude_first_release(&command),
    );
    before(home);
    let said = in_a_child(home, plugin_read, false);
    let names = told_by(&said, "ROUND:")
        .split('|')
        .filter(|one| !one.is_empty())
        .filter_map(|one| one.split_once('='))
        .map(|(id, name)| (id.to_string(), name.to_string()))
        .collect();
    (names, tmp)
}

#[test]
#[ignore = "runs only inside a child process whose home is a sandbox"]
fn hooks_round_child() {
    let Some(sandbox) = std::env::var_os(SANDBOX) else {
        return;
    };
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap();
    assert_eq!(home, sandbox);
    if std::env::var_os(ASK).is_some() {
        println!("\nCOMMAND:{}", command::calling());
        return;
    }
    let all = hooks_round(&readable(std::env::var_os(PLUGIN_READ).is_some()), true);
    let said: Vec<String> = all
        .iter()
        .map(|one| format!("{}={}", one.id, one.name))
        .collect();
    println!("\nROUND:{}", said.join("|"));
}

#[test]
#[ignore = "runs only inside a child process whose home is a sandbox"]
fn acting_child() {
    let Some(sandbox) = std::env::var_os(SANDBOX) else {
        return;
    };
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap();
    assert_eq!(home, sandbox);
    let done = match std::env::var(ACT).unwrap().as_str() {
        "wire" => wire("claude-code"),
        _ => leave_to_plugin("claude-code"),
    };
    let said = match done {
        Ok(_) => "ok".to_string(),
        Err(Stuck::Connected) => "connected".to_string(),
        Err(Stuck::Unplugged(_)) => "unplugged".to_string(),
        Err(_) => "other".to_string(),
    };
    println!(
        "
ACT:{said}"
    );
}

fn a_claude_home(plugin: Option<&str>, settings: Option<&str>) -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    installs(home, &["claude-code"], cfg!(windows));
    if let Some(records) = plugin {
        put(
            &home.join(".claude/plugins/installed_plugins.json"),
            records,
        );
    }
    if let Some(settings) = settings {
        put(&home.join(".claude/settings.json"), settings);
    }
    tmp
}

const PLUGIN_RECORD: &str = r#"{"plugins":{"tisty@x":[{"scope":"user"}]}}"#;

fn claude_json(home: &Path) -> std::path::PathBuf {
    home.join(".claude.json")
}

#[test]
fn wiring_claude_code_is_refused_and_writes_nothing_while_the_tisty_plugin_is_on() {
    let tmp = a_claude_home(Some(PLUGIN_RECORD), None);

    let said = acting_in_a_child(tmp.path(), "wire");

    assert_eq!(told_by(&said, "ACT:"), "connected");
    assert!(!claude_json(tmp.path()).exists());
}

#[test]
fn wiring_claude_code_writes_when_the_tisty_plugin_is_turned_off() {
    let tmp = a_claude_home(
        Some(PLUGIN_RECORD),
        Some(r#"{"enabledPlugins":{"tisty@x":false}}"#),
    );

    let said = acting_in_a_child(tmp.path(), "wire");

    assert_eq!(told_by(&said, "ACT:"), "ok");
    assert!(read(&claude_json(tmp.path())).contains("tisty"));
}

#[test]
fn wiring_claude_code_writes_when_there_is_no_plugin() {
    let tmp = a_claude_home(None, None);

    let said = acting_in_a_child(tmp.path(), "wire");

    assert_eq!(told_by(&said, "ACT:"), "ok");
    assert!(read(&claude_json(tmp.path())).contains("tisty"));
}

#[test]
fn leaving_to_the_plugin_removes_only_tistys_server_and_keeps_the_hooks() {
    let tmp = a_claude_home(Some(PLUGIN_RECORD), None);
    let hooks =
        r#"{"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"/opt/tisty hook"}]}]}}"#;
    put(&tmp.path().join(".claude/settings.json"), hooks);
    put(
        &claude_json(tmp.path()),
        r#"{"mcpServers":{"tisty":{"command":"/opt/tisty","args":["mcp"]},"other":{"command":"/opt/other"}}}"#,
    );

    let said = acting_in_a_child(tmp.path(), "leave");

    assert_eq!(told_by(&said, "ACT:"), "ok");
    let now: Value = serde_json::from_str(&read(&claude_json(tmp.path()))).unwrap();
    assert!(now["mcpServers"].get("tisty").is_none(), "{now}");
    assert_eq!(now["mcpServers"]["other"]["command"], "/opt/other");
    assert_eq!(read(&tmp.path().join(".claude/settings.json")), hooks);
}

#[test]
fn leaving_to_the_plugin_is_refused_when_the_plugin_is_not_there() {
    let tmp = a_claude_home(None, None);
    let was = r#"{"mcpServers":{"tisty":{"command":"/opt/tisty","args":["mcp"]}}}"#;
    put(&claude_json(tmp.path()), was);

    let said = acting_in_a_child(tmp.path(), "leave");

    assert_eq!(told_by(&said, "ACT:"), "unplugged");
    assert_eq!(read(&claude_json(tmp.path())), was);
}

#[test]
fn a_round_that_never_read_the_records_leaves_the_agents_that_may_have_a_plugin_or_an_extension_alone()
 {
    let (told, tmp) = names_of_a_round(false);

    assert!(told.is_empty(), "{told:?}");
    let home = tmp.path();
    assert!(!read(&home.join(".gemini/settings.json")).contains("run_shell_command"));
    assert!(!read(&home.join(".claude/settings.json")).contains("PreToolUse"));
    assert!(!read(&home.join(".cursor/hooks.json")).contains("afterShellExecution"));
}

#[test]
fn a_round_that_read_the_plugin_records_brings_claude_up_to_date_too() {
    let (mut told, tmp) = names_of_a_round(true);

    told.sort();
    let mut expected: Vec<(String, String)> = ["claude-code", "gemini-cli"]
        .iter()
        .map(|id| (id.to_string(), client(id).name))
        .collect();
    expected.sort();
    assert_eq!(told, expected);
    assert!(read(&tmp.path().join(".claude/settings.json")).contains("PreToolUse"));
    assert!(!read(&tmp.path().join(".cursor/hooks.json")).contains("afterShellExecution"));
}

fn extension_of_tisty(home: &Path, hooks: bool) -> PathBuf {
    let folder = home.join(".gemini/extensions/tisty");
    put(&folder.join("gemini-extension.json"), r#"{"name":"tisty"}"#);
    if hooks {
        put(&folder.join("hooks/hooks.json"), "{}");
    }
    folder
}

fn extension_off(home: &Path) {
    put(
        &home.join(".gemini/extensions/extension-enablement.json"),
        "{\"tisty\":{\"overrides\":[\"!/*\"]}}",
    );
}

fn gemini_behind(tmp: &Path) -> (Place, PathBuf, String) {
    let here = place(tmp, Some("Ubuntu"));
    let at = hooks_file("gemini-cli", &here);
    put(&at, &gemini_first_release(COMMAND).to_string());
    let was = read(&at);
    (here, at, was)
}

#[test]
fn geminis_settings_are_left_alone_unless_the_extension_records_were_read() {
    let tmp = tempfile::tempdir().unwrap();
    let (here, at, was) = gemini_behind(tmp.path());
    let gemini = client("gemini-cli");

    assert!(!refreshed_at(&gemini, &here, &readable(false)));
    assert_eq!(read(&at), was);

    assert!(refreshed_at(&gemini, &here, &readable(true)));
    assert!(read(&at).contains("^(write_file|run_shell_command)$"));
}

#[test]
fn geminis_settings_are_left_alone_when_the_extension_brings_the_hooks() {
    let tmp = tempfile::tempdir().unwrap();
    let (here, at, was) = gemini_behind(tmp.path());
    extension_of_tisty(tmp.path(), true);

    assert!(!refreshed_at(&client("gemini-cli"), &here, &readable(true)));

    assert_eq!(read(&at), was);
}

#[test]
fn geminis_settings_are_left_alone_when_the_extension_records_cannot_be_read() {
    let tmp = tempfile::tempdir().unwrap();
    let (here, at, was) = gemini_behind(tmp.path());
    let folder = extension_of_tisty(tmp.path(), true);
    put(&folder.join("../extension-enablement.json"), "{ not read");

    assert!(!refreshed_at(&client("gemini-cli"), &here, &readable(true)));

    assert_eq!(read(&at), was);
}

#[test]
fn geminis_settings_are_brought_up_to_date_when_the_extension_is_off_or_has_no_hooks() {
    let tmp = tempfile::tempdir().unwrap();
    let (here, at, was) = gemini_behind(tmp.path());
    let gemini = client("gemini-cli");
    extension_of_tisty(tmp.path(), true);
    extension_off(tmp.path());
    assert!(refreshed_at(&gemini, &here, &readable(true)));
    assert_ne!(read(&at), was);

    let other = tempfile::tempdir().unwrap();
    let (here, at, was) = gemini_behind(other.path());
    extension_of_tisty(other.path(), false);
    assert!(refreshed_at(&gemini, &here, &readable(true)));
    assert_ne!(read(&at), was);
}

#[test]
fn a_round_that_read_the_records_skips_gemini_while_its_extension_brings_the_hooks() {
    let (told, tmp) = names_of_a_round_after(true, |home| {
        extension_of_tisty(home, true);
    });

    assert_eq!(
        told,
        vec![("claude-code".to_string(), client("claude-code").name)]
    );
    assert!(!read(&tmp.path().join(".gemini/settings.json")).contains("run_shell_command"));
    assert!(read(&tmp.path().join(".claude/settings.json")).contains("PreToolUse"));
}

#[test]
fn a_round_that_read_the_records_brings_gemini_up_to_date_when_its_extension_is_off() {
    let (mut told, tmp) = names_of_a_round_after(true, |home| {
        extension_of_tisty(home, true);
        extension_off(home);
    });

    told.sort();
    let mut expected: Vec<(String, String)> = ["claude-code", "gemini-cli"]
        .iter()
        .map(|id| (id.to_string(), client(id).name))
        .collect();
    expected.sort();
    assert_eq!(told, expected);
    assert!(read(&tmp.path().join(".gemini/settings.json")).contains("run_shell_command"));
}

#[test]
fn a_round_that_did_not_read_the_records_skips_gemini_even_with_an_extension_that_is_off() {
    let (told, tmp) = names_of_a_round_after(false, |home| {
        extension_of_tisty(home, true);
        extension_off(home);
    });

    assert!(told.is_empty(), "{told:?}");
    assert!(!read(&tmp.path().join(".gemini/settings.json")).contains("run_shell_command"));
}
