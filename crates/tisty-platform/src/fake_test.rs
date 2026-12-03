use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{Said, System};
use crate::{
    CloudFolders, FileIdentity, Folders, Identity, Permissions, Placeholders, Roots, conformance,
};

#[test]
fn the_double_keeps_the_facts() {
    conformance::facts::<System>();
}

#[test]
fn the_double_keeps_identity_and_says_what_it_was_told() {
    let system = System::saying(Said {
        machine_id: Some("one".into()),
        ..Said::default()
    });
    conformance::identity(&system);
    assert_eq!(system.machine_id().as_deref(), Some("one"));
    assert_eq!(system.os_version(), "Fake");
}

#[test]
fn the_double_keeps_folders() {
    let room = tempfile::tempdir().unwrap();
    let roots = Roots {
        data: room.path().join("data"),
        config: room.path().join("config"),
        cache: room.path().join("cache"),
    };
    let system = System::saying(Said {
        home: Some(room.path().to_path_buf()),
        defaults: Some(roots),
        ..Said::default()
    });
    conformance::folders(&system);
}

#[test]
fn the_double_keeps_permissions_and_remembers_what_it_was_asked() {
    let room = tempfile::tempdir().unwrap();
    let system = System::default();
    conformance::permissions(&system, room.path());
    let at = room.path().join("private");
    assert_eq!(
        system.asked(),
        [
            format!("permissions.made_private {}", at.display()),
            format!("permissions.made_private {}", at.display()),
            format!("permissions.ours_alone {}", at.display()),
        ]
    );
    system.tucked(room.path()).unwrap();
    assert_eq!(system.asked().len(), 4);
}

#[test]
fn the_double_keeps_file_identity() {
    let room = tempfile::tempdir().unwrap();
    let one = room.path().join("one");
    let link = room.path().join("link");
    let other = room.path().join("other");
    std::fs::write(&one, "one").unwrap();
    std::fs::hard_link(&one, &link).unwrap();
    std::fs::write(&other, "other").unwrap();
    let system = System::saying(Said {
        twins: HashMap::from([(one.clone(), 1), (link.clone(), 1), (other.clone(), 2)]),
        ..Said::default()
    });
    conformance::file_identity(&system, &one, &link, &other);
}

#[test]
fn the_double_keeps_clouds() {
    let home = tempfile::tempdir().unwrap();
    let drive = home.path().join("iCloud Drive");
    std::fs::create_dir(&drive).unwrap();
    let system = System::saying(Said {
        clouds: vec![("icloud", "iCloud Drive"), ("drive", "Google Drive")],
        found: HashMap::from([("icloud".to_string(), drive)]),
        ..Said::default()
    });
    conformance::clouds(&system, home.path());
}

#[test]
fn the_double_keeps_placeholders() {
    let room = tempfile::tempdir().unwrap();
    let plain = room.path().join("plain.md");
    std::fs::write(&plain, "body").unwrap();
    conformance::placeholders(&System::default(), &plain);
}

#[test]
fn the_double_keeps_processes() {
    let mut long = Command::new(std::env::current_exe().unwrap());
    long.arg("--list");
    let system = System::default();
    conformance::processes(&system, long);
    assert_eq!(system.asked(), ["processes.alone", "processes.felled"]);
}

#[test]
fn the_double_says_the_version_it_was_told_and_falls_back_to_its_name_when_told_nothing() {
    let told = System::saying(Said {
        os_version: "14.2".into(),
        ..Said::default()
    });
    assert_eq!(told.os_version(), "14.2");
    assert_eq!(System::default().os_version(), "Fake");
}

#[test]
fn the_double_says_nothing_about_a_person_it_was_not_told_about() {
    let system = System::default();
    assert_eq!(system.computer_name(), None);
    assert_eq!(system.user_name(), None);
    assert_eq!(system.language(), None);
    assert!(system.languages().is_empty());
    assert_eq!(system.home(), None);
    assert_eq!(system.shared_home(), None);
    assert!(system.defaults().is_none());
}

#[test]
fn the_double_holds_away_only_the_paths_it_was_told() {
    let system = System::saying(Said {
        held_away: vec![PathBuf::from("a/cloud.md")],
        ..Said::default()
    });
    assert!(system.held_away(Path::new("a/cloud.md")));
    assert!(!system.held_away(Path::new("a/other.md")));
    assert!(!system.held_away(Path::new("a/cloud.md/inside")));
    assert!(!System::default().held_away(Path::new("a/cloud.md")));
}

#[test]
fn the_double_calls_away_what_is_under_a_path_it_was_told() {
    let system = System::saying(Said {
        away: vec![PathBuf::from("far")],
        ..Said::default()
    });
    assert!(system.away(Path::new("far")));
    assert!(system.away(Path::new("far/inside/file")));
    assert!(!system.away(Path::new("near/file")));
}

#[test]
fn the_double_fails_the_twin_of_a_path_it_was_not_told_with_not_found() {
    let room = tempfile::tempdir().unwrap();
    let told = room.path().join("told");
    let untold = room.path().join("untold");
    std::fs::write(&told, "x").unwrap();
    std::fs::write(&untold, "x").unwrap();
    let system = System::saying(Said {
        twins: HashMap::from([(told.clone(), 7)]),
        ..Said::default()
    });
    let twin = |at: &Path| system.twin(&std::fs::metadata(at).unwrap(), at);
    assert_eq!(twin(&told).unwrap(), 7);
    assert_eq!(twin(&untold).unwrap_err().kind(), ErrorKind::NotFound);
}

#[test]
fn the_double_tells_a_file_apart_only_when_it_was_told_its_twin() {
    let system = System::saying(Said {
        twins: HashMap::from([(PathBuf::from("told"), 255)]),
        ..Said::default()
    });
    assert_eq!(
        system.told_apart(Path::new("told")).as_deref(),
        Some("0:ff")
    );
    assert_eq!(system.told_apart(Path::new("untold")), None);
}

#[test]
fn the_double_finds_a_cloud_only_for_the_key_it_was_told() {
    let system = System::saying(Said {
        found: HashMap::from([("icloud".to_string(), PathBuf::from("drive"))]),
        ..Said::default()
    });
    let home = Path::new("home");
    assert_eq!(system.found("icloud", home), Some(PathBuf::from("drive")));
    assert_eq!(system.found("dropbox", home), None);
    assert_eq!(System::default().found("icloud", home), None);
    assert!(System::default().ordered().is_empty());
}

#[test]
fn the_double_says_whether_it_is_the_store_and_what_it_fetched() {
    let yes = System::saying(Said {
        from_the_store: true,
        fetched: true,
        store_home: Some(PathBuf::from("store")),
        ..Said::default()
    });
    assert!(yes.from_the_store(Path::new("running")));
    assert!(yes.fetched(Path::new("any")));
    assert_eq!(
        yes.store_home(Path::new("local")),
        Some(PathBuf::from("store"))
    );
    let no = System::default();
    assert!(!no.from_the_store(Path::new("running")));
    assert!(!no.fetched(Path::new("any")));
    assert_eq!(no.store_home(Path::new("local")), None);
}

#[test]
fn the_double_never_opens_a_private_file_twice() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("private");
    let system = System::default();
    system.made_private(&at).unwrap();
    let again = system.made_private(&at).unwrap_err();
    assert_eq!(again.kind(), ErrorKind::AlreadyExists);
}

#[test]
fn the_double_remembers_what_it_was_asked_in_order_with_what_it_was_given() {
    let system = System::default();
    let _ = system.found("icloud", Path::new("home"));
    let _ = system.home();
    let _ = system.told_apart(Path::new("a"));
    assert_eq!(
        system.asked(),
        [
            "clouds.found icloud home",
            "folders.home",
            "file_identity.told_apart a",
        ]
    );
}

#[test]
fn the_double_has_no_interpreter_it_was_not_told_about() {
    use crate::Interpreters;
    let system = System::saying(Said {
        bash: Some(PathBuf::from("bin/bash")),
        python: Some((PathBuf::from("bin/python"), vec!["-3".into()])),
        ..Said::default()
    });
    assert_eq!(system.bash(), Some(PathBuf::from("bin/bash")));
    assert_eq!(
        system.python(),
        Some((PathBuf::from("bin/python"), vec!["-3".to_string()]))
    );
    assert_eq!(system.powershell(), None);
    assert_eq!(system.wsl(), None);
}
