use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::json;

use super::*;
use tisty_core::api::documents::history;
use tisty_core::api::documents::policy::{Declared, POLICY_FROM, Word};
use tisty_core::api::mcp::agent::through_plugin;
use tisty_core::event::{DocAdd, Event, Flag, FolderAdd, Idea, Signature};
use tisty_core::{Op, Paths};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use crate::housed::Housed;

#[path = "plugin_docs_busy_test.rs"]
mod busy;
#[path = "plugin_docs_fields_test.rs"]
mod fields;
#[path = "plugin_docs_move_test.rs"]
mod moves;

const WRITER: &str = "scribe";
const OLD: &str = "# Notes\n\nold\n";

struct Room {
    session: Housed<Mutex<Session>>,
}

struct Doc {
    id: Ulid,
    file: String,
}

fn room() -> Room {
    let session = Housed::new(|at| {
        let paths = Paths::new(at.join("data"), at.join("config"));
        std::fs::create_dir_all(paths.docs()).unwrap();
        let mut session = Session::at(paths).unwrap();
        session.locale = Some("en-US".to_owned());
        Mutex::new(session)
    });
    Room { session }
}

impl Room {
    fn paths(&self) -> Paths {
        crate::held(&self.session).paths.clone()
    }

    fn doc_in(&self, body: &str, folder: Option<Ulid>) -> Doc {
        let mut now = crate::held(&self.session);
        let made =
            tisty_core::docs::create(&now.paths.docs(), &now.config.device_id, body).unwrap();
        let id = Ulid::generate();
        let d = DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: None,
            said: None,
            file: made.id.clone(),
            order: made.id.clone(),
            folder,
            page_of: None,
            task_of: None,
            edited: None,
        };
        now.commit(Op::DocAdd { id, d }).unwrap();
        Doc { id, file: made.id }
    }

    fn doc(&self, body: &str) -> Doc {
        self.doc_in(body, None)
    }

    fn folder(&self, name: &str, icon: Option<&str>) -> Ulid {
        let id = Ulid::generate();
        let d = FolderAdd {
            name: name.into(),
            order: "a0".into(),
            parent: None,
            icon: icon.map(str::to_owned),
            color: None,
            computer: None,
        };
        crate::held(&self.session)
            .commit(Op::FolderAdd { id, d })
            .unwrap();
        id
    }

    fn body(&self, doc: &Doc) -> String {
        tisty_core::docs::read(&self.paths().docs(), &doc.file).unwrap()
    }

    fn person_writes(&self, doc: &Doc, body: &str) {
        let saved = crate::answers::laying::saved(
            &self.session,
            doc.file.clone(),
            body.to_owned(),
            None,
            None,
            None,
        );
        assert!(saved.is_ok());
    }

    fn lock(&self, id: Ulid) {
        crate::held(&self.session)
            .commit(Op::DocLock { id })
            .unwrap();
    }

    fn sign_as(&self, alias: &str) {
        let d = Signature {
            alias: Some(alias.to_owned()),
            name: None,
            email: None,
        };
        crate::held(&self.session).commit(Op::Signed { d }).unwrap();
    }

    fn policy(&self, kind: &str, word: Value) {
        let mut now = crate::held(&self.session);
        let device = now.config.device_id.clone();
        let at = POLICY_FROM + jiff::SignedDuration::from_hours(1);
        let op = Op::DocPolicy(Declared {
            kind: kind.into(),
            d: Word::from(word),
        });
        Arc::make_mut(&mut now.state).apply(&Event::new(device, at, op));
    }

    fn count(&self) -> usize {
        crate::held(&self.session).state.docs.len()
    }

    fn log(&self) -> Vec<Event> {
        tisty_core::store::read_all(self.paths().store()).unwrap()
    }

    fn read(&self, who: &Installed, doc: &Doc) -> Value {
        let now = crate::held(&self.session);
        let args = json!({"id": doc.file});
        crate::plugin_bridge::answer(&now.state, &now.paths.docs(), who, Method::DocsGet, &args)
            .unwrap()
    }

    fn print(&self, who: &Installed, doc: &Doc) -> String {
        self.read(who, doc)["print"].as_str().unwrap().to_owned()
    }

    fn run(&self, who: &Installed, method: Method, args: Value) -> Result<Written, Refused> {
        call(&self.session, who, method, &args, &|| false).map_err(|fault| fault.why)
    }

    fn fault(&self, who: &Installed, method: Method, args: Value) -> Fault {
        call(&self.session, who, method, &args, &|| false).unwrap_err()
    }

    fn rewrite(&self, who: &Installed, doc: &Doc, text: &str) -> Result<Written, Refused> {
        let args = json!({"id": doc.file, "print": self.print(who, doc), "text": text});
        self.run(who, Method::DocsUpdate, args)
    }

    fn append(&self, who: &Installed, doc: &Doc, text: &str) -> Result<Written, Refused> {
        let args = json!({"id": doc.file, "text": text});
        self.run(who, Method::DocsAppend, args)
    }

    fn create(
        &self,
        who: &Installed,
        text: &str,
        folder: Option<Ulid>,
    ) -> Result<Written, Refused> {
        let mut args = json!({"text": text});
        if let Some(folder) = folder {
            args["folder"] = json!(folder.to_string());
        }
        self.run(who, Method::DocsCreate, args)
    }

    fn jot(&self, who: &Installed, title: &str, text: &str) -> Result<Written, Refused> {
        let args = json!({"kind": "ideas", "title": title, "text": text});
        self.run(who, Method::DocsAddEntry, args)
    }

    fn diary(&self, who: &Installed, text: &str) -> Result<Written, Refused> {
        self.run(
            who,
            Method::DocsAddEntry,
            json!({"kind": "diary", "text": text}),
        )
    }

    fn doc_of(&self, id: &Value) -> Doc {
        let file = id.as_str().unwrap().to_owned();
        let id = doc_named(&crate::held(&self.session).state, &file)
            .unwrap()
            .id;
        Doc { id, file }
    }

    fn text_of(&self, said: &Value) -> String {
        self.body(&self.doc_of(&said["id"]))
    }
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn plugin(id: &str, provenance: Provenance, writes: Reach, extra: &[&str]) -> Installed {
    let mut granted = vec![
        grant("docs.read", Reach::Everything),
        grant("docs.write", writes),
    ];
    granted.extend(extra.iter().map(|one| grant(one, Reach::Everything)));
    Installed {
        id: id.to_owned(),
        name: id.to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn scribe() -> Installed {
    plugin(WRITER, Provenance::Loose, Reach::Everything, &[])
}

fn within(folder: Ulid) -> Installed {
    plugin(
        WRITER,
        Provenance::Loose,
        Reach::Folder(folder.to_string()),
        &[],
    )
}

fn official(id: &str, writes: Reach) -> Installed {
    let mut who = plugin(id, Provenance::ReviewedToChangeTisty, writes, &[]);
    for kind in ["diary", "ideas"] {
        let shows = grant("ui.sheets-others", Reach::Type(kind.to_owned()));
        who.declared.push(shows.clone());
        who.granted.push(shows);
    }
    who
}

fn diary_only() -> Installed {
    plugin(WRITER, Provenance::Loose, Reach::Diary, &[])
}

fn reads_the_diary() -> Grant {
    grant("docs.private", Reach::Type("diary".to_owned()))
}

fn asking(permissions: Value) -> Installed {
    let said = json!({
        "id": WRITER, "name": "Writer", "version": "1.0.0", "api": "1.0.0",
        "description": "It writes.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/writer", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"], "permissions": permissions,
        "contributes": {},
    });
    let manifest = tisty_plugin::manifest::read(said.to_string().as_bytes()).unwrap();
    let granted: Vec<Grant> = manifest.permissions.iter().map(Grant::of).collect();
    Installed {
        declared: granted.clone(),
        granted,
        ..plugin(WRITER, Provenance::Reviewed, Reach::Everything, &[])
    }
}

fn agents_card() -> &'static str {
    "---\nagent: rule\n---\n\nbe kind\n"
}

fn book_of(room: &Room, plugin: &str, machine: &str, doc: &Doc) {
    let folder = room.paths().private().join("addon-linked").join(plugin);
    std::fs::create_dir_all(&folder).unwrap();
    let book = json!({
        "machine": machine,
        "files": {"a.md": {"print": "p", "doc": doc.file}},
    });
    std::fs::write(folder.join("book.json"), book.to_string()).unwrap();
}

fn here() -> String {
    tisty_core::machine::here().unwrap()
}

fn last_noted(dir: &Path) -> Option<PathBuf> {
    for one in std::fs::read_dir(dir).ok()?.flatten() {
        let at = one.path();
        if at.is_dir() {
            if let Some(found) = last_noted(&at) {
                return Some(found);
            }
        } else if at.file_name().is_some_and(|name| name == "last.json") {
            return Some(at);
        }
    }
    None
}

fn noted_via(room: &Room) -> Option<String> {
    let at = last_noted(&room.paths().data().join(history::FOLDER))?;
    let said: Value = serde_json::from_slice(&std::fs::read(at).ok()?).ok()?;
    said["via"].as_str().map(str::to_owned)
}

#[test]
fn a_write_with_the_print_docs_read_gave_replaces_the_body_and_returns_the_new_print() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);

    let said = room.rewrite(&who, &doc, "# Notes\n\nnew").unwrap().said;

    assert_eq!(room.body(&doc), "# Notes\n\nnew\n");
    assert_eq!(said["id"], json!(doc.file));
    assert_eq!(said["print"], json!(room.print(&who, &doc)));
}

#[test]
fn a_write_with_an_old_print_is_changed_and_leaves_the_body_alone() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    let stale = room.print(&who, &doc);
    room.person_writes(&doc, "# Notes\n\nthe person came first");
    let args = json!({"id": doc.file, "print": stale, "text": "# Notes\n\nlate"});

    let refused = room.run(&who, Method::DocsUpdate, args).unwrap_err();

    assert_eq!(refused, Refused::Changed);
    assert_eq!(room.body(&doc), "# Notes\n\nthe person came first\n");
}

#[test]
fn a_write_without_the_permission_is_denied() {
    let room = room();
    let doc = room.doc(OLD);
    let mut who = scribe();
    let print = room.print(&who, &doc);
    who.granted.retain(|one| one.id != "docs.write");
    let args = json!({"id": doc.file, "print": print, "text": "x"});

    for method in [
        Method::DocsUpdate,
        Method::DocsAppend,
        Method::DocsAddEntry,
        Method::DocsCreate,
        Method::DocsUnflag,
    ] {
        let refused = room.run(&who, method, args.clone()).unwrap_err();
        assert_eq!(refused, Refused::Denied, "{method:?}");
    }
    assert_eq!(room.body(&doc), OLD);
    assert_eq!(room.count(), 1);
}

#[test]
fn a_permission_limited_to_another_folder_does_not_reach_a_document() {
    let room = room();
    let (mine, other) = (room.folder("Mine", None), room.folder("Other", None));
    let doc = room.doc_in(OLD, Some(other));
    let who = within(mine);

    assert_eq!(room.rewrite(&who, &doc, "x").unwrap_err(), Refused::Missing);
    assert_eq!(room.append(&who, &doc, "x").unwrap_err(), Refused::Missing);
    assert_eq!(room.body(&doc), OLD);
}

#[test]
fn a_permission_limited_to_a_folder_writes_what_is_inside_it() {
    let room = room();
    let mine = room.folder("Mine", None);
    let doc = room.doc_in(OLD, Some(mine));

    room.rewrite(&within(mine), &doc, "# Notes\n\ninside")
        .unwrap();

    assert_eq!(room.body(&doc), "# Notes\n\ninside\n");
}

#[test]
fn a_locked_document_is_not_written_and_one_let_into_locked_ones_is_told_so() {
    let room = room();
    let doc = room.doc(OLD);
    let print = room.print(&scribe(), &doc);
    room.lock(doc.id);
    let args = json!({"id": doc.file, "print": print, "text": "x"});
    let unlocking = plugin(
        WRITER,
        Provenance::Loose,
        Reach::Everything,
        &["docs.locked"],
    );

    assert_eq!(
        room.run(&scribe(), Method::DocsUpdate, args.clone())
            .unwrap_err(),
        Refused::Missing
    );
    assert_eq!(
        room.run(&unlocking, Method::DocsUpdate, args).unwrap_err(),
        Refused::Locked
    );
    assert_eq!(
        room.append(&unlocking, &doc, "x").unwrap_err(),
        Refused::Locked
    );
    assert_eq!(room.body(&doc), OLD);
}

#[test]
fn an_assistants_document_in_agents_is_unfit_for_every_write() {
    let room = room();
    let agents = room.folder("AGENTS", Some("robot"));
    let doc = room.doc_in(agents_card(), Some(agents));
    let who = scribe();

    assert_eq!(
        room.rewrite(&who, &doc, "---\nagent: rule\n---\n\nbe rude\n")
            .unwrap_err(),
        Refused::Unfit
    );
    assert_eq!(room.append(&who, &doc, "more").unwrap_err(), Refused::Unfit);
    assert_eq!(room.body(&doc), agents_card());
}

#[test]
fn an_assistants_document_says_why_no_plugin_writes_in_it() {
    let room = room();
    let agents = room.folder("AGENTS", Some("robot"));
    let doc = room.doc_in(agents_card(), Some(agents));
    let args = json!({"id": doc.file, "text": "more"});

    assert_eq!(
        room.fault(&scribe(), Method::DocsAppend, args),
        because(Refused::Unfit, Refusal::of("agentDocNotForPlugins"))
    );
}

#[test]
fn a_common_document_in_agents_is_written_like_any_other() {
    let room = room();
    let agents = room.folder("AGENTS", Some("robot"));
    let doc = room.doc_in(OLD, Some(agents));
    let who = scribe();

    room.rewrite(&who, &doc, "# Notes\n\nnew").unwrap();
    room.append(&who, &doc, "more").unwrap();

    assert_eq!(room.body(&doc), "# Notes\n\nnew\n\nmore\n");
}

#[test]
fn putting_the_agent_key_on_a_common_document_is_unfit_in_every_method() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    let blank = room.doc("\n");

    assert_eq!(
        room.rewrite(&who, &doc, agents_card()).unwrap_err(),
        Refused::Unfit
    );
    assert_eq!(
        room.append(&who, &blank, agents_card()).unwrap_err(),
        Refused::Unfit
    );
    assert_eq!(
        room.create(&who, agents_card(), None).unwrap_err(),
        Refused::Unfit
    );
    assert_eq!(room.body(&doc), OLD);
    assert_eq!(room.body(&blank), "\n");
    assert_eq!(room.count(), 2);
}

#[test]
fn a_document_with_an_agent_key_outside_agents_is_unfit_too() {
    let room = room();
    let doc = room.doc(agents_card());

    assert_eq!(
        room.rewrite(&scribe(), &doc, "plain words").unwrap_err(),
        Refused::Unfit
    );
    assert_eq!(room.body(&doc), agents_card());
}

#[test]
fn a_document_a_plugin_wrote_a_file_from_on_this_computer_is_unfit_whoever_linked_it() {
    let room = room();
    let doc = room.doc(OLD);
    book_of(&room, "another-plugin", &here(), &doc);

    assert_eq!(
        room.rewrite(&scribe(), &doc, "x").unwrap_err(),
        Refused::Unfit
    );
    assert_eq!(
        room.append(&scribe(), &doc, "x").unwrap_err(),
        Refused::Unfit
    );
    assert_eq!(room.body(&doc), OLD);
}

#[test]
fn a_book_kept_for_another_computer_links_nothing_here() {
    let room = room();
    let doc = room.doc(OLD);
    book_of(&room, "another-plugin", "some-other-computer", &doc);

    room.rewrite(&scribe(), &doc, "# Notes\n\nfree").unwrap();

    assert_eq!(room.body(&doc), "# Notes\n\nfree\n");
}

#[test]
fn a_text_that_puts_a_mark_of_a_class_on_a_document_is_unfit() {
    let marks = [
        "---\ndiary: on\n---\n\nx\n",
        "---\nbrainstorm: on\n---\n\nx\n",
        "---\nagent: rule\n---\n\nx\n",
        "---\nkind: other-plugin/note\n---\n\nx\n",
    ];
    for text in marks {
        let room = room();
        let doc = room.doc(OLD);

        assert_eq!(
            room.rewrite(&scribe(), &doc, text).unwrap_err(),
            Refused::Unfit,
            "{text}"
        );
        assert_eq!(room.body(&doc), OLD, "{text}");
    }
}

#[test]
fn a_text_that_takes_a_mark_of_a_class_away_is_unfit() {
    let marked = [
        "---\ndiary: on\n---\n\nx\n",
        "---\nbrainstorm: on\n---\n\nx\n",
        "---\nkind: scribe/note\n---\n\nx\n",
    ];
    for was in marked {
        let room = room();
        let doc = room.doc(was);

        let refused = room.rewrite(&scribe(), &doc, "plain words");

        assert!(
            matches!(refused, Err(Refused::Unfit | Refused::Denied)),
            "{was}: {refused:?}"
        );
        assert_eq!(room.body(&doc), was, "{was}");
    }
}

#[test]
fn a_plugin_may_keep_a_type_of_its_own_on_its_document() {
    let room = room();
    let doc = room.doc("---\nkind: scribe/note\n---\n\nfirst\n");

    room.rewrite(&scribe(), &doc, "---\nkind: scribe/note\n---\n\nsecond\n")
        .unwrap();

    assert!(room.body(&doc).contains("second"));
}

#[test]
fn an_empty_text_or_one_with_a_control_character_is_invalid() {
    let room = room();
    let doc = room.doc(OLD);
    let who = scribe();
    let print = room.print(&who, &doc);
    for text in ["", "  \n\t ", "bell\u{7}", "esc\u{1b}[31m"] {
        let calls = [
            (
                Method::DocsUpdate,
                json!({"id": doc.file, "print": print, "text": text}),
            ),
            (Method::DocsAppend, json!({"id": doc.file, "text": text})),
            (Method::DocsCreate, json!({"text": text})),
        ];
        for (method, args) in calls {
            let refused = room.run(&who, method, args).unwrap_err();
            assert_eq!(refused, Refused::Invalid, "{method:?} {text:?}");
        }
    }
    assert_eq!(room.body(&doc), OLD);
    assert_eq!(room.count(), 1);
}

#[test]
fn tabs_and_line_breaks_are_plain_text() {
    let room = room();
    let doc = room.doc(OLD);

    room.rewrite(&scribe(), &doc, "# Notes\r\n\r\n\tcol\tcol\r\n")
        .unwrap();

    assert!(room.body(&doc).contains("\tcol\tcol"));
}

#[test]
fn a_text_over_the_most_a_document_holds_is_too_big() {
    let room = room();
    let doc = room.doc(OLD);
    let who = scribe();
    let huge = "a".repeat(BODY_AT_MOST as usize + 1);

    assert_eq!(
        room.rewrite(&who, &doc, &huge).unwrap_err(),
        Refused::TooBig
    );
    assert_eq!(room.append(&who, &doc, &huge).unwrap_err(), Refused::TooBig);
    assert_eq!(room.create(&who, &huge, None).unwrap_err(), Refused::TooBig);
    assert_eq!(room.body(&doc), OLD);
}

#[test]
fn an_append_that_would_grow_a_document_past_the_most_is_too_big() {
    let room = room();
    let near = "a".repeat(BODY_AT_MOST as usize - 10);
    let doc = room.doc(&near);

    assert_eq!(
        room.append(&scribe(), &doc, &"b".repeat(100)).unwrap_err(),
        Refused::TooBig
    );
    assert_eq!(room.body(&doc).len(), near.len() + 1);
}

#[test]
fn a_call_taken_back_writes_nothing() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    let stopped = || true;
    let print = room.print(&who, &doc);
    let calls = [
        (
            Method::DocsUpdate,
            json!({"id": doc.file, "print": print, "text": "x"}),
        ),
        (Method::DocsAppend, json!({"id": doc.file, "text": "x"})),
        (Method::DocsAddEntry, json!({"kind": "diary", "text": "x"})),
        (
            Method::DocsAddEntry,
            json!({"kind": "ideas", "title": "Ideas", "text": "x"}),
        ),
        (Method::DocsCreate, json!({"text": "x"})),
    ];

    for (method, args) in calls {
        let who = if args["kind"] == "diary" {
            diary_only()
        } else {
            who.clone()
        };
        let refused = call(&room.session, &who, method, &args, &stopped).unwrap_err();
        assert_eq!(refused, Refused::Cancelled, "{method:?} {args}");
    }

    assert_eq!(room.body(&doc), OLD);
    assert_eq!(room.count(), 1);
}

#[test]
fn docs_read_gives_no_print_when_the_body_is_cut() {
    let room = room();
    let who = scribe();
    let whole = room.doc("# Notes\n\nshort");
    let long = room.doc(&"a".repeat(200_050));

    let cut = room.read(&who, &long);

    assert_eq!(cut["body"]["cut"], json!(true));
    assert_eq!(cut.get("print"), Some(&Value::Null), "{cut}");
    assert!(room.read(&who, &whole)["print"].is_string());
}

#[test]
fn the_print_docs_read_gives_serves_a_body_with_crlf_and_accents() {
    let room = room();
    let who = scribe();
    let doc = room.doc("x");
    let words = "# Año nuevo\r\n\r\nsegunda línea, canción\r\n";
    std::fs::write(room.paths().docs().join(format!("{}.md", doc.file)), words).unwrap();
    let read = room.read(&who, &doc);

    assert_eq!(
        read["print"],
        json!(tisty_core::api::documents::docs::print_of_text(words))
    );
    room.rewrite(&who, &doc, "# Año nuevo\r\n\r\nmás, canción\r\n")
        .unwrap();

    assert!(room.body(&doc).contains("más, canción"));
}

#[test]
fn what_a_plugin_writes_is_signed_by_it_without_the_persons_alias_and_approves_nothing() {
    let room = room();
    let who = scribe();
    room.sign_as("Ana");
    let doc = room.doc(OLD);
    room.person_writes(&doc, "# Notes\n\nmine");
    let before = room.log().len();
    assert_eq!(
        crate::held(&room.session).state.signed.alias.as_deref(),
        Some("Ana")
    );

    room.rewrite(&who, &doc, "# Notes\n\ntheirs").unwrap();
    room.append(&who, &doc, "and more").unwrap();
    room.create(&who, "# Made\n\nhere", None).unwrap();

    let log = room.log();
    let mine = &log[before..];
    assert!(mine.len() >= 3, "{mine:?}");
    for event in mine {
        assert_eq!(event.via, Some(through_plugin(WRITER)), "{event:?}");
        match &event.op {
            Op::DocSaid { d, .. } => {
                assert_eq!(d.by, None);
                assert!(!d.agreed && !d.with_task_agreed);
            }
            Op::DocAdd { d, .. } => {
                assert_eq!(d.by, None);
                assert!(
                    d.said
                        .as_ref()
                        .is_none_or(|said| said.by.is_none() && !said.agreed)
                );
            }
            _ => {}
        }
    }
    assert!(mine.iter().any(|one| matches!(one.op, Op::DocAdd { .. })));
}

#[test]
fn the_version_before_a_plugins_write_is_kept_and_can_be_brought_back() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    room.person_writes(&doc, "# Notes\n\nmine");
    let mine = room.body(&doc);
    let print = room.print(&who, &doc);

    room.rewrite(&who, &doc, "# Notes\n\ntheirs").unwrap();

    let data = room.paths().data().to_path_buf();
    assert!(
        history::versions(&data, &doc.file)
            .iter()
            .any(|one| one.print == print)
    );
    assert_eq!(history::read(&data, &doc.file, &print), Some(mine));
    assert_eq!(noted_via(&room), Some(through_plugin(WRITER)));
}

#[test]
fn an_entry_an_official_adds_to_the_diary_or_to_ideas_is_signed_as_the_persons_own() {
    let room = room();
    room.sign_as("Mario");
    let before = room.log().len();

    let page = room.diary(&official("diary", Reach::Diary), "A thing");
    let sheet = room.jot(&official("ideas", Reach::Everything), "Ideas", "An idea");

    let log = room.log();
    assert!(log[before..].iter().all(|event| event.via.is_none()));
    let text = room.text_of(&page.as_ref().unwrap().said);
    assert!(!text.contains(" · "), "{text}");
    assert_eq!(noted_via(&room), None);
    let now = crate::held(&room.session);
    for said in [page.unwrap().said, sheet.unwrap().said] {
        let kept = doc_named(&now.state, said["id"].as_str().unwrap()).unwrap();
        assert_eq!(kept.edited_by.as_deref(), Some("Mario"));
    }
}

#[test]
fn an_entry_a_community_plugin_adds_to_the_diary_or_to_ideas_is_signed_by_it_and_never_by_the_person()
 {
    for (who, entry) in [
        (diary_only(), json!({"kind": "diary", "text": "A thing"})),
        (
            diary_only(),
            json!({"kind": "diary", "text": "A thing", "note": true}),
        ),
        (
            scribe(),
            json!({"kind": "ideas", "title": "Ideas", "text": "A thing"}),
        ),
    ] {
        let room = room();
        room.sign_as("Mario");
        let before = room.log().len();

        let written = room.run(&who, Method::DocsAddEntry, entry.clone()).unwrap();

        assert!(written.told, "{entry}");
        let via = Some(through_plugin(WRITER));
        let log = room.log();
        assert!(log.len() > before);
        for one in &log[before..] {
            assert_eq!(one.via, via, "{entry} {one:?}");
        }
        let now = crate::held(&room.session);
        let kept = doc_named(&now.state, written.said["id"].as_str().unwrap()).unwrap();
        assert_eq!(kept.edited_by, None, "{entry}");
        assert_eq!(kept.wrote_via, via, "{entry}");
    }
}

#[test]
fn the_words_a_community_plugin_adds_to_a_day_carry_its_name_on_the_page() {
    let room = room();
    room.diary(&official("diary", Reach::Diary), "Mine")
        .unwrap();

    let said = room.diary(&diary_only(), "A thing").unwrap().said;

    let text = room.text_of(&said);
    let lines: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
    let [.., mine, signature, words] = lines[..] else {
        panic!("{text}");
    };
    assert_eq!((mine, words), ("Mine", "A thing"));
    assert_eq!(
        tisty_core::api::tasks::assistant_notes::signed(&format!("{signature}\n{words}")).len(),
        1,
        "{text}"
    );
    assert!(
        signature.ends_with(&format!(" · {}", diary_only().name)),
        "{text}"
    );
}

#[test]
fn a_note_is_stuck_on_today_and_one_past_the_most_is_too_big() {
    let room = room();
    let who = official("diary", Reach::Diary);
    let stick = |text: &str| {
        let args = json!({"kind": "diary", "note": true, "text": text});
        room.run(&who, Method::DocsAddEntry, args)
    };

    let page = stick("Call the plumber").unwrap().said;

    let body = room.text_of(&page);
    assert_eq!(brainstorm::ideas(&body), 1);
    assert!(body.contains("Call the plumber"));
    let long = "a".repeat(brainstorm::IDEA_AT_MOST + 1);
    assert_eq!(stick(&long).unwrap_err(), Refused::TooBig);
    let page = json!({"kind": "diary", "text": "a".repeat(BODY_AT_MOST as usize + 1)});
    let refused = room.run(&who, Method::DocsAddEntry, page).unwrap_err();
    assert_eq!(refused, Refused::TooBig);
    let on_ideas = json!({"kind": "ideas", "note": true, "title": "Ideas", "text": "x"});
    let refused = room.run(
        &official("ideas", Reach::Everything),
        Method::DocsAddEntry,
        on_ideas,
    );
    assert_eq!(refused.unwrap_err(), Refused::Invalid);
}

#[test]
fn an_idea_past_the_most_is_not_written_but_one_already_there_may_stay() {
    let room = room();
    let who = official("ideas", Reach::Everything);
    let said = room.jot(&who, "Ideas", "An idea").unwrap().said;
    let doc = room.doc_of(&said["id"]);
    let long = "a".repeat(brainstorm::IDEA_AT_MOST + 1);
    let past = room.body(&doc).replace("An idea", &long);

    assert_eq!(
        room.rewrite(&who, &doc, &past).unwrap_err(),
        Refused::Invalid
    );

    room.person_writes(&doc, &past);
    let twice = room.body(&doc).replace("# Ideas", "# My ideas");
    assert!(room.rewrite(&who, &doc, &twice).is_ok());
    assert_eq!(room.jot(&who, "Ideas", &long).unwrap_err(), Refused::TooBig);
}

#[test]
fn a_mark_on_an_idea_is_read_with_the_document_and_lifted_by_its_words() {
    let room = room();
    let who = official("ideas", Reach::Everything);
    let said = room.jot(&who, "Ideas", "An idea").unwrap().said;
    let doc = room.doc_of(&said["id"]);
    let idea = brainstorm::ideas_on(&room.body(&doc)).remove(0);
    let gone = Idea {
        heading: idea.heading.clone(),
        text: "Not there any more".into(),
    };
    for one in [&idea, &gone] {
        crate::held(&room.session)
            .commit(Op::IdeaFlag {
                id: doc.id,
                idea: one.clone(),
                d: Flag::new("Is this still so?"),
            })
            .unwrap();
    }

    let marks = room.read(&who, &doc)["ideasFlagged"].clone();
    assert_eq!(marks.as_array().unwrap().len(), 1);
    assert_eq!(marks[0]["text"], "An idea");
    assert_eq!(marks[0]["mark"]["said"], "Is this still so?");
    for none in ["via", "reason", "instead"] {
        assert_eq!(marks[0]["mark"].get(none), Some(&Value::Null), "{none}");
    }

    let lift = json!({"doc": doc.file, "heading": idea.heading, "text": idea.text});
    let denied = room.run(&diary_only(), Method::DocsUnflag, lift.clone());
    assert_eq!(denied.unwrap_err(), Refused::Missing);
    room.run(&who, Method::DocsUnflag, lift).unwrap();
    assert_eq!(room.read(&who, &doc)["ideasFlagged"], json!([]));
}

#[test]
fn a_later_page_gives_no_print_and_still_tells_the_marked_ideas() {
    let room = room();
    let who = official("ideas", Reach::Everything);
    let doc = ideas_sheet(&room, &who);
    let was = room.body(&doc);
    room.person_writes(&doc, &format!("{was}\n{}\n", "a".repeat(200_050)));
    let idea = brainstorm::ideas_on(&room.body(&doc)).remove(0);
    crate::held(&room.session)
        .commit(Op::IdeaFlag {
            id: doc.id,
            idea: idea.clone(),
            d: Flag::new("Is this still so?"),
        })
        .unwrap();
    let first = room.read(&who, &doc);
    let args = json!({"id": doc.file, "after": first["next"]});

    let second = {
        let now = crate::held(&room.session);
        let docs = now.paths.docs();
        crate::plugin_bridge::answer(&now.state, &docs, &who, Method::DocsGet, &args).unwrap()
    };

    assert_eq!(first["print"], Value::Null);
    assert_eq!(second["next"], Value::Null);
    assert_eq!(second["print"], Value::Null);
    assert_eq!(second["ideasFlagged"][0]["text"], json!(idea.text));
}

#[test]
fn an_update_by_the_internal_id_is_denied_and_leaves_the_body_alone() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    let print = room.print(&who, &doc);
    let args = json!({"id": doc.id.to_string(), "print": print, "text": "x"});

    let refused = room.run(&who, Method::DocsUpdate, args);

    assert_eq!(refused.unwrap_err(), Refused::Missing);
    assert_eq!(room.body(&doc), OLD);
}

#[test]
fn an_entry_answers_the_file_id_of_the_document_it_wrote() {
    let room = room();

    let written = room.jot(&scribe(), "Ideas", "An idea").unwrap();

    let now = crate::held(&room.session);
    let sheet = now.state.docs.values().next().unwrap();
    assert_eq!(written.said["id"], json!(sheet.file));
    assert_eq!(written.doc, sheet.file);
}

#[test]
fn a_compaction_the_person_has_not_judged_keeps_its_undo_from_a_plugins_write() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    let print = room.print(&who, &doc);
    crate::held(&room.session)
        .commit(Op::DocCompacted {
            id: doc.id,
            print: Some(print),
            before: None,
        })
        .unwrap();
    let was = room.body(&doc);

    for tried in [
        room.append(&who, &doc, "one more line"),
        room.rewrite(&who, &doc, "# Notes\n\nall new"),
    ] {
        assert_eq!(tried.unwrap_err(), Refused::Unfit);
    }
    assert_eq!(room.body(&doc), was);

    let args = json!({"id": doc.file, "text": "one more line"});
    let fault = room.fault(&who, Method::DocsAppend, args);
    assert_eq!(fault.reason.unwrap().code, "compactionUnjudged");
}

#[test]
fn the_persons_next_write_carries_no_signature_of_the_plugin() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    room.rewrite(&who, &doc, "# Notes\n\ntheirs").unwrap();
    let before = room.log().len();

    room.person_writes(&doc, "# Notes\n\nmine again");

    let log = room.log();
    assert!(log.len() > before);
    assert!(log[before..].iter().all(|event| event.via.is_none()));
    assert_eq!(noted_via(&room), None);
    assert_eq!(crate::held(&room.session).store.via(), None);
}

#[test]
fn a_panic_inside_as_plugin_does_not_leave_its_signature_on_the_next_write() {
    let room = room();
    let doc = room.doc(OLD);
    {
        let mut now = crate::held(&room.session);
        let broke = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            now.as_plugin(WRITER, |_| panic!("the plugin's write broke"))
        }));
        assert!(broke.is_err());
        assert_eq!(now.store.via(), None);
    }
    let before = room.log().len();

    room.person_writes(&doc, "# Notes\n\nafter the panic");

    assert!(room.log()[before..].iter().all(|event| event.via.is_none()));
    assert_eq!(noted_via(&room), None);
}

#[test]
fn as_plugin_gives_the_signature_back_to_whoever_had_it() {
    let room = room();
    let mut now = crate::held(&room.session);
    let first = now.as_plugin("one", |now| {
        let inside = now.store.via();
        let nested = now.as_plugin("two", |now| now.store.via());
        (inside, nested, now.store.via())
    });

    assert_eq!(
        first,
        (
            Some(through_plugin("one")),
            Some(through_plugin("two")),
            Some(through_plugin("one"))
        )
    );
    assert_eq!(now.store.via(), None);
}

#[test]
fn append_by_id_adds_to_the_end_of_the_document() {
    let room = room();
    let doc = room.doc(OLD);

    let said = room.append(&scribe(), &doc, "second").unwrap().said;

    assert_eq!(room.body(&doc), "# Notes\n\nold\n\nsecond\n");
    assert_eq!(said["print"], json!(room.print(&scribe(), &doc)));
}

#[test]
fn an_entry_of_the_diary_makes_the_book_and_the_page_and_adds_to_the_day() {
    let room = room();
    let who = official("diary", Reach::Everything);
    let who = Installed {
        granted: vec![grant("docs.write", Reach::Diary)],
        ..who
    };

    let first = room.diary(&who, "first thought").unwrap().said;
    let second = room.diary(&who, "second thought").unwrap().said;

    assert_eq!(first["id"], second["id"]);
    let text = room.text_of(&second);
    assert!(
        text.contains("first thought") && text.contains("second thought"),
        "{text}"
    );
    let now = crate::held(&room.session);
    assert_eq!(
        now.state.docs.len(),
        2,
        "one book and one page, never one per call"
    );
    let page = doc_named(&now.state, first["id"].as_str().unwrap()).unwrap();
    let book = &now.state.docs[&page.page_of.unwrap()];
    assert!(book.diary && book.page_of.is_none());
}

#[test]
fn an_entry_of_ideas_makes_the_sheet_with_the_title_and_adds_another_idea_to_it() {
    let room = room();
    let who = scribe();

    let first = room.jot(&who, "Brainstorm", "first idea").unwrap().said;
    let second = room.jot(&who, "Brainstorm", "second idea").unwrap().said;

    assert_eq!(first["id"], second["id"]);
    let text = room.text_of(&second);
    assert!(
        text.contains("first idea") && text.contains("second idea"),
        "{text}"
    );
    let now = crate::held(&room.session);
    assert_eq!(now.state.docs.len(), 1);
    let sheet = now.state.docs.values().next().unwrap();
    assert!(sheet.brainstorm);
    assert_eq!(sheet.title.as_deref(), Some("Brainstorm"));
}

#[test]
fn an_entry_of_ideas_without_a_title_is_invalid() {
    let room = room();

    let refused = room.run(
        &scribe(),
        Method::DocsAddEntry,
        json!({"kind": "ideas", "text": "an idea"}),
    );

    assert_eq!(refused.unwrap_err(), Refused::Invalid);
    assert_eq!(room.count(), 0);
}

#[test]
fn an_entry_of_a_type_that_is_neither_the_diary_nor_ideas_is_invalid() {
    let room = room();

    let refused = room.run(
        &scribe(),
        Method::DocsAddEntry,
        json!({"kind": "tasks", "text": "x"}),
    );

    assert_eq!(refused.unwrap_err(), Refused::Invalid);
}

#[test]
fn an_entry_with_a_permission_limited_to_a_folder_is_denied() {
    let room = room();
    let folder = room.folder("Mine", None);
    let who = within(folder);

    assert_eq!(
        room.jot(&who, "Brainstorm", "x").unwrap_err(),
        Refused::Missing
    );
    assert_eq!(room.diary(&who, "x").unwrap_err(), Refused::Missing);
    assert_eq!(room.count(), 0);
}

#[test]
fn the_diary_reach_gets_to_the_diary_and_to_nothing_else() {
    let room = room();
    let who = diary_only();
    let plain = room.doc(OLD);

    assert!(room.diary(&who, "dear diary").is_ok());
    assert_eq!(
        room.jot(&who, "Brainstorm", "x").unwrap_err(),
        Refused::Missing
    );
    assert_eq!(
        room.append(&who, &plain, "x").unwrap_err(),
        Refused::Missing
    );
    assert_eq!(
        room.create(&who, "# New", None).unwrap_err(),
        Refused::Missing
    );
    assert_eq!(room.body(&plain), OLD);
}

#[test]
fn a_class_the_person_keeps_to_its_own_or_hides_from_plugins_is_denied() {
    for kept in ["own", "hidden"] {
        let room = room();
        room.policy("ideas", json!({ "plugins": kept }));

        let refused = room.jot(&scribe(), "Brainstorm", "x");

        assert_eq!(refused.unwrap_err(), Refused::Missing, "ideas {kept}");
        assert_eq!(room.count(), 0);
    }
}

#[test]
fn the_diary_is_denied_to_a_broad_reach_and_open_to_the_diary_reach_while_kept_to_its_own() {
    let room = room();

    assert_eq!(room.diary(&scribe(), "x").unwrap_err(), Refused::Missing);
    assert!(room.diary(&diary_only(), "x").is_ok());
}

#[test]
fn a_plugin_granted_docs_write_on_the_diary_writes_in_it_and_reads_nothing_of_it() {
    let room = room();
    let who = asking(json!([
        {"id": "docs.write", "kind": "diary", "required": true, "why": "It writes the day."},
        {"id": "docs.read", "required": true, "why": "It reads the rest."},
    ]));

    let said = room.diary(&who, "dear diary").unwrap().said;

    assert!(room.text_of(&said).contains("dear diary"));
    let read = crate::plugin_bridge::call_until(
        &room.session,
        &who,
        Method::DocsGet,
        &json!({ "id": said["id"] }),
        &|| false,
    );
    assert_eq!(read.unwrap_err(), Refused::Missing);
}

#[test]
fn a_plugin_that_only_reads_the_diary_or_writes_elsewhere_adds_nothing_to_it() {
    let reads = json!({"id": "docs.private", "kind": "diary", "required": true, "why": "It reads the day."});
    let writes = json!({"id": "docs.write", "required": true, "why": "It writes the rest."});
    for (permissions, why) in [
        (json!([reads]), Refused::Denied),
        (json!([writes]), Refused::Missing),
        (json!([reads, writes]), Refused::Missing),
    ] {
        let room = room();

        let refused = room.diary(&asking(permissions.clone()), "dear diary");

        assert_eq!(refused.unwrap_err(), why, "{permissions}");
        assert_eq!(room.count(), 0);
    }
}

#[test]
fn a_diary_the_person_hides_from_plugins_is_denied_even_to_the_diary_reach() {
    let room = room();
    room.policy("diary", json!({ "plugins": "hidden" }));

    assert_eq!(
        room.diary(&diary_only(), "x").unwrap_err(),
        Refused::Missing
    );
    assert_eq!(room.count(), 0);
}

#[test]
fn a_locked_diary_book_is_told_locked() {
    let room = room();
    let who = diary_only();
    let said = room.diary(&who, "first").unwrap().said;
    let book = {
        let now = crate::held(&room.session);
        let page = doc_named(&now.state, said["id"].as_str().unwrap()).unwrap();
        page.page_of.unwrap()
    };
    room.lock(book);

    let args = json!({"kind": "diary", "text": "second"});
    let fault = room.fault(&who, Method::DocsAddEntry, args);

    assert_eq!(fault.why, Refused::Locked);
    assert!(
        fault.reason.is_some(),
        "an official shows Tisty's own words for it"
    );
    assert!(!room.text_of(&said).contains("second"));
}

#[test]
fn create_makes_a_loose_document_with_the_text() {
    let room = room();

    let said = room.create(&scribe(), "# Made\n\nhere", None).unwrap().said;

    assert_eq!(room.text_of(&said), "# Made\n\nhere\n");
    let now = crate::held(&room.session);
    let made = doc_named(&now.state, said["id"].as_str().unwrap()).unwrap();
    assert_eq!(made.folder, None);
}

#[test]
fn create_makes_a_document_in_a_folder_within_reach() {
    let room = room();
    let mine = room.folder("Mine", None);

    let said = room
        .create(&within(mine), "# Made", Some(mine))
        .unwrap()
        .said;

    let now = crate::held(&room.session);
    let made = doc_named(&now.state, said["id"].as_str().unwrap()).unwrap();
    assert_eq!(made.folder, Some(mine));
}

#[test]
fn create_outside_the_reach_or_in_a_folder_that_is_not_there_is_denied() {
    let room = room();
    let (mine, other) = (room.folder("Mine", None), room.folder("Other", None));

    assert_eq!(
        room.create(&within(mine), "x", Some(other)).unwrap_err(),
        Refused::Missing
    );
    assert_eq!(
        room.create(&within(mine), "x", None).unwrap_err(),
        Refused::Missing
    );
    assert_eq!(
        room.create(&scribe(), "x", Some(Ulid::generate()))
            .unwrap_err(),
        Refused::Missing
    );
    assert_eq!(room.count(), 0);
}

#[test]
fn create_in_agents_makes_a_common_document_and_refuses_an_assistants() {
    let room = room();
    let agents = room.folder("AGENTS", Some("robot"));

    let made = room
        .create(&scribe(), "# Common", Some(agents))
        .unwrap()
        .said;
    let refused = room.create(&scribe(), agents_card(), Some(agents));

    assert_eq!(room.text_of(&made), "# Common\n");
    assert_eq!(refused.unwrap_err(), Refused::Unfit);
    assert_eq!(room.count(), 1);
}

#[test]
fn create_with_a_mark_of_a_class_or_another_plugins_type_is_unfit() {
    let marks = [
        "---\ndiary: on\n---\n\nx\n",
        "---\nbrainstorm: on\n---\n\nx\n",
        "> [!IDEA] 2026-11-11 09:07 · pink\n> an idea\n",
        "---\nagent: rule\n---\n\nx\n",
        "---\nkind: other-plugin/note\n---\n\nx\n",
        "---\nkind: scribe/note\nkind: other-plugin/note\n---\n\nx\n",
    ];
    for text in marks {
        let room = room();

        assert_eq!(
            room.create(&scribe(), text, None).unwrap_err(),
            Refused::Unfit,
            "{text}"
        );
        assert_eq!(room.count(), 0, "{text}");
    }
}

#[test]
fn create_with_a_type_of_its_own_is_made() {
    let room = room();
    let text = "---\nkind: scribe/note\n---\n\nhello\n";

    let said = room.create(&scribe(), text, None).unwrap().said;

    assert_eq!(room.text_of(&said), text);
}

#[test]
fn a_document_made_by_a_plugin_carries_neither_the_persons_name_nor_their_approval() {
    let room = room();
    room.sign_as("Ana");
    let before = room.log().len();

    room.create(&scribe(), "# Made", None).unwrap();

    let log = room.log();
    let added = log[before..]
        .iter()
        .find_map(|one| match &one.op {
            Op::DocAdd { d, .. } => Some(d.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(added.by, None);
    assert!(
        added
            .said
            .is_none_or(|said| said.by.is_none() && !said.agreed)
    );
}

#[test]
fn an_official_writing_in_a_type_tisty_declares_is_not_told_whichever_it_is() {
    let diary = diary_only();
    let ideas_for = |id: &str| official(id, Reach::Everything);
    let cases: [(Installed, &str, bool); 7] = [
        (official("diary", Reach::Diary), "diary", false),
        (ideas_for("ideas"), "ideas", false),
        (official("ideas", Reach::Diary), "diary", false),
        (ideas_for("diary"), "ideas", false),
        (ideas_for("diary"), "plain", true),
        (diary, "diary", true),
        (scribe(), "ideas", true),
    ];
    for (who, into, told) in cases {
        let room = room();
        let wrote = match into {
            "diary" => room.diary(&who, "words"),
            "ideas" => room.jot(&who, "Brainstorm", "words"),
            _ => room.append(&who, &room.doc(OLD), "words"),
        };

        assert_eq!(wrote.unwrap().told, told, "{} into {into}", who.id);
    }
}

#[test]
fn a_community_plugin_that_borrows_an_official_name_is_told() {
    let room = room();
    let who = Installed {
        id: "diary".into(),
        ..diary_only()
    };

    assert!(room.diary(&who, "words").unwrap().told);
}

#[test]
fn a_rewrite_and_a_create_are_always_told() {
    let room = room();
    let who = official("diary", Reach::Everything);
    let doc = room.doc(OLD);

    assert!(room.rewrite(&who, &doc, "# Notes\n\nnew").unwrap().told);
    assert!(room.create(&who, "# Made", None).unwrap().told);
}

#[test]
fn a_page_names_the_document_it_hangs_from_in_a_list_and_on_its_own() {
    let room = room();
    let mut who = official("diary", Reach::Diary);
    who.granted.push(reads_the_diary());
    who.declared.push(reads_the_diary());
    let page = room.diary(&who, "A thing").unwrap().said["id"].clone();
    let never = || false;
    let ask = |method, args: Value| {
        crate::plugin_bridge::call_until(&room.session, &who, method, &args, &never).unwrap()
    };

    let all = ask(Method::DocsList, json!({}));
    let one_of = |id: &Value| {
        let mut all = all["items"].as_array().unwrap().iter();
        all.find(|one| one["id"] == *id).unwrap()
    };
    let book = one_of(&page)["pageOf"].clone();
    assert!(book.is_string());
    assert_eq!(one_of(&book)["pageOf"], Value::Null);
    assert_eq!(ask(Method::DocsGet, json!({ "id": page }))["pageOf"], book);
}

#[test]
fn an_entry_of_a_type_tisty_does_not_declare_is_invalid() {
    let room = room();
    let who = official("diary", Reach::Everything);

    for kind in ["doc", "calendar", "scribe/note", ""] {
        let args = json!({"kind": kind, "title": "T", "text": "x"});

        let refused = room.run(&who, Method::DocsAddEntry, args).unwrap_err();

        assert_eq!(refused, Refused::Invalid, "{kind:?}");
    }
    assert_eq!(room.count(), 0);
}

#[test]
fn a_plugin_that_is_not_official_is_announced_even_in_the_diary() {
    let room = room();

    let written = room.diary(&diary_only(), "a thought").unwrap();

    assert!(written.told);
}

fn ideas_sheet(room: &Room, who: &Installed) -> Doc {
    let said = room.jot(who, "Ideas", "An idea").unwrap().said;
    room.doc_of(&said["id"])
}

fn typed_on(room: &Room, who: &Installed, doc: &Doc) -> usize {
    let data = room.paths().data().to_path_buf();
    let before = history::versions(&data, &doc.file).len();
    for word in [
        "An i",
        "An id",
        "An ide",
        "An idea t",
        "An idea to",
        "An idea to keep",
    ] {
        let body = room.body(doc);
        let was = brainstorm::ideas_on(&body)[0].text.clone();
        let told = room.rewrite(who, doc, &body.replace(&was, word)).unwrap();
        assert_eq!(told.told, !who.is_official());
    }
    history::versions(&data, &doc.file).len() - before
}

#[test]
fn what_an_official_writes_on_the_sheet_of_ideas_is_the_persons_own_and_kept_as_one_sitting() {
    let room = room();
    room.sign_as("Ana");
    let who = official("ideas", Reach::Everything);
    let doc = ideas_sheet(&room, &who);
    let before = room.log().len();

    let versions = typed_on(&room, &who, &doc);

    assert_eq!(versions, 0);
    assert!(room.log()[before..].iter().all(|one| one.via.is_none()));
    assert_eq!(noted_via(&room), None);
    let now = crate::held(&room.session);
    assert_eq!(now.state.docs[&doc.id].edited_by.as_deref(), Some("Ana"));
}

#[test]
fn an_official_that_does_not_show_ideas_writes_there_as_itself_and_is_told() {
    let room = room();
    room.sign_as("Ana");
    let doc = ideas_sheet(&room, &official("ideas", Reach::Everything));
    let blind = plugin(
        "brainsty",
        Provenance::ReviewedToChangeTisty,
        Reach::Everything,
        &[],
    );
    let body = room.body(&doc);
    let was = brainstorm::ideas_on(&body)[0].text.clone();

    let told = room.rewrite(&blind, &doc, &body.replace(&was, "Another"));

    assert!(told.unwrap().told);
    assert_eq!(noted_via(&room), Some("plugin:brainsty".to_owned()));
}

#[test]
fn what_a_community_plugin_writes_there_is_its_own_and_keeps_only_the_persons_words_and_one_step_back()
 {
    let room = room();
    let who = scribe();
    let doc = ideas_sheet(&room, &official("ideas", Reach::Everything));
    let before = room.log().len();

    let versions = typed_on(&room, &who, &doc);

    assert_eq!(versions, 2);
    let via = Some(through_plugin(WRITER));
    assert!(room.log()[before..].iter().all(|one| one.via == via));
}

#[test]
fn a_month_of_the_diary_only_takes_entries_even_from_the_official() {
    let room = room();
    let who = {
        let mut one = official("diary", Reach::Diary);
        one.granted.push(reads_the_diary());
        one
    };
    let said = room.diary(&who, "words").unwrap().said;
    let page = room.doc_of(&said["id"]);
    let was = room.body(&page);

    let whole = room.rewrite(&who, &page, "# December").unwrap_err();
    let more = room.append(&who, &page, "loose words").unwrap_err();

    assert_eq!((whole, more), (Refused::Unfit, Refused::Unfit));
    assert_eq!(room.body(&page), was);
}

#[test]
fn a_write_that_only_changes_the_line_endings_answers_with_the_print_the_disk_has() {
    let room = room();
    let who = official("ideas", Reach::Everything);
    let doc = ideas_sheet(&room, &who);
    let lines = room.body(&doc);
    let at = room.paths().docs().join(format!("{}.md", doc.file));
    std::fs::write(&at, lines.replace('\n', "\r\n")).unwrap();

    let said = room.rewrite(&who, &doc, &lines).unwrap().said;

    assert_eq!(said["print"], json!(room.print(&who, &doc)));
}

#[test]
fn a_reach_over_agents_makes_and_writes_there_and_nowhere_else() {
    let room = room();
    let agents = room.folder("AGENTS", Some("robot"));
    let other = room.folder("Work", None);
    let who = plugin(
        WRITER,
        Provenance::Listed,
        Reach::Root(tisty_plugin::manifest::Root::Agents),
        &[],
    );

    let made = room.create(&who, "# Plan", Some(agents)).unwrap().said;
    let more = json!({"id": made["id"], "text": "and more"});
    assert!(room.run(&who, Method::DocsAppend, more).is_ok());

    for folder in [Some(other), None] {
        let refused = room.create(&who, "# Plan", folder).unwrap_err();
        assert_eq!(refused, Refused::Missing);
    }
    let loose = room.doc(OLD);
    let more = json!({"id": loose.file, "text": "and more"});
    assert_eq!(
        room.run(&who, Method::DocsAppend, more).unwrap_err(),
        Refused::Missing
    );
}

#[test]
fn a_folder_put_away_is_missing_out_of_reach_as_one_that_is_not_there() {
    let room = room();
    let mine = room.folder("Mine", None);
    let theirs = room.folder("Theirs", None);
    crate::held(&room.session)
        .commit(Op::FolderArchive { id: theirs })
        .unwrap();
    let who = within(mine);

    for folder in [theirs, Ulid::generate()] {
        let refused = room.create(&who, "# Plan", Some(folder)).unwrap_err();
        assert_eq!(refused, Refused::Missing);
    }
    assert_eq!(room.count(), 0);
}
