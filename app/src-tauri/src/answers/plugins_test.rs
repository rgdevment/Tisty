use super::asked::granted;
use super::rows::standing;
use super::*;
use tisty_core::State;
use tisty_core::model::{Folder, List};
use tisty_plugin::manifest;
use tisty_plugin::package::sha256;
use tisty_plugin::permission::rule_of;
use tisty_plugin::runs::Stated;

#[path = "plugins_unserved_test.rs"]
mod unserved;

const ID: &str = "kanban-board";

fn manifest_text(id: &str, permissions: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{permissions}],"contributes":{{}}}}"#
    )
}

fn perm(id: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","why":"It needs it.","required":{required}}}"#)
}

fn write_package(folder: &Path, id: &str, permissions: &[String]) {
    std::fs::write(
        folder.join("manifest.json"),
        manifest_text(id, &permissions.join(",")),
    )
    .unwrap();
    std::fs::write(folder.join("app.js"), b"x").unwrap();
}

fn loose(permissions: &[String]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    write_package(folder.path(), ID, permissions);
    folder
}

fn said(looked: &Looked) -> serde_json::Value {
    serde_json::to_value(looked).unwrap()
}

fn judged_loose(permissions: &[String]) -> (tempfile::TempDir, Judged) {
    let folder = loose(permissions);
    let cache = tempfile::tempdir().unwrap();
    let (_, judged) = looked_at(folder.path(), true, cache.path());
    (folder, judged.unwrap())
}

fn judged_listed(permissions: &[String]) -> (tempfile::TempDir, Judged) {
    let folder = loose(permissions);
    let package = Package::from_contents(read_folder(folder.path()).unwrap().unwrap()).unwrap();
    let judged = Judged {
        admission: admit(&package, Provenance::Listed).unwrap(),
        package,
        source: Source::Folder(folder.path().to_path_buf()),
        backing: None,
        replaces: None,
    };
    (folder, judged)
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn world() -> (State, String, String) {
    let mut state = State::default();
    let list = ulid::Ulid::generate();
    let folder = ulid::Ulid::generate();
    state.lists.insert(list, List::new(list, "Launch", "a0"));
    state
        .folders
        .insert(folder, Folder::new(folder, "Notes", "a0"));
    (state, list.to_string(), folder.to_string())
}

fn record(id: &str, api: &str, provenance: Provenance) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: api.to_owned(),
        print: String::new(),
        provenance,
        sealed_by: None,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn granted_ids(record: &Installed) -> Vec<&str> {
    record.granted.iter().map(|one| one.id.as_str()).collect()
}

fn chosen(
    judged: &Judged,
    path: &str,
    warning_read: bool,
    community: bool,
    cache: &Path,
) -> Answer<Installed> {
    let (state, _, _) = world();
    let every: Vec<String> = judged
        .admission
        .offered()
        .iter()
        .map(|one| key_of(one.rule.id, &one.reach))
        .collect();
    let marked = Marked {
        taken: if path == "all" {
            every.clone()
        } else {
            Vec::new()
        },
        accepted: if warning_read { every } else { Vec::new() },
        within: BTreeMap::new(),
        unverified: true,
    };
    chosen_record(judged, &marked, community, cache, &state)
}

#[test]
fn a_package_with_no_manifest_is_malformed() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("app.js"), b"x").unwrap();
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "malformed");
    assert!(judged.is_none());
}

#[test]
fn a_folder_that_does_not_exist_is_unreadable() {
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(&cache.path().join("nowhere"), true, cache.path());

    assert_eq!(said(&looked)["code"], "unreadable");
}

#[test]
fn nested_files_come_back_with_slash_joined_paths() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(folder.path().join("src/deep")).unwrap();
    std::fs::write(folder.path().join("top.js"), b"1").unwrap();
    std::fs::write(folder.path().join("src/deep/inner.js"), b"22").unwrap();

    let found = read_folder(folder.path()).unwrap().unwrap();

    let names: Vec<&str> = found.keys().map(String::as_str).collect();
    assert_eq!(names, ["src/deep/inner.js", "top.js"]);
    assert_eq!(found["src/deep/inner.js"], b"22");
}

#[test]
fn a_folder_with_more_than_the_most_files_is_too_much() {
    let folder = tempfile::tempdir().unwrap();
    for n in 0..=MOST_FILES {
        std::fs::write(folder.path().join(format!("f{n}.txt")), b"x").unwrap();
    }

    assert!(read_folder(folder.path()).unwrap().is_none());
}

#[test]
fn a_folder_with_exactly_the_most_files_is_read() {
    let folder = tempfile::tempdir().unwrap();
    for n in 0..MOST_FILES {
        std::fs::write(folder.path().join(format!("f{n}.txt")), b"x").unwrap();
    }

    assert_eq!(
        read_folder(folder.path()).unwrap().unwrap().len(),
        MOST_FILES
    );
}

#[test]
fn a_card_lists_the_outside_files_the_manifest_names_in_its_order() {
    let folder = tempfile::tempdir().unwrap();
    let text = format!(
        r#"{{"id":"{ID}","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{}],"contributes":{{}},"linked":["{{home}}/.claude/skills/**","{{home}}/.claude/CLAUDE.md"]}}"#,
        perm("linked.read", false)
    );
    std::fs::write(folder.path().join("manifest.json"), text).unwrap();
    std::fs::write(folder.path().join("app.js"), b"x").unwrap();
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["kind"], "card");
    assert_eq!(
        card["linked"],
        serde_json::json!(["{home}/.claude/skills/**", "{home}/.claude/CLAUDE.md"])
    );
}

#[test]
fn a_package_that_names_tistys_own_folders_is_refused_naming_them() {
    use tisty_platform::{Current, Folders};
    let home = Current.home().unwrap();
    let data = Current.defaults().unwrap().data;
    let Ok(under) = data.strip_prefix(&home) else {
        return;
    };
    let names: Vec<_> = under
        .components()
        .map(|one| one.as_os_str().to_string_lossy())
        .collect();
    let own = format!("{{home}}/{}/docs/**", names.join("/"));
    let folder = tempfile::tempdir().unwrap();
    let text = manifest_text(ID, &perm("linked.read", false));
    let linked = format!(r#""linked":["{{home}}/.claude/skills/**","{own}"],"contributes""#);
    std::fs::write(
        folder.path().join("manifest.json"),
        text.replace(r#""contributes""#, &linked),
    )
    .unwrap();
    std::fs::write(folder.path().join("app.js"), b"x").unwrap();
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    let told = said(&looked);
    assert_eq!(told["kind"], "refused");
    assert_eq!(told["code"], "ownFolder");
    assert_eq!(told["about"], own);
    assert!(judged.is_none());
}

#[test]
fn a_card_without_outside_files_has_an_empty_list() {
    let folder = loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["linked"], serde_json::json!([]));
}

#[test]
fn the_card_tells_the_types_of_document_it_declares_and_what_agents_are_held_to() {
    let one = |name: &str, made_by: &str, mode: &str, rewrite: &str, attach: bool| {
        serde_json::json!({
            "kind": format!("{ID}/{name}"),
            "marker": { "field": "kind", "value": format!("{ID}/{name}") },
            "madeBy": made_by,
            "write": { "mode": mode, "signed": false, "rewrite": rewrite, "attach": attach },
        })
    };
    let manifest = serde_json::json!({
        "id": ID, "name": "Kanban", "version": "1.0.0", "api": "1.0.0",
        "description": "A board.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"], "permissions": [], "contributes": {},
        "documents": [
            one("minutes", "person", "free", "no", false),
            one("board", "plugin", "none", "no", false),
            one("draft", "agents", "free", "yes", true),
        ],
    });
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("manifest.json"), manifest.to_string()).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (looked, _) = looked_at(folder.path(), true, cache.path());
    let kind = |name: &str| format!("{ID}/{name}");
    assert_eq!(
        said(&looked)["documents"],
        serde_json::json!([
            { "kind": kind("minutes"), "madeBy": "person", "agents": "add", "attach": false },
            { "kind": kind("board"), "madeBy": "plugin", "agents": "nothing", "attach": false },
            { "kind": kind("draft"), "madeBy": "agents", "agents": "write", "attach": true },
        ])
    );
}

#[test]
fn a_loose_package_is_a_card_with_its_permissions_and_a_judged_package() {
    let folder = loose(&[
        perm("store.own", true),
        perm("tasks.write", false),
        perm("links.read", false),
    ]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["kind"], "card");
    assert_eq!(card["id"], ID);
    assert_eq!(card["name"], "Kanban");
    assert_eq!(card["version"], "1.0.0");
    assert_eq!(card["provenance"], "loose");
    assert_eq!(card["official"], false);
    assert_eq!(card["required"].as_array().unwrap().len(), 1);
    assert_eq!(card["required"][0]["id"], "store.own");
    assert_eq!(card["required"][0]["required"], true);
    assert_eq!(card["optional"][0]["id"], "tasks.write");
    assert_eq!(card["optional"][0]["chosen"], "list");
    assert_eq!(card["optional"][1]["id"], "links.read");
    assert!(card["optional"][1]["chosen"].is_null());
    assert!(card["warnedRequired"].is_null());
    let judged = judged.unwrap();
    assert!(matches!(&judged.source, Source::Folder(at) if at == folder.path()));
    assert_eq!(judged.admission.manifest().id, ID);
}

#[test]
fn a_loose_package_is_refused_while_community_plugins_are_off() {
    let folder = loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), false, cache.path());

    assert_eq!(said(&looked)["kind"], "refused");
    assert_eq!(said(&looked)["code"], "communityOff");
    assert!(judged.is_none());
}

#[test]
fn one_recorded_with_no_package_left_takes_no_other_in_its_place() {
    let folder = loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let records = cache.path().join(RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    let kept = record(ID, "1.0.0", Provenance::Loose);
    std::fs::write(
        records.join(format!("{ID}.json")),
        serde_json::to_vec(&kept).unwrap(),
    )
    .unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "unbacked");
    assert!(judged.is_none());
}

#[test]
fn a_loose_package_that_has_to_change_tisty_is_over_the_ceiling() {
    let folder = loose(&[perm("settings.tisty", true)]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "overCeiling");
    assert_eq!(said(&looked)["about"], "settings.tisty");
    assert!(judged.is_none());
}

#[test]
fn a_loose_package_is_offered_its_risks_and_nothing_is_held_back() {
    let folder = loose(&[
        perm("processes.run", true),
        r#"{"id":"network.fetch","why":"It needs it.","required":false,"hosts":["api.example.com"]}"#
            .to_owned(),
    ]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["warnedRequired"]["ids"][0], "processes.run");
    assert_eq!(card["optional"][0]["id"], "network.fetch");
    assert!(card["withheld"].as_array().unwrap().is_empty());
}

#[test]
fn a_folder_is_loose_even_with_a_seal_beside_what_it_holds() {
    let seal = crate::plugin_samples::samples().seal("reviewed");
    let folder = loose(&[]);
    for name in ["kanban.zip.seal.json", "review.json", "listing.json"] {
        std::fs::write(folder.path().join(name), &seal).unwrap();
    }
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["provenance"], "loose");
    assert!(judged.is_some());
}

#[test]
fn a_package_taken_back_does_not_come_in_loose_from_a_folder_nor_a_zip() {
    let folder = loose(&[perm("processes.run", true)]);
    let (_room, zipped) = zip_of(folder.path());
    let cache = tempfile::tempdir().unwrap();
    let print = looked_at(folder.path(), true, cache.path())
        .1
        .unwrap()
        .package
        .print();
    let keys = tisty_plugin::keys::Keys {
        packages: vec![print],
        ..crate::plugin_samples::samples().list("list")
    };
    let trust = Trust {
        keys: Some(&keys),
        now: 1,
    };

    for at in [folder.path(), &zipped] {
        let (looked, judged) = looked_trusting(at, true, cache.path(), trust);

        assert_eq!(said(&looked)["code"], "sealTakenBack");
        assert!(judged.is_none());
    }
}

#[test]
fn a_loose_package_installs_only_with_each_risk_accepted_whatever_the_window_sends() {
    let (_folder, judged) = judged_loose(&[
        perm("store.own", true),
        perm("processes.run", true),
        perm("platform.wsl", true),
    ]);
    let cache = tempfile::tempdir().unwrap();
    let key = |id: &str| key_of(id, &Reach::Everything);
    let installing = |accepted: &[&str]| {
        let marked = Marked {
            taken: Vec::new(),
            accepted: accepted.iter().map(|id| key(id)).collect(),
            within: BTreeMap::new(),
            unverified: true,
        };
        chosen_record(&judged, &marked, true, cache.path(), &State::default())
    };

    for some in [&[][..], &["processes.run"], &["platform.wsl"]] {
        let unread = installing(some).unwrap_err();
        assert_eq!(unread.code, "warningUnread", "{some:?}");
    }
    let record = installing(&["processes.run", "platform.wsl"]).unwrap();
    assert_eq!(
        granted_ids(&record),
        ["store.own", "processes.run", "platform.wsl"]
    );
}

#[test]
fn a_loose_package_installs_only_past_the_last_warning() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let install = |unverified| {
        let marked = Marked {
            unverified,
            ..Marked::default()
        };
        chosen_record(&judged, &marked, true, cache.path(), &State::default())
    };

    assert_eq!(install(false).unwrap_err().code, "unverified");
    assert_eq!(granted_ids(&install(true).unwrap()), ["store.own"]);
}

#[test]
fn one_of_tistys_own_never_installs_from_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    write_package(folder.path(), "brainsty", &[]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "reserved");
    assert!(judged.is_none());
}

#[test]
fn a_listed_package_asking_a_risky_permission_warns_with_the_risky_class() {
    let (_folder, judged) = judged_listed(&[
        perm("store.own", true),
        r#"{"id":"network.fetch","why":"It needs it.","required":false,"hosts":["api.example.com"]}"#
            .to_owned(),
    ]);
    let admission = &judged.admission;

    let all = warning(admission.is_official(), admission.offered().iter()).unwrap();
    let required = warning(admission.is_official(), admission.required());

    assert_eq!(all.class, "risky");
    assert_eq!(all.ids, ["network.fetch"]);
    assert!(required.is_none());
}

#[test]
fn the_warning_takes_the_highest_class_among_the_risky_and_critical() {
    let rule = |id| rule_of(id).unwrap();
    let permission = |id| Permission {
        rule: rule(id),
        required: true,
        why: "It needs it.".to_owned(),
        reach: Reach::Everything,
    };
    let asked = [
        permission("store.own"),
        permission("sync.run"),
        permission("sync.linked"),
    ];

    let warned = warning(false, asked.iter()).unwrap();

    assert_eq!(warned.class, "critical");
    assert_eq!(warned.ids, ["sync.run", "sync.linked"]);
}

#[test]
fn an_official_package_is_never_warned() {
    let permission = Permission {
        rule: rule_of("processes.run").unwrap(),
        required: true,
        why: "It needs it.".to_owned(),
        reach: Reach::Everything,
    };

    assert!(warning(true, [permission].iter()).is_none());
}

#[test]
fn a_picked_list_that_exists_is_kept_in_the_grant() {
    let (state, list, _) = world();
    let mut one = grant("tasks.write", Reach::Everything);

    narrow(&mut one, Some(&list), &state).unwrap();

    assert_eq!(one.within, Some(list));
}

#[test]
fn a_picked_folder_that_exists_is_kept_in_the_grant() {
    let (state, _, folder) = world();
    let mut one = grant("docs.read", Reach::Everything);

    narrow(&mut one, Some(&folder), &state).unwrap();

    assert_eq!(one.within, Some(folder));
}

#[test]
fn a_picked_id_that_is_gone_or_not_an_id_gives_scope_gone() {
    let (state, list, folder) = world();
    let unknown = ulid::Ulid::generate().to_string();
    let cases = [
        ("tasks.write", unknown.clone()),
        ("docs.write", unknown),
        ("tasks.write", "not-an-id".to_owned()),
        ("docs.write", list),
        ("tasks.write", folder),
    ];
    for (id, picked) in cases {
        let mut one = grant(id, Reach::Everything);

        let refusal = narrow(&mut one, Some(&picked), &state).unwrap_err();

        assert_eq!(refusal.code, "scopeGone", "{id} {picked}");
        assert!(one.within.is_none());
    }
}

#[test]
fn no_pick_is_fine_when_the_grant_reaches_everything() {
    let (state, _, _) = world();
    let mut one = grant("tasks.read", Reach::Everything);

    narrow(&mut one, None, &state).unwrap();

    assert!(one.within.is_none());
}

#[test]
fn no_pick_for_a_grant_reaching_one_list_gives_scope_missing() {
    let (state, _, _) = world();
    let mut one = grant("tasks.read", Reach::List("Work".to_owned()));

    assert_eq!(
        narrow(&mut one, None, &state).unwrap_err().code,
        "scopeMissing"
    );
}

#[test]
fn a_grant_with_no_narrowing_is_left_alone_even_with_a_pick() {
    let (state, list, _) = world();
    let mut one = grant("links.read", Reach::Everything);

    narrow(&mut one, Some(&list), &state).unwrap();
    narrow(&mut one, Some(&"garbage".to_owned()), &state).unwrap();

    assert!(one.within.is_none());
}

#[test]
fn narrowed_applies_each_pick_to_its_own_grant() {
    let (state, list, folder) = world();
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    kept.granted = vec![
        grant("tasks.write", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("links.read", Reach::Everything),
    ];
    let within = BTreeMap::from([
        (key_of("tasks.write", &Reach::Everything), list.clone()),
        (key_of("docs.read", &Reach::Everything), folder.clone()),
    ]);

    narrowed(&mut kept, &within, &state).unwrap();

    assert_eq!(kept.granted[0].within, Some(list));
    assert_eq!(kept.granted[1].within, Some(folder));
    assert!(kept.granted[2].within.is_none());
}

#[test]
fn one_permission_asked_twice_takes_a_pick_for_each_reach() {
    let (state, list, _) = world();
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    let inbox = Reach::List("Inbox".to_owned());
    kept.granted = vec![
        grant("tasks.read", Reach::Everything),
        grant("tasks.read", inbox.clone()),
    ];
    let within = BTreeMap::from([(key_of("tasks.read", &inbox), list.clone())]);

    narrowed(&mut kept, &within, &state).unwrap();

    assert!(kept.granted[0].within.is_none());
    assert_eq!(kept.granted[1].within, Some(list));
}

#[test]
fn narrowed_stops_at_a_grant_that_needs_a_pick_and_has_none() {
    let (state, _, _) = world();
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    kept.granted = vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List("Work".to_owned())),
    ];

    let refusal = narrowed(&mut kept, &BTreeMap::new(), &state).unwrap_err();

    assert_eq!(refusal.code, "scopeMissing");
}

#[test]
fn the_required_path_keeps_only_the_required_grants() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true), perm("tasks.write", false)]);
    let cache = tempfile::tempdir().unwrap();

    let kept = chosen(&judged, "required", false, true, cache.path()).unwrap();

    assert_eq!(granted_ids(&kept), ["store.own"]);
    assert_eq!(kept.declared.len(), 2);
}

#[test]
fn the_all_path_keeps_the_optional_grants_too() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true), perm("tasks.write", false)]);
    let cache = tempfile::tempdir().unwrap();

    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();

    assert_eq!(granted_ids(&kept), ["store.own", "tasks.write"]);
}

#[test]
fn only_what_was_marked_is_granted_beside_the_required() {
    let (_folder, judged) = judged_loose(&[
        perm("store.own", true),
        perm("tasks.read", false),
        perm("tasks.write", false),
    ]);
    let cache = tempfile::tempdir().unwrap();
    let (state, _, _) = world();
    let taking = |id: &str| {
        let marked = Marked {
            taken: vec![key_of(id, &Reach::Everything)],
            unverified: true,
            ..Marked::default()
        };
        chosen_record(&judged, &marked, true, cache.path(), &state)
    };

    assert_eq!(
        granted_ids(&taking("tasks.write").unwrap()),
        ["store.own", "tasks.write"]
    );
    assert_eq!(
        taking("docs.read").unwrap_err().code,
        "notOffered",
        "what the manifest does not ask for is never granted"
    );
}

#[test]
fn a_risky_grant_whose_warning_was_not_read_is_refused() {
    let (_folder, judged) = judged_listed(&[
        perm("store.own", true),
        r#"{"id":"network.fetch","why":"It needs it.","required":false,"hosts":["api.example.com"]}"#
            .to_owned(),
    ]);
    let cache = tempfile::tempdir().unwrap();

    let unread = chosen(&judged, "all", false, true, cache.path()).unwrap_err();
    let read = chosen(&judged, "all", true, true, cache.path()).unwrap();
    let required_only = chosen(&judged, "required", false, true, cache.path()).unwrap();

    assert_eq!(unread.code, "warningUnread");
    assert_eq!(granted_ids(&read), ["store.own", "network.fetch"]);
    assert_eq!(granted_ids(&required_only), ["store.own"]);
}

#[test]
fn a_community_package_is_refused_when_community_went_off_before_installing() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();

    let refusal = chosen(&judged, "all", false, false, cache.path()).unwrap_err();

    assert_eq!(refusal.code, "communityOff");
}

#[test]
fn a_pick_for_a_list_that_is_gone_refuses_the_install() {
    let (_folder, judged) = judged_loose(&[perm("tasks.write", true)]);
    let cache = tempfile::tempdir().unwrap();
    let (state, _, _) = world();
    let within = BTreeMap::from([(
        key_of("tasks.write", &Reach::Everything),
        ulid::Ulid::generate().to_string(),
    )]);

    let marked = Marked {
        within,
        unverified: true,
        ..Marked::default()
    };

    let refusal = chosen_record(&judged, &marked, true, cache.path(), &state).unwrap_err();

    assert_eq!(refusal.code, "scopeGone");
}

#[test]
fn a_package_written_leaves_its_files_and_its_record() {
    let (folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();

    written(cache.path(), &kept, &judged).unwrap();

    let home = cache.path().join(PACKAGES).join(ID);
    assert_eq!(std::fs::read(home.join("app.js")).unwrap(), b"x");
    assert_eq!(
        std::fs::read(home.join("manifest.json")).unwrap(),
        std::fs::read(folder.path().join("manifest.json")).unwrap()
    );
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join(format!("{ID}.part"))
            .exists()
    );
    assert_eq!(installed(cache.path()), std::slice::from_ref(&kept));
    let again = chosen(&judged, "all", false, true, cache.path()).unwrap_err();
    assert_eq!(again.code, "alreadyInstalled");
}

#[test]
fn a_folder_changed_after_looking_installs_nothing() {
    let (folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    std::fs::write(folder.path().join("manifest.json"), b"{}").unwrap();

    let why = written(cache.path(), &kept, &judged).unwrap_err();

    assert_eq!(why.kind(), std::io::ErrorKind::InvalidData);
    let packages = cache.path().join(PACKAGES);
    assert!(!packages.join(ID).exists());
    assert!(!packages.join(format!("{ID}.part")).exists());
    assert!(installed(cache.path()).is_empty());
}

#[test]
fn a_file_removed_after_looking_asks_to_look_again_and_leaves_nothing() {
    let (folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    std::fs::remove_file(folder.path().join("app.js")).unwrap();

    let why = written(cache.path(), &kept, &judged).unwrap_err();

    assert_eq!(why.kind(), std::io::ErrorKind::InvalidData);
    assert!(!cache.path().join(PACKAGES).join(ID).exists());
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join(format!("{ID}.part"))
            .exists()
    );
}

#[test]
fn a_package_written_again_replaces_the_one_before() {
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    let home = cache.path().join(PACKAGES).join(ID);
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("stale.js"), b"old").unwrap();

    written(cache.path(), &kept, &judged).unwrap();

    assert!(!home.join("stale.js").exists());
    assert_eq!(
        sha256(&std::fs::read(home.join("app.js")).unwrap()),
        sha256(b"x")
    );
}

#[test]
fn a_record_with_an_api_this_tisty_no_longer_serves_is_disabled() {
    let kept = record(ID, "0.9.0", Provenance::Loose);

    assert_eq!(
        standing(&kept, true, false, true),
        ("disabled", Some("apiOther"), Some("0.9.0".to_owned()))
    );
    assert_eq!(
        standing(&kept, false, false, true),
        ("disabled", Some("apiOther"), Some("0.9.0".to_owned()))
    );
}

#[test]
fn a_record_with_an_api_newer_than_this_tisty_knows_is_disabled() {
    let kept = record(ID, "1.9.0", Provenance::Loose);

    assert_eq!(
        standing(&kept, true, false, true),
        ("disabled", Some("apiAhead"), Some("1.9.0".to_owned()))
    );
}

#[test]
fn a_record_with_an_unreadable_api_is_disabled_as_malformed() {
    let kept = record(ID, "latest", Provenance::Loose);

    assert_eq!(
        standing(&kept, true, false, true),
        ("disabled", Some("malformed"), None)
    );
}

#[test]
fn a_community_record_is_off_while_community_is_off() {
    let kept = record(ID, "1.0.0", Provenance::Loose);

    assert_eq!(
        standing(&kept, false, false, true),
        ("off", Some("communityOff"), None)
    );
    assert_eq!(standing(&kept, true, false, true), ("ready", None, None));
}

#[test]
fn an_official_record_stays_ready_with_community_off() {
    let kept = record("agents", "1.0.0", Provenance::ReviewedToChangeTisty);

    assert_eq!(standing(&kept, false, false, true), ("ready", None, None));
}

#[test]
fn a_plugin_nothing_backs_waits_and_says_why_whatever_else_is_on() {
    for provenance in [Provenance::Loose, Provenance::Reviewed] {
        let kept = record(ID, "1.0.0", provenance);
        for (community, safe) in [(true, false), (false, false), (true, true)] {
            assert_eq!(
                standing(&kept, community, safe, false),
                ("disabled", Some("unbacked"), None)
            );
        }
    }
    let old = record(ID, "0.9.0", Provenance::Loose);
    assert_eq!(standing(&old, true, false, false).1, Some("apiOther"));
}

#[test]
fn a_doubted_plugin_is_read_again_unless_its_new_version_waits_for_an_answer() {
    let (cache, file) = linked_cache();
    let record: Installed = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let mut stale = record.clone();
    stale.print = "the one before".to_owned();
    let judged = |one: &Installed, backed: bool, waits: bool| {
        judged_now(cache.path(), one.clone(), &|_, _| backed, |_| waits)
    };

    assert_eq!(
        judged(&record, true, false).unwrap(),
        (record.clone(), true)
    );
    assert_eq!(judged(&stale, true, false).unwrap(), (record.clone(), true));
    assert_eq!(judged(&stale, false, true).unwrap(), (stale.clone(), true));
    assert_eq!(
        judged(&record, false, false).unwrap(),
        (record.clone(), false)
    );

    std::fs::remove_file(&file).unwrap();
    assert_eq!(judged(&stale, true, false).unwrap_err().code, "gone");
}

#[test]
fn a_row_tells_what_its_package_says_and_nothing_once_the_package_is_another() {
    let (cache, file) = linked_cache();
    let mut record: Installed = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();

    let said = says_of(cache.path(), &record, "es").unwrap();
    assert_eq!((&*said.description, &*said.author), ("A board.", "Ana"));

    record.print = "another".to_owned();
    assert_eq!(says_of(cache.path(), &record, "es"), None);
}

#[test]
fn an_official_nothing_backs_is_not_told_as_tistys_own() {
    let kept = record("agents", "1.0.0", Provenance::ReviewedToChangeTisty);
    let cache = tempfile::tempdir().unwrap();
    let told = |backed: bool| {
        let row = row_of(
            cache.path(),
            &kept,
            true,
            &tisty_plugin::safe::Launches::default(),
            &tisty_plugin::health::Marks::default(),
            backed,
            &Locales::new(),
        );
        (row.official, row.standing, row.why)
    };

    assert_eq!(told(true), (true, "ready", None));
    assert_eq!(told(false), (false, "disabled", Some("unbacked")));
}

#[test]
fn a_reserved_id_that_is_not_reviewed_is_not_official() {
    let kept = record("agents", "1.0.0", Provenance::Loose);

    assert_eq!(
        standing(&kept, false, false, true),
        ("off", Some("communityOff"), None)
    );
}

#[test]
fn refusals_that_say_the_package_is_unsound_all_say_malformed() {
    for refusal in [
        Refused::NoManifest,
        Refused::BadPath("a".to_owned()),
        Refused::BadId("A".to_owned()),
        Refused::EmptyTheme,
        Refused::GuideMissing,
        Refused::GuideUnasked,
        Refused::Unfitting {
            id: "network.fetch".to_owned(),
            field: "hosts",
        },
    ] {
        assert_eq!(code(&refusal), ("malformed", None), "{refusal:?}");
    }
}

#[test]
fn refusals_with_a_name_carry_it_as_what_they_are_about() {
    let major = Refused::ApiMajor("2.0.0".parse().unwrap());
    let ahead = Refused::ApiAhead("1.7.0".parse().unwrap());

    assert_eq!(code(&major), ("apiOther", Some("2.0.0".to_owned())));
    assert_eq!(code(&ahead), ("apiAhead", Some("1.7.0".to_owned())));
    assert_eq!(
        code(&Refused::UnknownPermission("x.y".to_owned())),
        ("unknownPermission", Some("x.y".to_owned()))
    );
    assert_eq!(
        code(&Refused::ReservedId("agents".to_owned())),
        ("reserved", Some("agents".to_owned()))
    );
    assert_eq!(
        code(&Refused::TistysName("Diario".to_owned())),
        ("reserved", Some("Diario".to_owned()))
    );
    assert_eq!(
        code(&Refused::ReviewedFence("mermaid")),
        ("reviewedFence", Some("mermaid".to_owned()))
    );
    assert_eq!(
        code(&Refused::WarningUnread("network.fetch".to_owned())),
        ("warningUnread", Some("network.fetch".to_owned()))
    );
    assert_eq!(
        code(&Refused::AlreadyInstalled(ID.to_owned())),
        ("alreadyInstalled", Some(ID.to_owned()))
    );
    assert_eq!(
        code(&Refused::NotOffered("links.read".to_owned())),
        ("notOffered", Some("links.read".to_owned()))
    );
}

#[test]
fn the_ceiling_the_seal_and_the_update_refusals_have_their_own_words() {
    let over = Refused::OverCeiling {
        id: "processes.run".to_owned(),
        class: Class::Critical,
        provenance: Provenance::Loose,
    };
    let seal = |fault| Refused::Seal(fault);

    assert_eq!(
        code(&over),
        ("overCeiling", Some("processes.run".to_owned()))
    );
    assert_eq!(code(&seal(SealFault::Broken)), ("seal", None));
    assert_eq!(code(&seal(SealFault::Expired)), ("sealExpired", None));
    assert_eq!(code(&seal(SealFault::Revoked)), ("sealRevoked", None));
    assert_eq!(code(&seal(SealFault::TakenBack)), ("sealTakenBack", None));
    assert_eq!(
        code(&Refused::NotNewer("1.0.0".to_owned())),
        ("notAnUpdate", None)
    );
    assert_eq!(
        code(&Refused::OtherPlugin("other".to_owned())),
        ("notAnUpdate", None)
    );
}

#[test]
fn a_folder_is_named_by_its_path_so_two_alike_stay_apart() {
    let (mut state, _, outer) = world();
    let outer: ulid::Ulid = outer.parse().unwrap();
    let inner = ulid::Ulid::generate();
    let mut child = Folder::new(inner, "Notes", "a1");
    child.parent = Some(outer);
    state.folders.insert(inner, child);

    assert_eq!(path_of(&state, outer), "Notes");
    assert_eq!(path_of(&state, inner), "Notes / Notes");
}

#[test]
fn the_agents_root_reach_offers_no_place() {
    let reach = Reach::Root(manifest::Root::Agents);

    assert_eq!(chosen_as("docs.read", &reach), None);
    assert_eq!(chosen_as("docs.write", &reach), None);
}

#[test]
fn a_private_type_offers_no_place_and_keeps_none() {
    let (state, _, folder) = world();
    let mut diary = grant("docs.private", Reach::Type("diary".to_owned()));

    assert_eq!(chosen_as("docs.private", &diary.reach), None);
    assert_eq!(chosen_as("docs.read", &Reach::Everything), Some("folder"));
    narrow(&mut diary, Some(&folder), &state).unwrap();
    assert!(diary.within.is_none());
}

#[test]
fn a_package_held_in_memory_is_written_without_reading_any_folder() {
    let (folder, judged) = judged_loose(&[perm("store.own", true)]);
    let contents = read_folder(folder.path()).unwrap().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let held = Judged {
        source: Source::Held(contents),
        ..judged
    };
    let kept = chosen(&held, "all", false, true, cache.path()).unwrap();
    drop(folder);

    written(cache.path(), &kept, &held).unwrap();

    let home = cache.path().join(PACKAGES).join(ID);
    assert_eq!(std::fs::read(home.join("app.js")).unwrap(), b"x");
    assert_eq!(installed(cache.path()), std::slice::from_ref(&kept));
}

#[test]
fn what_backed_a_plugin_is_kept_when_it_installs_and_goes_when_it_is_removed() {
    let (room, samples) = (
        tempfile::tempdir().unwrap(),
        crate::plugin_samples::samples(),
    );
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let (home, seal, list) = (
        paths.plugins(),
        samples.seal("listed"),
        samples.list("list"),
    );
    let contents = read_folder(loose(&[]).path()).unwrap().unwrap();
    let at = LookingAt {
        seal: Some(&seal),
        list: Some(&samples.signed["list"]),
        trust: Trust {
            keys: Some(&list),
            now: 1,
        },
        expected: None,
        community: true,
        cache: &home,
    };
    let mut judged = None;
    judged_from(contents, None, &at, &mut judged);
    let judged = judged.unwrap();
    let kept = chosen(&judged, "all", false, true, &home).unwrap();
    assert_eq!(kept.provenance, Provenance::Listed);

    let holding =
        |list: &str| Keyring::with(&home, Some(&samples.roots), Some(&samples.signed[list]), 1);
    assert!(!taken_back(&kept, &judged, &holding("list")));
    assert!(taken_back(&kept, &judged, &holding("rotated")));

    written(&home, &kept, &judged).unwrap();

    let backing = backing::kept(&home, ID).unwrap();
    let against = backing::Against {
        roots: Some(&samples.roots),
        keys: Some(&list),
        prints: &[],
    };
    let (_, package) = tisty_plugin::approved::package(&home, &kept).unwrap();
    assert!(backing::backs(&kept, &package, Some(&backing), &against));

    removed(&paths, &kept).unwrap();
    assert!(backing::kept(&home, ID).is_none());
}

#[test]
fn one_the_community_vouches_for_goes_in_by_no_path_while_the_switch_is_off() {
    let (samples, cache) = (
        crate::plugin_samples::samples(),
        tempfile::tempdir().unwrap(),
    );
    let (folder, list) = (loose(&[]), samples.list("list"));
    let (_room, zip) = zip_of(folder.path());
    let trust = Trust {
        keys: Some(&list),
        now: 1,
    };
    for (seal, provenance) in [
        ("listed", Provenance::Listed),
        ("reviewed", Provenance::Reviewed),
    ] {
        let seal = samples.seal(seal);
        let judge = |community| {
            let at = LookingAt {
                seal: Some(&seal),
                list: Some(&samples.signed["list"]),
                trust,
                expected: None,
                community,
                cache: cache.path(),
            };
            let contents = read_folder(folder.path()).unwrap().unwrap();
            let mut judged = None;
            let looked = judged_from(contents, None, &at, &mut judged);
            (looked, judged)
        };

        let (looked, judged) = judge(false);
        assert_eq!(said(&looked)["code"], "communityOff");
        assert!(judged.is_none());

        let judged = judge(true).1.expect("its seal holds");
        assert_eq!(judged.admission.provenance(), provenance);
        let install = chosen(&judged, "all", true, false, cache.path()).unwrap_err();
        assert_eq!(install.code, "communityOff");
        let marked = Marked {
            unverified: true,
            ..Marked::default()
        };
        let state = tisty_core::State::default();
        let update = updates::answered(&judged, &marked, false, cache.path(), &state).unwrap_err();
        assert_eq!(update.code, "communityOff");
    }
    for at in [folder.path(), &zip] {
        let (looked, judged) = looked_trusting(at, false, cache.path(), trust);
        assert_eq!(said(&looked)["code"], "communityOff");
        assert!(judged.is_none());
    }
    assert!(installed(cache.path()).is_empty());
}

#[test]
fn a_loose_plugin_leaves_nothing_of_what_backed_the_one_before_it() {
    let samples = crate::plugin_samples::samples();
    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let before = Backing {
        keys: samples.signed["list"].clone(),
        seal: samples.signed["listed"].clone(),
    };
    backing::keep(cache.path(), ID, Some(&before)).unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    let rotated = Keyring::with(
        cache.path(),
        Some(&samples.roots),
        Some(&samples.signed["rotated"]),
        1,
    );
    assert!(!taken_back(&kept, &judged, &rotated));

    written(cache.path(), &kept, &judged).unwrap();

    assert!(backing::kept(cache.path(), ID).is_none());
}

#[test]
fn a_held_package_missing_a_judged_file_asks_to_look_again() {
    let (folder, judged) = judged_loose(&[perm("store.own", true)]);
    let mut contents = read_folder(folder.path()).unwrap().unwrap();
    contents.remove("app.js");
    let cache = tempfile::tempdir().unwrap();
    let held = Judged {
        source: Source::Held(contents),
        ..judged
    };
    let kept = chosen(&held, "all", false, true, cache.path()).unwrap();

    let why = written(cache.path(), &kept, &held).unwrap_err();

    assert_eq!(why.kind(), std::io::ErrorKind::InvalidData);
    assert!(!cache.path().join(PACKAGES).join(ID).exists());
}

pub(crate) fn installed_and_removed(paths: &tisty_core::Paths, record: &Installed) {
    laid(paths, &record.id);
    removed(paths, record).unwrap();
}

fn laid(paths: &tisty_core::Paths, id: &str) -> Installed {
    let one = record(id, "1.0.0", Provenance::Loose);
    let home = paths.plugins().join(PACKAGES).join(id);
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(records_at(&paths.plugins())).unwrap();
    std::fs::write(home.join("app.js"), b"x").unwrap();
    std::fs::write(
        records_at(&paths.plugins()).join(format!("{id}.json")),
        serde_json::to_vec(&one).unwrap(),
    )
    .unwrap();
    let store = crate::plugin_own::file(&paths.private(), id);
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    std::fs::write(store, b"{}").unwrap();
    one
}

#[test]
fn a_removed_plugin_takes_its_store_with_it_and_leaves_the_others_alone() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let gone = laid(&paths, ID);
    laid(&paths, "calendar-view");

    removed(&paths, &gone).unwrap();

    let private = paths.private();
    assert!(!crate::plugin_own::file(&private, ID).exists());
    assert!(!paths.plugins().join(PACKAGES).join(ID).exists());
    assert!(crate::plugin_own::file(&private, "calendar-view").exists());
    let left: Vec<String> = installed(&paths.plugins())
        .into_iter()
        .map(|one| one.id)
        .collect();
    assert_eq!(left, ["calendar-view"]);
}

#[test]
fn a_removal_that_cannot_take_the_record_leaves_the_package_and_the_mark_that_stopped_it() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let kept = laid(&paths, ID);
    let record = records_at(&paths.plugins()).join(format!("{ID}.json"));
    std::fs::remove_file(&record).unwrap();
    std::fs::create_dir_all(record.join("held")).unwrap();
    stopped_for_failing(&paths, &[ID]);

    assert!(removed(&paths, &kept).is_err());

    assert!(paths.plugins().join(PACKAGES).join(ID).exists());
    assert!(
        crate::plugin_health::marks(&paths.plugins())
            .stopped(ID)
            .is_some()
    );
}

#[test]
fn a_removed_official_loses_its_store_and_is_kept_away() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let gone = laid(&paths, "brainsty");

    removed(&paths, &gone).unwrap();

    assert!(!crate::plugin_own::file(&paths.private(), "brainsty").exists());
    assert!(
        paths
            .plugins()
            .join(tisty_plugin::record::REMOVED)
            .join("brainsty")
            .exists()
    );
}

fn stopped_for_failing(paths: &tisty_core::Paths, ids: &[&str]) {
    let mut marks = tisty_plugin::health::Marks::default();
    for id in ids {
        marks.stop(id, tisty_plugin::health::Fault::Silent);
    }
    std::fs::create_dir_all(paths.plugins()).unwrap();
    std::fs::write(
        paths.plugins().join(tisty_plugin::health::HEALTH),
        marks.written(),
    )
    .unwrap();
}

#[test]
fn a_removed_plugin_loses_the_mark_that_stopped_it_and_not_the_mark_of_another() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let gone = laid(&paths, ID);
    laid(&paths, "calendar-view");
    stopped_for_failing(&paths, &[ID, "calendar-view"]);
    assert!(
        crate::plugin_health::marks(&paths.plugins())
            .stopped(ID)
            .is_some()
    );

    removed(&paths, &gone).unwrap();

    let marks = crate::plugin_health::marks(&paths.plugins());
    assert_eq!(marks.stopped(ID), None);
    assert_eq!(
        marks.stopped("calendar-view"),
        Some(tisty_plugin::health::Fault::Silent)
    );
}

#[test]
fn a_plugin_removed_without_a_mark_writes_no_marks() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let gone = laid(&paths, ID);

    removed(&paths, &gone).unwrap();

    assert!(!paths.plugins().join(tisty_plugin::health::HEALTH).exists());
}

#[test]
fn a_plugin_whose_store_cannot_be_emptied_stays_installed() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let kept = laid(&paths, ID);
    let store = crate::plugin_own::file(&paths.private(), ID);
    std::fs::remove_file(&store).unwrap();
    std::fs::create_dir_all(store.join("held")).unwrap();

    assert!(removed(&paths, &kept).is_err());

    assert_eq!(installed(&paths.plugins()).len(), 1);
    assert!(paths.plugins().join(PACKAGES).join(ID).exists());
}

#[test]
fn an_official_whose_store_cannot_be_emptied_is_not_marked_as_removed() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let kept = laid(&paths, "brainsty");
    let store = crate::plugin_own::file(&paths.private(), "brainsty");
    std::fs::remove_file(&store).unwrap();
    std::fs::create_dir_all(store.join("held")).unwrap();

    assert!(removed(&paths, &kept).is_err());

    assert!(
        !paths
            .plugins()
            .join(tisty_plugin::record::REMOVED)
            .join("brainsty")
            .exists()
    );
}

#[test]
fn a_plugin_installed_under_an_id_once_used_finds_an_empty_store() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let before = laid(&paths, ID);
    removed(&paths, &before).unwrap();
    let store = crate::plugin_own::file(&paths.private(), ID);
    std::fs::write(&store, b"{\"board\":1}").unwrap();

    let (_folder, judged) = judged_loose(&[perm("store.own", true)]);
    let kept = chosen(&judged, "all", false, true, &paths.plugins()).unwrap();
    laid_down(&paths.private(), &paths.plugins(), &kept, &judged).unwrap();

    assert!(!store.exists());
    assert_eq!(installed(&paths.plugins()).len(), 1);
}

const LINKED_MANIFEST: &str = r#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0",
    "description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
    "permissions":[{"id":"linked.read","why":"It needs it.","required":false}],
    "contributes":{},
    "linked":["{home}/.claude/skills/**","{home}/.claude/CLAUDE.md"]}"#;

fn linked_cache() -> (tempfile::TempDir, std::path::PathBuf) {
    let cache = tempfile::tempdir().unwrap();
    let folder = cache.path().join(tisty_plugin::record::PACKAGES).join(ID);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("manifest.json"), LINKED_MANIFEST).unwrap();
    std::fs::write(folder.join("app.js"), b"x").unwrap();
    let files = read_folder(&folder).unwrap().unwrap();
    let record = Installed {
        id: ID.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: Package::from_contents(files).unwrap().print(),
        provenance: Provenance::Reviewed,
        sealed_by: None,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    };
    let records = records_at(cache.path());
    std::fs::create_dir_all(&records).unwrap();
    let file = records.join(format!("{ID}.json"));
    std::fs::write(&file, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    (cache, file)
}

fn approved_in(file: &Path) -> Vec<String> {
    let record: Installed = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    record.linked
}

fn named(patterns: &[&str]) -> Vec<String> {
    patterns.iter().map(|one| (*one).to_owned()).collect()
}

#[test]
fn approving_a_linked_pattern_the_manifest_names_writes_it_to_the_record() {
    let (cache, file) = linked_cache();
    let returned =
        approved_linked(cache.path(), ID, &named(&["{home}/.claude/CLAUDE.md"])).unwrap();
    assert_eq!(returned.linked, named(&["{home}/.claude/CLAUDE.md"]));
    assert_eq!(approved_in(&file), returned.linked);
}

#[test]
fn approving_a_linked_pattern_the_manifest_does_not_name_is_not_offered_and_changes_nothing() {
    let (cache, file) = linked_cache();
    let before = std::fs::read(&file).unwrap();
    let refusal = approved_linked(
        cache.path(),
        ID,
        &named(&["{home}/.claude/CLAUDE.md", "{home}/.ssh/**"]),
    )
    .unwrap_err();
    assert_eq!(refusal.code, "notOffered");
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

#[test]
fn approving_linked_patterns_of_a_tampered_package_is_gone() {
    let (cache, file) = linked_cache();
    let before = std::fs::read(&file).unwrap();
    let package = cache.path().join(tisty_plugin::record::PACKAGES).join(ID);
    std::fs::write(package.join("app.js"), b"changed").unwrap();
    let refusal =
        approved_linked(cache.path(), ID, &named(&["{home}/.claude/CLAUDE.md"])).unwrap_err();
    assert_eq!(refusal.code, "gone");
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

#[test]
fn approving_linked_patterns_of_a_missing_package_is_gone() {
    let (cache, _) = linked_cache();
    std::fs::remove_dir_all(cache.path().join(tisty_plugin::record::PACKAGES).join(ID)).unwrap();
    let refusal =
        approved_linked(cache.path(), ID, &named(&["{home}/.claude/CLAUDE.md"])).unwrap_err();
    assert_eq!(refusal.code, "gone");
}

#[test]
fn approving_linked_patterns_of_an_unknown_plugin_is_gone() {
    let (cache, _) = linked_cache();
    let refusal = approved_linked(
        cache.path(),
        "other-one",
        &named(&["{home}/.claude/CLAUDE.md"]),
    )
    .unwrap_err();
    assert_eq!(refusal.code, "gone");
}

#[test]
fn a_community_plugin_waits_after_a_safe_start_and_an_official_does_not() {
    let theirs = record(ID, "1.0.0", Provenance::Loose);
    let ours = record("brainsty", "1.0.0", Provenance::ReviewedToChangeTisty);

    assert_eq!(
        standing(&theirs, true, true, true),
        ("safe", Some("safeStart"), None)
    );
    assert_eq!(
        standing(&theirs, false, true, true),
        ("off", Some("communityOff"), None)
    );
    assert_eq!(standing(&ours, true, true, true), ("ready", None, None));
}

fn zip_of(folder: &Path) -> (tempfile::TempDir, PathBuf) {
    zip_under(folder, "", &[])
}

fn zip_under(folder: &Path, top: &str, beside: &[&str]) -> (tempfile::TempDir, PathBuf) {
    let contents = read_folder(folder).unwrap().unwrap();
    let named: Vec<(String, Vec<u8>)> = contents
        .into_iter()
        .map(|(name, bytes)| (format!("{top}{name}"), bytes))
        .chain(
            beside
                .iter()
                .map(|name| ((*name).to_owned(), b"x".to_vec())),
        )
        .collect();
    let files: Vec<(&str, Vec<u8>)> = named
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.clone()))
        .collect();
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("kanban.zip");
    std::fs::write(&at, crate::answers::directory::tests::zipped_owned(&files)).unwrap();
    (room, at)
}

#[test]
fn a_zip_is_judged_like_its_folder_and_installs_from_the_bytes_that_were_judged() {
    let folder = loose(&[perm("store.own", true)]);
    let (_room, at) = zip_of(folder.path());
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(&at, true, cache.path());
    let (by_folder, _) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked), said(&by_folder));
    assert_eq!(said(&looked)["provenance"], "loose");
    let judged = judged.unwrap();
    assert!(matches!(judged.source, Source::Held(_)));
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    std::fs::remove_file(&at).unwrap();
    written(cache.path(), &kept, &judged).unwrap();
    assert_eq!(
        std::fs::read(cache.path().join(PACKAGES).join(ID).join("app.js")).unwrap(),
        b"x"
    );
}

#[test]
fn a_zip_made_of_the_folder_itself_is_the_same_package() {
    let folder = loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();
    let (by_folder, _) = looked_at(folder.path(), true, cache.path());
    let finder = [
        "__MACOSX/kanban/._app.js",
        "__MACOSX/._kanban",
        "kanban/.DS_Store",
    ];

    for beside in [&[][..], &finder[..]] {
        let (_room, at) = zip_under(folder.path(), "kanban/", beside);
        let (looked, _) = looked_at(&at, true, cache.path());
        assert_eq!(said(&looked), said(&by_folder), "{beside:?}");
    }
    let (_room, at) = zip_under(folder.path(), "", &finder[..2]);
    let (looked, _) = looked_at(&at, true, cache.path());
    assert_eq!(said(&looked), said(&by_folder));
}

fn zip_holding(files: &[(&str, Vec<u8>)]) -> (tempfile::TempDir, PathBuf) {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("kanban.zip");
    std::fs::write(&at, crate::answers::directory::tests::zipped_owned(files)).unwrap();
    (room, at)
}

#[test]
fn a_zip_whose_folders_are_told_with_a_backslash_is_the_same_package() {
    let folder = loose(&[perm("store.own", true)]);
    std::fs::create_dir(folder.path().join("js")).unwrap();
    std::fs::write(folder.path().join("js").join("more.js"), b"y").unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (by_folder, _) = looked_at(folder.path(), true, cache.path());
    let manifest = std::fs::read(folder.path().join("manifest.json")).unwrap();
    let (_room, at) = zip_holding(&[
        ("kanban\\app.js", b"x".to_vec()),
        ("kanban\\empty\\", Vec::new()),
        ("kanban\\js\\more.js", b"y".to_vec()),
        ("kanban\\manifest.json", manifest),
    ]);

    let (looked, judged) = looked_at(&at, true, cache.path());

    assert_eq!(said(&looked), said(&by_folder));
    let judged = judged.unwrap();
    let kept = chosen(&judged, "all", false, true, cache.path()).unwrap();
    written(cache.path(), &kept, &judged).unwrap();
    let home = cache.path().join(PACKAGES).join(ID);
    assert_eq!(
        std::fs::read(home.join("js").join("more.js")).unwrap(),
        b"y"
    );
}

#[test]
fn a_backslash_neither_hides_a_repeated_file_nor_climbs_out() {
    let folder = loose(&[perm("store.own", true)]);
    let manifest = std::fs::read(folder.path().join("manifest.json")).unwrap();
    let cache = tempfile::tempdir().unwrap();

    for odd in [
        &["js/a.js", "js\\a.js"][..],
        &["..\\a.js"][..],
        &["C:\\a.js"][..],
    ] {
        let mut files = vec![("manifest.json", manifest.clone())];
        files.extend(odd.iter().map(|name| (*name, b"x".to_vec())));
        let (_room, at) = zip_holding(&files);
        let (looked, judged) = looked_at(&at, true, cache.path());
        assert_eq!(said(&looked)["code"], "malformed", "{odd:?}");
        assert!(judged.is_none());
    }
}

#[test]
fn a_zip_with_more_than_one_thing_at_its_top_or_its_manifest_further_down_is_no_package() {
    let folder = loose(&[perm("store.own", true)]);
    let cache = tempfile::tempdir().unwrap();

    for (top, beside) in [
        ("kanban/", &["other/app.js"][..]),
        ("kanban/", &["notes.txt"][..]),
        ("release/kanban/", &[][..]),
    ] {
        let (_room, at) = zip_under(folder.path(), top, beside);
        let (looked, judged) = looked_at(&at, true, cache.path());
        assert_eq!(said(&looked)["code"], "malformed", "{top} {beside:?}");
        assert!(judged.is_none());
    }
}

#[test]
fn a_zip_with_a_listing_of_the_directory_is_loose_and_never_changes_tisty() {
    let cache = tempfile::tempdir().unwrap();
    let (folder, _) = judged_listed(&[perm("store.own", true)]);
    let (_room, at) = zip_of(folder.path());
    let changing = loose(&[perm("store.own", true), perm("docs.protect", true)]);
    let (_other, over) = zip_of(changing.path());

    let (looked, _) = looked_at(&at, true, cache.path());
    let (refused, judged) = looked_at(&over, true, cache.path());

    assert_eq!(said(&looked)["provenance"], "loose");
    assert_eq!(said(&refused)["code"], "overCeiling");
    assert!(judged.is_none());
}

#[test]
fn a_zip_waits_for_community_plugins_like_any_other() {
    let folder = loose(&[perm("store.own", true)]);
    let (_room, at) = zip_of(folder.path());
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(&at, false, cache.path());

    assert_eq!(said(&looked)["code"], "communityOff");
    assert!(judged.is_none());
}

#[test]
fn a_file_that_is_no_zip_and_one_past_the_weight_are_refused() {
    let room = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let no_zip = room.path().join("notes.zip");
    std::fs::write(&no_zip, b"not a zip at all").unwrap();
    let huge = room.path().join("huge.zip");
    std::fs::File::create(&huge)
        .unwrap()
        .set_len(LIMITS.packed_bytes + 1)
        .unwrap();

    let code = |at: &Path| said(&looked_at(at, true, cache.path()).0)["code"].clone();

    assert_eq!(code(&no_zip), "unreadable");
    assert_eq!(code(&huge), "tooMuch");
    assert_eq!(code(&room.path().join("gone.zip")), "unreadable");
}

#[test]
fn a_zip_that_names_a_file_outside_its_package_is_refused() {
    let room = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let at = room.path().join("kanban.zip");
    let files = [("../app.js", b"x".to_vec())];
    std::fs::write(&at, crate::answers::directory::tests::zipped_owned(&files)).unwrap();

    let (looked, judged) = looked_at(&at, true, cache.path());

    assert_eq!(said(&looked)["kind"], "refused");
    assert!(judged.is_none());
}

fn opened_both() -> (
    tempfile::TempDir,
    Mutex<Session>,
    crate::plugin_bridge::Approved,
    crate::plugin_frame::Live,
) {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let session = Mutex::new(Session::at(paths).unwrap());
    let approved = crate::plugin_bridge::Approved::default();
    let live = crate::plugin_frame::Live::default();
    for (id, provenance) in [
        ("acme-tidy", Provenance::Loose),
        ("agents", Provenance::ReviewedToChangeTisty),
    ] {
        assert!(approved.open(record(id, "1.0.0", provenance)));
        assert!(live.open(id, room.path().join(id)));
    }
    (room, session, approved, live)
}

#[test]
fn turning_community_off_closes_its_bridge_and_frame_at_once_and_keeps_the_official() {
    let (_room, session, approved, live) = opened_both();
    let closed = community_turned(false, &session, &approved, Some(&live)).unwrap();
    assert_eq!(closed, vec!["acme-tidy".to_owned()]);
    assert!(approved.record("acme-tidy").is_none());
    assert!(live.folder("acme-tidy").is_none());
    assert!(approved.record("agents").is_some());
    assert!(live.folder("agents").is_some());
    assert_eq!(held(&session).config.plugins_community, Some(false));
}

#[cfg(not(tisty_flag = "community_plugins"))]
#[test]
fn a_build_that_takes_no_community_plugins_never_lets_them_in() {
    let (_room, session, approved, live) = opened_both();

    let refused = community_turned(true, &session, &approved, Some(&live)).unwrap_err();
    assert_eq!(refused.code, "communityOff");
    assert_eq!(held(&session).config.plugins_community, None);

    held(&session)
        .keep(|config| config.plugins_community = Some(true))
        .unwrap();
    assert!(!community_on(&held(&session)));
    assert!(!community_waits(&held(&session)));
}

#[cfg(tisty_flag = "community_plugins")]
#[test]
fn a_community_plugin_turned_off_is_no_reason_for_a_start_that_fails() {
    let (_room, session, approved, _) = opened_both();
    held(&session)
        .keep(|config| config.plugins_community = Some(true))
        .unwrap();
    let home = held(&session).paths.plugins();
    std::fs::create_dir_all(home.join(RECORDS)).unwrap();
    recorded(&home, record("acme-tidy", "1.0.0", Provenance::Reviewed)).unwrap();
    assert!(community_waits(&held(&session)));

    crate::plugin_health::turned_off(&home, &approved, None, "acme-tidy").unwrap();

    assert!(!community_waits(&held(&session)));
}

#[cfg(tisty_flag = "community_plugins")]
#[test]
fn turning_community_on_closes_nothing_and_answers_empty() {
    let (_room, session, approved, live) = opened_both();
    let closed = community_turned(true, &session, &approved, Some(&live)).unwrap();
    assert!(closed.is_empty());
    assert!(approved.record("acme-tidy").is_some());
    assert!(live.folder("acme-tidy").is_some());
    assert_eq!(held(&session).config.plugins_community, Some(true));
}

#[test]
fn turning_community_off_without_frames_still_closes_the_bridge() {
    let (_room, session, approved, _live) = opened_both();
    let closed = community_turned(false, &session, &approved, None).unwrap();
    assert_eq!(closed, vec!["acme-tidy".to_owned()]);
    assert!(approved.record("acme-tidy").is_none());
}

#[test]
fn a_pattern_the_person_takes_back_leaves_the_record_at_once() {
    let (cache, file) = linked_cache();
    let both = named(&["{home}/.claude/CLAUDE.md", "{home}/.claude/skills/**"]);
    approved_linked(cache.path(), ID, &both).unwrap();

    let returned = withdrawn_linked(cache.path(), ID, "{home}/.claude/CLAUDE.md").unwrap();
    assert_eq!(returned.linked, named(&["{home}/.claude/skills/**"]));
    assert_eq!(approved_in(&file), returned.linked);

    let refusal = withdrawn_linked(cache.path(), ID, "{home}/.claude/CLAUDE.md").unwrap_err();
    assert_eq!(refusal.code, "notOffered");
}

fn paused_with(was: Vec<Grant>, asks: Vec<Grant>) -> Paused {
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    kept.version = "1.1.0".to_owned();
    kept.print = "new".to_owned();
    kept.granted = was;
    Paused { record: kept, asks }
}

#[test]
fn taking_a_paused_update_keeps_the_choice_already_there_and_sets_the_one_picked() {
    let (state, list, folder) = world();
    let mut before = grant("docs.read", Reach::Everything);
    before.within = Some(folder.clone());
    let paused = paused_with(vec![before], vec![grant("tasks.write", Reach::Everything)]);
    let within = BTreeMap::from([(key_of("tasks.write", &Reach::Everything), list.clone())]);

    let record = taken(paused, &within, &state).unwrap();

    assert_eq!(granted_ids(&record), ["docs.read", "tasks.write"]);
    assert_eq!(record.granted[0].within, Some(folder));
    assert_eq!(record.granted[1].within, Some(list));
}

#[test]
fn taking_a_paused_update_asks_nothing_again_of_what_was_already_narrowed() {
    let (state, _, folder) = world();
    let mut before = grant("docs.read", Reach::Everything);
    before.within = Some(folder.clone());
    let paused = paused_with(vec![before], vec![grant("links.read", Reach::Everything)]);

    let record = taken(paused, &BTreeMap::new(), &state).unwrap();

    assert_eq!(record.granted[0].within, Some(folder));
    assert!(record.granted[1].within.is_none());
}

#[test]
fn a_new_ask_that_must_be_narrowed_with_no_pick_refuses_with_scope_missing() {
    let (state, _, _) = world();
    let paused = paused_with(
        Vec::new(),
        vec![grant("tasks.read", Reach::List("Work".to_owned()))],
    );

    let refusal = taken(paused, &BTreeMap::new(), &state).unwrap_err();

    assert_eq!(refusal.code, "scopeMissing");
}

#[test]
fn a_new_ask_narrowed_to_a_place_that_does_not_exist_refuses_with_scope_gone() {
    let (state, _, _) = world();
    let paused = paused_with(Vec::new(), vec![grant("tasks.write", Reach::Everything)]);
    let within = BTreeMap::from([(
        key_of("tasks.write", &Reach::Everything),
        ulid::Ulid::generate().to_string(),
    )]);

    let refusal = taken(paused, &within, &state).unwrap_err();

    assert_eq!(refusal.code, "scopeGone");
}

fn asking_twice(list: &str) -> (Installed, String, String) {
    let (all, work) = (Reach::Everything, Reach::List("Work".to_owned()));
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    kept.declared = vec![
        grant("tasks.read", all.clone()),
        grant("tasks.read", work.clone()),
        grant("docs.read", all.clone()),
        grant("links.read", all.clone()),
    ];
    let mut narrowed = grant("tasks.read", work.clone());
    narrowed.within = Some(list.to_owned());
    kept.granted = vec![narrowed, grant("links.read", all.clone())];
    (
        kept,
        key_of("tasks.read", &all),
        key_of("tasks.read", &work),
    )
}

#[test]
fn turning_a_permission_on_gives_that_reach_alone_and_leaves_the_rest_as_it_was() {
    let (state, list, _) = world();
    let (before, all, _) = asking_twice(&list);

    let after = switched(before.clone(), &all, true, false, None, &state).unwrap();

    let mut expected = before;
    expected
        .granted
        .push(grant("tasks.read", Reach::Everything));
    assert_eq!(after, expected);
}

#[test]
fn turning_a_permission_off_takes_that_reach_alone_and_leaves_the_rest_as_it_was() {
    let (state, list, _) = world();
    let (mut before, all, work) = asking_twice(&list);
    before.granted.push(grant("tasks.read", Reach::Everything));

    let without_all = switched(before.clone(), &all, false, false, None, &state).unwrap();
    let without_work = switched(before.clone(), &work, false, false, None, &state).unwrap();

    let mut expected = before.clone();
    expected.granted.remove(2);
    assert_eq!(without_all, expected);
    let mut expected = before;
    expected.granted.remove(0);
    assert_eq!(without_work, expected);
}

#[test]
fn a_permission_turned_on_keeps_only_a_place_that_is_there() {
    let (mut state, list, folder) = world();
    let shelved = ulid::Ulid::generate();
    let mut old = List::new(shelved, "Old", "a1");
    old.archived = true;
    state.lists.insert(shelved, old);
    let (before, all, _) = asking_twice(&list);
    let on = |within: &str| {
        let within = within.to_owned();
        switched(before.clone(), &all, true, false, Some(&within), &state)
    };

    let after = on(&list).unwrap();
    assert_eq!(after.granted.last().unwrap().within, Some(list));

    let gone = ulid::Ulid::generate().to_string();
    for within in [gone, folder, shelved.to_string(), "not-an-id".to_owned()] {
        assert_eq!(on(&within).unwrap_err().code, "scopeGone", "{within}");
    }
}

#[test]
fn a_permission_for_one_place_is_not_turned_on_until_the_place_is_told() {
    let (state, list, _) = world();
    let (mut before, _, work) = asking_twice(&list);
    before.granted.clear();

    let refusal = switched(before.clone(), &work, true, false, None, &state).unwrap_err();
    assert_eq!(refusal.code, "scopeMissing");

    let after = switched(before, &work, true, false, Some(&list), &state).unwrap();
    assert_eq!(after.granted.len(), 1);
    assert_eq!(after.granted[0].within, Some(list));
}

#[test]
fn only_what_is_asked_and_off_turns_on_and_only_what_is_on_turns_off() {
    let (state, list, _) = world();
    let (before, all, work) = asking_twice(&list);
    let undeclared = key_of("tasks.write", &Reach::Everything);
    let elsewhere = key_of("docs.read", &Reach::Folder("Notes".to_owned()));

    for (key, on) in [
        (&work, true),
        (&undeclared, true),
        (&elsewhere, true),
        (&"tasks.read".to_owned(), true),
        (&all, false),
        (&undeclared, false),
        (&"tasks.read".to_owned(), false),
    ] {
        let refusal = switched(before.clone(), key, on, true, Some(&list), &state).unwrap_err();
        assert_eq!(refusal.code, "notOffered", "{key} {on}");
    }
}

#[test]
fn a_critical_permission_turns_on_only_once_its_warning_was_read() {
    let (state, _, _) = world();
    let key = key_of("linked.read", &Reach::Everything);
    let switch = |provenance, read| {
        let mut kept = record(ID, "1.0.0", provenance);
        kept.declared = vec![grant("linked.read", Reach::Everything)];
        switched(kept, &key, true, read, None, &state)
    };

    for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        let unread = switch(provenance, false).unwrap_err();
        assert_eq!(unread.code, "warningUnread");
        let after = switch(provenance, true).unwrap();
        assert_eq!(granted_ids(&after), ["linked.read"]);
    }
}

#[test]
fn a_paused_update_is_shown_with_its_id_version_print_and_the_keys_of_what_it_asks() {
    let inbox = Reach::List("Inbox".to_owned());
    let paused = paused_with(
        Vec::new(),
        vec![
            grant("links.read", Reach::Everything),
            grant("tasks.read", inbox.clone()),
        ],
    );

    let shown = paused_update(&paused, &Locales::new());

    assert_eq!(shown.id, ID);
    assert_eq!(shown.version, "1.1.0");
    assert_eq!(shown.print, "new");
    let keys: Vec<&str> = shown.asks.iter().map(|one| one.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            key_of("links.read", &Reach::Everything),
            key_of("tasks.read", &inbox)
        ]
    );
}

// Bytes deflate cannot shrink, so a file of them weighs what it holds once zipped.
fn noise(len: usize) -> Vec<u8> {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    (0..len)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u8
        })
        .collect()
}

fn looked_with(edit: impl FnOnce(&mut serde_json::Value)) -> serde_json::Value {
    let folder = tempfile::tempdir().unwrap();
    let mut manifest: serde_json::Value =
        serde_json::from_str(&manifest_text(ID, &perm("store.own", true))).unwrap();
    edit(&mut manifest);
    std::fs::write(folder.path().join("manifest.json"), manifest.to_string()).unwrap();
    std::fs::write(folder.path().join("app.js"), b"x").unwrap();
    let cache = tempfile::tempdir().unwrap();
    said(&looked_at(folder.path(), true, cache.path()).0)
}

#[test]
fn a_folder_that_weighs_over_the_packed_limit_once_zipped_is_too_much() {
    let folder = loose(&[perm("store.own", true)]);
    std::fs::write(folder.path().join("big.bin"), noise(3 << 20)).unwrap();
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["code"], "tooMuch");
    assert!(judged.is_none());
}

#[test]
fn a_big_folder_that_zips_small_is_still_read() {
    let folder = loose(&[perm("store.own", true)]);
    std::fs::write(folder.path().join("big.txt"), vec![b'a'; 5 << 20]).unwrap();
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["kind"], "card");
}

#[test]
fn a_manifest_without_a_license_is_refused_as_missing_about_the_license() {
    let looked = looked_with(|manifest| {
        manifest.as_object_mut().unwrap().remove("license");
    });

    assert_eq!(looked["kind"], "refused");
    assert_eq!(looked["code"], "missing");
    assert_eq!(looked["about"], "license");
}

#[test]
fn a_license_a_plugin_cannot_be_under_is_refused_naming_it() {
    let looked = looked_with(|manifest| manifest["license"] = serde_json::json!("Zlib"));

    assert_eq!(looked["code"], "license");
    assert_eq!(looked["about"], "Zlib");
}

#[test]
fn a_library_tisty_does_not_bring_is_refused_naming_it() {
    let looked = looked_with(|manifest| manifest["uses"] = serde_json::json!(["mermaid@11"]));

    assert_eq!(looked["code"], "library");
    assert_eq!(looked["about"], "mermaid@11");
}

#[test]
fn the_card_of_a_plugin_that_bundles_libraries_carries_the_permission_as_minimal() {
    let looked = looked_with(|manifest| {
        manifest["permissions"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!(
                {"id": "libraries.bundled", "why": "It carries them.", "required": true}
            ));
        manifest["bundles"] =
            serde_json::json!([{"name": "marked", "version": "4.3.0", "license": "MIT"}]);
    });

    assert_eq!(looked["kind"], "card");
    let bundled = looked["required"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == "libraries.bundled")
        .unwrap();
    assert_eq!(bundled["class"], "minimal");
    assert_eq!(bundled["required"], true);
}

#[test]
fn the_card_of_a_plugin_says_its_description() {
    let looked = looked_with(|_| {});

    assert_eq!(looked["description"], "A board.");
}

#[test]
fn the_new_refusals_have_their_own_words() {
    assert_eq!(
        code(&Refused::MissingField("license".to_owned())),
        ("missing", Some("license".to_owned()))
    );
    assert_eq!(
        code(&Refused::BadLicense("Zlib".to_owned())),
        ("license", Some("Zlib".to_owned()))
    );
    assert_eq!(
        code(&Refused::UnknownLibrary("d3@7".to_owned())),
        ("library", Some("d3@7".to_owned()))
    );
    let lent = Refused::NotLent {
        library: "mermaid@12",
        fence: "mermaid",
    };
    assert_eq!(code(&lent), ("libraryLent", Some("mermaid@12".to_owned())));
    for refusal in [
        Refused::BadField("tisty"),
        Refused::BundlesShared("mermaid".to_owned()),
        Refused::BundlesUnasked,
    ] {
        assert_eq!(code(&refusal), ("malformed", None), "{refusal:?}");
    }
}

fn another_system() -> tisty_plugin::runs::Platform {
    use tisty_plugin::runs::{Here, Platform};
    [Platform::Windows, Platform::Macos, Platform::Linux]
        .into_iter()
        .find(|one| Some(*one) != Here::now().system)
        .unwrap()
}

fn other_system_json() -> (&'static str, &'static str) {
    match another_system() {
        tisty_plugin::runs::Platform::Windows => ("windows", "Windows"),
        tisty_plugin::runs::Platform::Macos => ("macos", "macOS"),
        tisty_plugin::runs::Platform::Linux => ("linux", "Linux"),
    }
}

#[test]
fn a_folder_for_another_system_is_refused_naming_the_systems() {
    let (said_so, shown) = other_system_json();
    let folder = tempfile::tempdir().unwrap();
    let text = manifest_text(ID, "").replace(
        r#""platforms":["windows","macos","linux"]"#,
        &format!(r#""platforms":["{said_so}"]"#),
    );
    std::fs::write(folder.path().join("manifest.json"), text).unwrap();
    std::fs::write(folder.path().join("app.js"), b"x").unwrap();
    let cache = tempfile::tempdir().unwrap();

    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    assert_eq!(said(&looked)["kind"], "refused");
    assert_eq!(said(&looked)["code"], "systemOther");
    assert_eq!(said(&looked)["about"], shown);
    assert!(judged.is_none());
}

#[test]
fn the_refusals_for_another_tisty_and_system_say_what_they_are_about() {
    assert_eq!(
        code(&Refused::OtherTisty("1.70.0".to_owned())),
        ("tistyOther", Some("1.70.0".to_owned()))
    );
    assert_eq!(
        code(&Refused::TistyEnds("<2.0.0".to_owned())),
        ("tistyEnds", Some("<2.0.0".to_owned()))
    );
    assert_eq!(
        code(&Refused::OtherSystem("Windows, macOS".to_owned())),
        ("systemOther", Some("Windows, macOS".to_owned()))
    );
}

#[test]
fn the_card_gives_each_permission_with_the_why_of_its_author() {
    let asks = [
        r#"{"id":"store.own","why":"To keep your board.","required":true}"#.to_owned(),
        r#"{"id":"tasks.write","why":"To add <b>cards</b>.","required":false}"#.to_owned(),
    ];
    let folder = loose(&asks);
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["required"][0]["why"], "To keep your board.");
    assert_eq!(card["optional"][0]["why"], "To add <b>cards</b>.");
}

#[test]
fn a_row_for_another_system_is_disabled_with_why_and_about() {
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    kept.stated.platforms = vec![another_system()];
    let (_, shown) = other_system_json();

    assert_eq!(
        standing(&kept, true, false, true),
        ("disabled", Some("systemOther"), Some(shown.to_owned()))
    );
    assert_eq!(
        standing(&kept, false, false, true),
        ("disabled", Some("systemOther"), Some(shown.to_owned()))
    );
}

#[test]
fn what_a_row_has_off_carries_the_why_and_what_it_was_granted_does_not() {
    let (one, other) = (
        grant("store.own", Reach::Everything),
        grant("tasks.write", Reach::Everything),
    );
    let mut kept = record(ID, "1.0.0", Provenance::Loose);
    kept.declared = vec![one.clone(), other.clone()];
    kept.granted = vec![one.clone()];
    kept.stated = Stated::of(
        &manifest::read(
            manifest_text(
                ID,
                r#"{"id":"store.own","why":"To keep it.","required":false},{"id":"tasks.write","why":"To add cards.","required":false}"#,
            )
            .as_bytes(),
        )
        .unwrap(),
    );

    let off = kept.off();

    assert_eq!(off.len(), 1);
    assert_eq!(
        serde_json::to_value(offered(off[0], &kept.stated, &Locales::new())).unwrap()["why"],
        "To add cards."
    );
    assert!(serde_json::to_value(granted(&one)).unwrap()["why"].is_null());
}

#[test]
fn the_asks_of_a_paused_update_carry_the_why_of_the_new_version() {
    let new = Grant {
        required: true,
        ..grant("tasks.write", Reach::Everything)
    };
    let mut record = record(ID, "1.0.0", Provenance::Loose);
    record.stated = Stated::of(
        &manifest::read(
            manifest_text(
                ID,
                r#"{"id":"tasks.write","why":"To add cards, now.","required":true}"#,
            )
            .as_bytes(),
        )
        .unwrap(),
    );
    let paused = Paused {
        record,
        asks: vec![new],
    };

    let said = serde_json::to_value(paused_update(&paused, &Locales::new())).unwrap();

    assert_eq!(said["asks"][0]["why"], "To add cards, now.");
}

#[path = "plugins_mermaid_test.rs"]
mod mermaid;

#[path = "plugins_asked_test.rs"]
mod asked_words;

#[path = "plugins_updates_test.rs"]
mod updates_over;
