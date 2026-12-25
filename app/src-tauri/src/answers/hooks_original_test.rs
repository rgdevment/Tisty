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
pub(crate) const SCRIPT: &str = "#!/bin/sh\nexit 0\n";
const FILE: &str = "a-hook";

pub(crate) struct Set {
    pub(crate) room: Room,
    pub(crate) place: Place,
    pub(crate) settings: PathBuf,
    raw: String,
    pub(crate) file: String,
}

fn from_of(settings: &Path, raw: &str) -> BroughtFrom {
    BroughtFrom {
        agent: "claude-code".into(),
        at: settings.display().to_string(),
        event: "PreToolUse".into(),
        matcher: Some("^(Bash|PowerShell)$".into()),
        command: "bash ~/.claude/hooks/guard.sh".into(),
        timeout: Some(20),
        print: found_hooks::print_said(raw),
        taken: None,
    }
}

// A fake home holding the agent's file and the script, and a ledger that says the hook came from there.
pub(crate) fn set() -> Set {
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
        None,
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
            None,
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
        &tisty_core::attach::printed(set.raw.as_bytes()),
    )
    .unwrap();
    assert_eq!(taken, one.raw);
    let out = std::fs::read_to_string(&set.settings).unwrap();
    assert!(!out.contains("guard.sh"));

    let mut kept = ledger(&set);
    kept.brought_mut(&set.file).unwrap().from[0].taken = Some(taken);
    // Tisty's copy stays in that agent: left alone.
    let stays = ["claude-code".to_string()];
    let still = settled(Some(&set.place), &mut kept, &set.file, &stays);
    assert!(!still.changed && still.stuck.is_none());
    assert_eq!(std::fs::read_to_string(&set.settings).unwrap(), out);
    assert!(kept.brought(&set.file).unwrap().from[0].taken.is_some());
    // It leaves: back in the file, and no longer remembered as out.
    let left = settled(Some(&set.place), &mut kept, &set.file, &[]);
    assert!(left.changed && left.stuck.is_none());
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
    // No place to write: the entry stays marked as taken, and the step is told it is stuck.
    let out = settled(None, &mut kept, &set.file, &[]);
    assert!(!out.changed && out.stuck.is_some());
    assert!(any_out(&kept, &set.file));
    // A no from the person is the only other way out of the ledger.
    forgotten(&mut kept, &set.file);
    assert!(!any_out(&kept, &set.file));
    // A hook nobody brought has nothing to settle.
    let none = settled(Some(&set.place), &mut kept, "other", &[]);
    assert!(!none.changed && none.stuck.is_none());
}

fn json_ok(text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(text).is_ok()
}

pub(crate) fn body(name: &str, agents: &[&str], script: &str) -> String {
    body_within(20, name, agents, script)
}

pub(crate) fn body_within(seconds: u32, name: &str, agents: &[&str], script: &str) -> String {
    let trigger = Trigger {
        event: Event::BeforeTool,
        tools: Tools::Shell,
        timeout: seconds,
        agents: agents.iter().map(|one| (*one).to_string()).collect(),
    };
    agents::hook_doc(name, None, &trigger, script).unwrap()
}

// The document a brought hook becomes, with what the ledger remembers of where it came from.
pub(crate) fn written(set: &mut Set, body: &str) {
    let data = set.room.session.paths.data().to_path_buf();
    let root = crate::answers::agents_sync::root_of(&set.room.session.state).unwrap();
    let device = set.room.session.store.device().clone();
    let made = tisty_core::docs::create(&set.room.session.paths.docs(), &device, body).unwrap();
    set.room
        .session
        .commit(tisty_core::Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                file: made.id.clone(),
                folder: Some(root),
                order: "a".to_string(),
                said: Some(tisty_core::event::Said::of(body).agreed()),
                ..Default::default()
            },
        })
        .unwrap();
    let mut ledger = ledger(set);
    let brought = ledger.forget_brought(&set.file).unwrap();
    ledger.bring_from(&made.id, brought);
    ledger.keep(&data).unwrap();
    set.file = made.id;
}

fn doc_id(set: &Set) -> tisty_core::model::DocId {
    let all = &set.room.session.state.docs;
    all.values().find(|one| one.file == set.file).unwrap().id
}

pub(crate) fn rewritten(set: &mut Set, body: &str) {
    let id = doc_id(set);
    let at = set
        .room
        .session
        .paths
        .docs()
        .join(format!("{}.md", set.file));
    std::fs::write(at, body).unwrap();
    let said = tisty_core::event::Said::of(body).agreed();
    set.room
        .session
        .commit(tisty_core::Op::DocSaid { id, d: said })
        .unwrap();
}

// The person's yes, through the same step the page takes, in the fake home.
fn approved(set: &Set) -> Answer<()> {
    let body = tisty_core::docs::read(&set.room.session.paths.docs(), &set.file).unwrap();
    let print = tisty_core::docs::print_of_text(&body);
    crate::answers::user_hooks::yes_kept(
        &set.room.session,
        &set.file,
        &print,
        None,
        false,
        Some(&set.place),
    )
    .map(drop)
}

fn unregistered(set: &Set, back: bool) -> Answer<crate::answers::user_hooks::HookLook> {
    crate::answers::user_hooks::unregistered(
        &set.room.session,
        &set.file,
        None,
        back,
        Some(&set.place),
    )
}

// A round of the agents' files, as the one that follows every change to the documents.
fn rounded(set: &Set) -> bool {
    let data = set.room.session.paths.data();
    let mut kept = ledger(set);
    let gate = crate::answers::agents_sync::gated_with(&set.room.session, &kept, Vec::new);
    let changed = crate::answers::user_hooks::retired_at(
        &set.room.session,
        &gate,
        &mut kept,
        Some(set.place.clone()),
    );
    kept.keep(data).unwrap();
    changed
}

// Registers the hook for claude-code in the fake home, as a yes from the person would.
fn registered(set: &mut Set) {
    written(set, &body("guard.sh", &["claude-code"], SCRIPT));
    approved(set).unwrap();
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
        None,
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
        None,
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
            None,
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

fn here_with(set: &Set, rows: Vec<AgentHook>) -> Here {
    Here {
        ledger: ledger(set),
        place: set.place.clone(),
        registered: false,
        rows,
        script: None,
    }
}

fn row(agent: &str, present: bool, unread: bool) -> AgentHook {
    AgentHook {
        agent: agent.to_string(),
        present,
        unread,
        ..AgentHook::default()
    }
}

#[test]
fn a_taken_entry_reads_as_taken_only_while_tistys_copy_sits_in_that_agents_file() {
    let set = set();
    let mut from = from_of(&set.settings, &set.raw);
    from.taken = Some(set.raw.clone());
    let state = |rows: Vec<AgentHook>| state_of(&here_with(&set, rows), &set.file, &from, "", "").0;
    // Whatever the hook's own state: its words may wait for a new yes while the last one runs.
    assert_eq!(state(vec![row("claude-code", true, false)]), "taken");
    // A file that cannot be read says nothing either way, so nothing is asked.
    assert_eq!(state(vec![row("claude-code", false, true)]), "taken");
    // Tisty's copy is not there, whoever took it away: the entry is offered back.
    assert_eq!(state(vec![row("claude-code", false, false)]), "putBack");
    assert_eq!(state(vec![row("codex", true, false)]), "putBack");
    assert_eq!(state(Vec::new()), "putBack");
}

#[test]
fn the_agents_a_copy_stays_in_are_read_from_their_rows() {
    let rows = vec![
        row("claude-code", true, false),
        row("codex", false, false),
        row("cursor", false, true),
    ];
    assert_eq!(sitting(&rows), ["claude-code", "cursor"]);
}

fn taken_out_of_the_file(set: &Set) -> Ledger {
    let from = from_of(&set.settings, &set.raw);
    let taken = found_hooks::take_out(
        Kind::Claude,
        &set.place,
        &set.settings,
        &entry_of(&from),
        &tisty_core::attach::printed(set.raw.as_bytes()),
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

// What the agent's file and the ledger say of the one entry this hook came from.
#[derive(Debug, PartialEq, Eq)]
struct Runs {
    original: usize,
    tisty: bool,
    out: bool,
}

fn runs(set: &Set) -> Runs {
    let text = std::fs::read_to_string(&set.settings).unwrap();
    let from = from_of(&set.settings, &set.raw);
    Runs {
        original: found_hooks::located(Kind::Claude, &text, &entry_of(&from)).len(),
        tisty: text.contains("\"run-hook\""),
        out: any_out(&ledger(set), &set.file),
    }
}

const BOTH: Runs = Runs {
    original: 1,
    tisty: true,
    out: false,
};
const ONLY_TISTY: Runs = Runs {
    original: 0,
    tisty: true,
    out: true,
};
const ONLY_ORIGINAL: Runs = Runs {
    original: 1,
    tisty: false,
    out: false,
};

// The rule itself, whatever the step: out only while Tisty's copy sits there, and never with nothing running.
fn holds(set: &Set, step: &str) -> Runs {
    let now = runs(set);
    assert!(
        !now.out || (now.tisty && now.original == 0),
        "{step}: {now:?}"
    );
    assert!(
        now.tisty || now.original == 1,
        "{step}: nothing runs, {now:?}"
    );
    assert!(json_ok(&std::fs::read_to_string(&set.settings).unwrap()));
    now
}

fn take(set: &Set) {
    let one = the_original(set);
    assert_eq!(one.state, "offer", "{one:?}");
    let shown = taken_out(
        &set.room.session,
        &set.place,
        &set.file,
        "claude-code",
        None,
        &one.print,
    )
    .unwrap();
    assert_eq!(shown[0].state, "taken");
}

#[test]
fn every_step_keeps_an_entry_out_only_while_tistys_copy_sits_in_its_place() {
    let mut set = set();
    written(&mut set, &body("guard.sh", &["claude-code"], SCRIPT));
    assert_eq!(holds(&set, "brought"), ONLY_ORIGINAL);

    approved(&set).unwrap();
    assert_eq!(holds(&set, "registered"), BOTH);
    take(&set);
    assert_eq!(holds(&set, "taken out"), ONLY_TISTY);

    // The same words approved again.
    approved(&set).unwrap();
    assert_eq!(holds(&set, "approved again"), ONLY_TISTY);

    // Changed words wait for a new yes while the last one runs.
    rewritten(
        &mut set,
        &body("guard.sh", &["claude-code"], "#!/bin/sh\nexit 2\n"),
    );
    assert_eq!(holds(&set, "edited"), ONLY_TISTY);
    assert_eq!(the_original(&set).state, "taken");
    approved(&set).unwrap();
    assert_eq!(holds(&set, "edit approved"), ONLY_TISTY);

    // Another name in the same agent: the copy of the new name takes the place of the old one.
    rewritten(&mut set, &body("watch.sh", &["claude-code"], SCRIPT));
    assert_eq!(holds(&set, "renamed"), ONLY_TISTY);
    approved(&set).unwrap();
    assert_eq!(holds(&set, "rename approved"), ONLY_TISTY);
    let text = std::fs::read_to_string(&set.settings).unwrap();
    assert!(text.contains("\"watch.sh\"") && !text.contains("\"guard.sh\""));
    assert_eq!(the_original(&set).state, "taken");

    // The hook leaves that agent: its own entry is back before Tisty's copy goes.
    rewritten(&mut set, &body("watch.sh", &["nobody"], SCRIPT));
    assert_eq!(holds(&set, "agent dropped"), ONLY_TISTY);
    approved(&set).unwrap();
    assert_eq!(holds(&set, "drop approved"), ONLY_ORIGINAL);

    // And comes back to it, under yet another name: offered once more, as when first registered.
    rewritten(&mut set, &body("guard.sh", &["claude-code"], SCRIPT));
    approved(&set).unwrap();
    assert_eq!(holds(&set, "agent back"), BOTH);
    take(&set);
    assert_eq!(holds(&set, "taken out again"), ONLY_TISTY);

    // The person's own way back, with the hook still registered.
    let at = set.settings.display().to_string();
    put_back(
        &set.room.session,
        &set.place,
        &set.file,
        "claude-code",
        &at,
        true,
    )
    .unwrap();
    assert_eq!(holds(&set, "put back by hand"), BOTH);
    take(&set);

    // Taken out of the agents with a yes to putting it back.
    unregistered(&set, true).unwrap();
    assert_eq!(holds(&set, "unregistered"), ONLY_ORIGINAL);
    assert_eq!(the_original(&set).state, "waiting");

    // A round changes nothing while the document stands.
    approved(&set).unwrap();
    take(&set);
    assert!(!rounded(&set));
    assert_eq!(holds(&set, "a round"), ONLY_TISTY);

    // The document goes: the entry is back, Tisty's copy is out and nothing is remembered.
    let id = doc_id(&set);
    set.room
        .session
        .commit(tisty_core::Op::DocArchive { id })
        .unwrap();
    assert!(rounded(&set));
    assert_eq!(holds(&set, "archived"), ONLY_ORIGINAL);
    assert!(ledger(&set).brought(&set.file).is_none());
    assert!(ledger(&set).hook_yes(&set.file).is_none());
    assert!(!rounded(&set));
}

#[test]
fn a_no_to_putting_back_is_the_only_way_to_leave_nothing_running() {
    let mut set = set();
    registered(&mut set);
    take(&set);
    unregistered(&set, false).unwrap();
    let now = runs(&set);
    assert_eq!((now.original, now.tisty, now.out), (0, false, false));
    assert_eq!(the_original(&set).state, "waiting");
}

// An entry Tisty cannot write back: its agent is one no catalogue knows.
fn stuck_out(set: &Set) {
    let mut kept = ledger(set);
    kept.brought_mut(&set.file).unwrap().from[0].agent = "nobody".to_string();
    kept.keep(set.room.session.paths.data()).unwrap();
}

#[test]
fn while_an_entry_cannot_go_back_tistys_copy_does_not_leave() {
    let mut set = set();
    registered(&mut set);
    take(&set);
    stuck_out(&set);
    let before = std::fs::read_to_string(&set.settings).unwrap();
    let still_runs = |set: &Set, step: &str| {
        assert_eq!(
            std::fs::read_to_string(&set.settings).unwrap(),
            before,
            "{step}"
        );
        assert!(any_out(&ledger(set), &set.file), "{step}");
        assert!(ledger(set).hook_yes(&set.file).is_some(), "{step}");
    };

    assert!(unregistered(&set, true).is_err());
    still_runs(&set, "unregistering");

    // A round after the document went keeps the yes, and tries again later.
    let id = doc_id(&set);
    set.room
        .session
        .commit(tisty_core::Op::DocArchive { id })
        .unwrap();
    assert!(!rounded(&set));
    still_runs(&set, "archived");

    // Once it can be written, the same round puts it back and takes Tisty's copy out.
    let mut kept = ledger(&set);
    kept.brought_mut(&set.file).unwrap().from[0].agent = "claude-code".to_string();
    kept.keep(set.room.session.paths.data()).unwrap();
    assert!(rounded(&set));
    assert_eq!(holds(&set, "a later round"), ONLY_ORIGINAL);
    assert!(ledger(&set).brought(&set.file).is_none());
}

#[test]
fn approving_a_hook_that_leaves_an_agent_is_refused_while_its_entry_cannot_go_back() {
    let mut set = set();
    registered(&mut set);
    take(&set);
    stuck_out(&set);
    let was = ledger(&set).hook_yes(&set.file).cloned();
    rewritten(&mut set, &body("guard.sh", &["nobody"], SCRIPT));
    assert!(approved(&set).is_err());
    // The last yes still stands, with its copy in the agent's file.
    assert_eq!(ledger(&set).hook_yes(&set.file).cloned(), was);
    assert!(
        std::fs::read_to_string(&set.settings)
            .unwrap()
            .contains("\"guard.sh\"")
    );
    assert!(any_out(&ledger(&set), &set.file));
}

// The same script under two spellings of one matcher, which Tisty reads as one hook.
#[cfg(tisty_flag = "plugins")]
pub(crate) fn twofold() -> Set {
    let set = set();
    let more = "\"PreToolUse\": [\n      { \"matcher\": \"Bash|PowerShell\", \"hooks\": [{ \"type\": \"command\", \"command\": \"bash ~/.claude/hooks/guard.sh\", \"timeout\": 20 }] },";
    let text = SETTINGS.replace("\"PreToolUse\": [", more);
    std::fs::write(&set.settings, &text).unwrap();
    let mut second = from_of(&set.settings, "");
    second.matcher = Some("Bash|PowerShell".into());
    let raw = found_hooks::located(Kind::Claude, &text, &entry_of(&second))
        .remove(0)
        .raw;
    second.print = found_hooks::print_said(&raw);
    let mut ledger = ledger(&set);
    ledger.brought_mut(&set.file).unwrap().from.push(second);
    ledger.keep(set.room.session.paths.data()).unwrap();
    set
}
