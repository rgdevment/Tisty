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
        lent_everywhere: false,
        sleeps: false,
        together: false,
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

fn installed(id: &str, provenance: Provenance) -> Installed {
    Installed {
        id: id.into(),
        provenance,
        ..record(&[])
    }
}

fn drawing(id: &str) -> Installed {
    Installed {
        id: id.into(),
        ..record(&["ui.blocks"])
    }
}

fn told_of(record: Option<&Installed>, accepted: bool) -> Option<(String, String)> {
    Hand::of(record, accepted)
        .told("probe", "Page")
        .map(|one| (one.via, one.title))
}

#[test]
fn what_an_official_plugin_writes_is_told_to_nobody() {
    let official = installed("diagrams", Provenance::ReviewedToChangeTisty);
    assert_eq!(told_of(Some(&official), false), None);
    assert_eq!(told_of(Some(&official), true), None);
}

#[test]
fn what_a_community_plugin_writes_is_told_with_its_name_and_the_page() {
    let told = Some(("probe".to_owned(), "Page".to_owned()));
    let community = installed("probe", Provenance::Reviewed);
    let posing = [Provenance::Loose, Provenance::Listed, Provenance::Reviewed]
        .map(|provenance| installed("diagrams", provenance));
    for accepted in [false, true] {
        assert_eq!(told_of(Some(&community), accepted), told);
        for one in &posing {
            assert_eq!(told_of(Some(one), accepted), told);
        }
        assert_eq!(told_of(None, accepted), told);
    }
}

#[test]
fn a_hand_keeps_whether_the_person_accepted_the_change() {
    assert!(Hand::of(None, true).accepted);
    assert!(!Hand::of(None, false).accepted);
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
fn refused(state: &State, id: Ulid, accepted: bool) -> Option<String> {
    let file = state.docs[&id].file.clone();
    let root = tempfile::tempdir().unwrap();
    may_change(root.path(), state, &file, &drawing("kanban"), accepted)
        .err()
        .map(|one| one.code.to_string())
}

fn asking(state: &State, id: Ulid) -> Result<bool, String> {
    let file = state.docs[&id].file.clone();
    let root = tempfile::tempdir().unwrap();
    asks_first(root.path(), state, &file, &drawing("kanban")).map_err(|one| one.code.to_string())
}

#[test]
fn a_plugin_changes_no_block_in_the_diary_whether_or_not_it_was_accepted() {
    let mut state = State::default();
    let book = doc_under(&mut state, None, None, true);
    let month = doc_under(&mut state, None, Some(book), false);

    for kept in [book, month] {
        assert_eq!(asking(&state, kept), Err("blockKept".to_owned()));
        for accepted in [false, true] {
            assert_eq!(
                refused(&state, kept, accepted).as_deref(),
                Some("blockKept")
            );
        }
    }
}

#[test]
fn an_official_opens_no_window_over_the_diary_though_it_draws_there() {
    let official = Installed {
        provenance: Provenance::ReviewedToChangeTisty,
        ..drawing("diagrams")
    };
    let mut state = State::default();
    let book = doc_under(&mut state, None, None, true);
    let page = doc_under(&mut state, None, None, false);
    assert!(crate::plugin_lending::lends(
        &state,
        &official,
        &state.docs[&book]
    ));
    let root = tempfile::tempdir().unwrap();
    let asked = |id: Ulid| {
        asks_first(root.path(), &state, &state.docs[&id].file, &official)
            .map_err(|one| one.code.to_string())
    };
    assert_eq!(asked(book), Err("blockKept".to_owned()));
    assert_eq!(asked(page), Ok(false));
}

#[test]
fn an_official_opens_its_window_over_ideas_hidden_from_plugins_and_a_community_one_does_not() {
    let official = Installed {
        provenance: Provenance::ReviewedToChangeTisty,
        ..drawing("diagrams")
    };
    let mut state = State::default();
    let idea = doc_under(&mut state, None, None, false);
    state.docs.get_mut(&idea).unwrap().brainstorm = true;
    let root = tempfile::tempdir().unwrap();
    for plugins in [Plugins::Hidden, Plugins::Own] {
        state.policies.kinds.insert(
            policy::IDEAS.to_owned(),
            Policy {
                plugins: Some(plugins),
                ..Policy::default()
            },
        );
        let file = &state.docs[&idea].file;
        let asked = |plugin: &Installed| {
            asks_first(root.path(), &state, file, plugin).map_err(|one| one.code.to_string())
        };
        assert_eq!(asked(&official), Ok(false));
        assert_eq!(asked(&drawing("kanban")), Err("blockKept".to_owned()));
        assert!(may_change(root.path(), &state, file, &official, false).is_ok());
    }
    apply(&mut state, Op::DocLock { id: idea });
    let file = &state.docs[&idea].file;
    assert!(asks_first(root.path(), &state, file, &official).is_err());
}

#[test]
fn what_agents_holds_asks_the_person_first_and_takes_a_change_only_once_accepted() {
    let mut state = State::default();
    let plain = doc_under(&mut state, None, None, false);
    let root = folder(&mut state, "AGENTS", None, Some("robot"));
    let within = folder(&mut state, "claude", Some(root), None);
    let rule = doc_under(&mut state, Some(within), None, false);
    let page = doc_under(&mut state, None, Some(rule), false);
    let alike = folder(&mut state, "AGENTS", None, None);
    let other = doc_under(&mut state, Some(alike), None, false);

    for own in [rule, page] {
        assert_eq!(asking(&state, own), Ok(true));
        assert_eq!(refused(&state, own, false).as_deref(), Some("blockKept"));
        assert_eq!(refused(&state, own, true), None);
    }
    for common in [plain, other] {
        assert_eq!(asking(&state, common), Ok(false));
        for accepted in [false, true] {
            assert_eq!(refused(&state, common, accepted), None);
        }
    }
}

#[test]
fn a_document_taken_into_agents_asks_the_person_before_it_takes_a_plugins_words() {
    let mut state = State::default();
    let root = folder(&mut state, "AGENTS", None, Some("robot"));
    let doc = doc_under(&mut state, None, None, false);
    assert_eq!(asking(&state, doc), Ok(false));
    assert_eq!(refused(&state, doc, false), None);
    state.docs.get_mut(&doc).unwrap().folder = Some(root);
    assert_eq!(asking(&state, doc), Ok(true));
    assert_eq!(refused(&state, doc, false).as_deref(), Some("blockKept"));
    assert_eq!(refused(&state, doc, true), None);
}

#[test]
fn a_class_the_policy_hides_from_plugins_takes_nothing_from_one_accepted_or_not() {
    let mut state = State::default();
    let doc = doc_under(&mut state, None, None, false);
    let idea = doc_under(&mut state, None, None, false);
    state.docs.get_mut(&idea).unwrap().brainstorm = true;
    assert_eq!(asking(&state, idea), Ok(false));
    assert_eq!(refused(&state, idea, false), None);
    for plugins in [Plugins::Hidden, Plugins::Own] {
        state.policies.kinds.insert(
            policy::IDEAS.to_owned(),
            Policy {
                plugins: Some(plugins),
                ..Policy::default()
            },
        );
        assert_eq!(asking(&state, idea), Err("blockKept".to_owned()));
        for accepted in [false, true] {
            assert_eq!(
                refused(&state, idea, accepted).as_deref(),
                Some("blockKept")
            );
            assert_eq!(refused(&state, doc, accepted), None);
        }
    }
}

#[test]
fn a_document_nobody_knows_takes_nothing_from_a_plugin() {
    let root = tempfile::tempdir().unwrap();
    assert!(
        asks_first(
            root.path(),
            &State::default(),
            "dev_a-1",
            &drawing("kanban")
        )
        .is_err()
    );
    for accepted in [false, true] {
        assert!(
            may_change(
                root.path(),
                &State::default(),
                "dev_a-1",
                &drawing("kanban"),
                accepted
            )
            .is_err()
        );
    }
}

#[test]
fn a_common_document_in_agents_takes_a_plugins_words_and_an_agents_own_file_asks_first() {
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
    assert!(!asks_first(docs.path(), &state, "dev_a-7", &drawing("kanban")).unwrap());
    assert!(asks_first(docs.path(), &state, "dev_a-8", &drawing("kanban")).unwrap());
    for accepted in [false, true] {
        assert!(may_change(docs.path(), &state, "dev_a-7", &drawing("kanban"), accepted).is_ok());
    }
    let code = |accepted| {
        may_change(docs.path(), &state, "dev_a-8", &drawing("kanban"), accepted)
            .err()
            .map(|one| one.code.to_string())
    };
    assert_eq!(code(false).as_deref(), Some("blockKept"));
    assert_eq!(code(true), None);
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
    for accepted in [false, true] {
        assert!(may_change(root.path(), &state, &file, &drawing("kanban"), accepted).is_ok());
        let other =
            may_change(root.path(), &state, &file, &drawing("other"), accepted).unwrap_err();
        assert_eq!(other.code.to_string(), "blockKept");
    }
    assert!(!asks_first(root.path(), &state, &file, &drawing("kanban")).unwrap());
    assert_eq!(
        asks_first(root.path(), &state, &file, &drawing("other"))
            .unwrap_err()
            .code
            .to_string(),
        "blockKept"
    );
}

#[test]
fn what_is_kept_from_plugins_for_sharing_is_what_the_window_shuts_and_what_agents_owns() {
    use crate::plugin_bridge::kept_from_plugins;
    let mut state = State::default();
    let plain = doc_under(&mut state, None, None, false);
    let book = doc_under(&mut state, None, None, true);
    let root = folder(&mut state, "AGENTS", None, Some("robot"));
    let own = doc_under(&mut state, Some(root), None, false);
    let idea = doc_under(&mut state, None, None, false);
    state.docs.get_mut(&idea).unwrap().brainstorm = true;
    let dir = tempfile::tempdir().unwrap();
    let kept = |state: &State, id: Ulid, plugin: &str| {
        kept_from_plugins(dir.path(), state, plugin, &state.docs[&id])
    };
    assert!(!kept(&state, plain, "kanban"));
    assert!(!kept(&state, idea, "kanban"));
    assert!(kept(&state, book, "kanban"));
    assert!(kept(&state, own, "kanban"));
    state.policies.kinds.insert(
        policy::IDEAS.to_owned(),
        Policy {
            plugins: Some(Plugins::Hidden),
            ..Policy::default()
        },
    );
    assert!(kept(&state, idea, "kanban"));
    assert!(!kept(&state, plain, "kanban"));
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
        "contributes":{{"blocks":[{{"language":"mermaid","title":"Diagram","entry":"board.html"}},{{"language":"{id}:own","title":"Own","entry":"board.html"}}]}}}}"#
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

    assert_eq!(languages(&open), ["mermaid", "diagrams-a:own", "mmd"]);
}

#[test]
fn a_plugin_that_is_not_the_drawer_opens_without_the_fence_and_keeps_its_own_blocks() {
    let (_room, session) = room_with(&["diagrams-a", "diagrams-b"], Some("diagrams-a"));

    let open = open_as_said(&session, "diagrams-b").unwrap();

    assert_eq!(languages(&open), ["diagrams-b:own"]);
}

#[test]
fn with_nobody_drawing_no_plugin_opens_with_the_fence() {
    let (_room, session) = room_with(&["diagrams-a"], None);

    let open = open_as_said(&session, "diagrams-a").unwrap();

    assert_eq!(languages(&open), ["diagrams-a:own"]);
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

fn fenced_at(body: &str, language: &str, was: &str, nth: usize) -> Fenced {
    let at = body
        .match_indices(&format!("```{language}\n{was}"))
        .next()
        .unwrap()
        .0;
    Fenced {
        place: Place { at, nth },
        was: format!("{was}\n"),
        language: language.into(),
        ..fenced()
    }
}

#[test]
fn the_words_a_window_knew_are_the_ones_it_writes_over_even_with_no_last_line_break() {
    assert_eq!(known_as("old\n", "old".into()), "old\n");
    assert_eq!(known_as("old", "old\n".into()), "old");
    assert_eq!(known_as("old", "old".into()), "old");
    assert_eq!(known_as("a\nb\n", "a\r\nb".into()), "a\nb\n");
    assert_eq!(known_as("", String::new()), "");
}

#[test]
fn other_words_are_taken_as_they_were_said() {
    assert_eq!(known_as("old\n", "new".into()), "new");
    assert_eq!(known_as("old\n", "old\n\n".into()), "old\n\n");
    assert_eq!(known_as("old", String::new()), "");
}

fn written_over(text: &str, was: &str, said: &str, now: &str) -> Result<String, Unwritten> {
    let one = fenced_at(text, "probe:chart", was.trim_end(), 0);
    let wanted = known_as(was, said.into());
    diagrams::redrawn_sought(text, Seek::Fence(&one.language), one.place, &wanted, now)
        .map(|(body, _)| body)
}

#[test]
fn a_fence_left_open_at_the_end_of_its_document_is_written_over_with_or_without_its_last_line_break()
 {
    let text = "# T\n\n```probe:chart\nold";
    let place = Place {
        at: text.find("```").unwrap(),
        nth: 0,
    };
    let seek = Seek::Fence("probe:chart");
    let (_, known) = diagrams::at_place_sought(text, seek, place).unwrap();

    for said in [
        known.clone(),
        format!("{known}\n"),
        "old".into(),
        "old\n".into(),
    ] {
        let wanted = known_as(&known, said.clone());
        let written = diagrams::redrawn_sought(text, seek, place, &wanted, "new");
        assert!(written.is_ok(), "{said:?} as {wanted:?}");
        assert!(written.unwrap().0.contains("new"), "{said:?}");
    }
}

#[test]
fn a_closed_fence_is_written_over_with_or_without_its_last_line_break_too() {
    let text = "```probe:chart\nold\n```\n";

    for said in ["old", "old\n"] {
        let body = written_over(text, "old\n", said, "new").unwrap();
        assert_eq!(body, "```probe:chart\nnew\n```\n", "{said:?}");
    }
}

#[test]
fn words_that_say_something_else_are_never_written_over() {
    let text = "```probe:chart\nold\n```\n";

    assert!(matches!(
        written_over(text, "old\n", "other", "new"),
        Err(Unwritten::Moved)
    ));
    let place = Place { at: 0, nth: 0 };
    let known = known_as("elder\n", "elder".into());
    assert!(matches!(
        diagrams::redrawn_sought(text, Seek::Fence("probe:chart"), place, &known, "new"),
        Err(Unwritten::Moved)
    ));
}

fn rewriting(text: &str, was: &str, now: &str) -> Result<String, Unwritten> {
    let place = Place {
        at: text.find("```").unwrap(),
        nth: 0,
    };
    rewritten(text, Seek::Fence("probe:chart"), place, was, now).map(|(body, _)| body)
}

#[test]
fn words_over_a_closed_fence_are_written_over_as_given_or_without_their_last_line_break() {
    let text = "# T\n\n```probe:chart\nold\n```\n";
    for was in ["old\n", "old"] {
        assert_eq!(
            rewriting(text, was, "new").unwrap(),
            "# T\n\n```probe:chart\nnew\n```\n",
            "{was:?}"
        );
    }
}

#[test]
fn words_with_carriage_returns_are_written_over_as_the_document_reads_them() {
    let text = "```probe:chart\na\nb\n```\n";
    for was in ["a\r\nb\r\n", "a\r\nb", "a\nb"] {
        assert_eq!(
            rewriting(text, was, "new").unwrap(),
            "```probe:chart\nnew\n```\n",
            "{was:?}"
        );
    }
}

#[test]
fn words_that_match_nothing_of_the_fence_even_as_the_document_reads_them_are_moved() {
    let text = "```probe:chart\na\nb\n```\n";
    for was in ["a\r\nc", "other", "a\nb\nc\n", ""] {
        assert!(
            matches!(rewriting(text, was, "new"), Err(Unwritten::Moved)),
            "{was:?}"
        );
    }
}

#[test]
fn words_over_a_fence_left_open_at_the_end_are_written_over_with_or_without_a_line_break() {
    let text = "# T\n\n```probe:chart\nold";
    let place = Place {
        at: text.find("```").unwrap(),
        nth: 0,
    };
    let seek = Seek::Fence("probe:chart");
    let (_, known) = diagrams::at_place_sought(text, seek, place).unwrap();
    for said in ["old", "old\n", "old\r\n"] {
        let was = known_as(&known, said.into());
        let (body, _) = rewritten(text, seek, place, &was, "new").unwrap();
        assert!(body.contains("new"), "{said:?}");
        assert!(!body.contains("old"), "{said:?}");
    }
    let other = known_as(&known, "other".into());
    assert!(matches!(
        rewritten(text, seek, place, &other, "new"),
        Err(Unwritten::Moved)
    ));
}

fn found_changed(text: &str, was: &str) -> Option<(Place, String)> {
    let place = Place { at: 0, nth: 0 };
    changed_at(text, Seek::Fence("probe:chart"), place, was)
}

#[test]
fn a_block_written_above_the_one_a_window_has_is_never_taken_for_it() {
    for text in [
        "```probe:chart\nfresh\n```\n```probe:chart\nold\n```\n",
        "```probe:chart\nfresh\n```\n\nprose\n\n```probe:chart\nold\n```\n",
    ] {
        assert_eq!(found_changed(text, "old\n"), None, "{text:?}");
    }
}

#[test]
fn a_block_edited_in_place_is_found_with_what_it_says_now() {
    let text = "```probe:chart\nnew\n```\n";

    assert_eq!(
        found_changed(text, "old\n"),
        Some((Place { at: 0, nth: 0 }, "new\n".to_owned()))
    );
}

#[test]
fn a_block_edited_after_the_text_before_it_grew_is_found_by_its_order() {
    let text = "# T\n\nmore prose\n\n```probe:chart\nnew\n```\n";
    let at = text.find("```").unwrap();

    assert_eq!(
        found_changed(text, "old\n"),
        Some((Place { at, nth: 0 }, "new\n".to_owned()))
    );
}

#[test]
fn a_block_that_is_gone_with_none_left_is_not_found() {
    assert_eq!(found_changed("# T\n\nprose\n", "old\n"), None);
}

#[test]
fn the_known_words_are_the_same_with_or_without_line_breaks_and_carriage_returns() {
    let text = "```probe:chart\nfresh\n```\n\n```probe:chart\na\nb\n```\n";

    for was in ["a\nb\n", "a\nb", "a\r\nb\r\n", "a\r\nb"] {
        assert_eq!(found_changed(text, was), None, "{was:?}");
    }
}

#[test]
fn the_known_words_in_another_plugins_language_do_not_count() {
    let text = "```probe:chart\nnew\n```\n\n```probe:plot\nold\n```\n";

    assert_eq!(
        found_changed(text, "old\n"),
        Some((Place { at: 0, nth: 0 }, "new\n".to_owned()))
    );
}

#[test]
fn a_twin_still_saying_the_known_words_keeps_a_changed_block_from_being_taken() {
    let text = "```probe:chart\nnew\n```\n\n```probe:chart\nold\n```\n";

    assert_eq!(found_changed(text, "old\n"), None);
}

#[test]
fn the_same_words_again_leave_the_document_as_it_is() {
    let text = "```probe:chart\nold\n```\n";

    let body = written_over(text, "old\n", "old", "old").unwrap();

    assert_eq!(body, text);
}

#[test]
fn a_write_may_say_what_the_window_read_and_an_accept_too_and_none_is_just_as_good() {
    let write: BlockAsked =
        serde_json::from_str(r#"{"kind":"write","now":"a","over":"b"}"#).unwrap();
    assert!(matches!(
        write,
        BlockAsked::Write { ref now, over: Some(ref over) } if now == "a" && over == "b"
    ));
    let write: BlockAsked = serde_json::from_str(r#"{"kind":"write","now":"a"}"#).unwrap();
    assert!(matches!(write, BlockAsked::Write { over: None, .. }));
    let accept: BlockAsked =
        serde_json::from_str(r#"{"kind":"accept","now":"a","over":""}"#).unwrap();
    assert!(matches!(
        accept,
        BlockAsked::Accept { over: Some(ref over), .. } if over.is_empty()
    ));
    let accept: BlockAsked = serde_json::from_str(r#"{"kind":"accept","now":"a"}"#).unwrap();
    assert!(matches!(accept, BlockAsked::Accept { over: None, .. }));
}

#[test]
fn what_a_write_says_over_must_be_words_or_nothing() {
    for wrong in [
        r#"{"kind":"write","now":"a","over":3}"#,
        r#"{"kind":"accept","now":"a","over":["x"]}"#,
        r#"{"kind":"write","over":"b"}"#,
    ] {
        assert!(
            serde_json::from_str::<BlockAsked>(wrong).is_err(),
            "{wrong}"
        );
    }
}

fn two_languages() -> Opened {
    let mut open = plugin(&["ui.blocks"], None);
    let chart = open.contributes.blocks[0].clone();
    open.contributes.blocks.push(Block {
        language: "probe:plot".into(),
        title: "Plot".into(),
        ..chart
    });
    open
}

const BLOCKS: &str = "# T\n\n```probe:chart\none\n```\n\n```probe:plot\nplotted\n```\n\n```other:chart\nforeign\n```\n\n```probe:chart\ntwo\n```\n\n```probe:plot\nlast\n```\n";

#[test]
fn which_block_of_its_plugin_a_window_has_counts_every_language_of_the_plugin_together() {
    let open = two_languages();
    let cases = [
        ("probe:chart", "one", 0),
        ("probe:plot", "plotted", 1),
        ("probe:chart", "two", 2),
        ("probe:plot", "last", 3),
    ];

    for (language, was, order) in cases {
        let one = fenced_at(BLOCKS, language, was, 0);
        assert_eq!(order_in(BLOCKS, &open, &one), order, "{was}");
    }
}

#[test]
fn the_fences_of_another_plugins_language_do_not_count() {
    let open = plugin(&["ui.blocks"], None);
    let one = fenced_at(BLOCKS, "probe:chart", "two", 1);

    assert_eq!(order_in(BLOCKS, &open, &one), 1);
}

#[test]
fn a_block_found_where_it_moved_is_counted_from_where_it_lies_now() {
    let open = two_languages();
    let mut one = fenced_at(BLOCKS, "probe:chart", "two", 1);
    one.place.at = 0;
    one.place.nth = 1;

    assert_eq!(order_in(BLOCKS, &open, &one), 2);
}

#[test]
fn a_block_that_is_no_longer_there_is_counted_from_the_place_it_had() {
    let open = two_languages();
    let mut one = fenced_at(BLOCKS, "probe:chart", "two", 1);
    one.was = "gone\n".into();
    let after_plot = BLOCKS.find("```probe:plot").unwrap() + 1;
    one.place.at = after_plot;

    assert_eq!(order_in(BLOCKS, &open, &one), 2);
    one.place.at = 0;
    assert_eq!(order_in(BLOCKS, &open, &one), 0);
}

#[test]
fn the_first_block_of_a_document_with_none_of_its_plugin_before_it_is_the_first() {
    let open = two_languages();
    let body = "text\n\n```probe:chart\nonly\n```\n";
    let one = fenced_at(body, "probe:chart", "only", 0);

    assert_eq!(order_in(body, &open, &one), 0);
    assert_eq!(order_in("", &open, &one), 0);
}

#[test]
fn a_level_nothing_backs_opens_no_window_of_its_block() {
    let (_room, session) = room_with(&["diagrams-a"], Some("diagrams-a"));

    assert!(open_as_said(&session, "diagrams-a").is_ok());
    let refused = open_one(&session, "diagrams-a").map(|one| one.id);
    assert_eq!(refused.unwrap_err().code.to_string(), "notAllowed");
}
