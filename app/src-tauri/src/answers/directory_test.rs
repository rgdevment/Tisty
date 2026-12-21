use super::*;
use tisty_plugin::directory::Shown as Asking;
use tisty_plugin::package::sha256;
use tisty_share_proto::identity::{Root, ShareKey};

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, body) in files {
        let at = out.len() as u32;
        let (crc, size, long) = (crc32(body), body.len() as u32, name.len() as u16);
        let mut common = Vec::new();
        common.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        common.extend_from_slice(&crc.to_le_bytes());
        common.extend_from_slice(&size.to_le_bytes());
        common.extend_from_slice(&size.to_le_bytes());
        common.extend_from_slice(&long.to_le_bytes());
        common.extend_from_slice(&[0, 0]);
        out.extend_from_slice(&[0x50, 0x4b, 3, 4]);
        out.extend_from_slice(&common);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(body);
        central.extend_from_slice(&[0x50, 0x4b, 1, 2, 20, 0]);
        central.extend_from_slice(&common);
        central.extend_from_slice(&[0; 10]);
        central.extend_from_slice(&at.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let start = out.len() as u32;
    let count = files.len() as u16;
    out.extend_from_slice(&central);
    out.extend_from_slice(&[0x50, 0x4b, 5, 6, 0, 0, 0, 0]);
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

fn manifest_with(id: &str, version: &str, license: &str, more: &str, permissions: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"Kanban","version":"{version}","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban",{license}"tisty":">=1.0.0","platforms":["windows"],"permissions":[{permissions}],"contributes":{{}}{more}}}"#
    )
}

fn manifest_text(id: &str, version: &str) -> String {
    manifest_with(id, version, r#""license":"MIT","#, "", "")
}

fn package(id: &str, version: &str) -> Vec<u8> {
    let manifest = manifest_text(id, version);
    zipped(&[("manifest.json", manifest.as_bytes()), ("app.js", b"x")])
}

fn entry_for(bytes: &[u8]) -> Entry {
    Entry {
        id: "kanban-board".to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        description: None,
        tags: Vec::new(),
        permissions: vec![Asking {
            id: "store.own".to_owned(),
            required: true,
        }],
        zip: "https://example.com/kanban.zip".to_owned(),
        sha256: sha256(bytes),
        size: bytes.len() as u64,
    }
}

fn said(looked: &Looked) -> serde_json::Value {
    serde_json::to_value(looked).unwrap()
}

#[test]
fn an_empty_cache_shows_no_directory() {
    let cache = tempfile::tempdir().unwrap();

    assert!(cached(cache.path()).is_none());
}

#[test]
fn a_cached_directory_signed_by_another_key_shows_nothing() {
    let cache = tempfile::tempdir().unwrap();
    let key = ShareKey::from_bytes(&[2; 32]);
    let at = jiff::Timestamp::from_second(1_000).unwrap();
    let certificate = Root::from_bytes(&[1; 32]).certify(&key.public(), at);
    let made = Directory {
        issued: 5,
        entries: vec![entry_for(b"x")],
        withdrawn: Vec::new(),
    };
    let sealed = tisty_plugin::directory::seal(&key, &certificate, &made).unwrap();
    std::fs::write(
        cache.path().join(CACHED),
        serde_json::to_vec(&sealed).unwrap(),
    )
    .unwrap();

    assert!(cached(cache.path()).is_none());
}

#[test]
fn a_cached_file_that_is_not_a_directory_shows_nothing() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(cache.path().join(CACHED), b"{}").unwrap();

    assert!(cached(cache.path()).is_none());
}

#[test]
fn a_delivered_package_is_judged_and_held() {
    let bytes = package("kanban-board", "1.0.0");
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, ROOTS, true, cache.path());

    let card = said(&looked);
    assert_eq!(card["kind"], "card");
    assert_eq!(card["id"], "kanban-board");
    assert_eq!(card["version"], "1.0.0");
    assert!(judged.is_some());
}

#[test]
fn a_package_with_the_wrong_hash_is_not_delivered() {
    let bytes = package("kanban-board", "1.0.0");
    let mut entry = entry_for(&bytes);
    entry.sha256 = "0".repeat(64);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry, &bytes, ROOTS, true, cache.path());

    assert_eq!(said(&looked)["code"], "notDelivered");
    assert!(judged.is_none());
}

#[test]
fn a_package_of_another_size_is_not_delivered() {
    let bytes = package("kanban-board", "1.0.0");
    let mut entry = entry_for(&bytes);
    entry.size += 1;
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry, &bytes, ROOTS, true, cache.path());

    assert_eq!(said(&looked)["code"], "notDelivered");
    assert!(judged.is_none());
}

#[test]
fn a_package_with_another_id_is_not_the_one_named() {
    let bytes = package("other-board", "1.0.0");
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, ROOTS, true, cache.path());

    assert_eq!(said(&looked)["code"], "notThatOne");
    assert!(judged.is_none());
}

#[test]
fn a_package_with_another_version_is_not_the_one_named() {
    let bytes = package("kanban-board", "2.0.0");
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, ROOTS, true, cache.path());

    assert_eq!(said(&looked)["code"], "notThatOne");
    assert!(judged.is_none());
}

#[test]
fn bytes_that_are_not_a_zip_are_refused_after_the_hash_holds() {
    let bytes = b"not a zip at all".to_vec();
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, ROOTS, true, cache.path());

    assert_eq!(said(&looked)["kind"], "refused");
    assert!(judged.is_none());
}

#[test]
fn a_package_is_refused_while_community_plugins_are_off() {
    let bytes = package("kanban-board", "1.0.0");
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, ROOTS, false, cache.path());

    assert_eq!(said(&looked)["kind"], "refused");
    assert!(judged.is_none());
}

#[test]
fn the_shelf_marks_what_is_installed() {
    let bytes = package("kanban-board", "1.0.0");
    let entry = entry_for(&bytes);

    let held = BTreeMap::from([("kanban-board".to_owned(), "0.9.0".to_owned())]);
    let shown = shelved(&entry, &held);
    let other = shelved(&entry, &BTreeMap::new());

    assert_eq!(shown.installed.as_deref(), Some("0.9.0"));
    assert_eq!(other.installed, None);
    assert_eq!(shown.permissions[0].class, "minimal");
}

#[test]
fn each_fault_has_a_code_the_window_knows() {
    assert_eq!(fault_code(&Fault::Broken), "directorySeal");
    assert_eq!(fault_code(&Fault::ForeignRoot), "directorySeal");
    assert_eq!(fault_code(&Fault::Unreadable), "directoryUnreadable");
    assert_eq!(
        fault_code(&Fault::BadEntry("x".to_owned())),
        "directoryUnreadable"
    );
    assert_eq!(
        fault_code(&Fault::Older { issued: 1, seen: 2 }),
        "directoryOlder"
    );
}

#[test]
fn a_kept_number_with_no_directory_is_what_was_seen() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(cache.path().join(SEEN), "5").unwrap();

    assert_eq!(seen(cache.path()), Some(5));
}

#[test]
fn rubbish_in_the_kept_number_is_ignored() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(cache.path().join(SEEN), "five").unwrap();

    assert_eq!(seen(cache.path()), None);
}

#[test]
fn nothing_kept_means_nothing_seen() {
    let cache = tempfile::tempdir().unwrap();

    assert_eq!(seen(cache.path()), None);
}

fn entry_named(id: &str) -> Entry {
    let mut one = entry_for(b"x");
    one.id = id.to_owned();
    one
}

fn shelf_of(community: bool) -> serde_json::Value {
    let cache = tempfile::tempdir().unwrap();
    let made = Directory {
        issued: 5,
        entries: vec![entry_named("agents"), entry_named("kanban-board")],
        withdrawn: Vec::new(),
    };
    serde_json::to_value(shelf("ready", Some(&made), community, cache.path())).unwrap()
}

fn ids(shelf: &serde_json::Value) -> Vec<&str> {
    shelf["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap())
        .collect()
}

#[test]
fn with_the_community_off_only_the_officials_are_offered() {
    let shown = shelf_of(false);

    assert_eq!(ids(&shown), ["agents"]);
    assert_eq!(shown["community"], false);
}

#[test]
fn with_the_community_on_everything_is_offered() {
    let shown = shelf_of(true);

    assert_eq!(ids(&shown), ["agents", "kanban-board"]);
    assert_eq!(shown["community"], true);
}

#[test]
fn an_entry_is_official_when_its_id_is_reserved() {
    let shown = shelf_of(true);

    assert_eq!(shown["entries"][0]["official"], true);
    assert_eq!(shown["entries"][1]["official"], false);
}

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

const RISKY: &str =
    r#"{"id":"network","why":"It needs it.","required":true,"hosts":["api.example.com"]}"#;

fn risky_files() -> Vec<(&'static str, Vec<u8>)> {
    let manifest = manifest_with("kanban-board", "1.0.0", r#""license":"MIT","#, "", RISKY);
    vec![
        ("manifest.json", manifest.into_bytes()),
        ("app.js", b"x".to_vec()),
    ]
}

pub(crate) fn zipped_owned(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let borrowed: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    zipped(&borrowed)
}

fn listed_by_directory() -> Vec<u8> {
    let files = risky_files();
    let contents = files
        .iter()
        .map(|(n, b)| ((*n).to_owned(), b.clone()))
        .collect();
    let bare = tisty_plugin::package::Package::from_contents(contents).unwrap();
    let parsed = tisty_plugin::manifest::read(bare.manifest()).unwrap();
    let key = ShareKey::from_bytes(&[2; 32]);
    let at = jiff::Timestamp::from_second(1_000).unwrap();
    let certificate = root(5).certify(&key.public(), at);
    let seal = tisty_plugin::trust::listed(&key, &certificate, &parsed, &bare).unwrap();
    let mut files = files;
    files.push((
        tisty_plugin::package::LISTING,
        serde_json::to_vec(&seal).unwrap(),
    ));
    zipped_owned(&files)
}

fn installed_under(
    bytes: &[u8],
    directory: u8,
) -> (Looked, Option<crate::answers::plugins::Judged>) {
    let (maker, directory) = (root(1).person().shown(), root(directory).person().shown());
    let cache = tempfile::tempdir().unwrap();
    installing(
        &entry_for(bytes),
        bytes,
        Roots {
            maker: &maker,
            directory: &directory,
        },
        true,
        cache.path(),
    )
}

#[test]
fn a_package_listed_by_the_directory_installs_as_listed_and_may_ask_a_risky_permission() {
    let bytes = listed_by_directory();

    let (looked, judged) = installed_under(&bytes, 5);

    let card = said(&looked);
    assert_eq!(card["kind"], "card");
    assert_eq!(card["provenance"], "listed");
    assert_eq!(card["required"][0]["class"], "risky");
    assert!(!card["warnedRequired"].is_null());
    assert!(judged.is_some());
}

#[test]
fn a_package_listed_by_another_directory_is_refused_as_a_bad_seal() {
    let bytes = listed_by_directory();

    let (looked, judged) = installed_under(&bytes, 6);

    assert_eq!(said(&looked)["code"], "seal");
    assert!(judged.is_none());
}

#[test]
fn the_same_package_without_a_listing_is_loose_and_over_the_ceiling() {
    let bytes = zipped_owned(&risky_files());

    let (looked, judged) = installed_under(&bytes, 5);

    assert_eq!(said(&looked)["code"], "overCeiling");
    assert!(judged.is_none());
}

fn refused_manifest(manifest: &str) -> (serde_json::Value, bool) {
    let bytes = zipped(&[("manifest.json", manifest.as_bytes()), ("app.js", b"x")]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, ROOTS, true, cache.path());

    (said(&looked), judged.is_none())
}

#[test]
fn a_package_whose_manifest_lacks_a_license_is_refused_as_missing_it() {
    let (looked, none) = refused_manifest(&manifest_with("kanban-board", "1.0.0", "", "", ""));

    assert_eq!(looked["code"], "missing");
    assert_eq!(looked["about"], "license");
    assert!(none);
}

#[test]
fn a_package_under_a_license_off_the_list_is_refused_naming_it() {
    let (looked, none) = refused_manifest(&manifest_with(
        "kanban-board",
        "1.0.0",
        r#""license":"Zlib","#,
        "",
        "",
    ));

    assert_eq!(looked["code"], "license");
    assert_eq!(looked["about"], "Zlib");
    assert!(none);
}

#[test]
fn a_package_that_uses_an_unknown_library_is_refused_naming_it() {
    let (looked, none) = refused_manifest(&manifest_with(
        "kanban-board",
        "1.0.0",
        r#""license":"MIT","#,
        r#","uses":["mermaid@11"]"#,
        "",
    ));

    assert_eq!(looked["code"], "library");
    assert_eq!(looked["about"], "mermaid@11");
    assert!(none);
}

#[test]
fn a_delivered_package_over_the_packed_limit_is_too_much() {
    let manifest = manifest_text("kanban-board", "1.0.0");
    let big = vec![b'x'; LIMITS.packed_bytes as usize];
    let bytes = zipped(&[("manifest.json", manifest.as_bytes()), ("big.bin", &big)]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, ROOTS, true, cache.path());

    assert!(bytes.len() as u64 > LIMITS.packed_bytes);
    assert_eq!(said(&looked)["code"], "tooMuch");
    assert!(judged.is_none());
}
