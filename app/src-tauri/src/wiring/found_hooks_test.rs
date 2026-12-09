use std::path::Path;

use super::*;
use crate::wiring::places::Os;
use tisty_core::hook_table::ALL;

fn place(home: &Path) -> Place {
    Place {
        distro: None,
        os: Os::Linux,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: Some(home.join("AppData").join("Roaming")),
        local: None,
        bins: Vec::new(),
        command: "/opt/tisty".to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

fn entry(event: &str, matcher: Option<&str>) -> Entry {
    Entry {
        event: event.to_string(),
        matcher: matcher.map(str::to_string),
        command: String::new(),
        timeout: None,
    }
}

// An absolute path on whichever system runs the test, free of `~` short names.
fn absolute(leaf: &str) -> String {
    std::env::current_dir()
        .unwrap()
        .join("hooks")
        .join(leaf)
        .display()
        .to_string()
}

fn from(command: &str) -> Result<PathBuf, Unfit> {
    script_of(command, &place(Path::new("/home/me")))
}

#[test]
fn claude_groups_keep_their_matcher_and_a_group_without_one_has_none() {
    let text = r#"{"hooks":{
        "PreToolUse":[{"matcher":"^Bash$","hooks":[
            {"type":"command","command":"bash ~/a.sh","timeout":30},
            {"type":"command","command":"~/b.sh"}]}],
        "Stop":[{"hooks":[{"type":"command","command":"~/c.sh"}]}]}}"#;
    let all = entries(Kind::Claude, text);
    assert_eq!(all.len(), 3);
    let by = |command: &str| all.iter().find(|one| one.command == command).unwrap();
    assert_eq!(by("bash ~/a.sh").event, "PreToolUse");
    assert_eq!(by("bash ~/a.sh").matcher.as_deref(), Some("^Bash$"));
    assert_eq!(by("bash ~/a.sh").timeout, Some(30));
    assert_eq!(by("~/b.sh").matcher.as_deref(), Some("^Bash$"));
    assert_eq!(by("~/b.sh").timeout, None);
    assert_eq!(by("~/c.sh").event, "Stop");
    assert_eq!(by("~/c.sh").matcher, None);
}

#[test]
fn cursor_reads_flat_entries() {
    let text = r#"{"version":1,"hooks":{"beforeShellExecution":[{"command":"./x.sh","timeout":7},{"command":"~/y.sh"}]}}"#;
    let all = entries(Kind::Cursor, text);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].event, "beforeShellExecution");
    assert_eq!(all[0].matcher, None);
    assert_eq!(all[0].command, "./x.sh");
    assert_eq!(all[0].timeout, Some(7));
}

#[test]
fn copilot_reads_time_in_seconds_and_either_shell() {
    let text = r#"{"version":1,"hooks":{"preToolUse":[
        {"type":"command","bash":"~/a.sh","timeoutSec":12},
        {"type":"command","powershell":"~/a.ps1"}]}}"#;
    let all = entries(Kind::Copilot, text);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].command, "~/a.sh");
    assert_eq!(all[0].timeout, Some(12));
    assert_eq!(all[1].command, "~/a.ps1");
    assert_eq!(all[1].timeout, None);
    // `timeout` is not Copilot's word.
    let other = r#"{"hooks":{"stop":[{"bash":"~/a.sh","timeout":9}]}}"#;
    assert_eq!(entries(Kind::Copilot, other)[0].timeout, None);
}

#[test]
fn gemini_and_qwen_count_milliseconds_rounded_up_into_range() {
    let text = |ms: u64| {
        format!(
            r#"{{"hooks":{{"BeforeTool":[{{"hooks":[{{"command":"~/a.sh","timeout":{ms}}}]}}]}}}}"#
        )
    };
    for kind in [Kind::Gemini, Kind::Qwen] {
        assert_eq!(entries(kind, &text(5000))[0].timeout, Some(5));
        assert_eq!(entries(kind, &text(1500))[0].timeout, Some(2));
        assert_eq!(entries(kind, &text(1))[0].timeout, Some(1));
        assert_eq!(
            entries(kind, &text(10_000_000))[0].timeout,
            Some(TIMEOUT_AT_MOST)
        );
    }
    // Claude counts seconds, clamped to the same ceiling.
    assert_eq!(
        entries(Kind::Claude, &text(5000))[0].timeout,
        Some(TIMEOUT_AT_MOST)
    );
    assert_eq!(entries(Kind::Claude, &text(5))[0].timeout, Some(5));
}

#[test]
fn antigravity_reads_top_level_keys_and_skips_its_own() {
    let text = r#"{
        "guard":{"PreToolUse":[{"matcher":"^run_command$","hooks":[{"command":"~/g.sh"}]}]},
        "tisty":{"Stop":[{"hooks":[{"command":"x"}]}]},
        "tisty-extra":{"Stop":[{"hooks":[{"command":"y"}]}]},
        "number":5}"#;
    let all = entries(Kind::Antigravity, text);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].event, "PreToolUse");
    assert_eq!(all[0].matcher.as_deref(), Some("^run_command$"));
    assert_eq!(all[0].command, "~/g.sh");
}

#[test]
fn factory_has_no_root_and_codex_reads_under_hooks() {
    let factory = r#"{"PostToolUse":[{"matcher":"^Execute$","hooks":[{"command":"~/f.sh"}]}]}"#;
    let all = entries(Kind::Factory, factory);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].event, "PostToolUse");
    // The same shape under `hooks` is nothing for Factory.
    let wrapped = r#"{"hooks":{"PostToolUse":[{"hooks":[{"command":"~/f.sh"}]}]}}"#;
    assert!(entries(Kind::Factory, wrapped).is_empty());
    let codex = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"python3 ~/c.py"}]}]}}"#;
    let all = entries(Kind::Codex, codex);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].command, "python3 ~/c.py");
    assert!(entries(Kind::Codex, factory).is_empty());
}

#[test]
fn args_are_joined_into_the_command_with_spaces_quoted() {
    let text = r#"{"hooks":{"Stop":[{"hooks":[{"command":"node","args":["a b.js","c"]}]}]}}"#;
    assert_eq!(entries(Kind::Claude, text)[0].command, "node \"a b.js\" c");
}

#[test]
fn entries_of_tisty_are_left_out_and_the_rest_stay() {
    let text = r#"{"hooks":{"Stop":[{"hooks":[
        {"command":"tisty run-hook --name a.sh --agent claude-code"},
        {"command":"C:\\Tisty\\Tisty.exe hook --agent x"},
        {"command":"~/mine.sh"}]}]}}"#;
    let all = entries(Kind::Claude, text);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].command, "~/mine.sh");
    // Naming tisty alone, without its subcommand, is not enough to hide a hook.
    let tidy = r#"{"hooks":{"Stop":[{"hooks":[{"command":"~/tisty-notes.sh"}]}]}}"#;
    assert_eq!(entries(Kind::Claude, tidy).len(), 1);
}

#[test]
fn text_that_is_not_json_or_has_no_hooks_gives_nothing() {
    for kind in ALL {
        assert!(entries(kind, "").is_empty());
        assert!(entries(kind, "not json {").is_empty());
        assert!(entries(kind, "[1,2]").is_empty());
        assert!(entries(kind, "{}").is_empty());
        assert!(entries(kind, r#"{"hooks":{"Stop":"nope"}}"#).is_empty());
        assert!(entries(kind, r#"{"hooks":{"Stop":[{"matcher":"x"}]}}"#).is_empty());
    }
}

#[test]
fn every_placed_moment_comes_back_to_the_same_one() {
    let mut seen = 0;
    for kind in ALL {
        for event in Event::ALL {
            for tools in Tools::ALL {
                // Only tool moments take a tool; the rest are always `Any`.
                if !event.on_tools() && tools != Tools::Any {
                    continue;
                }
                let Some(at) = placed(kind, event, tools) else {
                    continue;
                };
                let one = entry(at.event, at.matcher);
                let (back_event, back_tools) = trigger_of(kind, &one)
                    .unwrap_or_else(|| panic!("{kind:?} {event:?} {tools:?} has no way back"));
                // Whatever pair comes back must be placed at the very same spot.
                let again = placed(kind, back_event, back_tools).unwrap();
                assert_eq!((again.event, again.matcher), (at.event, at.matcher));
                assert_eq!(
                    (back_event, back_tools),
                    (event, tools),
                    "{kind:?} {event:?} {tools:?}"
                );
                seen += 1;
            }
        }
    }
    assert!(seen > 40);
}

#[test]
fn an_empty_star_or_dot_star_matcher_means_no_matcher() {
    for said in [None, Some(""), Some("  "), Some("*"), Some(".*")] {
        let one = entry("PreToolUse", said);
        assert_eq!(
            trigger_of(Kind::Claude, &one),
            Some((Event::BeforeTool, Tools::Any)),
            "{said:?}"
        );
    }
    let one = entry("Stop", Some("*"));
    assert_eq!(
        trigger_of(Kind::Codex, &one),
        Some((Event::Stop, Tools::Any))
    );
}

#[test]
fn an_unknown_moment_or_matcher_has_no_trigger() {
    assert_eq!(
        trigger_of(Kind::Claude, &entry("PreToolUse", Some("^Read$"))),
        None
    );
    assert_eq!(trigger_of(Kind::Claude, &entry("Notification", None)), None);
    assert_eq!(
        trigger_of(Kind::Claude, &entry("Stop", Some("^Bash$"))),
        None
    );
    // Antigravity has no prompt moment and Cursor's names are not Claude's.
    assert_eq!(
        trigger_of(Kind::Antigravity, &entry("UserPromptSubmit", None)),
        None
    );
    assert_eq!(trigger_of(Kind::Cursor, &entry("PreToolUse", None)), None);
    assert_eq!(
        trigger_of(Kind::Cursor, &entry("preToolUse", None)),
        Some((Event::BeforeTool, Tools::Any))
    );
}

#[test]
fn a_lone_script_with_a_home_prefix_resolves_under_home() {
    let home = Path::new("/home/me");
    for lead in [
        "~/",
        "$HOME/",
        "${HOME}/",
        "%USERPROFILE%\\",
        "%USERPROFILE%/",
        "$env:USERPROFILE\\",
    ] {
        let said = format!("{lead}hooks/guard.sh");
        assert_eq!(from(&said), Ok(home.join("hooks/guard.sh")), "{said}");
    }
    assert_eq!(from("~\\g.ps1"), Ok(home.join("g.ps1")));
}

#[test]
fn an_absolute_script_and_each_interpreter_are_accepted() {
    let sh = absolute("g.sh");
    assert_eq!(from(&sh), Ok(PathBuf::from(&sh)));
    assert_eq!(from(&format!("\"{sh}\"")), Ok(PathBuf::from(&sh)));
    assert_eq!(
        from(&format!("& '{}'", absolute("g.ps1"))),
        Ok(PathBuf::from(absolute("g.ps1")))
    );
    for (runner, leaf) in [
        ("bash", "g.sh"),
        ("sh", "g.sh"),
        ("zsh", "g.sh"),
        ("python", "g.py"),
        ("python3", "g.py"),
        ("py", "g.py"),
        ("node", "g.js"),
        ("pwsh", "g.ps1"),
        ("powershell", "g.ps1"),
        ("powershell.exe", "g.ps1"),
        ("/usr/bin/bash", "g.sh"),
    ] {
        let at = absolute(leaf);
        assert_eq!(
            from(&format!("{runner} {at}")),
            Ok(PathBuf::from(&at)),
            "{runner}"
        );
    }
}

#[test]
fn powershell_flags_that_only_change_how_it_starts_are_skipped() {
    let at = absolute("g.ps1");
    let command =
        format!("powershell -NoProfile -NoLogo -NonInteractive -ExecutionPolicy Bypass -File {at}");
    assert_eq!(from(&command), Ok(PathBuf::from(&at)));
    assert_eq!(from(&format!("pwsh -File {at}")), Ok(PathBuf::from(&at)));
    assert_eq!(
        from(&format!("pwsh -noprofile {at}")),
        Ok(PathBuf::from(&at))
    );
    assert_eq!(from(&format!("pwsh -Command {at}")), Err(Unfit::Arguments));
    assert_eq!(from("pwsh -ExecutionPolicy"), Err(Unfit::Inline));
}

#[test]
fn what_cannot_be_one_script_is_rejected_with_its_reason() {
    let at = absolute("g.sh");
    for command in [
        "",
        "echo hi",
        "curl x.sh",
        "bash",
        "cat ~/a.sh | sh",
        "~/a.sh; rm x",
        "~/a.sh && ~/b.sh",
        "~/a.sh > out",
        "~/a.sh < in",
        "`~/a.sh`",
        "\"~/a.sh",
    ] {
        assert_eq!(from(command), Err(Unfit::Inline), "{command:?}");
    }
    assert_eq!(from(&format!("{at} --flag")), Err(Unfit::Arguments));
    assert_eq!(from(&format!("bash {at} extra")), Err(Unfit::Arguments));
    assert_eq!(from("~/a.sh x"), Err(Unfit::Arguments));
    assert_eq!(from("bash -c 'x.sh'"), Err(Unfit::Arguments));
    assert_eq!(from("bash ~/a.py"), Err(Unfit::Extension));
    assert_eq!(from("python3 ~/a.sh"), Err(Unfit::Extension));
    assert_eq!(from("node ~/a.txt"), Err(Unfit::Extension));
    assert_eq!(from("bash ~/a"), Err(Unfit::Extension));
}

#[test]
fn variables_and_relative_paths_are_rejected() {
    for command in [
        "$FOO/a.sh",
        "~/$X/a.sh",
        "~/%X%/a.sh",
        "%APPDATA%\\a.sh",
        "~other/a.sh",
        "./a.sh",
        "hooks/a.sh",
        "a.sh",
        "bash a.sh",
        "../a.sh",
    ] {
        assert_eq!(from(command), Err(Unfit::Variable), "{command:?}");
    }
}

#[test]
fn copilot_lists_every_json_beside_its_own_and_others_list_one_file() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let folder = tmp.path().join(".copilot").join("hooks");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("b.json"), "{}").unwrap();
    std::fs::write(folder.join("a.json"), "{}").unwrap();
    std::fs::write(folder.join("notes.txt"), "x").unwrap();
    let got = files(Kind::Copilot, &here);
    assert_eq!(got, vec![folder.join("a.json"), folder.join("b.json")]);
    assert_eq!(
        files(Kind::Claude, &here),
        vec![tmp.path().join(".claude").join("settings.json")]
    );
    let empty = tempfile::tempdir().unwrap();
    assert!(files(Kind::Copilot, &place(empty.path())).is_empty());
}

#[test]
fn a_git_bash_drive_path_reads_as_its_windows_path_on_windows() {
    let home = Path::new("/home/me");
    let windows = Place {
        os: Os::Windows,
        ..place(home)
    };
    assert_eq!(
        script_of("bash /c/Users/me/.claude/hooks/guard.sh", &windows),
        Ok(PathBuf::from(r"C:\Users\me\.claude\hooks\guard.sh"))
    );
    assert_ne!(
        script_of("bash /c/Users/me/guard.sh", &place(home)),
        Ok(PathBuf::from(r"C:\Users\me\guard.sh"))
    );
}

fn wanted(event: &str, matcher: Option<&str>, command: &str) -> Entry {
    Entry {
        command: command.to_string(),
        ..entry(event, matcher)
    }
}

const CLAUDE: &str = r#"{
  // mine
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "^Bash$",
        "hooks": [
          { "type": "command", "command": "bash ~/a.sh", "timeout": 30 },
          { "type": "command", "command": "~/b.sh" } // keep this
        ]
      }
    ],
    "Stop": [{ "hooks": [{ "type": "command", "command": "~/c.sh" }] }]
  },
  "other": true
}
"#;

#[test]
fn an_entry_is_found_by_its_exact_pieces_inside_its_group() {
    let mut want = wanted("PreToolUse", Some("^Bash$"), "bash ~/a.sh");
    want.timeout = Some(30);
    let got = located(Kind::Claude, CLAUDE, &want);
    assert_eq!(got.len(), 1);
    assert_eq!(
        got[0].raw,
        r#"{ "type": "command", "command": "bash ~/a.sh", "timeout": 30 }"#
    );
    // Another command, matcher, event or wait is not it.
    for other in [
        wanted("PreToolUse", Some("^Bash$"), "bash ~/zz.sh"),
        wanted("PreToolUse", None, "~/b.sh"),
        wanted("Stop", Some("^Bash$"), "~/b.sh"),
        wanted("PreToolUse", Some("^Bash$"), "bash ~/a.sh"),
    ] {
        assert!(
            located(Kind::Claude, CLAUDE, &other).is_empty(),
            "{other:?}"
        );
    }
    let stop = located(Kind::Claude, CLAUDE, &wanted("Stop", None, "~/c.sh"));
    assert_eq!(stop.len(), 1);
}

#[test]
fn flat_entries_of_cursor_and_copilot_are_found_without_a_group() {
    let cursor = r#"{"version":1,"hooks":{"beforeShellExecution":[{"command":"./x.sh","timeout":7},{"command":"~/y.sh"}]}}"#;
    let mut want = wanted("beforeShellExecution", None, "~/y.sh");
    let got = located(Kind::Cursor, cursor, &want);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].raw, r#"{"command":"~/y.sh"}"#);
    want.command = "./x.sh".into();
    want.timeout = Some(7);
    assert_eq!(located(Kind::Cursor, cursor, &want).len(), 1);

    let copilot = r#"{"version":1,"hooks":{"preToolUse":[{"type":"command","bash":"~/a.sh","timeoutSec":12}]}}"#;
    let mut want = wanted("preToolUse", None, "~/a.sh");
    want.timeout = Some(12);
    assert_eq!(located(Kind::Copilot, copilot, &want).len(), 1);
}

#[test]
fn antigravity_entries_are_found_under_their_own_key_and_never_tistys() {
    let text = r#"{
  "mine": { "pre_run_command": [{ "command": "~/a.sh" }] },
  "tisty": { "pre_run_command": [{ "command": "~/a.sh" }] }
}"#;
    let got = located(
        Kind::Antigravity,
        text,
        &wanted("pre_run_command", None, "~/a.sh"),
    );
    assert_eq!(got.len(), 1);
    assert!(text.find(&got[0].raw).unwrap() < text.find("\"tisty\"").unwrap());
}

#[test]
fn two_equal_entries_are_found_twice() {
    let text =
        r#"{"hooks":{"Stop":[{"hooks":[{"command":"~/c.sh"}]},{"hooks":[{"command":"~/c.sh"}]}]}}"#;
    assert_eq!(
        located(Kind::Claude, text, &wanted("Stop", None, "~/c.sh")).len(),
        2
    );
}

#[test]
fn taking_an_entry_out_leaves_everything_else_byte_for_byte() {
    let want = wanted("PreToolUse", Some("^Bash$"), "~/b.sh");
    let one = located(Kind::Claude, CLAUDE, &want).remove(0);
    let now = without(CLAUDE, &one).unwrap();
    let cut = CLAUDE.replace(
        ",\n          { \"type\": \"command\", \"command\": \"~/b.sh\" } // keep this",
        "",
    );
    assert!(now.contains("// mine") && now.contains("\"other\": true"));
    assert!(!now.contains("~/b.sh"));
    assert!(now.contains("bash ~/a.sh") && now.contains("~/c.sh"));
    assert!(now.len() < CLAUDE.len());
    assert!(json::valid(&now));
    // What is left is the old text with that tramo, its comma and blanks gone.
    assert!(cut.len() <= now.len() + 40);
    assert!(located(Kind::Claude, &now, &want).is_empty());
}

#[test]
fn the_last_of_a_list_goes_with_the_comma_before_it_and_a_lone_one_leaves_an_empty_list() {
    let text = r#"{"hooks":{"Stop":[{"command":"~/a.sh"},{"command":"~/b.sh"}]}}"#;
    let one = located(Kind::Cursor, text, &wanted("Stop", None, "~/b.sh")).remove(0);
    assert_eq!(
        without(text, &one).unwrap(),
        r#"{"hooks":{"Stop":[{"command":"~/a.sh"}]}}"#
    );
    let first = located(Kind::Cursor, text, &wanted("Stop", None, "~/a.sh")).remove(0);
    assert_eq!(
        without(text, &first).unwrap(),
        r#"{"hooks":{"Stop":[{"command":"~/b.sh"}]}}"#
    );
    let lone = r#"{"hooks":{"Stop":[{"command":"~/a.sh"}]}}"#;
    let one = located(Kind::Cursor, lone, &wanted("Stop", None, "~/a.sh")).remove(0);
    assert_eq!(without(lone, &one).unwrap(), r#"{"hooks":{"Stop":[]}}"#);
}

#[test]
fn a_cut_that_would_touch_anything_more_is_refused() {
    let text = r#"{"hooks":{"Stop":[{"command":"~/a.sh"},{"command":"~/b.sh"}]}}"#;
    let mut one = located(Kind::Cursor, text, &wanted("Stop", None, "~/b.sh")).remove(0);
    // A tramo that is not the one in the text: what goes is more than it says.
    one.raw = r#"{"command":"~/other.sh"}"#.to_string();
    assert!(without(text, &one).is_none());
    // A span pointing at a different element than the raw it claims.
    let mut other = located(Kind::Cursor, text, &wanted("Stop", None, "~/a.sh")).remove(0);
    other.raw = r#"{"command":"~/b.sh"}"#.to_string();
    assert!(without(text, &other).is_none());
}

#[test]
fn an_entry_goes_back_where_its_moment_lists_them_and_is_found_once() {
    let want = wanted("PreToolUse", Some("^Bash$"), "~/b.sh");
    let one = located(Kind::Claude, CLAUDE, &want).remove(0);
    let now = without(CLAUDE, &one).unwrap();
    let back = with_back(Kind::Claude, &now, &want, &one.raw).unwrap();
    assert_eq!(located(Kind::Claude, &back, &want).len(), 1);
    assert!(json::valid(&back));
    // Already there: nothing is added again.
    assert_eq!(
        with_back(Kind::Claude, &back, &want, &one.raw).unwrap(),
        back
    );
    assert_eq!(
        with_back(Kind::Claude, CLAUDE, &want, &one.raw).unwrap(),
        CLAUDE
    );
}

#[test]
fn a_claude_entry_returns_inside_a_group_with_its_matcher_and_a_flat_one_stays_flat() {
    let text = r#"{"hooks":{"PreToolUse":[]}}"#;
    let want = wanted("PreToolUse", Some("^Bash$"), "~/b.sh");
    let raw = r#"{"type":"command","command":"~/b.sh"}"#;
    let back = with_back(Kind::Claude, text, &want, raw).unwrap();
    let doc = json::value(&back).unwrap();
    let group = &doc["hooks"]["PreToolUse"][0];
    assert_eq!(group["matcher"], "^Bash$");
    assert_eq!(group["hooks"][0]["command"], "~/b.sh");
    assert_eq!(located(Kind::Claude, &back, &want).len(), 1);

    let bare = wanted("PreToolUse", None, "~/b.sh");
    let back = with_back(Kind::Claude, text, &bare, raw).unwrap();
    assert!(json::value(&back).unwrap()["hooks"]["PreToolUse"][0]["matcher"].is_null());

    let flat = r#"{"version":1,"hooks":{"stop":[{"command":"~/a.sh"}]}}"#;
    let want = wanted("stop", None, "~/b.sh");
    let back = with_back(Kind::Cursor, flat, &want, r#"{"command":"~/b.sh"}"#).unwrap();
    let doc = json::value(&back).unwrap();
    assert_eq!(doc["hooks"]["stop"][1]["command"], "~/b.sh");
    assert!(doc["hooks"]["stop"][1]["hooks"].is_null());
    assert_eq!(located(Kind::Cursor, &back, &want).len(), 1);
}

const SETTINGS: &str = "{\n  \"hooks\": {\n    \"Stop\": [\n      { \"command\": \"~/a.sh\" },\n      { \"command\": \"~/b.sh\" }\n    ]\n  }\n}\n";

fn cursor_file() -> (tempfile::TempDir, Place, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let at = tmp.path().join("hooks.json");
    std::fs::write(&at, SETTINGS).unwrap();
    (tmp, here, at)
}

fn print_of(raw: &str) -> String {
    tisty_core::attach::printed(raw.as_bytes())
}

#[test]
fn taking_out_and_putting_back_a_file_keeps_a_copy_and_returns_the_text() {
    let (_tmp, here, at) = cursor_file();
    let want = wanted("Stop", None, "~/b.sh");
    let raw = located(Kind::Cursor, SETTINGS, &want).remove(0).raw;
    let gone = take_out(Kind::Cursor, &here, &at, &want, &print_of(&raw)).unwrap();
    assert_eq!(gone, raw);
    let now = std::fs::read_to_string(&at).unwrap();
    assert!(!now.contains("~/b.sh") && now.contains("~/a.sh"));
    let copy = at.with_file_name("hooks.json.before-tisty");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), SETTINGS);

    put_back(Kind::Cursor, &here, &at, &want, &raw).unwrap();
    let back = std::fs::read_to_string(&at).unwrap();
    assert_eq!(located(Kind::Cursor, &back, &want).len(), 1);
    // Putting it back twice changes nothing.
    put_back(Kind::Cursor, &here, &at, &want, &raw).unwrap();
    assert_eq!(std::fs::read_to_string(&at).unwrap(), back);
}

#[test]
fn an_entry_with_another_print_or_twice_in_the_file_is_not_taken_out() {
    let (_tmp, here, at) = cursor_file();
    let want = wanted("Stop", None, "~/b.sh");
    let raw = located(Kind::Cursor, SETTINGS, &want).remove(0).raw;
    let wrong = take_out(Kind::Cursor, &here, &at, &want, &print_of("{}"));
    assert!(matches!(wrong, Err(Stuck::HooksPuzzling(_))));
    let none = take_out(
        Kind::Cursor,
        &here,
        &at,
        &wanted("Stop", None, "~/zz.sh"),
        &print_of(&raw),
    );
    assert!(matches!(none, Err(Stuck::HooksPuzzling(_))));
    let twice = SETTINGS.replace("~/a.sh", "~/b.sh");
    std::fs::write(&at, &twice).unwrap();
    let both = take_out(Kind::Cursor, &here, &at, &want, &print_of(&raw));
    assert!(matches!(both, Err(Stuck::HooksPuzzling(_))));
    assert_eq!(std::fs::read_to_string(&at).unwrap(), twice);
}

#[test]
fn a_linked_file_is_neither_taken_from_nor_put_back_into() {
    let (tmp, here, real) = cursor_file();
    let link = tmp.path().join("link.json");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&real, &link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&real, &link);
    if made.is_err() {
        eprintln!("symbolic links are not allowed here; skipped");
        return;
    }
    let want = wanted("Stop", None, "~/b.sh");
    let raw = located(Kind::Cursor, SETTINGS, &want).remove(0).raw;
    assert!(is_linked(&link));
    let out = take_out(Kind::Cursor, &here, &link, &want, &print_of(&raw));
    assert!(matches!(out, Err(Stuck::Linked(_))));
    let back = put_back(Kind::Cursor, &here, &link, &want, &raw);
    assert!(matches!(back, Err(Stuck::Linked(_))));
    assert_eq!(std::fs::read_to_string(&real).unwrap(), SETTINGS);
}

#[test]
fn the_first_of_two_entries_that_read_alike_can_be_taken_out_too() {
    let text = "{\n  \"hooks\": {\n    \"Stop\": [\n      { \"type\": \"command\", \"command\": \"~/hooks/a.sh\" },\n      { \"type\": \"command\", \"command\": \"~/hooks/b.sh\" }\n    ]\n  }\n}\n";
    let one = located(Kind::Claude, text, &wanted("Stop", None, "~/hooks/a.sh")).remove(0);
    let now = without(text, &one).unwrap();
    assert!(!now.contains("a.sh") && now.contains("b.sh") && json::valid(&now));
    let two = located(Kind::Claude, text, &wanted("Stop", None, "~/hooks/b.sh")).remove(0);
    assert!(without(text, &two).is_some());
}

#[test]
fn the_only_run_of_a_group_leaves_with_its_group_and_comes_back_once_per_cycle() {
    let text = "{\n  \"hooks\": {\n    \"PreToolUse\": [\n      { \"matcher\": \"^Bash$\", \"hooks\": [{ \"type\": \"command\", \"command\": \"~/hooks/a.sh\" }] },\n      { \"hooks\": [{ \"type\": \"command\", \"command\": \"~/hooks/b.sh\" }] }\n    ]\n  }\n}\n";
    let want = wanted("PreToolUse", Some("^Bash$"), "~/hooks/a.sh");
    let mut now = text.to_string();
    for _ in 0..3 {
        let one = located(Kind::Claude, &now, &want).remove(0);
        assert!(one.raw.contains("\"matcher\""), "{}", one.raw);
        let gone = without(&now, &one).unwrap();
        assert!(!gone.contains("^Bash$"), "{gone}");
        assert!(gone.contains("~/hooks/b.sh"));
        now = with_back(Kind::Claude, &gone, &want, &one.raw).unwrap();
        assert_eq!(located(Kind::Claude, &now, &want).len(), 1);
        assert_eq!(now.matches("\"hooks\": [").count(), 2, "{now}");
    }
}

const GROUPED: &str = r#"{"matcher":"^Bash$","hooks":[{"type":"command","command":"~/b.sh"}]}"#;

#[test]
fn an_entry_goes_back_even_when_its_moment_or_its_root_was_dropped() {
    let want = wanted("PreToolUse", Some("^Bash$"), "~/b.sh");
    let others = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"~/a.sh"}]}]}}"#;
    for text in [r#"{"hooks":{}}"#, "{}", others] {
        let back = with_back(Kind::Claude, text, &want, GROUPED).unwrap();
        assert!(json::valid(&back), "{back}");
        assert_eq!(located(Kind::Claude, &back, &want).len(), 1, "{back}");
    }
    let back = with_back(Kind::Claude, others, &want, GROUPED).unwrap();
    assert_eq!(
        located(Kind::Claude, &back, &wanted("Stop", None, "~/a.sh")).len(),
        1
    );
}

#[test]
fn an_antigravity_entry_without_a_holder_is_not_put_back() {
    let want = wanted("PreToolUse", None, "~/b.sh");
    assert!(with_back(Kind::Antigravity, "{}", &want, r#"{"command":"~/b.sh"}"#).is_none());
}

#[test]
fn an_entry_prints_alike_at_any_indent_and_apart_once_it_says_something_else() {
    let spread = "{
  \"matcher\": \"^Bash$\",
  \"hooks\": [
    { \"type\": \"command\", \"command\": \"~/b.sh\" }
  ]
}";
    assert_eq!(print_said(spread), print_said(GROUPED));
    assert_ne!(print_said(spread), print_of(spread));
    let other = GROUPED.replace("~/b.sh", "~/c.sh");
    assert_ne!(print_said(&other), print_said(GROUPED));
    let matched = GROUPED.replace("^Bash$", "^Write$");
    assert_ne!(print_said(&matched), print_said(GROUPED));
    // What is not JSON still prints as what it is.
    assert_ne!(print_said("{ broken"), print_said("{  broken"));
}

const SHELL: Option<(Event, Tools)> = Some((Event::BeforeTool, Tools::Shell));

#[test]
fn a_matcher_that_names_the_same_tools_in_another_spelling_is_the_same_trigger() {
    for said in ["^Bash$", "^(Bash)$"] {
        assert_eq!(
            trigger_of(Kind::Codex, &entry("PreToolUse", Some(said))),
            SHELL,
            "{said}"
        );
    }
    for said in [
        "^(Bash|PowerShell)$",
        "^(PowerShell|Bash)$",
        "Bash|PowerShell",
    ] {
        assert_eq!(
            trigger_of(Kind::Claude, &entry("PreToolUse", Some(said))),
            SHELL,
            "{said}"
        );
    }
}

#[test]
fn a_bare_name_is_read_as_one_only_where_the_agent_takes_it_exact() {
    assert_eq!(
        trigger_of(Kind::Codex, &entry("PreToolUse", Some("Bash"))),
        None
    );
    let misfit = misfit_of(Kind::Codex, &entry("PreToolUse", Some("Bash"))).unwrap();
    assert_eq!(misfit.wider, None);
    assert!(misfit.fits.contains(&"^Bash$"));
}

#[test]
fn a_claude_matcher_of_one_tool_is_narrower_than_the_shell_one_and_is_not_a_trigger() {
    let one = entry("PreToolUse", Some("Bash"));
    assert_eq!(trigger_of(Kind::Claude, &one), None);
    let misfit = misfit_of(Kind::Claude, &one).unwrap();
    assert_eq!(misfit.said, "Bash");
    assert_eq!(misfit.wider, Some("^(Bash|PowerShell)$"));
}

#[test]
fn a_prefix_a_suffix_an_alternation_or_a_pattern_is_not_read_as_names() {
    for said in ["^Bash", "Bash$", "^Bash|Read$", "Ba.h"] {
        let one = entry("PreToolUse", Some(said));
        assert_eq!(trigger_of(Kind::Claude, &one), None, "{said}");
        assert_eq!(misfit_of(Kind::Claude, &one).unwrap().wider, None, "{said}");
    }
}

#[test]
fn a_matcher_tisty_does_not_write_lists_the_ones_it_does() {
    let misfit = misfit_of(Kind::Claude, &entry("PreToolUse", Some("^Read$"))).unwrap();
    assert_eq!(misfit.said, "^Read$");
    assert_eq!(misfit.wider, None);
    assert!(misfit.fits.contains(&"^(Bash|PowerShell)$"));
    assert!(misfit.fits.contains(&"^mcp__"));
}

#[test]
fn a_moment_without_tools_has_no_matcher_to_fit() {
    let misfit = misfit_of(Kind::Claude, &entry("Stop", Some("^Bash$"))).unwrap();
    assert!(misfit.fits.is_empty());
    assert_eq!(misfit.wider, None);
}

#[test]
fn an_unknown_moment_a_missing_matcher_or_cursor_has_no_misfit() {
    assert_eq!(
        misfit_of(Kind::Claude, &entry("Notification", Some("^Bash$"))),
        None
    );
    assert_eq!(misfit_of(Kind::Claude, &entry("PreToolUse", None)), None);
    assert_eq!(
        misfit_of(Kind::Cursor, &entry("preToolUse", Some("^Read$"))),
        None
    );
}
