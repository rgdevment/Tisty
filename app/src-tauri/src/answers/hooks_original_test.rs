use super::*;

#[test]
fn an_entry_reads_back_from_what_was_kept_of_it() {
    let from = BroughtFrom {
        agent: "claude-code".into(),
        event: "PreToolUse".into(),
        matcher: Some("^Bash$".into()),
        command: "bash ~/a.sh".into(),
        timeout: Some(5),
        ..BroughtFrom::default()
    };
    let entry = entry_of(&from);
    assert_eq!(entry.event, "PreToolUse");
    assert_eq!(entry.matcher.as_deref(), Some("^Bash$"));
    assert_eq!(entry.timeout, Some(5));
}

use crate::answers::agents_sync::tests::{Room, room};
use crate::wiring::places::Os;
use crate::wiring::user_hooks::Hook;
use tisty_core::agents::Trigger;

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

const SETTINGS: &str = "{\n  \"hooks\": {\n    \"PreToolUse\": [\n      {\n        \"matcher\": \"^(Bash|PowerShell)$\",\n        \"hooks\": [\n          { \"type\": \"command\", \"command\": \"bash ~/.claude/hooks/guard.sh\", \"timeout\": 20 }\n        ]\n      }\n    ]\n  }\n}\n";
const SCRIPT: &str = "#!/bin/sh\nexit 0\n";
const FILE: &str = "a-hook";

struct Set {
    room: Room,
    place: Place,
    settings: PathBuf,
    raw: String,
    file: String,
}

fn from_of(settings: &Path, raw: &str) -> BroughtFrom {
    BroughtFrom {
        agent: "claude-code".into(),
        at: settings.display().to_string(),
        event: "PreToolUse".into(),
        matcher: Some("^(Bash|PowerShell)$".into()),
        command: "bash ~/.claude/hooks/guard.sh".into(),
        timeout: Some(20),
        print: tisty_core::attach::printed(raw.as_bytes()),
        taken: None,
    }
}

// A fake home holding the agent's file and the script, and a ledger that says the hook came from there.
fn set() -> Set {
    let mut room = room();
    room.bring(&[".claude/CLAUDE.md"]);
    let home = std::fs::canonicalize(&room.home).unwrap();
    let script = home.join(".claude/hooks/guard.sh");
    let settings = home.join(".claude/settings.json");
    crate::answers::agents_sync::tests::put(&script, SCRIPT);
    crate::answers::agents_sync::tests::put(&settings, SETTINGS);
    let place = place(&home);
    let raw = found_hooks::located(Kind::Claude, SETTINGS, &entry_of(&from_of(&settings, "")))
        .remove(0)
        .raw;
    let mut ledger = Ledger::open(
        room.session.paths.data(),
        &crate::answers::agents_sync::here(),
    );
    ledger.bring_from(
        FILE,
        agents::Brought {
            script: script.display().to_string(),
            script_print: tisty_core::attach::printed(SCRIPT.as_bytes()),
            from: vec![from_of(&settings, &raw)],
        },
    );
    ledger.keep(room.session.paths.data()).unwrap();
    Set {
        room,
        place,
        settings,
        raw,
        file: FILE.to_string(),
    }
}

fn ledger(set: &Set) -> Ledger {
    Ledger::open(
        set.room.session.paths.data(),
        &crate::answers::agents_sync::here(),
    )
}

fn the_original(set: &Set) -> Original {
    originals_of(&set.room.session, &set.place, &set.file)
        .unwrap()
        .remove(0)
}

#[test]
fn an_unregistered_hook_only_waits_and_nothing_can_be_taken_out() {
    let set = set();
    let one = the_original(&set);
    assert_eq!(one.state, "waiting");
    assert_eq!(one.agent, "claude-code");
    assert_eq!(one.raw, set.raw);
    assert!(!one.codex);
    // A hook nobody brought has nothing to offer.
    assert!(
        originals_of(&set.room.session, &set.place, "other")
            .unwrap()
            .is_empty()
    );
    let refused = taken_out(
        &set.room.session,
        &set.place,
        &set.file,
        "claude-code",
        &one.print,
    );
    assert_eq!(
        refused.err().map(|one| one.code),
        Some("agentHookOriginalChanged")
    );
    assert_eq!(std::fs::read_to_string(&set.settings).unwrap(), SETTINGS);
    assert!(
        !set.settings
            .with_file_name("settings.json.before-tisty")
            .exists()
    );
    assert_eq!(ledger(&set).brought(&set.file).unwrap().from[0].taken, None);
    // Nor with a print that is not the one shown, nor for an agent that is not there.
    assert!(
        taken_out(
            &set.room.session,
            &set.place,
            &set.file,
            "codex",
            &one.print
        )
        .is_err()
    );
}

#[test]
fn saying_no_to_putting_back_forgets_what_was_taken_without_touching_the_file() {
    let set = set();
    let mut kept = ledger(&set);
    kept.brought_mut(&set.file).unwrap().from[0].taken = Some(set.raw.clone());
    kept.keep(set.room.session.paths.data()).unwrap();
    let gone = SETTINGS.replace(&set.raw, "");
    let before = std::fs::read_to_string(&set.settings).unwrap();

    let shown = put_back(
        &set.room.session,
        &set.place,
        &set.file,
        "claude-code",
        &set.settings.display().to_string(),
        false,
    )
    .unwrap();
    assert_eq!(shown[0].state, "waiting");
    assert_eq!(ledger(&set).brought(&set.file).unwrap().from[0].taken, None);
    assert_eq!(std::fs::read_to_string(&set.settings).unwrap(), before);
    assert_ne!(gone, before);
    let refused = put_back(
        &set.room.session,
        &set.place,
        &set.file,
        "nobody",
        &set.settings.display().to_string(),
        false,
    );
    assert_eq!(
        refused.err().map(|one| one.code),
        Some("agentHookOriginalChanged")
    );
}

#[test]
fn an_entry_taken_for_an_agent_the_hook_no_longer_reaches_goes_back_into_the_file() {
    let set = set();
    let from = from_of(&set.settings, &set.raw);
    let one = found_hooks::located(Kind::Claude, SETTINGS, &entry_of(&from)).remove(0);
    let taken = found_hooks::take_out(
        Kind::Claude,
        &set.place,
        &set.settings,
        &entry_of(&from),
        &from.print,
    )
    .unwrap();
    assert_eq!(taken, one.raw);
    let out = std::fs::read_to_string(&set.settings).unwrap();
    assert!(!out.contains("guard.sh"));

    let mut kept = ledger(&set);
    kept.brought_mut(&set.file).unwrap().from[0].taken = Some(taken);
    // Still reached: left alone.
    put_back_left(
        Some(&set.place),
        &mut kept,
        &set.file,
        &["claude-code".to_string()],
    );
    assert_eq!(std::fs::read_to_string(&set.settings).unwrap(), out);
    assert!(kept.brought(&set.file).unwrap().from[0].taken.is_some());
    // No longer reached: back in the file, and forgotten.
    put_back_left(Some(&set.place), &mut kept, &set.file, &[]);
    assert_eq!(kept.brought(&set.file).unwrap().from[0].taken, None);
    let back = std::fs::read_to_string(&set.settings).unwrap();
    assert_eq!(
        found_hooks::located(Kind::Claude, &back, &entry_of(&from)).len(),
        1
    );
    assert!(json_ok(&back));
}

#[test]
fn what_cannot_be_put_back_stays_remembered() {
    let set = set();
    let mut kept = ledger(&set);
    kept.brought_mut(&set.file).unwrap().from[0].taken = Some(set.raw.clone());
    // No place to write: the entry stays marked as taken.
    put_back_left(None, &mut kept, &set.file, &[]);
    assert!(kept.brought(&set.file).unwrap().from[0].taken.is_some());
}

fn json_ok(text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(text).is_ok()
}

// Registers the hook for claude-code in the fake home, as a yes from the person would.
fn registered(set: &mut Set) {
    let trigger = Trigger {
        event: Event::BeforeTool,
        tools: Tools::Shell,
        timeout: 20,
        agents: vec!["claude-code".to_string()],
    };
    let body = agents::hook_doc("guard.sh", None, &trigger, SCRIPT).unwrap();
    let (yes, bytes) = agents::yes_of(&body).unwrap();
    let data = set.room.session.paths.data().to_path_buf();
    let mut ledger = ledger(set);
    agents::keep_script(&ledger.scripts(&data), &yes, &bytes).unwrap();
    let hook = Hook {
        name: "guard.sh",
        event: Event::BeforeTool,
        tools: Tools::Shell,
        timeout: 20,
        wsl: None,
    };
    user_hooks::register(&set.place, &hook, &yes.agents).unwrap();
    let root = crate::answers::agents_sync::root_of(&set.room.session.state).unwrap();
    let device = set.room.session.store.device().clone();
    let made = tisty_core::docs::create(&set.room.session.paths.docs(), &device, &body).unwrap();
    set.room
        .session
        .commit(tisty_core::Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                file: made.id.clone(),
                folder: Some(root),
                order: "a".to_string(),
                said: Some(tisty_core::event::Said::of(&body).agreed()),
                ..Default::default()
            },
        })
        .unwrap();
    let brought = ledger.forget_brought(&set.file).unwrap();
    ledger.bring_from(&made.id, brought);
    ledger.register_hook(&made.id, yes);
    ledger.keep(&data).unwrap();
    set.file = made.id;
}

#[test]
fn a_registered_hook_offers_its_entry_and_taking_it_out_and_putting_it_back_round_trips() {
    let mut set = set();
    registered(&mut set);
    let one = the_original(&set);
    assert_eq!(one.state, "offer", "{one:?}");
    let own_before = std::fs::read_to_string(&set.settings).unwrap();

    // A print that is not the one shown is refused and writes nothing.
    let wrong = taken_out(
        &set.room.session,
        &set.place,
        &set.file,
        "claude-code",
        "nope",
    );
    assert_eq!(
        wrong.err().map(|one| one.code),
        Some("agentHookOriginalChanged")
    );
    assert_eq!(std::fs::read_to_string(&set.settings).unwrap(), own_before);

    let shown = taken_out(
        &set.room.session,
        &set.place,
        &set.file,
        "claude-code",
        &one.print,
    )
    .unwrap();
    assert_eq!(shown[0].state, "taken");
    let out = std::fs::read_to_string(&set.settings).unwrap();
    assert!(!out.contains("bash ~/.claude/hooks/guard.sh"));
    assert!(out.contains("tisty"), "Tisty's own entry stays");
    assert!(
        set.settings
            .with_file_name("settings.json.before-tisty")
            .exists()
    );
    assert_eq!(
        ledger(&set).brought(&set.file).unwrap().from[0]
            .taken
            .as_deref(),
        Some(set.raw.as_str())
    );
    // Taken out already: nothing more to offer.
    assert!(
        taken_out(
            &set.room.session,
            &set.place,
            &set.file,
            "claude-code",
            &one.print
        )
        .is_err()
    );

    let back = put_back(
        &set.room.session,
        &set.place,
        &set.file,
        "claude-code",
        &set.settings.display().to_string(),
        true,
    )
    .unwrap();
    assert_eq!(back[0].state, "offer");
    assert!(
        std::fs::read_to_string(&set.settings)
            .unwrap()
            .contains("bash ~/.claude/hooks/guard.sh")
    );
    assert_eq!(ledger(&set).brought(&set.file).unwrap().from[0].taken, None);
}

fn here_of(set: &Set) -> Here {
    Here {
        ledger: ledger(set),
        place: set.place.clone(),
        registered: false,
        rows: Vec::new(),
        script: None,
    }
}

#[test]
fn a_taken_entry_stays_taken_while_the_yes_lists_its_agent_even_if_the_hook_waits() {
    let mut set = set();
    registered(&mut set);
    let mut from = from_of(&set.settings, &set.raw);
    from.taken = Some(set.raw.clone());
    let mut here = here_of(&set);
    // Not registered (its words changed and wait for a new yes), but the last yes still reaches the agent.
    assert_eq!(state_of(&here, &set.file, &from, "", "").0, "taken");

    let mut yes = here.ledger.hook_yes(&set.file).unwrap().clone();
    yes.agents = vec!["codex".to_string()];
    here.ledger.register_hook(&set.file, yes);
    assert_eq!(state_of(&here, &set.file, &from, "", "").0, "putBack");

    here.ledger.drop_hook(&set.file);
    assert_eq!(state_of(&here, &set.file, &from, "", "").0, "putBack");
    here.registered = true;
    assert_eq!(state_of(&here, &set.file, &from, "", "").0, "putBack");
}

fn taken_out_of_the_file(set: &Set) -> Ledger {
    let from = from_of(&set.settings, &set.raw);
    let taken = found_hooks::take_out(
        Kind::Claude,
        &set.place,
        &set.settings,
        &entry_of(&from),
        &from.print,
    )
    .unwrap();
    let mut kept = ledger(set);
    kept.brought_mut(&set.file).unwrap().from[0].taken = Some(taken);
    kept
}

#[test]
fn a_brought_hook_whose_document_is_gone_gets_its_taken_entry_back_and_is_forgotten() {
    let set = set();
    let mut kept = taken_out_of_the_file(&set);
    let from = from_of(&set.settings, &set.raw);
    assert!(
        !std::fs::read_to_string(&set.settings)
            .unwrap()
            .contains("guard.sh")
    );
    let gate = crate::answers::agents_sync::gated_with(&set.room.session, &kept, Vec::new);
    assert!(crate::answers::user_hooks::retired(
        &set.room.session,
        &gate,
        &mut kept
    ));
    assert!(kept.brought(&set.file).is_none());
    let back = std::fs::read_to_string(&set.settings).unwrap();
    assert!(json_ok(&back));
    assert_eq!(
        found_hooks::located(Kind::Claude, &back, &entry_of(&from)).len(),
        1
    );
    // Nothing left to do on the next round.
    assert!(!crate::answers::user_hooks::retired(
        &set.room.session,
        &gate,
        &mut kept
    ));
}

#[test]
fn a_taken_entry_that_cannot_be_put_back_keeps_its_brought_record() {
    let set = set();
    let mut kept = taken_out_of_the_file(&set);
    kept.brought_mut(&set.file).unwrap().from[0].agent = "nobody".to_string();
    let gate = crate::answers::agents_sync::gated_with(&set.room.session, &kept, Vec::new);
    crate::answers::user_hooks::retired(&set.room.session, &gate, &mut kept);
    assert!(kept.brought(&set.file).unwrap().from[0].taken.is_some());
}
