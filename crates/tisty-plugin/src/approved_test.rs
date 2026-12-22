use jiff::Timestamp;
use tisty_share_proto::identity::{Certificate, Root, ShareKey};

use super::*;
use crate::api::SERVED;
use crate::package::{LISTING, REVIEW};
use crate::record::{Grant, PACKAGES};
use crate::trust::{Level, listed, reviewed};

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

fn root(seed: u8) -> Root {
    Root::from_bytes(&[seed; 32])
}

fn signer(seed: u8) -> (ShareKey, Certificate) {
    let share = ShareKey::from_bytes(&[2; 32]);
    let since = Timestamp::from_second(1_000).unwrap();
    let certificate = root(seed).certify(&share.public(), since);
    (share, certificate)
}

fn files_of(id: &str) -> BTreeMap<String, Vec<u8>> {
    let mut files = files();
    let manifest = MANIFEST.replace("kanban-board", id);
    files.insert("manifest.json".to_owned(), manifest.into_bytes());
    files
}

fn sealed(id: &str, name: &str, seed: u8) -> BTreeMap<String, Vec<u8>> {
    let mut files = files_of(id);
    let bare = Package::from_contents(files.clone()).unwrap();
    let manifest = manifest::read(bare.manifest()).unwrap();
    let (share, certificate) = signer(seed);
    let seal = match name {
        LISTING => {
            serde_json::to_vec(&listed(&share, &certificate, &manifest, &bare).unwrap()).unwrap()
        }
        _ => serde_json::to_vec(
            &reviewed(&share, &certificate, Level::Reviewed, &manifest, &bare).unwrap(),
        )
        .unwrap(),
    };
    files.insert(name.to_owned(), seal);
    files
}

const MAKER: u8 = 1;
const DIRECTORY: u8 = 5;

fn stands(id: &str, files: &BTreeMap<String, Vec<u8>>, provenance: Provenance) -> bool {
    let package = Package::from_contents(files.clone()).unwrap();
    let manifest = manifest::read(package.manifest()).unwrap();
    let mut record = record_for(id, files);
    record.provenance = provenance;
    let maker = root(MAKER).person().shown();
    let other = root(7).person().shown();
    let directory = root(DIRECTORY).person().shown();
    backed(&record, &manifest, &package, &[&other, &maker], &directory)
}

#[test]
fn an_official_stands_on_a_review_of_any_of_the_makers_and_on_nothing_else() {
    let by_the_maker = sealed("agents", REVIEW, MAKER);
    assert!(stands("agents", &by_the_maker, Provenance::Reviewed));
    assert!(!stands(
        "agents",
        &by_the_maker,
        Provenance::ReviewedToChangeTisty
    ));

    for files in [
        files_of("agents"),
        sealed("agents", REVIEW, 9),
        sealed("agents", LISTING, DIRECTORY),
    ] {
        for provenance in [
            Provenance::Loose,
            Provenance::Listed,
            Provenance::Reviewed,
            Provenance::ReviewedToChangeTisty,
        ] {
            assert!(!stands("agents", &files, provenance), "{provenance:?}");
        }
    }
}

#[test]
fn a_seal_kept_with_a_community_plugin_has_to_hold_for_what_its_record_claims() {
    let listed = sealed("kanban-board", LISTING, DIRECTORY);
    assert!(stands("kanban-board", &listed, Provenance::Listed));
    assert!(!stands("kanban-board", &listed, Provenance::Reviewed));

    let reviewed = sealed("kanban-board", REVIEW, MAKER);
    assert!(stands("kanban-board", &reviewed, Provenance::Reviewed));

    for (name, seed) in [(LISTING, 9), (REVIEW, 9)] {
        let foreign = sealed("kanban-board", name, seed);
        assert!(!stands("kanban-board", &foreign, Provenance::Loose));
    }

    let mut changed = reviewed;
    changed.insert("notes/about.txt".to_owned(), b"abouT".to_vec());
    assert!(!stands("kanban-board", &changed, Provenance::Reviewed));
}

#[test]
fn a_community_plugin_that_kept_no_seal_stands_on_its_record() {
    let bare = files_of("kanban-board");
    for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        assert!(stands("kanban-board", &bare, provenance));
    }
}

#[test]
fn a_record_with_a_name_its_manifest_does_not_say_does_not_stand() {
    let files = files_of("kanban-board");
    let package = Package::from_contents(files.clone()).unwrap();
    let manifest = manifest::read(package.manifest()).unwrap();
    let mut record = record_for("kanban-board", &files);
    record.name = "Agents".to_owned();

    assert!(!backed(&record, &manifest, &package, &[], ""));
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
