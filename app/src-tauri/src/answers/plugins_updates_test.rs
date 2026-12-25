use super::updates::{Open, updated};
use super::*;
use crate::plugin_bridge::Approved;

// Its folder goes last: Windows deletes none that still holds an open store.
struct World {
    session: Mutex<Session>,
    approved: Approved,
    folders: Vec<tempfile::TempDir>,
    _tmp: tempfile::TempDir,
}

fn package_at(version: &str, author: &str, permissions: &[String]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let text = manifest_text(ID, &permissions.join(","))
        .replace(r#""version":"1.0.0""#, &format!(r#""version":"{version}""#))
        .replace(r#""name":"Ana""#, &format!(r#""name":"{author}""#));
    std::fs::write(folder.path().join("manifest.json"), text).unwrap();
    std::fs::write(folder.path().join("app.js"), version).unwrap();
    folder
}

fn answers(taken: &[&str], unverified: bool) -> Marked {
    let keys: Vec<String> = taken.iter().map(|one| (*one).to_owned()).collect();
    Marked {
        taken: keys.clone(),
        accepted: keys,
        within: BTreeMap::new(),
        unverified,
    }
}

impl World {
    fn with(permissions: &[String]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
        std::fs::create_dir_all(paths.docs()).unwrap();
        let mut session = Session::at(paths).unwrap();
        session.config.plugins_community = Some(true);
        let mut world = Self {
            _tmp: tmp,
            session: Mutex::new(session),
            approved: Approved::default(),
            folders: Vec::new(),
        };
        let (_, judged) = world.look("1.0.0", "Ana", permissions);
        let judged = judged.unwrap();
        let record = chosen(&judged, "all", true, true, &world.cache()).unwrap();
        written(&world.cache(), &record, &judged).unwrap();
        world.approved.keep([record]);
        world
    }

    fn cache(&self) -> PathBuf {
        held(&self.session).paths.plugins()
    }

    fn look(
        &mut self,
        version: &str,
        author: &str,
        permissions: &[String],
    ) -> (Looked, Option<Judged>) {
        let folder = package_at(version, author, permissions);
        let looked = looked_at(folder.path(), true, &self.cache());
        self.folders.push(folder);
        looked
    }

    fn update(&self, judged: &Judged, marked: &Marked) -> Answer<()> {
        let open = Open {
            approved: &self.approved,
            live: None,
        };
        updated(&self.session, &open, judged, marked)
    }

    fn record(&self) -> Installed {
        record_of(&self.cache(), ID).unwrap()
    }

    fn app(&self) -> String {
        std::fs::read_to_string(self.cache().join(PACKAGES).join(ID).join("app.js")).unwrap()
    }

    fn is_as_it_was(&self) {
        let incoming = self.cache().join(PACKAGES).join(format!(".{ID}.incoming"));
        assert_eq!(self.app(), "1.0.0");
        assert_eq!(self.record().version, "1.0.0");
        assert_eq!(self.approved.records().len(), 1);
        assert!(!incoming.exists());
    }
}

#[cfg(tisty_flag = "community_plugins")]
fn net() -> String {
    r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["a.com"]}"#.to_owned()
}

#[cfg(tisty_flag = "community_plugins")]
const NET: &str = r#"network.fetch {"hosts":["a.com"]}"#;

#[cfg(tisty_flag = "community_plugins")]
#[test]
fn a_newer_version_that_asks_the_same_goes_in_on_a_yes_and_keeps_everything() {
    let mut world = World::with(&[perm("store.own", true), perm("tasks.read", false)]);
    let (cache, private) = (world.cache(), held(&world.session).paths.private());
    let own = crate::plugin_own::file(&private, ID);
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, "mine").unwrap();
    crate::plugin_health::marked_off(&cache, ID).unwrap();

    let (looked, judged) = world.look(
        "1.1.0",
        "Ana",
        &[perm("store.own", true), perm("tasks.read", false)],
    );
    let card = said(&looked);
    assert_eq!(card["replaces"], "1.0.0");
    assert_eq!(card["required"], serde_json::json!([]));
    assert_eq!(card["optional"], serde_json::json!([]));
    let judged = judged.unwrap();
    let unseen = world.update(&judged, &answers(&[], false)).unwrap_err();
    assert_eq!(unseen.code, "unverified");
    assert_eq!(world.app(), "1.0.0");
    world.update(&judged, &answers(&[], true)).unwrap();

    let now = world.record();
    assert_eq!(now.version, "1.1.0");
    assert_eq!(granted_ids(&now), ["store.own", "tasks.read"]);
    assert_eq!(world.app(), "1.1.0");
    assert!(is_turned_off(&cache, ID));
    assert_eq!(std::fs::read_to_string(own).unwrap(), "mine");
    assert!(world.approved.records().is_empty());
}

#[cfg(tisty_flag = "community_plugins")]
#[test]
fn what_is_new_is_shown_alone_and_has_to_be_answered_as_when_installing() {
    let mut world = World::with(&[perm("store.own", true)]);
    let asked = [perm("store.own", true), net(), perm("tasks.read", false)];
    let (looked, judged) = world.look("1.1.0", "Ana", &asked);
    let judged = judged.unwrap();

    let card = said(&looked);
    let ids = |which: &str| -> Vec<String> {
        let all = card[which].as_array().unwrap();
        all.iter()
            .map(|one| one["id"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(ids("required"), ["network.fetch"]);
    assert_eq!(ids("optional"), ["tasks.read"]);
    assert_eq!(
        card["warnedRequired"]["ids"],
        serde_json::json!(["network.fetch"])
    );

    let refused = |marked: &Marked| world.update(&judged, marked).unwrap_err().code;
    assert_eq!(refused(&answers(&[NET], false)), "unverified");
    assert_eq!(refused(&answers(&[], true)), "notOffered");
    let unread = Marked {
        accepted: Vec::new(),
        ..answers(&[NET], true)
    };
    assert_eq!(refused(&unread), "warningUnread");
    assert_eq!(world.record().version, "1.0.0");
    assert_eq!(world.app(), "1.0.0");
    assert_eq!(world.approved.records().len(), 1);

    world.update(&judged, &answers(&[NET], true)).unwrap();
    assert_eq!(granted_ids(&world.record()), ["store.own", "network.fetch"]);
}

#[test]
fn what_does_not_take_its_place_is_said_and_touches_nothing() {
    let mut world = World::with(&[perm("store.own", true)]);
    let was = world.record();
    let same = [perm("store.own", true)];
    for (version, author, code) in [
        ("1.0.0", "Ana", "alreadyInstalled"),
        ("0.9.0", "Ana", "notAnUpdate"),
        ("1.1.0", "Leo", "otherAuthor"),
    ] {
        let (looked, judged) = world.look(version, author, &same);
        assert_eq!(said(&looked)["code"], code);
        assert!(judged.is_none());
    }
    assert_eq!(world.record(), was);
}

#[test]
fn a_file_never_replaces_one_that_came_signed_from_the_directory() {
    let mut world = World::with(&[perm("store.own", true)]);
    let signed = Installed {
        provenance: Provenance::Listed,
        ..world.record()
    };
    recorded(&world.cache(), signed).unwrap();

    let (looked, _) = world.look("1.1.0", "Ana", &[perm("store.own", true)]);

    assert_eq!(said(&looked)["code"], "lowerProvenance");
}

#[test]
fn one_whose_files_changed_is_not_updated_as_nobody_can_tell_whose_it_is() {
    let mut world = World::with(&[perm("store.own", true)]);
    std::fs::write(world.cache().join(PACKAGES).join(ID).join("app.js"), "else").unwrap();

    let (looked, _) = world.look("1.1.0", "Ana", &[perm("store.own", true)]);

    assert_eq!(said(&looked)["code"], "unbacked");
}

#[cfg(tisty_flag = "community_plugins")]
#[test]
fn a_permission_taken_back_after_looking_stays_taken_back() {
    let both = [perm("store.own", true), perm("tasks.read", false)];
    let mut world = World::with(&both);
    let (_, judged) = world.look("1.1.0", "Ana", &both);
    let mut without = world.record();
    without.granted.retain(|one| one.id != "tasks.read");
    recorded(&world.cache(), without).unwrap();

    world.update(&judged.unwrap(), &answers(&[], true)).unwrap();

    assert_eq!(granted_ids(&world.record()), ["store.own"]);
}

#[test]
fn a_folder_that_changed_since_it_was_looked_at_leaves_the_one_before() {
    let mut world = World::with(&[perm("store.own", true)]);
    let (_, judged) = world.look("1.1.0", "Ana", &[perm("store.own", true)]);
    std::fs::write(world.folders[1].path().join("app.js"), "else").unwrap();

    let why = world
        .update(&judged.unwrap(), &answers(&[], false))
        .unwrap_err();

    assert_eq!(why.code, "lookAgain");
    world.is_as_it_was();
}

#[test]
fn turning_community_plugins_off_after_looking_leaves_the_one_before() {
    let mut world = World::with(&[perm("store.own", true)]);
    let (_, judged) = world.look("1.1.0", "Ana", &[perm("store.own", true)]);
    held(&world.session).config.plugins_community = Some(false);

    let why = world
        .update(&judged.unwrap(), &answers(&[], false))
        .unwrap_err();

    assert_eq!(why.code, "communityOff");
    world.is_as_it_was();
}

#[cfg(not(tisty_flag = "community_plugins"))]
#[test]
fn a_build_that_takes_no_community_plugins_updates_none_and_leaves_the_one_before() {
    let mut world = World::with(&[perm("store.own", true)]);
    let (_, judged) = world.look("1.1.0", "Ana", &[perm("store.own", true)]);

    let why = world
        .update(&judged.unwrap(), &answers(&[], false))
        .unwrap_err();

    assert_eq!(why.code, "communityOff");
    world.is_as_it_was();
}

#[cfg(tisty_flag = "community_plugins")]
#[test]
fn one_removed_or_replaced_after_looking_is_looked_at_again() {
    let mut world = World::with(&[perm("store.own", true)]);
    let (_, judged) = world.look("1.1.0", "Ana", &[perm("store.own", true)]);
    let judged = judged.unwrap();
    let other = Installed {
        print: "other".to_owned(),
        ..world.record()
    };
    recorded(&world.cache(), other).unwrap();
    assert_eq!(
        world
            .update(&judged, &answers(&[], false))
            .unwrap_err()
            .code,
        "lookAgain"
    );

    std::fs::remove_file(records_at(&world.cache()).join(format!("{ID}.json"))).unwrap();
    assert_eq!(
        world
            .update(&judged, &answers(&[], false))
            .unwrap_err()
            .code,
        "gone"
    );
}

#[cfg(tisty_flag = "community_plugins")]
#[test]
fn a_newer_version_keeps_the_secrets_it_still_asks_for_and_lets_go_of_the_rest() {
    let net =
        r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["a.com","b.com"]}"#;
    let asked = [perm("settings.own", true), net.to_owned()];
    let mut world = World::with(&asked);
    let private = held(&world.session).paths.private();
    crate::plugin_secrets::keep(&private, ID, "moved", "a.com", "one").unwrap();
    crate::plugin_secrets::keep(&private, ID, "gone", "a.com", "two").unwrap();
    crate::plugin_secrets::keep(&private, ID, "stays", "b.com", "three").unwrap();

    let folder = package_at("1.1.0", "Ana", &asked);
    let at = folder.path().join("manifest.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&at).unwrap()).unwrap();
    let secret =
        |id: &str| serde_json::json!({"id": id, "kind": "secret", "title": "Key", "host": "b.com"});
    manifest["contributes"]["settings"] = serde_json::json!([secret("moved"), secret("stays")]);
    std::fs::write(&at, manifest.to_string()).unwrap();
    let (_, judged) = looked_at(folder.path(), true, &world.cache());
    world.folders.push(folder);
    world.update(&judged.unwrap(), &answers(&[], true)).unwrap();

    assert_eq!(world.record().version, "1.1.0");
    let kept: Vec<_> = crate::plugin_secrets::saved(&private, ID)
        .into_iter()
        .collect();
    assert_eq!(kept, [("stays".to_owned(), "b.com".to_owned())]);
    let told = |setting: &str| {
        crate::plugin_secrets::told_to(&private, ID, setting, "b.com")
            .unwrap()
            .map(|one| one.to_string())
    };
    assert_eq!(told("stays").as_deref(), Some("three"));
    assert_eq!(told("moved"), None);
}

// As the directory delivers it: under the key of the officials, whatever this Tisty was built with.
fn official_at(cache: &Path, version: &str, permissions: &[String]) -> (Looked, Judged) {
    let manifest = manifest_text("ideas", &permissions.join(","))
        .replace(r#""version":"1.0.0""#, &format!(r#""version":"{version}""#));
    let contents = BTreeMap::from([
        ("manifest.json".to_owned(), manifest.into_bytes()),
        ("app.js".to_owned(), version.as_bytes().to_vec()),
    ]);
    let package = Package::from_contents(contents.clone()).unwrap();
    let by = tisty_plugin::trust::Vouched {
        provenance: Provenance::ReviewedToChangeTisty,
        by: Some("a".repeat(64)),
    };
    let found = Judged {
        admission: admit(&package, by).unwrap(),
        package,
        source: Source::Held(contents),
        backing: None,
        replaces: None,
    };
    let mut judged = None;
    let looked = carded(found, cache, &mut judged);
    (looked, judged.unwrap())
}

#[test]
fn what_an_official_newly_asks_is_shown_and_answered_whatever_its_class_and_with_the_community_off()
{
    let (state, _, _) = world();
    let cache = tempfile::tempdir().unwrap();
    let cache = cache.path();
    let was = [perm("store.own", true)];
    let (_, first) = official_at(cache, "1.0.0", &was);
    let record = chosen(&first, "all", true, false, cache).unwrap();
    written(cache, &record, &first).unwrap();

    let next = [
        perm("store.own", true),
        perm("tasks.write", true),
        perm("sync.run", false),
    ];
    let (looked, judged) = official_at(cache, "1.1.0", &next);

    let card = said(&looked);
    let ids = |which: &str| -> Vec<&str> {
        let all = card[which].as_array().unwrap();
        all.iter().map(|one| one["id"].as_str().unwrap()).collect()
    };
    assert_eq!(card["official"], true);
    assert_eq!(card["replaces"], "1.0.0");
    assert_eq!(ids("required"), ["tasks.write"]);
    assert_eq!(ids("optional"), ["sync.run"]);
    let answer = |taken: &[&str]| {
        let marked = answers(taken, false);
        super::updates::answered(&judged, &marked, false, cache, &state)
    };
    assert_eq!(answer(&[]).unwrap_err().code, "notOffered");
    assert_eq!(answer(&["sync.run"]).unwrap_err().code, "notOffered");
    let key = card["required"][0]["key"].as_str().unwrap();
    let record = answer(&[key]).unwrap();
    assert_eq!(granted_ids(&record), ["store.own", "tasks.write"]);
}

#[test]
fn the_installers_copy_that_goes_back_waiting_can_be_answered_unless_the_newer_one_still_opens() {
    let (state, _, _) = world();
    let cache = tempfile::tempdir().unwrap();
    let cache = cache.path();
    let (_, newer) = official_at(cache, "2.0.0", &[perm("store.own", true)]);
    let record = chosen(&newer, "all", true, false, cache).unwrap();
    assert!(record.sealed_by.is_some());
    written(cache, &record, &newer).unwrap();
    let asked = [perm("store.own", true), perm("tasks.write", true)];
    let manifest = manifest_text("ideas", &asked.join(","));
    let contents = BTreeMap::from([("manifest.json".to_owned(), manifest.into_bytes())]);
    let print = Package::from_contents(contents.clone()).unwrap().print();
    let look = || {
        let mut judged = None;
        let looked = judged_own(contents.clone(), &[("ideas", &print)], cache, &mut judged);
        (looked, judged)
    };

    let (looked, judged) = look();
    let card = said(&looked);
    let key = card["required"][0]["key"].as_str().unwrap();
    assert_eq!(card["required"][0]["id"], "tasks.write");
    let judged = judged.unwrap();
    let marked = answers(&[key], false);
    let record = super::updates::answered(&judged, &marked, false, cache, &state).unwrap();
    assert_eq!(record.version, "1.0.0");
    assert_eq!(granted_ids(&record), ["store.own", "tasks.write"]);

    let seal = cache
        .join(tisty_plugin::backing::BACKINGS)
        .join("ideas.json");
    std::fs::create_dir_all(seal).unwrap();
    let (looked, judged) = look();
    assert_eq!(said(&looked)["code"], "notAnUpdate");
    assert!(judged.is_none());
}
