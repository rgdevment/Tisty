use super::updates::{Open, updated};
use super::*;
use crate::plugin_bridge::Approved;
use crate::plugin_bundled::tests::{carried as carried_all, kept_back, waits};
use crate::plugin_bundled::{away, mark_removed, settle_one, unmark_removed};

// Its folder goes last: Windows deletes none that still holds an open store.
struct Here {
    session: Mutex<Session>,
    resources: PathBuf,
    _tmp: tempfile::TempDir,
}

// Community plugins stay off all along: Tisty's own never wait for that switch.
fn here() -> Here {
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let mut session = Session::at(paths).unwrap();
    session.config.plugins_community = Some(false);
    let resources = tmp.path().join("resources");
    std::fs::create_dir_all(&resources).unwrap();
    std::fs::rename(
        carried_all(),
        resources.join(crate::plugin_bundled::CARRIED),
    )
    .unwrap();
    Here {
        _tmp: tmp,
        session: Mutex::new(session),
        resources,
    }
}

impl Here {
    fn paths(&self) -> tisty_core::Paths {
        held(&self.session).paths.clone()
    }

    fn cache(&self) -> PathBuf {
        self.paths().plugins()
    }

    fn carried(&self) -> PathBuf {
        self.resources.join(crate::plugin_bundled::CARRIED)
    }

    fn look(&self, id: &str) -> (serde_json::Value, Option<Judged>) {
        let mut judged = None;
        let contents = copy_of(&self.resources, id).unwrap();
        let looked = judged_own(contents, backed_by(), &self.cache(), &mut judged);
        (said(&looked), judged)
    }

    fn settle(&self, id: &str) -> tisty_plugin::bundled::Settled {
        settle_one(&self.carried(), &self.cache(), id, backed_by()).unwrap()
    }
}

fn ids(all: &serde_json::Value) -> Vec<&str> {
    let all = all.as_array().unwrap().iter();
    all.map(|one| one["id"].as_str().unwrap()).collect()
}

fn marked(taken: &[&str]) -> Marked {
    Marked {
        taken: taken.iter().map(|one| (*one).to_owned()).collect(),
        ..Marked::default()
    }
}

#[test]
fn one_of_tistys_own_removed_is_installed_again_through_the_card_with_community_plugins_off() {
    let here = here();
    let (cache, private) = (here.cache(), here.paths().private());
    here.settle("brainsty");
    let own = crate::plugin_own::file(&private, "brainsty");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, "mine").unwrap();

    removed(&here.paths(), &record_of(&cache, "brainsty").unwrap()).unwrap();
    assert!(!own.exists());
    assert_eq!(
        here.settle("brainsty"),
        tisty_plugin::bundled::Settled::Declined
    );

    let (card, judged) = here.look("brainsty");
    let judged = judged.unwrap();
    assert_eq!(card["official"], true);
    assert_eq!(card["replaces"], serde_json::Value::Null);
    assert_eq!(card["warnedRequired"], serde_json::Value::Null);
    assert!(ids(&card["required"]).contains(&"links.read"));
    assert_eq!(
        ids(&card["optional"]),
        ["docs.locked", "events.hear", "events.hear"]
    );
    assert_eq!(away(&here.resources, &cache, "en").len(), 1);

    let state = std::sync::Arc::clone(&held(&here.session).state);
    let record = chosen_record(&judged, &marked(&[]), false, &cache, &state).unwrap();
    assert!(!taken_back(&record, &judged, &Keyring::at(&cache)));
    laid_down(&private, &cache, &record, &judged).unwrap();
    unmark_removed(&cache, "brainsty").unwrap();

    assert!(!granted_ids(&record_of(&cache, "brainsty").unwrap()).contains(&"docs.locked"));
    assert!(!is_turned_off(&cache, "brainsty"));
    assert!(away(&here.resources, &cache, "en").is_empty());
    assert_eq!(
        here.settle("brainsty"),
        tisty_plugin::bundled::Settled::Current
    );
}

#[test]
fn one_whose_new_version_asks_more_waits_and_is_answered_in_the_same_card() {
    let here = here();
    let cache = here.cache();
    kept_back(&here.carried(), &cache);
    crate::plugin_health::paused(&cache, "brainsty", true).unwrap();
    let open = Open {
        approved: &Approved::default(),
        live: None,
    };

    let (card, judged) = here.look("brainsty");
    let judged = judged.unwrap();
    assert_eq!(card["replaces"], "0.0.1");
    assert_eq!(ids(&card["required"]), ["ui.open"]);
    assert_eq!(ids(&card["optional"]), [""; 0]);

    let refused = updated(&here.session, &open, &judged, &marked(&[])).unwrap_err();
    assert_eq!(refused.code, "notOffered");
    assert_eq!(record_of(&cache, "brainsty").unwrap().version, "0.0.1");
    assert!(waits(&cache));

    let key = card["required"][0]["key"].as_str().unwrap();
    updated(&here.session, &open, &judged, &marked(&[key])).unwrap();

    assert!(granted_ids(&record_of(&cache, "brainsty").unwrap()).contains(&"ui.open"));
    assert!(!waits(&cache));
    assert_eq!(
        here.settle("brainsty"),
        tisty_plugin::bundled::Settled::Current
    );
}

// What a Tisty closed between the two renames of an update leaves.
#[test]
fn one_whose_update_was_cut_short_is_whole_at_the_next_start_and_can_be_answered_again() {
    let here = here();
    let cache = here.cache();
    kept_back(&here.carried(), &cache);
    let packages = cache.join(PACKAGES);
    let was = std::fs::read(packages.join("brainsty/view.js")).unwrap();
    std::fs::rename(
        packages.join("brainsty"),
        packages.join(".brainsty.outgoing"),
    )
    .unwrap();
    std::fs::create_dir_all(packages.join(".brainsty.incoming")).unwrap();

    crate::plugin_swap::mended(&cache);
    assert!(matches!(
        here.settle("brainsty"),
        tisty_plugin::bundled::Settled::Paused(_)
    ));
    let (_, judged) = here.look("brainsty");
    let open = Open {
        approved: &Approved::default(),
        live: None,
    };
    let key = key_of("ui.open", &Reach::Everything);
    updated(&here.session, &open, &judged.unwrap(), &marked(&[&key])).unwrap();

    assert_ne!(
        std::fs::read(packages.join("brainsty/view.js")).unwrap(),
        was
    );
    assert_eq!(
        here.settle("brainsty"),
        tisty_plugin::bundled::Settled::Current
    );
    assert!(!packages.join(".brainsty.outgoing").exists());
}

#[test]
fn one_already_up_to_date_has_nothing_to_install() {
    let here = here();
    here.settle("brainsty");

    let (card, judged) = here.look("brainsty");

    assert_eq!(card["code"], "alreadyInstalled");
    assert!(judged.is_none());
}

#[test]
fn a_copy_this_tisty_was_not_built_with_is_not_let_in_as_its_own() {
    let here = here();
    mark_removed(&here.cache(), "brainsty").unwrap();
    std::fs::write(here.carried().join("brainsty").join("view.js"), b"else").unwrap();

    let (card, judged) = here.look("brainsty");

    assert_eq!(card["code"], "reserved");
    assert!(judged.is_none());
}
