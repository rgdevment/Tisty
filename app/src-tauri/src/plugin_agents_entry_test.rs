use serde_json::json;

use super::*;
use crate::answers::hooks_original::tests::{SCRIPT, body, set, twofold, written};
use crate::plugin_agents::hooks::tests::{CLAUDE, GUARD, Lab, lab, lab_of, plugin};

const OWN: &str = ".claude/hooks/guard.sh";

fn ready(id: &str) -> Lab {
    let lab = lab(id);
    lab.registered();
    lab
}

fn args(lab: &Lab, does: &str) -> Value {
    let one = &lab.look()["originals"][0];
    json!({ "id": lab.file, "agent": one["agent"], "path": one["path"], "do": does })
}

fn asks(lab: &Lab, does: &str) -> Result<Value, Refused> {
    let said = answered(&lab.lent.session, &lab.record, &lab.place, &args(lab, does));
    said.map_err(|fault| fault.why)
}

fn yes(lab: &Lab, asked: &Value) -> Result<Written, Refused> {
    let ticket = asked["ticket"].as_str().unwrap();
    write(&lab.lent.session, &lab.record, &lab.place, ticket)
}

fn state(lab: &Lab) -> Value {
    lab.look()["originals"][0]["state"].clone()
}

#[test]
fn the_entry_is_shown_first_and_leaves_only_on_the_yes() {
    let lab = ready("entry-takes");
    assert_eq!(state(&lab), "offer");
    let before = lab.agents_file();

    let asked = asks(&lab, "take").unwrap();

    assert_eq!(asked["kind"], "entry");
    assert_eq!(asked["does"], "takes");
    assert_eq!(asked["name"], "Claude Code");
    assert!(asked["raw"].as_str().unwrap().contains(OWN));
    assert_eq!(asked["at"], lab.settings.display().to_string().as_str());
    assert_eq!(lab.agents_file(), before);

    yes(&lab, &asked).unwrap();
    assert!(!lab.agents_file().contains(OWN));
    assert!(lab.agents_file().contains("run-hook"));
    assert_eq!(state(&lab), "taken");
    assert_eq!(asks(&lab, "take").unwrap(), json!({ "kind": "settled" }));
}

#[test]
fn an_entry_taken_out_goes_back_as_it_was() {
    let lab = ready("entry-returns");
    assert_eq!(asks(&lab, "return").unwrap(), json!({ "kind": "settled" }));
    let out = asks(&lab, "take").unwrap();
    yes(&lab, &out).unwrap();
    assert_eq!(asks(&lab, "forget"), Err(Refused::Unfit));

    let asked = asks(&lab, "return").unwrap();
    assert_eq!(asked["does"], "returns");
    yes(&lab, &asked).unwrap();

    assert!(lab.agents_file().contains(OWN));
    assert_eq!(state(&lab), "offer");
}

#[test]
fn an_entry_left_out_with_nothing_running_can_stay_out() {
    let lab = ready("entry-forgets");
    let out = asks(&lab, "take").unwrap();
    yes(&lab, &out).unwrap();
    std::fs::write(&lab.settings, "{}\n").unwrap();
    assert_eq!(state(&lab), "put-back");

    let asked = asks(&lab, "forget").unwrap();
    assert_eq!(asked["does"], "forgets");
    yes(&lab, &asked).unwrap();

    assert_eq!(lab.agents_file(), "{}\n");
    assert_eq!(asks(&lab, "forget").unwrap(), json!({ "kind": "settled" }));
}

#[test]
fn a_yes_is_only_for_the_entry_that_was_shown() {
    let lab = ready("entry-changed");
    let asked = asks(&lab, "take").unwrap();
    let edited = lab
        .agents_file()
        .replace("\"timeout\": 20", "\"timeout\": 21");
    let edited = match edited == lab.agents_file() {
        true => lab.agents_file().replace(OWN, ".claude/hooks/other.sh"),
        false => edited,
    };
    std::fs::write(&lab.settings, &edited).unwrap();

    assert!(matches!(
        yes(&lab, &asked),
        Err(Refused::Changed | Refused::Unfit)
    ));
    assert_eq!(lab.agents_file(), edited);
    assert_eq!(yes(&lab, &asked), Err(Refused::Missing));
}

#[test]
fn an_entry_of_a_hook_not_registered_is_unfit() {
    let lab = lab("entry-waiting");
    assert_eq!(asks(&lab, "take"), Err(Refused::Unfit));
}

#[test]
fn what_names_no_entry_is_refused() {
    let lab = ready("entry-invalid");
    let good = args(&lab, "take");
    let ask = |args: Value| {
        let said = answered(&lab.lent.session, &lab.record, &lab.place, &args);
        said.map_err(|fault| fault.why)
    };
    for (key, value) in [
        ("do", json!("drop")),
        ("do", Value::Null),
        ("agent", Value::Null),
        ("raw", json!("x")),
    ] {
        let mut bad = good.clone();
        bad[key] = value;
        assert_eq!(ask(bad), Err(Refused::Invalid), "{key}");
    }
    let mut away = good.clone();
    away["path"] = json!("{home}/.claude/other.json");
    assert_eq!(ask(away), Err(Refused::Missing));
    let mut blind = plugin("entry-invalid");
    blind.granted.retain(|one| one.id != "docs.read");
    assert_eq!(
        answered(&lab.lent.session, &blind, &lab.place, &good),
        Err(Refused::Missing.into())
    );
}

#[test]
fn a_ticket_dies_with_its_permission_and_with_the_plugin() {
    let mut set = set();
    written(&mut set, &body(GUARD, &[CLAUDE], SCRIPT));
    let lab = lab_of("entry-ticket", set);
    lab.registered();
    let asked = asks(&lab, "take").unwrap();
    crate::plugin_agents::hooks::disown(&lab.record.id);
    assert_eq!(yes(&lab, &asked), Err(Refused::Missing));

    let asked = asks(&lab, "take").unwrap();
    let mut without = plugin("entry-ticket");
    without.granted.retain(|one| one.id != "agents.hooks");
    let ticket = asked["ticket"].as_str().unwrap();
    assert_eq!(
        write(&lab.lent.session, &without, &lab.place, ticket),
        Err(lacking("agents.hooks", tisty_plugin::calls::Ask::Settings))
    );
    assert!(lab.agents_file().contains(OWN));
}

#[test]
fn two_entries_of_one_file_go_and_come_back_one_by_one() {
    let mut set = twofold();
    written(&mut set, &body(GUARD, &[CLAUDE], SCRIPT));
    let lab = lab_of("entry-twofold", set);
    lab.registered();
    let before = lab.agents_file();
    let own = |lab: &Lab| lab.agents_file().matches(OWN).count();
    let states = |lab: &Lab| {
        let all = lab.look()["originals"].as_array().unwrap().clone();
        all.iter()
            .map(|one| one["state"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!((own(&lab), states(&lab)), (2, vec![json!("offer"); 2]));

    for left in [1, 0] {
        let asked = asks(&lab, "take").unwrap();
        yes(&lab, &asked).unwrap();
        assert_eq!(own(&lab), left);
    }
    assert_eq!(states(&lab), vec![json!("taken"); 2]);
    assert_eq!(asks(&lab, "take").unwrap(), json!({ "kind": "settled" }));

    for back in [1, 2] {
        let asked = asks(&lab, "return").unwrap();
        yes(&lab, &asked).unwrap();
        assert_eq!(own(&lab), back);
    }
    assert_eq!(states(&lab), vec![json!("offer"); 2]);
    let bare = |text: &str| text.matches("\"Bash|PowerShell\"").count();
    assert_eq!((bare(&before), bare(&lab.agents_file())), (1, 1));
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
