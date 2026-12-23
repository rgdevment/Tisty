use tisty_core::Op;
use tisty_core::api::documents::policy::{self, Plugins, Policy};
use tisty_core::event::{DeviceId, DocAdd, Event, FolderAdd, Said};
use tisty_plugin::contributes::{Block, Contributes};
use tisty_plugin::manifest::Reach;
use tisty_plugin::package::Package;
use tisty_plugin::record::{Grant, PACKAGES, RECORDS};
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;

fn plugin(granted: &[&str], window: Option<&str>) -> Opened {
    Opened {
        id: "probe".into(),
        print: String::new(),
        name: "Probe".into(),
        provenance: "reviewed",
        contributes: Contributes {
            blocks: vec![Block {
                language: "probe:chart".into(),
                title: "Chart".into(),
                entry: "block.html".into(),
                window: window.map(str::to_owned),
                picture: None,
                starter: None,
            }],
            ..Contributes::default()
        },
        granted: granted.iter().map(|one| (*one).to_owned()).collect(),
        locales: Default::default(),
        draws_mermaid: false,
        off: Vec::new(),
        hears: Vec::new(),
        theme: None,
        uses: Vec::new(),
        files: Default::default(),
    }
}

#[test]
fn a_block_opens_its_window_only_with_its_blocks_granted_and_a_window_declared() {
    let open = plugin(&["ui.blocks"], Some("window.html"));
    assert_eq!(
        window_of(&open, "probe:chart").ok().as_deref(),
        Some("window.html")
    );
    assert!(window_of(&open, "probe:other").is_err());
    assert!(window_of(&plugin(&[], Some("window.html")), "probe:chart").is_err());
    assert!(window_of(&plugin(&["ui.blocks"], None), "probe:chart").is_err());
}

fn record(granted: &[&str]) -> Installed {
    let granted: Vec<Grant> = granted
        .iter()
        .map(|id| Grant {
            id: (*id).to_owned(),
            required: false,
            reach: Reach::Everything,
            within: None,
        })
        .collect();
    Installed {
        id: "probe".into(),
        name: "Probe".into(),
        version: "1.0.0".into(),
        api: "1.0.0".into(),
        print: "abc".into(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: Default::default(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

#[test]
fn a_plugin_writes_alone_only_with_blocks_write_and_a_proposal_needs_only_its_blocks() {
    let both = ["ui.blocks", WRITE];
    assert!(may_write(Some(record(&both)), true).is_ok());
    assert!(may_write(Some(record(&["ui.blocks"])), true).is_err());
    assert!(may_write(Some(record(&["ui.blocks"])), false).is_ok());
    assert!(may_write(Some(record(&[WRITE])), true).is_err());
    assert!(may_write(Some(record(&[WRITE])), false).is_err());
}

#[test]
fn a_plugin_turned_off_writes_nothing() {
    assert!(may_write(None, true).is_err());
    assert!(may_write(None, false).is_err());
}

fn doc_under(state: &mut State, folder: Option<Ulid>, page_of: Option<Ulid>, diary: bool) -> Ulid {
    let id = Ulid::generate();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: diary.then(|| Said {
            diary: true,
            ..Default::default()
        }),
        file: format!("dev_a-{id}"),
        order: "a0".into(),
        folder,
        page_of,
        task_of: None,
        edited: None,
    };
    apply(state, Op::DocAdd { id, d });
    id
}

fn folder(state: &mut State, name: &str, parent: Option<Ulid>, icon: Option<&str>) -> Ulid {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: name.into(),
        order: "a0".into(),
        parent,
        icon: icon.map(str::to_owned),
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn apply(state: &mut State, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(1).unwrap(),
        op,
    ));
}

// No words are on disk here, so each file in AGENTS reads as an agent's own, as one that cannot be read does.
fn refused(state: &State, id: Ulid) -> Option<String> {
    let file = state.docs[&id].file.clone();
    let root = tempfile::tempdir().unwrap();
    open_to_plugins(root.path(), state, &file, "kanban")
        .err()
        .map(|one| one.code.to_string())
}

#[test]
fn a_plugin_changes_no_block_in_the_diary_nor_in_what_agents_holds() {
    let mut state = State::default();
    let plain = doc_under(&mut state, None, None, false);
    let book = doc_under(&mut state, None, None, true);
    let month = doc_under(&mut state, None, Some(book), false);
    let root = folder(&mut state, "AGENTS", None, Some("robot"));
    let within = folder(&mut state, "claude", Some(root), None);
    let rule = doc_under(&mut state, Some(within), None, false);
    let page = doc_under(&mut state, None, Some(rule), false);
    let alike = folder(&mut state, "AGENTS", None, None);
    let other = doc_under(&mut state, Some(alike), None, false);

    for kept in [book, month, rule, page] {
        assert_eq!(refused(&state, kept).as_deref(), Some("blockKept"));
    }
    assert_eq!(refused(&state, plain), None);
    assert_eq!(refused(&state, other), None);
}

#[test]
fn a_document_taken_into_agents_stops_taking_a_plugins_words() {
    let mut state = State::default();
    let root = folder(&mut state, "AGENTS", None, Some("robot"));
    let doc = doc_under(&mut state, None, None, false);
    assert_eq!(refused(&state, doc), None);
    state.docs.get_mut(&doc).unwrap().folder = Some(root);
    assert_eq!(refused(&state, doc).as_deref(), Some("blockKept"));
}

#[test]
fn a_class_the_policy_hides_from_plugins_takes_nothing_from_one() {
    let mut state = State::default();
    let doc = doc_under(&mut state, None, None, false);
    let idea = doc_under(&mut state, None, None, false);
    state.docs.get_mut(&idea).unwrap().brainstorm = true;
    assert_eq!(refused(&state, idea), None);
    for plugins in [Plugins::Hidden, Plugins::Own] {
        state.policies.kinds.insert(
            policy::IDEAS.to_owned(),
            Policy {
                plugins: Some(plugins),
                ..Policy::default()
            },
        );
        assert_eq!(refused(&state, idea).as_deref(), Some("blockKept"));
        assert_eq!(refused(&state, doc), None);
    }
}

#[test]
fn a_document_nobody_knows_takes_nothing_from_a_plugin() {
    let root = tempfile::tempdir().unwrap();
    assert!(open_to_plugins(root.path(), &State::default(), "dev_a-1", "kanban").is_err());
}

#[test]
fn a_common_document_in_agents_takes_a_plugins_words_and_an_agents_own_file_does_not() {
    let mut state = State::default();
    let root = folder(&mut state, "AGENTS", None, Some("robot"));
    let common = doc_under(&mut state, Some(root), None, false);
    let own = doc_under(&mut state, Some(root), None, false);
    state.docs.get_mut(&common).unwrap().file = "dev_a-7".into();
    state.docs.get_mut(&own).unwrap().file = "dev_a-8".into();
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(docs.path().join("dev_a-7.md"), "# Notes\n\nMine.\n").unwrap();
    std::fs::write(
        docs.path().join("dev_a-8.md"),
        "---\nagent: claude/rule/CLAUDE.md\n---\n# Rule\n",
    )
    .unwrap();
    assert!(open_to_plugins(docs.path(), &state, "dev_a-7", "kanban").is_ok());
    assert_eq!(
        open_to_plugins(docs.path(), &state, "dev_a-8", "kanban")
            .err()
            .map(|one| one.code.to_string())
            .as_deref(),
        Some("blockKept")
    );
}

#[test]
fn a_type_kept_to_its_own_plugin_takes_words_from_that_plugin_and_from_no_other() {
    let mut state = State::default();
    let doc = doc_under(&mut state, None, None, false);
    state.docs.get_mut(&doc).unwrap().kinds = Some(vec!["kanban/board".to_owned()]);
    state.policies.kinds.insert(
        "kanban/board".to_owned(),
        Policy {
            plugins: Some(Plugins::Own),
            ..Policy::default()
        },
    );
    let file = state.docs[&doc].file.clone();
    let root = tempfile::tempdir().unwrap();
    assert!(open_to_plugins(root.path(), &state, &file, "kanban").is_ok());
    let other = open_to_plugins(root.path(), &state, &file, "other").unwrap_err();
    assert_eq!(other.code.to_string(), "blockKept");
}

fn session_with(record: &mut Installed) -> (tempfile::TempDir, Mutex<Session>) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let files = std::collections::BTreeMap::from([(
        "manifest.json".to_owned(),
        br#"{"id":"probe","name":"Probe","version":"1.0.0","api":"1.0.0","description":"A chart.",
            "author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/probe",
            "license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[],"contributes":{}}"#
            .to_vec(),
    )]);
    record.print = Package::from_contents(files.clone()).unwrap().print();
    let folder = paths.plugins().join(PACKAGES).join("probe");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("manifest.json"), &files["manifest.json"]).unwrap();
    written(&paths, record);
    (tmp, Mutex::new(Session::at(paths).unwrap()))
}

fn written(paths: &tisty_core::Paths, record: &Installed) {
    let records = paths.plugins().join(RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    std::fs::write(
        records.join("probe.json"),
        serde_json::to_vec(record).unwrap(),
    )
    .unwrap();
}

fn fenced() -> Fenced {
    Fenced {
        paper: Paper {
            id: String::new(),
            file: "a".into(),
            title: String::new(),
            place: String::new(),
        },
        place: Place { at: 0, nth: 0 },
        was: String::new(),
        language: "probe:chart".into(),
        plugin: "probe".into(),
    }
}

#[test]
fn a_block_finds_its_plugin_where_plugins_are_kept() {
    let (_tmp, session) = session_with(&mut record(&["ui.blocks"]));

    assert_eq!(open_as_said(&session, "probe").unwrap().id, "probe");
    assert!(open_as_said(&session, "other").is_err());
}

#[test]
fn a_grant_taken_back_on_disk_stops_a_window_already_open() {
    let mut one = record(&["ui.blocks", WRITE]);
    let (_tmp, session) = session_with(&mut one);
    let approved = Approved::default();
    assert!(approved.open(one.clone()));

    assert!(may_write(granted_now(&session, &approved, &fenced()), true).is_ok());
    one.granted.retain(|grant| grant.id != WRITE);
    written(&held(&session).paths, &one);
    assert!(may_write(granted_now(&session, &approved, &fenced()), true).is_err());
    assert!(may_write(granted_now(&session, &approved, &fenced()), false).is_ok());
}

#[test]
fn a_level_raised_on_disk_stops_a_window_already_open() {
    let mut one = record(&["ui.blocks", WRITE]);
    let (_tmp, session) = session_with(&mut one);
    let approved = Approved::default();
    assert!(approved.open(one.clone()));

    one.provenance = Provenance::Reviewed;
    written(&held(&session).paths, &one);

    assert!(granted_now(&session, &approved, &fenced()).is_none());
}

fn drawing_manifest(id: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"Diagrams","version":"1.0.0","api":"1.0.0","description":"Draws.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/d","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
        "permissions":[{{"id":"ui.blocks","why":"It needs it.","required":true}}],
        "contributes":{{"blocks":[{{"language":"mermaid","title":"Diagram","entry":"board.html"}},{{"language":"{id}","title":"Own","entry":"board.html"}}]}}}}"#
    )
}

fn installed_drawing(home: &std::path::Path, id: &str) {
    let files = std::collections::BTreeMap::from([
        (
            "manifest.json".to_owned(),
            drawing_manifest(id).into_bytes(),
        ),
        ("board.html".to_owned(), b"<p>board</p>".to_vec()),
    ]);
    let folder = home.join(PACKAGES).join(id);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in &files {
        std::fs::write(folder.join(name), bytes).unwrap();
    }
    let mut one = record(&["ui.blocks"]);
    one.id = id.to_owned();
    one.print = Package::from_contents(files).unwrap().print();
    one.provenance = Provenance::Reviewed;
    std::fs::create_dir_all(home.join(RECORDS)).unwrap();
    std::fs::write(
        home.join(RECORDS).join(format!("{id}.json")),
        serde_json::to_vec(&one).unwrap(),
    )
    .unwrap();
}

fn open_as_said(session: &Mutex<Session>, id: &str) -> Answer<Opened> {
    open_by(session, id, &|_, _| true)
}

fn languages(open: &Opened) -> Vec<&str> {
    open.contributes
        .blocks
        .iter()
        .map(|one| one.language.as_str())
        .collect()
}

fn room_with(ids: &[&str], drawer: Option<&str>) -> (tempfile::TempDir, Mutex<Session>) {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let session = Mutex::new(Session::at(paths).unwrap());
    for id in ids {
        installed_drawing(&held(&session).paths.plugins(), id);
    }
    held(&session)
        .keep(|config| config.plugins_mermaid = drawer.map(str::to_owned))
        .unwrap();
    (room, session)
}

#[test]
fn the_plugin_that_draws_the_fence_opens_its_window_with_the_fence() {
    let (_room, session) = room_with(&["diagrams-a", "diagrams-b"], Some("diagrams-a"));

    let open = open_as_said(&session, "diagrams-a").unwrap();

    assert_eq!(languages(&open), ["mermaid", "diagrams-a", "mmd"]);
}

#[test]
fn a_plugin_that_is_not_the_drawer_opens_without_the_fence_and_keeps_its_own_blocks() {
    let (_room, session) = room_with(&["diagrams-a", "diagrams-b"], Some("diagrams-a"));

    let open = open_as_said(&session, "diagrams-b").unwrap();

    assert_eq!(languages(&open), ["diagrams-b"]);
}

#[test]
fn with_nobody_drawing_no_plugin_opens_with_the_fence() {
    let (_room, session) = room_with(&["diagrams-a"], None);

    let open = open_as_said(&session, "diagrams-a").unwrap();

    assert_eq!(languages(&open), ["diagrams-a"]);
}

#[test]
fn a_plugin_that_is_not_installed_does_not_open() {
    let (_room, session) = room_with(&["diagrams-a"], Some("diagrams-a"));

    assert_eq!(
        open_as_said(&session, "absent")
            .unwrap_err()
            .code
            .to_string(),
        "notAllowed"
    );
}

#[test]
fn what_the_window_says_about_unsaved_words_parses_and_nothing_else_does() {
    let said: BlockAsked = serde_json::from_str(r#"{"kind":"unsaved","unsaved":true}"#).unwrap();
    assert!(matches!(said, BlockAsked::Unsaved { unsaved: true }));
    let said: BlockAsked = serde_json::from_str(r#"{"kind":"unsaved","unsaved":false}"#).unwrap();
    assert!(matches!(said, BlockAsked::Unsaved { unsaved: false }));
    for wrong in [
        r#"{"kind":"unsaved"}"#,
        r#"{"kind":"unsaved","unsaved":"yes"}"#,
        r#"{"kind":"unsaved","unsaved":1}"#,
        r#"{"kind":"unsaved","unsaved":null}"#,
    ] {
        assert!(
            serde_json::from_str::<BlockAsked>(wrong).is_err(),
            "{wrong}"
        );
    }
}

#[test]
fn a_level_nothing_backs_opens_no_window_of_its_block() {
    let (_room, session) = room_with(&["diagrams-a"], Some("diagrams-a"));

    assert!(open_as_said(&session, "diagrams-a").is_ok());
    let refused = open_one(&session, "diagrams-a").map(|one| one.id);
    assert_eq!(refused.unwrap_err().code.to_string(), "notAllowed");
}
