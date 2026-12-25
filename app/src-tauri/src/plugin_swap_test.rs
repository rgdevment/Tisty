use std::collections::BTreeMap;

use tisty_plugin::package::Package;
use tisty_plugin::runs::Stated;
use tisty_plugin::trust::Provenance;

use super::*;

const ID: &str = "kanban-board";

struct Home(tempfile::TempDir);

impl Home {
    fn at(&self) -> &Path {
        self.0.path()
    }

    fn lay(&self, folder: &str, app: &str) {
        let at = self.at().join(PACKAGES).join(folder);
        std::fs::create_dir_all(&at).unwrap();
        for (name, bytes) in contents(app) {
            std::fs::write(at.join(name), bytes).unwrap();
        }
    }

    fn app(&self, folder: &str) -> Option<String> {
        std::fs::read_to_string(self.at().join(PACKAGES).join(folder).join("app.js")).ok()
    }

    fn seals(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.at().join(BACKINGS).join(name)).ok()
    }

    fn version(&self) -> String {
        approved::record(self.at(), ID).unwrap().version
    }

    // Nothing of a swap is left once it is settled, whichever way it went.
    fn is_tidy(&self) {
        for folder in [PACKAGES, RECORDS, BACKINGS] {
            for entry in std::fs::read_dir(self.at().join(folder)).unwrap().flatten() {
                let name = entry.file_name().into_string().unwrap();
                assert!(!name.starts_with('.'), "{folder}/{name}");
            }
        }
    }
}

fn contents(app: &str) -> BTreeMap<String, Vec<u8>> {
    let manifest = format!(
        r#"{{"id":"{ID}","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[],"contributes":{{}}}}"#
    );
    BTreeMap::from([
        ("manifest.json".to_owned(), manifest.into_bytes()),
        ("app.js".to_owned(), app.as_bytes().to_vec()),
    ])
}

fn record(version: &str, app: &str) -> Installed {
    Installed {
        id: ID.to_owned(),
        name: "Kanban".to_owned(),
        version: version.to_owned(),
        api: "1.0.0".to_owned(),
        print: Package::from_contents(contents(app)).unwrap().print(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: Stated::default(),
    }
}

fn home() -> Home {
    let home = Home(tempfile::tempdir().unwrap());
    for folder in [RECORDS, BACKINGS] {
        std::fs::create_dir_all(home.at().join(folder)).unwrap();
    }
    home.lay(ID, "old");
    std::fs::write(seal(home.at(), ID), "old seal").unwrap();
    recorded(home.at(), &record("1.0.0", "old")).unwrap();
    home
}

#[test]
fn the_new_version_takes_the_place_whole_and_leaves_nothing_beside() {
    let home = home();
    let part = part(home.at(), ID).unwrap();
    assert!(part.exists());
    home.lay(".kanban-board.incoming", "new");

    swapped(home.at(), &record("1.1.0", "new"), None).unwrap();

    assert_eq!(home.app(ID).as_deref(), Some("new"));
    assert_eq!(home.version(), "1.1.0");
    assert_eq!(home.seals("kanban-board.json"), None);
    home.is_tidy();
}

#[test]
fn one_that_fails_at_any_step_leaves_the_one_before_whole() {
    let nothing_laid: fn(&Home) = |_| ();
    let no_place_for_the_record: fn(&Home) = |home| {
        home.lay(".kanban-board.incoming", "new");
        std::fs::create_dir_all(home.at().join(RECORDS).join(".kanban-board.json.incoming"))
            .unwrap();
    };
    for spoiled in [nothing_laid, no_place_for_the_record] {
        let home = home();
        spoiled(&home);

        assert!(swapped(home.at(), &record("1.1.0", "new"), None).is_err());

        assert_eq!(home.app(ID).as_deref(), Some("old"));
        assert_eq!(home.seals("kanban-board.json").as_deref(), Some("old seal"));
        assert_eq!(home.version(), "1.0.0");
        assert_eq!(home.app(".kanban-board.outgoing"), None);
    }
}

#[test]
fn one_cut_short_before_its_record_goes_back_to_the_one_before() {
    let home = home();
    home.lay(".kanban-board.outgoing", "old");
    home.lay(ID, "new");
    std::fs::rename(seal(home.at(), ID), seal_aside(home.at(), ID)).unwrap();
    std::fs::write(seal(home.at(), ID), "new seal").unwrap();

    mended(home.at());

    assert_eq!(home.app(ID).as_deref(), Some("old"));
    assert_eq!(home.seals("kanban-board.json").as_deref(), Some("old seal"));
    home.is_tidy();
}

#[test]
fn one_cut_short_with_no_package_in_its_place_goes_back_too() {
    let home = home();
    let packages = home.at().join(PACKAGES);
    std::fs::rename(packages.join(ID), packages.join(".kanban-board.outgoing")).unwrap();
    home.lay(".kanban-board.incoming", "new");
    std::fs::copy(seal(home.at(), ID), seal_aside(home.at(), ID)).unwrap();

    mended(home.at());

    assert_eq!(home.app(ID).as_deref(), Some("old"));
    assert_eq!(home.seals("kanban-board.json").as_deref(), Some("old seal"));
    home.is_tidy();
}

#[test]
fn one_cut_short_after_its_record_stays_new_and_is_tidied() {
    let home = home();
    home.lay(".kanban-board.outgoing", "old");
    home.lay(ID, "new");
    std::fs::write(seal_aside(home.at(), ID), "old seal").unwrap();
    std::fs::write(seal(home.at(), ID), "new seal").unwrap();
    recorded(home.at(), &record("1.1.0", "new")).unwrap();

    mended(home.at());

    assert_eq!(home.app(ID).as_deref(), Some("new"));
    assert_eq!(home.seals("kanban-board.json").as_deref(), Some("new seal"));
    assert_eq!(home.version(), "1.1.0");
    home.is_tidy();
}

#[test]
fn one_whose_folder_is_gone_takes_the_new_version() {
    let home = home();
    std::fs::remove_dir_all(home.at().join(PACKAGES).join(ID)).unwrap();
    part(home.at(), ID).unwrap();
    home.lay(".kanban-board.incoming", "new");

    swapped(home.at(), &record("1.1.0", "new"), None).unwrap();

    assert_eq!(home.app(ID).as_deref(), Some("new"));
    assert_eq!(home.version(), "1.1.0");
    home.is_tidy();
}
