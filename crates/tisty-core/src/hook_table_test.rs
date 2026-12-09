use super::*;
use serde_json::{Value, json};

const KINDS: [Kind; 9] = [
    Kind::Claude,
    Kind::Cursor,
    Kind::Gemini,
    Kind::Copilot,
    Kind::Codex,
    Kind::Antigravity,
    Kind::Qwen,
    Kind::Factory,
    Kind::Devin,
];

fn plain(_: Entry) -> Value {
    json!({ "run": true })
}

fn entry(shape: Shape, matcher: Option<&'static str>, moment: &'static str) -> Entry {
    Entry {
        event: "Event",
        matcher,
        moment,
        shape,
    }
}

fn laid_one(kind: Kind, moment: &str) -> Value {
    kind.laid(plain)
        .into_iter()
        .zip(kind.table())
        .find(|(_, entry)| entry.moment == moment)
        .map(|((_, value), _)| value)
        .unwrap()
}

#[test]
fn a_client_name_finds_its_kind_back() {
    for kind in KINDS {
        assert_eq!(Kind::named(kind.client()), Some(kind));
    }
}

#[test]
fn an_unknown_client_name_finds_no_kind() {
    assert_eq!(Kind::named("nobody"), None);
    assert_eq!(Kind::named(""), None);
    assert_eq!(Kind::named("Claude-Code"), None);
}

#[test]
fn a_mark_names_the_hook_and_the_client() {
    assert_eq!(Kind::Claude.mark(), "hook claude-code");
    assert_eq!(Kind::Cursor.mark(), "hook cursor");
}

#[test]
fn roots_differ_for_antigravity_and_factory_only() {
    assert_eq!(Kind::Antigravity.root(), Some("tisty"));
    assert_eq!(Kind::Factory.root(), None);
    for kind in [
        Kind::Claude,
        Kind::Cursor,
        Kind::Gemini,
        Kind::Copilot,
        Kind::Codex,
        Kind::Qwen,
        Kind::Devin,
    ] {
        assert_eq!(kind.root(), Some(HOOKS));
    }
}

#[test]
fn every_table_entry_uses_an_event_its_kind_declares() {
    for kind in KINDS {
        for entry in kind.table() {
            assert!(
                kind.events().contains(&entry.event),
                "{} lists {} outside its events",
                kind.client(),
                entry.event
            );
        }
    }
}

#[test]
fn every_declared_event_is_used_by_the_table() {
    for kind in KINDS {
        for event in kind.events() {
            assert!(
                kind.table().iter().any(|entry| entry.event == *event),
                "{} never uses {}",
                kind.client(),
                event
            );
        }
    }
}

#[test]
fn every_kind_has_before_start_stop_and_shell_entries() {
    for kind in KINDS {
        for moment in [BEFORE, START, STOP, SHELL] {
            assert!(
                kind.table().iter().any(|entry| entry.moment == moment),
                "{} has no {moment}",
                kind.client()
            );
        }
    }
}

#[test]
fn only_claude_gemini_copilot_and_qwen_have_a_skill_entry_and_only_claude_qwen_codex_and_copilot_a_typed_one()
 {
    let count = |kind: Kind, moment: &str| {
        kind.table()
            .iter()
            .filter(|entry| entry.moment == moment)
            .count()
    };
    let skilled = [Kind::Claude, Kind::Gemini, Kind::Copilot, Kind::Qwen];
    let typed = [Kind::Claude, Kind::Qwen, Kind::Codex, Kind::Copilot];
    for kind in KINDS {
        assert_eq!(
            count(kind, SKILL),
            usize::from(skilled.contains(&kind)),
            "{}",
            kind.client()
        );
        assert_eq!(
            count(kind, TYPED),
            usize::from(typed.contains(&kind)),
            "{}",
            kind.client()
        );
    }
    assert_eq!(SKILL_MOMENTS, [SKILL, TYPED]);
}

#[test]
fn each_skill_and_typed_entry_names_its_event_and_matcher() {
    let one = |kind: Kind, moment: &str| {
        let found: Vec<_> = kind
            .table()
            .iter()
            .filter(|entry| entry.moment == moment)
            .map(|entry| (entry.event, entry.matcher))
            .collect();
        assert_eq!(found.len(), 1, "{}", kind.client());
        found[0]
    };
    assert_eq!(one(Kind::Claude, SKILL), ("PostToolUse", Some("^Skill$")));
    assert_eq!(one(Kind::Claude, TYPED), ("UserPromptExpansion", None));
    assert_eq!(
        one(Kind::Gemini, SKILL),
        ("AfterTool", Some("^activate_skill$"))
    );
    assert_eq!(one(Kind::Copilot, SKILL), ("postToolUse", Some("^skill$")));
    assert_eq!(one(Kind::Qwen, SKILL), ("PostToolUse", Some("^skill$")));
    assert_eq!(one(Kind::Qwen, TYPED), ("UserPromptExpansion", None));
}

#[test]
fn user_prompt_expansion_is_an_event_of_claude_and_qwen_alone() {
    for kind in KINDS {
        assert_eq!(
            kind.events().contains(&"UserPromptExpansion"),
            matches!(kind, Kind::Claude | Kind::Qwen),
            "{}",
            kind.client()
        );
    }
}

#[test]
fn seconds_follow_the_moment() {
    assert_eq!(entry(Shape::Flat, None, START).seconds(), 15);
    assert_eq!(entry(Shape::Flat, None, BEFORE).seconds(), 10);
    for moment in [TOOL, EDIT, SHELL, STOP] {
        assert_eq!(entry(Shape::Flat, None, moment).seconds(), 10);
    }
}

#[test]
fn a_grouped_entry_with_a_matcher_wraps_the_run_with_it() {
    assert_eq!(
        laid_one(Kind::Claude, BEFORE),
        json!({
            "matcher": "^(Write|Bash|PowerShell|mcp__ccd_session__start_session)$",
            "hooks": [{ "run": true }]
        })
    );
}

#[test]
fn a_grouped_entry_without_a_matcher_wraps_only_the_run() {
    assert_eq!(
        laid_one(Kind::Claude, START),
        json!({ "hooks": [{ "run": true }] })
    );
    assert_eq!(
        laid_one(Kind::Claude, STOP),
        json!({ "hooks": [{ "run": true }] })
    );
}

#[test]
fn a_flat_entry_with_a_matcher_carries_it_beside_the_run() {
    assert_eq!(
        laid_one(Kind::Copilot, BEFORE),
        json!({ "run": true, "matcher": "create|bash|powershell|shell" })
    );
}

#[test]
fn a_flat_entry_without_a_matcher_is_the_run_itself() {
    assert_eq!(laid_one(Kind::Copilot, START), json!({ "run": true }));
    assert_eq!(laid_one(Kind::Copilot, STOP), json!({ "run": true }));
}

#[test]
fn antigravity_mixes_flat_and_grouped_entries() {
    assert_eq!(laid_one(Kind::Antigravity, START), json!({ "run": true }));
    assert_eq!(
        laid_one(Kind::Antigravity, SHELL),
        json!({ "matcher": "^run_command$", "hooks": [{ "run": true }] })
    );
}

#[test]
fn only_cursor_stop_carries_a_null_loop_limit() {
    for kind in KINDS {
        for ((_, value), entry) in kind.laid(plain).into_iter().zip(kind.table()) {
            let has = value.get("loop_limit").is_some();
            assert_eq!(has, kind == Kind::Cursor && entry.moment == STOP);
        }
    }
    let stop = laid_one(Kind::Cursor, STOP);
    assert_eq!(stop["loop_limit"], Value::Null);
    assert!(stop.as_object().unwrap().contains_key("loop_limit"));
}

#[test]
fn laid_keeps_table_order_and_events() {
    for kind in KINDS {
        let events: Vec<&str> = kind
            .laid(plain)
            .into_iter()
            .map(|(event, _)| event)
            .collect();
        let table: Vec<&str> = kind.table().iter().map(|entry| entry.event).collect();
        assert_eq!(events, table);
    }
}

#[test]
fn the_run_receives_each_entry() {
    let moments: Vec<Value> = Kind::Claude
        .laid(|entry| json!(entry.moment))
        .into_iter()
        .map(|(_, value)| value["hooks"][0].clone())
        .collect();
    assert_eq!(
        moments,
        vec![
            json!("start"),
            json!("tool"),
            json!("tool"),
            json!("shell"),
            json!("stop"),
            json!("before"),
            json!("skill"),
            json!("typed")
        ]
    );
}

#[test]
fn hooks_groups_entries_under_their_event_in_table_order() {
    let all = Kind::Claude.hooks(|entry| json!(entry.moment));
    let post = all["PostToolUse"].as_array().unwrap();
    assert_eq!(post.len(), 4);
    assert_eq!(
        post[0]["matcher"],
        json!("Edit|Write|MultiEdit|NotebookEdit")
    );
    assert_eq!(
        post[1]["matcher"],
        json!("^(mcp__(tisty|plugin_tisty_tisty)__|MCP:)")
    );
    assert_eq!(post[2]["matcher"], json!("^(Bash|PowerShell)$"));
    assert_eq!(post[3]["matcher"], json!("^Skill$"));
    assert_eq!(all["UserPromptExpansion"].as_array().unwrap().len(), 1);
    assert_eq!(all["SessionStart"].as_array().unwrap().len(), 1);
    assert_eq!(all["Stop"].as_array().unwrap().len(), 1);
    assert_eq!(all["PreToolUse"].as_array().unwrap().len(), 1);
    assert_eq!(all.as_object().unwrap().len(), 5);
}

#[test]
fn hooks_has_one_key_per_distinct_event() {
    for kind in KINDS {
        let all = kind.hooks(plain);
        let mut events: Vec<&str> = kind.table().iter().map(|entry| entry.event).collect();
        events.sort();
        events.dedup();
        assert_eq!(all.as_object().unwrap().len(), events.len());
        let total: usize = all
            .as_object()
            .unwrap()
            .values()
            .map(|list| list.as_array().unwrap().len())
            .sum();
        assert_eq!(total, kind.table().len());
    }
}

#[test]
fn grouped_builds_a_grouped_entry() {
    let event = std::hint::black_box("PostToolUse");
    let built = grouped(event, Some("^Bash$"), SHELL);
    assert_eq!(
        built,
        Entry {
            event: "PostToolUse",
            matcher: Some("^Bash$"),
            moment: SHELL,
            shape: Shape::Grouped,
        }
    );
    assert_eq!(grouped(event, None, START).matcher, None);
    assert_eq!(grouped(event, None, START).shape, Shape::Grouped);
}

#[test]
fn flat_builds_a_flat_entry() {
    let event = std::hint::black_box("postToolUse");
    let built = flat(event, Some("shell"), SHELL);
    assert_eq!(
        built,
        Entry {
            event: "postToolUse",
            matcher: Some("shell"),
            moment: SHELL,
            shape: Shape::Flat,
        }
    );
    assert_eq!(flat(event, None, STOP).matcher, None);
    assert_eq!(flat(event, None, STOP).shape, Shape::Flat);
}

#[test]
fn set_adds_a_key_to_an_object_and_ignores_anything_else() {
    let mut object = json!({ "run": true });
    set(&mut object, "key", json!(1));
    assert_eq!(object, json!({ "run": true, "key": 1 }));
    for mut other in [json!("text"), json!(3), json!([1]), Value::Null] {
        let before = other.clone();
        set(&mut other, "key", json!(1));
        assert_eq!(other, before);
    }
}

#[test]
fn a_flat_entry_over_a_run_that_is_not_an_object_stays_as_it_is() {
    let held = Kind::Copilot.laid(|_| json!("run"));
    assert!(held.iter().all(|(_, value)| value == &json!("run")));
    let cursor = Kind::Cursor.laid(|_| json!("run"));
    assert!(cursor.iter().all(|(_, value)| value == &json!("run")));
}

#[test]
fn codex_and_copilot_hear_a_typed_skill_on_every_prompt() {
    let entry = |kind: Kind| {
        kind.table()
            .iter()
            .find(|entry| entry.moment == TYPED)
            .map(|entry| (entry.event, entry.matcher))
            .unwrap()
    };
    assert_eq!(entry(Kind::Codex), ("UserPromptSubmit", None));
    assert_eq!(entry(Kind::Copilot), ("userPromptSubmitted", None));
    assert!(Kind::Codex.events().contains(&"UserPromptSubmit"));
    assert!(Kind::Copilot.events().contains(&"userPromptSubmitted"));
}
