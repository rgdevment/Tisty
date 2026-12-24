use std::path::{Path, PathBuf};

use serde_json::json;

use super::*;
use crate::answers::agent_docs::{card_of, titled};
use crate::answers::agents_homes::tests::rivals;
use crate::answers::agents_sync::rewritten;
use crate::answers::agents_sync::tests::shared_rules_tests::{applied, made, round, rules_room};
use crate::answers::agents_sync::tests::{
    HERE, Room, doc_here, doc_of_file, file_brought_from, from_another_computer_for, gemini_room,
    put, room, snapshot,
};
use crate::plugin_agents::tests::{Lent, grant, hide_from_plugins, holding, lend};
use crate::plugin_native::plugins_run_here;
use tisty_core::Op;
use tisty_core::agents::{Event, GLOBAL, Tools, Trigger, hook_doc};
use tisty_plugin::manifest::{Reach, Root};
use tisty_plugin::trust::Provenance;

const CLAUDE: &str = ".claude/CLAUDE.md";
const CODEX: &str = ".codex/AGENTS.md";
const MEMORY: &str = ".gemini/GEMINI.md";
const GEMINI: &str = ".gemini/tisty-rules.md";

type Files = BTreeMap<PathBuf, Vec<u8>>;
type Changes = BTreeMap<PathBuf, Option<Vec<u8>>>;

struct Lab {
    lent: Lent,
    record: Installed,
}

fn plugin(id: &str) -> Installed {
    let mut record = holding(vec![
        grant("agents.write", Reach::Everything),
        grant(DOCS, Reach::Root(Root::Agents)),
    ]);
    record.id = id.to_owned();
    record.provenance = Provenance::Reviewed;
    record
}

fn lab(id: &str, room: Room) -> Lab {
    Lab {
        record: plugin(id),
        lent: lend(room),
    }
}

impl Lab {
    fn asks(&self, method: Method, args: Value) -> Result<Value, Refused> {
        answered(
            &self.lent.session,
            &self.record,
            &self.lent.homes,
            HERE,
            method,
            &args,
        )
        .map_err(|fault| fault.why)
    }

    fn yes(&self, asked: &Value) -> Result<Written, Refused> {
        self.yes_as(&self.record, asked)
    }

    fn yes_as(&self, record: &Installed, asked: &Value) -> Result<Written, Refused> {
        let ticket = asked["ticket"].as_str().unwrap();
        write(&self.lent.session, record, &self.lent.homes, HERE, ticket)
    }

    fn at(&self, name: &str) -> PathBuf {
        name.split('/')
            .fold(self.lent.home.clone(), |at, step| at.join(step))
    }

    fn data_folder(&self) -> PathBuf {
        held(&self.lent.session).paths.data().to_path_buf()
    }

    fn home(&self) -> Files {
        files_under(&self.lent.home)
    }

    fn all(&self) -> (Files, Files) {
        (self.home(), files_under(&self.data_folder()))
    }

    fn ledger(&self) -> Ledger {
        Ledger::open(&self.data_folder(), HERE)
    }

    fn turn_off(&self, assistant: &str) {
        let mut ledger = self.ledger();
        ledger.turn(assistant, false);
        ledger.keep(&self.data_folder()).unwrap();
    }

    fn withdraw_the_yes_to_agents(&self) {
        std::fs::remove_dir_all(agents::folder(&self.data_folder())).unwrap();
    }

    fn body(&self, file: &str) -> String {
        docs::read(&held(&self.lent.session).paths.docs(), file).unwrap()
    }

    fn pending_edit(&self, file: &str, from: &str, to: &str) {
        let body = self.body(file).replace(from, to);
        rewritten(&mut held(&self.lent.session), file, &body).unwrap();
    }

    fn foreseen(&self, forecast: impl FnOnce(&Session, &Homes, &Ledger) -> Expected) -> Changes {
        let ledger = self.ledger();
        let one = forecast(&held(&self.lent.session), &self.lent.homes, &ledger);
        one.touched
            .into_iter()
            .map(|it| (plain(&it.at), it.will))
            .collect()
    }

    fn choosing(&self, file: &str, here: bool) -> Changes {
        self.foreseen(|session, homes, now| {
            foreseeing::here(session, homes, now, file, here).into()
        })
    }

    fn copying_to(&self, file: &str, to: &str) -> Changes {
        self.foreseen(|session, homes, now| {
            let one = copying(session, homes, file, to).unwrap();
            let drafts = Drafts::over(session);
            let drafts = match &one.into {
                Some(into) => drafts.rewritten(into, &one.now),
                None => {
                    let root = agents_sync::root_of(&session.state).unwrap();
                    drafts.made(
                        &one.now,
                        global_folder(&session.state, root).unwrap_or(root),
                    )
                }
            };
            foreseeing::drafted(session, homes, now, &drafts)
        })
    }

    fn writes_as_foreseen(&self, asked: &Value, foreseen: &Changes) -> Written {
        let shown: BTreeSet<PathBuf> = asked["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| plain(Path::new(one["at"].as_str().unwrap())))
            .collect();
        assert_eq!(shown, foreseen.keys().cloned().collect(), "{asked}");
        let before = self.home();
        let written = self.yes(asked).unwrap();
        assert_eq!(&changed(&before, &self.home()), foreseen);
        assert!(written.left.is_empty(), "{:?}", written.left);
        written
    }

    fn refuses_the_yes(&self, asked: &Value, why: Refused) {
        let before = self.all();
        assert_eq!(self.yes(asked), Err(why));
        assert_eq!(self.all(), before);
        assert_eq!(self.yes(asked), Err(Refused::Missing));
    }
}

fn plain(at: &Path) -> PathBuf {
    at.components().collect()
}

fn files_under(at: &Path) -> Files {
    let mut all = BTreeMap::new();
    snapshot(at, &mut all);
    all.into_iter()
        .map(|(at, bytes)| (plain(&at), bytes))
        .collect()
}

fn changed(before: &Files, after: &Files) -> Changes {
    before
        .keys()
        .chain(after.keys())
        .filter(|at| before.get(*at) != after.get(*at))
        .map(|at| (at.clone(), after.get(at).cloned()))
        .collect()
}

fn here(file: &str, on: bool) -> Value {
    json!({ "id": file, "here": on })
}

fn to_codex(file: &str) -> Value {
    json!({ "id": file, "to": "codex" })
}

fn unapproved(room: &Room, file: &str) {
    unapproved_in(&room.session, file);
}

fn unapproved_in(session: &Session, file: &str) {
    let folder = session.paths.docs();
    let body = docs::read(&folder, file).unwrap();
    let at = docs::resolve(&folder, file).unwrap();
    std::fs::write(at, format!("{body}Slipped in.\n")).unwrap();
}

fn waiting_rule_of_claude() -> (Room, String) {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let file = from_another_computer_for(
        &mut room,
        "claude",
        Kind::Rule,
        "rules/style.md",
        "Spanish.\n",
    );
    round(&room);
    (room, file)
}

fn global_rule(room: &mut Room) -> String {
    made(room, "style.md", "Spanish.\n")
}

fn codex_room(bring_codex: bool) -> (Room, String) {
    let mut room = room();
    match bring_codex {
        true => room.bring(&[CLAUDE, CODEX]),
        false => {
            std::fs::remove_file(room.at(CODEX)).unwrap();
            room.bring(&[CLAUDE])
        }
    };
    let file = global_rule(&mut room);
    (room, file)
}

fn line_taken_out() -> Room {
    let (room, _) = gemini_room();
    put(Path::new(&room.at(MEMORY)), "- remembered\n");
    room
}

fn every_call() -> (Room, Vec<(Method, Value)>) {
    let mut room = line_taken_out();
    room.bring(&[CODEX]);
    let file = global_rule(&mut room);
    let skill = doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    let calls = vec![
        (Method::AgentsSetHere, here(&file, true)),
        (Method::AgentsAddLead, json!({})),
        (Method::AgentsCreateRule, json!({ "to": GLOBAL })),
        (Method::AgentsCopyRule, to_codex(&file)),
        (
            Method::AgentsCreateSkill,
            json!({ "name": "pdf", "about": "Reads PDF files.", "to": GLOBAL }),
        ),
        (
            Method::AgentsMoveSkill,
            json!({ "id": skill, "to": "claude" }),
        ),
    ];
    (room, calls)
}

#[test]
fn applying_a_shared_rule_shows_each_file_and_the_yes_writes_those_alone() {
    let mut room = rules_room();
    let file = made(&mut room, "style.md", "Short lines.\n");
    let lab = lab("applies", room);

    let asked = lab
        .asks(Method::AgentsSetHere, json!({ "id": file, "here": true }))
        .unwrap();
    assert_eq!(asked["does"], "applies");
    let files = asked["files"].as_array().unwrap();
    assert!(!files.is_empty(), "the question tells the files");
    let read = |one: &Value| std::fs::read(one["at"].as_str().unwrap()).ok();
    let before: Vec<_> = files.iter().map(read).collect();

    let written = lab.yes(&asked).unwrap();
    assert_eq!(written, Written::default());
    for (one, was) in files.iter().zip(before) {
        assert!(read(one).is_some());
        assert_ne!(read(one), was);
    }
}

#[test]
fn a_rule_is_made_empty_with_the_yes_alone_and_writes_no_file() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let lab = lab("makes", room);
    let before = bodies(&held(&lab.lent.session)).len();
    let on_disk = std::fs::read(lab.at(CLAUDE)).unwrap();

    let asked = lab
        .asks(Method::AgentsCreateRule, json!({ "to": GLOBAL }))
        .unwrap();
    assert_eq!(bodies(&held(&lab.lent.session)).len(), before);

    let written = lab.yes(&asked).unwrap();
    assert!(written.id.is_some());
    assert_eq!(bodies(&held(&lab.lent.session)).len(), before + 1);
    assert_eq!(std::fs::read(lab.at(CLAUDE)).unwrap(), on_disk);
}

#[test]
fn an_unknown_argument_or_agent_is_refused_and_a_spent_ticket_writes_nothing() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let lab = lab("refuses", room);
    let call = |args| lab.asks(Method::AgentsCreateRule, args);
    assert_eq!(call(json!({})), Err(Refused::Invalid));
    assert_eq!(call(json!({ "to": "nobody" })), Err(Refused::Invalid));
    assert_eq!(
        call(json!({ "to": GLOBAL, "more": 1 })),
        Err(Refused::Invalid)
    );

    let asked = call(json!({ "to": GLOBAL })).unwrap();
    lab.yes(&asked).unwrap();
    assert_eq!(lab.yes(&asked), Err(Refused::Missing));
}

#[test]
fn asking_any_of_the_six_changes_writes_nothing_at_all() {
    let (room, calls) = every_call();
    let lab = lab("asks-only", room);
    let before = lab.all();

    for (method, args) in calls {
        let asked = lab.asks(method, args).unwrap();
        assert_eq!(asked["kind"], "agents", "{method:?} {asked}");
        assert_eq!(lab.all(), before, "{method:?}");
    }
}

#[test]
fn the_yes_to_apply_writes_the_foreseen_bytes_and_leaves_another_pending_edit_unwritten() {
    let mut room = rules_room();
    let other = applied(&mut room, "a.md", "A.\n");
    let file = global_rule(&mut room);
    round(&room);
    let lab = lab("apply-bytes", room);
    lab.pending_edit(&other, "A.", "A, edited.");
    let foreseen = lab.choosing(&file, true);
    assert!(!foreseen.is_empty());

    let asked = lab.asks(Method::AgentsSetHere, here(&file, true)).unwrap();
    lab.writes_as_foreseen(&asked, &foreseen);
}

#[test]
fn leaving_an_applied_document_out_writes_no_file_and_asking_again_is_settled() {
    let mut room = rules_room();
    let file = applied(&mut room, "style.md", "Spanish.\n");
    let lab = lab("leaves", room);
    assert_eq!(
        lab.asks(Method::AgentsSetHere, here(&file, true)),
        Ok(json!({ "kind": "settled" }))
    );

    let asked = lab.asks(Method::AgentsSetHere, here(&file, false)).unwrap();
    assert_eq!(asked["does"], "leaves");
    lab.writes_as_foreseen(&asked, &Changes::new());

    assert!(lab.ledger().left(&file));
    assert_eq!(
        lab.asks(Method::AgentsSetHere, here(&file, false)),
        Ok(json!({ "kind": "settled" }))
    );
}

#[test]
fn the_question_names_the_rival_that_would_lose_its_place_by_its_title() {
    let mut room = room();
    let (standing, rival) = rivals(&mut room);
    let title = "The standing one";
    let state = std::sync::Arc::make_mut(&mut room.session.state);
    for kept in state.docs.values_mut().filter(|one| one.file == standing) {
        kept.title = Some(title.to_owned());
    }
    let lab = lab("loses", room);
    let foreseen = lab.choosing(&rival, true);

    let asked = lab.asks(Method::AgentsSetHere, here(&rival, true)).unwrap();

    assert_eq!(asked["loses"], json!([title]), "{asked}");
    assert_ne!(asked["title"], title, "{asked}");
    lab.writes_as_foreseen(&asked, &foreseen);
}

#[test]
fn a_rival_out_of_reach_that_would_lose_its_place_denies_the_question() {
    let mut room = room();
    let (standing, rival) = rivals(&mut room);
    hide_from_plugins(&mut room, &standing);
    let lab = lab("loses-hidden", room);

    assert_eq!(
        lab.asks(Method::AgentsSetHere, here(&rival, true)),
        Err(Refused::Missing)
    );
}

#[test]
fn a_memory_in_the_lead_file_with_words_not_approved_makes_the_line_unfit() {
    let mut room = room();
    put(&room.home.join(MEMORY), "- remembered\n");
    room.bring(&[CLAUDE, MEMORY]);
    doc_here(
        &mut room,
        "gemini",
        Kind::Rule,
        "tisty-rules.md",
        "Spanish.\n",
    );
    round(&room);
    put(&room.home.join(MEMORY), "- remembered\n");
    let memory = file_brought_from(&room, "GEMINI.md");
    let lab = lab("lead-unapproved", room);
    assert_eq!(
        lab.asks(Method::AgentsAddLead, json!({})).unwrap()["does"],
        "leads"
    );

    unapproved_in(&held(&lab.lent.session), &memory);

    assert_eq!(
        lab.asks(Method::AgentsAddLead, json!({})),
        Err(Refused::Unfit)
    );
}

#[test]
fn a_rival_with_words_not_approved_makes_the_choice_unfit() {
    let mut room = room();
    let (standing, rival) = rivals(&mut room);
    unapproved(&room, &standing);
    let lab = lab("loses-unapproved", room);

    assert_eq!(
        lab.asks(Method::AgentsSetHere, here(&rival, true)),
        Err(Refused::Unfit)
    );
}

#[test]
fn without_docs_read_over_the_documents_touched_every_call_is_denied() {
    let (room, calls) = every_call();
    let mut lab = lab("no-reading", room);
    lab.record.granted.retain(|one| one.id != DOCS);
    let before = lab.all();

    for (method, args) in calls {
        assert_eq!(lab.asks(method, args), Err(Refused::Missing), "{method:?}");
    }
    assert_eq!(lab.all(), before);
}

#[test]
fn without_agents_write_every_call_is_denied_at_the_bridge() {
    let (room, calls) = every_call();
    let mut lab = lab("no-writing", room);
    lab.record.granted.retain(|one| one.id == DOCS);

    for (method, args) in calls {
        assert_eq!(
            crate::plugin_bridge::call_until(
                &lab.lent.session,
                &lab.record,
                method,
                &args,
                &|| false
            ),
            Err(lacking(method.permission(), tisty_plugin::calls::Ask::Settings).into()),
            "{method:?}"
        );
    }
}

#[test]
fn a_hidden_document_is_denied_whether_asked_for_copied_or_copied_into() {
    let mut room = rules_room();
    let file = global_rule(&mut room);
    hide_from_plugins(&mut room, &file);
    let hidden_source = lab("hidden-source", room);
    for (method, args) in [
        (Method::AgentsSetHere, here(&file, true)),
        (Method::AgentsCopyRule, to_codex(&file)),
    ] {
        assert_eq!(
            hidden_source.asks(method, args),
            Err(Refused::Missing),
            "{method:?}"
        );
    }

    let (mut room, file) = codex_room(true);
    let into = file_brought_from(&room, "AGENTS.md");
    hide_from_plugins(&mut room, &into);
    assert_eq!(
        lab("hidden-into", room).asks(Method::AgentsCopyRule, to_codex(&file)),
        Err(Refused::Missing)
    );
}

#[test]
fn a_hidden_rule_that_would_wake_with_the_lead_line_denies_it() {
    let mut room = line_taken_out();
    let file = file_brought_from(&room, "tisty-rules.md");
    hide_from_plugins(&mut room, &file);

    assert_eq!(
        lab("lead-hidden", room).asks(Method::AgentsAddLead, json!({})),
        Err(Refused::Missing)
    );
}

#[test]
fn a_rule_too_long_to_compare_is_applied_and_copied_once_shown_whole() {
    let long = "Spanish.\n".repeat(2_005);
    let mut room = rules_room();
    let file = made(&mut room, "long.md", &long);
    let applies = lab("long-applied", room);
    let asked = applies
        .asks(Method::AgentsSetHere, here(&file, true))
        .unwrap();
    let whole: Vec<&Value> = asked["files"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["cut"] == true)
        .collect();
    assert!(!whole.is_empty(), "{asked}");
    for one in whole {
        assert_eq!(one["lines"], json!([]), "{}", one["at"]);
        assert!(one["whole"].as_str().unwrap().contains(&long));
    }
    applies.yes(&asked).unwrap();

    let (mut room, _) = codex_room(true);
    let file = made(&mut room, "long.md", &long);
    let copies = lab("long-copied", room);
    let asked = copies
        .asks(Method::AgentsCopyRule, to_codex(&file))
        .unwrap();
    assert!(asked["rule"]["whole"].as_str().unwrap().ends_with(&long));
    let written = copies.yes(&asked).unwrap();
    assert!(copies.body(&written.id.unwrap()).ends_with(&long));
}

#[test]
fn a_document_with_words_not_approved_is_neither_applied_nor_copied_into() {
    let mut room = rules_room();
    let file = global_rule(&mut room);
    unapproved(&room, &file);
    assert_eq!(
        lab("unapproved", room).asks(Method::AgentsSetHere, here(&file, true)),
        Err(Refused::Unfit)
    );

    let (room, file) = codex_room(true);
    unapproved(&room, &file_brought_from(&room, "AGENTS.md"));
    assert_eq!(
        lab("unapproved-into", room).asks(Method::AgentsCopyRule, to_codex(&file)),
        Err(Refused::Unfit)
    );
}

#[test]
fn a_hook_or_a_memory_is_never_applied_by_a_plugin() {
    let hook = Trigger {
        event: Event::BeforeTool,
        tools: Tools::Shell,
        timeout: 20,
        agents: vec!["nobody".to_owned()],
    };
    let bodies = [
        (
            "no-hook",
            hook_doc("guard.sh", None, &hook, "exit 2\n").unwrap(),
        ),
        (
            "no-memory",
            agents::doc_of("claude", Kind::Memory, "MEMORY.md", b"- one\n").unwrap(),
        ),
    ];
    for (id, body) in bodies {
        let mut room = rules_room();
        let file = made(&mut room, "style.md", "Spanish.\n");
        rewritten(&mut room.session, &file, &body).unwrap();
        assert_eq!(
            lab(id, room).asks(Method::AgentsSetHere, here(&file, true)),
            Err(Refused::Unfit),
            "{id}"
        );
    }
}

#[test]
fn a_locked_destination_answers_locked_to_a_plugin_that_may_read_it() {
    let (mut room, file) = codex_room(true);
    let id = doc_of_file(&room, &file_brought_from(&room, "AGENTS.md"));
    room.session.commit(Op::DocLock { id }).unwrap();
    let mut lab = lab("locked", room);
    assert_eq!(
        lab.asks(Method::AgentsCopyRule, to_codex(&file)),
        Err(Refused::Missing)
    );

    lab.record
        .granted
        .push(grant("docs.locked", Reach::Everything));

    assert_eq!(
        lab.asks(Method::AgentsCopyRule, to_codex(&file)),
        Err(Refused::Locked)
    );
}

#[test]
fn without_the_yes_to_agents_every_call_is_closed() {
    let (room, calls) = every_call();
    let lab = lab("never-said-yes", room);
    lab.withdraw_the_yes_to_agents();

    for (method, args) in calls {
        assert_eq!(
            lab.asks(method, args),
            Err(Refused::AgentsOff),
            "{method:?}"
        );
    }
}

#[test]
fn an_assistant_turned_off_closes_the_calls_that_write_for_it() {
    let (room, file) = waiting_rule_of_claude();
    let off = lab("claude-off", room);
    off.turn_off("claude");
    assert_eq!(
        off.asks(Method::AgentsSetHere, here(&file, true)),
        Err(Refused::AgentsOff)
    );

    let (room, file) = codex_room(true);
    let off = lab("codex-off", room);
    off.turn_off("codex");
    for (method, args) in [
        (Method::AgentsCreateRule, json!({ "to": "codex" })),
        (Method::AgentsCopyRule, to_codex(&file)),
    ] {
        assert_eq!(
            off.asks(method, args),
            Err(Refused::AgentsOff),
            "{method:?}"
        );
    }
}

#[test]
fn a_document_edited_between_the_question_and_the_yes_is_changed() {
    let (room, file) = waiting_rule_of_claude();
    let applying = lab("edited-apply", room);
    let asked = applying
        .asks(Method::AgentsSetHere, here(&file, true))
        .unwrap();
    applying.pending_edit(&file, "Spanish.", "Spanish always.");
    applying.refuses_the_yes(&asked, Refused::Changed);

    let (room, file) = codex_room(true);
    let copy = lab("edited-copy", room);
    let asked = copy.asks(Method::AgentsCopyRule, to_codex(&file)).unwrap();
    copy.pending_edit(&file, "Spanish.", "Spanish always.");
    copy.refuses_the_yes(&asked, Refused::Changed);

    let lead = lab("edited-lead", line_taken_out());
    let file = {
        let session = held(&lead.lent.session);
        bodies(&session)
            .into_iter()
            .find(|(_, body)| Card::of(body).is_some_and(|card| card.name == "tisty-rules.md"))
            .unwrap()
            .0
    };
    let asked = lead.asks(Method::AgentsAddLead, json!({})).unwrap();
    lead.pending_edit(&file, "Spanish.", "Spanish always.");
    lead.refuses_the_yes(&asked, Refused::Changed);
}

#[test]
fn a_file_changed_on_disk_between_the_question_and_the_yes_is_changed() {
    let (room, file) = waiting_rule_of_claude();
    let applying = lab("disk-apply", room);
    let asked = applying
        .asks(Method::AgentsSetHere, here(&file, true))
        .unwrap();
    put(&applying.at(".claude/rules/style.md"), "By hand.\n");
    applying.refuses_the_yes(&asked, Refused::Changed);

    let (room, file) = codex_room(true);
    let copy = lab("disk-copy", room);
    let asked = copy.asks(Method::AgentsCopyRule, to_codex(&file)).unwrap();
    put(&copy.at(CODEX), "By hand.\n");
    copy.refuses_the_yes(&asked, Refused::Changed);

    let lead = lab("disk-lead", line_taken_out());
    let asked = lead.asks(Method::AgentsAddLead, json!({})).unwrap();
    put(&lead.at(MEMORY), "- by hand\n");
    lead.refuses_the_yes(&asked, Refused::Changed);
}

#[test]
fn an_assistant_turned_off_between_the_question_and_the_yes_writes_nothing() {
    let (room, file) = waiting_rule_of_claude();
    let applying = lab("off-apply", room);
    let asked = applying
        .asks(Method::AgentsSetHere, here(&file, true))
        .unwrap();
    applying.turn_off("claude");
    applying.refuses_the_yes(&asked, Refused::AgentsOff);

    let (room, file) = codex_room(false);
    let copy = lab("off-copy", room);
    let asked = copy.asks(Method::AgentsCopyRule, to_codex(&file)).unwrap();
    copy.turn_off("codex");
    copy.refuses_the_yes(&asked, Refused::AgentsOff);

    let lead = lab("off-lead", line_taken_out());
    let asked = lead.asks(Method::AgentsAddLead, json!({})).unwrap();
    lead.turn_off("gemini");
    lead.refuses_the_yes(&asked, Refused::Changed);
}

#[test]
fn the_grant_taken_back_between_the_question_and_the_yes_denies_every_call() {
    let (room, calls) = every_call();
    let mut lab = lab("taken-back", room);
    let granted = lab.record.granted.clone();

    for (method, args) in calls {
        lab.record.granted = granted.clone();
        let asked = lab.asks(method, args).unwrap();
        lab.record.granted.retain(|one| one.id == DOCS);
        lab.refuses_the_yes(
            &asked,
            lacking(method.permission(), tisty_plugin::calls::Ask::Settings),
        );
    }
}

#[test]
fn a_rule_that_appears_between_the_question_and_the_yes_leaves_nothing_more_made() {
    let mut room = room();
    std::fs::remove_file(room.at(CODEX)).unwrap();
    room.bring(&[CLAUDE]);
    let lab = lab("made-meanwhile", room);
    let asked = lab
        .asks(Method::AgentsCreateRule, json!({ "to": "codex" }))
        .unwrap();
    rule_made(&mut held(&lab.lent.session), "codex").unwrap();

    lab.refuses_the_yes(&asked, Refused::Unfit);
}

#[test]
fn a_new_rule_for_an_assistant_with_one_rules_file_that_has_it_is_unfit() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    doc_here(&mut room, "codex", Kind::Rule, "AGENTS.md", "For all.\n");

    assert_eq!(
        lab("has-rule", room).asks(Method::AgentsCreateRule, json!({ "to": "codex" })),
        Err(Refused::Unfit)
    );
}

#[test]
fn a_rule_made_by_a_plugin_is_empty_and_stands_as_one_made_in_the_window() {
    for (id, to, named) in [
        ("empty-global", GLOBAL, Value::Null),
        ("empty-codex", "codex", json!("Codex")),
    ] {
        let fresh = || {
            let mut room = room();
            std::fs::remove_file(room.at(CODEX)).unwrap();
            room.bring(&[CLAUDE]);
            room
        };
        let mut twin = fresh();
        let native = match to == GLOBAL {
            true => agent_rule_copy::global_rule_made(&mut twin.session, HERE),
            false => rule_made(&mut twin.session, to),
        }
        .unwrap();
        let lab = lab(id, fresh());

        let asked = lab
            .asks(Method::AgentsCreateRule, json!({ "to": to }))
            .unwrap();
        assert_eq!(asked["does"], "makes", "{id}");
        assert_eq!(asked["to"], named, "{id}");
        let written = lab.writes_as_foreseen(&asked, &Changes::new());

        let made = written.id.unwrap();
        assert!(
            agents::rendered(&lab.body(&made)).unwrap().is_empty(),
            "{id}"
        );
        let stands = |session: &Session, homes: &Homes, file: &str| {
            let card = card_of(session, Some(homes), HERE, file).unwrap();
            serde_json::to_value(card.unwrap()).unwrap()["here"].clone()
        };
        assert_eq!(
            stands(&held(&lab.lent.session), &lab.lent.homes, &made),
            stands(&twin.session, &twin.homes, &native.id),
            "{id}"
        );
        let before = lab.home();
        let mut ledger = lab.ledger();
        agents_sync::round_now(&held(&lab.lent.session), &lab.lent.homes, &mut ledger);
        assert_eq!(lab.home(), before, "{id}");
    }
}

fn copies_to_codex(id: &str, bring_codex: bool) {
    let (mut room, file) = codex_room(bring_codex);
    let other = doc_here(
        &mut room,
        "claude",
        Kind::Rule,
        "rules/other.md",
        "Other.\n",
    );
    round(&room);
    let title = titled(&room.session.state, &file);
    let lab = lab(id, room);
    lab.pending_edit(&other, "Other.", "Other, edited.");
    let foreseen = lab.copying_to(&file, "codex");
    assert_eq!(foreseen.keys().collect::<Vec<_>>(), [&lab.at(CODEX)]);

    let asked = lab.asks(Method::AgentsCopyRule, to_codex(&file)).unwrap();
    assert_eq!(asked["does"], "copies");
    assert_eq!(asked["to"], "Codex");
    assert_eq!(asked["title"], json!(title));
    assert_eq!(asked["rule"]["does"], "takes");
    let lines = asked["rule"]["lines"].as_array().unwrap();
    assert!(lines.iter().any(|one| one["text"] == "Spanish."), "{asked}");
    assert!(
        !lines
            .iter()
            .any(|one| one["text"].as_str().unwrap().starts_with("agent:")),
        "{asked}"
    );
    let written = lab.writes_as_foreseen(&asked, &foreseen);

    assert!(lab.body(&written.id.unwrap()).ends_with("Spanish.\n"));
    assert_eq!(
        lab.asks(Method::AgentsCopyRule, to_codex(&file)),
        Err(Refused::Unfit),
        "already copied"
    );
}

#[test]
fn a_rule_is_copied_into_the_rule_an_assistant_has_with_the_foreseen_bytes() {
    copies_to_codex("copy-into", true);
}

#[test]
fn a_rule_is_copied_to_an_assistant_with_none_and_made_whole_at_once() {
    copies_to_codex("copy-new", false);
}

#[test]
fn a_rule_with_no_text_is_not_copied() {
    let (mut room, _) = codex_room(true);
    let empty = made(&mut room, "empty.md", "");

    assert_eq!(
        lab("copy-empty", room).asks(Method::AgentsCopyRule, to_codex(&empty)),
        Err(Refused::Unfit)
    );
}

#[test]
fn a_rule_is_not_copied_over_a_file_that_stands_outside_tisty() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let file = global_rule(&mut room);
    let lab = lab("copy-outside", room);
    let before = lab.all();

    assert_eq!(
        lab.asks(Method::AgentsCopyRule, to_codex(&file)),
        Err(Refused::Unfit)
    );
    assert_eq!(lab.all(), before);
}

#[test]
fn the_lead_line_is_put_back_showing_each_file_that_wakes_with_it() {
    let mut room = line_taken_out();
    let other = doc_here(
        &mut room,
        "claude",
        Kind::Rule,
        "rules/other.md",
        "Other.\n",
    );
    round(&room);
    let file = file_brought_from(&room, "tisty-rules.md");
    let lab = lab("leads", room);
    lab.pending_edit(&file, "Spanish.", "Spanish always.");
    lab.pending_edit(&other, "Other.", "Other, edited.");
    let foreseen =
        lab.foreseen(|session, homes, now| foreseeing::led_again(session, homes, now).into());
    let mut both = [lab.at(MEMORY), lab.at(GEMINI)];
    both.sort();
    assert_eq!(foreseen.keys().collect::<Vec<_>>(), [&both[0], &both[1]]);

    let asked = lab.asks(Method::AgentsAddLead, json!({})).unwrap();
    assert_eq!(asked["does"], "leads");
    lab.writes_as_foreseen(&asked, &foreseen);

    assert_eq!(
        std::fs::read_to_string(lab.at(MEMORY)).unwrap(),
        "- remembered\n@tisty-rules.md\n"
    );
    assert_eq!(
        lab.asks(Method::AgentsAddLead, json!({})),
        Ok(json!({ "kind": "settled" }))
    );
}

#[test]
fn a_source_with_words_not_approved_is_not_copied() {
    let (room, file) = codex_room(true);
    unapproved(&room, &file);
    let lab = lab("copy-unapproved", room);

    assert_eq!(
        lab.asks(Method::AgentsCopyRule, to_codex(&file)),
        Err(Refused::Unfit)
    );
}

#[test]
fn a_rule_takes_the_file_of_a_document_the_person_deleted() {
    let mut room = rules_room();
    let name = "rules/style.md";
    let old = doc_here(&mut room, "claude", Kind::Rule, name, "Old.\n");
    round(&room);
    let at = ".claude/rules/style.md";
    assert_eq!(room.read(at), "Old.\n");
    let id = room
        .session
        .state
        .docs
        .values()
        .find(|one| one.file == old)
        .unwrap()
        .id;
    room.session
        .commit(tisty_core::Op::DocDelete { id })
        .unwrap();
    let new = doc_here(&mut room, "claude", Kind::Rule, name, "New.\n");
    let lab = lab("over-a-deleted-one", room);
    let mut ledger = lab.ledger();
    ledger.take(&new, false);
    ledger.keep(&lab.data_folder()).unwrap();

    let asked = lab.asks(Method::AgentsSetHere, here(&new, true)).unwrap();
    assert_eq!(asked["loses"], json!([]));
    lab.yes(&asked).unwrap();

    assert_eq!(std::fs::read_to_string(lab.at(at)).unwrap(), "New.\n");
}

#[test]
fn applying_a_rule_over_a_file_with_other_words_says_it_stays_as_it_is() {
    let mut room = rules_room();
    let at = ".claude/rules/style.md";
    put(Path::new(&room.at(at)), "Theirs.\n");
    let file = doc_here(&mut room, "claude", Kind::Rule, "rules/style.md", "New.\n");
    let lab = lab("over-other-words", room);
    let mut ledger = lab.ledger();
    ledger.take(&file, false);
    ledger.keep(&lab.data_folder()).unwrap();

    let asked = lab.asks(Method::AgentsSetHere, here(&file, true)).unwrap();

    assert_eq!(asked["files"], json!([]), "{asked}");
    let told = asked["untouched"].as_array().unwrap();
    assert_eq!(told.len(), 1, "{asked}");
    assert_eq!(told[0]["why"], "asks");
    assert!(told[0]["at"].as_str().unwrap().ends_with("style.md"));
    lab.yes(&asked).unwrap();
    assert_eq!(std::fs::read_to_string(lab.at(at)).unwrap(), "Theirs.\n");
}

#[test]
fn copying_into_a_rule_whose_file_changed_says_that_file_stays_as_it_is() {
    let (room, file) = codex_room(true);
    put(Path::new(&room.at(CODEX)), "By hand.\n");
    let lab = lab("copy-over-other-words", room);

    let asked = lab.asks(Method::AgentsCopyRule, to_codex(&file)).unwrap();

    assert_eq!(asked["files"], json!([]), "{asked}");
    let told = asked["untouched"].as_array().unwrap();
    assert_eq!(told.len(), 1, "{asked}");
    assert_eq!(told[0]["why"], "asks");
    lab.yes(&asked).unwrap();
    assert_eq!(
        std::fs::read_to_string(lab.at(CODEX)).unwrap(),
        "By hand.\n"
    );
}

fn new_rule() -> Value {
    json!({ "to": GLOBAL })
}

fn new_pdf_skill() -> Value {
    json!({ "name": "pdf", "about": "Reads PDF files.", "to": GLOBAL })
}

fn nothing_brought(id: &str) -> Lab {
    let mut room = room();
    room.bring(&[]);
    lab(id, room)
}

fn documents(lab: &Lab) -> BTreeSet<String> {
    bodies(&held(&lab.lent.session))
        .into_iter()
        .map(|(file, _)| file)
        .collect()
}

fn blocked<T>(folder: &Path, meanwhile: impl FnOnce() -> T) -> T {
    let aside = folder.with_extension("aside");
    std::fs::create_dir_all(folder).unwrap();
    std::fs::rename(folder, &aside).unwrap();
    std::fs::write(folder, b"in the way").unwrap();
    let done = meanwhile();
    std::fs::remove_file(folder).unwrap();
    std::fs::rename(&aside, folder).unwrap();
    done
}

#[test]
fn a_yes_that_fails_keeps_its_ticket_and_repeating_it_makes_one_document_alone() {
    for (id, method, args) in [
        ("fails-rule", Method::AgentsCreateRule, new_rule()),
        ("fails-skill", Method::AgentsCreateSkill, new_pdf_skill()),
    ] {
        let lab = nothing_brought(id);
        let folder = held(&lab.lent.session).paths.docs();
        let before = documents(&lab);
        let on_disk = lab.home();
        let asked = lab.asks(method, args).unwrap();

        let failed = blocked(&folder, || lab.yes(&asked));

        assert_eq!(failed, Err(Refused::Failed), "{id}");
        assert_eq!(documents(&lab), before, "{id}");
        assert_eq!(lab.home(), on_disk, "{id}");

        let made = lab.yes(&asked).unwrap().id.unwrap();
        let mut one_more = before;
        one_more.insert(made);
        assert_eq!(documents(&lab), one_more, "{id}");
        assert_eq!(lab.yes(&asked), Err(Refused::Missing), "{id}");
        assert_eq!(documents(&lab), one_more, "{id}");
    }
}

#[test]
fn a_file_that_could_not_be_written_is_told_as_left_and_the_yes_is_not_repeated() {
    let (room, file) = codex_room(true);
    let lab = lab("copy-left", room);
    let was = std::fs::read(lab.at(CODEX)).unwrap();
    let kept = agents::folder(&lab.data_folder()).join("kept");
    let asked = lab.asks(Method::AgentsCopyRule, to_codex(&file)).unwrap();

    let written = blocked(&kept, || lab.yes(&asked)).unwrap();

    let left: Vec<PathBuf> = written.left.iter().map(|at| plain(Path::new(at))).collect();
    assert_eq!(left, [lab.at(CODEX)]);
    assert_eq!(std::fs::read(lab.at(CODEX)).unwrap(), was);
    let rule = written.id.unwrap();
    assert_eq!(lab.body(&rule).matches("Spanish.").count(), 1);

    assert_eq!(lab.yes(&asked), Err(Refused::Missing));
    assert_eq!(lab.body(&rule).matches("Spanish.").count(), 1);
}

#[test]
fn the_ticket_of_one_plugin_is_missing_for_another_and_still_holds_for_its_own() {
    let lab = nothing_brought("write-mine");
    let asked = lab.asks(Method::AgentsCreateRule, new_rule()).unwrap();
    let before = lab.all();

    let other = plugin("write-not-mine");
    assert_eq!(lab.yes_as(&other, &asked), Err(Refused::Missing));
    assert_eq!(lab.all(), before);

    assert!(lab.yes(&asked).unwrap().id.is_some());
}

#[test]
fn a_newer_question_of_the_same_plugin_takes_the_place_of_the_older() {
    let lab = nothing_brought("write-newer");
    let older = lab.asks(Method::AgentsCreateRule, new_rule()).unwrap();
    let newer = lab
        .asks(Method::AgentsCreateSkill, new_pdf_skill())
        .unwrap();
    let before = lab.all();

    assert_eq!(lab.yes(&older), Err(Refused::Missing));
    assert_eq!(lab.all(), before);

    let made = lab.yes(&newer).unwrap().id.unwrap();
    assert_eq!(Card::of(&lab.body(&made)).unwrap().kind, Kind::Skill);
}

#[test]
fn a_yes_that_comes_after_its_plugin_is_removed_writes_nothing() {
    let lab = nothing_brought("write-removed");
    let asked = lab
        .asks(Method::AgentsCreateSkill, new_pdf_skill())
        .unwrap();
    let before = lab.all();
    let paths = held(&lab.lent.session).paths.clone();

    crate::answers::plugins::tests::installed_and_removed(&paths, &lab.record);

    assert_eq!(lab.yes(&asked), Err(Refused::Missing));
    assert_eq!(lab.all(), before);
}

struct Kept {
    lab: Lab,
    rule: String,
    wrote: Changes,
}

fn kept_up() -> Kept {
    let mut room = rules_room();
    let rule = global_rule(&mut room);
    let lab = lab("agents", room);
    let was = lab.home();
    let asked = lab.asks(Method::AgentsSetHere, here(&rule, true)).unwrap();
    lab.yes(&asked).unwrap();
    let wrote = changed(&was, &lab.home());
    assert!(!wrote.is_empty());
    Kept { lab, rule, wrote }
}

impl Lab {
    fn round(&self) -> agents_sync::Rounded {
        let mut ledger = self.ledger();
        agents_sync::round_now(&held(&self.lent.session), &self.lent.homes, &mut ledger)
    }

    fn plugins(&self) -> PathBuf {
        held(&self.lent.session).paths.plugins()
    }

    fn taken_away(&self) {
        let paths = held(&self.lent.session).paths.clone();
        crate::answers::plugins::tests::installed_and_removed(&paths, &self.record);
    }

    fn turned_off_whole(&self) {
        crate::plugin_health::turned_off(
            &self.plugins(),
            &crate::plugin_bridge::Approved::default(),
            None,
            &self.record.id,
        )
        .unwrap();
    }

    fn turned_on_again(&self) {
        crate::plugin_health::cleared(&self.plugins(), &self.record.id).unwrap();
    }
}

#[test]
fn taking_agents_away_leaves_what_it_wrote_outside_and_tisty_stops_writing_it() {
    let Kept { lab, rule, wrote } = kept_up();
    let before = lab.all();

    lab.taken_away();
    assert_eq!(lab.all(), before);

    lab.pending_edit(&rule, "Spanish.", "Spanish always.");
    let edited = lab.all();
    let told = lab.round();
    if !plugins_run_here() {
        return assert_ne!(lab.home(), before.0);
    }
    assert!(told.told.is_empty() && told.loose.is_empty());
    assert_eq!(lab.all(), edited);

    crate::plugin_bundled::unmark_removed(&lab.plugins(), "agents").unwrap();
    lab.round();
    let resumed = changed(&before.0, &lab.home());
    assert!(!resumed.is_empty());
    assert!(resumed.keys().all(|at| wrote.contains_key(at)));
}

#[test]
fn a_rule_deleted_while_agents_is_off_takes_no_file_away_until_it_is_on_again() {
    let Kept { lab, rule, .. } = kept_up();
    lab.turned_off_whole();
    let before = lab.home();
    {
        let mut session = held(&lab.lent.session);
        let id = session
            .state
            .docs
            .values()
            .find(|one| one.file == rule)
            .map(|one| one.id)
            .unwrap();
        session.commit_all(vec![Op::DocDelete { id }]).unwrap();
    }

    let told = lab.round();
    assert_eq!(lab.home(), before);
    if plugins_run_here() {
        assert!(told.loose.is_empty());
        lab.turned_on_again();
        assert!(!lab.round().loose.is_empty());
    }
}

#[test]
fn a_file_changed_by_hand_while_agents_is_off_is_taken_as_any_change_from_outside() {
    let by_hand = |off: bool| {
        let Kept { lab, rule, wrote } = kept_up();
        let at = wrote.keys().next().unwrap().clone();
        let file = lab.lent.home.join(&at);
        if off {
            lab.turned_off_whole();
        }
        let mine = [std::fs::read(&file).unwrap(), b"Mine, by hand.\n".to_vec()].concat();
        std::fs::write(&file, &mine).unwrap();
        lab.pending_edit(&rule, "Spanish.", "Spanish always.");
        if off {
            lab.round();
            assert_eq!(std::fs::read(&file).unwrap(), mine);
            lab.turned_on_again();
        }
        let told: Vec<&str> = lab.round().told.iter().map(|one| one.standing).collect();
        let now = std::fs::read(&file).unwrap();
        assert!(String::from_utf8_lossy(&now).contains("Mine, by hand."));
        (told, now)
    };

    assert_eq!(by_hand(true), by_hand(false));
}

#[test]
fn a_write_asked_for_while_agents_is_off_is_refused_and_said() {
    let Kept { lab, .. } = kept_up();
    lab.turned_off_whole();
    let before = lab.all();
    let session = held(&lab.lent.session);
    let homes = &lab.lent.homes;

    let asked = [
        agents_sync::turned(&session, homes, HERE, None, true).err(),
        agents_sync::led_again(&session, homes, HERE).err(),
        agents_sync::consented_here(&session, homes, HERE, Some(true)).err(),
    ];
    if plugins_run_here() {
        for one in asked {
            assert_eq!(one.unwrap().code, "pluginWentAgents");
        }
        drop(session);
        assert_eq!(lab.all(), before);
    }
}

#[test]
fn the_skills_of_tisty_itself_are_still_written_while_agents_is_off() {
    let Kept { lab, .. } = kept_up();
    lab.turned_off_whole();
    let before = lab.home();
    let mut ledger = lab.ledger();
    ledger.take_tisty_skills(true);

    let told = crate::answers::tisty_skills::shipped_round(
        &held(&lab.lent.session),
        &lab.lent.homes,
        &mut ledger,
        &tisty_core::agents::shipped(),
    );

    assert!(told.told.iter().any(|one| one.standing == "wrote"));
    let wrote = changed(&before, &lab.home());
    assert!(!wrote.is_empty());
    assert!(
        wrote
            .keys()
            .all(|at| at.iter().any(|step| step == "skills"))
    );
}

#[test]
fn a_yes_waiting_for_its_turn_when_its_plugin_is_taken_away_writes_nothing() {
    let lab = nothing_brought("write-in-flight");
    let asked = lab
        .asks(Method::AgentsCreateSkill, new_pdf_skill())
        .unwrap();
    let before = lab.all();

    std::thread::scope(|threads| {
        let busy = held(&lab.lent.session);
        let late = threads.spawn(|| lab.yes(&asked));
        std::thread::sleep(std::time::Duration::from_millis(50));
        disown(&lab.record.id);
        drop(busy);
        assert_eq!(late.join().unwrap(), Err(Refused::Missing));
    });

    assert_eq!(lab.all(), before);
}

#[path = "plugin_agents_skills_test.rs"]
mod skills;

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
