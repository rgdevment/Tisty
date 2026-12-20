use super::*;
use serde_json::json;
use tisty_core::event::DocAdd;
use tisty_core::{Op, Paths};
use tisty_platform::{Current, Facts};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::targets::Case;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

const SKILLS: &str = "{home}/.claude/skills/**";
const A: &str = "{home}/.claude/skills/a.md";
const B: &str = "{home}/.claude/skills/b.md";

struct Room {
    _tmp: tempfile::TempDir,
    home: tempfile::TempDir,
    session: Mutex<crate::Session>,
}

struct Doc {
    id: String,
    file: String,
}

fn room() -> Room {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    Room {
        session: Mutex::new(crate::Session::at(paths).unwrap()),
        home: tempfile::tempdir().unwrap(),
        _tmp: tmp,
    }
}

fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach: Reach::Everything,
        within: None,
    }
}

// Each test names its own plugin: the waiting proposals and the books are shared.
fn plugin(id: &str) -> Installed {
    let granted = vec![grant("linked.write"), grant("docs.read")];
    Installed {
        id: id.to_owned(),
        name: id.to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: vec![SKILLS.to_owned()],
    }
}

fn link(target: &Path, at: &Path) -> bool {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, at).is_ok();
    #[cfg(windows)]
    return std::os::windows::fs::symlink_dir(target, at).is_ok() || junction(target, at);
}

#[cfg(windows)]
fn junction(target: &Path, at: &Path) -> bool {
    std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([at, target])
        .output()
        .is_ok_and(|ran| ran.status.success())
}

impl Room {
    fn doc(&self, body: &str) -> Doc {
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

    fn rewrite(&self, doc: &Doc, body: &str) {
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

    fn at(&self, rest: &str) -> PathBuf {
        self.home.path().join(".claude").join("skills").join(rest)
    }

    fn put(&self, rest: &str, bytes: &[u8]) -> PathBuf {
        let at = self.at(rest);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, bytes).unwrap();
        at
    }

    fn bases<'a>(&'a self, env: &'a dyn Fn(&str) -> Option<PathBuf>) -> Bases<'a> {
        Bases {
            home: Some(self.home.path()),
            wsl: &[],
            env,
            case: match Current::NAMES_FOLD_CASE {
                true => Case::Folded,
                false => Case::Kept,
            },
        }
    }

    fn look(&self, who: &Installed, args: &Value) -> Result<Looked, Refused> {
        let words = Words::of(&self.session, who);
        let env = |_: &str| None;
        let bases = self.bases(&env);
        look_in(&words, asked(args)?, &bases)
    }

    fn write(&self, who: &Installed, ticket: &str) -> Result<(), Refused> {
        let words = Words::of(&self.session, who);
        let env = |_: &str| None;
        let bases = self.bases(&env);
        write_in(&words, ticket, &bases)
    }

    fn folder(&self, who: &Installed) -> PathBuf {
        let private = crate::held(&self.session).paths.private();
        led::folder(&private, &who.id)
    }

    fn book(&self, who: &Installed) -> Book {
        Book::open(&self.folder(who), &tisty_core::machine::here().unwrap())
    }
}

fn writes(doc: &Doc, path: &str) -> Value {
    json!({"path": path, "doc": doc.id})
}

fn removes(path: &str) -> Value {
    json!({"path": path, "remove": true})
}

fn ticket(looked: Result<Looked, Refused>) -> String {
    match looked {
        Ok(Looked::Ask { ticket, .. }) => ticket,
        other => panic!("not asked: {other:?}"),
    }
}

fn asking(looked: Result<Looked, Refused>) -> (Vec<Line>, &'static str, bool, String) {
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
fn a_proposal_names_a_path_and_either_a_document_or_remove() {
    let doc = json!({"path": A, "doc": "d1"});
    let gone = json!({"path": A, "remove": true});
    let no_remove = json!({"path": A, "doc": "d1", "remove": false});

    assert_eq!(
        asked(&doc),
        Ok(Asked {
            path: A.to_owned(),
            wish: Wish::Write { doc: "d1".into() }
        })
    );
    assert_eq!(asked(&no_remove), asked(&doc));
    assert_eq!(asked(&gone).unwrap().wish, Wish::Remove);
}

#[test]
fn a_proposal_with_neither_both_or_the_wrong_types_is_invalid() {
    for args in [
        json!({}),
        json!({"doc": "d1"}),
        json!({"path": A}),
        json!({"path": A, "remove": false}),
        json!({"path": A, "doc": "d1", "remove": true}),
        json!({"path": 3, "doc": "d1"}),
        json!({"path": A, "doc": 3}),
        json!({"path": A, "doc": ["d1"]}),
        json!({"path": A, "remove": "yes"}),
        json!({"path": A, "remove": 1}),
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

    assert_eq!(room.look(&who, &writes(&doc, A)), Err(Refused::Denied));
    assert_eq!(room.look(&who, &removes(A)), Err(Refused::Denied));
}

#[test]
fn a_permission_the_trust_of_the_plugin_does_not_allow_is_denied() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let mut who = plugin("p-loose");
    who.provenance = Provenance::Loose;

    assert_eq!(room.look(&who, &writes(&doc, A)), Err(Refused::Denied));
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
fn a_link_on_the_way_is_denied_and_nothing_is_written() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-door");
    let outside = tempfile::tempdir().unwrap();
    if !link(outside.path(), &room.at("door")) {
        return;
    }

    assert_eq!(
        room.look(&who, &writes(&doc, "{home}/.claude/skills/door/a.md")),
        Err(Refused::Denied)
    );
    assert!(!outside.path().join("a.md").exists());
}

#[test]
fn a_link_put_on_the_way_after_the_look_is_denied_at_the_write() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-door-later");
    let outside = tempfile::tempdir().unwrap();
    let looked = room.look(&who, &writes(&doc, "{home}/.claude/skills/door/a.md"));
    let ticket = ticket(looked);
    if !link(outside.path(), &room.at("door")) {
        return;
    }

    assert_eq!(room.write(&who, &ticket), Err(Refused::Denied));
    assert!(!outside.path().join("a.md").exists());
}

#[test]
fn a_document_the_plugin_does_not_reach_is_denied() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let mut who = plugin("p-no-docs");
    who.granted.retain(|one| one.id != "docs.read");

    assert_eq!(room.look(&who, &writes(&doc, A)), Err(Refused::Denied));
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_document_that_does_not_exist_is_denied() {
    let room = room();
    let who = plugin("p-no-such-doc");

    let args = json!({"path": A, "doc": Ulid::generate().to_string()});

    assert_eq!(room.look(&who, &args), Err(Refused::Denied));
    let args = json!({"path": A, "doc": "not-a-doc"});
    assert_eq!(room.look(&who, &args), Err(Refused::Invalid));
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
    assert!(book.wrote(&room.at("a.md")));
    assert_eq!(book.doc(&room.at("a.md")), Some(doc.id.as_str()));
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
fn the_same_bytes_are_settled_noted_in_the_book_and_give_no_ticket() {
    let room = room();
    let doc = room.doc("# Voice\n\nhello");
    let who = plugin("p-settled");
    let at = room.put("a.md", b"# Voice\n\nhello\n");

    assert_eq!(room.look(&who, &writes(&doc, A)), Ok(Looked::Settled));

    let book = room.book(&who);
    assert!(book.wrote(&at));
    assert_eq!(book.doc(&at), Some(doc.id.as_str()));
    assert_eq!(room.write(&who, "any"), Err(Refused::Missing));
    assert!(files::kept(&room.folder(&who), &at).is_empty());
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

    assert!(!room.book(&who).wrote(&at));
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

    assert_eq!(room.write(&who, &waiting), Ok(()));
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

    assert_eq!(room.write(&mine, &waiting), Ok(()));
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
    assert_eq!(room.write(&who, &newer_again), Ok(()));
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

    assert_eq!(room.write(&one, &first), Ok(()));
    assert_eq!(room.write(&two, &second), Ok(()));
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
    assert!(!room.book(&who).wrote(&at));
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
    assert!(room.book(&who).wrote(&at));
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

    assert_eq!(room.write(&revoked, &waiting), Err(Refused::Denied));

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

    assert_eq!(room.look(&who, &writes(&doc, A)), Err(Refused::Denied));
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
