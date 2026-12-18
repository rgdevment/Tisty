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

fn manifest_text(id: &str, version: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"Kanban","version":"{version}","api":"1.0.0","permissions":[]}}"#
    )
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

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, true, cache.path());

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

    let (looked, judged) = installing(&entry, &bytes, true, cache.path());

    assert_eq!(said(&looked)["code"], "notDelivered");
    assert!(judged.is_none());
}

#[test]
fn a_package_of_another_size_is_not_delivered() {
    let bytes = package("kanban-board", "1.0.0");
    let mut entry = entry_for(&bytes);
    entry.size += 1;
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry, &bytes, true, cache.path());

    assert_eq!(said(&looked)["code"], "notDelivered");
    assert!(judged.is_none());
}

#[test]
fn a_package_with_another_id_is_not_the_one_named() {
    let bytes = package("other-board", "1.0.0");
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, true, cache.path());

    assert_eq!(said(&looked)["code"], "notThatOne");
    assert!(judged.is_none());
}

#[test]
fn a_package_with_another_version_is_not_the_one_named() {
    let bytes = package("kanban-board", "2.0.0");
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, true, cache.path());

    assert_eq!(said(&looked)["code"], "notThatOne");
    assert!(judged.is_none());
}

#[test]
fn bytes_that_are_not_a_zip_are_refused_after_the_hash_holds() {
    let bytes = b"not a zip at all".to_vec();
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, true, cache.path());

    assert_eq!(said(&looked)["kind"], "refused");
    assert!(judged.is_none());
}

#[test]
fn a_package_is_refused_while_community_plugins_are_off() {
    let bytes = package("kanban-board", "1.0.0");
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(&entry_for(&bytes), &bytes, false, cache.path());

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
        entries: vec![entry_named("agentes"), entry_named("kanban-board")],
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

    assert_eq!(ids(&shown), ["agentes"]);
    assert_eq!(shown["community"], false);
}

#[test]
fn with_the_community_on_everything_is_offered() {
    let shown = shelf_of(true);

    assert_eq!(ids(&shown), ["agentes", "kanban-board"]);
    assert_eq!(shown["community"], true);
}

#[test]
fn an_entry_is_official_when_its_id_is_reserved() {
    let shown = shelf_of(true);

    assert_eq!(shown["entries"][0]["official"], true);
    assert_eq!(shown["entries"][1]["official"], false);
}
