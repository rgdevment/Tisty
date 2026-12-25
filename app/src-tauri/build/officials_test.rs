use std::path::Path;
use std::time::{Duration, SystemTime};

use super::*;
use crate::making_links::link;

fn put(at: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, bytes).unwrap();
}

fn published<const N: usize>(ids: [&str; N]) -> Published {
    ids.map(|id| {
        let files = [("manifest.json", id), ("deep/view.js", "let a;")]
            .map(|(name, body)| (name.to_owned(), body.as_bytes().to_vec()));
        (id.to_owned(), files.into())
    })
    .into()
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

fn room() -> (tempfile::TempDir, std::path::PathBuf) {
    let room = tempfile::tempdir().unwrap();
    let into = room.path().join("officials");
    (room, into)
}

#[test]
fn each_package_is_laid_and_the_ids_come_back_sorted() {
    let (_room, into) = room();

    let ids = staged(&published(["zeta", "alfa"]), &into).unwrap();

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
fn with_none_published_the_folder_the_bundle_names_is_there_and_empty() {
    let (_room, into) = room();

    assert!(staged(&Published::new(), &into).unwrap().is_empty());

    assert!(laid(&into).is_empty());
}

#[test]
fn what_is_laid_is_read_by_the_names_a_package_uses() {
    let (_room, into) = room();
    let all = published(["brainsty"]);

    staged(&all, &into).unwrap();

    assert_eq!(contents(&into.join("brainsty")).unwrap(), all["brainsty"]);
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
    let (_room, into) = room();
    let mut all = published(["brainsty", "diagrams"]);
    staged(&all, &into).unwrap();
    all.remove("diagrams");
    all.get_mut("brainsty").unwrap().remove("deep/view.js");

    staged(&all, &into).unwrap();

    assert_eq!(laid(&into), ["brainsty"]);
    assert_eq!(laid(&into.join("brainsty")), ["manifest.json"]);
}

#[test]
fn folders_an_earlier_build_left_empty_go_too_and_the_one_of_the_officials_stays() {
    let (_room, into) = room();
    std::fs::create_dir_all(into.join("diagrams/locales/deeper")).unwrap();
    std::fs::create_dir_all(into.join("diagrams/starts")).unwrap();

    staged(&published(["brainsty"]), &into).unwrap();
    assert_eq!(laid(&into), ["brainsty"]);
}

#[test]
fn a_link_is_taken_away_itself_and_what_it_leads_to_is_left_alone() {
    let (room, into) = room();
    let outside = room.path().join("outside");
    put(&outside.join("deep/keep.txt"), b"not ours");
    std::fs::create_dir_all(outside.join("empty")).unwrap();
    for at in ["stray", "brainsty"] {
        if !link(&outside, &into.join(at)) {
            return;
        }
    }

    staged(&published(["brainsty"]), &into).unwrap();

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
    let (_room, into) = room();
    let mut all = published(["brainsty"]);
    staged(&all, &into).unwrap();
    let files = all.get_mut("brainsty").unwrap();
    files.remove("deep/view.js");
    files.insert("manifest.json".to_owned(), b"changed".to_vec());
    files.insert("new.css".to_owned(), b"b{}".to_vec());

    staged(&all, &into).unwrap();

    assert_eq!(names(&into), ["brainsty/manifest.json", "brainsty/new.css"]);
    assert_eq!(
        std::fs::read(into.join("brainsty/manifest.json")).unwrap(),
        b"changed"
    );
}

#[test]
fn a_second_run_rewrites_nothing() {
    let (_room, into) = room();
    staged(&published(["brainsty"]), &into).unwrap();
    let past = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    for file in files(&into).unwrap() {
        std::fs::File::options()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(past)
            .unwrap();
    }

    let ids = staged(&published(["brainsty"]), &into).unwrap();

    assert_eq!(ids, ["brainsty"]);
    for file in files(&into).unwrap() {
        let at = std::fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(at, past, "{} was written again", file.display());
    }
}

#[test]
fn this_build_laid_each_official_fixed_whole_and_no_other() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let carried = manifest.join("officials");

    let published = tisty_plugin::published::brought(manifest).unwrap();

    assert!(laid(&carried).iter().eq(published.keys()));
    for (id, wanted) in &published {
        assert!(contents(&carried.join(id)).unwrap() == *wanted, "{id}");
    }
}

#[test]
fn the_bundle_carries_the_officials_folder_as_the_one_the_app_reads() {
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();

    assert_eq!(conf["bundle"]["resources"]["officials"], "plugins");
}
