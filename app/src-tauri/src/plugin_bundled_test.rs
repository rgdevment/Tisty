use std::path::PathBuf;
use std::sync::LazyLock;

use tisty_plugin::keys::Keys;
use tisty_plugin::record::Grant;

use super::*;
use crate::plugin_open::Opened;

fn listed(cache: &Path) -> Vec<(Installed, Opened)> {
    crate::plugin_open::listed(cache, &backs_at(cache))
}

fn samples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/officials")
}

static SAMPLED: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| {
    let print = |id: &str| approved::laid(&samples().join(id)).unwrap().print();
    OFFICIALS
        .into_iter()
        .map(|id| (id, &*print(id).leak()))
        .collect()
});

pub fn backed_by() -> Prints<'static> {
    &SAMPLED
}

pub(crate) fn carried() -> PathBuf {
    let room = tempfile::tempdir().unwrap().keep();
    for id in OFFICIALS {
        let mut contents = BTreeMap::new();
        read(&samples().join(id), "", &mut contents).unwrap();
        for (name, bytes) in &contents {
            let file = room.join(id).join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, bytes).unwrap();
        }
    }
    room
}

#[test]
fn the_carried_copy_installs_once_and_opens_from_the_cache() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());

    let first = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();
    let again = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(matches!(first, Settled::Installed(_)), "{first:?}");
    assert_eq!(again, Settled::Current);
    let opened = listed(cache.path());
    assert_eq!(opened.len(), 1);
    assert_eq!(opened[0].1.id, "brainsty");
    assert_eq!(opened[0].1.contributes.views[0].entry, "view.html");
    assert!(shows_locked(cache.path()));
}

fn shows_locked(cache: &Path) -> bool {
    let record = record_in(cache, "brainsty").unwrap();
    record.granted.iter().any(|one| one.id == "docs.locked")
}

fn locked_turned_off(cache: &Path) {
    let mut record = record_in(cache, "brainsty").unwrap();
    record.granted.retain(|one| one.id != "docs.locked");
    let at = cache.join(RECORDS).join("brainsty.json");
    std::fs::write(at, serde_json::to_vec(&record).unwrap()).unwrap();
}

#[test]
fn what_the_person_turned_off_stays_off_when_the_copy_is_repaired_or_brought_back() {
    let resources = resources_with(carried());
    let carried = resources.join(CARRIED);
    let record = |cache: &Path| cache.join(RECORDS).join("brainsty.json");
    let package = |cache: &Path| cache.join(PACKAGES).join("brainsty");
    let repaired = |cache: &Path| {
        settle_one(&carried, cache, "brainsty", backed_by()).unwrap();
    };
    let after: [&dyn Fn(&Path); 4] = [
        &|cache| {
            std::fs::write(package(cache).join("view.js"), b"x").unwrap();
            repaired(cache);
        },
        &|cache| {
            std::fs::remove_dir_all(package(cache)).unwrap();
            repaired(cache);
        },
        &|cache| {
            std::fs::write(record(cache), b"{not json").unwrap();
            repaired(cache);
        },
        &|cache| {
            std::fs::remove_file(record(cache)).unwrap();
            repaired(cache);
        },
    ];

    for (which, happens) in after.iter().enumerate() {
        let cache = tempfile::tempdir().unwrap();
        settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();
        assert!(shows_locked(cache.path()), "{which}");
        locked_turned_off(cache.path());

        happens(cache.path());

        assert_eq!(listed(cache.path()).len(), 1, "{which}");
        assert!(!shows_locked(cache.path()), "{which}");
    }
}

#[test]
fn a_removed_copy_is_not_brought_back() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    std::fs::create_dir_all(cache.path().join(REMOVED)).unwrap();
    std::fs::write(cache.path().join(REMOVED).join("brainsty"), b"").unwrap();

    let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert_eq!(settled, Settled::Declined);
    assert!(listed(cache.path()).is_empty());
    assert!(!cache.path().join(PACKAGES).join("brainsty").exists());
}

#[test]
fn a_carried_copy_that_is_not_the_one_tisty_was_built_with_is_refused() {
    let change: [fn(&Path); 3] = [
        |copy| std::fs::write(copy.join("view.html"), "<p>other</p>").unwrap(),
        |copy| std::fs::write(copy.join("more.js"), "1").unwrap(),
        |copy| std::fs::remove_file(copy.join("view.css")).unwrap(),
    ];
    for change in change {
        let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
        change(&carried.join("brainsty"));

        let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

        assert!(matches!(settled, Settled::Refused(_)), "{settled:?}");
        assert!(listed(cache.path()).is_empty());
    }
}

fn laid_by_the_build() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("officials")
}

#[test]
fn the_window_and_tisty_mcp_are_built_with_the_officials_fixed_and_no_other() {
    let told_to_agents =
        tisty_plugin::published::prints(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let compiled: Vec<(String, String)> = PRINTS
        .iter()
        .map(|(id, print)| ((*id).to_owned(), (*print).to_owned()))
        .collect();

    assert_eq!(compiled, told_to_agents);
    for (id, print) in compiled {
        let laid = approved::laid(&laid_by_the_build().join(&id)).unwrap();
        assert_eq!(laid.print(), print, "{id}");
    }
}

#[test]
fn every_name_an_official_goes_by_is_taken() {
    let carried = PRINTS.iter().map(|(id, _)| laid_by_the_build().join(id));

    for home in OFFICIALS
        .map(|id| samples().join(id))
        .into_iter()
        .chain(carried)
    {
        let locales = std::fs::read_dir(home.join("locales"))
            .into_iter()
            .flatten()
            .map(|one| one.unwrap().path())
            .filter(|one| one.extension().is_some_and(|end| end == "json"));
        let manifest = home.join("manifest.json");
        for file in locales.chain([manifest.clone()]) {
            let bytes =
                std::fs::read(&file).unwrap_or_else(|why| panic!("{}: {why}", file.display()));
            let said: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            let name = said["name"].as_str();
            assert!(file != manifest || name.is_some(), "{}", file.display());
            if let Some(name) = name {
                assert!(
                    tisty_plugin::names::passes_for_tistys(name),
                    "{}: {name}",
                    file.display()
                );
            }
        }
    }
}

#[test]
fn a_tampered_cache_copy_is_replaced_by_the_carried_one_on_the_next_start() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let Settled::Installed(mut record) =
        settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap()
    else {
        panic!("not installed");
    };
    record.version = "0.1.0".to_owned();
    record.print = "old".to_owned();
    record.granted.push(Grant {
        id: "docs.locked".to_owned(),
        required: false,
        reach: tisty_plugin::manifest::Reach::Everything,
        within: None,
    });
    std::fs::write(
        cache.path().join(RECORDS).join("brainsty.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
    std::fs::write(cache.path().join(PACKAGES).join("brainsty/view.js"), b"x").unwrap();

    let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    let Settled::Updated(record) = settled else {
        panic!("{settled:?}");
    };
    assert!(record.granted.iter().any(|one| one.id == "docs.locked"));
    assert_eq!(listed(cache.path()).len(), 1);
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join(".brainsty.incoming")
            .exists()
    );
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join(".brainsty.outgoing")
            .exists()
    );
}

#[test]
fn nothing_carried_leaves_the_cache_as_it_was() {
    let (carried, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());

    assert!(settle_one(carried.path(), cache.path(), "brainsty", backed_by()).is_err());
    assert!(!cache.path().join(PACKAGES).exists());
}

#[test]
fn the_installer_carries_the_package_where_the_app_reads_it() {
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let resources = &conf["bundle"]["resources"];
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let laid = manifest.join("officials");

    assert_eq!(resources["officials"], CARRIED);
    assert_eq!(resources["resources/guide"], "resources/guide");
    let mut ids: Vec<String> = std::fs::read_dir(&laid)
        .unwrap()
        .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    ids.sort();
    let compiled: Vec<&str> = PRINTS.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, compiled);
    let cache = tempfile::tempdir().unwrap();
    for id in compiled {
        assert!(laid.join(id).join("manifest.json").is_file(), "{id}");
        let settled = settle_one(&laid, cache.path(), id, PRINTS).unwrap();
        assert!(
            matches!(settled, Settled::Installed(_)),
            "{id}: {settled:?}"
        );
    }
}

#[test]
fn a_tisty_built_with_no_official_starts_with_none_and_leaves_what_was_there() {
    let (nothing, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    settle_one(&carried(), cache.path(), "diary", backed_by()).unwrap();

    let settled = settle_officials(nothing.path(), cache.path());

    assert!(settled.iter().all(|(_, outcome)| outcome.is_err()));
    assert_eq!(ids_open(cache.path()), ["diary"]);
}

#[test]
fn an_unreadable_record_is_taken_for_no_record_and_the_copy_installs_again() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    std::fs::create_dir_all(cache.path().join(RECORDS)).unwrap();
    std::fs::write(
        cache.path().join(RECORDS).join("brainsty.json"),
        b"{not json",
    )
    .unwrap();

    let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(matches!(settled, Settled::Installed(_)), "{settled:?}");
    assert_eq!(listed(cache.path()).len(), 1);
}

#[test]
fn the_leftovers_of_an_interrupted_install_do_not_get_in_the_way() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let stale = cache.path().join(PACKAGES).join(".brainsty.incoming");
    std::fs::create_dir_all(&stale).unwrap();
    std::fs::write(stale.join("junk.js"), b"x").unwrap();

    let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(matches!(settled, Settled::Installed(_)), "{settled:?}");
    assert!(!stale.exists());
    assert!(
        !cache
            .path()
            .join(PACKAGES)
            .join("brainsty/junk.js")
            .exists()
    );
}

#[test]
fn another_plugin_removed_does_not_keep_the_official_from_installing() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    std::fs::create_dir_all(cache.path().join(REMOVED)).unwrap();
    std::fs::write(cache.path().join(REMOVED).join("other"), b"").unwrap();

    let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(matches!(settled, Settled::Installed(_)), "{settled:?}");
}

#[test]
fn a_damaged_cache_copy_is_laid_down_again_and_keeps_its_grants() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();
    std::fs::write(cache.path().join(PACKAGES).join("brainsty/view.js"), b"x").unwrap();
    assert!(listed(cache.path()).is_empty());

    let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert_eq!(settled, Settled::Current);
    let opened = listed(cache.path());
    assert_eq!(opened.len(), 1);
    assert!(opened[0].1.granted.contains(&"docs.locked".to_owned()));
}

#[test]
fn a_cache_copy_with_a_file_gone_or_one_too_many_gets_the_carried_one_and_keeps_its_grants() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();
    let copy = cache.path().join(PACKAGES).join("brainsty");
    let record = cache.path().join(RECORDS).join("brainsty.json");
    let granted = std::fs::read(&record).unwrap();
    let whole = |copy: &Path| {
        let mut contents = BTreeMap::new();
        read(copy, "", &mut contents).unwrap();
        contents
    };
    let was = whole(&copy);
    let damages: [fn(&Path); 2] = [
        |copy| std::fs::remove_file(copy.join("view.css")).unwrap(),
        |copy| std::fs::write(copy.join("review.json"), b"{}").unwrap(),
    ];

    for damage in damages {
        damage(&copy);

        let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

        assert_eq!(settled, Settled::Current);
        assert!(whole(&copy) == was);
        assert_eq!(std::fs::read(&record).unwrap(), granted);
    }
}

#[test]
fn two_starts_at_once_leave_one_whole_copy() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let resources = tempfile::tempdir().unwrap().keep();
    std::fs::rename(carried, resources.join(CARRIED)).unwrap();
    let both: Vec<_> = (0..2)
        .map(|_| {
            let (resources, cache) = (resources.clone(), cache.path().to_path_buf());
            std::thread::spawn(move || settle_officials(&resources, &cache))
        })
        .collect();
    for one in both {
        assert!(
            one.join()
                .unwrap()
                .iter()
                .all(|(_, outcome)| outcome.is_ok())
        );
    }

    assert_eq!(listed(cache.path()).len(), OFFICIALS.len());
}

const GRANTS: &[u8] = b"{\"id\":\"brainsty\",\"granted\":[{\"id\":\"docs.read\"}]}";

fn kept_once_in_the_cache(cache: &Path) {
    let package = cache.join(PACKAGES).join("brainsty");
    std::fs::create_dir_all(package.join("deep")).unwrap();
    std::fs::write(package.join("index.html"), b"<html>").unwrap();
    std::fs::write(package.join("deep").join("a.js"), b"let a;").unwrap();
    std::fs::create_dir_all(cache.join(REMOVED)).unwrap();
    std::fs::write(cache.join(REMOVED).join("other"), b"").unwrap();
    std::fs::write(cache.join(HEALTH), b"{\"brainsty\":1}").unwrap();
    std::fs::write(cache.join(LAUNCHES), b"[1,2]").unwrap();
    std::fs::create_dir_all(cache.join(RECORDS)).unwrap();
    std::fs::write(cache.join(RECORDS).join("brainsty.json"), GRANTS).unwrap();
}

fn names_in_cache(cache: &Path) -> Vec<&'static str> {
    [PACKAGES, REMOVED, HEALTH, LAUNCHES, RECORDS]
        .into_iter()
        .filter(|one| cache.join(one).exists())
        .collect()
}

#[test]
fn what_the_cache_held_of_the_plugins_moves_home_and_leaves_the_cache_without_it() {
    let room = tempfile::tempdir().unwrap();
    let (cache, home) = (room.path().join("cache"), room.path().join("home"));
    kept_once_in_the_cache(&cache);

    moved_home(&cache, &home);

    assert!(
        names_in_cache(&cache).is_empty(),
        "{:?}",
        names_in_cache(&cache)
    );
    assert_eq!(
        std::fs::read(
            home.join(PACKAGES)
                .join("brainsty")
                .join("deep")
                .join("a.js")
        )
        .unwrap(),
        b"let a;"
    );
    assert_eq!(
        std::fs::read(home.join(PACKAGES).join("brainsty").join("index.html")).unwrap(),
        b"<html>"
    );
    assert!(home.join(REMOVED).join("other").exists());
    assert_eq!(
        std::fs::read(home.join(HEALTH)).unwrap(),
        b"{\"brainsty\":1}"
    );
    assert_eq!(std::fs::read(home.join(LAUNCHES)).unwrap(), b"[1,2]");
}

#[test]
fn the_records_arrive_with_their_grants_byte_for_byte() {
    let room = tempfile::tempdir().unwrap();
    let (cache, home) = (room.path().join("cache"), room.path().join("home"));
    kept_once_in_the_cache(&cache);

    moved_home(&cache, &home);

    assert_eq!(
        std::fs::read(home.join(RECORDS).join("brainsty.json")).unwrap(),
        GRANTS
    );
}

#[test]
fn what_is_already_at_home_wins_over_the_cache_copy() {
    let room = tempfile::tempdir().unwrap();
    let (cache, home) = (room.path().join("cache"), room.path().join("home"));
    kept_once_in_the_cache(&cache);
    std::fs::create_dir_all(home.join(RECORDS)).unwrap();
    std::fs::write(home.join(RECORDS).join("brainsty.json"), b"newer").unwrap();
    std::fs::write(home.join(HEALTH), b"home health").unwrap();

    moved_home(&cache, &home);

    assert_eq!(
        std::fs::read(home.join(RECORDS).join("brainsty.json")).unwrap(),
        b"newer"
    );
    assert_eq!(std::fs::read(home.join(HEALTH)).unwrap(), b"home health");
    assert!(names_in_cache(&cache).is_empty());
}

#[test]
fn moving_twice_changes_nothing() {
    let room = tempfile::tempdir().unwrap();
    let (cache, home) = (room.path().join("cache"), room.path().join("home"));
    kept_once_in_the_cache(&cache);

    moved_home(&cache, &home);
    moved_home(&cache, &home);

    assert_eq!(
        std::fs::read(home.join(RECORDS).join("brainsty.json")).unwrap(),
        GRANTS
    );
    assert!(
        home.join(PACKAGES)
            .join("brainsty")
            .join("index.html")
            .exists()
    );
    assert!(names_in_cache(&cache).is_empty());
}

#[test]
fn a_move_cut_short_is_finished_on_the_next_start() {
    let room = tempfile::tempdir().unwrap();
    let (cache, home) = (room.path().join("cache"), room.path().join("home"));
    std::fs::create_dir_all(home.join(PACKAGES).join("brainsty")).unwrap();
    std::fs::write(
        home.join(PACKAGES).join("brainsty").join("index.html"),
        b"<html>",
    )
    .unwrap();
    std::fs::create_dir_all(cache.join(RECORDS)).unwrap();
    std::fs::write(cache.join(RECORDS).join("brainsty.json"), GRANTS).unwrap();
    std::fs::create_dir_all(cache.join(PACKAGES).join("brainsty")).unwrap();
    std::fs::write(
        cache.join(PACKAGES).join("brainsty").join("index.html"),
        b"stale",
    )
    .unwrap();

    moved_home(&cache, &home);

    assert_eq!(
        std::fs::read(home.join(RECORDS).join("brainsty.json")).unwrap(),
        GRANTS
    );
    assert_eq!(
        std::fs::read(home.join(PACKAGES).join("brainsty").join("index.html")).unwrap(),
        b"<html>"
    );
    assert!(names_in_cache(&cache).is_empty());
}

#[test]
fn nothing_in_the_cache_creates_no_home_folder() {
    let room = tempfile::tempdir().unwrap();
    let (cache, home) = (room.path().join("cache"), room.path().join("home"));
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("index.json"), b"something else").unwrap();

    moved_home(&cache, &home);

    assert!(!home.exists());
    assert!(cache.join("index.json").exists());
}

#[test]
fn a_cache_that_does_not_exist_creates_no_home_folder() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path().join("home");

    moved_home(&room.path().join("missing"), &home);

    assert!(!home.exists());
}

pub(crate) fn resources_with(carried: PathBuf) -> PathBuf {
    let resources = tempfile::tempdir().unwrap().keep();
    std::fs::rename(carried, resources.join(CARRIED)).unwrap();
    resources
}

#[test]
fn marking_an_official_removed_keeps_it_from_coming_back_at_the_next_settle() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();
    std::fs::remove_dir_all(cache.path().join(PACKAGES).join("brainsty")).unwrap();
    std::fs::remove_file(cache.path().join(RECORDS).join("brainsty.json")).unwrap();

    mark_removed(cache.path(), "brainsty").unwrap();
    let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert_eq!(settled, Settled::Declined);
    assert!(listed(cache.path()).is_empty());
    assert!(!cache.path().join(PACKAGES).join("brainsty").exists());
    assert!(!cache.path().join(RECORDS).join("brainsty.json").exists());
}

#[test]
fn a_removed_official_that_is_carried_is_listed_away_named_in_the_persons_language() {
    let cache = tempfile::tempdir().unwrap();
    let resources = resources_with(carried());
    mark_removed(cache.path(), "diary").unwrap();

    for (tongue, name) in [
        ("en", "Diary"),
        ("es", "Diario"),
        ("fr", "Journal"),
        ("de", "Diary"),
    ] {
        assert_eq!(
            away(&resources, cache.path(), tongue),
            [("diary", name.to_owned())]
        );
    }
}

#[test]
fn an_official_goes_by_the_name_tisty_gave_it_whatever_its_record_says() {
    let resources = resources_with(carried());
    let cache = tempfile::tempdir().unwrap();
    settle_one(&resources.join(CARRIED), cache.path(), "diary", backed_by()).unwrap();
    let mut record = record_in(cache.path(), "diary").unwrap();
    record.name = "Another".to_owned();

    let named = |record: &Installed, tongue| named(Some(&resources), cache.path(), record, tongue);
    assert_eq!(named(&record, "es"), "Diario");
    assert_ne!(named(&record, "en"), "Another");

    record.id = "kanban-board".to_owned();
    assert_eq!(named(&record, "es"), "Another");
}

#[test]
fn any_other_goes_by_its_name_in_the_persons_language_while_its_files_are_the_ones_approved() {
    let cache = tempfile::tempdir().unwrap();
    let mut record = from_the_index(cache.path(), |_| ());
    let at = cache.path().join(PACKAGES).join("open-tasks");
    std::fs::rename(cache.path().join(PACKAGES).join("brainsty"), &at).unwrap();
    let manifest = std::fs::read_to_string(at.join("manifest.json")).unwrap();
    let manifest = manifest.replace(r#""id":"brainsty""#, r#""id":"open-tasks""#);
    std::fs::write(at.join("manifest.json"), manifest).unwrap();
    std::fs::create_dir(at.join("locales")).unwrap();
    for (tongue, name) in [("en", "Open tasks"), ("es", "Tareas abiertas")] {
        let said = format!(r#"{{"name":"{name}","description":"A board."}}"#);
        std::fs::write(at.join("locales").join(format!("{tongue}.json")), said).unwrap();
    }
    record.id = "open-tasks".to_owned();
    record.print = approved::laid(&at).unwrap().print();
    let named = |tongue| named(None, cache.path(), &record, tongue);

    assert_eq!(named("es"), "Tareas abiertas");
    assert_eq!(named("en"), "Open tasks");
    assert_eq!(named("fr"), "Open tasks");
    std::fs::write(at.join("app.js"), b"changed").unwrap();
    assert_eq!(named("es"), record.name);
}

#[test]
fn only_a_copy_of_one_of_tistys_own_is_read_from_the_installer() {
    let resources = resources_with(carried());

    assert!(
        copy_of(&resources, "diary")
            .unwrap()
            .contains_key("manifest.json")
    );
    assert!(copy_of(&resources, "kanban-board").is_none());
    assert!(copy_of(&resources, "../plugins/diary").is_none());
}

#[test]
fn nothing_is_listed_away_when_no_official_was_removed() {
    let cache = tempfile::tempdir().unwrap();
    let resources = resources_with(carried());
    mark_removed(cache.path(), "other").unwrap();

    assert!(away(&resources, cache.path(), "en").is_empty());
}

#[test]
fn nothing_is_listed_away_when_the_carried_copy_is_missing() {
    let (resources, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    mark_removed(cache.path(), "brainsty").unwrap();

    assert!(away(resources.path(), cache.path(), "en").is_empty());
}

#[test]
fn nothing_is_listed_away_once_the_mark_is_cleared() {
    let cache = tempfile::tempdir().unwrap();
    let resources = resources_with(carried());
    mark_removed(cache.path(), "brainsty").unwrap();
    unmark_removed(cache.path(), "brainsty").unwrap();

    assert!(away(&resources, cache.path(), "en").is_empty());
}

#[test]
fn clearing_the_mark_of_an_id_never_marked_is_fine() {
    let cache = tempfile::tempdir().unwrap();

    assert!(unmark_removed(cache.path(), "brainsty").is_ok());
    mark_removed(cache.path(), "brainsty").unwrap();
    assert!(unmark_removed(cache.path(), "brainsty").is_ok());
    assert!(unmark_removed(cache.path(), "brainsty").is_ok());
}

#[test]
fn the_carried_copy_opens_with_its_words_in_each_language_in_the_shape_the_window_reads() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    let opened = listed(cache.path());
    let said = serde_json::to_value(&opened[0].1).unwrap();

    assert_eq!(said["locales"]["es"]["name"], "Brainsty");
    assert_eq!(said["locales"]["es"]["views"]["brainsty"], "Brainsty");
    assert_eq!(said["locales"]["en"]["name"], said["name"]);
    assert!(said["locales"]["fr"]["commands"].is_null());
}

const ASKED: &str = "ui.open";

// An older version of brainsty installed, from before it asked for `ui.open`.
pub(crate) fn kept_back(carried: &Path, cache: &Path) -> Installed {
    let Settled::Installed(mut record) =
        settle_one(carried, cache, "brainsty", backed_by()).unwrap()
    else {
        panic!("not installed");
    };
    record.version = "0.0.1".to_owned();
    record.print = "old".to_owned();
    record.granted.retain(|one| one.id != ASKED);
    record.declared.retain(|one| one.id != ASKED);
    std::fs::write(
        cache.join(RECORDS).join("brainsty.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
    std::fs::write(cache.join(PACKAGES).join("brainsty/view.js"), b"old").unwrap();
    record
}

fn disk_of(cache: &Path) -> (Vec<u8>, Vec<u8>) {
    (
        std::fs::read(cache.join(RECORDS).join("brainsty.json")).unwrap(),
        std::fs::read(cache.join(PACKAGES).join("brainsty/view.js")).unwrap(),
    )
}

#[test]
fn a_new_version_asking_for_a_permission_never_approved_is_paused_and_nothing_is_laid_down() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    kept_back(&carried, cache.path());
    let before = disk_of(cache.path());

    let settled = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(matches!(settled, Settled::Paused(_)), "{settled:?}");
    assert_eq!(disk_of(cache.path()), before);
    assert_eq!(record_in(cache.path(), "brainsty").unwrap().print, "old");
}

#[test]
fn the_paused_official_is_given_with_the_permission_it_asks_for() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    kept_back(&carried, cache.path());

    let paused = paused_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    let asks: Vec<&str> = paused.asks.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(asks, [ASKED]);
    assert_ne!(paused.record.version, "0.0.1");
}

#[test]
fn nothing_is_given_as_paused_when_the_official_is_current() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(paused_one(&carried, cache.path(), "brainsty", backed_by()).is_none());
}

#[test]
fn a_start_leaves_the_newer_one_of_the_index_while_it_opens_and_puts_its_own_back_when_it_does_not()
{
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let Settled::Installed(mut newer) =
        settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap()
    else {
        panic!("not installed");
    };
    let at = cache.path().join(PACKAGES).join("brainsty");
    let manifest = std::fs::read_to_string(at.join("manifest.json")).unwrap();
    let ahead = manifest.replacen(
        &format!("\"version\": \"{}\"", newer.version),
        "\"version\": \"99.0.0\"",
        1,
    );
    assert_ne!(ahead, manifest);
    std::fs::write(at.join("manifest.json"), ahead).unwrap();
    newer.version = "99.0.0".to_owned();
    newer.print = approved::laid(&at).unwrap().print();
    newer.sealed_by = Some("a".repeat(64));
    let record = cache.path().join(RECORDS).join("brainsty.json");
    std::fs::write(&record, serde_json::to_vec(&newer).unwrap()).unwrap();
    let settled = |backs: Backs<'_>| {
        weighed_by(&carried, cache.path(), "brainsty", backed_by(), backs)
            .unwrap()
            .settled
    };

    assert_eq!(settled(&|_, _| true), Settled::Current);
    assert!(matches!(settled(&|_, _| false), Settled::Updated(_)));

    let done = settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(matches!(done, Settled::Updated(_)), "{done:?}");
    assert_ne!(
        record_in(cache.path(), "brainsty").unwrap().version,
        "99.0.0",
        "no seal is kept beside it, so nothing backs it"
    );
    assert_eq!(ids_open(cache.path()), ["brainsty"]);
}

// The brainsty 99.0.0 the samples seal, as the index leaves it installed.
fn from_the_index(cache: &Path, change: impl FnOnce(&mut serde_json::Value)) -> Installed {
    let samples = crate::plugin_samples::samples();
    let at = cache.join(PACKAGES).join("brainsty");
    std::fs::create_dir_all(&at).unwrap();
    let manifest = r#"{"id":"brainsty","name":"Kanban","version":"99.0.0","api":"1.0.0","description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[],"contributes":{}}"#;
    std::fs::write(at.join("manifest.json"), manifest).unwrap();
    std::fs::write(at.join("app.js"), b"x").unwrap();
    // All that the copy of the installer asks was answered before, so nothing of it waits.
    let own = Package::from_contents(copy_of(&resources_with(carried()), "brainsty").unwrap());
    let asked = tisty_plugin::manifest::read(own.unwrap().manifest()).unwrap();
    let asked: Vec<Grant> = asked.permissions.iter().map(Grant::of).collect();
    let mut said = serde_json::json!({
        "id": "brainsty", "name": "Kanban", "version": "99.0.0", "api": "1.0.0",
        "print": approved::laid(&at).unwrap().print(),
        "provenance": tisty_plugin::trust::Provenance::ReviewedToChangeTisty,
        "sealed_by": samples.officials.print(), "declared": asked, "granted": asked
    });
    change(&mut said);
    std::fs::create_dir_all(cache.join(RECORDS)).unwrap();
    std::fs::write(cache.join(RECORDS).join("brainsty.json"), said.to_string()).unwrap();
    let backing = backing::Backing {
        keys: samples.signed["naming-officials"].clone(),
        seal: samples.signed["own-far-ahead"].clone(),
    };
    backing::keep(cache, "brainsty", Some(&backing)).unwrap();
    record_in(cache, "brainsty").unwrap()
}

fn started(carried: &Path, cache: &Path, prints: Prints<'_>, keys: &Keys) -> Settled {
    let samples = crate::plugin_samples::samples();
    let judge = |record: &Installed, package: &Package| {
        let against = backing::Against {
            roots: Some(&samples.roots),
            keys: Some(keys),
            prints,
        };
        let kept = backing::kept(cache, &record.id);
        backing::backs(record, package, kept.as_ref(), &against)
    };
    settle_one_by(carried, cache, "brainsty", prints, &judge).unwrap()
}

#[test]
fn a_newer_one_of_the_index_that_holds_outlives_ten_starts_and_another_tisty_installed_over_it() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let was = from_the_index(cache.path(), |_| ());
    let keys = crate::plugin_samples::samples().list("naming-officials");
    let files = || approved::laid(&cache.path().join(PACKAGES).join("brainsty")).unwrap();

    for _ in 0..10 {
        let said = started(&carried, cache.path(), backed_by(), &keys);
        assert_eq!(said, Settled::Current);
    }
    let at = carried.join("brainsty/manifest.json");
    let mut next: serde_json::Value = serde_json::from_slice(&std::fs::read(&at).unwrap()).unwrap();
    next["version"] = "98.0.0".into();
    std::fs::write(&at, next.to_string()).unwrap();
    let print = approved::laid(&carried.join("brainsty")).unwrap().print();
    for _ in 0..10 {
        let said = started(&carried, cache.path(), &[("brainsty", &print)], &keys);
        assert_eq!(said, Settled::Current);
    }

    assert_eq!(record_in(cache.path(), "brainsty"), Some(was.clone()));
    assert_eq!(files().print(), was.print);
}

#[test]
fn each_reason_alone_puts_the_copy_of_the_installer_back_and_nothing_else_does() {
    let samples = crate::plugin_samples::samples();
    let now = samples.list("naming-officials");
    let goes_back = |keys: &Keys, change: fn(&mut serde_json::Value), after: fn(&Path)| {
        let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
        from_the_index(cache.path(), change);
        after(cache.path());
        let said = started(&carried, cache.path(), backed_by(), keys);
        let version = record_in(cache.path(), "brainsty").unwrap().version;
        assert_eq!(version != "99.0.0", said != Settled::Current, "{said:?}");
        if said != Settled::Current {
            assert!(matches!(said, Settled::Updated(_)), "{said:?}");
            assert_eq!(ids_open(cache.path()), ["brainsty"]);
        }
        said != Settled::Current
    };
    let seal = |cache: &Path| cache.join(backing::BACKINGS).join("brainsty.json");
    let print = from_the_index(tempfile::tempdir().unwrap().path(), |_| ()).print;
    let taken_back = Keys {
        packages: vec![print],
        ..now.clone()
    };

    assert!(!goes_back(&now, |_| (), |_| ()));
    assert!(
        goes_back(
            &now,
            |_| (),
            |cache| {
                backing::keep(cache, "brainsty", None).unwrap();
            }
        ),
        "with no seal"
    );
    assert!(
        goes_back(&samples.list("officials-rotated"), |_| (), |_| ()),
        "its key was revoked"
    );
    assert!(goes_back(&taken_back, |_| (), |_| ()), "it was taken back");
    assert!(
        goes_back(&now, |said| said["api"] = "1.99.0".into(), |_| ()),
        "it is for a later Tisty"
    );

    let cache = tempfile::tempdir().unwrap();
    from_the_index(cache.path(), |_| ());
    std::fs::remove_file(seal(cache.path())).unwrap();
    std::fs::create_dir(seal(cache.path())).unwrap();
    assert_eq!(
        started(&carried(), cache.path(), backed_by(), &now),
        Settled::Current,
        "a seal that could not be read says nothing"
    );
}

// Only Windows keeps others from reading a locked file; elsewhere it is read and opens the same.
#[test]
fn one_whose_files_another_program_holds_for_a_moment_stays() {
    let cache = tempfile::tempdir().unwrap();
    let was = from_the_index(cache.path(), |_| ());
    let now = crate::plugin_samples::samples().list("naming-officials");
    let file = cache.path().join(PACKAGES).join("brainsty/app.js");
    let held = std::fs::File::open(&file).unwrap();
    held.lock().unwrap();

    assert_eq!(
        started(&carried(), cache.path(), backed_by(), &now),
        Settled::Current
    );
    drop(held);
    assert_eq!(record_in(cache.path(), "brainsty"), Some(was));

    std::fs::write(&file, b"changed").unwrap();
    assert!(matches!(
        started(&carried(), cache.path(), backed_by(), &now),
        Settled::Updated(_)
    ));
}

pub(crate) fn waits(cache: &Path) -> bool {
    crate::plugin_health::marks(cache).is_paused("brainsty")
}

#[test]
fn an_official_a_later_tisty_brought_opens_again_after_going_back_with_its_permissions_and_its_data()
 {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    let Settled::Installed(mut later) =
        settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap()
    else {
        panic!("not installed");
    };
    later.version = "99.0.0".to_owned();
    later.print = "later".to_owned();
    later.granted.retain(|one| one.id != "docs.locked");
    let kept = later.granted.clone();
    std::fs::write(
        cache.path().join(RECORDS).join("brainsty.json"),
        serde_json::to_vec(&later).unwrap(),
    )
    .unwrap();
    std::fs::write(
        cache.path().join(PACKAGES).join("brainsty/view.js"),
        b"later",
    )
    .unwrap();

    let settled = settled_and_told(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(matches!(settled, Settled::Updated(_)), "{settled:?}");
    let now = record_in(cache.path(), "brainsty").unwrap();
    assert_ne!(now.version, "99.0.0");
    assert_eq!(now.granted, kept);
    assert_eq!(ids_open(cache.path()), ["brainsty"]);
}

#[test]
fn an_official_that_no_longer_waits_loses_its_mark_at_the_next_start() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();
    crate::plugin_health::paused(cache.path(), "brainsty", true).unwrap();

    settled_and_told(&carried, cache.path(), "brainsty", backed_by()).unwrap();

    assert!(!waits(cache.path()));
}

#[test]
fn an_installer_copy_that_does_not_read_leaves_the_mark_as_it_was() {
    let (nothing, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    crate::plugin_health::paused(cache.path(), "brainsty", true).unwrap();

    settled_and_told(nothing.path(), cache.path(), "brainsty", backed_by()).unwrap_err();

    assert!(waits(cache.path()));
}

#[test]
fn an_official_whose_package_and_record_were_both_changed_is_not_opened() {
    let (carried, cache) = (carried(), tempfile::tempdir().unwrap());
    settle_one(&carried, cache.path(), "brainsty", backed_by()).unwrap();
    assert_eq!(listed(cache.path()).len(), 1);

    let home = cache.path().join(PACKAGES).join("brainsty");
    std::fs::write(home.join("view.js"), b"other").unwrap();
    let mut contents = BTreeMap::new();
    read(&home, "", &mut contents).unwrap();
    let mut record = record_in(cache.path(), "brainsty").unwrap();
    record.print = Package::from_contents(contents).unwrap().print();
    record.version = "9.9.9".to_owned();
    std::fs::write(
        cache.path().join(RECORDS).join("brainsty.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();

    assert!(tisty_plugin::approved::package(cache.path(), &record).is_some());
    assert!(listed(cache.path()).is_empty());
}

// What 1.60.0 left on a computer: its config, with a word this build reads, and nothing of plugins anywhere.
fn left_by_1_60_0() -> (tempfile::TempDir, tisty_core::Paths) {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let mut config = tisty_core::Config::load_or_init(&paths).unwrap();
    config.sync = Some(tisty_core::config::Sync::alone());
    config.save(&paths).unwrap();
    assert!(!paths.plugins().exists());
    (room, paths)
}

fn ids_open(cache: &Path) -> Vec<String> {
    let mut ids: Vec<String> = listed(cache).into_iter().map(|(one, _)| one.id).collect();
    ids.sort();
    ids
}

#[test]
fn a_computer_that_comes_from_1_60_0_finds_the_five_officials_on_with_what_each_asks_for() {
    let (_room, paths) = left_by_1_60_0();
    let resources = resources_with(carried());

    let settled = settle_officials(&resources, &paths.plugins());

    for (id, said) in settled {
        assert!(matches!(said, Ok(Settled::Installed(_))), "{id}: {said:?}");
        let record = record_in(&paths.plugins(), id).unwrap();
        assert!(record.is_official(), "{id}");
        assert!(record.off().iter().all(|one| !one.required), "{id}");
    }
    assert_eq!(ids_open(&paths.plugins()), OFFICIALS);
    let config = tisty_core::Config::load(&paths.config_file())
        .unwrap()
        .unwrap();
    assert_eq!(config.plugins_community, None);
}

#[test]
fn an_official_the_person_took_away_stays_away_through_every_later_start_and_the_rest_stay() {
    let (_room, paths) = left_by_1_60_0();
    let resources = resources_with(carried());
    settle_officials(&resources, &paths.plugins());
    mark_removed(&paths.plugins(), "diary").unwrap();
    std::fs::remove_file(paths.plugins().join(RECORDS).join("diary.json")).unwrap();
    std::fs::remove_dir_all(paths.plugins().join(PACKAGES).join("diary")).unwrap();

    for _ in 0..2 {
        settle_officials(&resources, &paths.plugins());
        assert_eq!(
            ids_open(&paths.plugins()),
            ["agents", "brainsty", "diagrams", "ideas"]
        );
    }
}

#[test]
fn of_many_installed_only_those_turned_on_open_at_each_start_and_an_update_turns_none_on() {
    let (_room, paths) = left_by_1_60_0();
    let resources = resources_with(carried());
    let home = paths.plugins();
    settle_officials(&resources, &home);
    let approved = crate::plugin_bridge::Approved::default();
    for id in ["agents", "brainsty", "diagrams"] {
        crate::plugin_health::turned_off(&home, &approved, None, id).unwrap();
    }

    for _ in 0..2 {
        settle_officials(&resources, &home);
        assert_eq!(ids_open(&home), ["diary", "ideas"]);
    }
    let let_in = |id| {
        let backs = backs_at(&home);
        tisty_plugin::approved::let_in(&home, id, tisty_plugin::api::SERVED, true, backs).is_some()
    };
    assert!(!let_in("agents") && let_in("diary"));
    assert!(home.join(PACKAGES).join("agents").is_dir());

    crate::plugin_health::cleared(&home, "agents").unwrap();
    assert_eq!(ids_open(&home), ["agents", "diary", "ideas"]);
}
