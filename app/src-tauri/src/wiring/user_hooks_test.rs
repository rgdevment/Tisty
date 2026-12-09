use std::path::Path;

use super::*;
use crate::wiring::places::Os;

fn place(home: &Path) -> Place {
    Place {
        distro: None,
        os: Os::Linux,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: Vec::new(),
        command: "/opt/tisty".to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

const GUARD: Hook = Hook {
    name: "guard.sh",
    event: Event::BeforeTool,
    tools: Tools::Shell,
    timeout: 5,
    wsl: None,
};

#[test]
fn a_users_hook_never_reads_as_tistys_own_and_the_other_way_round() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for kind in KINDS {
        let own = hooks::with(kind, "", &here).unwrap();
        let both = with(kind, &own, &here, &GUARD).unwrap();
        assert!(
            hooks::hooked(kind, &both) && !hooks::apart(kind, &both),
            "{kind:?}"
        );
        let own_gone = hooks::without(kind, &both).unwrap();
        assert!(
            standing_in(kind, &own_gone, &here, GUARD.name).present,
            "{kind:?}"
        );
        let user_gone = without(kind, &both, GUARD.name).unwrap();
        assert!(
            !standing_in(kind, &user_gone, &here, GUARD.name).present,
            "{kind:?}"
        );
        assert!(hooks::hooked(kind, &user_gone), "{kind:?}");
    }
}

const KINDS: [Kind; 9] = [
    Kind::Claude,
    Kind::Codex,
    Kind::Cursor,
    Kind::Copilot,
    Kind::Antigravity,
    Kind::Gemini,
    Kind::Qwen,
    Kind::Factory,
    Kind::Devin,
];

const NAMES: [&str; 11] = [
    "guard.sh",
    "a.sh",
    "a.sh.py",
    "claude-code.sh",
    "codex.sh",
    "cursor.sh",
    "copilot.sh",
    "antigravity.sh",
    "gemini-cli.sh",
    "qwen.sh",
    "factory.sh",
];

const MOMENTS: [(Event, Tools); 4] = [
    (Event::Start, Tools::Any),
    (Event::BeforeTool, Tools::Shell),
    (Event::AfterTool, Tools::Write),
    (Event::Stop, Tools::Any),
];

fn hook(name: &str, at: usize) -> Hook<'_> {
    let (event, tools) = MOMENTS[at % MOMENTS.len()];
    Hook {
        name,
        event,
        tools,
        timeout: 5,
        wsl: None,
    }
}

fn all_registered(kind: Kind, here: &Place) -> String {
    let mut text = hooks::with(kind, "", here).unwrap();
    for (at, name) in NAMES.iter().enumerate() {
        text =
            with(kind, &text, here, &hook(name, at)).unwrap_or_else(|| panic!("{kind:?} {name}"));
    }
    text
}

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn hooks_named_like_a_client_or_like_each_others_start_never_read_as_each_other_or_as_tistys() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for kind in KINDS {
        let own_only = hooks::with(kind, "", &here).unwrap();
        let text = all_registered(kind, &here);
        assert!(
            hooks::hooked(kind, &text) && !hooks::apart(kind, &text),
            "{kind:?}"
        );
        for name in NAMES {
            let seen = standing_in(kind, &text, &here, name);
            assert!(seen.present && !seen.apart, "{kind:?} {name}");
        }
        let mut left = text.clone();
        for (at, name) in NAMES.iter().enumerate() {
            left = without(kind, &left, name).unwrap();
            assert!(
                !standing_in(kind, &left, &here, name).present,
                "{kind:?} {name}"
            );
            for later in &NAMES[at + 1..] {
                assert!(
                    standing_in(kind, &left, &here, later).present,
                    "{kind:?} {later}"
                );
            }
            assert!(hooks::hooked(kind, &left), "{kind:?} {name}");
        }
        assert_eq!(parsed(&left), parsed(&own_only), "{kind:?}");

        let own_gone = hooks::without(kind, &text).unwrap();
        assert!(!hooks::hooked(kind, &own_gone), "{kind:?}");
        for name in NAMES {
            assert!(
                standing_in(kind, &own_gone, &here, name).present,
                "{kind:?} {name}"
            );
        }
        let back = hooks::with(kind, &own_gone, &here).unwrap();
        assert!(hooks::hooked(kind, &back), "{kind:?}");
        for name in NAMES {
            assert!(
                standing_in(kind, &back, &here, name).present,
                "{kind:?} {name}"
            );
        }
    }
}

#[test]
fn a_hook_already_written_as_it_would_be_comes_back_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for kind in KINDS {
        let once = with(kind, "", &here, &hook("a.sh", 1)).unwrap();
        assert_eq!(
            with(kind, &once, &here, &hook("a.sh", 1)).as_deref(),
            Some(once.as_str()),
            "{kind:?}"
        );
        assert!(
            !standing_in(kind, &once, &here, "a.sh.py").present,
            "{kind:?}"
        );
        assert!(!hooks::hooked(kind, &once), "{kind:?}");
    }
}

#[test]
fn a_hook_already_there_stays_byte_for_byte_beside_others_even_when_not_first() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for kind in KINDS {
        let text = all_registered(kind, &here);
        for (at, name) in NAMES.iter().enumerate() {
            let same = with(kind, &text, &here, &hook(name, at)).unwrap();
            assert_eq!(same, text, "{kind:?} {name}");
        }
    }
}

#[test]
fn a_changed_timeout_event_or_matcher_rewrites_the_hook() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for kind in KINDS {
        let once = with(kind, "", &here, &hook("a.sh", 1)).unwrap();
        let slower = Hook {
            timeout: 50,
            wsl: None,
            ..hook("a.sh", 1)
        };
        let later = with(kind, &once, &here, &slower).unwrap();
        assert_ne!(later, once, "{kind:?} timeout");
        let other_event = with(kind, &once, &here, &hook("a.sh", 3)).unwrap();
        assert_ne!(other_event, once, "{kind:?} event");
        let other_tools = Hook {
            tools: Tools::Write,
            ..hook("a.sh", 1)
        };
        let matched = with(kind, &once, &here, &other_tools).unwrap();
        assert_ne!(matched, once, "{kind:?} tools");
        for text in [&later, &other_event, &matched] {
            assert!(standing_in(kind, text, &here, "a.sh").present, "{kind:?}");
            let gone = without(kind, text, "a.sh").unwrap();
            assert!(!standing_in(kind, &gone, &here, "a.sh").present, "{kind:?}");
        }
    }
}

fn persons_own(kind: Kind) -> &'static str {
    match kind {
        Kind::Claude | Kind::Codex | Kind::Qwen | Kind::Factory | Kind::Devin => {
            r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"echo mine"}]}]}}"#
        }
        Kind::Gemini => {
            r#"{"hooks":{"AfterAgent":[{"hooks":[{"type":"command","command":"echo mine"}]}]}}"#
        }
        Kind::Cursor => r#"{"version":1,"hooks":{"stop":[{"command":"echo mine"}]}}"#,
        Kind::Copilot => r#"{"version":1,"hooks":{"agentStop":[{"command":"echo mine"}]}}"#,
        Kind::Antigravity => r#"{"mine":{"enabled":true}}"#,
    }
}

#[test]
fn what_the_person_wrote_beside_tistys_hooks_and_hers_stays_through_both_ways() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for kind in KINDS {
        let mine = persons_own(kind);
        let own = hooks::with(kind, mine, &here).unwrap();
        let both = with(kind, &own, &here, &hook("guard.sh", 1)).unwrap();
        let only_user = without(kind, &both, "guard.sh").unwrap();
        let only_own = hooks::without(kind, &only_user).unwrap();
        assert_eq!(parsed(&only_own), parsed(mine), "{kind:?}");
        let user_first = with(kind, mine, &here, &hook("guard.sh", 1)).unwrap();
        let back = without(kind, &user_first, "guard.sh").unwrap();
        assert_eq!(parsed(&back), parsed(mine), "{kind:?}");
    }
}

#[test]
fn an_antigravity_hook_turned_off_by_hand_is_apart_and_never_touched() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let kind = Kind::Antigravity;
    let text = with(kind, "", &here, &hook("guard.sh", 1)).unwrap();
    let mut doc = parsed(&text);
    assert!(doc.get("tisty-guard.sh").is_some(), "{text}");
    doc["tisty-guard.sh"]["enabled"] = json!(false);
    let off = serde_json::to_string_pretty(&doc).unwrap();
    assert!(standing_in(kind, &off, &here, "guard.sh").apart);
    assert_eq!(with(kind, &off, &here, &hook("guard.sh", 1)), None);
    let other = with(kind, &off, &here, &hook("other.sh", 1)).unwrap();
    assert!(standing_in(kind, &other, &here, "other.sh").present);
    assert!(!standing_in(kind, &other, &here, "other.sh").apart);
}

#[test]
fn a_users_hook_run_from_another_install_is_present_but_not_here() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let text = with(Kind::Claude, "", &here, &hook("guard.sh", 1)).unwrap();
    let rewired = text.replace("/opt/tisty", "/elsewhere/tisty");
    assert_ne!(rewired, text);
    let seen = standing_in(Kind::Claude, &rewired, &here, "guard.sh");
    assert!(seen.present);
    assert!(!seen.here);
}

#[test]
fn a_hook_is_offered_only_where_the_agent_has_that_moment_and_those_tools() {
    for event in [
        Event::Start,
        Event::BeforeTool,
        Event::AfterTool,
        Event::Stop,
    ] {
        for kind in KINDS {
            assert!(takes(kind, event, Tools::Any), "{kind:?} {event:?}");
        }
    }
    assert!(!takes(Kind::Antigravity, Event::Prompt, Tools::Any));
    for kind in [
        Kind::Claude,
        Kind::Codex,
        Kind::Cursor,
        Kind::Copilot,
        Kind::Gemini,
        Kind::Qwen,
        Kind::Factory,
    ] {
        assert!(takes(kind, Event::Prompt, Tools::Any), "{kind:?}");
    }
    assert!(!takes(Kind::Copilot, Event::BeforeTool, Tools::Mcp));
    for kind in [
        Kind::Claude,
        Kind::Codex,
        Kind::Gemini,
        Kind::Antigravity,
        Kind::Cursor,
        Kind::Qwen,
        Kind::Factory,
    ] {
        assert!(takes(kind, Event::BeforeTool, Tools::Mcp), "{kind:?}");
    }
    for kind in KINDS {
        for tools in [Tools::Shell, Tools::Write] {
            assert!(takes(kind, Event::BeforeTool, tools), "{kind:?} {tools:?}");
        }
    }
}

#[test]
fn a_moment_an_agent_lacks_changes_nothing_in_its_file() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let prompt = Hook {
        name: "ask.sh",
        event: Event::Prompt,
        tools: Tools::Any,
        timeout: 5,
        wsl: None,
    };
    assert_eq!(with(Kind::Antigravity, "{}", &here, &prompt), None);
    let mcp = Hook {
        name: "m.sh",
        event: Event::BeforeTool,
        tools: Tools::Mcp,
        timeout: 5,
        wsl: None,
    };
    assert_eq!(with(Kind::Copilot, "{}", &here, &mcp), None);
}

#[test]
fn cursor_places_a_hook_by_its_own_events() {
    let at = |event, tools| {
        let found = placed(Kind::Cursor, event, tools).unwrap();
        (found.event, found.matcher)
    };
    assert_eq!(
        at(Event::BeforeTool, Tools::Shell),
        ("beforeShellExecution", None)
    );
    assert_eq!(
        at(Event::BeforeTool, Tools::Mcp),
        ("beforeMCPExecution", None)
    );
    assert_eq!(
        at(Event::BeforeTool, Tools::Write),
        ("preToolUse", Some("Write"))
    );
    assert_eq!(at(Event::AfterTool, Tools::Write), ("afterFileEdit", None));
    assert_eq!(at(Event::Stop, Tools::Any), ("stop", None));
}

#[test]
fn every_event_a_user_hook_lands_on_is_one_the_agent_lists_among_its_own() {
    for kind in KINDS {
        for event in Event::ALL {
            for tools in Tools::ALL {
                if let Some(found) = placed(kind, event, tools) {
                    assert!(
                        events(kind).contains(&found.event),
                        "{kind:?} {}",
                        found.event
                    );
                }
            }
        }
    }
}

fn first_run(doc: &Value, root: &str, event: &str) -> Value {
    let holder = match root {
        "" => doc,
        _ => &doc[root],
    };
    let entry = holder[event][0].clone();
    match entry.get("hooks") {
        Some(inner) => inner[0].clone(),
        None => entry,
    }
}

#[test]
fn each_agent_gets_the_timeout_in_its_own_unit_with_two_seconds_of_slack() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let guard = hook("guard.sh", 1);
    let text = |kind| parsed(&with(kind, "", &here, &guard).unwrap());
    let claude = text(Kind::Claude);
    let run = first_run(&claude, "hooks", "PreToolUse");
    assert_eq!(run["timeout"], 7);
    assert_eq!(
        run["args"],
        json!(["run-hook", "--name", "guard.sh", "--agent", "claude-code"])
    );
    assert_eq!(
        claude["hooks"]["PreToolUse"][0]["matcher"],
        "^(Bash|PowerShell)$"
    );
    let gemini = first_run(&text(Kind::Gemini), "hooks", "BeforeTool");
    assert_eq!(gemini["timeout"], 7000);
    assert_eq!(gemini["name"], "tisty-guard.sh");
    assert_eq!(
        first_run(&text(Kind::Codex), "hooks", "PreToolUse")["timeout"],
        7
    );
    let cursor = first_run(&text(Kind::Cursor), "hooks", "beforeShellExecution");
    assert_eq!(cursor["timeout"], 7);
    let said = cursor["command"].as_str().unwrap();
    assert!(
        said.ends_with("run-hook --name guard.sh --agent cursor"),
        "{said}"
    );
    let anti = text(Kind::Antigravity);
    assert_eq!(
        first_run(&anti, "tisty-guard.sh", "PreToolUse")["timeout"],
        7
    );
    assert_eq!(
        anti["tisty-guard.sh"]["PreToolUse"][0]["matcher"],
        "^run_command$"
    );
    let qwen_doc = text(Kind::Qwen);
    let qwen = first_run(&qwen_doc, "hooks", "PreToolUse");
    assert_eq!(qwen["timeout"], 7000);
    assert_eq!(qwen["name"], "tisty-guard.sh");
    assert_eq!(
        qwen_doc["hooks"]["PreToolUse"][0]["matcher"],
        "^run_shell_command$"
    );
    let factory_doc = text(Kind::Factory);
    let factory = first_run(&factory_doc, "", "PreToolUse");
    assert_eq!(factory["timeout"], 7);
    assert_eq!(factory.get("name"), None);
    assert_eq!(factory_doc["PreToolUse"][0]["matcher"], "^Execute$");
    assert!(factory_doc.get("hooks").is_none());
}

#[test]
fn qwen_and_factory_match_write_and_mcp_user_hooks_with_their_own_tool_names() {
    assert_eq!(
        placed(Kind::Qwen, Event::BeforeTool, Tools::Write).map(|p| (p.event, p.matcher)),
        Some(("PreToolUse", Some("^(write_file|edit)$")))
    );
    assert_eq!(
        placed(Kind::Qwen, Event::AfterTool, Tools::Mcp).map(|p| (p.event, p.matcher)),
        Some(("PostToolUse", Some("^mcp__")))
    );
    assert_eq!(
        placed(Kind::Factory, Event::BeforeTool, Tools::Write).map(|p| (p.event, p.matcher)),
        Some(("PreToolUse", Some("^(Create|Edit|ApplyPatch)$")))
    );
    assert_eq!(
        placed(Kind::Factory, Event::AfterTool, Tools::Mcp).map(|p| (p.event, p.matcher)),
        Some(("PostToolUse", Some("^.+___.+$")))
    );
}

#[test]
fn antigravity_matches_write_and_mcp_user_hooks_by_its_old_and_new_tool_names() {
    assert_eq!(
        placed(Kind::Antigravity, Event::AfterTool, Tools::Write).map(|p| (p.event, p.matcher)),
        Some((
            "PostToolUse",
            Some(
                "^(write_file|edit_file|write_to_file|replace_file_content|multi_replace_file_content)$"
            )
        ))
    );
    assert_eq!(
        placed(Kind::Antigravity, Event::AfterTool, Tools::Mcp).map(|p| (p.event, p.matcher)),
        Some(("PostToolUse", Some("^(call_mcp_tool$|mcp_)")))
    );
    assert_eq!(
        placed(Kind::Gemini, Event::AfterTool, Tools::Mcp).map(|p| (p.event, p.matcher)),
        Some(("AfterTool", Some("^mcp_")))
    );
}

#[test]
fn copilot_before_a_tool_goes_through_a_shell_that_never_fails_and_after_one_does_not() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let before = parsed(&with(Kind::Copilot, "", &here, &hook("guard.sh", 1)).unwrap());
    let run = first_run(&before, "hooks", "preToolUse");
    assert_eq!(run["timeoutSec"], 7);
    let said = run["bash"].as_str().unwrap();
    assert!(
        said.ends_with("run-hook --name guard.sh --agent copilot || true"),
        "{said}"
    );
    let after = parsed(&with(Kind::Copilot, "", &here, &hook("guard.sh", 2)).unwrap());
    let run = first_run(&after, "hooks", "postToolUse");
    assert_eq!(run["timeoutSec"], 7);
    assert_eq!(run["exec"], "/opt/tisty");
    assert!(run.get("bash").is_none());
}

#[test]
fn a_hook_is_never_added_to_a_list_that_is_not_a_list_or_to_a_file_that_is_not_json() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for kind in KINDS {
        let at = placed(kind, Event::BeforeTool, Tools::Shell).unwrap().event;
        let broken = match kind {
            Kind::Antigravity => json!({ "tisty-guard.sh": { at: "no" } }),
            Kind::Factory => json!({ at: "no" }),
            _ => json!({ "hooks": { at: "no" } }),
        }
        .to_string();
        assert_eq!(
            with(kind, &broken, &here, &hook("guard.sh", 1)),
            None,
            "{kind:?}"
        );
        assert_eq!(
            with(kind, "not json", &here, &hook("guard.sh", 1)),
            None,
            "{kind:?}"
        );
    }
}

const EIGHT: [Kind; 8] = [
    Kind::Claude,
    Kind::Codex,
    Kind::Cursor,
    Kind::Gemini,
    Kind::Copilot,
    Kind::Antigravity,
    Kind::Qwen,
    Kind::Factory,
];

fn moved(home: &Path, command: &str) -> Place {
    Place {
        command: command.to_string(),
        ..place(home)
    }
}

fn written(kind: Kind, here: &Place, text: &str) {
    let at = kind.file(here).unwrap();
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

#[test]
fn a_persons_hook_left_on_a_tisty_that_is_gone_is_told_like_tistys_own() {
    for kind in EIGHT {
        let tmp = tempfile::tempdir().unwrap();
        let old = moved(tmp.path(), "/opt/old/tisty");
        let here = moved(tmp.path(), "/opt/new/tisty");
        written(kind, &here, &with(kind, "", &old, &GUARD).unwrap());

        let seen = hooks::seen(kind, &here).unwrap();

        assert_eq!(seen.stray.len(), 1, "{kind:?} {seen:?}");
        assert_eq!(seen.stray[0].said, "/opt/old/tisty", "{kind:?}");
        assert!(seen.stray[0].gone, "{kind:?}");
    }
}

#[test]
fn a_persons_hook_on_this_tisty_is_never_told_astray() {
    for kind in EIGHT {
        let tmp = tempfile::tempdir().unwrap();
        let here = moved(tmp.path(), "/opt/new/tisty");
        written(kind, &here, &with(kind, "", &here, &GUARD).unwrap());

        assert!(
            hooks::seen(kind, &here).unwrap().stray.is_empty(),
            "{kind:?}"
        );
    }
}

#[test]
fn fixing_moves_only_the_program_of_every_persons_hook_and_keeps_the_rest() {
    let other = Hook {
        name: "audit.py",
        event: Event::Stop,
        tools: Tools::Any,
        timeout: 9,
        wsl: None,
    };
    for kind in EIGHT {
        let tmp = tempfile::tempdir().unwrap();
        let old = moved(tmp.path(), "/opt/old/tisty");
        let here = moved(tmp.path(), "/opt/new/tisty");
        let own = hooks::with(kind, "", &old).unwrap();
        let both = with(kind, &own, &old, &GUARD).unwrap();
        let was = with(kind, &both, &old, &other).unwrap();
        let named = ["/opt/old/tisty".to_string()];

        let own_fixed = hooks::repointed(kind, &was, &here, &named).unwrap();
        let now = repointed(kind, &own_fixed, &here, &named).unwrap();

        assert!(!now.contains("/opt/old/"), "{kind:?} {now}");
        assert_eq!(
            now,
            was.replace("/opt/old/tisty", "/opt/new/tisty"),
            "{kind:?}"
        );
        for hook in [&GUARD, &other] {
            let one = standing_in(kind, &now, &here, hook.name);
            assert!(
                one.present && one.here && !one.apart,
                "{kind:?} {}",
                hook.name
            );
        }
        assert!(
            hooks::hooked(kind, &now) && !hooks::apart(kind, &now),
            "{kind:?}"
        );
    }
}

#[test]
fn fixing_leaves_a_persons_hook_that_points_at_a_program_not_named() {
    for kind in EIGHT {
        let tmp = tempfile::tempdir().unwrap();
        let old = moved(tmp.path(), "/opt/old/tisty");
        let here = moved(tmp.path(), "/opt/new/tisty");
        let was = with(kind, "", &old, &GUARD).unwrap();

        let now = repointed(kind, &was, &here, &["/opt/other/tisty".to_string()]).unwrap();

        assert_eq!(now, was, "{kind:?}");
    }
}

fn factory_status(here: &Place) -> AgentHook {
    let client = catalog::all()
        .into_iter()
        .find(|one| one.id == "factory")
        .unwrap();
    let asked = Asked {
        id: client.id.clone(),
        client,
        kind: Kind::Factory,
        place: here.clone(),
    };
    looked(&asked, &GUARD_FIRST).0
}

const GUARD_FIRST: Hook = Hook {
    name: "guard.sh",
    event: Event::BeforeTool,
    tools: Tools::Shell,
    timeout: 5,
    wsl: None,
};

fn laid(home: &Path, rel: &str, text: &str) {
    let at = home.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn shadow_is(status: &AgentHook, why: hooks::Why, event: &str) -> bool {
    status.apart
        && status.shadow
            == Some(hooks::Shadow {
                why,
                event: event.to_string(),
            })
}

#[test]
fn a_user_hook_status_tells_each_factory_refusal_as_its_shadow() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let other = r#"{ "hooks": { "PreToolUse": [ { "hooks": [ { "type": "command", "command": "other.sh" } ] } ] } }"#;
    let free = factory_status(&here);
    assert!(!free.apart && free.shadow.is_none());

    laid(tmp.path(), ".factory/settings.json", other);
    assert!(shadow_is(
        &factory_status(&here),
        hooks::Why::Settings,
        "PreToolUse"
    ));

    laid(tmp.path(), ".factory/settings.json", "{}");
    laid(tmp.path(), ".factory/hooks.json", "{ \"PreToolUse\": [] }");
    assert!(shadow_is(
        &factory_status(&here),
        hooks::Why::Emptied,
        "PreToolUse"
    ));

    std::fs::remove_file(tmp.path().join(".factory/hooks.json")).unwrap();
    laid(tmp.path(), ".factory/hooks/hooks.json", "{}");
    assert!(shadow_is(&factory_status(&here), hooks::Why::Legacy, ""));
}

#[test]
fn a_user_hook_written_by_hand_is_apart_without_a_shadow() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let by_hand = r#"{ "PreToolUse": [ { "hooks": [ { "type": "command", "command": "/x/tisty run-hook --name guard.sh --agent factory --mine" } ] } ] }"#;
    laid(tmp.path(), ".factory/hooks.json", by_hand);

    let status = factory_status(&here);

    assert!(status.shadow.is_none());
}

const DISTRO: &str = "ab12-cd34";

const IN_DISTRO: Hook = Hook {
    wsl: Some(DISTRO),
    ..GUARD
};

#[test]
fn a_distro_hook_adds_the_wsl_flag_after_the_agent_and_a_plain_one_never_does() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let claude = parsed(&with(Kind::Claude, "", &here, &IN_DISTRO).unwrap());
    let run = &claude["hooks"]["PreToolUse"][0]["hooks"][0];
    assert_eq!(
        run["args"],
        json!([
            "run-hook",
            "--name",
            "guard.sh",
            "--agent",
            "claude-code",
            "--wsl",
            DISTRO
        ])
    );
    assert_eq!(run["command"], "/opt/tisty");
    let codex = parsed(&with(Kind::Codex, "", &here, &IN_DISTRO).unwrap());
    let command = codex["hooks"]["PreToolUse"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap();
    assert!(
        command.ends_with("run-hook --name guard.sh --agent codex --wsl ab12-cd34"),
        "{command}"
    );
    for kind in KINDS {
        let plain = with(kind, "", &here, &GUARD).unwrap();
        assert!(!plain.contains("--wsl"), "{kind:?}");
        let distro = with(kind, "", &here, &IN_DISTRO).unwrap();
        assert!(distro.contains("--wsl"), "{kind:?}");
        assert!(distro.contains(DISTRO), "{kind:?}");
    }
}

#[test]
fn a_distro_hook_is_found_present_and_here_and_taken_out_again() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for kind in KINDS {
        let own = hooks::with(kind, "", &here).unwrap();
        let text = with(kind, &own, &here, &IN_DISTRO).unwrap();
        let seen = standing_in(kind, &text, &here, "guard.sh");
        assert!(
            seen.present && seen.here && !seen.apart,
            "{kind:?} {seen:?}"
        );
        assert!(
            hooks::hooked(kind, &text) && !hooks::apart(kind, &text),
            "{kind:?}"
        );
        let left = without(kind, &text, "guard.sh").unwrap();
        assert!(
            !standing_in(kind, &left, &here, "guard.sh").present,
            "{kind:?}"
        );
        assert!(!left.contains("--wsl"), "{kind:?}");
        assert!(hooks::hooked(kind, &left), "{kind:?}");
    }
}

#[test]
fn a_hook_already_written_for_its_distro_comes_back_unchanged_and_a_new_distro_rewrites_it() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let other = Hook {
        wsl: Some("ff00-aa11"),
        ..GUARD
    };
    for kind in KINDS {
        let first = with(kind, "", &here, &IN_DISTRO).unwrap();
        assert_eq!(
            with(kind, &first, &here, &IN_DISTRO).unwrap(),
            first,
            "{kind:?}"
        );
        let moved = with(kind, &first, &here, &other).unwrap();
        assert!(
            moved.contains("ff00-aa11") && !moved.contains(DISTRO),
            "{kind:?}"
        );
        let back = with(kind, &moved, &here, &GUARD).unwrap();
        assert!(!back.contains("--wsl"), "{kind:?}");
        assert_eq!(
            back.matches("guard.sh").count(),
            with(kind, "", &here, &GUARD)
                .unwrap()
                .matches("guard.sh")
                .count(),
            "{kind:?}"
        );
    }
}

#[test]
fn fixing_a_distro_hook_moves_the_program_and_keeps_its_wsl_arguments() {
    for kind in EIGHT {
        let tmp = tempfile::tempdir().unwrap();
        let old = moved(tmp.path(), "/opt/old/tisty");
        let here = moved(tmp.path(), "/opt/new/tisty");
        let was = with(kind, "", &old, &IN_DISTRO).unwrap();
        let named = ["/opt/old/tisty".to_string()];

        let now = repointed(kind, &was, &here, &named).unwrap();

        assert_eq!(
            now,
            was.replace("/opt/old/tisty", "/opt/new/tisty"),
            "{kind:?}"
        );
        assert!(now.contains("--wsl") && now.contains(DISTRO), "{kind:?}");
        let one = standing_in(kind, &now, &here, "guard.sh");
        assert!(one.present && one.here && !one.apart, "{kind:?}");
    }
}

fn extra_home(home: &Path) -> Place {
    let bins = home.join("bin");
    std::fs::create_dir_all(&bins).unwrap();
    std::fs::write(bins.join("copilot"), b"").unwrap();
    std::fs::create_dir_all(home.join(".copilot-work")).unwrap();
    std::fs::write(home.join(".copilot-work/config.json"), "{}").unwrap();
    Place {
        bins: vec![bins],
        ..place(home)
    }
}

fn work_file(home: &Path) -> std::path::PathBuf {
    home.join(".copilot-work").join("hooks").join("tisty.json")
}

fn link_dir(target: &Path, at: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, at).is_ok();
    #[cfg(windows)]
    return std::os::windows::fs::symlink_dir(target, at).is_ok()
        || std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(at)
            .arg(target)
            .output()
            .is_ok_and(|out| out.status.success());
}

#[test]
fn a_hook_is_verified_registered_and_taken_out_in_an_extra_copilot_home() {
    let tmp = tempfile::tempdir().unwrap();
    let here = extra_home(tmp.path());
    let ids = vec!["copilot@work".to_string()];
    let at = work_file(tmp.path());

    let before = verify(&here, &GUARD, &ids);
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].agent, "copilot@work");
    assert_eq!(before[0].name, "GitHub Copilot CLI \u{b7} ~/.copilot-work");
    assert!(before[0].installed && before[0].takes && !before[0].present);
    assert_eq!(before[0].at, at.display().to_string());

    let own = hooks::with(
        Kind::Copilot,
        "",
        &here.with_copilot(copilot_of(tmp.path())),
    )
    .unwrap();
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, &own).unwrap();

    let done = register(&here, &GUARD, &ids).unwrap();
    assert_eq!(done[0].stuck, None);
    assert!(done[0].present && done[0].here);
    let text = std::fs::read_to_string(&at).unwrap();
    assert!(text.contains("run-hook --name guard.sh") || text.contains("guard.sh"));
    assert_eq!(
        std::fs::read_to_string(at.with_file_name("tisty.json.before-tisty")).unwrap(),
        own
    );
    assert!(!tmp.path().join(".copilot").exists());
    assert!(verify(&here, &GUARD, &ids)[0].present);

    unregister(&here, GUARD.name, &ids).unwrap();
    let left = std::fs::read_to_string(&at).unwrap();
    assert!(!left.contains("guard.sh"));
    assert!(hooks::hooked(Kind::Copilot, &left));
}

fn copilot_of(home: &Path) -> crate::wiring::places::CopilotHome {
    crate::wiring::places::CopilotHome {
        suffix: "work".to_string(),
        root: home.join(".copilot-work"),
    }
}

#[test]
fn an_extra_home_the_agent_id_does_not_name_is_never_looked_at_or_written() {
    let tmp = tempfile::tempdir().unwrap();
    let here = extra_home(tmp.path());
    let ids = vec!["copilot@nope".to_string(), "claude-code@work".to_string()];
    assert!(verify(&here, &GUARD, &ids).is_empty());
    assert!(register(&here, &GUARD, &ids).unwrap().is_empty());
    unregister(&here, GUARD.name, &ids).unwrap();
    assert!(!work_file(tmp.path()).exists());
}

#[test]
fn a_hook_for_an_extra_home_leaves_the_usual_copilot_file_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let here = extra_home(tmp.path());
    let usual = Kind::Copilot.file(&here).unwrap();
    std::fs::create_dir_all(usual.parent().unwrap()).unwrap();
    let own = hooks::with(Kind::Copilot, "", &here).unwrap();
    std::fs::write(&usual, &own).unwrap();
    let ids = vec!["copilot@work".to_string()];
    let done = register(&here, &GUARD, &ids).unwrap();
    assert_eq!(done[0].stuck, None);
    assert_eq!(std::fs::read_to_string(&usual).unwrap(), own);
    assert!(work_file(tmp.path()).exists());
}

#[test]
fn a_linked_extra_home_is_told_so_and_never_written_or_unwritten() {
    let tmp = tempfile::tempdir().unwrap();
    let here = extra_home(tmp.path());
    let usual = Kind::Copilot.file(&here).unwrap();
    std::fs::create_dir_all(usual.parent().unwrap()).unwrap();
    let own = hooks::with(Kind::Copilot, "", &here).unwrap();
    std::fs::write(&usual, &own).unwrap();
    if !link_dir(
        usual.parent().unwrap(),
        &tmp.path().join(".copilot-work").join("hooks"),
    ) {
        eprintln!("links are not allowed here");
        return;
    }
    let ids = vec!["copilot@work".to_string()];
    let done = register(&here, &GUARD, &ids).unwrap();
    assert_eq!(done[0].stuck.as_deref(), Some("linked"));
    assert_eq!(std::fs::read_to_string(&usual).unwrap(), own);
    assert!(!usual.with_file_name("tisty.json.before-tisty").exists());
    unregister(&here, GUARD.name, &ids).unwrap();
    assert_eq!(std::fs::read_to_string(&usual).unwrap(), own);
}

#[test]
fn a_hook_no_installed_agent_can_take_is_taken_by_nobody_and_written_nowhere() {
    let tmp = tempfile::tempdir().unwrap();
    // As on the Windows computer it was seen on, where every app the catalogue names is looked for.
    let here = Place {
        os: Os::Windows,
        appdata: Some(tmp.path().join("AppData/Roaming")),
        local: Some(tmp.path().join("AppData/Local")),
        ..place(tmp.path())
    };
    let claude = vec!["claude-code".to_string()];
    assert!(!taken(&verify(&here, &GUARD, &["nobody".to_string()])));
    assert!(!taken(&verify(&here, &GUARD, &claude)));
    let done = register(&here, &GUARD, &claude).unwrap();
    assert_eq!(done[0].stuck.as_deref(), Some("notInstalled"));
    assert!(!Kind::Claude.file(&here).unwrap().exists());

    // The same computer once `claude.exe` is on its PATH.
    let bin = tmp.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("claude.exe"), "").unwrap();
    let here = Place {
        bins: vec![bin],
        ..here
    };
    assert!(taken(&verify(&here, &GUARD, &claude)));
    let prompt = Hook {
        event: Event::Prompt,
        ..GUARD
    };
    let antigravity = vec!["antigravity".to_string()];
    assert!(!taken(&verify(&here, &prompt, &antigravity)));
}

const OLD_WRITE: &str = "^(write_to_file|replace_file_content|multi_replace_file_content)$";
const NEW_WRITE: &str =
    "^(write_file|edit_file|write_to_file|replace_file_content|multi_replace_file_content)$";
const OLD_MCP: &str = "^mcp_";
const NEW_MCP: &str = "^(call_mcp_tool$|mcp_)";

fn ids(one: &str) -> Vec<String> {
    vec![one.to_string()]
}

fn read(kind: Kind, here: &Place) -> String {
    std::fs::read_to_string(kind.file(here).unwrap()).unwrap()
}

/// What Tisty wrote before the rename: today's text with the old matcher put back.
fn before_the_rename(
    kind: Kind,
    here: &Place,
    hook: &Hook,
    old: &str,
    new: &str,
) -> (String, String) {
    let now = with(kind, "", here, hook).unwrap();
    assert!(now.contains(new), "{kind:?} {now}");
    (now.clone(), now.replace(new, old))
}

#[test]
fn a_hook_written_with_the_old_antigravity_matcher_takes_the_new_one_once() {
    for (tools, old, new) in [
        (Tools::Write, OLD_WRITE, NEW_WRITE),
        (Tools::Mcp, OLD_MCP, NEW_MCP),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let here = place(tmp.path());
        let one = Hook {
            name: "watch.sh",
            event: Event::AfterTool,
            tools,
            timeout: 5,
            wsl: None,
        };
        let (today, was) = before_the_rename(Kind::Antigravity, &here, &one, old, new);
        assert_ne!(today, was);
        written(Kind::Antigravity, &here, &was);

        let asked = ids("antigravity");
        assert!(renamed(&here, &one, &asked).unwrap(), "{tools:?}");
        let after = read(Kind::Antigravity, &here);
        assert_eq!(after, today, "{tools:?}");
        assert_eq!(
            after.matches("watch.sh").count(),
            today.matches("watch.sh").count()
        );
        assert!(!after.contains(old) || new.contains(old), "{tools:?}");

        assert!(!renamed(&here, &one, &asked).unwrap(), "{tools:?}");
        assert_eq!(read(Kind::Antigravity, &here), after, "{tools:?}");
    }
}

#[test]
fn an_antigravity_hook_the_person_changed_is_left_as_it_is() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let one = Hook {
        name: "watch.sh",
        event: Event::AfterTool,
        tools: Tools::Write,
        timeout: 5,
        wsl: None,
    };
    let (_, was) = before_the_rename(Kind::Antigravity, &here, &one, OLD_WRITE, NEW_WRITE);
    let asked = ids("antigravity");

    let other_matcher = was.replace(OLD_WRITE, "^write_to_file$");
    let slower = {
        let long = Hook { timeout: 50, ..one };
        with(Kind::Antigravity, "", &here, &long)
            .unwrap()
            .replace(NEW_WRITE, OLD_WRITE)
    };
    for text in [other_matcher, slower] {
        written(Kind::Antigravity, &here, &text);
        assert!(!renamed(&here, &one, &asked).unwrap());
        assert_eq!(read(Kind::Antigravity, &here), text);
    }
}

#[test]
fn only_a_write_or_mcp_hook_of_antigravity_is_ever_renamed() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    for (tools, event) in [
        (Tools::Shell, Event::BeforeTool),
        (Tools::Any, Event::Stop),
        (Tools::Any, Event::AfterTool),
    ] {
        let one = Hook {
            name: "any.sh",
            event,
            tools,
            timeout: 5,
            wsl: None,
        };
        let text = with(Kind::Antigravity, "", &here, &one).unwrap();
        written(Kind::Antigravity, &here, &text);
        assert!(!renamed(&here, &one, &ids("antigravity")).unwrap());
        assert_eq!(read(Kind::Antigravity, &here), text);
    }

    for kind in [Kind::Gemini, Kind::Claude, Kind::Qwen] {
        let tmp = tempfile::tempdir().unwrap();
        let here = place(tmp.path());
        for (tools, old) in [(Tools::Write, OLD_WRITE), (Tools::Mcp, OLD_MCP)] {
            let one = Hook {
                name: "watch.sh",
                event: Event::AfterTool,
                tools,
                timeout: 5,
                wsl: None,
            };
            let text = with(kind, "", &here, &one).unwrap();
            written(kind, &here, &text);
            let id = match kind {
                Kind::Gemini => "gemini-cli",
                Kind::Claude => "claude-code",
                _ => "qwen-code",
            };
            assert!(!renamed(&here, &one, &ids(id)).unwrap(), "{kind:?}");
            assert_eq!(read(kind, &here), text, "{kind:?} {old}");
        }
    }
}

#[test]
fn renaming_one_antigravity_hook_keeps_the_persons_other_hooks_intact() {
    let tmp = tempfile::tempdir().unwrap();
    let here = place(tmp.path());
    let kind = Kind::Antigravity;
    let watch = Hook {
        name: "watch.sh",
        event: Event::AfterTool,
        tools: Tools::Write,
        timeout: 5,
        wsl: None,
    };
    let audit = Hook {
        name: "audit.sh",
        event: Event::AfterTool,
        tools: Tools::Mcp,
        timeout: 7,
        wsl: None,
    };
    let both = with(kind, "", &here, &audit).unwrap();
    let both = with(kind, &both, &here, &watch).unwrap();
    let was = both.replace(NEW_WRITE, OLD_WRITE);
    assert_ne!(was, both);
    written(kind, &here, &was);

    assert!(renamed(&here, &watch, &ids("antigravity")).unwrap());
    let after = read(kind, &here);
    assert_eq!(after, both);
    assert!(after.contains(NEW_MCP) && after.contains("audit.sh"));
    // The other hook was never in the old form, so asking for it changes nothing.
    assert!(!renamed(&here, &audit, &ids("antigravity")).unwrap());
    assert_eq!(read(kind, &here), after);
}
