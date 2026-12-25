use serde_json::json;
use tisty_plugin::manifest::{Reach, Root};
use tisty_plugin::trust::Provenance;

use super::*;
use crate::answers::agents_sync::tests::HERE;
use crate::plugin_agents::tests::{Lent, grant, holding, lend, room_with_yes};

fn plugin(id: &str) -> Installed {
    let all = ["agents.write", "agents.hooks"].map(|one| grant(one, Reach::Everything));
    let mut record = holding(all.to_vec());
    record
        .granted
        .push(grant("docs.read", Reach::Root(Root::Agents)));
    record.id = id.to_owned();
    record.provenance = Provenance::Reviewed;
    record
}

fn asks(lent: &Lent, by: &Installed, method: Method, args: &Value) -> Result<Value, Refused> {
    match method {
        Method::AgentsCreateSkill => {
            write::answered(&lent.session, by, &lent.homes, HERE, method, args)
        }
        _ => hooks::call(&lent.session, by, method, args),
    }
    .map_err(|fault| fault.why)
}

fn hook(name: &str) -> Saved {
    Saved::Hook {
        asked: NewHook {
            name: name.into(),
            event: "before-tool".into(),
            tools: "shell".into(),
            timeout: 20,
            agents: vec!["codex".into()],
            everyone: false,
        },
    }
}

fn documents(lent: &Lent) -> usize {
    held(&lent.session).state.docs.len()
}

#[test]
fn a_hook_told_in_part_opens_the_form_and_saving_it_makes_what_the_person_wrote() {
    let (lent, by) = (lend(room_with_yes()), plugin("form-hook"));
    let before = documents(&lent);
    let args = json!({ "kind": "new", "event": "stop" });

    let form = asks(&lent, &by, Method::AgentsCreateHook, &args).unwrap();

    assert_eq!(form["kind"], "form");
    assert_eq!(form["makes"], "hook");
    assert_eq!(form["told"], args);
    assert_eq!(documents(&lent), before);

    let ticket = form["ticket"].as_str().unwrap();
    let done = made(&lent.session, &by, ticket, &hook("guard.sh")).unwrap();
    assert!(done.told);
    assert_eq!(documents(&lent), before + 1);
    let again = made(&lent.session, &by, ticket, &hook("other.sh"));
    assert_eq!(again.unwrap_err().code, "gone");
}

#[test]
fn what_could_not_be_made_leaves_the_form_open_and_its_reason_said() {
    let (lent, by) = (lend(room_with_yes()), plugin("form-taken"));
    let args = json!({ "kind": "new" });
    let first = asks(&lent, &by, Method::AgentsCreateHook, &args).unwrap();
    made(
        &lent.session,
        &by,
        first["ticket"].as_str().unwrap(),
        &hook("guard.sh"),
    )
    .unwrap();

    let next = asks(&lent, &by, Method::AgentsCreateHook, &args).unwrap();
    let ticket = next["ticket"].as_str().unwrap();
    let taken = made(&lent.session, &by, ticket, &hook("guard.sh"));
    assert_eq!(taken.unwrap_err().code, "agentHookNameTaken");
    assert!(made(&lent.session, &by, ticket, &hook("other.sh")).is_ok());
}

#[test]
fn a_part_that_does_not_fit_is_refused_as_the_whole_would_be() {
    let (lent, by) = (lend(room_with_yes()), plugin("form-unfit"));
    let first = asks(
        &lent,
        &by,
        Method::AgentsCreateHook,
        &json!({ "kind": "new" }),
    )
    .unwrap();
    let ticket = first["ticket"].as_str().unwrap();
    made(&lent.session, &by, ticket, &hook("guard.sh")).unwrap();
    let secret = format!("Uses ghp_{}", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
    for (method, args, why) in [
        (
            Method::AgentsCreateHook,
            json!({ "kind": "new", "name": "bad name" }),
            Refused::Invalid,
        ),
        (
            Method::AgentsCreateHook,
            json!({ "kind": "new", "name": "guard.sh" }),
            Refused::Unfit,
        ),
        (
            Method::AgentsCreateHook,
            json!({ "kind": "new", "timeoutSeconds": 0 }),
            Refused::Invalid,
        ),
        (
            Method::AgentsCreateHook,
            json!({ "kind": "new", "agents": ["nobody"] }),
            Refused::Invalid,
        ),
        (
            Method::AgentsCreateHook,
            json!({ "kind": "new", "script": "x" }),
            Refused::Invalid,
        ),
        (
            Method::AgentsCreateHook,
            json!({ "kind": "found" }),
            Refused::Invalid,
        ),
        (
            Method::AgentsCreateSkill,
            json!({ "name": "Bad Name" }),
            Refused::Invalid,
        ),
        (
            Method::AgentsCreateSkill,
            json!({ "name": "tisty" }),
            Refused::Unfit,
        ),
        (
            Method::AgentsCreateSkill,
            json!({ "about": "one\ntwo" }),
            Refused::Invalid,
        ),
        (
            Method::AgentsCreateSkill,
            json!({ "about": secret }),
            Refused::Unfit,
        ),
        (
            Method::AgentsCreateSkill,
            json!({ "about": "Reads PDF\u{200b} files." }),
            Refused::Unfit,
        ),
        (
            Method::AgentsCreateSkill,
            json!({ "to": "nobody" }),
            Refused::Invalid,
        ),
        (
            Method::AgentsCreateSkill,
            json!({ "of": "x" }),
            Refused::Invalid,
        ),
    ] {
        assert_eq!(asks(&lent, &by, method, &args), Err(why), "{args}");
    }
}

#[test]
fn a_skill_form_makes_a_skill_and_nothing_else() {
    let (lent, by) = (lend(room_with_yes()), plugin("form-skill"));
    let args = json!({ "name": "pdf", "everyone": false });
    let form = asks(&lent, &by, Method::AgentsCreateSkill, &args).unwrap();
    assert_eq!(form["makes"], "skill");
    assert_eq!(form["told"], args);
    let before = documents(&lent);
    let ticket = form["ticket"].as_str().unwrap();

    let crossed = made(&lent.session, &by, ticket, &hook("guard.sh"));

    assert_eq!(crossed.unwrap_err().code, "gone");
    assert_eq!(documents(&lent), before);
}

#[test]
fn the_plugin_hears_of_what_it_may_read_alone_and_needs_its_permission_at_the_save() {
    let (lent, mut by) = (lend(room_with_yes()), plugin("form-blind"));
    for one in by.granted.iter_mut().filter(|one| one.id == "docs.read") {
        one.reach = Reach::Folder(ulid::Ulid::generate().to_string());
    }
    let args = json!({ "kind": "new" });
    let form = asks(&lent, &by, Method::AgentsCreateHook, &args).unwrap();
    let ticket = form["ticket"].as_str().unwrap();
    assert!(
        !made(&lent.session, &by, ticket, &hook("guard.sh"))
            .unwrap()
            .told
    );

    let form = asks(&lent, &by, Method::AgentsCreateHook, &args).unwrap();
    let ticket = form["ticket"].as_str().unwrap();
    by.granted.clear();
    let before = documents(&lent);
    let late = made(&lent.session, &by, ticket, &hook("other.sh"));
    assert_eq!(late.unwrap_err().code, "gone");
    assert_eq!(documents(&lent), before);
}

#[test]
fn a_form_dies_with_its_plugin() {
    let (lent, by) = (lend(room_with_yes()), plugin("form-disowned"));
    let form = asks(
        &lent,
        &by,
        Method::AgentsCreateHook,
        &json!({ "kind": "new" }),
    )
    .unwrap();
    hooks::disown(&by.id);
    let ticket = form["ticket"].as_str().unwrap();
    let late = made(&lent.session, &by, ticket, &hook("guard.sh"));
    assert_eq!(late.unwrap_err().code, "gone");
}
