use tisty_plugin::bridge::FREE;

use super::*;

const TASKS: &str = r#"{"id":"tasks.read","required":true,"why":"List them."}"#;
const COMMANDS: &str = r#"{"id":"ui.commands","required":true,"why":"Add one."}"#;
const VIEWS: &str = r#"{"id":"ui.views","required":true,"why":"Show them."}"#;

fn manifest(id: &str, permissions: &[&str], platforms: &str, contributes: &str) -> Vec<u8> {
    format!(
        r#"{{"id":"{id}","name":"Open","version":"1.2.3","api":"1.0.0","description":"Lists tasks.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/open","license":"MIT","tisty":">=1.0.0","platforms":[{platforms}],"permissions":[{}],"contributes":{contributes}}}"#,
        permissions.join(",")
    )
    .into_bytes()
}

const PAGES: &str = r#"{"commands":[{"id":"add","title":"Add"}],"views":[{"id":"open","title":"Open","icon":"list","entry":"view.html"}]}"#;

fn folder(files: &[(&str, &[u8])]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, bytes) in files {
        let at = dir.path().join(name);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, bytes).unwrap();
    }
    dir
}

fn good(id: &str, permissions: &[&str], platforms: &str) -> tempfile::TempDir {
    let said = manifest(id, permissions, platforms, PAGES);
    folder(&[
        ("manifest.json", &said),
        ("index.html", b"<html></html>"),
        ("view.html", b"<html></html>"),
        ("view.js", b"x"),
    ])
}

fn all_systems() -> &'static str {
    r#""windows","macos","linux""#
}

fn refused(dir: &tempfile::TempDir) -> String {
    told(dir.path(), From::Community)
        .err()
        .expect("the package is refused")
}

#[test]
fn a_good_package_is_told_with_its_id_and_its_pages() {
    let dir = good("open-tasks", &[TASKS, COMMANDS, VIEWS], all_systems());
    let said = told(dir.path(), From::Community).unwrap();

    assert_eq!(said.id, "open-tasks");
    assert_eq!(said.version, "1.2.3");
    assert_eq!(said.license, "MIT");
    assert_eq!(said.entries, ["index.html", "view.html"]);
    assert_eq!(said.most, LIMITS.packed_bytes);
    assert!(said.weight > 0 && said.weight < said.most);
    let asked: Vec<_> = said.permissions.iter().map(|one| one.id).collect();
    assert_eq!(asked, ["tasks.read", "ui.commands", "ui.views"]);
}

#[test]
fn each_file_is_told_with_the_headers_it_is_served_with() {
    let dir = good("open-tasks", &[COMMANDS, VIEWS], all_systems());
    let said = told(dir.path(), From::Community).unwrap();
    let paths: Vec<_> = said.headers.keys().map(String::as_str).collect();

    assert_eq!(
        paths,
        ["index.html", "manifest.json", "view.html", "view.js"]
    );
    for sent in said.headers.values() {
        assert!(sent["Content-Security-Policy"].contains(OWN));
        assert_eq!(sent["X-Content-Type-Options"], "nosniff");
    }
    assert_eq!(
        said.headers["view.js"]["Content-Type"],
        "text/javascript; charset=utf-8"
    );
}

#[test]
fn a_nested_file_is_named_with_forward_slashes() {
    let said = manifest(
        "open-tasks",
        &[COMMANDS],
        all_systems(),
        r#"{"commands":[{"id":"add","title":"Add"}]}"#,
    );
    let dir = folder(&[
        ("manifest.json", &said),
        ("index.html", b"<html></html>"),
        ("locales/en.json", br#"{}"#),
    ]);

    assert!(
        told(dir.path(), From::Community)
            .unwrap()
            .headers
            .contains_key("locales/en.json")
    );
}

#[test]
fn the_methods_are_told_with_the_permissions_that_open_them() {
    let dir = good("open-tasks", &[TASKS, COMMANDS, VIEWS], all_systems());
    let said = told(dir.path(), From::Community).unwrap();

    assert_eq!(said.methods["tasks.list"], ["tasks.read"]);
    assert_eq!(said.methods["ui.leave"], ["ui.views"]);
    assert_eq!(said.methods["block.update"], ["blocks.write"]);
    assert!(said.methods["permissions.check"].is_empty());
    let all = METHODS.len() + WINDOW_METHODS.len() + FREE.len();
    assert_eq!(said.methods.len(), all);
}

#[test]
fn a_call_that_needs_a_second_permission_is_told_with_it() {
    let dir = good("open-tasks", &[TASKS, COMMANDS, VIEWS], all_systems());
    let said = told(dir.path(), From::Community).unwrap();

    let expected = [
        ("agents.listSessions", "tasks.read"),
        ("card.copyPath", "ui.copy"),
        ("docs.listBlocks", "ui.blocks"),
        ("tasks.listNotes", "tasks.read"),
        ("tasks.listRecords", "tasks.read"),
    ];
    for (name, id) in expected {
        assert_eq!(said.also[name], [id], "{name}");
    }
    let rest = said
        .also
        .iter()
        .filter(|(name, _)| expected.iter().all(|(one, _)| one != name));
    for (name, ids) in rest {
        assert!(name.starts_with("agents."), "{name}");
        assert_eq!(ids, &["docs.read"], "{name}");
    }
}

#[test]
fn a_permission_only_part_of_a_call_needs_is_told_apart_from_what_it_always_needs() {
    let dir = good("open-tasks", &[TASKS, COMMANDS, VIEWS], all_systems());
    let said = told(dir.path(), From::Community).unwrap();

    assert_eq!(said.may["docs.moveEntry"], ["tasks.write"]);
    assert_eq!(said.may["agents.getHook"], ["platform.wsl"]);
    assert!(!said.also.contains_key("docs.moveEntry"));
    assert!(!said.may.contains_key("tasks.create"));
}

#[test]
fn any_linked_permission_opens_check_and_ask_with_the_least_first() {
    let dir = good("open-tasks", &[COMMANDS, VIEWS], all_systems());
    let said = told(dir.path(), From::Community).unwrap();

    for name in ["linked.check", "linked.ask"] {
        assert_eq!(said.methods[name], LINKED, "{name}");
    }
    assert_eq!(said.methods["linked.list"], ["linked.read"]);
    assert_eq!(said.methods["linked.propose"], ["linked.write"]);
}

#[test]
fn a_risky_required_permission_is_told_and_not_refused() {
    let network =
        r#"{"id":"network.fetch","required":true,"why":"Fetch.","hosts":["api.example.com"]}"#;
    let dir = good("open-tasks", &[network, COMMANDS, VIEWS], all_systems());
    let said = told(dir.path(), From::Community).unwrap();
    let asked = said
        .permissions
        .iter()
        .find(|one| one.id == "network.fetch")
        .unwrap();

    assert!(asked.required);
    assert_eq!(asked.class, Class::Risky);
}

#[test]
fn a_permission_this_tisty_does_not_offer_is_refused_even_as_optional() {
    let dir = good(
        "open-tasks",
        &[
            r#"{"id":"share.folio","required":false,"why":"Later."}"#,
            COMMANDS,
            VIEWS,
        ],
        all_systems(),
    );

    assert!(refused(&dir).contains("share.folio"));
}

#[test]
fn a_plugin_for_any_one_system_is_still_judged() {
    for system in ["windows", "macos", "linux"] {
        let dir = good("open-tasks", &[COMMANDS, VIEWS], &format!(r#""{system}""#));

        assert_eq!(
            told(dir.path(), From::Community).unwrap().id,
            "open-tasks",
            "{system}"
        );
    }
}

#[test]
fn a_reserved_id_is_refused() {
    for id in RESERVED_IDS {
        let dir = good(id, &[COMMANDS, VIEWS], all_systems());
        assert!(refused(&dir).contains(id), "{id}");
    }
}

#[test]
fn one_of_tistys_own_is_judged_when_it_is_said_to_be_one() {
    const CRITICAL: &str = r#"{"id":"platform.wsl","required":true,"why":"Reach WSL."}"#;
    for id in RESERVED_IDS {
        let dir = good(id, &[CRITICAL, COMMANDS, VIEWS], all_systems());
        let said = told(dir.path(), From::Tisty).unwrap();

        assert_eq!(said.id, *id);
        assert_eq!(said.permissions[0].class, Class::Critical);
    }
}

#[test]
fn an_id_that_starts_as_tisty_s_own_is_one_of_tisty_s_alone() {
    let dir = good("tisty-notes", &[COMMANDS, VIEWS], all_systems());

    assert!(refused(&dir).contains("tisty-notes"));
    assert_eq!(told(dir.path(), From::Tisty).unwrap().id, "tisty-notes");
}

#[test]
fn another_plugin_never_passes_for_one_of_tistys_own() {
    let dir = good("open-tasks", &[COMMANDS, VIEWS], all_systems());

    let why = told(dir.path(), From::Tisty).err().unwrap();

    assert!(why.contains("not one of Tisty's own"), "{why}");
}

#[test]
fn a_community_plugin_may_not_ask_to_change_tisty() {
    const CHANGES: &str = r#"{"id":"docs.protect","required":true,"why":"Keep the folder."}"#;
    let dir = good("open-tasks", &[CHANGES, COMMANDS, VIEWS], all_systems());

    assert!(refused(&dir).contains("docs.protect"));
}

#[test]
fn a_page_the_manifest_names_and_the_package_lacks_is_refused() {
    let said = manifest("open-tasks", &[COMMANDS, VIEWS], all_systems(), PAGES);
    let dir = folder(&[("manifest.json", &said), ("index.html", b"x")]);

    assert!(refused(&dir).contains("view.html"));
}

#[test]
fn a_guide_without_asking_for_mcp_guide_is_refused() {
    let said = manifest(
        "open-tasks",
        &[COMMANDS],
        all_systems(),
        r#"{"commands":[{"id":"add","title":"Add"}]}"#,
    );
    let dir = folder(&[
        ("manifest.json", &said),
        ("index.html", b"x"),
        ("guide.md", b"# Open"),
    ]);

    assert!(told(dir.path(), From::Community).is_err());
}

#[test]
fn asking_for_mcp_guide_without_a_guide_is_refused() {
    let guide = r#"{"id":"mcp.guide","required":false,"why":"Tell agents."}"#;
    let said = manifest(
        "open-tasks",
        &[guide, COMMANDS],
        all_systems(),
        r#"{"commands":[{"id":"add","title":"Add"}]}"#,
    );
    let dir = folder(&[("manifest.json", &said), ("index.html", b"x")]);

    assert!(told(dir.path(), From::Community).is_err());
}

#[test]
fn a_package_over_two_megabytes_zipped_is_refused() {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let noise: Vec<u8> = (0..3 << 20)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 24) as u8
        })
        .collect();
    let said = manifest(
        "open-tasks",
        &[COMMANDS],
        all_systems(),
        r#"{"commands":[{"id":"add","title":"Add"}]}"#,
    );
    let dir = folder(&[
        ("manifest.json", &said),
        ("index.html", b"x"),
        ("noise.bin", &noise),
    ]);

    assert!(told(dir.path(), From::Community).is_err());
}

#[test]
fn a_folder_that_is_missing_is_refused() {
    let dir = tempfile::tempdir().unwrap();

    assert!(told(&dir.path().join("nothing"), From::Community).is_err());
}

#[test]
fn a_file_no_page_can_be_given_comes_with_no_headers() {
    let said = manifest("open-tasks", &[COMMANDS, VIEWS], all_systems(), PAGES);
    let dir = folder(&[
        ("manifest.json", &said),
        ("index.html", b"x"),
        ("view.html", b"x"),
        (".hidden/a.js", b"x"),
        ("two words.js", b"x"),
    ]);
    let told = told(dir.path(), From::Community).unwrap();
    let paths: Vec<_> = told.headers.keys().map(String::as_str).collect();

    assert_eq!(paths, ["index.html", "manifest.json", "view.html"]);
}

#[test]
fn the_page_behind_the_window_is_opened_for_what_stays_awake_without_adding_anything() {
    let said = String::from_utf8(manifest("open-tasks", &[], all_systems(), "{}")).unwrap();
    let said = said.replacen('{', r#"{"awake":true,"#, 1).into_bytes();
    let whole = folder(&[("manifest.json", &said), ("index.html", b"x")]);
    assert_eq!(
        told(whole.path(), From::Community).unwrap().entries,
        ["index.html"]
    );
    let bare = folder(&[("manifest.json", &said)]);
    assert!(refused(&bare).contains("index.html"));
}

#[test]
fn the_page_behind_the_window_is_opened_for_what_shares_or_only_hears() {
    const SHARES: &str = r#"{"id":"share.provider","required":true,"why":"Share."}"#;
    const HEARS: &str = r#"{"id":"events.hear","required":true,"why":"Hear.","event":"tasks"}"#;
    for asked in [SHARES, HEARS] {
        let said = manifest("open-tasks", &[asked], all_systems(), "{}");
        let whole = folder(&[("manifest.json", &said), ("index.html", b"x")]);
        assert_eq!(
            told(whole.path(), From::Community).unwrap().entries,
            ["index.html"]
        );
        let bare = folder(&[("manifest.json", &said)]);
        assert!(refused(&bare).contains("no index.html"), "{asked}");
    }
}

#[test]
fn a_view_that_hears_needs_no_page_behind_the_window() {
    const HEARS: &str = r#"{"id":"events.hear","required":true,"why":"Hear.","event":"tasks"}"#;
    let views = r#"{"views":[{"id":"open","title":"Open","icon":"list","entry":"view.html"}]}"#;
    let said = manifest("open-tasks", &[VIEWS, HEARS], all_systems(), views);
    let dir = folder(&[("manifest.json", &said), ("view.html", b"x")]);
    assert_eq!(
        told(dir.path(), From::Community).unwrap().entries,
        ["view.html"]
    );
}

#[test]
fn the_rules_tell_what_is_known_of_any_package() {
    let said = rules().unwrap();

    let served = permission::TABLE.iter().filter(|one| served(one.id));
    let told: Vec<_> = said.permissions.iter().map(|one| one.id).collect();
    assert_eq!(told, served.map(|one| one.id).collect::<Vec<_>>());
    assert_eq!(said.reserved, RESERVED_IDS);
    assert_eq!(said.reserved_prefix, "tisty-");
    assert_eq!(said.methods, methods());
    assert!(said.licenses.iter().all(|one| license::fits(one)));
    assert!(said.licenses.iter().any(|one| one == "GPL-3.0-or-later"));
    assert_eq!(said.limits.packed_bytes, LIMITS.packed_bytes);
    assert_eq!(said.limits.creates, create::MOST);
    assert_eq!(said.limits.starts, create::MOST_STARTS);
    assert_eq!(said.limits.start_bytes, create::LONGEST_START);
    assert_eq!(said.api, tisty_plugin::api::newest().to_string());
    assert_eq!(said.since["1.0"], "1.61.0");
}

#[test]
fn the_rules_serve_each_file_as_a_package_is_told_to_be() {
    let names = [
        "manifest.json",
        "a.html",
        "b.JS",
        "c.css",
        "d.svg",
        "LICENSE",
        "e.unknown",
        "f.woff2",
    ];
    let policy = frame::policy(OWN);
    let said = rules().unwrap();

    for name in names {
        let ending = name
            .rsplit_once('.')
            .map(|(_, ending)| ending.to_ascii_lowercase());
        let kind = ending
            .and_then(|one| said.kinds.get(one.as_str()))
            .unwrap_or(&said.kinds[""]);
        let mut ours = said.headers.clone();
        ours.insert(KIND, kind.clone());

        assert_eq!(
            ours,
            BTreeMap::from(frame::headers(&policy, Path::new(name))),
            "{name}"
        );
    }
}

#[test]
fn the_reasons_a_language_lacks_are_told_and_nothing_is_refused_for_it() {
    let dir = good("open-tasks", &[TASKS, COMMANDS, VIEWS], all_systems());
    let spanish = r#"{"permissions":{"tasks.read":"Lee.","ui.commands":"Agrega."}}"#;
    std::fs::create_dir_all(dir.path().join("locales")).unwrap();
    std::fs::write(dir.path().join("locales/es.json"), spanish).unwrap();

    let said = told(dir.path(), From::Community).unwrap();

    assert_eq!(said.unsaid["es"], ["ui.views"]);
    assert_eq!(said.unsaid["fr"], ["tasks.read", "ui.commands", "ui.views"]);
}

#[test]
fn what_goes_away_is_told_apart_calls_from_permissions_with_what_to_use() {
    let gone = |name, instead| Going {
        name,
        since: "1.1",
        instead,
    };
    let said = Deprecated::of(
        &[gone("docs.old", "docs.list")],
        &[
            (PERMISSIONS, gone("docs.all", "docs.read")),
            ("libraries", gone("mermaid@12", "mermaid@13")),
        ],
    );

    assert_eq!(
        serde_json::to_value(said).unwrap(),
        serde_json::json!({
            "calls": { "docs.old": { "since": "1.1", "instead": "docs.list" } },
            "permissions": { "docs.all": { "since": "1.1", "instead": "docs.read" } },
        })
    );
}

#[test]
fn what_reads_a_document_is_told_with_both_permissions_that_open_it() {
    let said = methods();

    for name in [
        "docs.get",
        "docs.list",
        "docs.listBlocks",
        "docs.listFolders",
        "docs.search",
    ] {
        assert_eq!(said[name], ["docs.read", "docs.private"], "{name}");
    }
    assert_eq!(said["ui.setItems"], ["ui.bars", "ui.views"]);
    assert_eq!(said["linked.check"], LINKED);
}

#[test]
fn the_rules_tell_the_limits_of_each_call_and_of_each_argument() {
    let said = rules().unwrap();
    let search = &said.calls["tasks.search"];
    let create = &said.calls["tasks.create"];

    assert_eq!(search.arguments["limit"]["maximum"], 50);
    assert_eq!(search.limits["callsInAWhile"], 20);
    assert_eq!(create.arguments["steps"]["maxItems"], 50);
    assert_eq!(create.arguments["steps[]"]["maxLength"], 500);
    assert_eq!(said.calls["block.resize"].limits["heightMost"], 12_000);
    assert!(
        said.calls["docs.update"]
            .refusals
            .contains(&"too-big".to_owned())
    );
    assert!(
        said.methods
            .keys()
            .all(|name| said.calls.contains_key(*name))
    );
}

#[test]
fn the_rules_tell_the_icons_and_what_may_only_be_optional() {
    let said = rules().unwrap();
    let optional: Vec<_> = said
        .permissions
        .iter()
        .filter(|one| one.optional_only)
        .map(|one| one.id)
        .collect();
    let holds = |names: &Value, name: &str| names.as_array().unwrap().contains(&name.into());

    assert_eq!(optional, ["docs.locked", "notices.show", "agents.sessions"]);
    assert!(holds(&said.manifest.icons, "leaf"));
    assert!(holds(&said.manifest.folder_hues, "teal"));
    assert_eq!(said.manifest.limits["titleCharacters"], 60);
}
