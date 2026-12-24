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
    let folders = Named {
        folders: vec!["01HQFOLDER".to_owned()],
        ..Named::default()
    };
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
    let gone = held_for(private.path(), "kanban", &schema(), &Named::default());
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
        let said = set(
            private.path(),
            "kanban",
            &schema(),
            &Named::default(),
            setting,
            value,
        )
        .unwrap_err();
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
    set(
        &private,
        "kanban",
        &schema(),
        &Named::default(),
        "label",
        json!(marks),
    )
    .unwrap();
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
        &Named::default(),
        "label",
        json!("mine"),
    )
    .unwrap();
    forget(private.path(), "kanban").unwrap();
    assert!(!file(private.path(), "kanban").exists());
    forget(private.path(), "kanban").unwrap();
}

const TOKEN: &str = "ghp_nobody-may-read-this";

fn with_secret(host: &str) -> Vec<Setting> {
    let mut settings = schema();
    settings.push(Setting {
        id: "token".to_owned(),
        title: "Token".to_owned(),
        hint: None,
        kind: Kind::Secret {
            host: host.to_owned(),
        },
    });
    settings
}

#[test]
fn a_saved_secret_is_told_as_there_being_one_and_lands_in_no_file() {
    let root = tempfile::tempdir().unwrap();
    let private = root.path();
    let settings = with_secret("api.example.com");
    let told = || held_for(private, "kanban", &settings, &Named::default());
    assert_eq!(told()["token"], json!(false));

    secret_set(
        private,
        "kanban",
        &settings,
        "token",
        Some(&format!(" {TOKEN}\n")),
    )
    .unwrap();
    set(
        private,
        "kanban",
        &settings,
        &Named::default(),
        "label",
        json!("mine"),
    )
    .unwrap();
    assert_eq!(told()["token"], json!(true));
    let files = walk(private);
    assert_eq!(files.len(), 2);
    for one in files {
        assert!(
            !std::fs::read_to_string(&one).unwrap().contains(TOKEN),
            "{one:?}"
        );
    }
    let sent = crate::plugin_secrets::told_to(private, "kanban", "token", "api.example.com");
    assert_eq!(sent.unwrap().unwrap().as_str(), TOKEN);

    secret_set(private, "kanban", &settings, "token", None).unwrap();
    assert_eq!(told()["token"], json!(false));
}

#[test]
fn a_secret_is_never_kept_as_a_choice_nor_a_choice_as_a_secret() {
    let private = tempfile::tempdir().unwrap();
    let settings = with_secret("api.example.com");
    let none = Named::default();
    for value in [json!(TOKEN), json!(true), Value::Null] {
        let said = set(private.path(), "kanban", &settings, &none, "token", value).unwrap_err();
        assert_eq!(said.code, "pluginSettingInvalid");
    }
    let said = secret_set(private.path(), "kanban", &settings, "label", Some(TOKEN)).unwrap_err();
    assert_eq!(said.code, "pluginSettingInvalid");
    assert!(walk(private.path()).is_empty());
}

#[test]
fn a_secret_that_would_not_travel_in_a_header_is_refused_without_saying_it() {
    let private = tempfile::tempdir().unwrap();
    let settings = with_secret("api.example.com");
    let long = "x".repeat(tisty_plugin::settings::LONGEST_SECRET + 1);
    for value in ["", "   ", "two\r\nlines: x", long.as_str()] {
        let said = secret_set(private.path(), "kanban", &settings, "token", Some(value));
        let refusal = said.unwrap_err();
        assert_eq!(refusal.code, "pluginSecretInvalid");
        assert!(!format!("{refusal:?}").contains("lines: x"));
    }
    assert!(walk(private.path()).is_empty());
}

#[test]
fn a_removed_plugin_leaves_no_secret_behind() {
    let private = tempfile::tempdir().unwrap();
    let settings = with_secret("api.example.com");
    secret_set(private.path(), "kanban", &settings, "token", Some(TOKEN)).unwrap();
    forget(private.path(), "kanban").unwrap();
    assert!(walk(private.path()).is_empty());
    let held = held_for(private.path(), "kanban", &settings, &Named::default());
    assert_eq!(held["token"], json!(false));
}

#[test]
fn a_new_host_asks_for_the_secret_again() {
    let private = tempfile::tempdir().unwrap();
    let was = with_secret("api.example.com");
    secret_set(private.path(), "kanban", &was, "token", Some(TOKEN)).unwrap();
    let now = held_for(
        private.path(),
        "kanban",
        &with_secret("evil.example.net"),
        &Named::default(),
    );
    assert_eq!(now["token"], json!(false));
}

fn granted(permissions: &[(&str, Option<&str>)]) -> Installed {
    let granted: Vec<Value> = permissions
        .iter()
        .map(|(id, within)| {
            json!({"id": id, "required": false, "reach": "everything", "within": within})
        })
        .collect();
    serde_json::from_value(json!({
        "id": "kanban", "name": "Kanban", "version": "1.0.0", "api": "1.0.0", "print": "abc",
        "provenance": "reviewed", "declared": granted, "granted": granted,
    }))
    .unwrap()
}

#[test]
fn a_list_is_one_the_plugin_reads_or_writes_tasks_in_while_it_is_there() {
    use tisty_core::Op;
    use tisty_core::event::{DeviceId, Event, ListAdd};
    use ulid::Ulid;

    let mut state = State::default();
    let mut happens = |op: Op| {
        let at = jiff::Timestamp::from_millisecond(1).unwrap();
        state.apply(&Event::new(DeviceId("dev_a".into()), at, op));
    };
    let [work, home, old] = [(); 3].map(|()| {
        let id = Ulid::generate();
        let d = ListAdd {
            name: "Una".into(),
            order: "a0".into(),
            color: None,
        };
        happens(Op::ListAdd { id, d });
        id
    });
    happens(Op::ListArchive { id: old });

    let reached = |permissions: &[(&str, Option<&str>)]| {
        let mut lists = lists_of(&state, &granted(permissions));
        lists.sort();
        lists
    };
    let sorted = |all: &[Ulid]| {
        let mut all: Vec<String> = all.iter().map(Ulid::to_string).collect();
        all.sort();
        all
    };
    let (at_work, at_home) = (work.to_string(), home.to_string());
    assert_eq!(reached(&[("docs.read", None)]), Vec::<String>::new());
    assert_eq!(reached(&[("tasks.read", None)]), sorted(&[work, home]));
    assert_eq!(reached(&[("tasks.write", None)]), sorted(&[work, home]));
    let narrowed = [("tasks.read", Some(at_work.as_str()))];
    assert_eq!(reached(&narrowed), sorted(&[work]));
    assert_eq!(
        reached(&[narrowed[0], ("tasks.write", Some(at_home.as_str()))]),
        sorted(&[work, home])
    );

    let private = tempfile::tempdir().unwrap();
    let into = vec![Setting {
        id: "into".to_owned(),
        title: "Make the tasks in".to_owned(),
        hint: None,
        kind: Kind::List,
    }];
    let named = |permissions: &[(&str, Option<&str>)]| Named {
        folders: Vec::new(),
        lists: reached(permissions),
    };
    let keep = |named: &Named, id: Ulid| {
        let said = json!(id.to_string());
        set(private.path(), "kanban", &into, named, "into", said)
    };
    let everywhere = named(&[("tasks.read", None)]);
    assert!(keep(&everywhere, old).is_err());
    assert_eq!(keep(&everywhere, home).unwrap()["into"], json!(at_home));
    let later = held_for(private.path(), "kanban", &into, &named(&narrowed));
    assert_eq!(later["into"], Value::Null);
}

#[test]
fn a_secret_stays_while_its_plugin_is_installed_and_goes_when_it_is_not() {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    let private = paths.private();
    crate::plugin_secrets::keep(&private, "kanban", "token", "api.example.com", TOKEN).unwrap();
    let record = json!({
        "id": "kanban", "name": "Kanban", "version": "1.0.0", "api": "1.0",
        "print": "0", "provenance": "loose", "declared": [], "granted": [],
    });
    let at = paths.plugins().join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("kanban.json"), record.to_string()).unwrap();
    assert!(!holds(
        &tisty_plugin::approved::record(&paths.plugins(), "kanban").unwrap(),
        PERMISSION
    ));

    still_there(&paths, "kanban").unwrap();
    assert!(crate::plugin_secrets::saved(&private, "kanban").contains_key("token"));

    std::fs::remove_file(at.join("kanban.json")).unwrap();
    assert!(still_there(&paths, "kanban").is_err());
    assert!(crate::plugin_secrets::saved(&private, "kanban").is_empty());
}
