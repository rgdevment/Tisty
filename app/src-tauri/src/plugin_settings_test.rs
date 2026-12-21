use serde_json::json;
use tisty_plugin::settings::{Kind, Setting};

use super::*;

fn schema() -> Vec<Setting> {
    vec![
        Setting {
            id: "label".to_owned(),
            title: "Label".to_owned(),
            hint: None,
            kind: Kind::Text {
                default: String::new(),
            },
        },
        Setting {
            id: "home".to_owned(),
            title: "Where it lives".to_owned(),
            hint: None,
            kind: Kind::Folder,
        },
    ]
}

#[test]
fn a_choice_is_kept_in_its_own_file_and_read_back() {
    let private = tempfile::tempdir().unwrap();
    let folders = vec!["01HQFOLDER".to_owned()];
    let now = set(
        private.path(),
        "kanban",
        &schema(),
        &folders,
        "home",
        json!("01HQFOLDER"),
    )
    .unwrap();
    assert_eq!(now["home"], json!("01HQFOLDER"));
    assert!(file(private.path(), "kanban").is_file());
    let read = held_for(private.path(), "kanban", &schema(), &folders);
    assert_eq!(read["home"], json!("01HQFOLDER"));
    assert_eq!(read["label"], json!(""));
    let gone = held_for(private.path(), "kanban", &schema(), &[]);
    assert_eq!(gone["home"], serde_json::Value::Null);
}

#[test]
fn what_the_schema_does_not_take_changes_nothing() {
    let private = tempfile::tempdir().unwrap();
    for (setting, value) in [
        ("home", json!("C:/Users/someone")),
        ("label", json!("two\nlines")),
        ("nobody", json!(1)),
    ] {
        let said = set(private.path(), "kanban", &schema(), &[], setting, value).unwrap_err();
        assert_eq!(said.code, "pluginSettingInvalid");
    }
    assert!(!file(private.path(), "kanban").exists());
}

#[test]
fn a_text_with_marks_lands_only_in_the_settings_file() {
    let root = tempfile::tempdir().unwrap();
    let private = root.path().join("private");
    let docs = root.path().join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    let marks = "agent: claude/rule/CLAUDE.md kind: diary";
    set(&private, "kanban", &schema(), &[], "label", json!(marks)).unwrap();
    assert_eq!(std::fs::read_dir(&docs).unwrap().count(), 0);
    let everything: Vec<_> = walk(root.path());
    assert_eq!(everything, vec![file(&private, "kanban")]);
}

fn walk(at: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(at).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[test]
fn a_removed_plugin_takes_its_settings_with_it() {
    let private = tempfile::tempdir().unwrap();
    set(
        private.path(),
        "kanban",
        &schema(),
        &[],
        "label",
        json!("mine"),
    )
    .unwrap();
    forget(private.path(), "kanban").unwrap();
    assert!(!file(private.path(), "kanban").exists());
    forget(private.path(), "kanban").unwrap();
}
