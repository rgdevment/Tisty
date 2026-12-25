use super::*;
use crate::plugin_samples::{Samples, samples};
use tisty_plugin::directory::Shown as Asking;
use tisty_plugin::package::sha256;
use tisty_plugin::runs::Platform;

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

pub(crate) fn zipped_owned(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let borrowed: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    zipped(&borrowed)
}

fn manifest_with(id: &str, version: &str, license: &str, more: &str, permissions: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"Kanban","version":"{version}","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban",{license}"tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{permissions}],"contributes":{{}}{more}}}"#
    )
}

fn manifest_text(id: &str, version: &str) -> String {
    manifest_with(id, version, r#""license":"MIT","#, "", "")
}

fn package(id: &str, version: &str) -> Vec<u8> {
    let manifest = manifest_text(id, version);
    zipped(&[("manifest.json", manifest.as_bytes()), ("app.js", b"x")])
}

fn release_for(bytes: &[u8]) -> Release {
    Release {
        version: "1.0.0".to_owned(),
        on: "2026-12-24".to_owned(),
        api: "1.0.0".to_owned(),
        tisty: ">=1.0.0".to_owned(),
        platforms: ["windows", "macos", "linux"].map(str::to_owned).to_vec(),
        permissions: vec![Asking {
            id: "store.own".to_owned(),
            required: true,
        }],
        zip: "https://example.com/kanban.zip".to_owned(),
        sha256: sha256(bytes),
        size: bytes.len() as u64,
        print: "b".repeat(64),
    }
}

fn entry_of(id: &str, versions: Vec<Release>) -> Entry {
    Entry {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        description: None,
        author: "Ana".to_owned(),
        categories: Vec::new(),
        keywords: Vec::new(),
        locales: std::collections::BTreeMap::new(),
        versions,
    }
}

fn directory_of(entries: Vec<Entry>) -> Directory {
    Directory {
        issued: 5,
        entries,
        withdrawn: Vec::new(),
        abouts: None,
    }
}

fn mac(version: &str) -> Here {
    Here {
        version: version.parse().unwrap(),
        system: Some(Platform::Macos),
    }
}

impl Samples {
    fn keyring(&self, home: &Path) -> Keyring {
        self.keyring_of("list", home)
    }

    fn keyring_of(&self, list: &str, home: &Path) -> Keyring {
        Keyring::with(home, Some(&self.roots), Some(&self.signed[list]), ISSUED)
    }
}

const ISSUED: u64 = 1_800_000_000;

fn nobody() -> Keyring {
    Keyring::with(Path::new(""), None, None, ISSUED)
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
fn a_cached_file_that_is_not_a_directory_shows_nothing() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(cache.path().join(CACHED), b"{}").unwrap();

    assert!(cached(cache.path()).is_none());
}

#[test]
fn a_package_with_the_wrong_hash_is_not_delivered() {
    let bytes = package("kanban-board", "1.0.0");
    let mut release = release_for(&bytes);
    release.sha256 = "0".repeat(64);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(
        "kanban-board",
        &release,
        &bytes,
        b"{}",
        &nobody(),
        true,
        cache.path(),
    );

    assert_eq!(said(&looked)["code"], "notDelivered");
    assert!(judged.is_none());
}

#[test]
fn a_package_of_another_size_is_not_delivered() {
    let bytes = package("kanban-board", "1.0.0");
    let mut release = release_for(&bytes);
    release.size += 1;
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(
        "kanban-board",
        &release,
        &bytes,
        b"{}",
        &nobody(),
        true,
        cache.path(),
    );

    assert_eq!(said(&looked)["code"], "notDelivered");
    assert!(judged.is_none());
}

#[test]
fn bytes_that_are_not_a_zip_are_refused_after_the_hash_holds() {
    let bytes = b"not a zip at all".to_vec();
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(
        "kanban-board",
        &release_for(&bytes),
        &bytes,
        b"{}",
        &nobody(),
        true,
        cache.path(),
    );

    assert_eq!(said(&looked)["kind"], "refused");
    assert!(judged.is_none());
}

#[test]
fn a_package_is_refused_while_community_plugins_are_off() {
    let bytes = package("kanban-board", "1.0.0");
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(
        "kanban-board",
        &release_for(&bytes),
        &bytes,
        b"{}",
        &nobody(),
        false,
        cache.path(),
    );

    assert_eq!(said(&looked)["kind"], "refused");
    assert!(judged.is_none());
}

fn recorded_as(provenance: &str) -> Installed {
    serde_json::from_value(serde_json::json!({
        "id": "kanban-board", "name": "Mine", "version": "0.9.0", "api": "1.0.0", "print": "abc",
        "provenance": provenance, "declared": [], "granted": []
    }))
    .unwrap()
}

#[test]
fn the_shelf_marks_what_is_installed() {
    let all = directory_of(vec![entry_of("kanban-board", vec![release_for(b"x")])]);
    let shown_with =
        |held: Vec<Installed>| shelved(&all, &all.entries[0], &held, &mac("1.61.0"), "en").unwrap();

    let here = |provenance| vec![recorded_as(provenance)];
    let shown = shown_with(here("listed"));
    let from_a_file = shown_with(here("loose"));
    let none = shown_with(Vec::new());

    let told = |one: &Shelved| (one.installed.clone(), one.another.clone());
    assert_eq!(told(&shown), (Some("0.9.0".to_owned()), None));
    assert_eq!(told(&from_a_file), (None, Some("Mine".to_owned())));
    assert_eq!(told(&none), (None, None));
    assert_eq!(shown.permissions[0].class, "minimal");
}

#[test]
fn each_fault_has_a_code_the_window_knows() {
    assert_eq!(fault_code(&Fault::Broken), "directorySeal");
    assert_eq!(fault_code(&Fault::NoKey), "directorySeal");
    assert_eq!(fault_code(&Fault::Expired), "directoryExpired");
    assert_eq!(fault_code(&Fault::Ahead), "directoryAhead");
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

fn entry_named(id: &str) -> Entry {
    entry_of(id, vec![release_for(b"x")])
}

fn two_versions(changed: fn(&mut Release)) -> Directory {
    let mut newest = Release {
        version: "2.0.0".to_owned(),
        zip: "https://example.com/kanban-2.zip".to_owned(),
        ..release_for(b"y")
    };
    changed(&mut newest);
    directory_of(vec![entry_of(
        "kanban-board",
        vec![release_for(b"x"), newest],
    )])
}

fn shown_and_taken(directory: &Directory) -> (serde_json::Value, serde_json::Value) {
    let here = mac("1.61.0");
    let shown = shelved(directory, &directory.entries[0], &[], &here, "en");
    let taken = match offered(directory, "kanban-board", &here).unwrap() {
        Ok(release) => release.version.into(),
        Err(refused) => said(&refused)["code"].clone(),
    };
    (serde_json::to_value(shown).unwrap(), taken)
}

#[test]
fn the_shelf_shows_the_version_that_installs_and_what_kept_the_newest_back() {
    let (shown, taken) = shown_and_taken(&two_versions(|_| ()));
    assert_eq!(
        (&shown["version"], &shown["opens"]),
        (&"2.0.0".into(), &true.into())
    );
    assert_eq!(shown["newest"], serde_json::Value::Null);
    assert_eq!(taken, "2.0.0");

    let (shown, taken) = shown_and_taken(&two_versions(|one| one.tisty = ">=1.62.0".to_owned()));
    assert_eq!(
        (&shown["version"], &shown["opens"]),
        (&"1.0.0".into(), &true.into())
    );
    assert_eq!(
        shown["newest"],
        serde_json::json!({ "version": "2.0.0", "code": "tistyOther", "about": "1.62.0" })
    );
    assert_eq!(taken, "1.0.0");
}

#[test]
fn one_with_no_version_for_this_computer_is_still_shown_with_its_newest_and_why() {
    let mut all = two_versions(|one| one.api = "2.0.0".to_owned());
    all.entries[0].versions[0].platforms = vec!["windows".to_owned()];

    let (shown, taken) = shown_and_taken(&all);

    assert_eq!(
        (&shown["version"], &shown["opens"]),
        (&"2.0.0".into(), &false.into())
    );
    assert_eq!(
        shown["newest"],
        serde_json::json!({ "version": "2.0.0", "code": "apiAhead", "about": "2.0.0" })
    );
    assert_eq!(taken, "apiAhead");
}

#[test]
fn a_newest_version_that_was_withdrawn_says_so_beside_the_one_before() {
    let mut all = two_versions(|_| ());
    all.entries[0].versions.truncate(1);
    all.withdrawn = serde_json::from_value(serde_json::json!([{
        "id": "kanban-board", "versions": ["2.0.0"], "reason": "author",
        "why": "It lost what was written.", "on": "2026-12-21"
    }]))
    .unwrap();

    let (shown, taken) = shown_and_taken(&all);

    assert_eq!(
        shown["newest"],
        serde_json::json!({ "version": "2.0.0", "code": "withdrawn", "about": null })
    );
    assert_eq!(taken, "1.0.0");
}

#[test]
fn what_the_directory_no_longer_names_is_not_installed() {
    assert!(offered(&directory_of(Vec::new()), "kanban-board", &mac("1.61.0")).is_none());
}

fn shelf_of(community: bool) -> serde_json::Value {
    let cache = tempfile::tempdir().unwrap();
    let made = directory_of(vec![entry_named("ana-board"), entry_named("kanban-board")]);
    serde_json::to_value(shelf("ready", Some(&made), community, cache.path(), "en")).unwrap()
}

#[test]
fn an_entry_is_told_in_the_persons_language_and_found_by_its_other_words_too() {
    let cache = tempfile::tempdir().unwrap();
    let mut one = entry_named("kanban-board");
    one.categories = vec!["planning".to_owned()];
    one.keywords = vec!["board".to_owned()];
    one.locales = serde_json::from_value(serde_json::json!({
        "es": { "name": "Tablero", "description": "Tus tareas en columnas.", "keywords": ["columnas"] }
    }))
    .unwrap();
    let made = directory_of(vec![one]);

    let said = serde_json::to_value(shelf("ready", Some(&made), true, cache.path(), "es")).unwrap();

    let one = &said["entries"][0];
    assert_eq!(one["name"], "Tablero");
    assert_eq!(one["description"], "Tus tareas en columnas.");
    assert_eq!(one["keywords"], serde_json::json!(["columnas"]));
    assert_eq!(one["also"], serde_json::json!(["Kanban", "board"]));
    assert_eq!(one["categories"], serde_json::json!(["planning"]));
    assert_eq!(one["author"], "Ana");
    assert_eq!(one["on"], "2026-12-24");
}

#[test]
fn the_long_texts_kept_are_read_only_while_they_are_the_ones_the_directory_names() {
    let cache = tempfile::tempdir().unwrap();
    let bytes = br#"{"kanban-board":{"about":"Columns."}}"#;
    let named = abouts::Named {
        url: "https://example.com/abouts.json".to_owned(),
        sha256: sha256(bytes),
        size: bytes.len() as u64,
    };
    assert!(abouts_kept(cache.path(), &named).is_none());

    let at = cache.path().join(CACHED_ABOUTS);
    std::fs::write(&at, bytes).unwrap();
    let kept = abouts_kept(cache.path(), &named).unwrap();
    assert_eq!(kept.of("kanban-board", "es"), Some("Columns."));
    let told = |id: &str, community| abouts_for(id, community, cache.path(), &named).is_some();
    assert!(told("kanban-board", true));
    assert!(!told("kanban-board", false));
    assert!(told("diary", false));

    std::fs::write(&at, br#"{"kanban-board":{"about":"Changed."}}"#).unwrap();
    assert!(abouts_kept(cache.path(), &named).is_none());
}

fn ids(shelf: &serde_json::Value) -> Vec<&str> {
    shelf["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap())
        .collect()
}

fn refused_manifest(manifest: &str) -> (serde_json::Value, bool) {
    let bytes = zipped(&[("manifest.json", manifest.as_bytes()), ("app.js", b"x")]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = installing(
        "kanban-board",
        &release_for(&bytes),
        &bytes,
        b"{}",
        &nobody(),
        true,
        cache.path(),
    );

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

    let (looked, judged) = installing(
        "kanban-board",
        &release_for(&bytes),
        &bytes,
        b"{}",
        &nobody(),
        true,
        cache.path(),
    );

    assert!(bytes.len() as u64 > LIMITS.packed_bytes);
    assert_eq!(said(&looked)["code"], "tooMuch");
    assert!(judged.is_none());
}

#[test]
fn nothing_is_offered_until_the_community_is_turned_on() {
    let (off, on) = (shelf_of(false), shelf_of(true));

    assert!(ids(&off).is_empty());
    assert_eq!(off["community"], false);
    assert_eq!(ids(&on), ["ana-board", "kanban-board"]);
    assert_eq!(on["community"], true);
}

#[test]
fn a_signed_index_is_kept_and_read_again_from_what_was_kept() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());

    let took = taken(
        &samples.index("list", "index"),
        home.path(),
        &mut samples.keyring(home.path()),
    );

    assert_eq!(took.unwrap().issued, ISSUED);
    let again = cached_by(home.path(), &samples.keyring(home.path())).unwrap();
    assert_eq!(again.entries[0].id, "kanban-board");
    assert!(cached_by(home.path(), &Keyring::with(home.path(), None, None, ISSUED)).is_none());
}

#[test]
fn an_index_older_than_the_one_kept_is_refused_and_changes_nothing() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let take = |name| {
        taken(
            &samples.index("list", name),
            home.path(),
            &mut samples.keyring(home.path()),
        )
    };
    take("index-later").unwrap();

    assert_eq!(take("index").unwrap_err(), "directoryOlder");
    assert_eq!(take("index-of-2100").unwrap_err(), "directoryAhead");
    assert_eq!(take("listed").unwrap_err(), "directorySeal");
    let kept = cached_by(home.path(), &samples.keyring(home.path())).unwrap();
    assert_eq!(kept.issued, ISSUED + 100);
}

#[test]
fn a_leaked_key_is_dropped_even_when_the_index_beside_the_news_is_its_own() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    taken(
        &samples.index("list", "index-later"),
        home.path(),
        &mut samples.keyring(home.path()),
    )
    .unwrap();

    let took = taken(
        &samples.index("rotated", "index-later"),
        home.path(),
        &mut samples.keyring(home.path()),
    );

    assert_eq!(took.unwrap_err(), "directorySeal");
    let keyring = samples.keyring(home.path());
    assert!(cached_by(home.path(), &keyring).is_none());
    let leaked = samples.community.print().unwrap();
    assert!(keyring.trust().keys.unwrap().has_revoked(&leaked));
    let next = taken(
        &samples.index("rotated", "index-again"),
        home.path(),
        &mut samples.keyring(home.path()),
    );
    assert_eq!(next.unwrap().issued, ISSUED + 50);
}

fn installed_with(seal: &str) -> (Looked, Option<crate::answers::plugins::Judged>) {
    installed_as(seal, true, |_, _| ())
}

fn installed_as(
    seal: &str,
    community: bool,
    named: impl FnOnce(&mut String, &mut Release),
) -> (Looked, Option<crate::answers::plugins::Judged>) {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let manifest = manifest_text("kanban-board", "1.0.0");
    let bytes = zipped(&[("manifest.json", manifest.as_bytes()), ("app.js", b"x")]);
    let (mut id, mut release) = ("kanban-board".to_owned(), release_for(&bytes));
    named(&mut id, &mut release);
    installing(
        &id,
        &release,
        &bytes,
        &samples.seal(seal),
        &samples.keyring(home.path()),
        community,
        home.path(),
    )
}

#[test]
fn a_package_installs_as_its_seal_says() {
    for provenance in ["listed", "reviewed"] {
        let (looked, judged) = installed_with(provenance);

        let card = said(&looked);
        assert_eq!(card["kind"], "card");
        assert_eq!(card["id"], "kanban-board");
        assert_eq!(card["version"], "1.0.0");
        assert_eq!(card["provenance"], provenance);
        assert!(judged.is_some());
    }
}

#[test]
fn a_card_from_the_directory_tells_the_account_beside_the_name_its_author_wrote() {
    let mut entry = entry_named("kanban-board");
    entry.author = "ana-gh".to_owned();
    let directory = directory_of(vec![entry]);
    let told = |list: Option<&Directory>| {
        let card = said(&with_its_account(installed_with("listed").0, list));
        (card["author"].clone(), card["account"].clone())
    };

    assert_eq!(told(Some(&directory)), ("Ana".into(), "ana-gh".into()));
    assert_eq!(told(Some(&directory_of(vec![]))).1, serde_json::Value::Null);
    assert_eq!(told(None).1, serde_json::Value::Null);

    let (own, _) = own_with("brainsty", "own", "naming-officials", true);
    let list = directory_of(vec![entry_named("brainsty")]);
    let card = said(&with_its_account(own, Some(&list)));
    assert_eq!(card["account"], serde_json::Value::Null);
}

#[test]
fn a_seal_that_holds_lets_nothing_in_while_community_plugins_are_off() {
    for seal in ["listed", "reviewed"] {
        let (looked, judged) = installed_as(seal, false, |_, _| ());

        assert_eq!(said(&looked)["code"], "communityOff", "{seal}");
        assert!(judged.is_none(), "{seal}");
    }
}

#[test]
fn a_package_of_another_id_or_version_is_not_the_one_named_however_well_it_is_sealed() {
    let another: [fn(&mut String, &mut Release); 2] = [
        |id, _| *id = "other-board".to_owned(),
        |_, release| release.version = "2.0.0".to_owned(),
    ];
    for named in another {
        let (looked, judged) = installed_as("listed", true, named);

        assert_eq!(said(&looked)["code"], "notThatOne");
        assert!(judged.is_none());
    }
}

#[test]
fn a_package_from_the_directory_is_never_taken_without_a_seal_that_holds() {
    for seal in ["listed-ed25519", "not-its-own", "index", "posing"] {
        let (looked, judged) = installed_with(seal);

        assert_eq!(said(&looked)["code"], "seal", "{seal}");
        assert!(judged.is_none(), "{seal}");
    }
}

#[test]
fn updating_the_directory_pauses_an_installed_one_withdrawn_for_security_once_and_tells_its_name() {
    let cache = tempfile::tempdir().unwrap();
    let records = cache.path().join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    let record = serde_json::json!({
        "id": "kanban-board", "name": "Kanban", "version": "1.0.0", "api": "1.0.0", "print": "abc",
        "provenance": "listed", "declared": [], "granted": []
    });
    std::fs::write(records.join("kanban-board.json"), record.to_string()).unwrap();
    let directory: Directory = serde_json::from_value(serde_json::json!({
        "issued": 5, "entries": [], "withdrawn": [{
            "id": "kanban-board", "versions": ["*"], "reason": "security",
            "why": "It sent the titles of tasks away.", "on": "2026-12-21"
        }]
    }))
    .unwrap();
    let names = || -> Vec<String> {
        let paused = withdrawn(cache.path(), &directory).unwrap();
        paused.into_iter().map(|one| one.name).collect()
    };
    let installed = || super::super::plugins::installed(cache.path()).remove(0);

    shelf("ready", Some(&directory), true, cache.path(), "en");
    assert!(!crate::plugin_health::marks(cache.path()).keeps_out(&installed()));

    assert_eq!(names(), ["Kanban"]);
    assert!(crate::plugin_health::marks(cache.path()).keeps_out(&installed()));
    assert!(names().is_empty());

    assert!(crate::plugin_health::cleared(cache.path(), "kanban-board").unwrap());
    assert!(names().is_empty());
    assert!(!crate::plugin_health::marks(cache.path()).keeps_out(&installed()));
}

fn laid_here(cache: &Path, version: &str, author: &str) {
    let manifest =
        manifest_text("kanban-board", version).replace("\"Ana\"", &format!("\"{author}\""));
    let at = cache
        .join(tisty_plugin::record::PACKAGES)
        .join("kanban-board");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("manifest.json"), manifest).unwrap();
    std::fs::write(at.join("app.js"), b"x").unwrap();
    let print = tisty_plugin::approved::laid(&at).unwrap().print();
    let records = cache.join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    let record = serde_json::json!({
        "id": "kanban-board", "name": "Kanban", "version": version, "api": "1.0.0", "print": print,
        "provenance": "listed", "declared": [], "granted": []
    });
    std::fs::write(records.join("kanban-board.json"), record.to_string()).unwrap();
}

fn delivered_over(cache: &Path, seal: &str) -> Looked {
    let samples = samples();
    let manifest = manifest_text("kanban-board", "1.0.0");
    let bytes = zipped(&[("manifest.json", manifest.as_bytes()), ("app.js", b"x")]);
    let release = release_for(&bytes);
    let (seal, keyring) = (samples.seal(seal), samples.keyring(cache));
    installing(
        "kanban-board",
        &release,
        &bytes,
        &seal,
        &keyring,
        true,
        cache,
    )
    .0
}

#[test]
fn a_newer_one_from_the_directory_is_told_and_takes_the_place_of_the_one_installed() {
    let cache = tempfile::tempdir().unwrap();
    laid_here(cache.path(), "0.9.0", "Ana");
    let bytes = package("kanban-board", "1.0.0");
    let directory = directory_of(vec![entry_of("kanban-board", vec![release_for(&bytes)])]);

    let told = serde_json::to_value(newest(cache.path(), &directory, true, &Here::now())).unwrap();
    assert_eq!(told[0]["id"], "kanban-board");
    assert_eq!(told[0]["version"], "1.0.0");

    let card = said(&delivered_over(cache.path(), "listed"));
    assert_eq!(card["kind"], "card");
    assert_eq!(card["replaces"], "0.9.0");

    laid_here(cache.path(), "1.0.0", "Ana");
    assert!(newest(cache.path(), &directory, true, &Here::now()).is_empty());
}

#[test]
fn one_from_the_directory_never_takes_the_place_of_one_from_a_file_with_the_same_id() {
    let cache = tempfile::tempdir().unwrap();
    let records = cache.path().join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    let mine = serde_json::to_vec(&recorded_as("loose")).unwrap();
    std::fs::write(records.join("kanban-board.json"), mine).unwrap();

    let told = said(&delivered_over(cache.path(), "listed"));

    assert_eq!(told["code"], "anotherHere");
    assert_eq!(told["about"], "Mine");
}

#[test]
fn one_sealed_with_another_key_or_by_another_author_takes_nobodys_place() {
    let cache = tempfile::tempdir().unwrap();
    laid_here(cache.path(), "0.9.0", "Ana");
    assert_eq!(
        said(&delivered_over(cache.path(), "not-its-own"))["code"],
        "seal"
    );

    laid_here(cache.path(), "0.9.0", "Leo");
    let other = said(&delivered_over(cache.path(), "listed"));
    assert_eq!(other["code"], "otherAuthor");
    assert_eq!(other["about"], "Ana");
}

#[test]
fn tistys_own_are_offered_with_no_directory_in_the_language_of_the_person() {
    use crate::plugin_bundled::{CARRIED, backed_by, settle_one, tests::carried};

    let (resources, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::rename(carried(), resources.path().join(CARRIED)).unwrap();
    settle_one(
        &resources.path().join(CARRIED),
        cache.path(),
        "diary",
        backed_by(),
    )
    .unwrap();

    let all = serde_json::to_value(own(resources.path(), "es", cache.path())).unwrap();

    let all = all.as_array().unwrap();
    let ids: Vec<&str> = all.iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(ids, OFFICIALS);
    let diary = all.iter().find(|one| one["id"] == "diary").unwrap();
    assert_eq!(diary["name"], "Diario");
    assert_eq!(diary["official"], true);
    assert_eq!(diary["installed"], diary["version"]);
    let brainsty = all.iter().find(|one| one["id"] == "brainsty").unwrap();
    assert!(brainsty["installed"].is_null());
    assert!(!brainsty["permissions"].as_array().unwrap().is_empty());
}

fn own_with(
    id: &str,
    seal: &str,
    list: &str,
    community: bool,
) -> (Looked, Option<crate::answers::plugins::Judged>) {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let bytes = package(id, "1.0.0");
    installing(
        id,
        &release_for(&bytes),
        &bytes,
        &samples.seal(seal),
        &samples.keyring_of(list, home.path()),
        community,
        home.path(),
    )
}

#[test]
fn one_of_tistys_own_installs_by_its_key_with_the_mark_and_without_the_switch() {
    for community in [true, false] {
        let (looked, judged) = own_with("brainsty", "own", "naming-officials", community);

        let card = said(&looked);
        assert_eq!(card["kind"], "card", "{card}");
        assert_eq!(card["official"], true);
        assert_eq!(card["provenance"], "reviewedToChangeTisty");
        assert!(judged.is_some());
    }
}

#[test]
fn no_other_key_puts_a_package_under_an_id_of_tistys_nor_its_key_under_another() {
    for (id, seal, list, code) in [
        ("brainsty", "posing", "naming-officials", "seal"),
        ("brainsty", "posing", "list", "seal"),
        ("brainsty", "own-listed", "naming-officials", "seal"),
        ("brainsty", "own", "list", "seal"),
        ("brainsty", "own", "officials-rotated", "sealRevoked"),
        (
            "kanban-board",
            "own-over-another",
            "naming-officials",
            "seal",
        ),
        ("kanban-board", "own-over-another", "list", "seal"),
    ] {
        for community in [true, false] {
            let (looked, judged) = own_with(id, seal, list, community);
            assert_eq!(said(&looked)["code"], code, "{id} {seal} {list}");
            assert!(judged.is_none());
        }
    }
}

fn installed_own(cache: &Path, id: &str, version: &str) {
    let records = cache.join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    let record = serde_json::json!({
        "id": id, "name": id, "version": version, "api": "1.0.0", "print": "abc",
        "provenance": tisty_plugin::trust::Provenance::ReviewedToChangeTisty, "declared": [], "granted": []
    });
    std::fs::write(records.join(format!("{id}.json")), record.to_string()).unwrap();
}

#[test]
fn with_the_community_off_only_tistys_own_are_shown_and_looked_for() {
    let cache = tempfile::tempdir().unwrap();
    laid_here(cache.path(), "0.9.0", "Ana");
    installed_own(cache.path(), "brainsty", "0.9.0");
    let made = directory_of(vec![entry_named("kanban-board"), entry_named("brainsty")]);
    let shown = |community| {
        let shelf = shelf("ready", Some(&made), community, cache.path(), "en");
        serde_json::to_value(shelf).unwrap()
    };
    let ahead = |community| {
        let all = newest(cache.path(), &made, community, &mac("1.61.0"));
        all.into_iter().map(|one| one.id).collect::<Vec<_>>()
    };

    assert_eq!(ids(&shown(false)), ["brainsty"]);
    assert_eq!(shown(false)["entries"][0]["official"], true);
    assert_eq!(shown(false)["entries"][0]["installed"], "0.9.0");
    assert_eq!(ids(&shown(true)), ["kanban-board", "brainsty"]);
    assert_eq!(shown(true)["entries"][0]["official"], false);
    assert_eq!(ahead(false), ["brainsty"]);
    assert_eq!(ahead(true), ["brainsty", "kanban-board"]);
}

#[test]
fn one_of_tistys_own_is_shown_once_and_from_wherever_it_is_newer() {
    let one = |id: &str, version: &str, carried: bool| Shelved {
        id: id.to_owned(),
        name: if carried { "Diario" } else { "Diary" }.to_owned(),
        version: version.to_owned(),
        on: None,
        description: None,
        author: "Ana".to_owned(),
        categories: Vec::new(),
        keywords: Vec::new(),
        also: Vec::new(),
        official: OFFICIALS.contains(&id),
        carried,
        permissions: Vec::new(),
        installed: None,
        another: None,
        opens: version != "9.0.0",
        newest: None,
    };
    let told = |own: Vec<Shelved>, index: Vec<Shelved>| {
        let all = merged(own, index).into_iter();
        all.map(|one| (one.id, one.name, one.version, one.carried))
            .collect::<Vec<_>>()
    };
    let row = |id: &str, name: &str, version: &str, carried| {
        (id.to_owned(), name.to_owned(), version.to_owned(), carried)
    };

    for (there, version, carried) in [
        ("1.10.0", "1.10.0", false),
        ("1.9.0", "1.9.0", true),
        ("1.8.0", "1.9.0", true),
        ("9.0.0", "1.9.0", true),
    ] {
        assert_eq!(
            told(
                vec![one("diary", "1.9.0", true)],
                vec![
                    one("kanban-board", "1.0.0", false),
                    one("diary", there, false)
                ],
            ),
            [
                row("diary", "Diario", version, carried),
                row("kanban-board", "Diary", "1.0.0", false),
            ],
            "{there}"
        );
    }
    let alone = told(
        Vec::new(),
        vec![one("a-board", "1.0.0", false), one("diary", "1.0.0", false)],
    );
    assert_eq!(alone[0].0, "diary");
}

#[test]
fn one_of_tistys_own_withdrawn_from_the_index_waits_for_the_person_and_is_paused_once() {
    let cache = tempfile::tempdir().unwrap();
    installed_own(cache.path(), "brainsty", "1.0.0");
    let mut made = directory_of(vec![entry_named("brainsty")]);
    made.withdrawn = serde_json::from_value(serde_json::json!([{
        "id": "brainsty", "versions": ["*"], "reason": "security",
        "why": "It says so.", "on": "2026-12-21"
    }]))
    .unwrap();

    let keeps_out = || {
        let record = super::super::plugins::installed(cache.path()).remove(0);
        crate::plugin_health::marks(cache.path()).keeps_out(&record)
    };
    assert_eq!(withdrawn(cache.path(), &made).unwrap().len(), 1);
    assert!(keeps_out());
    assert!(crate::plugin_health::cleared(cache.path(), "brainsty").unwrap());
    assert!(!keeps_out());
    assert!(withdrawn(cache.path(), &made).unwrap().is_empty());
}

#[test]
fn the_long_text_of_one_of_tistys_own_is_the_one_of_the_version_shown() {
    use crate::plugin_bundled::tests::{carried, resources_with};
    let resources = resources_with(carried());
    let long = || serde_json::from_str(r#"{"brainsty":{"about":"Of the index."}}"#).ok();
    let offered = |version: &str| {
        let release = Release {
            version: version.to_owned(),
            ..release_for(b"x")
        };
        offered_version(
            &directory_of(vec![entry_of("brainsty", vec![release])]),
            "brainsty",
        )
    };
    let told = |version: &str| {
        let offered = offered(version);
        assert!(offered.is_some());
        about_of("brainsty", "en", Some(&resources), offered.as_ref(), long).unwrap()
    };
    let own = own_about(&resources);

    assert_eq!(told("99.0.0"), "Of the index.");
    assert_eq!(told("0.0.1"), own);
    let bare = about_of("brainsty", "en", Some(&resources), None, long);
    assert_eq!(bare.unwrap(), own);
    let newer = offered("99.0.0");
    let missing = about_of("brainsty", "en", Some(&resources), newer.as_ref(), || None);
    assert_eq!(missing.unwrap(), own);
    let another = about_of("kanban-board", "en", Some(&resources), newer.as_ref(), long);
    assert_eq!(another, None);
}

fn own_about(resources: &Path) -> String {
    let (manifest, locales) = crate::plugin_bundled::carried(resources, "brainsty").unwrap();
    let said = locale::about(&locales, manifest.about.as_deref(), "en");
    said.unwrap().to_owned()
}

#[test]
fn with_the_community_off_one_of_another_is_refused_before_anything_of_it_is_fetched() {
    let entries = ["kanban-board", "brainsty"].map(entry_named).to_vec();
    let browsing = Browsing::default();
    kept(&browsing, Some(directory_of(entries)));
    let asked = |id: &str, community| match picked(&browsing, id, community) {
        Ok(Ok(release)) => release.version,
        Ok(Err(refused)) => said(&refused)["code"].as_str().unwrap().to_owned(),
        Err(why) => why.code.to_owned(),
    };

    assert_eq!(asked("kanban-board", false), "communityOff");
    assert_eq!(asked("not-in-the-list", false), "communityOff");
    assert_eq!(asked("BRAINSTY", false), "communityOff");
    assert_eq!(asked("brainsty", false), "1.0.0");
    assert_eq!(asked("diary", false), "lookAgain");
    assert_eq!(asked("kanban-board", true), "1.0.0");
}

#[test]
fn a_package_of_another_under_the_entry_of_one_of_tistys_own_never_goes_in() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let bytes = package("kanban-board", "1.0.0");
    for (seal, list) in [("listed", "list"), ("reviewed", "naming-officials")] {
        let (looked, judged) = installing(
            "brainsty",
            &release_for(&bytes),
            &bytes,
            &samples.seal(seal),
            &samples.keyring_of(list, home.path()),
            false,
            home.path(),
        );
        assert_eq!(said(&looked)["code"], "notThatOne", "{seal}");
        assert!(judged.is_none());
    }
}

#[test]
fn an_address_with_nothing_there_is_told_apart_from_having_no_network() {
    use reqwest::StatusCode;
    assert!(absent(StatusCode::NOT_FOUND));
    assert!(absent(StatusCode::GONE));
    for other in [
        StatusCode::OK,
        StatusCode::FORBIDDEN,
        StatusCode::BAD_GATEWAY,
    ] {
        assert!(!absent(other), "{other}");
    }
}

#[test]
fn a_list_not_published_yet_is_an_answer_and_no_network_is_a_refusal() {
    assert!(published::<()>(Err(ABSENT)).unwrap().is_none());
    assert!(published(Ok(())).unwrap().is_some());
    assert_eq!(published::<()>(Err("offline")).unwrap_err().code, "offline");
}

#[test]
fn a_community_plugin_the_list_withdrew_is_named_only_with_the_community_on() {
    let cache = tempfile::tempdir().unwrap();
    laid_here(cache.path(), "0.9.0", "Ana");
    installed_own(cache.path(), "brainsty", "0.9.0");
    let all = crate::answers::plugins::installed(cache.path());
    let told = |community| {
        let mut ids: Vec<_> = told_of(&all, community)
            .map(|one| one.id.as_str())
            .collect();
        ids.sort_unstable();
        ids
    };

    assert_eq!(told(false), ["brainsty"]);
    assert_eq!(told(true), ["brainsty", "kanban-board"]);
}
