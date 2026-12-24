use std::collections::BTreeMap;

use tisty_plugin::approved::DEEPEST;
use tisty_plugin::archive::LIMITS;
use tisty_plugin::manifest::{self, Reach};
use tisty_plugin::package::Package;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

use super::*;

const VIEW_MANIFEST: &str = r#"{"id":"ID","name":"Kanban","version":"1.0.0","api":"1.0.0",
    "description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
    "permissions":[{"id":"ui.views","why":"It needs it.","required":true}],
    "contributes":{"views":[{"id":"board","title":"Board","icon":"kanban","entry":"board.html"}]}}"#;

fn as_it_says(_: &Installed, _: &Package) -> bool {
    true
}

fn listed(cache: &Path) -> Vec<(Installed, Opened)> {
    super::listed(cache, &as_it_says)
}

fn may_draw_mermaid(cache: &Path, id: &str) -> bool {
    super::may_draw_mermaid(cache, id, &as_it_says)
}

fn manifest_for(id: &str) -> Vec<u8> {
    VIEW_MANIFEST.replace("ID", id).into_bytes()
}

fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    }
}

fn files_of(id: &str) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([
        ("manifest.json".to_owned(), manifest_for(id)),
        ("board.html".to_owned(), b"<p>board</p>".to_vec()),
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
        declared: vec![grant("ui.views")],
        granted: vec![grant("ui.views")],
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn write_package(cache: &Path, id: &str, files: &BTreeMap<String, Vec<u8>>) {
    let folder = cache.join(PACKAGES).join(id);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in files {
        std::fs::write(folder.join(name), bytes).unwrap();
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

fn install(cache: &Path, id: &str) -> Installed {
    let files = files_of(id);
    write_package(cache, id, &files);
    let record = record_for(id, &files);
    write_record(cache, id, &record);
    record
}

fn ids(cache: &Path) -> Vec<String> {
    listed(cache).into_iter().map(|(_, one)| one.id).collect()
}

#[test]
fn listed_returns_the_plugin_with_its_contributes_and_granted_ids() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install(tmp.path(), "kanban-board");

    let all = listed(tmp.path());

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].0, record);
    let expected = manifest::read(&manifest_for("kanban-board"))
        .unwrap()
        .contributes;
    assert_eq!(all[0].1.contributes, expected);
    assert_eq!(all[0].1.contributes.views.len(), 1);
    assert_eq!(all[0].1.name, "Kanban");
    assert_eq!(all[0].1.print, record.print);
    assert_eq!(all[0].1.granted, vec!["ui.views".to_owned()]);
}

#[test]
fn the_window_is_told_which_page_may_sleep_and_nothing_of_the_rest() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "sleepy-board");
    let said = String::from_utf8(manifest_for("awake-board")).unwrap();
    let mut files = files_of("awake-board");
    files.insert(
        "manifest.json".to_owned(),
        said.replacen('{', r#"{"awake":true,"#, 1).into_bytes(),
    );
    write_package(tmp.path(), "awake-board", &files);
    write_record(
        tmp.path(),
        "awake-board",
        &record_for("awake-board", &files),
    );

    let told: Vec<_> = listed(tmp.path())
        .iter()
        .map(|(_, one)| serde_json::to_value(one).unwrap().get("sleeps").cloned())
        .collect();

    assert_eq!(
        told,
        [false, true].map(|one| Some(serde_json::Value::Bool(one)))
    );
}

#[test]
fn a_changed_file_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    let page = tmp.path().join(PACKAGES).join("kanban-board/board.html");
    std::fs::write(page, b"<p>tampered</p>").unwrap();

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn an_extra_file_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    let extra = tmp.path().join(PACKAGES).join("kanban-board/extra.js");
    std::fs::write(extra, b"1").unwrap();

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_record_whose_stem_differs_from_its_id_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("kanban-board");
    write_package(tmp.path(), "kanban-board", &files);
    write_record(tmp.path(), "other", &record_for("kanban-board", &files));

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_malformed_id_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("Bad_Id");
    write_package(tmp.path(), "Bad_Id", &files);
    write_record(tmp.path(), "Bad_Id", &record_for("Bad_Id", &files));

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_record_whose_api_is_not_served_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    record.api = "9.0.0".to_owned();
    write_record(tmp.path(), "kanban-board", &record);

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_record_for_another_system_is_skipped() {
    use tisty_plugin::runs::{Here, Platform};
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    record.stated.platforms = vec![
        [Platform::Windows, Platform::Macos, Platform::Linux]
            .into_iter()
            .find(|one| Some(*one) != Here::now().system)
            .unwrap(),
    ];
    write_record(tmp.path(), "kanban-board", &record);

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_manifest_id_different_from_the_record_id_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("another-one");
    write_package(tmp.path(), "kanban-board", &files);
    write_record(
        tmp.path(),
        "kanban-board",
        &record_for("kanban-board", &files),
    );

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_grant_above_the_provenance_ceiling_is_dropped() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    record.granted.push(grant("docs.protect"));
    write_record(tmp.path(), "kanban-board", &record);

    let all = listed(tmp.path());

    assert_eq!(all[0].1.granted, vec!["ui.views".to_owned()]);
}

#[test]
fn what_the_person_left_off_is_listed_only_when_they_could_turn_it_on() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    for id in ["tasks.read", "docs.protect"] {
        record.declared.push(Grant {
            required: false,
            ..grant(id)
        });
    }
    write_record(tmp.path(), "kanban-board", &record);

    assert_eq!(listed(tmp.path())[0].1.off, vec!["tasks.read".to_owned()]);
}

#[test]
fn results_are_sorted_by_id() {
    let tmp = tempfile::tempdir().unwrap();
    for id in ["zeta", "alpha", "mid"] {
        install(tmp.path(), id);
    }

    assert_eq!(ids(tmp.path()), ["alpha", "mid", "zeta"]);
}

#[test]
fn a_missing_records_folder_lists_nothing() {
    let tmp = tempfile::tempdir().unwrap();

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_file_over_the_size_limit_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    let big = tmp.path().join(PACKAGES).join("kanban-board/big.bin");
    let file = std::fs::File::create(big).unwrap();
    file.set_len(LIMITS.file_bytes + 1).unwrap();

    assert!(listed(tmp.path()).is_empty());
}

#[test]
fn a_folder_nested_too_deep_leaves_the_plugin_out() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    let mut deep = tmp.path().join(PACKAGES).join("kanban-board");
    for _ in 0..=DEEPEST {
        deep.push("d");
    }
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("f.txt"), b"1").unwrap();

    assert!(listed(tmp.path()).is_empty());
}

fn install_with(cache: &Path, id: &str, extra: &[(&str, &str)]) {
    let mut files = files_of(id);
    for (path, text) in extra {
        files.insert((*path).to_owned(), text.as_bytes().to_vec());
    }
    let folder = cache.join(PACKAGES).join(id).join("locales");
    std::fs::create_dir_all(folder).unwrap();
    write_package(cache, id, &files);
    write_record(cache, id, &record_for(id, &files));
}

#[test]
fn a_plugin_without_locales_sends_none() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");

    let said = serde_json::to_value(&listed(tmp.path())[0].1).unwrap();

    assert!(said.get("locales").is_none(), "{said}");
}

#[test]
fn a_plugin_s_locales_reach_the_window_by_language() {
    let tmp = tempfile::tempdir().unwrap();
    install_with(
        tmp.path(),
        "kanban-board",
        &[(
            "locales/es.json",
            r#"{"name":"Tablero","views":{"board":"Tablero"}}"#,
        )],
    );

    let said = serde_json::to_value(&listed(tmp.path())[0].1).unwrap();

    assert_eq!(said["locales"]["es"]["name"], "Tablero");
    assert_eq!(said["locales"]["es"]["views"]["board"], "Tablero");
}

#[test]
fn a_language_that_does_not_read_is_left_out_and_the_plugin_opens() {
    let tmp = tempfile::tempdir().unwrap();
    install_with(
        tmp.path(),
        "kanban-board",
        &[
            ("locales/es.json", r#"{"views":{"ghost":"X"}}"#),
            ("locales/fr.json", r#"{"views":{"board":"Tableau"}}"#),
        ],
    );

    let all = listed(tmp.path());

    let tongues: Vec<&String> = all[0].1.locales.keys().collect();
    assert_eq!(tongues, ["fr"]);
}

#[test]
fn a_plugin_stopped_for_failing_stays_out_until_turned_on_again() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    install(tmp.path(), "calendar-view");
    let mut marks = tisty_plugin::health::Marks::default();
    marks.stop("kanban-board", tisty_plugin::health::Fault::Silent);
    std::fs::write(
        tmp.path().join(tisty_plugin::health::HEALTH),
        marks.written(),
    )
    .unwrap();

    assert_eq!(ids(tmp.path()), vec!["calendar-view".to_owned()]);
}

#[test]
fn a_plugin_hears_the_kinds_its_grants_name_once_each_and_nothing_else() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("kanban-board");
    write_package(tmp.path(), "kanban-board", &files);
    let mut record = record_for("kanban-board", &files);
    let hears = |kind: &str| Grant {
        id: "events.hear".to_owned(),
        required: true,
        reach: Reach::Event(kind.to_owned()),
        within: None,
    };
    record.granted = vec![
        grant("ui.views"),
        hears("tasks"),
        hears("links"),
        hears("tasks"),
        hears("calendar"),
        Grant {
            id: "tasks.read".to_owned(),
            required: true,
            reach: Reach::Event("docs".to_owned()),
            within: None,
        },
        grant("links.read"),
    ];
    write_record(tmp.path(), "kanban-board", &record);

    let all = listed(tmp.path());

    assert_eq!(all[0].1.hears, vec!["links".to_owned(), "tasks".to_owned()]);
}

#[test]
fn a_plugin_hears_only_of_what_it_may_read() {
    let hearing = |reads: &[&str]| {
        let mut record = record_for("kanban-board", &files_of("kanban-board"));
        let events = EVENTS.iter().map(|kind| Grant {
            id: HEAR.to_owned(),
            required: true,
            reach: Reach::Event((*kind).to_owned()),
            within: None,
        });
        record.granted = events.chain(reads.iter().map(|one| grant(one))).collect();
        heard(&record)
    };

    assert!(hearing(&[]).is_empty());
    assert!(hearing(&["ui.views"]).is_empty());
    assert_eq!(hearing(&["tasks.read"]), ["sync", "tasks"]);
    assert_eq!(hearing(&["docs.read"]), ["docs", "sync"]);
    assert_eq!(hearing(&["links.read"]), ["links", "sync"]);
    assert_eq!(hearing(&["agents.read"]), ["sync"]);
    assert_eq!(hearing(&["sync.read"]), ["sync"]);
}

#[test]
fn a_plugin_with_no_event_granted_hears_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");

    assert!(listed(tmp.path())[0].1.hears.is_empty());
}

#[test]
fn plugins_must_never_be_kept_in_the_cache_which_a_restore_empties_whole() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources: Vec<std::path::PathBuf> = std::fs::read_dir(&src)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.starts_with("plugin_") && name.ends_with(".rs") && !name.ends_with("_test.rs")
        })
        .collect();
    sources.push(src.join("answers").join("plugins.rs"));
    sources.push(src.join("answers").join("directory.rs"));
    sources.push(src.join("answers").join("document_types.rs"));
    sources.push(src.join("viewing").join("plugin_window.rs"));
    sources.push(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../crates/tisty-cli/src/mcp/plugin_guides.rs"),
    );
    assert!(sources.len() >= 5, "{sources:?}");

    let kept_in_the_cache: Vec<_> = sources
        .iter()
        .filter(|path| std::fs::read_to_string(path).unwrap().contains(".cache()"))
        .collect();

    assert!(
        kept_in_the_cache.is_empty(),
        "plugins, their records and their grants must live in Paths::plugins(), never in the cache: {kept_in_the_cache:?}"
    );
}

const THEMED_MANIFEST: &str = r##"{"id":"ID","name":"Kanban","version":"1.0.0","api":"1.0.0",
    "description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
    "permissions":[{"id":"ui.views","why":"It needs it.","required":true}],
    "contributes":{"views":[{"id":"board","title":"Board","icon":"kanban","entry":"board.html"}]},
    "theme":{
      "light":{"bg":"#FBF7F0","panel":"#f6f0e6","rail":"#f3ecdf","desk":"#ece3d3","sheet":"#fffdf8",
        "ink":"#2a2118","soft":"#57493a","faint":"#5f5241","accent":"#9a3412","accent-soft":"#9A341214"},
      "dark":{"bg":"#1d1a16","panel":"#221e19","rail":"#1a1714","desk":"#15120f","sheet":"#27221c",
        "ink":"#f3ece2","soft":"#c9bba8","faint":"#b0a28f","accent":"#f59e6b","accent-soft":"#f59e6b1c"}}}"##;

fn install_themed(cache: &Path, id: &str) -> Installed {
    let mut files = files_of(id);
    files.insert(
        "manifest.json".to_owned(),
        THEMED_MANIFEST.replace("ID", id).into_bytes(),
    );
    write_package(cache, id, &files);
    let record = record_for(id, &files);
    write_record(cache, id, &record);
    record
}

#[test]
fn a_plugin_with_a_theme_comes_back_with_it_painted_in_lowercase_hex() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install_themed(tmp.path(), "warm-theme");

    let open = opened(tmp.path(), &record, &as_it_says).expect("opens");

    let painted = open.theme.expect("theme");
    assert_eq!(painted.light.get("bg").map(String::as_str), Some("#fbf7f0"));
    assert_eq!(
        painted.light.get("accent-soft").map(String::as_str),
        Some("#9a341214")
    );
    assert_eq!(
        painted.dark.get("accent").map(String::as_str),
        Some("#f59e6b")
    );
    assert_eq!(painted.light.len(), 10);
    assert_eq!(painted.dark.len(), 10);
    for colour in painted.light.values().chain(painted.dark.values()) {
        assert!(colour.starts_with('#'), "{colour}");
        assert_eq!(colour, &colour.to_lowercase());
    }
    let sent = serde_json::to_value(&painted).unwrap();
    assert_eq!(sent["light"]["ink"], "#2a2118");
}

#[test]
fn a_plugin_without_a_theme_has_none_and_sends_no_field() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install(tmp.path(), "plain-one");

    let open = opened(tmp.path(), &record, &as_it_says).expect("opens");

    assert_eq!(open.theme, None);
    assert!(serde_json::to_value(&open).unwrap().get("theme").is_none());
}

#[test]
fn what_is_approved_now_follows_the_record_on_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    assert_eq!(record_now(tmp.path(), "kanban-board"), Some(record.clone()));

    record.linked = vec!["{home}/.claude/skills/**".to_owned()];
    write_record(tmp.path(), "kanban-board", &record);
    assert_eq!(record_now(tmp.path(), "kanban-board"), Some(record.clone()));

    record.granted.clear();
    write_record(tmp.path(), "kanban-board", &record);
    assert_eq!(
        record_now(tmp.path(), "kanban-board"),
        None,
        "it needs what was taken back"
    );

    std::fs::remove_file(tmp.path().join(RECORDS).join("kanban-board.json")).unwrap();
    assert_eq!(record_now(tmp.path(), "kanban-board"), None);
    assert_eq!(record_now(tmp.path(), "../kanban-board"), None);
}

#[test]
fn a_plugin_stopped_for_failing_or_kept_under_another_name_has_nothing_approved() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install(tmp.path(), "kanban-board");
    write_record(tmp.path(), "kanban-other", &record);
    assert_eq!(record_now(tmp.path(), "kanban-other"), None);

    let mut marks = crate::plugin_health::marks(tmp.path());
    marks.stop("kanban-board", tisty_plugin::health::Fault::Silent);
    std::fs::write(
        tmp.path().join(tisty_plugin::health::HEALTH),
        serde_json::to_vec(&marks).unwrap(),
    )
    .unwrap();
    assert_eq!(record_now(tmp.path(), "kanban-board"), None);
}

#[test]
fn the_approved_manifest_is_that_of_an_intact_package() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install(tmp.path(), "kanban-board");
    let manifest = approved_manifest(tmp.path(), &record).unwrap();
    assert_eq!(manifest.id, "kanban-board");
}

#[test]
fn the_approved_manifest_is_none_when_the_print_differs() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    record.print = "other".to_owned();
    assert!(approved_manifest(tmp.path(), &record).is_none());
}

#[test]
fn the_approved_manifest_is_none_when_the_package_is_missing() {
    let tmp = tempfile::tempdir().unwrap();
    let files = files_of("kanban-board");
    let record = record_for("kanban-board", &files);
    assert!(approved_manifest(tmp.path(), &record).is_none());
}

#[test]
fn a_record_is_read_as_it_is_now_and_one_being_written_keeps_what_was_held() {
    let dir = tempfile::tempdir().unwrap();
    let kept = install(dir.path(), "kanban-board");
    let at = dir.path().join(RECORDS).join("kanban-board.json");

    let mut off = kept.clone();
    off.granted.clear();
    write_record(dir.path(), "kanban-board", &off);
    assert_eq!(as_written(dir.path(), &kept), Some(off.clone()));

    for half in ["", "{\"id\": \"kanban-bo"] {
        std::fs::write(&at, half).unwrap();
        assert_eq!(as_written(dir.path(), &kept), Some(kept.clone()));
    }

    off.id = "another-board".to_owned();
    write_record(dir.path(), "kanban-board", &off);
    assert_eq!(as_written(dir.path(), &kept), Some(kept.clone()));

    std::fs::remove_file(&at).unwrap();
    assert_eq!(as_written(dir.path(), &kept), None);
}

fn install_as(cache: &Path, id: &str, provenance: Provenance) {
    let files = files_of(id);
    write_package(cache, id, &files);
    let mut record = record_for(id, &files);
    record.provenance = provenance;
    write_record(cache, id, &record);
}

fn ids_of(all: Vec<(Installed, Opened)>) -> Vec<String> {
    all.into_iter().map(|(record, _)| record.id).collect()
}

#[test]
fn with_community_off_only_the_official_plugins_are_let_open() {
    let tmp = tempfile::tempdir().unwrap();
    install_as(tmp.path(), "agents", Provenance::ReviewedToChangeTisty);
    install_as(tmp.path(), "kanban-board", Provenance::Loose);
    install_as(tmp.path(), "listed-board", Provenance::Listed);
    let all = listed(tmp.path());
    assert_eq!(all.len(), 3);
    let off: Vec<String> = let_open(listed(tmp.path()), false, &Spared::default(), &[])
        .into_iter()
        .map(|(record, _)| record.id)
        .collect();
    assert_eq!(off, vec!["agents".to_owned()]);
    let on: Vec<String> = let_open(all, true, &Spared::default(), &[])
        .into_iter()
        .map(|(record, _)| record.id)
        .collect();
    assert_eq!(
        on,
        vec![
            "agents".to_owned(),
            "kanban-board".to_owned(),
            "listed-board".to_owned()
        ]
    );
}

fn paused_settled(id: &str) -> Settled {
    let record = record_for(id, &files_of(id));
    Settled::Paused(tisty_plugin::update::Paused {
        record,
        asks: vec![grant("tasks.read")],
    })
}

#[test]
fn only_the_officials_settled_as_paused_are_given_as_paused() {
    let settled = vec![
        ("one", Ok(paused_settled("one"))),
        (
            "two",
            Ok(Settled::Refused(tisty_plugin::Refusal::ReservedId(
                "two".to_owned(),
            ))),
        ),
        ("three", Ok(Settled::Current)),
        ("four", Err("unreadable".to_owned())),
        ("five", Ok(paused_settled("five"))),
    ];

    assert_eq!(paused_of(&settled), ["one", "five"]);
}

#[test]
fn a_paused_official_is_left_out_and_the_rest_open() {
    let tmp = tempfile::tempdir().unwrap();
    install_as(tmp.path(), "brainsty", Provenance::ReviewedToChangeTisty);
    install(tmp.path(), "kanban-board");

    let kept = let_open(listed(tmp.path()), true, &Spared::default(), &["brainsty"]);

    assert_eq!(ids_of(kept), ["kanban-board"]);
}

#[test]
fn after_a_safe_start_only_officials_open_though_community_is_on() {
    let tmp = tempfile::tempdir().unwrap();
    install_as(tmp.path(), "brainsty", Provenance::ReviewedToChangeTisty);
    install(tmp.path(), "kanban-board");
    let spared = Spared {
        safe: true,
        without: Vec::new(),
    };

    let kept = let_open(listed(tmp.path()), true, &spared, &[]);

    assert_eq!(ids_of(kept), ["brainsty"]);
}

#[test]
fn an_official_left_out_stays_out_and_the_rest_open() {
    let tmp = tempfile::tempdir().unwrap();
    install_as(tmp.path(), "brainsty", Provenance::ReviewedToChangeTisty);
    install(tmp.path(), "kanban-board");
    let spared = Spared {
        safe: false,
        without: vec!["brainsty".to_owned()],
    };

    let kept = let_open(listed(tmp.path()), true, &spared, &[]);

    assert_eq!(ids_of(kept), ["kanban-board"]);
}

fn drawing_manifest(id: &str) -> Vec<u8> {
    let text = VIEW_MANIFEST
        .replace("ID", id)
        .replace("ui.views", "ui.blocks")
        .replace(
            r#""views":[{"id":"board","title":"Board","icon":"kanban","entry":"board.html"}]"#,
            r#""blocks":[{"language":"mermaid","title":"Diagram","entry":"board.html"}]"#,
        );
    text.into_bytes()
}

fn install_drawing(cache: &Path, id: &str, provenance: Provenance) -> Installed {
    let mut files = files_of(id);
    files.insert("manifest.json".to_owned(), drawing_manifest(id));
    files.insert(
        "locales/es.json".to_owned(),
        br#"{"blocks":{"mermaid":"Diagrama"}}"#.to_vec(),
    );
    std::fs::create_dir_all(cache.join(PACKAGES).join(id).join("locales")).unwrap();
    write_package(cache, id, &files);
    let mut record = record_for(id, &files);
    record.provenance = provenance;
    record.declared = vec![grant("ui.blocks")];
    record.granted = vec![grant("ui.blocks")];
    write_record(cache, id, &record);
    record
}

fn languages_of(one: &Opened) -> Vec<&str> {
    one.contributes
        .blocks
        .iter()
        .map(|block| block.language.as_str())
        .collect()
}

fn opened_ones(cache: &Path) -> Vec<(Installed, Opened)> {
    listed(cache)
}

#[test]
fn a_reviewed_plugin_draws_the_fence_spelled_out_as_mermaid_and_mmd_with_both_titles() {
    let tmp = tempfile::tempdir().unwrap();
    install_drawing(tmp.path(), "diagrams-one", Provenance::Reviewed);

    let all = opened_ones(tmp.path());

    assert_eq!(all.len(), 1, "{all:?}");
    assert!(all[0].1.draws_mermaid);
    assert_eq!(languages_of(&all[0].1), ["mermaid", "mmd"]);
    let titles = &all[0].1.locales["es"].blocks;
    assert_eq!(titles["mermaid"], "Diagrama");
    assert_eq!(titles["mmd"], "Diagrama");
}

#[test]
fn a_record_with_low_provenance_loses_the_block_on_opening() {
    for provenance in [Provenance::Loose, Provenance::Listed] {
        let tmp = tempfile::tempdir().unwrap();
        install_drawing(tmp.path(), "diagrams-one", provenance);

        let all = opened_ones(tmp.path());

        assert_eq!(all.len(), 1);
        assert!(!all[0].1.draws_mermaid, "{provenance:?}");
        assert!(all[0].1.contributes.blocks.is_empty(), "{provenance:?}");
        assert!(!may_draw_mermaid(tmp.path(), "diagrams-one"));
    }
}

#[test]
fn a_reviewed_plugin_that_is_installed_may_draw_it_and_one_that_is_not_may_not() {
    let tmp = tempfile::tempdir().unwrap();
    install_drawing(tmp.path(), "diagrams-one", Provenance::Reviewed);
    install(tmp.path(), "kanban-board");

    assert!(may_draw_mermaid(tmp.path(), "diagrams-one"));
    assert!(!may_draw_mermaid(tmp.path(), "kanban-board"));
    assert!(!may_draw_mermaid(tmp.path(), "absent"));
}

#[test]
fn a_reviewed_plugin_without_its_blocks_granted_does_not_draw_it() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install_drawing(tmp.path(), "diagrams-one", Provenance::Reviewed);
    record.declared[0].required = false;
    record.granted.clear();
    write_record(tmp.path(), "diagrams-one", &record);

    let all = opened_ones(tmp.path());

    assert!(!all[0].1.draws_mermaid);
    assert!(all[0].1.contributes.blocks.is_empty());
}

fn two_drawing(cache: &Path) -> Vec<(Installed, Opened)> {
    install_drawing(cache, "diagrams-a", Provenance::Reviewed);
    install_drawing(cache, "diagrams-b", Provenance::Reviewed);
    opened_ones(cache)
}

fn drawn_keeping(
    cache: &Path,
    all: &mut [(Installed, Opened)],
    chosen: Option<&str>,
) -> Vec<String> {
    let mut kept = Vec::new();
    drawn_by_one(cache, all, chosen, &as_it_says, |first| {
        kept.push(first.to_owned());
        true
    });
    kept
}

fn drawers(all: &[(Installed, Opened)]) -> Vec<&str> {
    all.iter()
        .filter(|(_, one)| !one.contributes.blocks.is_empty())
        .map(|(record, _)| record.id.as_str())
        .collect()
}

#[test]
fn two_that_claim_it_and_nobody_chose_leave_it_to_none() {
    let tmp = tempfile::tempdir().unwrap();
    let mut all = two_drawing(tmp.path());

    let kept = drawn_keeping(tmp.path(), &mut all, None);

    assert!(kept.is_empty());
    assert!(drawers(&all).is_empty());
    assert!(all.iter().all(|(_, one)| one.draws_mermaid));
}

#[test]
fn the_only_claimant_never_takes_it_without_the_person_choosing() {
    let tmp = tempfile::tempdir().unwrap();
    install_drawing(tmp.path(), "diagrams-a", Provenance::Reviewed);
    for chosen in [None, Some("gone-for-good")] {
        let mut all = opened_ones(tmp.path());

        let kept = drawn_keeping(tmp.path(), &mut all, chosen);

        assert!(kept.is_empty(), "{chosen:?}");
        assert!(drawers(&all).is_empty(), "{chosen:?}");
        assert!(all[0].1.draws_mermaid);
    }
}

#[test]
fn tistys_own_takes_it_the_first_time_beside_another_that_claims_it() {
    let tmp = tempfile::tempdir().unwrap();
    install_drawing(tmp.path(), "diagrams", Provenance::ReviewedToChangeTisty);
    install_drawing(tmp.path(), "another-one", Provenance::Reviewed);
    let mut all = opened_ones(tmp.path());

    let kept = drawn_keeping(tmp.path(), &mut all, None);

    assert_eq!(kept, ["diagrams"]);
    assert_eq!(drawers(&all), ["diagrams"]);
}

#[test]
fn the_first_to_draw_it_leaves_it_as_code_when_it_could_not_be_kept() {
    let tmp = tempfile::tempdir().unwrap();
    install_drawing(tmp.path(), "diagrams", Provenance::ReviewedToChangeTisty);
    let mut all = opened_ones(tmp.path());

    drawn_by_one(tmp.path(), &mut all, None, &as_it_says, |_| false);

    assert!(drawers(&all).is_empty());
    assert!(all[0].1.draws_mermaid);
}

#[test]
fn turning_on_a_second_reviewed_plugin_does_not_take_the_fence_from_the_first() {
    let tmp = tempfile::tempdir().unwrap();
    let mut all = two_drawing(tmp.path());

    let kept = drawn_keeping(tmp.path(), &mut all, Some("diagrams-b"));

    assert!(kept.is_empty());
    assert_eq!(drawers(&all), ["diagrams-b"]);
}

#[test]
fn removing_the_drawer_hands_the_fence_to_nobody_by_itself() {
    let tmp = tempfile::tempdir().unwrap();
    two_drawing(tmp.path());
    std::fs::remove_file(tmp.path().join(RECORDS).join("diagrams-a.json")).unwrap();
    let mut all = opened_ones(tmp.path());

    let kept = drawn_keeping(tmp.path(), &mut all, Some("diagrams-a"));

    assert!(kept.is_empty());
    assert!(drawers(&all).is_empty());
}

#[test]
fn the_drawer_stopped_leaves_the_fence_as_code() {
    let tmp = tempfile::tempdir().unwrap();
    two_drawing(tmp.path());
    let mut open: Vec<_> = opened_ones(tmp.path())
        .into_iter()
        .filter(|(record, _)| record.id == "diagrams-b")
        .collect();

    let kept = drawn_keeping(tmp.path(), &mut open, Some("diagrams-a"));

    assert!(kept.is_empty());
    assert!(drawers(&open).is_empty());
}

#[test]
fn a_plugin_that_is_not_the_drawer_keeps_the_rest_of_its_blocks() {
    let tmp = tempfile::tempdir().unwrap();
    let mut all = two_drawing(tmp.path());
    all[0]
        .1
        .contributes
        .blocks
        .push(tisty_plugin::contributes::Block {
            language: "diagrams-a".to_owned(),
            title: "Own".to_owned(),
            entry: "board.html".to_owned(),
            window: None,
            picture: None,
            starter: None,
        });

    drawn_keeping(tmp.path(), &mut all, Some("diagrams-b"));

    assert_eq!(languages_of(&all[0].1), ["diagrams-a"]);
    assert_eq!(languages_of(&all[1].1), ["mermaid", "mmd"]);
}

#[test]
fn a_plugin_that_does_not_draw_it_sends_no_draws_mermaid_field() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    install_drawing(tmp.path(), "diagrams-a", Provenance::Reviewed);

    let said: Vec<_> = opened_ones(tmp.path())
        .iter()
        .map(|(_, one)| serde_json::to_value(one).unwrap())
        .collect();

    assert!(said[1].get("drawsMermaid").is_none(), "{said:?}");
    assert_eq!(said[0]["drawsMermaid"], true);
    assert_eq!(said[0]["provenance"], "reviewed");
}

fn forced(cache: &Path, approved: &Approved, drawer: Option<&str>) -> Vec<String> {
    in_force(cache, approved, drawer, true, &as_it_says)
        .into_iter()
        .map(|one| one.id)
        .collect()
}

#[test]
fn only_the_plugins_the_main_window_has_open_are_in_force() {
    let tmp = tempfile::tempdir().unwrap();
    let kept = install(tmp.path(), "kanban-board");
    install(tmp.path(), "kanban-other");
    let approved = Approved::default();
    assert!(forced(tmp.path(), &approved, None).is_empty());

    assert!(approved.open(kept));

    assert_eq!(forced(tmp.path(), &approved, None), ["kanban-board"]);
}

#[test]
fn a_plugin_closed_in_the_main_window_is_no_longer_in_force() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install(tmp.path(), "kanban-board");
    let approved = Approved::default();
    assert!(approved.open(record));
    approved.close("kanban-board");

    assert!(forced(tmp.path(), &approved, None).is_empty());
}

#[test]
fn what_is_in_force_leaves_the_mermaid_fence_to_its_one_drawer() {
    let tmp = tempfile::tempdir().unwrap();
    let approved = Approved::default();
    for record in [
        install_drawing(tmp.path(), "diagrams-a", Provenance::Reviewed),
        install_drawing(tmp.path(), "diagrams-b", Provenance::Reviewed),
    ] {
        assert!(approved.open(record));
    }
    let blocks = |chosen: Option<&str>| -> Vec<(String, usize)> {
        in_force(tmp.path(), &approved, chosen, true, &as_it_says)
            .into_iter()
            .map(|one| (one.id, one.contributes.blocks.len()))
            .collect()
    };

    assert_eq!(
        blocks(None),
        [("diagrams-a".into(), 0), ("diagrams-b".into(), 0)]
    );
    assert_eq!(
        blocks(Some("diagrams-b")),
        [("diagrams-a".into(), 0), ("diagrams-b".into(), 2)]
    );
}

#[test]
fn while_the_window_draws_mermaid_no_plugin_claims_it_nor_is_kept_for_it() {
    let tmp = tempfile::tempdir().unwrap();
    install_drawing(tmp.path(), "diagrams", Provenance::ReviewedToChangeTisty);
    let others = |all: &[(Installed, Opened)]| all[0].1.contributes.views.len();
    let mut all = opened_ones(tmp.path());
    let before = others(&all);

    shared_out(
        tmp.path(),
        &mut all,
        Some("diagrams"),
        false,
        &as_it_says,
        |_| panic!("kept one"),
    );

    assert!(!all[0].1.draws_mermaid);
    assert!(languages_of(&all[0].1).is_empty());
    assert!(all[0].1.contributes.create.is_empty());
    assert_eq!(others(&all), before);

    let mut kept = None;
    let mut all = opened_ones(tmp.path());
    shared_out(tmp.path(), &mut all, None, true, &as_it_says, |first| {
        kept = Some(first.to_owned());
        true
    });

    assert_eq!(kept.as_deref(), Some("diagrams"));
    assert_eq!(languages_of(&all[0].1), ["mermaid", "mmd"]);
}

#[test]
fn working_out_what_is_in_force_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let record = install_drawing(tmp.path(), "diagrams-a", Provenance::Reviewed);
    let approved = Approved::default();
    assert!(approved.open(record));
    let before = listing(tmp.path());

    forced(tmp.path(), &approved, Some("diagrams-a"));

    assert_eq!(listing(tmp.path()), before);
}

fn listing(root: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                all.push((path.clone(), std::fs::read(path).unwrap()));
            }
        }
    }
    all.sort();
    all
}

#[test]
fn a_plugin_is_named_in_the_tongue_asked_for_else_in_english_else_as_its_manifest_says() {
    let cache = tempfile::tempdir().unwrap();
    install(cache.path(), "kanban");
    let (_, mut open) = listed(cache.path()).pop().unwrap();
    let said = |name: Option<&str>| locale::Said {
        name: name.map(str::to_owned),
        ..locale::Said::default()
    };

    assert_eq!(open.named_in("es"), "Kanban");

    open.locales.insert("es".to_owned(), said(Some("Tablero")));
    assert_eq!(open.named_in("es"), "Tablero");
    assert_eq!(open.named_in("fr"), "Kanban");

    open.locales.insert("en".to_owned(), said(Some("Board")));
    assert_eq!(open.named_in("es"), "Tablero");
    assert_eq!(open.named_in("fr"), "Board");

    open.locales.insert("es".to_owned(), said(None));
    assert_eq!(open.named_in("es"), "Board");
}

#[test]
fn a_level_raised_by_hand_in_the_record_opens_nothing_and_the_rest_open_the_same() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");
    install_as(tmp.path(), "raised-board", Provenance::Reviewed);
    install_as(tmp.path(), "listed-board", Provenance::Listed);
    install_as(tmp.path(), "agents", Provenance::ReviewedToChangeTisty);
    install_as(tmp.path(), "brainsty", Provenance::Loose);
    install_drawing(tmp.path(), "diagrams-one", Provenance::Reviewed);
    let backs = crate::plugin_bundled::backs_at(tmp.path());

    let open = ids_of(super::listed(tmp.path(), &backs));

    assert_eq!(open, ["kanban-board"]);
    assert!(may_draw_mermaid(tmp.path(), "diagrams-one"));
    assert!(!super::may_draw_mermaid(tmp.path(), "diagrams-one", &backs));
}

#[test]
fn what_is_opened_names_the_hash_of_every_file_of_its_package() {
    let tmp = tempfile::tempdir().unwrap();
    install(tmp.path(), "kanban-board");

    let (_, open) = listed(tmp.path()).remove(0);

    let hash = tisty_plugin::package::sha256(b"<p>board</p>");
    assert_eq!(open.files.get("board.html"), Some(&hash));
    assert_eq!(open.files.len(), 2);
    assert!(serde_json::to_value(&open).unwrap().get("files").is_none());
}

#[test]
fn a_plugin_made_for_another_major_version_of_the_api_does_not_open() {
    let tmp = tempfile::tempdir().unwrap();
    let mut record = install(tmp.path(), "kanban-board");
    record.api = "2.0.0".to_owned();
    write_record(tmp.path(), "kanban-board", &record);

    assert!(listed(tmp.path()).is_empty());
    assert!(record_now(tmp.path(), "kanban-board").is_none());
}

#[test]
fn a_plugin_the_directory_withdrew_stays_out_until_turned_on_again() {
    let tmp = tempfile::tempdir().unwrap();
    let kanban = install(tmp.path(), "kanban-board");
    install(tmp.path(), "calendar-view");
    let directory = tisty_plugin::directory::Directory {
        issued: 5,
        entries: Vec::new(),
        abouts: None,
        withdrawn: vec![tisty_plugin::directory::Withdrawn {
            id: "kanban-board".to_owned(),
            versions: vec!["*".to_owned()],
            reason: tisty_plugin::directory::Reason::Security,
            why: "It sent the titles of tasks away.".to_owned(),
            on: "2026-12-21".to_owned(),
        }],
    };
    let installed = vec![kanban];

    let paused =
        crate::plugin_health::withdrawn(tmp.path(), installed.clone(), &directory).unwrap();

    assert_eq!(paused, installed);
    assert_eq!(ids(tmp.path()), ["calendar-view"]);
    assert!(record_now(tmp.path(), "kanban-board").is_none());
    assert!(crate::plugin_health::cleared(tmp.path(), "kanban-board").unwrap());
    assert_eq!(ids(tmp.path()), ["calendar-view", "kanban-board"]);
    assert!(record_now(tmp.path(), "kanban-board").is_some());
}
