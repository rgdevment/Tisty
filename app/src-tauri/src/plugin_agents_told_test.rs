use serde_json::{Value, json};
use tisty_core::api::mcp::hook_meter::measured;
use tisty_core::hook_runs::{Outcome, Run};
use tisty_plugin::calls::agents::rows::{SkillChange, SkillReaderSaid};

use super::*;
use crate::answers::user_hooks;

fn keys(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::Array(all) => all.iter().for_each(|one| keys(one, into)),
        Value::Object(all) => all.iter().for_each(|(key, one)| {
            into.push(key.clone());
            keys(one, into);
        }),
        _ => {}
    }
}

#[test]
fn a_folder_of_a_plan_is_added_kept_or_left() {
    let row = |change| agent_skills::PlanRow {
        folder: "~/.claude/skills".to_owned(),
        readers: vec!["Claude".to_owned()],
        change,
    };
    let told = plan(&[row("+"), row("="), row("-")]).unwrap();
    let changes: Vec<SkillChange> = told.iter().map(|one| one.change).collect();
    assert_eq!(
        changes,
        [SkillChange::Add, SkillChange::Keep, SkillChange::Leave]
    );
}

#[test]
fn a_reader_the_person_put_off_is_not_now() {
    let reader = |said| agents_readers::ReaderSaid {
        id: "kiro".to_owned(),
        named: "Kiro".to_owned(),
        folder: "~/.kiro".to_owned(),
        said,
        clashes: Vec::new(),
    };
    let told = readers(&[reader("notNow"), reader("unasked")]).unwrap();
    assert_eq!(told[0].said, SkillReaderSaid::NotNow);
    assert_eq!(told[1].said, SkillReaderSaid::Unasked);
}

#[test]
fn a_meter_names_its_document_its_instants_and_every_deadline_as_the_rest_of_the_api() {
    let now = "2026-12-08T12:00:00Z".parse::<jiff::Timestamp>().unwrap();
    let runs: Vec<Run> = (0..12)
        .map(|turn| {
            let mut run = Run::asked(now, "guard", "claude", "before-tool");
            run.outcome = Outcome::Failed;
            run.took_ms = Some(20);
            run.timeout_s = 20;
            run.distro = Some(["Ubuntu", "Debian"][turn % 2].to_owned());
            run
        })
        .collect();
    let meter = measured(&runs, now).remove(0);
    let native = serde_json::to_value(&meter).unwrap();
    assert!(native["warning"].is_object(), "{native}");

    let told = hook_meters(&[user_hooks::HookMeter {
        file: Some("a".to_owned()),
        meter,
    }])
    .unwrap();
    let told = serde_json::to_value(&told[0]).unwrap();

    assert_eq!(told["doc"], "a");
    assert_eq!(told["firstAt"], native["first"]);
    assert_eq!(told["lastAt"], native["last"]);
    assert_eq!(told["warning"]["lastAt"], native["warning"]["last"]);
    assert_eq!(told["timeoutSeconds"], 20);
    assert!(!told["seats"].as_array().unwrap().is_empty());
    let mut all = Vec::new();
    keys(&told, &mut all);
    for old in ["file", "first", "last", "since", "timeoutS"] {
        assert!(!all.iter().any(|key| key == old), "{old}: {told}");
    }
}

#[test]
fn a_signal_is_told_with_a_dash_and_the_start_of_a_score_as_an_instant() {
    let mut meter = json!({
        "score": { "since": "2026-12-01T00:00:00Z", "signals": [{ "kind": "thirdParty", "level": "high" }] },
    });
    metered(&mut meter);
    assert_eq!(
        meter,
        json!({
            "score": {
                "sinceAt": "2026-12-01T00:00:00Z",
                "signals": [{ "kind": "third-party", "level": "high" }],
            },
        })
    );
}

#[test]
fn a_card_with_no_warning_or_score_stays_as_it_is() {
    let mut meter = json!({ "warning": null, "score": null });
    metered(&mut meter);
    assert_eq!(meter, json!({ "warning": null, "score": null }));
}

#[test]
fn who_wrote_something_is_told_by_name_and_a_plugin_by_its_id() {
    for (via, named) in [
        (json!("claude-code"), json!("Claude Code")),
        (json!("plugin:acme"), json!("acme")),
        (Value::Null, Value::Null),
    ] {
        let mut wrote = json!({ "via": via });
        signed_by_name(&mut wrote);
        assert_eq!(wrote["via"], named);
    }
    let mut none = Value::Null;
    signed_by_name(&mut none);
    assert_eq!(none, Value::Null);
}
