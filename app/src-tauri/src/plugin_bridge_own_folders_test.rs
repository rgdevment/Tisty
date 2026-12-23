use super::*;
use crate::plugin_bridge::lacks::testing::open;
use crate::plugin_bridge::linked::listed;
use crate::plugin_bridge::linking::link;
use tisty_core::Paths;
use tisty_core::config::{Holds, Sync};
use tisty_plugin::targets::{self, Bases, Case};

impl OwnFolders {
    fn of(named: Vec<PathBuf>) -> Self {
        Self {
            all: OnceCell::from(with_the_real(named)),
            seen: RefCell::default(),
        }
    }
}

fn synced_through(room: &Path, at: &Path) -> PathBuf {
    let paths = Paths::new(room.join("data"), room.join("config"));
    let mut config = Config::load_or_init(&paths).unwrap();
    config.sync = Some(Sync::Folder(at.to_path_buf()));
    config.holds = Some(Holds::Everywhere);
    config.save(&paths).unwrap();
    paths.config_file()
}

fn made(at: PathBuf) -> PathBuf {
    std::fs::create_dir_all(&at).unwrap();
    at
}

#[test]
fn a_folder_and_all_in_it_are_tistys_whether_there_yet_or_not() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path().join("tisty").join("data"));
    let own = OwnFolders::of(vec![data.clone()]);

    assert!(own.hold(&data));
    assert!(own.hold(&data.join("docs").join("not-yet.md")));
    assert!(own.hold(&data.join("DOCS").join("a.md")));
}

#[test]
fn a_folder_beside_or_above_it_is_not() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path().join("tisty"));
    let own = OwnFolders::of(vec![data]);

    assert!(!own.hold(room.path()));
    assert!(!own.hold(&room.path().join("a.md")));
    assert!(!own.hold(&room.path().join("tisty-notes").join("a.md")));
}

#[test]
fn a_link_to_it_is_no_way_in() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path().join("tisty"));
    let door = room.path().join("door");
    if !link(&data, &door) {
        return;
    }
    let own = OwnFolders::of(vec![data]);

    assert!(own.hold(&door));
    assert!(own.hold(&door.join("docs").join("a.md")));
}

#[test]
fn moved_elsewhere_with_a_link_in_its_place_it_is_tistys_in_both() {
    let room = tempfile::tempdir().unwrap();
    let real = made(room.path().join("disk").join("kept"));
    let named = room.path().join("tisty");
    if !link(&real, &named) {
        return;
    }
    let own = OwnFolders::of(vec![named.clone()]);

    assert!(own.hold(&named.join("a.md")));
    assert!(own.hold(&real.join("a.md")));
}

#[test]
fn of_the_folder_synced_through_only_what_tisty_writes_is_out_of_reach() {
    let room = tempfile::tempdir().unwrap();
    let shared = made(room.path().join("drive").join("shared"));
    let settings = synced_through(room.path(), &shared);
    made(shared.join("docs"));
    std::fs::write(shared.join("docs").join("a.md"), b"mine").unwrap();
    std::fs::write(shared.join("tisty.toml"), b"shape = 1").unwrap();
    std::fs::write(shared.join("b.md"), b"theirs").unwrap();

    let own = OwnFolders::of(laid_out_by(&settings));
    let hold = |at: &Path| own.hold(at);
    let bases = Bases {
        home: Some(room.path()),
        wsl: &[],
        env: &|_| None,
        own: &hold,
        case: Case::Kept,
    };
    let approved = vec!["{home}/drive/shared/**".to_owned()];

    let found = listed(&approved, &bases, &open(), &|| false).unwrap();
    let paths: Vec<&str> = found.items.iter().map(|one| one.path.as_str()).collect();
    assert_eq!(paths, ["{home}/drive/shared/b.md"]);
    assert!(!targets::only_own("{home}/drive/shared/**", &bases));
    assert!(targets::only_own("{home}/drive/shared/docs/**", &bases));
}

#[test]
fn a_synced_folder_named_by_a_link_is_out_of_reach_by_both_names() {
    let room = tempfile::tempdir().unwrap();
    let real = made(room.path().join("disk").join("shared"));
    let named = room.path().join("shared");
    if !link(&real, &named) {
        return;
    }
    let own = OwnFolders::of(laid_out_by(&synced_through(room.path(), &named)));

    for at in [&named, &real] {
        assert!(own.hold(&at.join("docs").join("a.md")), "{at:?}");
        assert!(!own.hold(&at.join("b.md")), "{at:?}");
    }
}

#[test]
fn reading_what_the_settings_sync_through_leaves_them_as_they_were() {
    let room = tempfile::tempdir().unwrap();
    let settings = synced_through(room.path(), &room.path().join("shared"));
    let before = std::fs::read(&settings).unwrap();
    let missing = room.path().join("nowhere").join("config.toml");

    assert!(laid_out_by(&settings).contains(&room.path().join("shared").join("docs")));
    assert!(laid_out_by(&missing).is_empty());

    assert_eq!(std::fs::read(&settings).unwrap(), before);
    assert!(!missing.parent().unwrap().exists());
}

#[test]
fn the_storage_of_the_window_is_tistys_under_the_name_the_app_is_built_with() {
    use tisty_platform::Folders;
    let built: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    assert_eq!(built["identifier"], APP);

    let own = OwnFolders::default();
    for at in Current.window_homes(APP) {
        assert!(own.hold(&at), "{at:?}");
        assert!(own.hold(&at.join("EBWebView").join("a")), "{at:?}");
    }
}
