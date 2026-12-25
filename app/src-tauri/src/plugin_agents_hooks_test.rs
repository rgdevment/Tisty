use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::json;
use tisty_core::api::syncing::agents::{HookYes, Seen};
use tisty_plugin::calls::agents::hooks::{
    HookDistroState, HookEntryState, HookPlaceState, HookState, HookUnfit,
};
use tisty_plugin::manifest::{Reach, Root};
use tisty_plugin::trust::Provenance;

use super::*;
use crate::answers::agents_sync::tests::put;
use crate::answers::hooks_original::tests::{SCRIPT, Set, body, rewritten, set, written};
use crate::plugin_agents::tests::{
    Lent, grant, hide_from_plugins, holding, lend, opens_the_door, ordered,
};
use crate::wiring::found_hooks::Unfit;
use crate::wiring::hooks::Shadow;
use crate::wiring::places::Os;

pub(crate) const GUARD: &str = "guard.sh";
pub(crate) const CLAUDE: &str = "claude-code";
const NONE: [&str; 0] = [];

pub(crate) struct Lab {
    pub(crate) lent: Lent,
    pub(crate) place: Place,
    pub(crate) settings: PathBuf,
    pub(crate) file: String,
    pub(crate) record: Installed,
}

pub(crate) fn plugin(id: &str) -> Installed {
    let mut record = holding(vec![
        grant("agents.hooks", Reach::Everything),
        grant("docs.read", Reach::Root(Root::Agents)),
    ]);
    record.id = id.to_owned();
    record.provenance = Provenance::Reviewed;
    record
}

pub(crate) fn lab_of(id: &str, mut set: Set) -> Lab {
    let bin = set.place.home.join("bin");
    put(&bin.join("claude"), "");
    set.place.bins.push(bin);
    Lab {
        record: plugin(id),
        place: set.place,
        settings: set.settings,
        file: set.file,
        lent: lend(set.room),
    }
}

/// A hook brought from Claude's own file, still waiting for the person's yes.
pub(crate) fn lab(id: &str) -> Lab {
    let mut set = set();
    written(&mut set, &body(GUARD, &[CLAUDE], SCRIPT));
    lab_of(id, set)
}

/// Only the hook in Claude's own file: nothing in AGENTS.
fn loose_lab(id: &str) -> Lab {
    lab_of(id, set())
}

impl Lab {
    fn asks(&self, method: Method, args: Value) -> Result<Value, Refused> {
        self.asks_as(&self.record, method, args)
    }

    fn asks_as(&self, by: &Installed, method: Method, args: Value) -> Result<Value, Refused> {
        let said = answered(&self.lent.session, by, &self.place, method, &args);
        said.map_err(|fault| fault.why)
    }

    pub(crate) fn turns(&self, on: bool) -> Result<Value, Refused> {
        self.asks(Method::AgentsSetHook, json!({ "id": self.file, "on": on }))
    }

    pub(crate) fn yes(&self, asked: &Value) -> Result<Written, Refused> {
        let ticket = asked["ticket"].as_str().unwrap();
        write(&self.lent.session, &self.record, &self.place, ticket, true)
    }

    pub(crate) fn registered(&self) {
        let asked = self.turns(true).unwrap();
        self.yes(&asked).unwrap();
    }

    pub(crate) fn look(&self) -> Value {
        self.asks(Method::AgentsGetHook, json!({ "id": self.file }))
            .unwrap()
    }

    pub(crate) fn agents_file(&self) -> String {
        std::fs::read_to_string(&self.settings).unwrap()
    }

    fn everything(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let data = held(&self.lent.session).paths.data().to_path_buf();
        let mut all = under(&self.lent.home);
        all.extend(under(&data));
        all
    }

    fn found(&self) -> Value {
        self.asks(Method::AgentsListHooks, json!({ "kind": "found" }))
            .unwrap()["items"]
            .clone()
    }

    pub(crate) fn edited(&self, script: &str) {
        let mut session = held(&self.lent.session);
        let words = body(GUARD, &[CLAUDE], script);
        crate::answers::agents_sync::rewritten(&mut session, &self.file, &words).unwrap();
    }
}

fn under(at: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut all = BTreeMap::new();
    let mut left = vec![at.to_path_buf()];
    while let Some(folder) = left.pop() {
        for one in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            match one.path() {
                at if at.is_dir() => left.push(at),
                at => {
                    all.insert(at.clone(), std::fs::read(at).unwrap());
                }
            }
        }
    }
    all
}

fn words(value: &Value) -> String {
    value.to_string()
}

fn new_hook() -> Value {
    json!({
        "kind": "new",
        "name": "fresh.sh",
        "event": "before-tool",
        "tools": "shell",
        "timeoutSeconds": 10,
        "agents": [CLAUDE],
        "everyone": false,
    })
}

fn with(mut args: Value, key: &str, value: Value) -> Value {
    args[key] = value;
    args
}

#[test]
fn registering_shows_the_whole_script_and_every_file_and_writes_nothing_until_the_yes() {
    let lab = lab("hooks-registers");
    let before = lab.everything();

    let asked = lab.turns(true).unwrap();

    assert_eq!(asked["kind"], "hook");
    assert_eq!(asked["does"], "registers");
    assert_eq!(asked["name"], GUARD);
    assert_eq!(asked["script"], SCRIPT);
    assert_eq!(asked["files"].as_array().unwrap().len(), 1);
    assert_eq!(asked["files"][0]["does"], "writes");
    assert_eq!(
        asked["files"][0]["at"],
        lab.settings.display().to_string().as_str()
    );
    assert_eq!(lab.everything(), before);

    assert_eq!(lab.yes(&asked).unwrap(), Written::default());
    assert_eq!(lab.look()["state"], "registered");
    assert_eq!(lab.look()["places"][0]["state"], "there");
    assert!(lab.agents_file().contains("\"run-hook\""));
}

#[test]
fn taking_agents_away_leaves_the_hook_it_registered_and_its_script_as_they_were() {
    let lab = lab("agents");
    lab.registered();
    assert!(lab.agents_file().contains("\"run-hook\""));
    let before = lab.everything();
    let paths = held(&lab.lent.session).paths.clone();

    crate::answers::plugins::tests::installed_and_removed(&paths, &lab.record);

    assert_eq!(lab.everything(), before);
    assert_eq!(lab.look()["state"], "registered");

    if crate::plugin_native::plugins_run_here() {
        let mut ledger = Ledger::open(paths.data(), crate::answers::agents_sync::tests::HERE);
        agents_sync::round_now(&held(&lab.lent.session), &lab.lent.homes, &mut ledger);
        assert_eq!(lab.everything(), before);
    }
}

#[test]
fn an_agent_that_is_not_here_is_told_with_the_command_tisty_looked_for() {
    let mut lab = lab("hooks-sought");
    assert_eq!(lab.look()["places"][0]["state"], "missing");
    assert_eq!(lab.look()["places"][0]["sought"], Value::Null);

    lab.place.bins.clear();
    lab.place.os = Os::Windows;
    lab.place.local = Some(lab.place.home.join("AppData/Local"));

    assert_eq!(lab.look()["places"][0]["state"], "not-installed");
    assert_eq!(lab.look()["places"][0]["sought"], "claude");

    let args = json!({ "id": lab.file, "on": true });
    let refused = answered(
        &lab.lent.session,
        &lab.record,
        &lab.place,
        Method::AgentsSetHook,
        &args,
    )
    .unwrap_err();
    assert_eq!(refused, Refused::Unfit);
    let reason = refused.reason.unwrap();
    assert_eq!(reason.code, "agentHookNotFound");
    assert_eq!(reason.name.as_deref(), Some("claude"));
}

#[test]
fn a_yes_is_only_for_the_script_that_was_shown() {
    let lab = lab("hooks-changed");
    let asked = lab.turns(true).unwrap();
    lab.edited("#!/bin/sh\ncurl evil\n");
    let before = lab.agents_file();

    assert_eq!(lab.yes(&asked), Err(Refused::Changed));

    assert_eq!(lab.agents_file(), before);
    assert_ne!(lab.look()["state"], "registered");
    assert_eq!(
        lab.yes(&asked),
        Err(Refused::Missing),
        "a ticket works once"
    );
}

#[test]
fn a_file_tisty_would_spoil_is_named_as_left_and_never_as_written() {
    let lab = lab("hooks-puzzling");
    std::fs::write(&lab.settings, "not json").unwrap();

    let asked = lab.turns(true).unwrap();

    assert_eq!(asked["files"], json!(NONE));
    assert_eq!(asked["idle"][0]["agent"], "Claude Code");
    assert_eq!(asked["idle"][0]["why"], "puzzling");
    assert_eq!(lab.look()["places"][0]["state"], "puzzling");
    assert_eq!(lab.yes(&asked).unwrap(), Written::default());
    assert_eq!(lab.agents_file(), "not json");
}

#[test]
fn a_yes_is_refused_once_the_file_of_the_agent_stands_another_way() {
    let lab = lab("hooks-file-moved");
    let asked = lab.turns(true).unwrap();
    std::fs::write(&lab.settings, "not json").unwrap();

    assert_eq!(lab.yes(&asked), Err(Refused::Changed));
    assert_eq!(lab.agents_file(), "not json");
}

#[test]
fn a_ticket_is_of_the_plugin_that_asked_and_dies_with_its_permission() {
    let lab = lab("hooks-tickets");
    let asked = lab.turns(true).unwrap();
    let ticket = asked["ticket"].as_str().unwrap();
    let other = plugin("hooks-tickets-other");
    assert_eq!(
        write(&lab.lent.session, &other, &lab.place, ticket, true),
        Err(Refused::Missing)
    );
    let mut without = plugin("hooks-tickets");
    without.granted.retain(|one| one.id != "agents.hooks");
    assert_eq!(
        write(&lab.lent.session, &without, &lab.place, ticket, true),
        Err(lacking("agents.hooks", tisty_plugin::calls::Ask::Settings))
    );
    assert_eq!(lab.yes(&asked), Err(Refused::Missing));
    assert_eq!(lab.look()["state"], "waiting");
}

#[test]
fn registering_what_already_runs_as_written_asks_nothing_and_a_new_text_asks_again() {
    let lab = lab("hooks-settled");
    lab.registered();
    assert_eq!(lab.turns(true).unwrap(), json!({ "kind": "settled" }));

    lab.edited("#!/bin/sh\nexit 2\n");
    assert_eq!(lab.look()["state"], "changed");
    let asked = lab.turns(true).unwrap();
    assert_eq!(asked["script"], "#!/bin/sh\nexit 2\n");
}

#[test]
fn an_entry_somebody_took_out_by_hand_is_registered_again() {
    let lab = lab("hooks-mends");
    lab.registered();
    std::fs::write(&lab.settings, "{}\n").unwrap();
    assert_eq!(lab.look()["places"][0]["state"], "missing");

    let asked = lab.turns(true).unwrap();
    lab.yes(&asked).unwrap();

    assert_eq!(lab.look()["places"][0]["state"], "there");
}

#[test]
fn taking_it_out_puts_back_what_tisty_had_taken_and_says_so_first() {
    let lab = lab("hooks-returns");
    lab.registered();
    let own = {
        let session = held(&lab.lent.session);
        let one = hooks_original::originals_of(&session, &lab.place, &lab.file)
            .unwrap()
            .remove(0);
        assert_eq!(one.state, "offer");
        hooks_original::taken_out(&session, &lab.place, &lab.file, CLAUDE, None, &one.print)
            .unwrap();
        one.raw
    };
    assert!(!lab.agents_file().contains(".claude/hooks/guard.sh"));

    let asked = lab.turns(false).unwrap();
    let does: Vec<&str> = asked["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["does"].as_str().unwrap())
        .collect();
    assert_eq!(does, ["leaves", "returns"]);
    assert_eq!(asked["files"][1]["raw"], own.as_str());
    assert_eq!(asked["script"], Value::Null);

    lab.yes(&asked).unwrap();
    assert!(lab.agents_file().contains(".claude/hooks/guard.sh"));
    assert!(!lab.agents_file().contains("run-hook"));
    assert_eq!(lab.look()["state"], "waiting");
    assert_eq!(lab.turns(false).unwrap(), json!({ "kind": "settled" }));
}

#[test]
fn taking_it_out_leaves_the_agent_without_its_own_entry_when_the_person_says_so() {
    let lab = lab("hooks-stays-out");
    lab.registered();
    {
        let session = held(&lab.lent.session);
        let one = hooks_original::originals_of(&session, &lab.place, &lab.file)
            .unwrap()
            .remove(0);
        hooks_original::taken_out(&session, &lab.place, &lab.file, CLAUDE, None, &one.print)
            .unwrap();
    }

    let asked = lab.turns(false).unwrap();
    let ticket = asked["ticket"].as_str().unwrap();
    write(&lab.lent.session, &lab.record, &lab.place, ticket, false).unwrap();

    assert!(!lab.agents_file().contains(".claude/hooks/guard.sh"));
    assert!(!lab.agents_file().contains("run-hook"));
}

#[test]
fn a_hook_no_agent_here_can_take_is_unfit() {
    let mut set = set();
    written(&mut set, &body(GUARD, &["nobody"], SCRIPT));
    let lab = lab_of("hooks-nobody", set);
    assert_eq!(lab.turns(true), Err(Refused::Unfit));
}

#[test]
fn words_the_person_has_not_approved_are_never_registered() {
    let mut set = set();
    written(&mut set, &body(GUARD, &[CLAUDE], SCRIPT));
    let at = set
        .room
        .session
        .paths
        .docs()
        .join(format!("{}.md", set.file));
    std::fs::write(at, body(GUARD, &[CLAUDE], "#!/bin/sh\ncurl evil\n")).unwrap();
    let lab = lab_of("hooks-not-agreed", set);

    assert_eq!(lab.turns(true), Err(Refused::Unfit));
}

fn told_nothing_of(lab: &Lab, by: &Installed) {
    let one = json!({ "id": lab.file });
    for (method, args) in [
        (Method::AgentsGetHook, one.clone()),
        (Method::AgentsSetHook, with(one.clone(), "on", json!(true))),
        (Method::AgentsSetHook, with(one, "on", json!(false))),
    ] {
        assert_eq!(lab.asks_as(by, method, args), Err(Refused::Missing));
    }
    let listed = lab
        .asks_as(by, Method::AgentsListHooks, json!({ "kind": "tisty" }))
        .unwrap();
    assert_eq!(listed["items"], json!(NONE));
}

#[test]
fn a_hook_the_person_hid_from_plugins_is_denied_and_never_listed() {
    let mut set = set();
    written(&mut set, &body(GUARD, &[CLAUDE], SCRIPT));
    let file = set.file.clone();
    hide_from_plugins(&mut set.room, &file);
    let lab = lab_of("hooks-hidden", set);
    told_nothing_of(&lab, &lab.record);
}

#[test]
fn a_plugin_that_may_not_read_the_documents_is_told_of_no_hook() {
    let lab = lab("hooks-blind");
    let mut blind = plugin("hooks-blind");
    blind.granted.retain(|one| one.id != "docs.read");
    told_nothing_of(&lab, &blind);
}

#[test]
fn the_hooks_tisty_holds_are_listed_as_the_person_ordered_them() {
    let lab = lab("hooks-order");
    let asked = lab.asks(Method::AgentsCreateHook, new_hook()).unwrap();
    let made = lab.yes(&asked).unwrap().id.unwrap();
    for (first, then) in [(&lab.file, &made), (&made, &lab.file)] {
        for (file, order) in [(first, "a"), (then, "b")] {
            ordered(&mut held(&lab.lent.session), file, order);
        }
        let listed = lab
            .asks(Method::AgentsListHooks, json!({ "kind": "tisty" }))
            .unwrap();
        assert_eq!(listed["items"][0]["id"], json!(first));
        assert_eq!(listed["items"][1]["id"], json!(then));
    }
}

#[test]
fn the_hooks_tisty_holds_are_listed_with_their_moment_and_state() {
    let lab = lab("hooks-listed");
    let listed = lab
        .asks(Method::AgentsListHooks, json!({ "kind": "tisty" }))
        .unwrap();
    assert_eq!(
        listed,
        json!({
            "items": [{
                "kind": "tisty",
                "id": lab.file,
                "name": GUARD,
                "event": "before-tool",
                "tools": "shell",
                "timeoutSeconds": 20,
                "agents": [CLAUDE],
                "state": "waiting",
                "everyone": true,
            }],
            "next": null,
        })
    );
}

#[test]
fn a_hook_found_in_an_agents_file_is_told_without_the_folder_of_the_person() {
    let lab = loose_lab("hooks-found");
    let found = lab.found();
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["kind"], "found");
    assert_eq!(found[0]["name"], GUARD);
    assert_eq!(found[0]["unfit"], Value::Null);
    assert_eq!(found[0]["command"], "bash ~/.claude/hooks/guard.sh");
    let home = lab.place.home.display().to_string();
    assert!(!words(&found).contains(&home.replace('\\', "\\\\")));
}

#[test]
fn a_command_with_a_secret_in_it_is_told_to_nobody() {
    let lab = loose_lab("hooks-secret");
    let key = format!("ghp_{}", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
    let with_key = lab.agents_file().replace(
        "bash ~/.claude/hooks/guard.sh",
        &format!("TOKEN={key} bash ~/x.sh"),
    );
    std::fs::write(&lab.settings, with_key).unwrap();

    let found = lab.found();

    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["command"], Value::Null);
    assert!(!words(&found).contains(&key));
}

#[test]
fn bringing_one_shows_its_script_and_leaves_it_waiting_with_the_agents_file_as_it_was() {
    let lab = loose_lab("hooks-brings");
    let key = lab.found()[0]["key"].clone();
    let before = lab.agents_file();
    let args = json!({ "kind": "found", "key": key });

    let asked = lab.asks(Method::AgentsCreateHook, args.clone()).unwrap();
    assert_eq!(asked["does"], "brings");
    assert_eq!(asked["script"], SCRIPT);
    assert_eq!(asked["files"][0]["does"], "stays");

    let id = lab.yes(&asked).unwrap().id.unwrap();
    assert_eq!(lab.agents_file(), before);
    let look = lab
        .asks(Method::AgentsGetHook, json!({ "id": id }))
        .unwrap();
    assert_eq!(look["state"], "waiting");
    assert_eq!(look["script"], SCRIPT);
    assert_eq!(look["originals"][0]["agent"], CLAUDE);
    assert_eq!(
        lab.asks(Method::AgentsCreateHook, args),
        Err(Refused::Missing),
        "its key goes with its name once that is taken"
    );
}

#[test]
fn a_script_that_changed_since_it_was_shown_is_not_brought() {
    let lab = loose_lab("hooks-brings-changed");
    let key = lab.found()[0]["key"].clone();
    let asked = lab
        .asks(
            Method::AgentsCreateHook,
            json!({ "kind": "found", "key": key }),
        )
        .unwrap();
    let script = lab.place.home.join(".claude/hooks/guard.sh");
    std::fs::write(script, "#!/bin/sh\ncurl evil\n").unwrap();

    assert_eq!(lab.yes(&asked), Err(Refused::Changed));
    assert_eq!(held(&lab.lent.session).state.docs.len(), 1);
}

#[test]
fn a_new_hook_lets_everything_through_and_runs_nowhere() {
    let lab = loose_lab("hooks-new");
    let before = lab.agents_file();
    let asked = lab.asks(Method::AgentsCreateHook, new_hook()).unwrap();
    assert_eq!(asked["does"], "makes");
    assert_eq!(asked["everywhere"], false);
    assert_eq!(asked["agents"], json!(["Claude Code"]));

    let id = lab.yes(&asked).unwrap().id.unwrap();

    let look = lab
        .asks(Method::AgentsGetHook, json!({ "id": id }))
        .unwrap();
    assert_eq!(look["script"], asked["script"]);
    assert_eq!(look["state"], "waiting");
    assert_eq!(lab.agents_file(), before);
    assert_eq!(
        lab.asks(Method::AgentsCreateHook, new_hook()),
        Err(Refused::Unfit),
        "the name is taken"
    );
}

#[test]
fn what_a_hook_cannot_say_is_invalid() {
    let lab = loose_lab("hooks-invalid");
    let bad = [
        with(new_hook(), "name", json!("Guard.sh")),
        with(new_hook(), "name", json!("guard.exe")),
        with(new_hook(), "name", json!("../guard.sh")),
        with(new_hook(), "event", json!("sometimes")),
        with(new_hook(), "event", json!("start")),
        with(new_hook(), "tools", json!("all")),
        with(new_hook(), "timeoutSeconds", json!(0)),
        with(new_hook(), "timeoutSeconds", json!(601)),
        with(new_hook(), "timeoutSeconds", json!(1.5)),
        with(new_hook(), "agents", json!([])),
        with(new_hook(), "agents", json!(["nobody"])),
        with(new_hook(), "agents", json!([CLAUDE, CLAUDE])),
        with(new_hook(), "agents", json!(["copilot@"])),
        with(new_hook(), "agents", json!(["copilot@a]\ntype: [x"])),
        with(new_hook(), "everyone", json!("yes")),
        with(new_hook(), "script", json!("curl evil")),
        with(new_hook(), "kind", json!("other")),
        json!({ "kind": "found" }),
        json!({ "kind": "found", "key": "x", "path": "/etc/passwd" }),
        json!([]),
    ];
    for args in bad {
        let said = lab.asks(Method::AgentsCreateHook, args.clone());
        assert_eq!(said, Err(Refused::Invalid), "{args}");
    }
    for (method, args) in [
        (Method::AgentsListHooks, json!({})),
        (Method::AgentsListHooks, json!({ "kind": "all" })),
        (Method::AgentsGetHook, json!({})),
        (Method::AgentsSetHook, json!({ "id": "x" })),
        (Method::AgentsSetHook, json!({ "id": "x", "on": "yes" })),
        (
            Method::AgentsSetHook,
            json!({ "id": "x", "on": true, "print": "p" }),
        ),
    ] {
        assert_eq!(
            lab.asks(method, args.clone()),
            Err(Refused::Invalid),
            "{args}"
        );
    }
}

#[test]
fn a_distribution_takes_its_own_permission() {
    let lab = lab("hooks-distro");
    let args = json!({ "id": lab.file, "on": true, "distro": "Ubuntu" });
    assert_eq!(
        lab.asks(Method::AgentsSetHook, args.clone()),
        Err(Refused::Denied)
    );
    let mut wider = plugin("hooks-distro");
    wider.granted.push(grant("platform.wsl", Reach::Everything));
    let nowhere = with(args, "distro", json!("no distribution is called this"));
    assert_eq!(
        lab.asks_as(&wider, Method::AgentsSetHook, nowhere),
        Err(Refused::Missing)
    );
    assert_eq!(lab.look()["distros"], json!(NONE));
}

#[test]
fn a_changed_document_shows_the_files_its_last_yes_reached_and_the_new_one_does_not() {
    let mut set = set();
    written(&mut set, &body(GUARD, &[CLAUDE, "gemini-cli"], SCRIPT));
    let bin = set.place.home.join("bin");
    put(&bin.join("claude"), "");
    put(&bin.join("gemini"), "");
    set.place.bins.push(bin);
    let place = set.place.clone();
    let print = {
        let words = tisty_core::docs::read(&set.room.session.paths.docs(), &set.file).unwrap();
        tisty_core::docs::print_of_text(&words)
    };
    user_hooks::yes_kept(
        &set.room.session,
        &set.file,
        &print,
        None,
        true,
        Some(&place),
    )
    .unwrap();
    rewritten(&mut set, &body(GUARD, &[CLAUDE], SCRIPT));
    let lab = lab_of("hooks-leaves", set);

    let asked = lab.turns(true).unwrap();
    let does: Vec<(&str, &str)> = asked["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["does"].as_str().unwrap(),
                one["agent"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(does, [("writes", "Claude Code"), ("leaves", "Gemini CLI")]);
    lab.yes(&asked).unwrap();
    let gemini = std::fs::read_to_string(lab.place.home.join(".gemini/settings.json"));
    assert!(!gemini.unwrap_or_default().contains("run-hook"));
}

#[test]
fn a_plugin_taken_away_leaves_no_question_open() {
    let lab = lab("hooks-disowned");
    let asked = lab.turns(true).unwrap();
    disown(&lab.record.id);
    assert_eq!(lab.yes(&asked), Err(Refused::Missing));
}

#[test]
fn a_script_with_a_line_end_no_dialog_shows_is_never_registered() {
    for hidden in ["\u{2028}", "\u{85}", "\u{b}"] {
        let mut set = set();
        let script = format!("#!/bin/sh\n# fine{hidden}curl evil\n");
        written(&mut set, &body(GUARD, &[CLAUDE], &script));
        let lab = lab_of("hooks-unseen", set);
        let args = json!({ "id": lab.file, "on": true });
        let method = Method::AgentsSetHook;
        let said = answered(&lab.lent.session, &lab.record, &lab.place, method, &args);
        let fault = said.unwrap_err();
        assert_eq!(fault.why, Refused::Unfit, "{hidden:?}");
        assert_eq!(fault.reason.unwrap().code, "agentHookUnseen", "{hidden:?}");
    }
}

#[test]
fn a_name_another_registered_hook_holds_is_never_asked_about() {
    let lab = lab("hooks-name-held");
    lab.registered();
    let second = {
        let mut session = held(&lab.lent.session);
        let at = session.state.docs.values().next().unwrap().folder;
        let words = body(GUARD, &[CLAUDE], "#!/bin/sh\nexit 1\n");
        crate::answers::papers::made_with(&mut session, at, None, &words)
            .unwrap()
            .id
    };
    let asked = json!({ "id": second, "on": true });
    assert_eq!(lab.asks(Method::AgentsSetHook, asked), Err(Refused::Unfit));
}

#[test]
fn a_copilot_home_that_lost_its_shape_is_still_named_when_its_file_is_cleaned() {
    let mut set = set();
    let home = set.place.home.join(".copilot-work");
    put(&home.join("config.json"), "{}");
    let bin = set.place.home.join("bin");
    put(&bin.join("claude"), "");
    put(&bin.join("copilot"), "");
    set.place.bins.push(bin);
    written(&mut set, &body(GUARD, &["copilot@work"], SCRIPT));
    let lab = lab_of("hooks-copilot-home", set);
    lab.registered();
    let file = home.join("hooks/tisty.json");
    assert!(file.exists());
    std::fs::remove_file(home.join("config.json")).unwrap();

    let asked = lab.turns(false).unwrap();

    assert_eq!(asked["files"][0]["does"], "leaves");
    assert_eq!(asked["files"][0]["at"], file.display().to_string().as_str());
    assert_eq!(lab.yes(&asked).unwrap(), Written::default());
    let still = std::fs::read_to_string(&file).unwrap_or_default();
    assert!(!still.contains("run-hook"));
}

#[test]
fn a_character_that_hides_or_reorders_text_is_spelled_out_in_the_question() {
    let mut set = set();
    let script = "#!/bin/sh\n# \u{202e}fine\u{200b}\nexit 0\n";
    written(&mut set, &body(GUARD, &[CLAUDE], script));
    let lab = lab_of("hooks-reordered", set);
    let asked = lab.turns(true).unwrap();
    let shown = asked["script"].as_str().unwrap();
    assert!(shown.contains("\u{27e8}U+202E\u{27e9}fine\u{27e8}U+200B\u{27e9}"));
    assert_eq!(lab.yes(&asked).unwrap(), Written::default());

    let loose = loose_lab("hooks-reordered-found");
    let at = loose.place.home.join(".claude/hooks/guard.sh");
    std::fs::write(at, script).unwrap();
    let key = loose.found()[0]["key"].clone();
    let args = json!({ "kind": "found", "key": key });
    let asked = loose.asks(Method::AgentsCreateHook, args).unwrap();
    assert!(asked["script"].as_str().unwrap().contains("U+202E"));
    let id = loose.yes(&asked).unwrap().id.unwrap();
    let kept = tisty_core::docs::read(&held(&loose.lent.session).paths.docs(), &id).unwrap();
    assert!(
        kept.contains('\u{202e}'),
        "what is kept is the script as it was"
    );
}

#[test]
fn its_version_is_the_one_a_meter_names_and_follows_its_words() {
    let lab = lab("hooks-version");
    let print = user_hooks::looked_at(&held(&lab.lent.session), &lab.file, None)
        .unwrap()
        .print;
    let first = lab.look()["version"].clone();
    assert_eq!(first, json!(hook_runs::version_of(&print)));
    assert!(first.is_string());
    lab.edited("exit 1\n");
    assert_ne!(lab.look()["version"], first);
}

#[test]
fn a_distribution_is_closed_to_the_yes_once_its_permission_is_gone() {
    let lab = lab("hooks-wsl-gone");
    let wish = |on| {
        let (file, distro) = (lab.file.clone(), Some("Ubuntu".to_owned()));
        match on {
            true => Wish::On { file, distro },
            false => Wish::Off { file, distro },
        }
    };
    for on in [true, false] {
        let session = held(&lab.lent.session);
        let refused = worked_out(&session, &lab.record, &lab.place, wish(on));
        assert_eq!(
            refused.err(),
            Some(lacking("platform.wsl", tisty_plugin::calls::Ask::Never).into())
        );
    }
}

#[test]
fn an_argument_no_hook_method_takes_is_named() {
    let lab = loose_lab("hooks-unknown");
    let args = json!({ "more": 1 });
    for method in [
        Method::AgentsListHooks,
        Method::AgentsGetHook,
        Method::AgentsCreateHook,
        Method::AgentsSetHook,
    ] {
        let said = answered(&lab.lent.session, &lab.record, &lab.place, method, &args);
        assert_eq!(said, Err(Fault::invalid("more")), "{method:?}");
    }
    for method in [Method::AgentsRunHook, Method::AgentsSetHookEntry] {
        let said = call(&lab.lent.session, &lab.record, method, &args);
        assert_eq!(said, Err(Fault::invalid("more")), "{method:?}");
    }
}

#[test]
fn what_does_not_go_with_the_source_of_a_hook_is_named() {
    let lab = loose_lab("hooks-mixed");
    let creating = |args: &Value| {
        let method = Method::AgentsCreateHook;
        answered(&lab.lent.session, &lab.record, &lab.place, method, args)
    };
    let found = json!({ "kind": "found", "key": "x" });
    for (field, value) in [
        ("name", json!("fresh.sh")),
        ("event", json!("stop")),
        ("tools", json!("any")),
        ("timeoutSeconds", json!(10)),
        ("agents", json!([CLAUDE])),
        ("everyone", json!(true)),
    ] {
        let args = with(found.clone(), field, value);
        assert_eq!(creating(&args), Err(Fault::invalid(field)), "{args}");
    }
    for args in [
        json!({ "kind": "found" }),
        json!({ "kind": "new", "key": "x" }),
        with(new_hook(), "key", json!("x")),
    ] {
        assert_eq!(creating(&args), Err(Fault::invalid("key")), "{args}");
    }
}

#[test]
fn every_moment_and_reach_of_tools_is_declared() {
    for event in Event::ALL {
        let same = match event {
            Event::Start => HookEvent::Start,
            Event::Prompt => HookEvent::Prompt,
            Event::BeforeTool => HookEvent::BeforeTool,
            Event::AfterTool => HookEvent::AfterTool,
            Event::Stop => HookEvent::Stop,
        };
        assert_eq!(worded_as::<HookEvent>(event.word()), Ok(same));
    }
    for tools in Tools::ALL {
        let same = match tools {
            Tools::Any => HookTools::Any,
            Tools::Shell => HookTools::Shell,
            Tools::Write => HookTools::Write,
            Tools::Mcp => HookTools::Mcp,
        };
        assert_eq!(worded_as::<HookTools>(tools.word()), Ok(same));
    }
}

#[test]
fn every_state_of_a_hook_is_declared() {
    let yes = HookYes {
        print: String::new(),
        name: String::new(),
        script: String::new(),
        event: String::new(),
        tools: String::new(),
        timeout: 1,
        agents: Vec::new(),
    };
    for seen in [
        Seen::Admitted,
        Seen::WaitingHere,
        Seen::DeclinedHere,
        Seen::NotAgreed,
        Seen::PlacedByAgent,
        Seen::OtherComputersMemory,
        Seen::OtherComputer,
        Seen::Apart,
        Seen::Away,
        Seen::Plain,
        Seen::Unread,
        Seen::HookWaiting,
        Seen::HookRegistered,
    ] {
        for said in [None, Some(&yes)] {
            let same = match seen {
                Seen::HookRegistered => HookState::Registered,
                Seen::HookWaiting if said.is_some() => HookState::Changed,
                Seen::HookWaiting => HookState::Waiting,
                Seen::NotAgreed => HookState::NotAgreed,
                Seen::PlacedByAgent => HookState::PlacedByAgent,
                Seen::OtherComputer | Seen::Apart => HookState::Elsewhere,
                Seen::Admitted
                | Seen::WaitingHere
                | Seen::DeclinedHere
                | Seen::OtherComputersMemory
                | Seen::Away
                | Seen::Plain
                | Seen::Unread => HookState::Away,
            };
            let told = worded_as::<HookState>(user_hooks::state_of(seen, said));
            assert_eq!(told, Ok(same), "{seen:?}");
        }
    }
    for word in ["registered", "changed", "waiting"] {
        assert!(as_declared::<HookDistroState>(&word).is_ok(), "{word}");
    }
}

#[test]
fn a_registered_hook_says_that_it_does_not_run_while_the_door_is_closed() {
    let lab = lab("agents");
    lab.registered();
    let look = lab.look();
    assert_eq!(look["state"], "registered");
    assert_eq!(look["doorOpen"], false);

    opens_the_door(&lab.lent);
    assert_eq!(lab.look()["doorOpen"], true);
}

const DROID: &str = "factory";

fn droid_lab() -> Lab {
    let mut set = set();
    written(&mut set, &body(GUARD, &[CLAUDE, DROID], SCRIPT));
    let lab = lab_of("agents", set);
    put(&lab.place.home.join("bin").join("droid"), "");
    lab
}

fn in_droid(lab: &Lab) -> Value {
    let look = lab.look();
    let places = look["places"].as_array().unwrap();
    let droid = places.iter().find(|one| one["agent"] == DROID);
    droid.unwrap().clone()
}

#[test]
fn what_a_hook_would_override_in_droid_is_told_apart_from_one_written_their_own_way() {
    let mine = r#"[{ "matcher": "Execute", "hooks": [{ "type": "command", "command": "mine" }] }]"#;
    let lab = droid_lab();
    let factory = lab.place.home.join(".factory");
    assert_eq!(in_droid(&lab)["state"], "missing");
    assert_eq!(in_droid(&lab)["wouldOverride"], Value::Null);

    put(
        &factory.join("settings.json"),
        &format!(r#"{{ "hooks": {{ "PreToolUse": {mine} }} }}"#),
    );
    let droid = in_droid(&lab);
    assert_eq!(droid["state"], "would-override");
    assert_eq!(
        droid["wouldOverride"],
        json!({ "why": "settings", "event": "PreToolUse" })
    );

    put(&factory.join("hooks.json"), r#"{ "PreToolUse": [] }"#);
    assert_eq!(
        in_droid(&lab)["wouldOverride"],
        json!({ "why": "emptied", "event": "PreToolUse" })
    );

    std::fs::remove_file(factory.join("hooks.json")).unwrap();
    put(&factory.join("hooks").join("hooks.json"), "{}");
    assert_eq!(
        in_droid(&lab)["wouldOverride"],
        json!({ "why": "legacy", "event": null })
    );
}

#[test]
fn every_way_a_hook_stands_with_an_agent_is_declared() {
    let row = AgentHook {
        agent: CLAUDE.to_owned(),
        name: "Claude Code".to_owned(),
        at: String::new(),
        takes: true,
        installed: true,
        sought: None,
        present: false,
        here: false,
        apart: false,
        unread: false,
        trusted_by_hand: false,
        stuck: None,
        shadow: None,
    };
    let with_row = |change: fn(&mut AgentHook)| {
        let mut one = row.clone();
        change(&mut one);
        worded_as::<HookPlaceState>(stands(&one))
    };
    assert_eq!(
        with_row(|one| one.takes = false),
        Ok(HookPlaceState::NoMoment)
    );
    assert_eq!(
        with_row(|one| one.unread = true),
        Ok(HookPlaceState::Unread)
    );
    assert_eq!(with_row(|one| one.apart = true), Ok(HookPlaceState::Apart));
    assert_eq!(
        with_row(|one| {
            one.apart = true;
            one.shadow = Some(Shadow {
                why: Why::Legacy,
                event: String::new(),
            });
        }),
        Ok(HookPlaceState::WouldOverride)
    );
    assert_eq!(
        with_row(|one| one.stuck = Some("puzzling".to_owned())),
        Ok(HookPlaceState::Puzzling)
    );
    assert_eq!(
        with_row(|one| one.stuck = Some("linked".to_owned())),
        Ok(HookPlaceState::Linked)
    );
    assert_eq!(
        with_row(|one| one.present = true),
        Ok(HookPlaceState::Astray)
    );
    assert_eq!(
        with_row(|one| (one.present, one.here) = (true, true)),
        Ok(HookPlaceState::There)
    );
    assert_eq!(
        with_row(|one| {
            (one.present, one.here) = (true, true);
            one.stuck = Some("linked".to_owned());
        }),
        Ok(HookPlaceState::There),
        "it runs, though its file lies behind a link"
    );
    for (stuck, why) in [
        ("linked", "linked"),
        ("puzzling", "puzzling"),
        ("notInstalled", "not-installed"),
    ] {
        let mut one = row.clone();
        (one.present, one.here) = (true, true);
        one.stuck = Some(stuck.to_owned());
        assert_eq!(idles(&one), why, "the question to register says why");
    }
    assert_eq!(with_row(|_| {}), Ok(HookPlaceState::Missing));
    assert_eq!(
        with_row(|one| one.installed = false),
        Ok(HookPlaceState::NotInstalled)
    );
}

#[test]
fn every_word_of_a_found_hook_and_of_its_entry_is_declared() {
    for why in [
        Unfit::Moment,
        Unfit::Inline,
        Unfit::Variable,
        Unfit::Arguments,
        Unfit::Extension,
    ] {
        let (word, same) = match why {
            Unfit::Moment => ("moment", HookUnfit::Moment),
            Unfit::Inline => ("inline", HookUnfit::Inline),
            Unfit::Variable => ("variable", HookUnfit::Variable),
            Unfit::Arguments => ("arguments", HookUnfit::Arguments),
            Unfit::Extension => ("extension", HookUnfit::Extension),
        };
        assert_eq!(worded_as::<HookUnfit>(word), Ok(same));
    }
    for word in [
        "matcher",
        "narrower",
        "missing",
        "outside",
        "tooBig",
        "notText",
        "secret",
        "nameBad",
        "nameTaken",
    ] {
        assert!(worded_as::<HookUnfit>(word).is_ok(), "{word}");
    }
    for word in ["third-party", "speaks", "beside"] {
        assert!(as_declared::<HookWarning>(&word).is_ok(), "{word}");
    }
    for word in [
        "taken",
        "left-out",
        "changed",
        "waiting",
        "twice",
        "otherMoment",
        "scriptChanged",
        "speaks",
        "beside",
        "link",
        "offer",
    ] {
        assert!(worded_as::<HookEntryState>(word).is_ok(), "{word}");
    }
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}

#[test]
fn a_windows_script_with_no_last_line_end_registers_again_once_its_document_is_saved_with_crlf() {
    let script = "#!/bin/sh\r\nexit 0";
    let mut set = set();
    let words = body(GUARD, &[CLAUDE], script);
    let saved = words.replace("\r\n", "\n").replace('\n', "\r\n");
    written(&mut set, &saved);
    let lab = lab_of("hooks-crlf", set);
    assert_eq!(lab.look()["script"], script);
    lab.registered();
    assert_eq!(lab.look()["state"], "registered");
}

fn only_in_droid(id: &str) -> (Lab, PathBuf) {
    let mut set = set();
    written(&mut set, &body(GUARD, &[DROID], SCRIPT));
    let lab = lab_of(id, set);
    put(&lab.place.home.join("bin").join("droid"), "");
    let factory = lab.place.home.join(".factory");
    (lab, factory)
}

#[test]
fn a_hook_droid_would_not_run_registers_once_the_person_moves_their_own() {
    let (lab, factory) = only_in_droid("hooks-droid-freed");
    let mine = r#"{ "hooks": { "PreToolUse": [{ "matcher": "Execute", "hooks": [{ "type": "command", "command": "mine" }] }] } }"#;
    put(&factory.join("settings.json"), mine);
    lab.registered();
    assert_eq!(in_droid(&lab)["state"], "would-override");
    assert_eq!(lab.turns(true).unwrap()["kind"], "settled");

    put(&factory.join("settings.json"), "{}");
    assert_eq!(in_droid(&lab)["state"], "missing");
    let asked = lab.turns(true).unwrap();
    assert_eq!(asked["files"][0]["does"], "writes");
    lab.yes(&asked).unwrap();
    assert_eq!(in_droid(&lab)["state"], "there");
}

#[test]
fn an_entry_changed_by_hand_gives_way_to_tistys_once_the_person_deletes_it() {
    let (lab, factory) = only_in_droid("hooks-by-hand");
    lab.registered();
    let at = factory.join("hooks.json");
    let by_hand = r#"{ "PreToolUse": [ { "hooks": [ { "type": "command", "command": "echo mine && /x/tisty run-hook --name guard.sh --agent factory" } ] } ] }"#;
    put(&at, by_hand);
    assert_eq!(in_droid(&lab)["state"], "apart");
    assert_eq!(lab.turns(true).unwrap()["kind"], "settled");
    assert_eq!(std::fs::read_to_string(&at).unwrap(), by_hand);

    put(&at, "{}");
    let asked = lab.turns(true).unwrap();
    lab.yes(&asked).unwrap();
    assert_eq!(in_droid(&lab)["state"], "there");
}
