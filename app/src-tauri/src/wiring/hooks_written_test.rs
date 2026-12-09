use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::*;
use crate::wiring::hooks::{taken_away, with, with_skill_use, without};
use crate::wiring::places::Os;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Release {
    V149,
    V150,
    Rc1,
    V1510,
    V1511,
    V1512,
    V152,
    V153Old,
    // Copilot CLI counted its skill tool, not yet a skill typed by hand.
    V153Skill,
    V153,
}

const OLDER: [Release; 7] = [
    Release::V149,
    Release::V150,
    Release::Rc1,
    Release::V1510,
    Release::V1511,
    Release::V1512,
    Release::V152,
];

const SIX_KINDS: [Kind; 6] = [
    Kind::Claude,
    Kind::Cursor,
    Kind::Gemini,
    Kind::Copilot,
    Kind::Codex,
    Kind::Antigravity,
];

const OLD_CURSOR_PROSE: &str = r"\.(md|markdown|txt|rst|adoc|org)";
const NEW_CURSOR_PROSE: &str = concat!(
    r"(\.([mM][dD]|[mM][aA][rR][kK][dD][oO][wW][nN]|[tT][xX][tT]|[rR][sS][tT]|[aA][dD][oO][cC]|[oO][rR][gG])",
    r"|\b([hH][aA][nN][dD][oO][fF][fF]|[nN][oO][tT][eE][sS]|[tT][oO][dD][oO]|[pP][lL][aA][nN]|[pP][rR][oO][mM][pP][tT]|[bB][rR][iI][eE][fF])\b)"
);

const PERSON_GROUP: &str = r#"{ "hooks": [ { "type": "command", "command": "say done" } ] }"#;
const PERSON_FLAT: &str = r#"{ "type": "command", "command": "say done" }"#;

type Spec = (&'static str, Option<&'static str>, &'static str, bool);
type Els = Vec<(String, String)>;

struct Ground {
    named: &'static str,
    place: Place,
}

fn ground(named: &'static str, os: Os, distro: Option<&str>, command: &str) -> Ground {
    Ground {
        named,
        place: Place {
            distro: distro.map(str::to_string),
            os,
            home: Path::new("/h").to_path_buf(),
            config: Path::new("/h/.config").to_path_buf(),
            dsh: Path::new("/h/.dsh").to_path_buf(),
            appdata: None,
            local: None,
            bins: Vec::new(),
            command: command.to_string(),
            open: true,
            packaged: false,
            mount: String::new(),
            copilot: None,
        },
    }
}

fn grounds() -> Vec<Ground> {
    vec![
        ground("posix", Os::Linux, None, "/opt/tisty/tisty"),
        ground("posix apostrophe", Os::Macos, None, "/Users/o'neil/tisty"),
        ground(
            "windows",
            Os::Windows,
            None,
            r"C:\Users\A B\AppData\Local\Programs\Tisty\tisty.exe",
        ),
        ground(
            "windows apostrophe",
            Os::Windows,
            None,
            r"C:\Users\O'Neil\tisty.exe",
        ),
        ground("wsl", Os::Windows, Some("Ubuntu"), "/usr/bin/tisty"),
    ]
}

fn posix() -> Ground {
    ground("posix", Os::Linux, None, "/opt/tisty/tisty")
}

fn windows_ground() -> Ground {
    ground(
        "windows",
        Os::Windows,
        None,
        r"C:\Users\A B\AppData\Local\Programs\Tisty\tisty.exe",
    )
}

fn kinds_of(release: Release) -> &'static [Kind] {
    if release == Release::V153Old {
        return &SIX_KINDS[5..];
    }
    match release < Release::Rc1 {
        true => &SIX_KINDS[..4],
        false => &SIX_KINDS,
    }
}

fn client(kind: Kind) -> &'static str {
    match kind {
        Kind::Claude => "claude-code",
        Kind::Cursor => "cursor",
        Kind::Gemini => "gemini-cli",
        Kind::Copilot => "copilot",
        Kind::Codex => "codex",
        Kind::Antigravity => "antigravity",
        _ => unreachable!(),
    }
}

fn root(kind: Kind) -> &'static str {
    match kind {
        Kind::Antigravity => "tisty",
        _ => "hooks",
    }
}

fn specs(kind: Kind, release: Release) -> Vec<Spec> {
    let prose = match release >= Release::V1512 {
        true => NEW_CURSOR_PROSE,
        false => OLD_CURSOR_PROSE,
    };
    let (gemini, copilot) = match release >= Release::V1512 {
        true => (
            "^(write_file|run_shell_command)$",
            "create|bash|powershell|shell",
        ),
        false => ("^write_file$", "create"),
    };
    let (mut all, before, shell): (Vec<Spec>, Vec<Spec>, Spec) = match kind {
        Kind::Claude => (
            vec![
                ("SessionStart", None, "start", true),
                (
                    "PostToolUse",
                    Some("Edit|Write|MultiEdit|NotebookEdit"),
                    "tool",
                    true,
                ),
                (
                    "PostToolUse",
                    Some("^(mcp__(tisty|plugin_tisty_tisty)__|MCP:)"),
                    "tool",
                    true,
                ),
                ("Stop", None, "stop", true),
            ],
            vec![(
                "PreToolUse",
                Some("^(Write|Bash|PowerShell|mcp__ccd_session__start_session)$"),
                "before",
                true,
            )],
            ("PostToolUse", Some("^(Bash|PowerShell)$"), "shell", true),
        ),
        Kind::Cursor => (
            vec![
                ("sessionStart", None, "start", false),
                ("afterFileEdit", None, "edit", false),
                ("afterMCPExecution", None, "tool", false),
                ("stop", None, "stop", false),
            ],
            vec![
                ("preToolUse", Some("Write"), "before", false),
                ("beforeShellExecution", Some(prose), "before", false),
            ],
            ("afterShellExecution", None, "shell", false),
        ),
        Kind::Gemini => (
            vec![
                ("SessionStart", Some("*"), "start", true),
                ("AfterTool", Some("^(write_file|replace)$"), "tool", true),
                ("AfterTool", Some("^mcp_tisty_"), "tool", true),
                ("AfterAgent", None, "stop", true),
            ],
            vec![("BeforeTool", Some(gemini), "before", true)],
            ("AfterTool", Some("^run_shell_command$"), "shell", true),
        ),
        Kind::Copilot => (
            vec![
                ("sessionStart", None, "start", false),
                (
                    "postToolUse",
                    Some("create|edit|apply_patch|str_replace_editor"),
                    "tool",
                    false,
                ),
                ("postToolUse", Some("tisty-.*"), "tool", false),
                ("agentStop", None, "stop", false),
            ],
            vec![("preToolUse", Some(copilot), "before", false)],
            ("postToolUse", Some("bash|powershell|shell"), "shell", false),
        ),
        Kind::Codex => (
            vec![
                ("SessionStart", None, "start", true),
                ("PostToolUse", Some("^apply_patch$"), "tool", true),
                ("PostToolUse", Some("^mcp__tisty__"), "tool", true),
                ("Stop", None, "stop", true),
            ],
            vec![("PreToolUse", Some("^(Bash|apply_patch)$"), "before", true)],
            ("PostToolUse", Some("^Bash$"), "shell", true),
        ),
        Kind::Antigravity if release < Release::V153 => (
            vec![
                ("SessionStart", None, "start", false),
                (
                    "PostToolUse",
                    Some("^(write_to_file|replace_file_content|multi_replace_file_content)$"),
                    "tool",
                    true,
                ),
                ("PostToolUse", Some("^mcp_tisty_"), "tool", true),
                ("Stop", None, "stop", false),
            ],
            vec![(
                "PreToolUse",
                Some("^(write_to_file|run_command)$"),
                "before",
                true,
            )],
            ("PostToolUse", Some("^run_command$"), "shell", true),
        ),
        Kind::Antigravity => (
            vec![
                ("SessionStart", None, "start", false),
                (
                    "PostToolUse",
                    Some(
                        "^(write_file|edit_file|write_to_file|replace_file_content|multi_replace_file_content)$",
                    ),
                    "tool",
                    true,
                ),
                (
                    "PostToolUse",
                    Some("^(call_mcp_tool$|mcp_tisty_)"),
                    "tool",
                    true,
                ),
                ("Stop", None, "stop", false),
            ],
            vec![(
                "PreToolUse",
                Some("^(write_file|write_to_file|run_command)$"),
                "before",
                true,
            )],
            ("PostToolUse", Some("^run_command$"), "shell", true),
        ),
        _ => unreachable!(),
    };
    if release >= Release::V150 {
        all.extend(before);
    }
    if release >= Release::V1510 {
        all.push(shell);
    }
    if release >= Release::V153 && kind == Kind::Claude {
        all.push(("PostToolUse", Some("^Skill$"), "skill", true));
        all.push(("UserPromptExpansion", None, "typed", true));
    }
    if release >= Release::V153 && kind == Kind::Gemini {
        all.push(("AfterTool", Some("^activate_skill$"), "skill", true));
    }
    if release >= Release::V153Skill && kind == Kind::Copilot {
        all.push(("postToolUse", Some("^skill$"), "skill", false));
    }
    if release == Release::V153 && kind == Kind::Copilot {
        all.push(("userPromptSubmitted", None, "typed", false));
    }
    if release == Release::V153 && kind == Kind::Codex {
        all.push(("UserPromptSubmit", None, "typed", true));
    }
    all
}

fn seconds(moment: &str, short: bool) -> u64 {
    match (moment, short) {
        ("start", _) => 15,
        (_, false) => 10,
        ("before", true) => 3,
        _ => 5,
    }
}

fn quoted(kind: Kind, command: &str, windows: bool, old_quote: bool) -> String {
    match (windows, kind) {
        (true, Kind::Codex) => format!("\"{command}\""),
        (true, Kind::Antigravity) if !old_quote => format!("\"{command}\""),
        (true, _) => format!("& '{}'", command.replace('\'', "''")),
        (false, _) => format!("'{}'", command.replace('\'', "'\\''")),
    }
}

fn run(
    kind: Kind,
    moment: &str,
    command: &str,
    windows: bool,
    old_quote: bool,
    short: bool,
) -> Value {
    let secs = seconds(moment, short);
    let args = ["hook", client(kind), moment];
    let said = format!(
        "{} hook {} {moment}",
        quoted(kind, command, windows, old_quote),
        client(kind)
    );
    match kind {
        Kind::Claude => json!({
            "type": "command", "command": command, "args": args, "timeout": secs
        }),
        Kind::Cursor => json!({ "command": said, "timeout": secs }),
        Kind::Gemini => json!({
            "name": format!("tisty-{moment}"), "type": "command",
            "command": said, "timeout": secs * 1_000
        }),
        Kind::Copilot if moment == "before" => {
            let mut run = json!({ "type": "command", "timeoutSec": secs });
            match windows {
                true => run["powershell"] = json!(format!("{said}; exit 0")),
                false => run["bash"] = json!(format!("{said} || true")),
            }
            run
        }
        Kind::Copilot => json!({
            "type": "command", "exec": command, "args": args, "timeoutSec": secs
        }),
        _ => json!({ "type": "command", "command": said, "timeout": secs }),
    }
}

fn element(
    kind: Kind,
    spec: Spec,
    command: &str,
    windows: bool,
    old_quote: bool,
    short: bool,
) -> Value {
    let (_, matcher, moment, grouped) = spec;
    let mut said = run(kind, moment, command, windows, old_quote, short);
    if kind == Kind::Cursor && moment == "stop" {
        said["loop_limit"] = Value::Null;
    }
    match (grouped, matcher) {
        (true, Some(matcher)) => json!({ "matcher": matcher, "hooks": [said] }),
        (true, None) => json!({ "hooks": [said] }),
        (false, Some(matcher)) => {
            said["matcher"] = json!(matcher);
            said
        }
        (false, None) => said,
    }
}

fn written(kind: Kind, release: Release, command: &str, windows: bool) -> Els {
    written_quoted(kind, release, command, windows, release < Release::V1511)
}

fn written_quoted(
    kind: Kind,
    release: Release,
    command: &str,
    windows: bool,
    old_quote: bool,
) -> Els {
    written_seconds(
        kind,
        release,
        command,
        windows,
        old_quote,
        release < Release::V152,
    )
}

fn written_seconds(
    kind: Kind,
    release: Release,
    command: &str,
    windows: bool,
    old_quote: bool,
    short: bool,
) -> Els {
    specs(kind, release)
        .into_iter()
        .map(|spec| {
            let said = element(kind, spec, command, windows, old_quote, short);
            (spec.0.to_string(), said.to_string())
        })
        .collect()
}

fn written_in(kind: Kind, release: Release, ground: &Ground) -> Els {
    written(kind, release, &ground.place.command, windows(&ground.place))
}

fn top_of(kind: Kind) -> String {
    match kind {
        Kind::Cursor | Kind::Copilot => "  \"version\": 1,\n".to_string(),
        _ => String::new(),
    }
}

fn render(kind: Kind, top: &str, els: &Els) -> String {
    let mut events: Vec<(String, Vec<String>)> = Vec::new();
    for (event, said) in els {
        match events.iter_mut().find(|(name, _)| name == event) {
            Some((_, list)) => list.push(said.clone()),
            None => events.push((event.clone(), vec![said.clone()])),
        }
    }
    let lists: Vec<String> = events
        .iter()
        .map(|(name, list)| format!("    \"{name}\": [\n      {}\n    ]", list.join(",\n      ")))
        .collect();
    format!(
        "{{\n{top}  \"{}\": {{\n{}\n  }}\n}}\n",
        root(kind),
        lists.join(",\n")
    )
}

fn file(kind: Kind, release: Release, ground: &Ground) -> String {
    render(kind, &top_of(kind), &written_in(kind, release, ground))
}

fn laid_of(kind: Kind, text: &str) -> BTreeMap<String, Vec<String>> {
    let doc: Value = serde_json::from_str(text).unwrap();
    doc[root(kind)]
        .as_object()
        .unwrap()
        .iter()
        .map(|(event, list)| {
            let mut all: Vec<String> = list
                .as_array()
                .unwrap()
                .iter()
                .map(Value::to_string)
                .collect();
            all.sort();
            (event.clone(), all)
        })
        .collect()
}

fn scratch(kind: Kind, ground: &Ground) -> String {
    with(kind, "", &ground.place).unwrap()
}

fn tweak(els: &mut Els, at: usize, change: impl FnOnce(&mut Value)) {
    let mut said: Value = serde_json::from_str(&els[at].1).unwrap();
    change(&mut said);
    els[at].1 = said.to_string();
}

fn the_run(said: &mut Value) -> &mut Value {
    match said.get("hooks").is_some() {
        true => &mut said["hooks"][0],
        false => said,
    }
}

#[test]
fn what_the_builder_writes_for_the_current_release_is_what_tisty_writes_now() {
    for ground in grounds() {
        for kind in SIX_KINDS {
            let built = file(kind, Release::V153, &ground);
            assert_eq!(
                laid_of(kind, &built),
                laid_of(kind, &scratch(kind, &ground)),
                "{kind:?} {}",
                ground.named
            );
        }
    }
}

#[test]
fn every_older_release_that_differs_from_today_is_behind_and_comes_up_to_date() {
    for release in OLDER {
        for ground in grounds() {
            for kind in kinds_of(release) {
                let old = file(*kind, release, &ground);
                let named = format!("{release:?} {kind:?} {}", ground.named);

                let skilled = matches!(
                    kind,
                    Kind::Claude | Kind::Antigravity | Kind::Gemini | Kind::Copilot | Kind::Codex
                );
                if release == Release::V152 && !skilled {
                    assert!(!behind(*kind, &old, &ground.place, true), "{named}");
                    assert_eq!(refreshed(*kind, &old, &ground.place, true), None, "{named}");
                    continue;
                }
                assert!(behind(*kind, &old, &ground.place, true), "{named}");
                let now = refreshed(*kind, &old, &ground.place, true).expect(&named);

                assert_eq!(
                    laid_of(*kind, &now),
                    laid_of(*kind, &scratch(*kind, &ground)),
                    "{named}"
                );
                assert!(!behind(*kind, &now, &ground.place, true), "{named}");
                assert_eq!(refreshed(*kind, &now, &ground.place, true), None, "{named}");
            }
        }
    }
}

#[test]
fn the_current_table_exactly_as_written_is_not_behind() {
    for ground in grounds() {
        for kind in SIX_KINDS {
            let named = format!("{kind:?} {}", ground.named);
            let built = file(kind, Release::V153, &ground);
            let own = scratch(kind, &ground);

            for text in [built, own] {
                assert!(!behind(kind, &text, &ground.place, true), "{named}");
                assert_eq!(refreshed(kind, &text, &ground.place, true), None, "{named}");
            }
        }
    }
}

#[test]
fn the_current_table_written_twice_is_behind_and_comes_back_as_one_copy() {
    for ground in grounds() {
        for kind in SIX_KINDS {
            let mut twice = written_in(kind, Release::V153, &ground);
            twice.extend(written_in(kind, Release::V153, &ground));
            let text = render(kind, &top_of(kind), &twice);
            let named = format!("{kind:?} {}", ground.named);

            assert!(behind(kind, &text, &ground.place, true), "{named}");
            let now = refreshed(kind, &text, &ground.place, true).expect(&named);

            assert_eq!(
                laid_of(kind, &now),
                laid_of(kind, &scratch(kind, &ground)),
                "{named}"
            );
        }
    }
}

#[test]
fn an_older_release_written_twice_is_behind_and_comes_back_as_one_current_copy() {
    let ground = posix();
    for release in OLDER {
        for kind in kinds_of(release) {
            let mut twice = written_in(*kind, release, &ground);
            twice.extend(written_in(*kind, release, &ground));
            let text = render(*kind, &top_of(*kind), &twice);
            let named = format!("{release:?} {kind:?}");

            assert!(behind(*kind, &text, &ground.place, true), "{named}");
            let now = refreshed(*kind, &text, &ground.place, true).expect(&named);

            assert_eq!(
                laid_of(*kind, &now),
                laid_of(*kind, &scratch(*kind, &ground)),
                "{named}"
            );
        }
    }
}

#[test]
fn one_entry_written_twice_among_the_rest_is_behind_but_not_an_extra_one_of_another_kind() {
    let ground = posix();
    for kind in SIX_KINDS {
        let mut els = written_in(kind, Release::V153, &ground);
        let again = els[0].clone();
        els.push(again);
        let text = render(kind, &top_of(kind), &els);

        assert!(behind(kind, &text, &ground.place, true), "{kind:?}");
        assert_eq!(
            laid_of(kind, &refreshed(kind, &text, &ground.place, true).unwrap()),
            laid_of(kind, &scratch(kind, &ground)),
            "{kind:?}"
        );
    }
}

fn person_in(kind: Kind) -> (String, Els, &'static str) {
    if kind == Kind::Antigravity {
        let top = "  \"mine\": { \"Stop\": [ { \"command\": \"say done\" } ] },\n".to_string();
        return (top, Vec::new(), "{ \"command\": \"say done\" }");
    }
    let flat = matches!(kind, Kind::Cursor | Kind::Copilot);
    let raw = match flat {
        true => PERSON_FLAT,
        false => PERSON_GROUP,
    };
    let event = specs(kind, Release::V150)
        .into_iter()
        .find(|spec| spec.2 == "stop")
        .unwrap()
        .0;
    let top = format!("{}  \"model\": \"opus\",\n", top_of(kind));
    (top, vec![(event.to_string(), raw.to_string())], raw)
}

#[test]
fn what_the_person_had_stays_byte_for_byte_when_the_tisty_entries_are_refreshed() {
    for release in [Release::V149, Release::Rc1] {
        for ground in [posix(), windows_ground()] {
            for kind in kinds_of(release) {
                let (top, mut els, raw) = person_in(*kind);
                els.extend(written_in(*kind, release, &ground));
                let old = render(*kind, &top, &els);
                let named = format!("{release:?} {kind:?} {}", ground.named);

                assert!(behind(*kind, &old, &ground.place, true), "{named}");
                let now = refreshed(*kind, &old, &ground.place, true).expect(&named);

                assert!(now.starts_with(&format!("{{\n{top}")), "{named}\n{now}");
                assert_eq!(now.matches("say done").count(), 1, "{named}\n{now}");
                assert!(now.contains(raw), "{named}\n{now}");
                let mut laid = laid_of(*kind, &now);
                let person = serde_json::from_str::<Value>(raw).unwrap().to_string();
                for list in laid.values_mut() {
                    list.retain(|one| *one != person);
                }
                laid.retain(|_, list| !list.is_empty());
                assert_eq!(laid, laid_of(*kind, &scratch(*kind, &ground)), "{named}");
                assert!(!behind(*kind, &now, &ground.place, true), "{named}");
            }
        }
    }
}

#[test]
fn another_key_of_the_file_never_moves() {
    let ground = posix();
    let top = "  \"env\": {   \"A\":   1 },\n  \"model\":\"opus\",\n";
    let old = render(
        Kind::Claude,
        top,
        &written_in(Kind::Claude, Release::V150, &ground),
    );

    let now = refreshed(Kind::Claude, &old, &ground.place, true).unwrap();

    assert!(now.starts_with(&format!("{{\n{top}")), "{now}");
}

#[test]
fn a_file_with_no_tisty_entry_is_never_behind() {
    let theirs = [
        "",
        "   ",
        "not json",
        "{}",
        "[]",
        "{ \"hooks\": {} }",
        "{ \"hooks\": { \"Stop\": [] } }",
        "{ \"tisty\": {} }",
        "{ \"hooks\": { \"Stop\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"say done\" } ] } ] } }",
        "{ \"hooks\": { \"stop\": [ { \"command\": \"echo tisty hook cursor\" } ] } }",
    ];
    let ground = posix();
    for kind in SIX_KINDS {
        for text in theirs {
            assert!(!behind(kind, text, &ground.place, true), "{kind:?} {text}");
            assert_eq!(refreshed(kind, text, &ground.place, true), None, "{kind:?}");
        }
    }
}

#[test]
fn entries_of_other_agents_in_the_same_file_are_not_taken_for_this_ones() {
    let ground = posix();
    let gemini = file(Kind::Gemini, Release::V1510, &ground);
    for kind in [Kind::Claude, Kind::Cursor, Kind::Copilot, Kind::Codex] {
        assert!(!behind(kind, &gemini, &ground.place, true), "{kind:?}");
    }
}

#[test]
fn antigravity_on_windows_counts_with_either_quoting_for_every_past_snapshot() {
    let ground = windows_ground();
    let command = &ground.place.command;
    for (release, old_quote) in [
        (Release::Rc1, true),
        (Release::Rc1, false),
        (Release::V1510, true),
    ] {
        {
            let els = written_quoted(Kind::Antigravity, release, command, true, old_quote);
            let text = render(Kind::Antigravity, "", &els);
            let named = format!("{release:?} old_quote={old_quote}");

            assert!(
                behind(Kind::Antigravity, &text, &ground.place, true),
                "{named}"
            );
            assert_eq!(
                laid_of(
                    Kind::Antigravity,
                    &refreshed(Kind::Antigravity, &text, &ground.place, true).unwrap()
                ),
                laid_of(Kind::Antigravity, &scratch(Kind::Antigravity, &ground)),
                "{named}"
            );
        }
    }
}

#[test]
fn antigravity_with_the_moments_of_today_is_behind_while_it_has_the_old_quote_or_the_old_names() {
    let ground = windows_ground();
    let command = &ground.place.command;
    for (release, old_quote, expected) in [
        (Release::V153Old, true, true),
        (Release::V153Old, false, true),
        (Release::V153, false, false),
    ] {
        let els = written_seconds(
            Kind::Antigravity,
            release,
            command,
            true,
            old_quote,
            old_quote,
        );
        let text = render(Kind::Antigravity, "", &els);

        assert_eq!(
            behind(Kind::Antigravity, &text, &ground.place, true),
            expected,
            "{release:?} old_quote={old_quote}"
        );
    }
}

#[test]
fn antigravity_written_with_the_old_tool_names_is_behind_and_comes_up_with_the_new_ones() {
    for release in [Release::V152, Release::V153Old] {
        for ground in grounds() {
            let old = file(Kind::Antigravity, release, &ground);
            let named = format!("{release:?} {}", ground.named);

            assert!(old.contains("^mcp_tisty_"), "{named}");
            assert!(!old.contains("call_mcp_tool"), "{named}");
            assert!(
                behind(Kind::Antigravity, &old, &ground.place, true),
                "{named}"
            );
            let now = refreshed(Kind::Antigravity, &old, &ground.place, true).expect(&named);

            assert_eq!(
                laid_of(Kind::Antigravity, &now),
                laid_of(
                    Kind::Antigravity,
                    &file(Kind::Antigravity, Release::V153, &ground)
                ),
                "{named}"
            );
            assert!(now.contains("^(call_mcp_tool$|mcp_tisty_)"), "{named}");
            assert!(
                now.contains("^(write_file|write_to_file|run_command)$"),
                "{named}"
            );
            assert!(
                !behind(Kind::Antigravity, &now, &ground.place, true),
                "{named}"
            );
            assert_eq!(
                refreshed(Kind::Antigravity, &now, &ground.place, true),
                None,
                "{named}"
            );
        }
    }
}

#[test]
fn antigravity_with_one_entry_on_the_old_names_among_the_new_ones_is_not_a_layout_ever_written() {
    let ground = posix();
    let mut els = written_in(Kind::Antigravity, Release::V153, &ground);
    let old = written_in(Kind::Antigravity, Release::V153Old, &ground);
    assert_ne!(els[2], old[2]);
    els[2] = old[2].clone();
    let text = render(Kind::Antigravity, "", &els);

    assert!(!behind(Kind::Antigravity, &text, &ground.place, true));
}

#[test]
fn antigravity_quoted_both_ways_in_one_file_is_not_behind() {
    let ground = windows_ground();
    let mut els = written(
        Kind::Antigravity,
        Release::V1511,
        &ground.place.command,
        true,
    );
    let old = written(
        Kind::Antigravity,
        Release::V1510,
        &ground.place.command,
        true,
    );
    els[0] = old[0].clone();
    let text = render(Kind::Antigravity, "", &els);

    assert!(!behind(Kind::Antigravity, &text, &ground.place, true));
}

fn kinds_with_groups(kind: Kind) -> bool {
    !matches!(kind, Kind::Cursor | Kind::Copilot)
}

fn retouches(kind: Kind, ground: &Ground) -> Vec<(&'static str, Els)> {
    let base = || written_in(kind, Release::Rc1, ground);
    let other = |release| written(kind, release, "/other/tisty", false);
    let mut all: Vec<(&'static str, Els)> = Vec::new();

    let mut extra = base();
    tweak(&mut extra, 0, |said| {
        the_run(said)["note"] = json!(true);
    });
    all.push(("an extra field", extra));

    let mut timeout = base();
    tweak(&mut timeout, 0, |said| {
        let one = the_run(said);
        let key = ["timeout", "timeoutSec"]
            .into_iter()
            .find(|key| one.get(key).is_some())
            .unwrap();
        one[key] = json!(99);
    });
    all.push(("a changed timeout", timeout));

    let mut matcher = base();
    let at = matcher
        .iter()
        .position(|(_, said)| said.contains("\"matcher\""))
        .unwrap();
    tweak(&mut matcher, at, |said| {
        let was = said["matcher"].as_str().unwrap().to_string();
        said["matcher"] = json!(format!("{was}|Other"));
    });
    all.push(("a changed matcher", matcher));

    let mut without_matcher = base();
    let at = without_matcher
        .iter()
        .position(|(_, said)| said.contains("\"matcher\""))
        .unwrap();
    tweak(&mut without_matcher, at, |said| {
        said.as_object_mut().unwrap().remove("matcher");
    });
    all.push(("a matcher taken out", without_matcher));

    let mut commented = base();
    commented[0].1 = commented[0].1.replacen('{', "{ /* mine */ ", 1);
    all.push(("a comment inside the entry", commented));

    let mut line_comment = base();
    line_comment[1].1 = line_comment[1].1.replacen(',', ", /* mine */", 1);
    all.push(("a comment between fields", line_comment));

    if kinds_with_groups(kind) {
        let mut shared = base();
        let at = shared
            .iter()
            .position(|(_, said)| said.contains("\"hooks\""))
            .unwrap();
        tweak(&mut shared, at, |said| {
            let mine = json!({ "type": "command", "command": "say done" });
            said["hooks"].as_array_mut().unwrap().push(mine);
        });
        all.push(("a group shared with a hook of the person's", shared));

        let mut before_theirs = base();
        let at = before_theirs
            .iter()
            .position(|(_, said)| said.contains("\"hooks\""))
            .unwrap();
        tweak(&mut before_theirs, at, |said| {
            let mine = json!({ "type": "command", "command": "say done" });
            said["hooks"].as_array_mut().unwrap().insert(0, mine);
        });
        all.push(("a group with theirs ahead of ours", before_theirs));
    }

    let mut subset = base();
    subset.remove(0);
    all.push(("one entry fewer", subset));

    let mut single = base();
    single.truncate(1);
    all.push(("a single entry of the snapshot", single));

    all.push(("every entry of another Tisty", other(Release::Rc1)));

    let mut mixed_tisty = base();
    mixed_tisty[0] = other(Release::Rc1).remove(0);
    all.push(("one entry of another Tisty", mixed_tisty));

    let mut mixed_releases = written_in(kind, Release::V149, ground);
    let shell = written_in(kind, Release::V1510, ground).pop().unwrap();
    mixed_releases.push(shell);
    all.push(("v1.49 entries with a v1.51 shell entry", mixed_releases));

    let mut unknown = base();
    let first = unknown[0].clone();
    unknown.push(first);
    tweak(&mut unknown, 0, |said| {
        let one = the_run(said);
        match one.get("args") {
            Some(_) => one["args"] = json!(["hook", client(kind), "later"]),
            None => {
                let line = one["command"].as_str().unwrap().replace(" start", " later");
                one["command"] = json!(line);
            }
        }
    });
    all.push(("a moment no release wrote", unknown));

    all
}

#[test]
fn a_file_retouched_in_any_way_is_left_alone() {
    for ground in [posix(), windows_ground()] {
        for kind in SIX_KINDS {
            let control = file(kind, Release::Rc1, &ground);
            assert!(
                behind(kind, &control, &ground.place, true),
                "control {kind:?}"
            );

            for (named, els) in retouches(kind, &ground) {
                let text = render(kind, &top_of(kind), &els);
                let said = format!("{named} / {kind:?} / {}", ground.named);

                assert!(!behind(kind, &text, &ground.place, true), "{said}\n{text}");
                assert_eq!(refreshed(kind, &text, &ground.place, true), None, "{said}");
            }
        }
    }
}

#[test]
fn a_retouch_in_the_current_table_is_left_alone_too() {
    let ground = posix();
    for kind in SIX_KINDS {
        let mut els = written_in(kind, Release::V153, &ground);
        tweak(&mut els, 0, |said| {
            the_run(said)["note"] = json!(true);
        });
        let text = render(kind, &top_of(kind), &els);

        assert!(!behind(kind, &text, &ground.place, true), "{kind:?}");
        assert_eq!(
            refreshed(kind, &text, &ground.place, true),
            None,
            "{kind:?}"
        );
    }
}

#[test]
fn codex_and_antigravity_never_wrote_the_first_release_so_it_is_not_taken_for_theirs() {
    let ground = windows_ground();
    for kind in [Kind::Codex, Kind::Antigravity] {
        let old = file(kind, Release::V149, &ground);

        assert!(!behind(kind, &old, &ground.place, true), "{kind:?}");
        assert_eq!(refreshed(kind, &old, &ground.place, true), None, "{kind:?}");
    }
}

#[test]
fn a_file_that_cannot_take_the_current_table_is_left_as_it_is() {
    let ground = posix();
    let mut els = written_in(Kind::Claude, Release::V1510, &ground);
    els.push(("Stop".to_string(), "{ \"hooks\": [ ".to_string()));
    let broken = render(Kind::Claude, "", &els);
    assert_eq!(refreshed(Kind::Claude, &broken, &ground.place, true), None);

    let not_list = "{ \"hooks\": { \"Stop\": 3 } }";
    assert_eq!(refreshed(Kind::Claude, not_list, &ground.place, true), None);
}

fn ordered_of(kind: Kind, text: &str) -> BTreeMap<String, Vec<String>> {
    let doc: Value = serde_json::from_str(text).unwrap();
    doc[root(kind)]
        .as_object()
        .unwrap()
        .iter()
        .map(|(event, list)| {
            let all = list.as_array().unwrap().iter().map(Value::to_string);
            (event.clone(), all.collect())
        })
        .collect()
}

fn normal(said: &str) -> String {
    serde_json::from_str::<Value>(said).unwrap().to_string()
}

fn current_texts(kind: Kind, ground: &Ground) -> Vec<String> {
    written_in(kind, Release::V153, ground)
        .into_iter()
        .map(|(_, said)| said)
        .collect()
}

fn first_copies(all: &[String], current: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for one in all.iter().filter(|one| current.contains(one)) {
        if !kept.contains(one) {
            kept.push(one.clone());
        }
    }
    kept
}

fn with_a_root_after(text: &str, name: &str, said: &str) -> String {
    let open = text.trim_end().strip_suffix('}').unwrap().trim_end();
    format!("{open},\n  \"{name}\": {said}\n}}\n")
}

#[test]
fn a_codex_install_without_shell_keeps_what_the_person_had_and_comes_up_to_date() {
    for ground in [posix(), windows_ground()] {
        let mut els: Els = vec![("SessionStart".to_string(), PERSON_GROUP.to_string())];
        els.extend(written_in(Kind::Codex, Release::Rc1, &ground));
        els.push(("PostToolUse".to_string(), PERSON_GROUP.to_string()));
        let old = render(Kind::Codex, "", &els);
        assert!(
            behind(Kind::Codex, &old, &ground.place, true),
            "{}",
            ground.named
        );

        let now = refreshed(Kind::Codex, &old, &ground.place, true).unwrap();

        let after = ordered_of(Kind::Codex, &now);
        let person = normal(PERSON_GROUP);
        assert_eq!(after["SessionStart"].first(), Some(&person));
        assert_eq!(
            after["PostToolUse"]
                .iter()
                .filter(|one| **one == person)
                .count(),
            1
        );
        assert!(
            after["PostToolUse"]
                .iter()
                .any(|one| one.contains("^Bash$"))
        );
        let mut laid = laid_of(Kind::Codex, &now);
        for list in laid.values_mut() {
            list.retain(|one| *one != person);
        }
        laid.retain(|_, list| !list.is_empty());
        assert_eq!(laid, laid_of(Kind::Codex, &scratch(Kind::Codex, &ground)));
        assert!(!behind(Kind::Codex, &now, &ground.place, true));
    }
}

#[test]
fn entries_already_as_today_keep_their_text_and_order_and_the_rest_is_cut_and_appended() {
    for release in OLDER {
        for ground in grounds() {
            for kind in kinds_of(release) {
                if release == Release::V152
                    && !matches!(kind, Kind::Claude | Kind::Antigravity | Kind::Codex)
                {
                    continue;
                }
                let named = format!("{release:?} {kind:?} {}", ground.named);
                let old = file(*kind, release, &ground);
                let now = refreshed(*kind, &old, &ground.place, true).expect(&named);
                let current = current_texts(*kind, &ground);
                let from = ordered_of(*kind, &old);
                let to = ordered_of(*kind, &now);

                for (event, list) in &from {
                    let kept = first_copies(list, &current);
                    assert!(to[event].starts_with(&kept), "{named} {event}");
                    for one in list.iter().filter(|one| !current.contains(one)) {
                        assert!(!now.contains(one.as_str()), "{named} stale {one}");
                    }
                }
                assert_eq!(
                    laid_of(*kind, &now),
                    laid_of(*kind, &scratch(*kind, &ground)),
                    "{named}"
                );
            }
        }
    }
}

#[test]
fn the_entries_that_were_stale_are_replaced_at_the_end_of_their_lists() {
    let ground = posix();
    for (kind, event) in [
        (Kind::Cursor, "beforeShellExecution"),
        (Kind::Gemini, "BeforeTool"),
        (Kind::Copilot, "preToolUse"),
    ] {
        let old = file(kind, Release::V1511, &ground);
        let stale = ordered_of(kind, &old)[event].clone();

        let now = refreshed(kind, &old, &ground.place, true).unwrap();

        let list = &ordered_of(kind, &now)[event];
        let today = current_texts(kind, &ground);
        assert!(
            stale.iter().all(|one| !now.contains(one.as_str())),
            "{kind:?}"
        );
        assert!(today.contains(list.last().unwrap()), "{kind:?}");
        assert!(list.last().unwrap().contains("before"), "{kind:?}");
    }
}

#[test]
fn a_stale_entry_ahead_of_current_ones_is_cut_and_the_current_ones_stay() {
    let ground = posix();
    let mut els = written_in(Kind::Cursor, Release::V1511, &ground);
    let at = els
        .iter()
        .position(|(event, _)| event == "beforeShellExecution")
        .unwrap();
    let stale = els[at].1.clone();
    els.rotate_left(at);
    let old = render(Kind::Cursor, &top_of(Kind::Cursor), &els);

    let now = refreshed(Kind::Cursor, &old, &ground.place, true).unwrap();

    assert!(!now.contains(&stale), "{now}");
    assert_eq!(
        laid_of(Kind::Cursor, &now),
        laid_of(Kind::Cursor, &scratch(Kind::Cursor, &ground))
    );
}

#[test]
fn copies_collapse_keeping_the_first_one_where_it_stands() {
    let ground = posix();
    for kind in SIX_KINDS {
        let els = written_in(kind, Release::V153, &ground);
        let (event, compact) = els[0].clone();
        let parsed = serde_json::from_str::<Value>(&compact).unwrap();
        let pretty = serde_json::to_string_pretty(&parsed).unwrap();

        let mut pretty_first = vec![(event.clone(), pretty.clone())];
        pretty_first.extend(els.clone());
        let old = render(kind, &top_of(kind), &pretty_first);
        let now = refreshed(kind, &old, &ground.place, true).unwrap();
        assert!(now.contains(&pretty), "{kind:?} first copy kept");
        assert!(!now.contains(&compact), "{kind:?} second copy cut");
        assert_eq!(ordered_of(kind, &now)[&event][0], normal(&compact));
        assert_eq!(
            laid_of(kind, &now),
            laid_of(kind, &scratch(kind, &ground)),
            "{kind:?}"
        );

        let mut compact_first = els.clone();
        compact_first.push((event.clone(), pretty.clone()));
        let old = render(kind, &top_of(kind), &compact_first);
        let now = refreshed(kind, &old, &ground.place, true).unwrap();
        assert!(now.contains(&compact), "{kind:?} first copy kept");
        assert!(!now.contains(&pretty), "{kind:?} second copy cut");
    }
}

#[test]
fn the_antigravity_root_stays_where_it_was_in_the_file() {
    let ground = windows_ground();
    let theirs = "{ \"Stop\": [ { \"command\": \"say done\" } ] }";

    let first = render(
        Kind::Antigravity,
        &format!("  \"mine\": {theirs},\n"),
        &written_in(Kind::Antigravity, Release::Rc1, &ground),
    );
    let now = refreshed(Kind::Antigravity, &first, &ground.place, true).unwrap();
    assert!(now.starts_with("{\n  \"mine\": "), "{now}");
    assert!(
        now.find("\"mine\"").unwrap() < now.find("\"tisty\"").unwrap(),
        "{now}"
    );

    let rendered = render(
        Kind::Antigravity,
        "",
        &written_in(Kind::Antigravity, Release::Rc1, &ground),
    );
    let last = with_a_root_after(&rendered, "mine", theirs);
    let now = refreshed(Kind::Antigravity, &last, &ground.place, true).unwrap();
    assert!(
        now.find("\"tisty\"").unwrap() < now.find("\"mine\"").unwrap(),
        "{now}"
    );
    assert!(now.contains(theirs), "{now}");
}

#[test]
fn a_file_the_person_runs_in_a_way_of_their_own_is_never_refreshed() {
    let ground = posix();
    let old = render(
        Kind::Antigravity,
        "",
        &written_in(Kind::Antigravity, Release::Rc1, &ground),
    );
    assert!(behind(Kind::Antigravity, &old, &ground.place, true));
    let other = "{ \"Stop\": [ { \"command\": \"/x/tisty hook antigravity stop\" } ] }";
    let apart = with_a_root_after(&old, "other", other);

    assert!(behind(Kind::Antigravity, &apart, &ground.place, true));
    assert_eq!(
        refreshed(Kind::Antigravity, &apart, &ground.place, true),
        None
    );
}

fn timeouts_of(kind: Kind, text: &str) -> Vec<u64> {
    let doc: Value = serde_json::from_str(text).unwrap();
    let mut found = Vec::new();
    collect_timeouts(kind, &doc[root(kind)], &mut found);
    found
}

fn collect_timeouts(kind: Kind, value: &Value, found: &mut Vec<u64>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                match (key.as_str(), inner.as_u64()) {
                    ("timeout" | "timeoutSec", Some(n)) => {
                        let n = if matches!(kind, Kind::Gemini | Kind::Qwen) {
                            n / 1_000
                        } else {
                            n
                        };
                        found.push(n);
                    }
                    _ => collect_timeouts(kind, inner, found),
                }
            }
        }
        Value::Array(list) => list
            .iter()
            .for_each(|one| collect_timeouts(kind, one, found)),
        _ => {}
    }
}

#[test]
fn the_short_timeouts_of_the_release_candidate_come_up_to_ten_seconds_and_start_stays_at_fifteen() {
    for ground in grounds() {
        for kind in SIX_KINDS {
            let old = file(kind, Release::V1512, &ground);
            let named = format!("{kind:?} {}", ground.named);

            assert!(behind(kind, &old, &ground.place, true), "{named}");
            let now = refreshed(kind, &old, &ground.place, true).expect(&named);

            let mut seconds = timeouts_of(kind, &now);
            seconds.sort();
            assert_eq!(seconds.iter().filter(|n| **n == 15).count(), 1, "{named}");
            assert!(
                seconds.iter().all(|n| *n == 10 || *n == 15),
                "{named} {seconds:?}"
            );
            assert_eq!(
                laid_of(kind, &now),
                laid_of(kind, &scratch(kind, &ground)),
                "{named}"
            );
            assert_eq!(refreshed(kind, &now, &ground.place, true), None, "{named}");
        }
    }
}

#[test]
fn the_release_candidate_with_a_hook_of_the_person_keeps_it_byte_for_byte_when_the_seconds_come_up()
{
    for ground in [posix(), windows_ground()] {
        for kind in SIX_KINDS {
            let (top, mut els, raw) = person_in(kind);
            els.extend(written_in(kind, Release::V1512, &ground));
            let old = render(kind, &top, &els);
            let named = format!("{kind:?} {}", ground.named);

            let now = refreshed(kind, &old, &ground.place, true).expect(&named);

            assert!(now.starts_with(&format!("{{\n{top}")), "{named}\n{now}");
            assert_eq!(now.matches("say done").count(), 1, "{named}\n{now}");
            assert!(now.contains(raw), "{named}\n{now}");
            assert!(
                timeouts_of(kind, &now).iter().all(|n| *n == 10 || *n == 15),
                "{named}"
            );
            assert!(!behind(kind, &now, &ground.place, true), "{named}");
        }
    }
}

#[test]
fn a_timeout_the_person_changed_by_hand_is_not_refreshed() {
    let ground = posix();
    for kind in SIX_KINDS {
        let mut els = written_in(kind, Release::V1512, &ground);
        let at = els
            .iter()
            .position(|(_, said)| said.contains("before"))
            .unwrap();
        tweak(&mut els, at, |said| {
            let run = the_run(said);
            let key = if kind == Kind::Copilot {
                "timeoutSec"
            } else {
                "timeout"
            };
            let by = if kind == Kind::Gemini { 1_000 } else { 1 };
            run[key] = json!(7 * by);
        });
        let text = render(kind, &top_of(kind), &els);
        let named = format!("{kind:?}");

        assert!(!behind(kind, &text, &ground.place, true), "{named}");
        assert_eq!(refreshed(kind, &text, &ground.place, true), None, "{named}");
    }
}

const RC_ONLY: [Kind; 3] = [Kind::Qwen, Kind::Factory, Kind::Devin];

fn shorten(kind: Kind, value: &mut Value) {
    match value {
        Value::Object(map) => {
            let said = map.get("command").and_then(Value::as_str).unwrap_or("");
            let seconds = match said {
                said if said.ends_with(" start") => 15,
                said if said.ends_with(" before") => 3,
                _ => 5,
            };
            let by = if kind == Kind::Qwen { 1_000 } else { 1 };
            if map.get("timeout").is_some_and(Value::is_number) {
                map.insert("timeout".to_string(), json!(seconds * by));
            }
            map.values_mut().for_each(|inner| shorten(kind, inner));
        }
        Value::Array(list) => list.iter_mut().for_each(|one| shorten(kind, one)),
        _ => {}
    }
}

fn hooks_of(kind: Kind, doc: &Value) -> Value {
    match kind {
        Kind::Factory => {
            let mut flat = doc.clone();
            flat.as_object_mut().unwrap().remove("mine");
            flat
        }
        _ => doc["hooks"].clone(),
    }
}

fn the_events_of(kind: Kind, doc: &mut Value) -> &mut Value {
    match kind {
        Kind::Factory => doc,
        _ => &mut doc["hooks"],
    }
}

#[test]
fn qwen_factory_and_devin_with_the_short_seconds_of_the_release_candidate_come_up_to_ten_and_keep_what_is_not_tistys()
 {
    for ground in [posix(), windows_ground()] {
        for kind in RC_ONLY {
            let named = format!("{kind:?} {}", ground.named);
            let fresh: Value = serde_json::from_str(&scratch(kind, &ground)).unwrap();
            let foreign: Value = serde_json::from_str(PERSON_GROUP).unwrap();

            // The release candidate wrote no skill entries, so the old file is the quiet layout.
            let quiet = with_skill_use(kind, "", &ground.place, false).unwrap();
            let mut old: Value = serde_json::from_str(&quiet).unwrap();
            the_events_of(kind, &mut old)["Stop"]
                .as_array_mut()
                .unwrap()
                .push(foreign.clone());
            the_events_of(kind, &mut old)["Notification"] = json!([foreign.clone()]);
            old["model"] = json!("opus");
            old["mine"] = json!({ "keep": [1, 2, 3] });
            shorten(kind, &mut old);
            let text = serde_json::to_string_pretty(&old).unwrap();

            let mut shorts = timeouts_of_value(kind, &old);
            shorts.sort();
            assert!(
                shorts.contains(&3) && shorts.contains(&5),
                "{named} {shorts:?}"
            );
            assert!(behind(kind, &text, &ground.place, true), "{named}");
            let now_text = refreshed(kind, &text, &ground.place, true).expect(&named);
            let now: Value = serde_json::from_str(&now_text).unwrap();

            let mut seconds = timeouts_of_value(kind, &now);
            seconds.sort();
            assert_eq!(seconds.iter().filter(|n| **n == 15).count(), 1, "{named}");
            assert!(
                seconds.iter().all(|n| *n == 10 || *n == 15),
                "{named} {seconds:?}"
            );
            assert_eq!(now["model"], "opus", "{named}");
            assert_eq!(now["mine"], old["mine"], "{named}");
            let mut left = now.clone();
            let events = the_events_of(kind, &mut left);
            assert_eq!(events["Notification"], json!([foreign.clone()]), "{named}");
            assert_eq!(
                events["Stop"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|one| **one == foreign)
                    .count(),
                1,
                "{named}"
            );
            assert_eq!(now_text.matches("say done").count(), 2, "{named}");
            assert!(!behind(kind, &now_text, &ground.place, true), "{named}");
            assert_eq!(
                refreshed(kind, &now_text, &ground.place, true),
                None,
                "{named}"
            );

            let mut ours = now.clone();
            let events = the_events_of(kind, &mut ours);
            events.as_object_mut().unwrap().remove("Notification");
            events["Stop"]
                .as_array_mut()
                .unwrap()
                .retain(|one| *one != foreign);
            ours.as_object_mut().unwrap().remove("model");
            ours.as_object_mut().unwrap().remove("mine");
            assert_eq!(hooks_of(kind, &ours), hooks_of(kind, &fresh), "{named}");
        }
    }
}

fn timeouts_of_value(kind: Kind, doc: &Value) -> Vec<u64> {
    let mut found = Vec::new();
    collect_timeouts(kind, &hooks_of(kind, doc), &mut found);
    found
}

const PERSON_EXPANSION: &str = r#"{ "hooks": [ { "type": "command", "command": "say typed" } ] }"#;

fn full_file(ground: &Ground) -> String {
    file(Kind::Claude, Release::V153, ground)
}

fn quiet_file(ground: &Ground) -> String {
    file(Kind::Claude, Release::V152, ground)
}

fn with_person_first(ground: &Ground, release: Release) -> String {
    let mut els: Els = vec![(
        "UserPromptExpansion".to_string(),
        PERSON_EXPANSION.to_string(),
    )];
    els.extend(written_in(Kind::Claude, release, ground));
    render(Kind::Claude, "", &els)
}

fn skill_entries_in(text: &str) -> usize {
    text.matches("\"skill\"").count() + text.matches("\"typed\"").count()
}

#[test]
fn what_the_builder_writes_for_a_quiet_install_is_what_tisty_writes_with_skill_use_off() {
    for ground in grounds() {
        let quiet = with_skill_use(Kind::Claude, "", &ground.place, false).unwrap();
        assert_eq!(
            laid_of(Kind::Claude, &quiet),
            laid_of(Kind::Claude, &quiet_file(&ground)),
            "{}",
            ground.named
        );
        assert_eq!(skill_entries_in(&quiet), 0, "{quiet}");
        assert!(!quiet.contains("UserPromptExpansion"), "{quiet}");
    }
}

#[test]
fn a_full_current_file_with_skill_use_off_is_behind_and_comes_to_the_quiet_layout() {
    for ground in grounds() {
        let full = full_file(&ground);
        let named = ground.named;
        assert!(behind(Kind::Claude, &full, &ground.place, false), "{named}");

        let now = refreshed(Kind::Claude, &full, &ground.place, false).expect(named);

        assert_eq!(
            laid_of(Kind::Claude, &now),
            laid_of(Kind::Claude, &quiet_file(&ground)),
            "{named}\n{now}"
        );
        assert!(!now.contains("UserPromptExpansion"), "{named}\n{now}");
        assert!(!behind(Kind::Claude, &now, &ground.place, false), "{named}");
        assert_eq!(refreshed(Kind::Claude, &now, &ground.place, false), None);
    }
}

#[test]
fn a_full_current_file_with_skill_use_on_is_not_behind() {
    for ground in grounds() {
        let full = full_file(&ground);
        assert!(!behind(Kind::Claude, &full, &ground.place, true));
        assert_eq!(refreshed(Kind::Claude, &full, &ground.place, true), None);
    }
}

#[test]
fn a_quiet_file_with_skill_use_off_is_not_behind() {
    for ground in grounds() {
        let quiet = quiet_file(&ground);
        assert!(!behind(Kind::Claude, &quiet, &ground.place, false));
        assert_eq!(refreshed(Kind::Claude, &quiet, &ground.place, false), None);
    }
}

#[test]
fn a_quiet_file_with_skill_use_back_on_is_behind_and_comes_to_the_full_layout() {
    for ground in grounds() {
        let quiet = quiet_file(&ground);
        let named = ground.named;
        assert!(behind(Kind::Claude, &quiet, &ground.place, true), "{named}");

        let now = refreshed(Kind::Claude, &quiet, &ground.place, true).expect(named);

        assert_eq!(
            laid_of(Kind::Claude, &now),
            laid_of(Kind::Claude, &full_file(&ground)),
            "{named}\n{now}"
        );
        assert!(!behind(Kind::Claude, &now, &ground.place, true), "{named}");
        assert_eq!(refreshed(Kind::Claude, &now, &ground.place, true), None);
    }
}

#[test]
fn on_off_on_ends_with_the_layout_it_began_with() {
    for ground in grounds() {
        let full = full_file(&ground);
        let off = refreshed(Kind::Claude, &full, &ground.place, false).unwrap();
        let on = refreshed(Kind::Claude, &off, &ground.place, true).unwrap();

        assert_eq!(
            laid_of(Kind::Claude, &on),
            laid_of(Kind::Claude, &full),
            "{}",
            ground.named
        );
    }
}

#[test]
fn an_older_release_with_skill_use_off_lands_on_the_quiet_layout() {
    for release in OLDER {
        for ground in grounds() {
            let old = file(Kind::Claude, release, &ground);
            let named = format!("{release:?} {}", ground.named);
            if release == Release::V152 {
                assert!(!behind(Kind::Claude, &old, &ground.place, false), "{named}");
                continue;
            }
            assert!(behind(Kind::Claude, &old, &ground.place, false), "{named}");

            let now = refreshed(Kind::Claude, &old, &ground.place, false).expect(&named);

            assert_eq!(
                laid_of(Kind::Claude, &now),
                laid_of(Kind::Claude, &quiet_file(&ground)),
                "{named}\n{now}"
            );
            assert_eq!(skill_entries_in(&now), 0, "{named}\n{now}");
            assert!(!behind(Kind::Claude, &now, &ground.place, false), "{named}");
        }
    }
}

#[test]
fn an_older_release_with_skill_use_on_lands_on_the_full_layout() {
    for release in OLDER {
        for ground in grounds() {
            let old = file(Kind::Claude, release, &ground);
            let named = format!("{release:?} {}", ground.named);

            let now = refreshed(Kind::Claude, &old, &ground.place, true).expect(&named);

            assert_eq!(
                laid_of(Kind::Claude, &now),
                laid_of(Kind::Claude, &full_file(&ground)),
                "{named}\n{now}"
            );
        }
    }
}

#[test]
fn a_persons_own_hook_under_user_prompt_expansion_stays_byte_for_byte_turning_skill_use_off() {
    let ground = posix();
    let full = with_person_first(&ground, Release::V153);
    assert!(!behind(Kind::Claude, &full, &ground.place, true));

    let now = refreshed(Kind::Claude, &full, &ground.place, false).unwrap();

    assert!(now.contains(PERSON_EXPANSION), "{now}");
    assert_eq!(
        ordered_of(Kind::Claude, &now)["UserPromptExpansion"],
        vec![normal(PERSON_EXPANSION)],
        "{now}"
    );
    assert_eq!(skill_entries_in(&now), 0, "{now}");
    assert!(!behind(Kind::Claude, &now, &ground.place, false));
}

#[test]
fn a_persons_own_hook_under_user_prompt_expansion_stays_byte_for_byte_turning_skill_use_on() {
    let ground = posix();
    let quiet = with_person_first(&ground, Release::V152);
    assert!(behind(Kind::Claude, &quiet, &ground.place, true));

    let now = refreshed(Kind::Claude, &quiet, &ground.place, true).unwrap();

    assert!(now.contains(PERSON_EXPANSION), "{now}");
    let list = &ordered_of(Kind::Claude, &now)["UserPromptExpansion"];
    assert_eq!(list.len(), 2, "{now}");
    assert_eq!(list[0], normal(PERSON_EXPANSION));
    assert!(list[1].contains("\"typed\""), "{now}");
    assert!(!behind(Kind::Claude, &now, &ground.place, true));
}

#[test]
fn a_persons_hook_and_tistys_in_a_fresh_install_with_skill_use_off_leave_no_skill_entries() {
    let ground = posix();
    let theirs = format!(
        "{{\n  \"hooks\": {{\n    \"UserPromptExpansion\": [\n      {PERSON_EXPANSION}\n    ]\n  }}\n}}\n"
    );

    let now = with_skill_use(Kind::Claude, &theirs, &ground.place, false).unwrap();

    assert!(now.contains(PERSON_EXPANSION), "{now}");
    assert_eq!(skill_entries_in(&now), 0, "{now}");
    assert_eq!(
        ordered_of(Kind::Claude, &now)["UserPromptExpansion"],
        vec![normal(PERSON_EXPANSION)]
    );
}

#[test]
fn taking_tistys_hooks_away_removes_both_skill_entries() {
    for ground in grounds() {
        let full = full_file(&ground);
        assert_eq!(skill_entries_in(&full), 2, "{}", ground.named);

        for gone in [
            without(Kind::Claude, &full),
            taken_away(Kind::Claude, &full, None),
        ] {
            let gone = gone.expect(ground.named);
            assert_eq!(skill_entries_in(&gone), 0, "{}\n{gone}", ground.named);
            assert!(!gone.contains("claude-code"), "{}\n{gone}", ground.named);
            assert!(
                !gone.contains("UserPromptExpansion"),
                "{}\n{gone}",
                ground.named
            );
        }
    }
}

#[test]
fn taking_tistys_hooks_away_leaves_a_persons_hook_under_user_prompt_expansion() {
    let ground = posix();
    let full = with_person_first(&ground, Release::V153);

    let gone = without(Kind::Claude, &full).unwrap();

    assert!(gone.contains(PERSON_EXPANSION), "{gone}");
    assert!(!gone.contains("claude-code"), "{gone}");
    assert_eq!(
        ordered_of(Kind::Claude, &gone)["UserPromptExpansion"],
        vec![normal(PERSON_EXPANSION)]
    );
}

const NOT_LISTS: [&str; 2] = ["{}", "\"x\""];

fn with_expansion_of(ground: &Ground, release: Release, held: &str) -> String {
    file(Kind::Claude, release, ground).replacen(
        "\"hooks\": {
",
        &format!(
            "\"hooks\": {{
    \"UserPromptExpansion\": {held},
"
        ),
        1,
    )
}

fn laid_without_expansion(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut doc: Value = serde_json::from_str(text).unwrap();
    doc["hooks"]
        .as_object_mut()
        .unwrap()
        .remove("UserPromptExpansion");
    laid_of(Kind::Claude, &doc.to_string())
}

#[test]
fn a_user_prompt_expansion_that_is_not_a_list_stays_byte_for_byte_and_gets_no_skill_entry() {
    let ground = posix();
    for held in NOT_LISTS {
        let theirs =
            format!("{{\n  \"hooks\": {{\n    \"UserPromptExpansion\": {held}\n  }}\n}}\n");

        let now = with_skill_use(Kind::Claude, &theirs, &ground.place, true).expect(held);

        assert!(
            now.contains(&format!("\"UserPromptExpansion\": {held}")),
            "{held}\n{now}"
        );
        assert_eq!(skill_entries_in(&now), 0, "{held}\n{now}");
        assert!(!now.contains("^Skill$"), "{held}\n{now}");
        assert!(now.contains("claude-code"), "{held}\n{now}");
        assert_eq!(
            laid_without_expansion(&now),
            laid_of(Kind::Claude, &quiet_file(&ground)),
            "{held}
{now}"
        );
    }
}

#[test]
fn an_older_release_with_a_user_prompt_expansion_that_is_not_a_list_comes_up_to_date_without_touching_it()
 {
    let ground = posix();
    for held in NOT_LISTS {
        for release in OLDER.into_iter().filter(|one| *one != Release::V152) {
            let named = format!("{held} {release:?}");
            let old = with_expansion_of(&ground, release, held);
            assert!(behind(Kind::Claude, &old, &ground.place, true), "{named}");

            let now = refreshed(Kind::Claude, &old, &ground.place, true).expect(&named);

            assert!(
                now.contains(&format!("\"UserPromptExpansion\": {held}")),
                "{named}
{now}"
            );
            assert_eq!(
                skill_entries_in(&now),
                0,
                "{named}
{now}"
            );
            assert!(
                !now.contains("^Skill$"),
                "{named}
{now}"
            );
            assert_eq!(
                laid_without_expansion(&now),
                laid_of(Kind::Claude, &quiet_file(&ground)),
                "{named}
{now}"
            );
            assert!(!behind(Kind::Claude, &now, &ground.place, true), "{named}");
            assert_eq!(refreshed(Kind::Claude, &now, &ground.place, true), None);
        }
    }
}

const SKILL_KINDS: [Kind; 3] = [Kind::Gemini, Kind::Qwen, Kind::Copilot];

// What Tisty wrote for these agents before they had skill entries is what it writes with skill use off.
fn before_skill_entries(kind: Kind, ground: &Ground) -> String {
    with_skill_use(kind, "", &ground.place, false).unwrap()
}

fn with_skill_entries(kind: Kind, ground: &Ground) -> String {
    with_skill_use(kind, "", &ground.place, true).unwrap()
}

fn skill_moments_in(text: &str) -> usize {
    text.matches("skill").count() + text.matches("typed").count()
}

fn client_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Gemini => "gemini-cli",
        Kind::Qwen => "qwen",
        Kind::Copilot => "copilot",
        _ => unreachable!(),
    }
}

fn entries_in(kind: Kind, text: &str) -> usize {
    ordered_of(kind, text).values().map(Vec::len).sum()
}

#[test]
fn gemini_qwen_and_copilot_write_their_skill_entries_only_with_skill_use_on() {
    let wanted = [(Kind::Gemini, 1), (Kind::Qwen, 2), (Kind::Copilot, 2)];
    for (kind, skills) in wanted {
        for ground in grounds() {
            let named = format!("{kind:?} {}", ground.named);
            let full = with_skill_entries(kind, &ground);
            let quiet = before_skill_entries(kind, &ground);

            assert_eq!(
                entries_in(kind, &full),
                entries_in(kind, &quiet) + skills,
                "{named}"
            );
            assert_eq!(skill_moments_in(&quiet), 0, "{named}\n{quiet}");
            assert!(skill_moments_in(&full) > 0, "{named}\n{full}");
        }
    }
}

#[test]
fn an_install_from_before_the_skill_entries_is_behind_with_skill_use_on_and_comes_up_to_date() {
    for kind in SKILL_KINDS {
        for ground in grounds() {
            let named = format!("{kind:?} {}", ground.named);
            let old = before_skill_entries(kind, &ground);
            assert!(behind(kind, &old, &ground.place, true), "{named}");

            let now = refreshed(kind, &old, &ground.place, true).expect(&named);

            assert_eq!(now, with_skill_entries(kind, &ground), "{named}");
            assert!(!behind(kind, &now, &ground.place, true), "{named}");
            assert_eq!(refreshed(kind, &now, &ground.place, true), None, "{named}");
        }
    }
}

#[test]
fn an_install_from_before_the_skill_entries_stays_put_with_skill_use_off() {
    for kind in SKILL_KINDS {
        for ground in grounds() {
            let named = format!("{kind:?} {}", ground.named);
            let old = before_skill_entries(kind, &ground);

            assert!(!behind(kind, &old, &ground.place, false), "{named}");
            assert_eq!(refreshed(kind, &old, &ground.place, false), None, "{named}");
        }
    }
}

#[test]
fn an_install_with_the_skill_entries_loses_them_when_skill_use_goes_off() {
    for kind in SKILL_KINDS {
        for ground in grounds() {
            let named = format!("{kind:?} {}", ground.named);
            let full = with_skill_entries(kind, &ground);
            assert!(behind(kind, &full, &ground.place, false), "{named}");
            assert!(!behind(kind, &full, &ground.place, true), "{named}");

            let now = refreshed(kind, &full, &ground.place, false).expect(&named);

            assert_eq!(now, before_skill_entries(kind, &ground), "{named}");
            assert_eq!(skill_moments_in(&now), 0, "{named}\n{now}");
            assert!(!behind(kind, &now, &ground.place, false), "{named}");
        }
    }
}

#[test]
fn on_off_on_ends_with_the_same_bytes_for_gemini_qwen_and_copilot() {
    for kind in SKILL_KINDS {
        for ground in grounds() {
            let full = with_skill_entries(kind, &ground);
            let off = refreshed(kind, &full, &ground.place, false).unwrap();
            let on = refreshed(kind, &off, &ground.place, true).unwrap();

            assert_eq!(on, full, "{kind:?} {}", ground.named);
        }
    }
}

#[test]
fn taking_tistys_hooks_away_removes_the_skill_entries_of_gemini_qwen_and_copilot() {
    for kind in SKILL_KINDS {
        let ground = posix();
        let full = with_skill_entries(kind, &ground);

        for gone in [without(kind, &full), taken_away(kind, &full, None)] {
            let gone = gone.expect("gone");
            assert_eq!(skill_moments_in(&gone), 0, "{kind:?}\n{gone}");
            assert!(!gone.contains(client_of(kind)), "{kind:?}\n{gone}");
        }
    }
}

#[test]
fn a_qwen_user_prompt_expansion_that_is_not_a_list_stays_byte_for_byte_and_gets_no_skill_entry() {
    let ground = posix();
    for held in NOT_LISTS {
        let theirs =
            format!("{{\n  \"hooks\": {{\n    \"UserPromptExpansion\": {held}\n  }}\n}}\n");

        let now = with_skill_use(Kind::Qwen, &theirs, &ground.place, true).expect(held);

        assert!(
            now.contains(&format!("\"UserPromptExpansion\": {held}")),
            "{held}\n{now}"
        );
        assert!(!now.contains("qwen skill"), "{held}\n{now}");
        assert!(!now.contains("qwen typed"), "{held}\n{now}");
        assert!(now.contains("qwen start"), "{held}\n{now}");

        let mut rest: Value = serde_json::from_str(&now).unwrap();
        rest["hooks"]
            .as_object_mut()
            .unwrap()
            .remove("UserPromptExpansion");
        let quiet = before_skill_entries(Kind::Qwen, &ground);
        assert_eq!(
            rest,
            serde_json::from_str::<Value>(&quiet).unwrap(),
            "{held}"
        );
    }
}

#[test]
fn a_qwen_install_from_before_with_a_user_prompt_expansion_that_is_not_a_list_comes_up_to_date_without_touching_it()
 {
    let ground = posix();
    for held in NOT_LISTS {
        let quiet = before_skill_entries(Kind::Qwen, &ground).replacen(
            "\"hooks\": {\n",
            &format!("\"hooks\": {{\n    \"UserPromptExpansion\": {held},\n"),
            1,
        );
        assert!(quiet.contains(held), "{held}\n{quiet}");

        let now = refreshed(Kind::Qwen, &quiet, &ground.place, true);

        // Nothing is behind: without the typed entry the skill entry alone is not written either.
        assert_eq!(now, None, "{held}");
        assert!(!behind(Kind::Qwen, &quiet, &ground.place, true), "{held}");
    }
}

#[test]
fn a_persons_own_qwen_hook_under_user_prompt_expansion_stays_beside_ours() {
    let ground = posix();
    let theirs = format!(
        "{{\n  \"hooks\": {{\n    \"UserPromptExpansion\": [\n      {PERSON_EXPANSION}\n    ]\n  }}\n}}\n"
    );

    let on = with_skill_use(Kind::Qwen, &theirs, &ground.place, true).unwrap();
    let off = with_skill_use(Kind::Qwen, &theirs, &ground.place, false).unwrap();

    let list = &ordered_of(Kind::Qwen, &on)["UserPromptExpansion"];
    assert_eq!(list.len(), 2, "{on}");
    assert_eq!(list[0], normal(PERSON_EXPANSION));
    assert_eq!(
        ordered_of(Kind::Qwen, &off)["UserPromptExpansion"],
        vec![normal(PERSON_EXPANSION)]
    );
    let back = refreshed(Kind::Qwen, &on, &ground.place, false).unwrap();
    assert_eq!(back, off);
}

fn typed_entries_in(_kind: Kind, text: &str) -> usize {
    text.matches(r#""typed""#).count() + text.matches("hook codex typed").count()
}

#[test]
fn an_old_copilot_install_with_the_skill_tool_and_no_typed_entry_is_behind_and_gains_it() {
    for ground in grounds() {
        let named = format!("Copilot {}", ground.named);
        let old = file(Kind::Copilot, Release::V153Skill, &ground);
        assert_eq!(typed_entries_in(Kind::Copilot, &old), 0, "{named}");
        assert!(old.contains("^skill$"), "{named} {old}");
        assert!(behind(Kind::Copilot, &old, &ground.place, true), "{named}");

        let now = refreshed(Kind::Copilot, &old, &ground.place, true).expect(&named);

        assert_eq!(typed_entries_in(Kind::Copilot, &now), 1, "{named}");
        assert_eq!(
            laid_of(Kind::Copilot, &now),
            laid_of(Kind::Copilot, &scratch(Kind::Copilot, &ground)),
            "{named}"
        );
        assert!(!behind(Kind::Copilot, &now, &ground.place, true), "{named}");
        assert_eq!(
            refreshed(Kind::Copilot, &now, &ground.place, true),
            None,
            "{named}"
        );
    }
}

#[test]
fn an_old_copilot_install_is_not_given_the_typed_entry_with_skill_use_off() {
    for ground in grounds() {
        let named = format!("Copilot {}", ground.named);
        let old = file(Kind::Copilot, Release::V153Skill, &ground);

        let now = refreshed(Kind::Copilot, &old, &ground.place, false).expect(&named);

        assert_eq!(typed_entries_in(Kind::Copilot, &now), 0, "{named}");
        assert_eq!(skill_moments_in(&now), 0, "{named}\n{now}");
        assert!(
            !behind(Kind::Copilot, &now, &ground.place, false),
            "{named}"
        );
    }
}

#[test]
fn an_old_codex_install_gains_the_typed_entry_only_with_skill_use_on() {
    for ground in grounds() {
        let named = format!("Codex {}", ground.named);
        let old = file(Kind::Codex, Release::V152, &ground);
        assert_eq!(typed_entries_in(Kind::Codex, &old), 0, "{named}");

        assert!(behind(Kind::Codex, &old, &ground.place, true), "{named}");
        let on = refreshed(Kind::Codex, &old, &ground.place, true).expect(&named);
        assert_eq!(typed_entries_in(Kind::Codex, &on), 1, "{named}\n{on}");
        assert_eq!(
            laid_of(Kind::Codex, &on),
            laid_of(Kind::Codex, &scratch(Kind::Codex, &ground)),
            "{named}"
        );

        assert!(!behind(Kind::Codex, &old, &ground.place, false), "{named}");
        assert_eq!(
            refreshed(Kind::Codex, &old, &ground.place, false),
            None,
            "{named}"
        );
    }
}

#[test]
fn codex_and_copilot_lose_the_typed_entry_when_skill_use_goes_off() {
    for kind in [Kind::Codex, Kind::Copilot] {
        for ground in grounds() {
            let named = format!("{kind:?} {}", ground.named);
            let full = file(kind, Release::V153, &ground);
            assert_eq!(typed_entries_in(kind, &full), 1, "{named}");

            let now = refreshed(kind, &full, &ground.place, false).expect(&named);

            assert_eq!(typed_entries_in(kind, &now), 0, "{named}");
            assert!(!behind(kind, &now, &ground.place, false), "{named}");
        }
    }
}
