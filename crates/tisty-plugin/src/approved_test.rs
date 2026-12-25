use super::*;
use crate::api::SERVED;
use crate::record::{Grant, PACKAGES};
use crate::trust::Provenance;

const MANIFEST: &str = r#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[],"contributes":{}}"#;

fn files() -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([
        ("manifest.json".to_owned(), MANIFEST.as_bytes().to_vec()),
        ("notes/about.txt".to_owned(), b"about".to_vec()),
    ])
}

fn record_for(id: &str, files: &BTreeMap<String, Vec<u8>>) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: Package::from_contents(files.clone()).unwrap().print(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: Vec::<Grant>::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    }
}

fn write_record(cache: &Path, stem: &str, record: &Installed) {
    let folder = cache.join(RECORDS);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join(format!("{stem}.json")),
        serde_json::to_vec(record).unwrap(),
    )
    .unwrap();
}

fn install(cache: &Path) -> Installed {
    let files = files();
    for (name, bytes) in &files {
        let at = cache.join(PACKAGES).join("kanban-board").join(name);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, bytes).unwrap();
    }
    let record = record_for("kanban-board", &files);
    write_record(cache, "kanban-board", &record);
    record
}

#[test]
fn a_record_is_read_back_as_it_was_approved() {
    let tmp = tempfile::tempdir().unwrap();
    let installed = install(tmp.path());

    assert_eq!(record(tmp.path(), "kanban-board"), Some(installed));
}

#[test]
fn a_record_that_is_absent_or_has_a_badly_formed_id_is_none() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path());

    assert_eq!(record(tmp.path(), "other"), None);
    assert_eq!(record(tmp.path(), "../x"), None);
    assert_eq!(record(tmp.path(), "con"), None);
    assert_eq!(record(tmp.path(), "Kanban"), None);
}

#[test]
fn a_record_whose_id_differs_from_its_file_is_none() {
    let tmp = tempfile::tempdir().unwrap();
    write_record(tmp.path(), "other", &record_for("kanban-board", &files()));

    assert_eq!(record(tmp.path(), "other"), None);
}

#[test]
fn an_intact_package_gives_its_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    let installed = install(tmp.path());

    let (manifest, _) = package(tmp.path(), &installed).unwrap();

    assert_eq!(manifest.id, "kanban-board");
}

#[test]
fn an_installed_theme_that_lost_its_contrast_opens_without_it() {
    let tmp = tempfile::tempdir().unwrap();
    let mut files = files();
    let themed = MANIFEST.replacen('{', r##"{"theme":{"light":{"bg":"#ffffff","panel":"#ffffff","rail":"#ffffff","desk":"#ffffff","sheet":"#ffffff","ink":"#ffffff","soft":"#57575c","faint":"#67676b","accent":"#0060e3"}},"##, 1);
    files.insert("manifest.json".to_owned(), themed.into_bytes());
    for (name, bytes) in &files {
        let at = tmp.path().join(PACKAGES).join("kanban-board").join(name);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, bytes).unwrap();
    }

    let (manifest, _) = package(tmp.path(), &record_for("kanban-board", &files)).unwrap();

    assert_eq!(manifest.theme, None);
}

#[test]
fn a_package_with_one_byte_changed_is_none() {
    let tmp = tempfile::tempdir().unwrap();
    let installed = install(tmp.path());
    let at = tmp
        .path()
        .join(PACKAGES)
        .join("kanban-board/notes/about.txt");

    std::fs::write(at, b"abouT").unwrap();

    assert!(package(tmp.path(), &installed).is_none());
}

#[test]
fn a_package_with_an_added_file_or_no_folder_is_none() {
    let tmp = tempfile::tempdir().unwrap();
    let installed = install(tmp.path());
    let folder = tmp.path().join(PACKAGES).join("kanban-board");

    std::fs::write(folder.join("extra.txt"), b"x").unwrap();
    assert!(package(tmp.path(), &installed).is_none());

    std::fs::remove_dir_all(&folder).unwrap();
    assert!(package(tmp.path(), &installed).is_none());
}

#[test]
fn a_plugin_short_of_what_it_needs_still_rules_its_documents_and_offers_no_guide() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path());
    record.declared = vec![Grant {
        id: "tasks.read".to_owned(),
        reach: crate::manifest::Reach::Everything,
        within: None,
        required: true,
    }];
    write_record(tmp.path(), "kanban-board", &record);

    assert!(!record.is_let_in(SERVED, true));
    assert!(!record.offers_guide(SERVED, true));
    assert_eq!(how(tmp.path(), true, true), "backed");
    assert_eq!(how(tmp.path(), true, false), "shut");
    assert_eq!(how(tmp.path(), false, true), "absent");
}

fn how(cache: &Path, community: bool, backed: bool) -> &'static str {
    match held(cache, "kanban-board", SERVED, community, |_, _, _| backed) {
        Hold::Absent => "absent",
        Hold::Backed(_) => "backed",
        Hold::Shut => "shut",
    }
}

#[test]
fn a_plugin_let_in_is_backed_or_shut_and_one_that_is_not_is_absent() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(how(tmp.path(), true, true), "absent");
    install(tmp.path());

    assert_eq!(how(tmp.path(), true, true), "backed");
    assert_eq!(how(tmp.path(), true, false), "shut");
    assert_eq!(how(tmp.path(), false, false), "absent");

    let package = tmp.path().join(PACKAGES).join("kanban-board");
    std::fs::write(package.join("notes/about.txt"), b"abouT").unwrap();
    assert_eq!(how(tmp.path(), true, true), "shut");
    std::fs::remove_dir_all(package).unwrap();
    assert_eq!(how(tmp.path(), true, true), "shut");

    let mut marks = Marks::default();
    marks.stop("kanban-board", crate::health::Fault::Silent);
    std::fs::write(tmp.path().join(HEALTH), marks.written()).unwrap();
    assert_eq!(how(tmp.path(), true, true), "absent");
}

#[test]
fn one_the_directory_withdrew_is_not_let_in_until_the_person_turns_it_on() {
    let tmp = tempfile::tempdir().unwrap();
    let installed = install(tmp.path());
    let directory = crate::directory::Directory {
        issued: 5,
        entries: Vec::new(),
        abouts: None,
        withdrawn: vec![crate::directory::Withdrawn {
            id: "kanban-board".to_owned(),
            versions: vec!["*".to_owned()],
            reason: crate::directory::Reason::Security,
            why: "It sent the titles of tasks away.".to_owned(),
            on: "2026-12-21".to_owned(),
        }],
    };
    let mut marks = Marks::default();
    assert!(marks.withdraw(&installed, &directory));
    let how_with = |marks: &Marks| {
        std::fs::write(tmp.path().join(HEALTH), marks.written()).unwrap();
        how(tmp.path(), true, true)
    };

    assert_eq!(how_with(&marks), "shut");
    assert!(let_in(tmp.path(), "kanban-board", SERVED, true, |_, _| true).is_none());
    marks.stop("kanban-board", crate::health::Fault::Silent);
    assert_eq!(how_with(&marks), "shut");
    assert!(marks.turn_on("kanban-board"));
    assert_eq!(how_with(&marks), "backed");
}

#[test]
fn one_made_for_an_api_no_longer_served_still_says_where_its_author_keeps_it() {
    let tmp = tempfile::tempdir().unwrap();
    let mut files = files();
    let old = MANIFEST.replace(r#""api":"1.0.0""#, r#""api":"0.9.0","gone":true"#);
    files.insert("manifest.json".to_owned(), old.into_bytes());
    let at = tmp.path().join(PACKAGES).join("kanban-board");
    std::fs::create_dir_all(at.join("notes")).unwrap();
    for (name, bytes) in &files {
        std::fs::write(at.join(name), bytes).unwrap();
    }
    let record = record_for("kanban-board", &files);

    assert!(package(tmp.path(), &record).is_none());
    assert_eq!(
        repository(tmp.path(), &record).as_deref(),
        Some("https://example.com/kanban")
    );

    std::fs::write(at.join("notes/about.txt"), b"changed").unwrap();
    assert_eq!(repository(tmp.path(), &record), None);
}

#[test]
fn a_plugin_went_when_the_person_turned_it_off_or_removed_it_and_not_otherwise() {
    for folder in [TURNED_OFF, REMOVED] {
        let tmp = tempfile::tempdir().unwrap();
        install(tmp.path());
        assert!(!went(tmp.path(), "kanban-board"), "{folder}");

        std::fs::create_dir_all(tmp.path().join(folder)).unwrap();
        std::fs::write(tmp.path().join(folder).join("kanban-board"), "").unwrap();

        assert!(went(tmp.path(), "kanban-board"), "{folder}");
        assert!(!went(tmp.path(), "agents"), "{folder}");
    }
}
