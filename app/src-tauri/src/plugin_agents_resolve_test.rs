use std::path::PathBuf;

use super::*;
use crate::answers::agents_sync::round_here;
use crate::answers::agents_sync::tests::shared_rules_tests::{applied, rules_room};
use crate::answers::agents_sync::tests::{
    HERE, Room, answered as left_or_taken, doc_here, doc_of_file, file_brought_from, moved_out,
    put, room,
};
use crate::answers::laying;
use crate::plugin_agents::named_places::place_named;
use crate::plugin_agents::tests::hide_from_plugins;
use crate::plugin_agents::tests::{Lent, grant, holding, lend};
use serde_json::json;
use tisty_core::Op;
use tisty_core::agents::{Kind, Ledger};
use tisty_core::model::DocId;
use tisty_plugin::manifest::{Reach, Root};
use tisty_plugin::trust::Provenance;

const PERMISSION: &str = "agents.resolve";
const CLAUDE: &str = ".claude/CLAUDE.md";
const GEMINI: &str = ".gemini/GEMINI.md";
const MEMORY: &str = ".claude/projects/p/memory/MEMORY.md";
const MINE: &str = "# Claude\nTests first.\n";
const THEIRS: &str = "# Claude\nTests last.\n";

struct Desk {
    lent: Lent,
    record: Installed,
    file: String,
    at: String,
    on_disk: PathBuf,
}

fn plugin(id: &str) -> Installed {
    let mut record = holding(vec![
        grant("agents.read", Reach::Everything),
        grant(PERMISSION, Reach::Everything),
        grant("docs.read", Reach::Root(Root::Agents)),
    ]);
    record.id = id.to_owned();
    record.provenance = Provenance::Reviewed;
    record
}

fn desk(id: &str, room: Room, name: &str, on: &str) -> Desk {
    Desk {
        file: file_brought_from(&room, name),
        at: place_named(&room.homes, &room.at(on)),
        on_disk: PathBuf::from(room.at(on)),
        record: plugin(id),
        lent: lend(room),
    }
}

fn outside(id: &str) -> Desk {
    let mut room = room();
    room.bring(&[CLAUDE]);
    put(&room.home.join(CLAUDE), THEIRS);
    desk(id, room, "CLAUDE.md", CLAUDE)
}

fn both(id: &str) -> Desk {
    let mut room = room();
    room.bring(&[CLAUDE]);
    std::fs::remove_dir_all(agents::folder(room.session.paths.data())).unwrap();
    put(&room.home.join(CLAUDE), THEIRS);
    room.bring(&[]);
    desk(id, room, "CLAUDE.md", CLAUDE)
}

fn in_sync(id: &str) -> Desk {
    let mut room = room();
    room.bring(&[CLAUDE]);
    desk(id, room, "CLAUDE.md", CLAUDE)
}

// An earlier Tisty noted that it wrote the file, but not from which documents.
fn unproven(id: &str, on_disk: &str) -> Desk {
    let desk = both(id);
    let mut ledger = Ledger::open(&desk.data(), HERE);
    ledger.settle(&desk.on_disk, THEIRS.as_bytes());
    ledger.keep(&desk.data()).unwrap();
    assert!(ledger.unproven(&desk.on_disk));
    put(&desk.on_disk, on_disk);
    desk
}

fn fake_key() -> String {
    ["-----BEG", "IN RSA PRIV", "ATE KEY-----\nabc\n"].concat()
}

fn whole(text: &str) -> Result<Value, Refused> {
    Ok(json!({ "body": { "text": text, "cut": false } }))
}

fn has(lines: &Value, side: &str, text: &str) -> bool {
    lines
        .as_array()
        .unwrap()
        .iter()
        .any(|one| one["side"] == side && one["text"] == text)
}

impl Desk {
    fn args(&self, keep: &str) -> Value {
        json!({ "id": self.file, "path": self.at, "keep": keep })
    }

    fn ask(&self, method: Method, args: Value) -> Result<Value, Refused> {
        self.lent.ask(&self.record, method, args)
    }

    fn diff(&self) -> Result<Value, Refused> {
        self.ask(
            Method::AgentsGetDiff,
            json!({ "id": self.file, "path": self.at }),
        )
    }

    fn copy(&self, copy: Value) -> Result<Value, Refused> {
        let mut args = json!({ "id": self.file, "path": self.at });
        if !copy.is_null() {
            args["copy"] = copy;
        }
        self.ask(Method::AgentsGetCopy, args)
    }

    fn unlocking(mut self) -> Self {
        let locked = grant("docs.locked", Reach::Everything);
        self.record.granted.push(locked);
        self
    }

    fn question(&self, keep: &str) -> Value {
        self.ask(Method::AgentsKeep, self.args(keep)).unwrap()
    }

    fn ticket(&self, keep: &str) -> String {
        self.question(keep)["ticket"].as_str().unwrap().to_owned()
    }

    fn yes(&self, ticket: &str) -> Result<bool, Refused> {
        self.yes_as(&self.record, ticket)
    }

    fn yes_as(&self, record: &Installed, ticket: &str) -> Result<bool, Refused> {
        keep(&self.lent.session, record, &self.lent.homes, HERE, ticket)
    }

    fn file_now(&self) -> String {
        std::fs::read_to_string(&self.on_disk).unwrap()
    }

    fn doc_now(&self) -> String {
        tisty_core::docs::read(&held(&self.lent.session).paths.docs(), &self.file).unwrap()
    }

    fn data(&self) -> PathBuf {
        held(&self.lent.session).paths.data().to_path_buf()
    }

    // What the ledger holds as last written there, and whether from this document alone.
    fn noted(&self) -> (Option<String>, bool) {
        let ledger = Ledger::open(&self.data(), HERE);
        let from: Vec<&str> = ledger.applied_at(&self.on_disk).collect();
        let written = ledger.written(&self.on_disk).map(str::to_owned);
        (written, from == [self.file.as_str()])
    }

    fn backups(&self) -> usize {
        agents::kept(&self.data(), &self.on_disk).len()
    }

    fn lock(&self) {
        let id = {
            let session = held(&self.lent.session);
            session
                .state
                .docs
                .values()
                .find(|one| one.file == self.file)
                .unwrap()
                .id
        };
        held(&self.lent.session).commit(Op::DocLock { id }).unwrap();
    }
}

#[test]
fn a_synced_file_has_no_difference_to_tell() {
    let desk = in_sync("diff-synced");
    assert_eq!(desk.diff(), Ok(json!({ "items": [], "more": false })));
}

#[test]
fn a_file_changed_alone_is_told_against_what_tisty_would_write() {
    let desk = outside("diff-outside");
    let said = desk.diff().unwrap();
    assert_eq!(
        said,
        json!({ "items": [
            { "side": "same", "text": "# Claude" },
            { "side": "tisty", "text": "Tests first." },
            { "side": "file", "text": "Tests last." },
        ], "more": false })
    );
}

#[test]
fn a_file_and_a_document_that_both_changed_are_told_the_same_way() {
    let desk = both("diff-both");
    let said = desk.diff().unwrap();
    assert!(has(&said["items"], "tisty", "Tests first."), "{said}");
    assert!(has(&said["items"], "file", "Tests last."), "{said}");
    assert!(has(&said["items"], "same", "# Claude"), "{said}");
}

#[test]
fn a_file_taken_away_has_nothing_to_tell_and_nothing_to_copy() {
    let desk = outside("diff-gone");
    std::fs::remove_file(&desk.on_disk).unwrap();
    assert_eq!(desk.diff(), Ok(json!({ "items": [], "more": false })));
    assert_eq!(desk.copy(Value::Null), Err(Refused::Missing));
}

#[test]
fn a_file_holding_a_secret_is_told_to_nobody() {
    let desk = outside("diff-secret");
    put(&desk.on_disk, &format!("# Claude\n{}", fake_key()));
    let place = json!({ "id": desk.file, "path": desk.at });
    for (method, args) in [
        (Method::AgentsGetDiff, place.clone()),
        (Method::AgentsGetCopy, place),
        (Method::AgentsKeep, desk.args("file")),
    ] {
        let fault = desk.lent.fault(&desk.record, method, args);
        assert_eq!(fault.why, Refused::Unfit, "{method:?}");
        assert_eq!(fault.data, Some(json!({ "cause": "secret" })), "{method:?}");
    }
}

#[test]
fn a_place_the_card_does_not_name_is_never_read() {
    let desk = outside("diff-place");
    let bare = desk.on_disk.to_string_lossy().into_owned();
    let tilde = format!("~/{CLAUDE}");
    for at in ["{home}/.claude/other.md", "{home}", &tilde, &bare] {
        let args = json!({ "id": desk.file, "path": at });
        for method in [Method::AgentsGetDiff, Method::AgentsGetCopy] {
            assert_eq!(
                desk.ask(method, args.clone()),
                Err(Refused::Missing),
                "{method:?} {at}"
            );
        }
        let keep = json!({ "id": desk.file, "path": at, "keep": "file" });
        assert_eq!(desk.ask(Method::AgentsKeep, keep), Err(Refused::Missing));
    }
}

#[test]
fn a_document_out_of_reach_is_denied_to_all_three() {
    let desk = outside("diff-reach");
    let docs_elsewhere = {
        let mut record = plugin("diff-reach");
        record.granted = vec![
            grant("agents.read", Reach::Everything),
            grant(PERMISSION, Reach::Everything),
            grant(
                "docs.read",
                Reach::Folder(ulid::Ulid::generate().to_string()),
            ),
        ];
        record
    };
    let no_docs = {
        let mut record = plugin("diff-reach");
        record.granted = vec![grant(PERMISSION, Reach::Everything)];
        record
    };
    let seen = json!({ "id": desk.file, "path": desk.at });
    for record in [&docs_elsewhere, &no_docs] {
        for (method, args) in [
            (Method::AgentsGetDiff, seen.clone()),
            (Method::AgentsGetCopy, seen.clone()),
            (Method::AgentsKeep, desk.args("file")),
        ] {
            assert_eq!(
                desk.lent.ask(record, method, args),
                Err(Refused::Missing),
                "{method:?}"
            );
        }
    }
    let unknown = json!({ "id": "not-a-file", "path": desk.at });
    for method in [Method::AgentsGetDiff, Method::AgentsGetCopy] {
        assert_eq!(desk.ask(method, unknown.clone()), Err(Refused::Missing));
    }
}

#[test]
fn without_agents_resolve_the_three_are_denied_before_anything_is_looked_at() {
    let desk = outside("diff-permission");
    let mut reads = plugin("diff-permission");
    reads.granted.retain(|one| one.id != PERMISSION);
    for method in [
        Method::AgentsGetDiff,
        Method::AgentsGetCopy,
        Method::AgentsKeep,
    ] {
        let said = crate::plugin_bridge::call_until(
            &desk.lent.session,
            &reads,
            method,
            &desk.args("file"),
            &|| false,
        );
        assert_eq!(
            said.map_err(|fault| fault.why),
            Err(Refused::Denied),
            "{method:?}"
        );
    }
}

#[test]
fn a_call_without_a_file_or_a_place_is_invalid() {
    let desk = outside("diff-invalid");
    let long = "a".repeat(1025);
    for args in [
        json!({}),
        json!({ "id": desk.file }),
        json!({ "path": desk.at }),
        json!({ "id": "", "path": desk.at }),
        json!({ "id": desk.file, "path": "" }),
        json!({ "id": 1, "path": desk.at }),
        json!({ "id": desk.file, "path": long }),
    ] {
        for method in [Method::AgentsGetDiff, Method::AgentsGetCopy] {
            assert_eq!(desk.ask(method, args.clone()), Err(Refused::Invalid));
        }
        let mut keep = args.clone();
        keep["keep"] = json!("file");
        assert_eq!(desk.ask(Method::AgentsKeep, keep), Err(Refused::Invalid));
    }
}

#[test]
fn a_null_copy_is_named_as_what_does_not_fit() {
    let desk = outside("copy-null");
    let args = json!({ "id": desk.file, "path": desk.at, "copy": null });
    let keeping = |keep: &str| {
        let mut all = args.clone();
        all["keep"] = json!(keep);
        (Method::AgentsKeep, all)
    };
    for (method, args) in [
        (Method::AgentsGetCopy, args.clone()),
        keeping("file"),
        keeping("copy"),
    ] {
        let lent = &desk.lent;
        let said = answered(
            &lent.session,
            &desk.record,
            &lent.homes,
            HERE,
            method,
            &args,
        );
        assert_eq!(said, Err(Fault::invalid("copy")), "{args}");
    }
}

#[test]
fn the_file_now_is_copied_whole() {
    let desk = outside("copy-now");
    assert_eq!(
        desk.copy(Value::Null),
        Ok(json!({ "body": { "text": THEIRS, "cut": false } }))
    );
}

#[test]
fn a_kept_copy_is_copied_by_its_number_and_a_missing_number_is_missing() {
    let desk = outside("copy-kept");
    desk.yes(&desk.ticket("tisty")).unwrap();
    assert_eq!(desk.file_now(), MINE);

    assert_eq!(
        desk.copy(json!(1)),
        Ok(json!({ "body": { "text": THEIRS, "cut": false } }))
    );
    assert_eq!(
        desk.copy(Value::Null),
        Ok(json!({ "body": { "text": MINE, "cut": false } }))
    );
    for n in [0, 2, 99] {
        assert_eq!(desk.copy(json!(n)), Err(Refused::Missing), "{n}");
    }
    for n in [json!("1"), json!(-1), json!(1.5), json!(true)] {
        assert_eq!(desk.copy(n.clone()), Err(Refused::Invalid), "{n}");
    }
}

#[test]
fn a_kept_copy_with_a_secret_is_told_to_nobody() {
    let desk = outside("copy-kept-secret");
    put(&desk.on_disk, &format!("# Claude\n{}", fake_key()));
    desk.yes(&desk.ticket("tisty")).unwrap();
    assert_eq!(
        desk.copy(Value::Null),
        Ok(json!({ "body": { "text": MINE, "cut": false } }))
    );
    assert_eq!(desk.copy(json!(1)), Err(Refused::Unfit));
}

#[test]
fn a_computer_that_never_said_yes_to_agents_has_no_file_copied() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    std::fs::remove_dir_all(agents::folder(room.session.paths.data())).unwrap();
    put(&room.home.join(CLAUDE), THEIRS);
    let desk = desk("copy-consent", room, "CLAUDE.md", CLAUDE);
    let said = desk.copy(Value::Null);
    assert!(matches!(said, Err(Refused::AgentsOff)), "{said:?}");
}

#[test]
fn each_side_asks_a_question_that_says_what_it_does_and_with_which_lines() {
    let desk = outside("keep-questions");

    let takes = desk.question("file");
    assert_eq!(takes["kind"], "ask");
    assert_eq!(takes["does"], "takes");
    assert_eq!(takes["at"], json!(desk.on_disk.to_string_lossy()));
    assert!(takes["title"].is_string(), "{takes}");
    assert!(has(&takes["lines"], "tisty", "Tests first."), "{takes}");
    assert!(has(&takes["lines"], "file", "Tests last."), "{takes}");

    let card = |one: &Value| one["text"].as_str().unwrap().starts_with("agent:");
    assert!(desk.doc_now().contains("agent:"));
    assert!(!takes["lines"].as_array().unwrap().iter().any(card));

    let changes = desk.question("tisty");
    assert_eq!(changes["does"], "changes");
    assert!(changes["title"].is_string(), "{changes}");
    assert!(has(&changes["lines"], "tisty", "Tests last."), "{changes}");
    assert!(has(&changes["lines"], "file", "Tests first."), "{changes}");
    assert_ne!(changes["print"], takes["print"]);
}

#[test]
fn a_file_too_long_to_compare_is_told_in_part_written_over_and_put_back_once_shown_whole() {
    let desk = outside("keep-long");
    let long = format!("# Claude\n{}", "Tests last.\n".repeat(2_005));
    put(&desk.on_disk, &long);

    let told = desk.diff().unwrap();
    assert_eq!(told["more"], true);
    assert!(has(&told["items"], "file", "Tests last."));

    let changes = desk.question("tisty");
    assert_eq!(changes["cut"], true);
    assert_eq!(desk.yes(changes["ticket"].as_str().unwrap()), Ok(false));
    assert_eq!(desk.file_now(), MINE);

    let restores = json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 1 });
    let asked = desk.ask(Method::AgentsKeep, restores).unwrap();
    assert_eq!(asked["does"], "restores");
    assert_eq!(asked["whole"], json!(long));
    assert_eq!(desk.yes(asked["ticket"].as_str().unwrap()), Ok(false));
    assert_eq!(desk.file_now(), long);
}

#[test]
fn a_file_too_long_to_compare_comes_into_a_document_of_its_own_place_once_all_of_it_is_shown() {
    let desk = outside("keep-long-alone");
    let long = format!(
        "# Claude\n{}The\u{200b} end.\n",
        "Tests last.\n".repeat(2_005)
    );
    put(&desk.on_disk, &long);

    let takes = desk.question("file");

    assert_eq!(takes["does"], "takes");
    assert_eq!(takes["cut"], true);
    assert_eq!(takes["lines"], json!([]));
    let whole = takes["whole"].as_str().unwrap();
    assert_eq!(
        whole.trim_end(),
        long.replace('\u{200b}', "⟨U+200B⟩").trim_end()
    );
    assert_eq!(desk.yes(takes["ticket"].as_str().unwrap()), Ok(true));
    assert!(desk.doc_now().contains("The\u{200b} end."));
}

#[test]
fn a_file_too_long_to_compare_never_comes_into_a_document_that_reaches_others() {
    let mut room = room();
    room.bring(&[]);
    let file = doc_here(&mut room, "global", Kind::Skill, "x/SKILL.md", "Body.\n");
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    let on = ".claude/skills/x/SKILL.md";
    assert!(room.home.join(on).exists());
    put(&room.home.join(on), "Changed.\n");
    let desk = Desk {
        file,
        at: place_named(&room.homes, &room.at(on)),
        on_disk: PathBuf::from(room.at(on)),
        record: plugin("keep-long-shared"),
        lent: lend(room),
    };
    assert_eq!(desk.question("file")["does"], "takes");

    put(&desk.on_disk, &"Changed.\n".repeat(2_005));

    assert_eq!(
        desk.ask(Method::AgentsKeep, desk.args("file")),
        Err(Refused::Unfit)
    );
    assert_eq!(desk.question("tisty")["cut"], true);
}

#[test]
fn a_kept_copy_shown_whole_goes_back_over_a_file_too_long_to_show() {
    let desk = outside("keep-long-copy");
    desk.yes(&desk.ticket("tisty")).unwrap();
    put(&desk.on_disk, &"Tests never.\n".repeat(2_005));

    let restores = json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 1 });
    let asked = desk.ask(Method::AgentsKeep, restores).unwrap();

    assert_eq!(asked["cut"], true);
    assert!(asked.get("whole").is_none(), "{asked}");
    assert!(has(&asked["lines"], "file", "Tests last."), "{asked}");
    assert_eq!(desk.yes(asked["ticket"].as_str().unwrap()), Ok(false));
    assert_eq!(desk.file_now(), THEIRS);
}

#[test]
fn two_changes_that_differ_only_past_what_is_shown_are_two_questions() {
    let desk = outside("keep-long-print");
    let long = |last: &str| format!("# Claude\n{}{last}\n", "Tests last.\n".repeat(2_005));
    put(&desk.on_disk, &long("One."));
    let one = desk.question("tisty");
    put(&desk.on_disk, &long("Two."));
    let two = desk.question("tisty");
    assert_eq!(one["lines"], two["lines"]);
    assert_ne!(one["print"], two["print"]);
    assert_eq!(
        desk.yes(one["ticket"].as_str().unwrap()),
        Err(Refused::Missing)
    );
}

#[test]
fn a_kept_copy_asks_what_restoring_it_does_and_names_no_document() {
    let desk = outside("keep-restores");
    desk.yes(&desk.ticket("tisty")).unwrap();
    put(&desk.on_disk, "# Claude\nTests never.\n");

    let said = desk
        .ask(
            Method::AgentsKeep,
            json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 1 }),
        )
        .unwrap();
    assert_eq!(said["does"], "restores");
    assert_eq!(said["title"], Value::Null);
    assert!(has(&said["lines"], "tisty", "Tests never."), "{said}");
    assert!(has(&said["lines"], "file", "Tests last."), "{said}");
}

#[test]
fn the_question_of_a_file_that_both_changed_is_asked_for_each_side() {
    let desk = both("keep-both");
    assert_eq!(desk.question("file")["does"], "takes");
    assert_eq!(desk.question("tisty")["does"], "changes");
}

#[test]
fn the_same_words_on_both_sides_answer_settled_with_no_question() {
    let desk = outside("keep-settled");
    desk.yes(&desk.ticket("tisty")).unwrap();
    put(&desk.on_disk, THEIRS);
    let same = json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 1 });

    assert_eq!(
        desk.ask(Method::AgentsKeep, same),
        Ok(json!({ "kind": "settled" }))
    );
    assert_eq!(desk.file_now(), THEIRS);
}

#[test]
fn a_file_an_earlier_tisty_wrote_takes_the_words_of_the_document_after_the_yes() {
    let desk = unproven("keep-unproven", THEIRS);
    assert_eq!(
        desk.ask(Method::AgentsKeep, desk.args("file")),
        Err(Refused::Unfit)
    );
    let asked = desk.question("tisty");
    assert_eq!(asked["does"], "changes");
    assert!(has(&asked["lines"], "tisty", "Tests last."), "{asked}");
    assert!(has(&asked["lines"], "file", "Tests first."), "{asked}");
    assert_eq!(desk.file_now(), THEIRS);

    assert_eq!(desk.yes(asked["ticket"].as_str().unwrap()), Ok(false));

    assert_eq!(desk.file_now(), MINE);
    assert_eq!(desk.backups(), 1);
    assert_eq!(desk.noted(), (Some(files::printed(MINE.as_bytes())), true));
}

#[test]
fn a_file_an_earlier_tisty_wrote_that_reads_as_the_document_is_noted_only_after_the_yes() {
    let desk = unproven("keep-unproven-same", MINE);
    let asked = desk.question("tisty");
    assert_eq!(asked["does"], "keeps");
    assert_eq!(
        desk.noted(),
        (Some(files::printed(THEIRS.as_bytes())), false)
    );

    assert_eq!(desk.yes(asked["ticket"].as_str().unwrap()), Ok(false));

    assert_eq!(desk.file_now(), MINE);
    assert_eq!(desk.noted(), (Some(files::printed(MINE.as_bytes())), true));
    assert_eq!(
        desk.ask(Method::AgentsKeep, desk.args("tisty")),
        Err(Refused::Unfit)
    );
}

#[test]
fn nothing_to_take_or_to_change_in_a_synced_file_is_refused_as_unfit() {
    let desk = in_sync("keep-nothing");
    for keep in ["file", "tisty"] {
        assert_eq!(
            desk.ask(Method::AgentsKeep, desk.args(keep)),
            Err(Refused::Unfit),
            "{keep}"
        );
    }
}

#[test]
fn tisty_never_overwrites_a_memory_and_the_file_may_still_be_taken() {
    let mut room = room();
    put(&room.home.join(MEMORY), "- desk\n");
    room.bring(&[CLAUDE, MEMORY]);
    put(&room.home.join(MEMORY), "- desk\n- more\n");
    let desk = desk("keep-memory", room, "projects/p/memory/MEMORY.md", MEMORY);

    assert_eq!(
        desk.ask(Method::AgentsKeep, desk.args("tisty")),
        Err(Refused::Unfit)
    );
    assert_eq!(desk.question("file")["does"], "takes");
    assert_eq!(desk.file_now(), "- desk\n- more\n");
}

#[test]
fn a_locked_document_is_out_of_reach_until_the_plugin_may_read_those_and_then_no_side_changes_it() {
    let mut desk = outside("keep-locked");
    desk.lock();
    for keep in ["file", "tisty"] {
        assert_eq!(
            desk.ask(Method::AgentsKeep, desk.args(keep)),
            Err(Refused::Missing),
            "{keep}"
        );
    }

    desk.record
        .granted
        .push(grant("docs.locked", Reach::Everything));
    for keep in ["file", "tisty"] {
        assert_eq!(
            desk.ask(Method::AgentsKeep, desk.args(keep)),
            Err(Refused::Unfit),
            "{keep}"
        );
    }
    assert_eq!(desk.file_now(), THEIRS);
}

#[test]
fn odd_arguments_for_a_side_are_invalid() {
    let desk = outside("keep-odd");
    let with = |keep: Value, copy: Value| {
        let mut args = json!({ "id": desk.file, "path": desk.at });
        if !keep.is_null() {
            args["keep"] = keep;
        }
        if !copy.is_null() {
            args["copy"] = copy;
        }
        desk.ask(Method::AgentsKeep, args)
    };
    for (keep, copy) in [
        (json!("unknown"), Value::Null),
        (json!(""), Value::Null),
        (json!(7), Value::Null),
        (Value::Null, Value::Null),
        (json!("copy"), Value::Null),
        (json!("copy"), json!("1")),
        (json!("copy"), json!(-1)),
        (json!("file"), json!(1)),
        (json!("tisty"), json!(1)),
    ] {
        assert_eq!(
            with(keep.clone(), copy.clone()),
            Err(Refused::Invalid),
            "{keep} {copy}"
        );
    }
}

#[test]
fn a_copy_that_is_not_there_is_missing_and_asks_nothing() {
    let desk = outside("keep-no-copy");
    let args = json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 4 });
    assert_eq!(desk.ask(Method::AgentsKeep, args), Err(Refused::Missing));
}

#[test]
fn a_question_is_judged_on_the_file_it_asks_about_and_never_writes() {
    let desk = outside("keep-writes-nothing");
    for keep in ["file", "tisty"] {
        desk.question(keep);
    }
    assert_eq!(desk.file_now(), THEIRS);
    assert!(!desk.doc_now().contains("Tests last."));
    assert_eq!(desk.backups(), 0);
}

#[test]
fn the_yes_to_taking_the_file_changes_the_document_and_keeps_its_old_words() {
    let desk = outside("yes-takes");
    let before = desk.doc_now();
    assert!(before.contains("Tests first."));

    assert_eq!(desk.yes(&desk.ticket("file")), Ok(true));

    let after = desk.doc_now();
    assert!(after.contains("Tests last.") && !after.contains("Tests first."));
    assert_eq!(desk.file_now(), THEIRS);
    let data = desk.data();
    let kept: Vec<String> = tisty_core::history::versions(&data, &desk.file)
        .iter()
        .filter_map(|one| tisty_core::history::read(&data, &desk.file, &one.print))
        .collect();
    assert!(kept.contains(&before), "{kept:?}");
    assert_eq!(desk.diff(), Ok(json!({ "items": [], "more": false })));
}

#[test]
fn the_yes_to_the_words_of_tisty_writes_the_file_keeps_what_it_held_and_leaves_the_document() {
    let desk = outside("yes-changes");
    let before = desk.doc_now();

    assert_eq!(desk.yes(&desk.ticket("tisty")), Ok(false));

    assert_eq!(desk.file_now(), MINE);
    assert_eq!(desk.doc_now(), before);
    assert_eq!(desk.backups(), 1);
    assert_eq!(
        agents::read_kept(&desk.data(), &desk.on_disk, 1).unwrap(),
        THEIRS.as_bytes()
    );
}

#[test]
fn the_yes_to_a_kept_copy_puts_it_back_and_keeps_what_it_covers() {
    let desk = outside("yes-restores");
    desk.yes(&desk.ticket("tisty")).unwrap();
    put(&desk.on_disk, "# Claude\nTests never.\n");
    let before = desk.doc_now();

    let ticket = desk.ticket_of_copy(1);
    assert_eq!(desk.yes(&ticket), Ok(false));

    assert_eq!(desk.file_now(), THEIRS);
    assert_eq!(desk.doc_now(), before);
    let covered: Vec<Vec<u8>> = (1..=desk.backups() as u64)
        .filter_map(|n| agents::read_kept(&desk.data(), &desk.on_disk, n).ok())
        .collect();
    assert!(
        covered.contains(&b"# Claude\nTests never.\n".to_vec()),
        "{covered:?}"
    );
}

impl Desk {
    fn ticket_of_copy(&self, copy: u64) -> String {
        let args = json!({ "id": self.file, "path": self.at, "keep": "copy", "copy": copy });
        let said = self.ask(Method::AgentsKeep, args).unwrap();
        said["ticket"].as_str().unwrap().to_owned()
    }
}

#[test]
fn both_sides_may_still_be_kept_when_the_file_and_the_document_both_changed() {
    let desk = both("yes-both-file");
    assert_eq!(desk.yes(&desk.ticket("file")), Ok(true));
    assert!(desk.doc_now().contains("Tests last."));

    let desk = both("yes-both-tisty");
    assert_eq!(desk.yes(&desk.ticket("tisty")), Ok(false));
    assert_eq!(desk.file_now(), MINE);
    assert_eq!(desk.backups(), 1);
}

#[test]
fn a_file_changed_after_the_question_refuses_the_yes_and_writes_nothing() {
    for keep in ["file", "tisty"] {
        let desk = outside(&format!("late-file-{keep}"));
        let ticket = desk.ticket(keep);
        let doc = desk.doc_now();
        put(&desk.on_disk, "# Claude\nTests later.\n");

        assert_eq!(desk.yes(&ticket), Err(Refused::Changed), "{keep}");
        assert_eq!(desk.yes(&ticket), Err(Refused::Missing), "{keep}");

        assert_eq!(desk.file_now(), "# Claude\nTests later.\n");
        assert_eq!(desk.doc_now(), doc);
        assert_eq!(desk.backups(), 0);
    }
}

#[test]
fn a_document_changed_after_the_question_refuses_the_yes_and_writes_nothing() {
    for keep in ["file", "tisty"] {
        let desk = outside(&format!("late-doc-{keep}"));
        let ticket = desk.ticket(keep);
        let around = desk.doc_now().replace("Tests first.", "Tests middle.");
        let saved = laying::saved(
            &desk.lent.session,
            desk.file.clone(),
            around.clone(),
            None,
            None,
            None,
        );
        assert!(saved.is_ok());

        assert_eq!(desk.yes(&ticket), Err(Refused::Changed), "{keep}");

        assert_eq!(desk.file_now(), THEIRS);
        assert_eq!(desk.doc_now(), around);
        assert_eq!(desk.backups(), 0);
    }
}

#[test]
fn a_document_locked_after_the_question_refuses_the_yes() {
    let mut desk = outside("late-lock");
    desk.record
        .granted
        .push(grant("docs.locked", Reach::Everything));
    let ticket = desk.ticket("file");
    desk.lock();

    assert_eq!(desk.yes(&ticket), Err(Refused::Unfit));
    assert!(!waiting("late-lock"));

    assert!(!desk.doc_now().contains("Tests last."));
}

#[test]
fn a_ticket_is_used_once() {
    let desk = outside("ticket-once");
    let ticket = desk.ticket("tisty");
    assert_eq!(desk.yes(&ticket), Ok(false));
    assert_eq!(desk.yes(&ticket), Err(Refused::Missing));
    assert_eq!(desk.backups(), 1);
}

#[test]
fn an_unknown_ticket_is_missing_and_leaves_the_question_standing() {
    let desk = outside("ticket-unknown");
    assert_eq!(desk.yes("nope"), Err(Refused::Missing));
    let ticket = desk.ticket("tisty");
    assert_eq!(desk.yes("nope"), Err(Refused::Missing));
    assert_eq!(desk.yes(&ticket), Ok(false));
}

#[test]
fn the_ticket_of_one_plugin_is_missing_for_another_and_still_holds_for_its_own() {
    let desk = outside("ticket-mine");
    let ticket = desk.ticket("tisty");
    let other = plugin("ticket-not-mine");
    assert_eq!(desk.yes_as(&other, &ticket), Err(Refused::Missing));
    assert_eq!(desk.file_now(), THEIRS);
    assert_eq!(desk.yes(&ticket), Ok(false));
}

#[test]
fn a_newer_question_of_the_same_plugin_takes_the_place_of_the_older() {
    let desk = outside("ticket-newer");
    let older = desk.ticket("file");
    let newer = desk.ticket("tisty");
    assert_ne!(older, newer);

    assert_eq!(desk.yes(&older), Err(Refused::Missing));
    assert_eq!(desk.yes(&newer), Ok(false));
    assert_eq!(desk.file_now(), MINE);
}

#[test]
fn a_question_that_settles_leaves_the_older_one_waiting() {
    let desk = outside("ticket-settled");
    let ticket = desk.ticket("tisty");
    desk.yes(&desk.ticket("tisty")).unwrap();
    assert_eq!(desk.yes(&ticket), Err(Refused::Missing));
}

#[test]
fn a_plugin_taken_away_leaves_no_question_waiting() {
    let desk = outside("ticket-disowned");
    let ticket = desk.ticket("tisty");
    disown("ticket-disowned");
    assert_eq!(desk.yes(&ticket), Err(Refused::Missing));
    assert_eq!(desk.file_now(), THEIRS);

    disown("never-asked");
}

#[test]
fn a_yes_that_comes_after_its_plugin_is_removed_writes_nothing() {
    let desk = outside("yes-removed");
    let ticket = desk.ticket("tisty");
    let paths = held(&desk.lent.session).paths.clone();

    crate::answers::plugins::tests::installed_and_removed(&paths, &desk.record);

    assert_eq!(desk.yes(&ticket), Err(Refused::Missing));
    assert_eq!(desk.file_now(), THEIRS);
    assert_eq!(desk.backups(), 0);
}

#[test]
fn disowning_one_plugin_leaves_the_question_of_another() {
    let one = outside("ticket-one");
    let two = outside("ticket-two");
    let (first, second) = (one.ticket("tisty"), two.ticket("tisty"));
    disown("ticket-one");
    assert_eq!(one.yes(&first), Err(Refused::Missing));
    assert_eq!(two.yes(&second), Ok(false));
}

#[test]
fn the_permission_withdrawn_between_the_question_and_the_yes_refuses_it() {
    let desk = outside("ticket-withdrawn");
    let ticket = desk.ticket("tisty");
    let mut withdrawn = plugin("ticket-withdrawn");
    withdrawn.granted.retain(|one| one.id != PERMISSION);

    assert_eq!(
        desk.yes_as(&withdrawn, &ticket),
        Err(lacking(
            "agents.resolve",
            tisty_plugin::calls::Ask::Settings
        ))
    );

    assert_eq!(desk.file_now(), THEIRS);
    assert_eq!(desk.backups(), 0);
    assert_eq!(desk.yes(&ticket), Err(Refused::Missing));
}

#[test]
fn the_window_reading_a_document_in_between_does_not_change_what_the_yes_does() {
    let desk = outside("ticket-read");
    let ticket = desk.ticket("file");
    desk.ask(Method::AgentsGet, json!({ "id": desk.file }))
        .unwrap();
    desk.diff().unwrap();
    desk.copy(Value::Null).unwrap();

    assert_eq!(desk.yes(&ticket), Ok(true));
}

#[test]
fn the_file_of_a_memory_is_taken_in_after_the_yes() {
    let mut room = room();
    put(&room.home.join(MEMORY), "- desk\n");
    room.bring(&[CLAUDE, MEMORY]);
    put(&room.home.join(MEMORY), "- desk\n- more\n");
    let desk = desk(
        "keep-memory-takes",
        room,
        "projects/p/memory/MEMORY.md",
        MEMORY,
    );

    assert_eq!(desk.yes(&desk.ticket("file")), Ok(true));
    assert!(desk.doc_now().contains("- more"));
}

#[test]
fn a_file_two_documents_contend_for_is_kept_for_neither_side() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let standing = file_brought_from(&room, "CLAUDE.md");
    let rival = doc_here(&mut room, "claude", Kind::Rule, "CLAUDE.md", "Spanish.\n");
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    put(&room.home.join(CLAUDE), THEIRS);
    let at = place_named(&room.homes, &room.at(CLAUDE));
    let lent = lend(room);
    let record = plugin("keep-contended");

    for file in [&standing, &rival] {
        for keep in ["file", "tisty"] {
            let args = json!({ "id": file, "path": at, "keep": keep });
            assert_eq!(
                lent.ask(&record, Method::AgentsKeep, args),
                Err(Refused::Unfit),
                "{keep}"
            );
        }
    }
    assert!(!waiting("keep-contended"));
}

fn waiting(plugin: &str) -> bool {
    WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains_key(plugin)
}

pub(in crate::plugin_agents) fn link_folder(from: &std::path::Path, to: &std::path::Path) {
    #[cfg(windows)]
    {
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(from)
            .arg(to)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
    #[cfg(not(windows))]
    std::os::unix::fs::symlink(to, from).unwrap();
}

fn several(hide: bool, id: &str) -> (Lent, Installed, Value) {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let standing = file_brought_from(&room, "CLAUDE.md");
    let rival = doc_here(&mut room, "claude", Kind::Rule, "CLAUDE.md", "Spanish.\n");
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    put(&room.home.join(CLAUDE), THEIRS);
    if hide {
        hide_from_plugins(&mut room, &rival);
    }
    let at = place_named(&room.homes, &room.at(CLAUDE));
    (
        lend(room),
        plugin(id),
        json!({ "id": standing, "path": at }),
    )
}

#[test]
fn a_place_made_of_several_documents_is_denied_when_one_of_them_is_out_of_reach() {
    let asked = |method: Method, mut args: Value| {
        if method == Method::AgentsKeep {
            args["keep"] = json!("file");
        }
        args
    };
    let (open, record, args) = several(false, "several-open");
    for method in [Method::AgentsGetDiff, Method::AgentsGetCopy] {
        let said = open.ask(&record, method, asked(method, args.clone()));
        assert_ne!(said, Err(Refused::Missing), "{method:?}");
    }

    let (lent, record, args) = several(true, "several-hidden");
    for method in [
        Method::AgentsGetDiff,
        Method::AgentsGetCopy,
        Method::AgentsKeep,
    ] {
        let said = lent.ask(&record, method, asked(method, args.clone()));
        assert_eq!(said, Err(Refused::Missing), "{method:?}");
    }
    assert!(!waiting("several-hidden"));
}

#[test]
fn a_file_last_written_from_a_document_out_of_reach_is_denied_to_all_three() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let writer = file_brought_from(&room, "CLAUDE.md");
    let newer = doc_here(&mut room, "claude", Kind::Rule, "CLAUDE.md", "Spanish.\n");
    moved_out(&mut room, &writer);
    put(&room.home.join(CLAUDE), THEIRS);
    let at = place_named(&room.homes, &room.at(CLAUDE));
    let on_disk = PathBuf::from(room.at(CLAUDE));
    let data = room.session.paths.data().to_path_buf();
    let applied: Vec<String> = agents::Ledger::open(&data, HERE)
        .applied_at(&on_disk)
        .map(str::to_owned)
        .collect();
    assert_eq!(applied, std::slice::from_ref(&writer));
    let lent = lend(room);
    let record = plugin("written-hidden");

    for method in [
        Method::AgentsGetDiff,
        Method::AgentsGetCopy,
        Method::AgentsKeep,
    ] {
        let mut args = json!({ "id": newer, "path": at });
        if method == Method::AgentsKeep {
            args["keep"] = json!("tisty");
        }
        assert_eq!(
            lent.ask(&record, method, args),
            Err(Refused::Missing),
            "{method:?}"
        );
    }
    assert!(!waiting("written-hidden"));
}

// An earlier Tisty made the file of two documents, and the person threw one away since.
fn mixed_with_one_gone(id: &str, hide: bool) -> Desk {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let left = file_brought_from(&room, "CLAUDE.md");
    let gone = doc_here(&mut room, "claude", Kind::Rule, "gone.md", "Tests last.\n");
    let on_disk = PathBuf::from(room.at(CLAUDE));
    put(&on_disk, THEIRS);
    let data = room.session.paths.data().to_path_buf();
    let mut ledger = Ledger::open(&data, HERE);
    ledger.settle(&on_disk, THEIRS.as_bytes());
    ledger.applied_to(&on_disk, [left, gone.clone()]);
    ledger.keep(&data).unwrap();
    if hide {
        hide_from_plugins(&mut room, &gone);
    }
    let docs = &room.session.state.docs;
    let doc = docs.values().find(|one| one.file == gone).unwrap().id;
    let thrown = Op::DocTrash {
        id: doc,
        with: None,
    };
    room.session.commit(thrown).unwrap();
    assert!(room.session.state.trash.contains_key(&doc));
    desk(id, room, "CLAUDE.md", CLAUDE)
}

#[test]
fn a_file_made_with_a_document_thrown_away_is_written_over_and_its_words_told_to_nobody() {
    let desk = mixed_with_one_gone("mixed-gone", false);
    assert_eq!(desk.diff(), Err(Refused::Missing));
    assert_eq!(desk.copy(Value::Null), Err(Refused::Missing));
    let takes = desk.ask(Method::AgentsKeep, desk.args("file"));
    assert_eq!(takes, Err(Refused::Missing));

    let asked = desk.question("tisty");
    assert_eq!(asked["does"], "changes");
    assert_eq!(desk.yes(asked["ticket"].as_str().unwrap()), Ok(false));

    assert_eq!(desk.file_now(), MINE);
    assert_eq!(desk.backups(), 1);
    assert_eq!(desk.noted(), (Some(files::printed(MINE.as_bytes())), true));
    assert_eq!(desk.copy(json!(1)), Err(Refused::Missing));
    assert_eq!(desk.unlocking().copy(json!(1)), whole(THEIRS));
}

#[test]
fn a_file_made_with_a_document_gone_for_good_is_written_over_only_for_who_reads_locked_ones() {
    let mut desk = mixed_with_one_gone("mixed-purged", false);
    {
        let mut session = held(&desk.lent.session);
        let row = session.state.trash.values().next().unwrap();
        let purge = Op::DocPurge {
            id: row.kept.id,
            thrown: row.at,
        };
        session.commit(purge).unwrap();
        assert!(session.state.trash.is_empty());
    }
    let keep = desk.ask(Method::AgentsKeep, desk.args("tisty"));
    assert_eq!(keep, Err(Refused::Missing));

    let may_not = desk.record.clone();
    desk = desk.unlocking();
    desk.yes(&desk.ticket("tisty")).unwrap();
    assert_eq!(desk.copy(json!(1)), whole(THEIRS));
    desk.record = may_not;
    assert_eq!(desk.copy(json!(1)), Err(Refused::Missing));
    assert_eq!(desk.copy(Value::Null), whole(MINE));
}

#[test]
fn a_page_thrown_away_is_as_locked_or_archived_as_the_document_it_belongs_to() {
    type Mark = fn(&mut Kept);
    let marks: [(&str, Mark); 2] = [
        ("mixed-page-locked", |one| one.locked = true),
        ("mixed-page-archived", |one| one.archived = true),
    ];
    for (id, mark) in marks {
        for thrown in [false, true] {
            let desk = mixed_with_one_gone(id, false);
            {
                let mut session = held(&desk.lent.session);
                let state = std::sync::Arc::make_mut(&mut session.state);
                let page = state.trash.values_mut().next().unwrap();
                let mut mother = page.clone();
                mother.kept.id = DocId::generate();
                mother.kept.file = "mother.md".to_owned();
                mark(&mut mother.kept);
                page.kept.page_of = Some(mother.kept.id);
                match thrown {
                    true => drop(state.trash.insert(mother.kept.id, mother)),
                    false => drop(state.docs.insert(mother.kept.id, mother.kept)),
                }
            }
            let keep = desk.ask(Method::AgentsKeep, desk.args("tisty"));
            assert_eq!(keep, Err(Refused::Missing), "{id} {thrown}");
            assert_eq!(desk.unlocking().question("tisty")["does"], "changes");
        }
    }
}

// The person writes the document over the file from Tisty's own window, so the file it covers is kept.
fn covered(desk: &Desk) {
    let at = desk.on_disk.to_string_lossy();
    agents_sync::kept_side(
        &mut held(&desk.lent.session),
        &desk.lent.homes,
        HERE,
        &at,
        true,
    )
    .unwrap();
    assert_eq!((desk.file_now().as_str(), desk.backups()), (MINE, 1));
}

#[test]
fn a_copy_made_with_a_document_hidden_from_plugins_is_told_to_none_and_put_back_all_the_same() {
    let desk = mixed_with_one_gone("copy-hidden", true).unlocking();
    covered(&desk);
    assert_eq!(desk.copy(json!(1)), Err(Refused::Missing));
    assert_eq!(desk.copy(Value::Null), whole(MINE));

    let mut args = desk.args("copy");
    args["copy"] = json!(1);
    let asked = desk.ask(Method::AgentsKeep, args).unwrap();
    assert_eq!(asked["does"], "restores");
    desk.yes(asked["ticket"].as_str().unwrap()).unwrap();
    assert_eq!(desk.file_now(), THEIRS);

    assert_eq!(desk.copy(Value::Null), Err(Refused::Missing));
    assert_eq!(desk.diff(), Err(Refused::Missing));
    let takes = desk.ask(Method::AgentsKeep, desk.args("file"));
    assert_eq!(takes, Err(Refused::Missing));
    assert_eq!(desk.copy(json!(2)), whole(MINE));

    desk.yes(&desk.ticket("tisty")).unwrap();
    assert_eq!(desk.copy(Value::Null), whole(MINE));
    assert_eq!(desk.copy(json!(3)), Err(Refused::Missing));
}

#[test]
fn a_copy_kept_before_copies_said_where_they_came_from_is_told_only_to_who_reads_locked_ones() {
    let desk = in_sync("copy-unsaid");
    let folder = agents::folder(&desk.data());
    files::keep(&folder, &desk.on_disk, THEIRS.as_bytes(), None).unwrap();
    assert_eq!(desk.copy(json!(1)), Err(Refused::Denied));
    assert_eq!(desk.unlocking().copy(json!(1)), whole(THEIRS));
}

#[test]
fn a_file_left_with_its_agent_is_told_to_none_who_may_not_read_the_document_that_wrote_it() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let writer = file_brought_from(&room, "CLAUDE.md");
    moved_out(&mut room, &writer);
    left_or_taken(&mut room, CLAUDE, false);
    assert_eq!(room.read(CLAUDE), MINE);
    doc_here(&mut room, "claude", Kind::Rule, "CLAUDE.md", "Spanish.\n");
    let desk = desk("left-with-agent", room, "CLAUDE.md", CLAUDE);
    assert_ne!(desk.file, writer);

    assert_eq!(desk.copy(Value::Null), Err(Refused::Missing));
    assert_eq!(desk.diff(), Err(Refused::Missing));
    let desk = desk.unlocking();
    assert_eq!(desk.copy(Value::Null), Err(Refused::Missing));
    assert_eq!(desk.diff(), Err(Refused::Missing));
}

#[test]
fn geminis_memory_is_told_though_tisty_put_its_lines_there_before_it_was_brought() {
    let mut room = rules_room();
    applied(&mut room, "a.md", "Spanish.\n");
    applied(&mut room, "b.md", "Short.\n");
    room.bring(&[GEMINI]);
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    let now = room.read(GEMINI) + "- likes tea\n";
    assert!(now.contains("@shared-a.md\n@shared-b.md\n"), "{now}");
    put(&room.home.join(GEMINI), &now);

    let desk = desk("gemini-memory", room, "GEMINI.md", GEMINI);
    assert_eq!(desk.copy(Value::Null), whole(&now));
    assert_eq!(desk.copy(json!(1)), whole("- remembered\n"));
}

#[test]
fn a_copy_an_earlier_tisty_put_back_is_told_only_to_who_reads_locked_ones() {
    let desk = in_sync("copy-put-back-before");
    let folder = agents::folder(&desk.data());
    files::keep(&folder, &desk.on_disk, THEIRS.as_bytes(), None).unwrap();
    put(&desk.on_disk, "By hand.\n");
    assert_eq!(desk.copy(Value::Null), whole("By hand.\n"));
    put(&desk.on_disk, THEIRS);
    assert_eq!(desk.copy(Value::Null), Err(Refused::Denied));
    assert_eq!(desk.diff(), Err(Refused::Denied));
    assert_eq!(desk.unlocking().copy(Value::Null), whole(THEIRS));
}

fn note_lost(desk: &Desk) {
    let key = agents::path_key(&desk.on_disk);
    let shelf = agents::folder(&desk.data())
        .join("kept")
        .join(&files::printed(key.as_bytes())[..24]);
    let _ = std::fs::remove_file(shelf.join("now.from"));
    assert!(!shelf.join("now.from").exists());
}

#[test]
fn a_file_whose_note_is_gone_is_told_as_written_and_once_changed_only_to_who_reads_locked_ones() {
    let desk = in_sync("note-gone");
    let folder = agents::folder(&desk.data());
    files::keep(&folder, &desk.on_disk, THEIRS.as_bytes(), None).unwrap();
    note_lost(&desk);
    assert_eq!(desk.copy(Value::Null), whole(MINE));

    put(&desk.on_disk, "By hand.\n");
    assert_eq!(desk.copy(Value::Null), Err(Refused::Denied));
    assert_eq!(desk.diff(), Err(Refused::Denied));
    let takes = desk.ask(Method::AgentsKeep, desk.args("file"));
    assert_eq!(takes, Err(Refused::Denied));
    assert_eq!(desk.unlocking().copy(Value::Null), whole("By hand.\n"));
}

// The ledger was lost, and the person said yes to Agents again.
fn unrecorded(id: &str) -> Desk {
    let desk = in_sync(id);
    let mut ledger = Ledger::fresh(HERE);
    ledger.consent(true);
    ledger.keep(&desk.data()).unwrap();
    put(&desk.on_disk, THEIRS);
    desk
}

#[test]
fn a_file_with_no_record_and_no_copies_is_told_as_ever() {
    let desk = unrecorded("record-lost-bare");
    note_lost(&desk);
    assert_eq!(desk.copy(Value::Null), whole(THEIRS));
    assert!(has(&desk.diff().unwrap()["items"], "file", "Tests last."));
    assert_eq!(desk.question("file")["does"], "takes");
}

#[test]
fn a_file_with_copies_and_neither_record_nor_note_is_told_only_to_who_reads_locked_ones() {
    let desk = unrecorded("record-lost");
    note_lost(&desk);
    let folder = agents::folder(&desk.data());
    files::keep(&folder, &desk.on_disk, MINE.as_bytes(), None).unwrap();
    let takes = |desk: &Desk| desk.ask(Method::AgentsKeep, desk.args("file"));
    assert_eq!(desk.copy(Value::Null), Err(Refused::Denied));
    assert_eq!(desk.copy(json!(1)), Err(Refused::Denied));
    assert_eq!(desk.diff(), Err(Refused::Denied));
    assert_eq!(takes(&desk), Err(Refused::Denied));

    let card = desk
        .ask(Method::AgentsGet, json!({ "id": desk.file }))
        .unwrap();
    let copies = &card["places"][0]["copies"];
    assert_eq!(copies[0]["copy"], 1, "{card}");
    assert_eq!(copies[0]["bytes"], MINE.len(), "{card}");
    let mut args = desk.args("copy");
    args["copy"] = json!(1);
    let asked = desk.ask(Method::AgentsKeep, args).unwrap();
    assert_eq!(asked["does"], "restores");

    let desk = desk.unlocking();
    assert_eq!(desk.copy(Value::Null), whole(THEIRS));
    assert_eq!(desk.copy(json!(1)), whole(MINE));
    assert!(has(&desk.diff().unwrap()["items"], "file", "Tests last."));
    assert_eq!(takes(&desk).unwrap()["does"], "takes");
}

#[test]
fn a_file_nobody_can_tell_the_documents_of_is_told_only_to_who_reads_locked_ones() {
    let desk = unproven("copy-unproven", THEIRS);
    assert_eq!(desk.copy(Value::Null), Err(Refused::Denied));
    assert_eq!(desk.unlocking().copy(Value::Null), whole(THEIRS));
}

#[test]
fn a_file_made_with_a_document_the_plugin_could_not_read_stays_denied_once_that_is_thrown_away() {
    let desk = mixed_with_one_gone("mixed-gone-hidden", true);
    for keep in ["file", "tisty"] {
        let said = desk.ask(Method::AgentsKeep, desk.args(keep));
        assert_eq!(said, Err(Refused::Missing), "{keep}");
    }
    assert!(!waiting("mixed-gone-hidden"));
}

#[test]
fn a_place_that_is_a_link_out_of_the_folder_gives_none_of_its_text() {
    let mut room = room();
    room.bring(&[CLAUDE]);
    let elsewhere = tempfile::tempdir().unwrap();
    std::fs::write(elsewhere.path().join("CLAUDE.md"), "Private words.\n").unwrap();
    std::fs::remove_dir_all(room.home.join(".claude")).unwrap();
    link_folder(&room.home.join(".claude"), elsewhere.path());
    let desk = desk("copy-link", room, "CLAUDE.md", CLAUDE);

    let said = desk.copy(Value::Null);

    assert_eq!(said, Err(Refused::Unfit));
    assert!(!format!("{said:?}").contains("Private"));
}

#[test]
fn a_refused_question_leaves_no_ticket_waiting() {
    let desk = outside("keep-no-ticket");
    let args = json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 9 });
    assert!(desk.ask(Method::AgentsKeep, args).is_err());
    assert!(!waiting("keep-no-ticket"));
    desk.ticket("tisty");
    assert!(waiting("keep-no-ticket"));
}

#[test]
fn a_copy_is_not_restored_while_its_assistant_is_paused() {
    let desk = outside("keep-paused");
    desk.yes(&desk.ticket("tisty")).unwrap();
    let turn = |on: bool| {
        let session = held(&desk.lent.session);
        agents_sync::turned(&session, &desk.lent.homes, HERE, Some("claude"), on).unwrap();
    };
    turn(false);
    let args = json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 1 });

    assert_eq!(
        desk.ask(Method::AgentsKeep, args.clone()),
        Err(Refused::Unfit)
    );
    assert!(!waiting("keep-paused"));

    turn(true);
    assert_eq!(
        desk.ask(Method::AgentsKeep, args).unwrap()["does"],
        "restores"
    );
}

#[test]
fn a_copy_is_not_restored_over_a_memory() {
    let mut room = room();
    put(&room.home.join(MEMORY), "- desk\n");
    room.bring(&[CLAUDE, MEMORY]);
    let at = PathBuf::from(room.at(MEMORY));
    let folder = agents::folder(room.session.paths.data());
    files::write_over(&folder, &at, b"- other\n", None).unwrap();
    let desk = desk(
        "keep-memory-copy",
        room,
        "projects/p/memory/MEMORY.md",
        MEMORY,
    );
    assert_eq!(agents::kept(&desk.data(), &desk.on_disk).len(), 1);

    let args = json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 1 });
    assert_eq!(desk.ask(Method::AgentsKeep, args), Err(Refused::Unfit));
    assert!(!waiting("keep-memory-copy"));
    assert_eq!(desk.file_now(), "- other\n");
}

#[test]
fn a_copy_of_only_blanks_is_not_restored() {
    let desk = outside("keep-blank-copy");
    put(&desk.on_disk, " \n\n");
    desk.yes(&desk.ticket("tisty")).unwrap();
    assert_eq!(desk.file_now(), MINE);

    let args = json!({ "id": desk.file, "path": desk.at, "keep": "copy", "copy": 1 });
    assert_eq!(desk.ask(Method::AgentsKeep, args), Err(Refused::Unfit));
    assert!(!waiting("keep-blank-copy"));
}

#[test]
fn a_yes_that_fails_while_writing_keeps_its_ticket_and_the_same_yes_works_once_the_cause_is_gone() {
    let desk = outside("yes-fails");
    let ticket = desk.ticket("tisty");
    std::fs::remove_file(&desk.on_disk).unwrap();
    std::fs::create_dir(&desk.on_disk).unwrap();

    assert_eq!(desk.yes(&ticket), Err(Refused::Failed));
    assert!(waiting("yes-fails"));

    std::fs::remove_dir(&desk.on_disk).unwrap();
    put(&desk.on_disk, THEIRS);
    assert_eq!(desk.yes(&ticket), Ok(false));
    assert_eq!(desk.file_now(), MINE);
    assert!(!waiting("yes-fails"));
}

const SHARED: &str = ".agents/skills/x/SKILL.md";

fn twins(id: &str, before_lending: impl FnOnce(&mut Room, &str)) -> (Desk, String) {
    let mut room = room();
    std::fs::create_dir_all(room.home.join(".dsh")).unwrap();
    room.bring(&[]);
    let first = doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    let twin = doc_here(&mut room, "dsh", Kind::Skill, "x/SKILL.md", "Body.\n");
    round_here(&mut room.session, &room.homes, HERE).unwrap();
    put(&room.home.join(SHARED), "Changed.\n");
    before_lending(&mut room, &twin);
    let desk = Desk {
        file: first,
        at: place_named(&room.homes, &room.at(SHARED)),
        on_disk: PathBuf::from(room.at(SHARED)),
        record: plugin(id),
        lent: lend(room),
    };
    (desk, twin)
}

fn words_of(desk: &Desk, file: &str) -> String {
    tisty_core::docs::read(&held(&desk.lent.session).paths.docs(), file).unwrap()
}

#[test]
fn taking_the_file_of_a_twin_skill_names_both_documents_and_changes_both() {
    let (desk, twin) = twins("twins-both", |_, _| {});

    let question = desk.question("file");
    let title = question["title"].as_str().unwrap();
    for level in ["codex", "dsh"] {
        let name = crate::wiring::agents::assistant(level).unwrap().name;
        assert!(title.contains(name), "{title}");
    }

    assert!(
        desk.yes(question["ticket"].as_str().unwrap()).unwrap(),
        "a document changed"
    );
    assert!(desk.doc_now().contains("Changed."));
    assert!(words_of(&desk, &twin).contains("Changed."));
}

#[test]
fn the_file_of_a_twin_skill_is_not_taken_when_the_twin_is_out_of_reach() {
    let (desk, twin) = twins("twins-hidden", hide_from_plugins);

    assert_eq!(
        desk.ask(Method::AgentsKeep, desk.args("file")),
        Err(Refused::Missing)
    );
    assert!(!waiting("twins-hidden"));
    assert!(words_of(&desk, &twin).contains("Body."));
}

#[test]
fn the_file_of_a_twin_skill_is_not_taken_when_the_twin_is_locked() {
    let (mut desk, twin) = twins("twins-locked", |room, twin| {
        let id = doc_of_file(room, twin);
        room.session.commit(Op::DocLock { id }).unwrap();
    });
    assert_eq!(
        desk.ask(Method::AgentsKeep, desk.args("file")),
        Err(Refused::Missing)
    );

    desk.record
        .granted
        .push(grant("docs.locked", Reach::Everything));
    assert_eq!(
        desk.ask(Method::AgentsKeep, desk.args("file")),
        Err(Refused::Unfit)
    );
    assert!(words_of(&desk, &twin).contains("Body."));
}

#[test]
fn a_twin_changed_after_the_question_refuses_the_yes_and_writes_nothing() {
    let (desk, twin) = twins("twins-changed", |_, _| {});
    let ticket = desk.ticket("file");
    let own = words_of(&desk, &twin).replace("Body.", "Its own.");
    let saved = laying::saved(
        &desk.lent.session,
        twin.clone(),
        own.clone(),
        None,
        None,
        None,
    );
    assert!(saved.is_ok());

    assert_eq!(desk.yes(&ticket), Err(Refused::Unfit));
    assert!(desk.doc_now().contains("Body."));
    assert_eq!(words_of(&desk, &twin), own);
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
