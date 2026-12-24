use std::path::Path;
use std::time::{Duration, SystemTime};

use super::*;
use crate::making_links::link;

fn put(at: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, bytes).unwrap();
}

fn plugin(plugins: &Path, id: &str) {
    put(
        &plugins.join(id).join("package/manifest.json"),
        id.as_bytes(),
    );
    put(&plugins.join(id).join("package/deep/view.js"), b"let a;");
}

fn names(folder: &Path) -> Vec<String> {
    let mut found: Vec<String> = files(folder)
        .unwrap()
        .iter()
        .map(|one| {
            one.strip_prefix(folder)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    found.sort();
    found
}

fn two() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let room = tempfile::tempdir().unwrap();
    let (plugins, into) = (
        room.path().join("core-plugins"),
        room.path().join("officials"),
    );
    std::fs::create_dir_all(&plugins).unwrap();
    (room, plugins, into)
}

#[test]
fn on_lays_each_package_and_returns_the_sorted_ids() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "zeta");
    plugin(&plugins, "alfa");

    let ids = staged(&plugins, &Published::new(), &into, true).unwrap();

    assert_eq!(ids, ["alfa", "zeta"]);
    assert_eq!(
        names(&into),
        [
            "alfa/deep/view.js",
            "alfa/manifest.json",
            "zeta/deep/view.js",
            "zeta/manifest.json",
        ]
    );
    assert_eq!(
        std::fs::read(into.join("alfa/manifest.json")).unwrap(),
        b"alfa"
    );
}

#[test]
fn a_folder_without_a_package_is_left_out_and_nothing_outside_one_is_laid() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "whole");
    put(&plugins.join("whole/seal.json"), b"{}");
    put(&plugins.join("bare/manifest.json"), b"{}");
    put(&plugins.join("loose-file"), b"x");

    let ids = staged(&plugins, &Published::new(), &into, true).unwrap();

    assert_eq!(ids, ["whole"]);
    assert_eq!(names(&into), ["whole/deep/view.js", "whole/manifest.json"]);
}

#[test]
fn what_is_laid_is_read_by_the_names_a_package_uses() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    staged(&plugins, &Published::new(), &into, true).unwrap();

    let all = contents(&into.join("brainsty")).unwrap();

    let expected = [
        ("deep/view.js", &b"let a;"[..]),
        ("manifest.json", b"brainsty"),
    ];
    let said: Vec<_> = all
        .iter()
        .map(|(name, bytes)| (name.as_str(), &bytes[..]))
        .collect();
    assert_eq!(said, expected);
}

#[test]
fn off_leaves_an_existing_empty_folder() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    std::fs::create_dir_all(&into).unwrap();

    let ids = staged(&plugins, &Published::new(), &into, false).unwrap();

    assert!(ids.is_empty());
    assert!(into.is_dir());
    assert!(names(&into).is_empty());
}

#[test]
fn off_creates_the_folder_when_there_was_none() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");

    assert!(
        staged(&plugins, &Published::new(), &into, false)
            .unwrap()
            .is_empty()
    );

    assert!(into.is_dir());
}

#[test]
fn off_removes_what_an_earlier_build_laid_down_nested_files_included() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    staged(&plugins, &Published::new(), &into, true).unwrap();
    assert_eq!(names(&into).len(), 2);

    let ids = staged(&plugins, &Published::new(), &into, false).unwrap();

    assert!(ids.is_empty());
    assert!(names(&into).is_empty());
}

fn laid(folder: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    found.sort();
    found
}

#[test]
fn a_plugin_gone_leaves_no_empty_folder_behind() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    plugin(&plugins, "diagrams");
    staged(&plugins, &Published::new(), &into, true).unwrap();
    std::fs::remove_dir_all(plugins.join("diagrams")).unwrap();
    std::fs::remove_file(plugins.join("brainsty/package/deep/view.js")).unwrap();

    staged(&plugins, &Published::new(), &into, true).unwrap();

    assert_eq!(laid(&into), ["brainsty"]);
    assert_eq!(laid(&into.join("brainsty")), ["manifest.json"]);
}

#[test]
fn folders_an_earlier_build_left_empty_go_too_and_the_one_of_the_officials_stays() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    std::fs::create_dir_all(into.join("diagrams/locales/deeper")).unwrap();
    std::fs::create_dir_all(into.join("diagrams/starts")).unwrap();

    staged(&plugins, &Published::new(), &into, true).unwrap();
    assert_eq!(laid(&into), ["brainsty"]);

    staged(&plugins, &Published::new(), &into, false).unwrap();
    assert!(laid(&into).is_empty());
}

#[test]
fn a_link_is_taken_away_itself_and_what_it_leads_to_is_left_alone() {
    let (room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    let outside = room.path().join("outside");
    put(&outside.join("deep/keep.txt"), b"not ours");
    std::fs::create_dir_all(outside.join("empty")).unwrap();
    for at in ["stray", "brainsty"] {
        if !link(&outside, &into.join(at)) {
            return;
        }
    }

    staged(&plugins, &Published::new(), &into, true).unwrap();

    assert_eq!(laid(&into), ["brainsty"]);
    assert_eq!(
        names(&into),
        ["brainsty/deep/view.js", "brainsty/manifest.json"]
    );
    assert_eq!(laid(&outside), ["deep", "empty"]);
    assert_eq!(
        std::fs::read(outside.join("deep/keep.txt")).unwrap(),
        b"not ours"
    );
}

#[test]
fn a_file_gone_from_the_package_is_removed_and_one_changed_is_rewritten() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    staged(&plugins, &Published::new(), &into, true).unwrap();
    std::fs::remove_file(plugins.join("brainsty/package/deep/view.js")).unwrap();
    put(&plugins.join("brainsty/package/manifest.json"), b"changed");
    put(&plugins.join("brainsty/package/new.css"), b"b{}");

    staged(&plugins, &Published::new(), &into, true).unwrap();

    assert_eq!(names(&into), ["brainsty/manifest.json", "brainsty/new.css"]);
    assert_eq!(
        std::fs::read(into.join("brainsty/manifest.json")).unwrap(),
        b"changed"
    );
}

#[test]
fn a_second_run_rewrites_nothing() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    staged(&plugins, &Published::new(), &into, true).unwrap();
    let past = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    for file in files(&into).unwrap() {
        std::fs::File::options()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(past)
            .unwrap();
    }

    let ids = staged(&plugins, &Published::new(), &into, true).unwrap();

    assert_eq!(ids, ["brainsty"]);
    for file in files(&into).unwrap() {
        let at = std::fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(at, past, "{} was written again", file.display());
    }
}

fn published(id: &str) -> Published {
    let files = [("manifest.json", "published"), ("deep/new.js", "let b;")]
        .map(|(name, body)| (name.to_owned(), body.as_bytes().to_vec()));
    Published::from([(id.to_owned(), files.into())])
}

#[test]
fn the_files_of_a_published_official_are_laid_down() {
    let (_room, plugins, into) = two();

    let ids = staged(&plugins, &published("brainsty"), &into, true).unwrap();

    assert_eq!(ids, ["brainsty"]);
    assert_eq!(
        contents(&into.join("brainsty")).unwrap(),
        published("brainsty")["brainsty"]
    );
}

#[test]
fn a_published_official_takes_the_whole_place_of_the_one_in_the_repository() {
    let (_room, plugins, into) = two();
    plugin(&plugins, "brainsty");
    plugin(&plugins, "diagrams");
    staged(&plugins, &Published::new(), &into, true).unwrap();

    let ids = staged(&plugins, &published("brainsty"), &into, true).unwrap();

    assert_eq!(ids, ["brainsty", "diagrams"]);
    assert_eq!(
        names(&into),
        [
            "brainsty/deep/new.js",
            "brainsty/manifest.json",
            "diagrams/deep/view.js",
            "diagrams/manifest.json",
        ]
    );
    assert_eq!(
        std::fs::read(into.join("brainsty/manifest.json")).unwrap(),
        b"published"
    );
}

#[test]
fn off_lays_down_nothing_published() {
    let (_room, plugins, into) = two();

    let ids = staged(&plugins, &published("brainsty"), &into, false).unwrap();

    assert!(ids.is_empty());
    assert!(laid(&into).is_empty());
}

#[test]
fn a_second_run_rewrites_nothing_of_a_published_official() {
    let (_room, plugins, into) = two();
    staged(&plugins, &published("brainsty"), &into, true).unwrap();
    let past = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    for file in files(&into).unwrap() {
        std::fs::File::options()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(past)
            .unwrap();
    }

    staged(&plugins, &published("brainsty"), &into, true).unwrap();

    for file in files(&into).unwrap() {
        let at = std::fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(at, past, "{} was written again", file.display());
    }
}

#[test]
fn the_repository_carries_each_package_with_the_flag_and_nothing_without_it() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let carried = manifest.join("officials");

    if !cfg!(tisty_flag = "plugins") {
        assert!(names(&carried).is_empty(), "{:?}", names(&carried));
        return;
    }
    let published = tisty_plugin::published::brought(manifest).unwrap();
    let ids = tisty_plugin::bundled::OFFICIALS;
    assert_eq!(laid(&carried), ids);
    for id in ids {
        let wanted = published.get(id).cloned().unwrap_or_else(|| {
            contents(&manifest.join("../../core-plugins").join(id).join("package")).unwrap()
        });
        let found = contents(&carried.join(id)).unwrap();
        assert!(!wanted.is_empty(), "{id}");
        assert!(found.keys().eq(wanted.keys()), "{id}: {:?}", found.keys());
        for (name, bytes) in &wanted {
            assert!(found[name] == *bytes, "{id}/{name}");
        }
    }
}

#[test]
fn the_bundle_names_the_officials_folder_and_no_core_plugins_path() {
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let resources = conf["bundle"]["resources"].as_object().unwrap();

    assert_eq!(resources["officials"], "plugins");
    assert!(
        resources.keys().all(|key| !key.contains("core-plugins")),
        "{:?}",
        resources.keys().collect::<Vec<_>>()
    );
}
