use serde_json::{Value, json};
use tisty_core::api::mcp::hook_meter::{Signal, SignalKind, measured};
use tisty_core::api::syncing::agents::Hand;
use tisty_core::hook_runs::{Outcome, Run};
use tisty_plugin::calls::agents::cards::{AgentHand, AgentHere, AgentPlaceState, AgentPlaceWhy};
use tisty_plugin::calls::agents::meters::{
    MeterAdvice, MeterCap, MeterLevel, MeterOutcome, MeterPartKind, MeterSignalKind, MeterWhy,
};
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
    let told = plan(&[row("+"), row("="), row("-")], |at| {
        at.replacen('~', "{home}", 1)
    })
    .unwrap();
    assert!(told.iter().all(|one| one.folder == "{home}/.claude/skills"));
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
    let told = readers(&[reader("notNow"), reader("unasked"), reader("yes")]).unwrap();
    assert_eq!(told[0].said, SkillReaderSaid::NotNow);
    assert_eq!(told[1].said, SkillReaderSaid::Unasked);
    assert_eq!(told[2].said, SkillReaderSaid::Yes);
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

fn declared<T: DeserializeOwned>(word: &impl Serialize) -> T {
    let said = serde_json::to_value(word).unwrap();
    as_declared(&said).unwrap_or_else(|_| panic!("not declared: {said}"))
}

fn dashed_as<T: DeserializeOwned>(word: impl Serialize) -> T {
    let mut said = serde_json::to_value(word).unwrap();
    dashed(&mut said);
    declared(&said)
}

fn score_words(name: &str) -> Vec<String> {
    let source = include_str!("../../../crates/tisty-core/src/hook_meter/score.rs");
    let (_, after) = source.split_once(&format!("pub enum {name} {{")).unwrap();
    let (body, _) = after.split_once('}').unwrap();
    body.lines()
        .map(|line| line.trim().trim_end_matches(','))
        .filter(|line| !line.is_empty())
        .map(|line| line[..1].to_ascii_lowercase() + &line[1..])
        .collect()
}

fn all_declared<T: DeserializeOwned>(name: &str) {
    let words = score_words(name);
    assert!(words.len() > 2, "{name}");
    for word in words {
        declared::<T>(&word);
    }
}

#[test]
fn every_word_of_a_score_is_one_the_contract_declares() {
    all_declared::<MeterPartKind>("Kind");
    all_declared::<MeterWhy>("Why");
    all_declared::<MeterAdvice>("Advice");
    all_declared::<MeterCap>("Cap");
}

#[test]
fn every_signal_and_its_level_is_one_the_contract_declares() {
    let mut levels = Vec::new();
    for kind in [
        SignalKind::Secret,
        SignalKind::Fetched,
        SignalKind::Network,
        SignalKind::Credentials,
        SignalKind::ThirdParty,
    ] {
        let same = match kind {
            SignalKind::Secret => MeterSignalKind::Secret,
            SignalKind::Fetched => MeterSignalKind::Fetched,
            SignalKind::Network => MeterSignalKind::Network,
            SignalKind::Credentials => MeterSignalKind::Credentials,
            SignalKind::ThirdParty => MeterSignalKind::ThirdParty,
        };
        assert_eq!(dashed_as::<MeterSignalKind>(kind), same);
        levels.push(declared::<MeterLevel>(&Signal::of(kind).level));
    }
    for level in [MeterLevel::Critical, MeterLevel::High, MeterLevel::Medium] {
        assert!(levels.contains(&level), "{level:?}");
    }
}

#[test]
fn every_outcome_of_a_run_is_one_the_contract_declares() {
    for outcome in [
        Outcome::Ran,
        Outcome::Failed,
        Outcome::TimedOut,
        Outcome::CutByAgent,
        Outcome::Changed,
        Outcome::Unregistered,
        Outcome::NotAllowed,
        Outcome::NoInterpreter,
        Outcome::NotStarted,
        Outcome::DistroUnread,
        Outcome::TurnedOff,
    ] {
        let same = match outcome {
            Outcome::Ran => MeterOutcome::Ran,
            Outcome::Failed => MeterOutcome::Failed,
            Outcome::TimedOut => MeterOutcome::TimedOut,
            Outcome::CutByAgent => MeterOutcome::CutByAgent,
            Outcome::Changed => MeterOutcome::Changed,
            Outcome::Unregistered => MeterOutcome::Unregistered,
            Outcome::NotAllowed => MeterOutcome::NotAllowed,
            Outcome::NoInterpreter => MeterOutcome::NoInterpreter,
            Outcome::NotStarted => MeterOutcome::NotStarted,
            Outcome::DistroUnread => MeterOutcome::DistroUnread,
            Outcome::TurnedOff => MeterOutcome::TurnedOff,
        };
        assert_eq!(declared::<MeterOutcome>(&outcome), same);
    }
}

#[test]
fn every_hand_that_wrote_is_one_the_contract_declares() {
    for hand in [
        Hand::Here,
        Hand::Elsewhere,
        Hand::Agent,
        Hand::Earlier,
        Hand::Outside,
    ] {
        let same = match hand {
            Hand::Here => AgentHand::Here,
            Hand::Elsewhere => AgentHand::Elsewhere,
            Hand::Agent => AgentHand::Agent,
            Hand::Earlier => AgentHand::Earlier,
            Hand::Outside => AgentHand::Outside,
        };
        assert_eq!(declared::<AgentHand>(&hand), same);
    }
}

#[test]
fn everything_a_place_can_say_is_declared() {
    use agent_docs::Said;
    let why = || "the long sentence of Tisty".to_owned();
    for said in [
        Said::Synced,
        Said::Pending,
        Said::Unled,
        Said::Held,
        Said::Unproven,
        Said::Outside {
            mine: true,
            gone: false,
        },
        Said::Both,
        Said::Off,
        Said::NoConsent,
        Said::Empty,
        Said::Linked,
        Said::Broken {
            why: why(),
            word: "no-card",
        },
        Said::Fronted,
        Said::Unreadable {
            why: why(),
            word: "not-text",
        },
    ] {
        let same = match &said {
            Said::Synced => AgentPlaceState::Synced,
            Said::Pending => AgentPlaceState::Pending,
            Said::Unled => AgentPlaceState::Unled,
            Said::Held => AgentPlaceState::Held,
            Said::Unproven => AgentPlaceState::Unproven,
            &Said::Outside { mine, gone } => AgentPlaceState::Outside { mine, gone },
            Said::Both => AgentPlaceState::Both,
            Said::Off => AgentPlaceState::Off,
            Said::NoConsent => AgentPlaceState::NoConsent,
            Said::Empty => AgentPlaceState::Empty,
            Said::Linked => AgentPlaceState::Linked,
            Said::Broken { .. } => AgentPlaceState::Broken {
                why: AgentPlaceWhy::NoCard,
            },
            Said::Fronted => AgentPlaceState::Fronted,
            Said::Unreadable { .. } => AgentPlaceState::Unreadable {
                why: AgentPlaceWhy::NotText,
            },
        };
        let mut told = serde_json::to_value(&said).unwrap();
        renamed(&mut told, &[("state", "kind"), ("word", "why")]);
        dashed(&mut told["kind"]);
        assert_eq!(declared::<AgentPlaceState>(&told), same);
    }
}

#[test]
fn every_reason_a_file_stops_at_is_one_word_of_the_contract() {
    use agent_docs::Said;
    use tisty_core::api::syncing::agents::{Refused as Why, Standing};

    for (why, word) in [
        (Why::Name, AgentPlaceWhy::Name),
        (Why::NoCard, AgentPlaceWhy::NoCard),
        (Why::BrokenFence, AgentPlaceWhy::BrokenFence),
        (Why::NotText, AgentPlaceWhy::NotText),
        (Why::TooBig, AgentPlaceWhy::TooBig),
        (Why::Secret("key".to_owned()), AgentPlaceWhy::Secret),
        (Why::Linked, AgentPlaceWhy::Linked),
        (Why::Foreign, AgentPlaceWhy::Foreign),
        (Why::Io("denied".to_owned()), AgentPlaceWhy::Failed),
        (Why::Changed, AgentPlaceWhy::Failed),
    ] {
        let Said::Unreadable { word: said, .. } = agent_docs::said(Standing::Unreadable(why), 0)
        else {
            panic!("not unreadable");
        };
        assert_eq!(declared::<AgentPlaceWhy>(&said), word);
    }
}

#[test]
fn every_word_of_where_a_document_stands_here_is_declared() {
    for word in [
        "contested",
        "aside",
        "applied",
        "approvedWaiting",
        "waiting",
        "declined",
        "notAgreed",
        "placedByAgent",
        "otherMemory",
        "otherComputer",
        "apart",
        "away",
        "hookWaiting",
        "hookRegistered",
        "newer",
    ] {
        dashed_as::<AgentHere>(word);
    }
}

#[test]
fn a_skill_of_the_folder_several_read_is_shared_and_a_rule_of_codex_is_its_own() {
    let level = |kind: &str, level: &str| {
        let mut one = json!({ "kind": kind, "level": level });
        shared(&mut one);
        one["level"].as_str().unwrap().to_owned()
    };
    assert_eq!(level("skill", "codex"), "shared");
    assert_eq!(level("skill", "dsh"), "shared");
    assert_eq!(level("skill", "claude"), "claude");
    assert_eq!(level("skill", "global"), "global");
    for own in ["cursor", "gemini", "copilot"] {
        assert_eq!(level("skill", own), own);
    }
    assert_eq!(level("rule", "codex"), "codex");
}
