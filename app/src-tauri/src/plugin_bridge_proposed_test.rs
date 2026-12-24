use super::*;
use crate::housed::Housed;
use crate::making_links::link;
use crate::plugin_bridge::lacks::testing::{Shut, in_tisty};
use serde_json::json;
use tisty_core::event::DocAdd;
use tisty_core::{Op, Paths};
use tisty_platform::{Current, Facts};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::targets::Case;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

pub(super) const SKILLS: &str = "{home}/.claude/skills/**";
pub(super) const A: &str = "{home}/.claude/skills/a.md";
pub(super) const B: &str = "{home}/.claude/skills/b.md";

pub(super) struct Room {
    pub(super) session: Housed<Mutex<crate::Session>>,
    pub(super) home: tempfile::TempDir,
}

pub(super) struct Doc {
    pub(super) id: String,
    pub(super) file: String,
}

pub(super) fn room() -> Room {
    let session = Housed::new(|at| {
        let paths = Paths::new(at.join("data"), at.join("config"));
        std::fs::create_dir_all(paths.docs()).unwrap();
        Mutex::new(crate::Session::at(paths).unwrap())
    });
    Room {
        session,
        home: tempfile::tempdir().unwrap(),
    }
}

pub(super) fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach: Reach::Everything,
        within: None,
    }
}

// Each test names its own plugin: the waiting proposals and the books are shared.
pub(super) fn plugin(id: &str) -> Installed {
    let granted = vec![grant("linked.write"), grant("docs.read")];
    Installed {
        id: id.to_owned(),
        name: id.to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: vec![SKILLS.to_owned()],
        stated: tisty_plugin::runs::Stated::default(),
    }
}

impl Room {
    pub(super) fn doc(&self, body: &str) -> Doc {
        let mut now = self.session.lock().unwrap();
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
            folder: None,
            page_of: None,
            task_of: None,
            edited: None,
        };
        now.commit(Op::DocAdd { id, d }).unwrap();
        Doc {
            id: id.to_string(),
            file: made.id,
        }
    }

    pub(super) fn rewrite(&self, doc: &Doc, body: &str) {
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

    pub(super) fn at(&self, rest: &str) -> PathBuf {
        self.home.path().join(".claude").join("skills").join(rest)
    }

    pub(super) fn put(&self, rest: &str, bytes: &[u8]) -> PathBuf {
        let at = self.at(rest);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, bytes).unwrap();
        at
    }

    pub(super) fn bases<'a>(&'a self, env: &'a dyn Fn(&str) -> Option<PathBuf>) -> Bases<'a> {
        Bases {
            home: Some(self.home.path()),
            wsl: &[],
            env,
            own: &in_tisty,
            case: match Current::NAMES_FOLD_CASE {
                true => Case::Folded,
                false => Case::Kept,
            },
        }
    }

    pub(super) fn look(&self, who: &Installed, args: &Value) -> Result<Looked, Refused> {
        self.seen(who, asked(args)?)
    }

    pub(super) fn resolve(&self, who: &Installed, args: &Value) -> Result<Looked, Refused> {
        self.seen(who, resolving(args)?)
    }

    fn seen(&self, who: &Installed, ask: Asked) -> Result<Looked, Refused> {
        let words = Words::of(&self.session, who);
        let env = |_: &str| None;
        let bases = self.bases(&env);
        look_in(&words, ask, &bases)
    }

    pub(super) fn write(&self, who: &Installed, ticket: &str) -> Result<bool, Refused> {
        let words = Words::of(&self.session, who);
        let env = |_: &str| None;
        let bases = self.bases(&env);
        write_in(&words, ticket, &bases)
    }

    pub(super) fn folder(&self, who: &Installed) -> PathBuf {
        let private = crate::held(&self.session).paths.private();
        led::folder(&private, &who.id)
    }

    pub(super) fn book(&self, who: &Installed) -> Book {
        Book::open(&self.folder(who), &tisty_core::machine::here().unwrap())
    }
}

pub(super) fn writes(doc: &Doc, path: &str) -> Value {
    json!({"path": path, "do": "write", "doc": doc.file})
}

pub(super) fn removes(path: &str) -> Value {
    json!({"path": path, "do": "delete"})
}

pub(super) fn ticket(looked: Result<Looked, Refused>) -> String {
    match looked {
        Ok(Looked::Ask { ticket, .. }) => ticket,
        other => panic!("not asked: {other:?}"),
    }
}

pub(super) fn asking(looked: Result<Looked, Refused>) -> (Vec<Line>, &'static str, bool, String) {
    match looked {
        Ok(Looked::Ask {
            lines,
            does,
            only_endings,
            print,
            ..
        }) => (lines, does, only_endings, print),
        other => panic!("not asked: {other:?}"),
    }
}

#[test]
fn a_proposal_names_a_path_and_says_to_write_a_document_or_to_delete() {
    let doc = json!({"path": A, "do": "write", "doc": "d1"});
    let gone = json!({"path": A, "do": "delete"});

    assert_eq!(
        asked(&doc),
        Ok(Asked {
            path: A.to_owned(),
            wish: Wish::Write { doc: "d1".into() }
        })
    );
    assert_eq!(asked(&gone).unwrap().wish, Wish::Remove);
}

#[test]
fn a_proposal_with_a_missing_an_extra_or_a_mistyped_field_is_invalid() {
    for args in [
        json!({}),
        json!(null),
        json!("a.md"),
        json!({"do": "write", "doc": "d1"}),
        json!({"do": "delete"}),
        json!({"path": A}),
        json!({"path": A, "doc": "d1"}),
        json!({"path": A, "do": "write"}),
        json!({"path": A, "do": "write", "doc": null}),
        json!({"path": A, "do": "delete", "doc": "d1"}),
        json!({"path": A, "do": "remove"}),
        json!({"path": A, "do": 3}),
        json!({"path": 3, "do": "write", "doc": "d1"}),
        json!({"path": A, "do": "write", "doc": 3}),
        json!({"path": A, "do": "write", "doc": ["d1"]}),
        json!({"path": A, "remove": true}),
        json!({"path": A, "do": "delete", "remove": true}),
        json!({"path": A, "do": "delete", "copy": 1}),
        json!({"path": A, "do": "write", "doc": "d1", "keep": "file"}),
        json!({"path": A, "do": "write", "doc": "d1", "extra": null}),
    ] {
        assert_eq!(asked(&args), Err(Refused::Invalid), "{args}");
    }
}

#[test]
fn without_the_permission_to_write_it_is_denied() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let mut who = plugin("p-no-write");
    who.granted.retain(|one| one.id != "linked.write");

    assert_eq!(
        room.look(&who, &writes(&doc, A)),
        Err(lacking("linked.write", tisty_plugin::calls::Ask::Settings))
    );
    assert_eq!(
        room.look(&who, &removes(A)),
        Err(lacking("linked.write", tisty_plugin::calls::Ask::Settings))
    );
}

#[test]
fn a_permission_the_trust_of_the_plugin_does_not_allow_is_denied() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let mut who = plugin("p-listed");
    who.provenance = Provenance::Listed;

    assert_eq!(
        room.look(&who, &writes(&doc, A)),
        Err(lacking("linked.write", tisty_plugin::calls::Ask::Never))
    );
}

#[test]
fn a_plugin_never_writes_its_own_record_nor_anything_of_tisty_however_wide_its_approval() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let mut who = plugin("p-climbing");
    who.linked = vec!["{home}/.tisty/config/**".to_owned()];
    let record = "private/plugins/addon-records/p-climbing.json";
    let at = record
        .split('/')
        .fold(room.home.path().join(".tisty/config"), |at, one| {
            at.join(one)
        });
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, b"{}").unwrap();
    let path = format!("{{home}}/.tisty/config/{record}");

    for asked in [writes(&doc, &path), removes(&path)] {
        assert_eq!(room.look(&who, &asked), Err(Refused::Unapproved));
    }
    assert_eq!(std::fs::read(&at).unwrap(), b"{}");
}

#[test]
fn a_path_the_person_did_not_approve_is_unapproved() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-unapproved");

    assert_eq!(
        room.look(&who, &writes(&doc, "{home}/.claude/agents/a.md")),
        Err(Refused::Unapproved)
    );
    assert_eq!(
        room.look(&who, &removes("{home}/.claude/agents/a.md")),
        Err(Refused::Unapproved)
    );
}

#[test]
fn a_path_that_is_not_a_file_in_the_base_is_invalid() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-spelling");

    for path in ["", "a.md", "{home}/.claude/skills/*.md", "/etc/passwd"] {
        assert_eq!(
            room.look(&who, &writes(&doc, path)),
            Err(Refused::Invalid),
            "{path}"
        );
    }
}

#[test]
fn a_link_on_the_way_is_unfit_and_nothing_is_written() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-door");
    let outside = tempfile::tempdir().unwrap();
    if !link(outside.path(), &room.at("door")) {
        return;
    }

    assert_eq!(
        room.look(&who, &writes(&doc, "{home}/.claude/skills/door/a.md")),
        Err(Refused::Unfit)
    );
    assert!(!outside.path().join("a.md").exists());
}

#[test]
fn a_link_to_a_place_of_tisty_not_there_yet_is_unfit_on_the_way_and_as_the_file() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-door-to-nowhere");
    let missing = room.home.path().join(".tisty").join("later");
    std::fs::create_dir_all(&missing).unwrap();
    if !link(&missing, &room.at("door")) || !link(&missing, &room.at("door.md")) {
        return;
    }
    std::fs::remove_dir(&missing).unwrap();

    for path in [
        "{home}/.claude/skills/door/a.md",
        "{home}/.claude/skills/door.md",
    ] {
        assert_eq!(
            room.look(&who, &writes(&doc, path)),
            Err(Refused::Unfit),
            "{path}"
        );
    }
    assert!(!missing.exists());
}

#[test]
fn a_link_put_on_the_way_after_the_look_is_unfit_at_the_write() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-door-later");
    let outside = tempfile::tempdir().unwrap();
    let looked = room.look(&who, &writes(&doc, "{home}/.claude/skills/door/a.md"));
    let ticket = ticket(looked);
    if !link(outside.path(), &room.at("door")) {
        return;
    }

    assert_eq!(room.write(&who, &ticket), Err(Refused::Unfit));
    assert!(!outside.path().join("a.md").exists());
}

#[test]
fn a_document_the_plugin_does_not_reach_is_denied() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let mut who = plugin("p-no-docs");
    who.granted.retain(|one| one.id != "docs.read");

    assert_eq!(room.look(&who, &writes(&doc, A)), Err(Refused::Missing));
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_document_that_does_not_exist_is_denied() {
    let room = room();
    let who = plugin("p-no-such-doc");

    let args = json!({"path": A, "do": "write", "doc": Ulid::generate().to_string()});

    assert_eq!(room.look(&who, &args), Err(Refused::Missing));
    let args = json!({"path": A, "do": "write", "doc": "not-a-doc"});
    assert_eq!(room.look(&who, &args), Err(Refused::Missing));
    let kept = room.doc("# Voice\n\nhello");
    let args = json!({"path": A, "do": "write", "doc": kept.id});
    assert_eq!(room.look(&who, &args), Err(Refused::Missing));
}

#[test]
fn a_new_file_is_made_with_the_body_and_one_trailing_newline_and_noted_in_the_book() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-makes");

    let (lines, does, endings, _) = asking(room.look(&who, &writes(&doc, A)));

    assert_eq!(does, "makes");
    assert!(!endings);
    assert!(lines.iter().any(|one| one.text == "hello"));
    assert!(!room.at("a.md").exists());
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();
    assert_eq!(
        std::fs::read(room.at("a.md")).unwrap(),
        b"# Voice\n\nhello\n"
    );
    let book = room.book(&who);
    assert!(book.doc(&room.at("a.md")).is_some());
    assert_eq!(book.doc(&room.at("a.md")), Some(doc.file.as_str()));
}

#[test]
fn a_body_already_ending_in_a_newline_gets_no_second_one() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello\n");
    let who = plugin("p-one-newline");

    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();

    assert_eq!(
        std::fs::read(room.at("a.md")).unwrap(),
        b"# Voice\n\nhello\n"
    );
}

#[test]
fn the_look_names_the_document_it_comes_from_and_where_the_file_goes() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-names");
    room.rewrite(&doc, "# Voice\n\nhello!");

    let looked = room.look(&who, &writes(&doc, A)).unwrap();

    let Looked::Ask { at, title, .. } = looked else {
        panic!("not asked");
    };
    assert_eq!(Path::new(&at), room.at("a.md"));
    assert_eq!(title.as_deref(), Some("Voice"));
}

#[test]
fn a_change_of_an_existing_file_keeps_a_copy_of_the_old_bytes() {
    let room = room();
    let doc = room.doc("# Voice\n\nnew words");
    let who = plugin("p-changes");
    let at = room.put("a.md", b"old words\n");

    let (lines, does, _, _) = asking(room.look(&who, &writes(&doc, A)));

    assert_eq!(does, "changes");
    assert!(lines.iter().any(|one| one.text == "old words"));
    assert!(lines.iter().any(|one| one.text == "new words"));
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();
    assert_eq!(std::fs::read(&at).unwrap(), b"# Voice\n\nnew words\n");
    let folder = room.folder(&who);
    let copies = files::kept(&folder, &at);
    assert_eq!(copies.len(), 1);
    assert_eq!(
        files::read_kept(&folder, &at, copies[0].n).unwrap(),
        b"old words\n"
    );
}

#[test]
fn the_same_bytes_not_in_the_book_are_asked_for_and_only_noted() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-adopts");
    let at = room.put("a.md", b"# Voice\n\nhello\n");

    let looked = room.look(&who, &writes(&doc, A));
    let (_, does, only_endings, _) = asking(looked.clone());
    assert_eq!((does, only_endings), ("adopts", false));
    assert_eq!(room.book(&who).doc(&at), None);

    room.write(&who, &ticket(looked)).unwrap();
    assert_eq!(room.book(&who).doc(&at), Some(doc.file.as_str()));
    assert_eq!(std::fs::read(&at).unwrap(), b"# Voice\n\nhello\n");
    assert!(files::kept(&room.folder(&who), &at).is_empty());
    assert_eq!(room.look(&who, &writes(&doc, A)), Ok(Looked::Settled));
}

#[test]
fn a_folder_the_system_keeps_from_tisty_is_told_and_a_file_it_keeps_is_not() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-barred");
    let alone = room.put("a.md", b"x");
    let inside = room.put("shut/b.md", b"x");
    let _shut = [Shut::at(&alone), Shut::at(inside.parent().unwrap())];

    assert_eq!(
        room.look(&who, &writes(&doc, "{home}/.claude/skills/a.md")),
        Err(Refused::Unfit)
    );
    let barred = room.look(&who, &writes(&doc, "{home}/.claude/skills/shut/b.md"));
    assert!(matches!(barred, Err(Refused::Lacks(lacks)) if lacks.why() == Refused::Barred));
}

#[test]
fn whatever_is_wrong_with_the_file_there_is_told_in_one_word() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-hushed");
    room.put("a.md", &vec![b'x'; 2 * 1024 * 1024]);
    room.put("b.md/inside.md", b"x");
    room.put("c.md", "line\n".repeat(2_100).as_bytes());

    for name in ["a.md", "b.md", "c.md"] {
        let path = format!("{{home}}/.claude/skills/{name}");
        assert_eq!(
            room.look(&who, &writes(&doc, &path)),
            Err(Refused::Unfit),
            "{name}"
        );
        assert_eq!(
            room.look(&who, &removes(&path)),
            Err(Refused::Unfit),
            "{name}"
        );
    }
    assert_eq!(
        room.look(&who, &removes(A.replace("a.md", "none.md").as_str())),
        Err(Refused::Unfit)
    );
}

#[test]
fn line_endings_that_change_beside_the_words_are_told() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello there");
    let who = plugin("p-endings-too");
    let told = |bytes: &[u8]| {
        room.put("a.md", bytes);
        match room.look(&who, &writes(&doc, A)) {
            Ok(Looked::Ask {
                only_endings,
                endings,
                ..
            }) => (only_endings, endings),
            other => panic!("not asked: {other:?}"),
        }
    };

    assert_eq!(told(b"# Voice\r\n\r\nhello\r\n"), (false, true));
    assert_eq!(told(b"# Voice\n\nhello\n"), (false, false));
    assert_eq!(told(b"# Voice\r\n\r\nhello there\r\n"), (true, true));
}

#[test]
fn the_mark_that_spells_hidden_text_is_spelled_itself() {
    assert_eq!(
        plain_to_see("⟨U+200B⟩".as_bytes()),
        "⟨U+27E8⟩U+200B⟩".as_bytes()
    );
    assert_eq!(plain_to_see("\u{200b}".as_bytes()), "⟨U+200B⟩".as_bytes());
}

#[test]
fn the_same_bytes_already_in_the_book_are_noted_again() {
    let room = room();
    let first = room.doc("# Voice\n\nhello");
    let second = room.doc("# Voice\n\nhello");
    let who = plugin("p-settled-again");
    let looked = room.look(&who, &writes(&first, A));
    room.write(&who, &ticket(looked)).unwrap();

    assert_eq!(room.look(&who, &writes(&second, A)), Ok(Looked::Settled));

    assert_eq!(
        room.book(&who).doc(&room.at("a.md")),
        Some(second.file.as_str())
    );
}

#[test]
fn settling_a_removal_of_a_file_already_gone_forgets_it() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-settled-gone");
    let at = room.at("a.md");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();
    std::fs::remove_file(&at).unwrap();

    assert_eq!(room.look(&who, &removes(A)), Ok(Looked::Settled));

    assert!(room.book(&who).doc(&at).is_none());
}

#[test]
fn a_file_changed_between_the_look_and_the_write_is_changed_and_left_intact() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-file-moved");
    let at = room.put("a.md", b"as it was\n");
    let looked = room.look(&who, &writes(&doc, A));
    let waiting = ticket(looked);
    std::fs::write(&at, b"edited meanwhile\n").unwrap();

    assert_eq!(room.write(&who, &waiting), Err(Refused::Changed));

    assert_eq!(std::fs::read(&at).unwrap(), b"edited meanwhile\n");
    assert!(files::kept(&room.folder(&who), &at).is_empty());
}

#[test]
fn a_file_made_between_the_look_and_the_write_is_changed_and_left_intact() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-file-appeared");
    let looked = room.look(&who, &writes(&doc, A));
    let waiting = ticket(looked);
    let at = room.put("a.md", b"someone else's\n");

    assert_eq!(room.write(&who, &waiting), Err(Refused::Changed));

    assert_eq!(std::fs::read(&at).unwrap(), b"someone else's\n");
}

#[test]
fn a_document_changed_between_the_look_and_the_write_is_changed_and_left_intact() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-doc-moved");
    let at = room.put("a.md", b"as it was\n");
    let looked = room.look(&who, &writes(&doc, A));
    let waiting = ticket(looked);
    room.rewrite(&doc, "# Voice\n\nsomething else");

    assert_eq!(room.write(&who, &waiting), Err(Refused::Changed));

    assert_eq!(std::fs::read(&at).unwrap(), b"as it was\n");
}

#[test]
fn a_ticket_nobody_gave_is_missing() {
    let room = room();
    let who = plugin("p-unknown-ticket");

    assert_eq!(
        room.write(&who, "01ARZ3NDEKTSV4RRFFQ69G5FAV"),
        Err(Refused::Missing)
    );
}

#[test]
fn a_wrong_ticket_writes_nothing() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-wrong-ticket");
    room.look(&who, &writes(&doc, A)).unwrap();

    assert_eq!(room.write(&who, "not-the-one"), Err(Refused::Missing));

    assert!(!room.at("a.md").exists());
}

#[test]
fn a_ticket_works_once() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-twice");
    let looked = room.look(&who, &writes(&doc, A));
    let waiting = ticket(looked);

    assert_eq!(room.write(&who, &waiting), Ok(false));
    std::fs::remove_file(room.at("a.md")).unwrap();

    assert_eq!(room.write(&who, &waiting), Err(Refused::Missing));
    assert!(!room.at("a.md").exists());
}

#[test]
fn the_ticket_of_another_plugin_is_missing_and_does_not_undo_the_one_waiting() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let mine = plugin("p-mine");
    let other = plugin("p-other");
    let looked = room.look(&mine, &writes(&doc, A));
    let waiting = ticket(looked);

    assert_eq!(room.write(&other, &waiting), Err(Refused::Missing));
    assert!(!room.at("a.md").exists());

    assert_eq!(room.write(&mine, &waiting), Ok(false));
    assert!(room.at("a.md").exists());
}

#[test]
fn a_newer_proposal_of_the_same_plugin_replaces_the_older() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-newer");
    let older = ticket(room.look(&who, &writes(&doc, A)));
    let newer = ticket(room.look(&who, &writes(&doc, B)));

    assert_eq!(room.write(&who, &older), Err(Refused::Missing));
    assert!(!room.at("a.md").exists());

    let newer_again = ticket(room.look(&who, &writes(&doc, B)));
    assert_ne!(newer, newer_again);
    assert_eq!(room.write(&who, &newer_again), Ok(false));
    assert!(room.at("b.md").exists());
    assert!(!room.at("a.md").exists());
}

#[test]
fn two_plugins_wait_each_with_its_own_proposal() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let one = plugin("p-wait-one");
    let two = plugin("p-wait-two");
    let first = ticket(room.look(&one, &writes(&doc, A)));
    let second = ticket(room.look(&two, &writes(&doc, B)));

    assert_eq!(room.write(&one, &first), Ok(false));
    assert_eq!(room.write(&two, &second), Ok(false));
    assert!(room.at("a.md").exists());
    assert!(room.at("b.md").exists());
}

#[test]
fn a_file_the_plugin_never_wrote_is_unfit_to_remove() {
    let room = room();
    let who = plugin("p-not-mine");
    let at = room.put("a.md", b"the person's own\n");

    assert_eq!(room.look(&who, &removes(A)), Err(Refused::Unfit));
    assert_eq!(room.look(&who, &removes(B)), Err(Refused::Unfit));

    assert_eq!(std::fs::read(&at).unwrap(), b"the person's own\n");
}

#[test]
fn a_file_the_plugin_wrote_is_removed_with_a_copy_kept_and_dropped_from_the_book() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-removes");
    let at = room.at("a.md");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();

    let (lines, does, _, _) = asking(room.look(&who, &removes(A)));

    assert_eq!(does, "removes");
    assert!(lines.iter().any(|one| one.text == "hello"));
    assert!(at.exists());
    let looked = room.look(&who, &removes(A));
    room.write(&who, &ticket(looked)).unwrap();
    assert!(!at.exists());
    let folder = room.folder(&who);
    let copies = files::kept(&folder, &at);
    assert_eq!(copies.len(), 1);
    assert_eq!(
        files::read_kept(&folder, &at, copies[0].n).unwrap(),
        b"# Voice\n\nhello\n"
    );
    assert!(room.book(&who).doc(&at).is_none());
}

#[test]
fn a_removal_has_no_document_to_name() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-removes-title");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();

    let Ok(Looked::Ask { title, .. }) = room.look(&who, &removes(A)) else {
        panic!("not asked");
    };

    assert_eq!(title, None);
}

#[test]
fn a_file_changed_after_the_look_of_a_removal_is_changed_and_stays() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-removes-moved");
    let at = room.at("a.md");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();
    let waiting = ticket(room.look(&who, &removes(A)));
    std::fs::write(&at, b"edited meanwhile\n").unwrap();

    assert_eq!(room.write(&who, &waiting), Err(Refused::Changed));

    assert_eq!(std::fs::read(&at).unwrap(), b"edited meanwhile\n");
    assert!(room.book(&who).doc(&at).is_some());
}

#[test]
fn an_approval_withdrawn_between_the_look_and_the_write_is_unapproved_and_writes_nothing() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-withdrawn");
    let waiting = ticket(room.look(&who, &writes(&doc, A)));
    let mut withdrawn = who.clone();
    withdrawn.linked.clear();

    assert_eq!(room.write(&withdrawn, &waiting), Err(Refused::Unapproved));
    assert_eq!(room.write(&who, &waiting), Err(Refused::Missing));

    assert!(!room.at("a.md").exists());
}

#[test]
fn a_permission_withdrawn_between_the_look_and_the_write_is_denied() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-revoked");
    let waiting = ticket(room.look(&who, &writes(&doc, A)));
    let mut revoked = who.clone();
    revoked.granted.retain(|one| one.id != "linked.write");

    assert_eq!(
        room.write(&revoked, &waiting),
        Err(lacking("linked.write", tisty_plugin::calls::Ask::Settings))
    );
    assert_eq!(room.write(&who, &waiting), Err(Refused::Missing));

    assert!(!room.at("a.md").exists());
}

#[test]
fn a_blank_document_is_unfit() {
    let room = room();
    let who = plugin("p-blank");

    for body in ["   \n\n", "\n", " \t "] {
        let doc = room.doc(body);
        assert_eq!(
            room.look(&who, &writes(&doc, A)),
            Err(Refused::Unfit),
            "{body:?}"
        );
    }
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_document_with_a_secret_is_denied() {
    let room = room();
    let doc = room.doc("# Keys\n\n-----BEGIN PRIVATE KEY-----\nMIIEow\n");
    let who = plugin("p-secret");

    assert_eq!(
        room.look(&who, &writes(&doc, A)),
        Err(Refused::For(tisty_plugin::calls::Cause::Secret))
    );
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_document_that_says_agent_is_unfit_for_a_path_that_is_not_its_own() {
    let room = room();
    let doc = room.doc("---\nagent: rule\nname: voice\n---\n\nSpeak softly.\n");
    let who = plugin("p-agent");

    assert_eq!(room.look(&who, &writes(&doc, A)), Err(Refused::Unfit));
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_document_that_says_agent_in_any_case_is_unfit_too() {
    let room = room();
    let doc = room.doc("---\nAgent: rule\n---\n\nSpeak softly.\n");
    let who = plugin("p-agent-case");

    assert_eq!(room.look(&who, &writes(&doc, A)), Err(Refused::Unfit));
}

#[test]
fn hidden_characters_come_out_spelled_in_the_lines() {
    let room = room();
    let doc = room.doc("# Voice\n\nhe\u{200b}llo \u{202e}dlrow");
    let who = plugin("p-hidden");

    let (lines, _, _, _) = asking(room.look(&who, &writes(&doc, A)));

    let said: String = lines.iter().map(|one| one.text.as_str()).collect();
    assert!(said.contains("he⟨U+200B⟩llo ⟨U+202E⟩dlrow"), "{said}");
    assert!(!said.contains('\u{200b}'));
    assert!(!said.contains('\u{202e}'));
}

#[test]
fn hidden_characters_already_in_the_file_are_spelled_too() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-hidden-file");
    room.put("a.md", "# Voice\n\nhe\u{feff}llo\n".as_bytes());

    let (lines, does, _, _) = asking(room.look(&who, &writes(&doc, A)));

    assert_eq!(does, "changes");
    assert!(lines.iter().any(|one| one.text == "he⟨U+FEFF⟩llo"));
}

#[test]
fn a_change_only_in_line_endings_says_so() {
    let room = room();
    let doc = room.doc("one\ntwo");
    let who = plugin("p-endings");
    room.put("a.md", b"one\r\ntwo\r\n");

    let (lines, does, endings, _) = asking(room.look(&who, &writes(&doc, A)));

    assert_eq!(does, "changes");
    assert!(endings);
    assert!(lines.iter().all(|one| one.side == "same"));
}

#[test]
fn a_change_in_words_is_not_only_line_endings() {
    let room = room();
    let doc = room.doc("one\nthree");
    let who = plugin("p-words");
    room.put("a.md", b"one\r\ntwo\r\n");

    let (_, _, endings, _) = asking(room.look(&who, &writes(&doc, A)));

    assert!(!endings);
}

#[test]
fn the_print_is_the_same_for_the_same_change_and_different_for_another() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-print");

    let (_, _, _, first) = asking(room.look(&who, &writes(&doc, A)));
    let (_, _, _, again) = asking(room.look(&who, &writes(&doc, A)));
    let (_, _, _, elsewhere) = asking(room.look(&who, &writes(&doc, B)));
    room.rewrite(&doc, "# Voice\n\nhello again");
    let (_, _, _, edited) = asking(room.look(&who, &writes(&doc, A)));

    assert_eq!(first, again);
    assert_ne!(first, elsewhere);
    assert_ne!(first, edited);
}

#[test]
fn the_tickets_of_the_same_change_differ_though_its_print_does_not() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-tickets");

    let first = ticket(room.look(&who, &writes(&doc, A)));
    let again = ticket(room.look(&who, &writes(&doc, A)));

    assert_ne!(first, again);
}

#[test]
fn the_print_of_a_file_changing_differs_from_one_not_yet_there() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-print-file");

    let (_, _, _, new) = asking(room.look(&who, &writes(&doc, A)));
    room.put("a.md", b"old\n");
    let (_, _, _, changing) = asking(room.look(&who, &writes(&doc, A)));

    assert_ne!(new, changing);
}

#[test]
fn what_the_window_is_told_has_exactly_these_fields() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-json");

    let asked = room.look(&who, &writes(&doc, A)).unwrap();
    let settled = serde_json::to_value(Looked::Settled).unwrap();
    let told = serde_json::to_value(&asked).unwrap();

    assert_eq!(settled, json!({"kind": "settled"}));
    let mut keys: Vec<&str> = told
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "at",
            "cut",
            "does",
            "endings",
            "kind",
            "lines",
            "onlyEndings",
            "print",
            "ticket",
            "title"
        ]
    );
    assert_eq!(told["kind"], "ask");
}

#[test]
fn a_missing_last_newline_is_only_an_ending_too() {
    let room = room();
    let doc = room.doc("one\ntwo");
    let who = plugin("p-last-newline");
    room.put("a.md", b"one\ntwo");

    let (_, _, endings, _) = asking(room.look(&who, &writes(&doc, A)));

    assert!(endings);
}

#[test]
fn a_file_taken_away_is_never_only_an_ending() {
    let room = room();
    let doc = room.doc("one\ntwo");
    let who = plugin("p-remove-endings");
    let at = room.at("a.md");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();

    let (_, does, endings, _) = asking(room.look(&who, &removes(A)));
    assert_eq!(does, "removes");
    assert!(!endings);

    std::fs::write(&at, b"").unwrap();
    let (_, does, endings, _) = asking(room.look(&who, &removes(A)));
    assert_eq!(does, "removes");
    assert!(!endings);
}

#[test]
fn an_invalid_byte_is_not_the_same_as_the_replacement_character_and_is_spelled() {
    let room = room();
    let doc = room.doc("a\u{fffd}");
    let who = plugin("p-bad-byte");
    room.put("a.md", b"a\xff\n");

    let (lines, does, endings, _) = asking(room.look(&who, &writes(&doc, A)));

    assert_eq!(does, "changes");
    assert!(!endings);
    assert!(lines.iter().any(|one| one.text == "a⟨0xFF⟩"), "{lines:?}");
}

#[test]
fn what_hides_or_cannot_be_told_apart_is_spelled_and_a_line_ending_is_not() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-spelled");
    room.put("a.md", "a\rb\r\nc\u{e0041}d\u{2800}e\n".as_bytes());

    let (lines, _, _, _) = asking(room.look(&who, &writes(&doc, A)));

    let said: Vec<&str> = lines.iter().map(|one| one.text.as_str()).collect();
    assert!(said.contains(&"a⟨U+000D⟩b"), "{said:?}");
    assert!(said.contains(&"c⟨U+E0041⟩d⟨U+2800⟩e"), "{said:?}");
    assert_eq!(said.iter().filter(|one| one.contains("U+000D")).count(), 1);
    assert!(
        said.iter()
            .all(|one| !one.contains(['\r', '\u{e0041}', '\u{2800}']))
    );
}

fn agent_block(keys: &str) -> String {
    format!("---\nagent: rule\n{keys}---\n\nSpeak softly.\n")
}

#[test]
fn an_agent_block_too_big_to_read_as_properties_is_still_unfit() {
    let room = room();
    let who = plugin("p-agent-big");
    let long = room.doc(&agent_block(&format!("description: {}\n", "x".repeat(600))));
    let many: String = (1..=33).map(|n| format!("k{n}: a\n")).collect();
    let keys = room.doc(&agent_block(&many));

    assert_eq!(room.look(&who, &writes(&long, A)), Err(Refused::Unfit));
    assert_eq!(room.look(&who, &writes(&keys, A)), Err(Refused::Unfit));
    assert!(!room.at("a.md").exists());
}

#[test]
fn the_same_file_in_another_case_keeps_one_entry_and_its_copies() {
    if !Current::NAMES_FOLD_CASE {
        return;
    }
    let room = room();
    let doc = room.doc("# Voice\n\none");
    let who = plugin("p-case");
    let at = room.at("a.md");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();

    room.rewrite(&doc, "# Voice\n\ntwo");
    let loud = "{home}/.claude/skills/A.MD";
    let looked = room.look(&who, &writes(&doc, loud));
    room.write(&who, &ticket(looked)).unwrap();
    room.rewrite(&doc, "# Voice\n\nthree");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();

    let book = std::fs::read(room.folder(&who).join("book.json")).unwrap();
    let book: Value = serde_json::from_slice(&book).unwrap();
    assert_eq!(book["files"].as_object().unwrap().len(), 1);
    assert_eq!(files::kept(&room.folder(&who), &at).len(), 2);
    assert_eq!(room.book(&who).doc(&at), Some(doc.file.as_str()));
}

#[test]
fn disowning_a_plugin_drops_its_waiting_ticket_and_its_book_and_leaves_the_copies() {
    let room = room();
    let doc = room.doc("# Voice\n\none");
    let who = plugin("p-disowned");
    let at = room.at("a.md");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();
    room.rewrite(&doc, "# Voice\n\ntwo");
    let waiting = ticket(room.look(&who, &writes(&doc, A)));
    let private = crate::held(&room.session).paths.private();

    disown(&private, &who.id);

    assert_eq!(room.write(&who, &waiting), Err(Refused::Missing));
    assert_eq!(std::fs::read(&at).unwrap(), b"# Voice\n\none\n");
    assert_eq!(room.book(&who).doc(&at), None);
}

#[test]
fn a_yes_that_comes_after_its_plugin_is_removed_writes_nothing() {
    let room = room();
    let doc = room.doc("# Voice\n\none");
    let who = plugin("p-removed");
    let waiting = ticket(room.look(&who, &writes(&doc, A)));
    let paths = crate::held(&room.session).paths.clone();

    crate::answers::plugins::tests::installed_and_removed(&paths, &who);

    assert_eq!(room.write(&who, &waiting), Err(Refused::Missing));
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_write_that_fails_keeps_the_ticket_so_the_same_yes_works_once_the_cause_is_gone() {
    let room = room();
    let doc = room.doc("# Voice\n\nnew");
    let who = plugin("p-failing");
    let at = room.put("a.md", b"old\n");
    let waiting = ticket(room.look(&who, &writes(&doc, A)));
    let shelf = room.folder(&who).join("kept");
    std::fs::create_dir_all(room.folder(&who)).unwrap();
    std::fs::write(&shelf, b"in the way").unwrap();

    assert_eq!(room.write(&who, &waiting), Err(Refused::Failed));
    assert_eq!(std::fs::read(&at).unwrap(), b"old\n");

    std::fs::remove_file(&shelf).unwrap();
    assert_eq!(room.write(&who, &waiting), Ok(false));
    assert_eq!(std::fs::read(&at).unwrap(), b"# Voice\n\nnew\n");
    assert_eq!(room.write(&who, &waiting), Err(Refused::Missing));
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}

#[test]
fn a_link_on_the_way_to_the_file_is_looked_at_as_any_other_change_it_does_not_take() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-link-look");
    let elsewhere = tempfile::tempdir().unwrap();
    std::fs::write(elsewhere.path().join("x.md"), "x\n").unwrap();
    if !link(elsewhere.path(), &room.at("linked")) {
        return;
    }

    // The look is heard by the plugin, which is not told whether a link is there.
    assert_eq!(
        room.look(&who, &writes(&doc, "{home}/.claude/skills/linked/x.md")),
        Err(Refused::Unfit)
    );
}
