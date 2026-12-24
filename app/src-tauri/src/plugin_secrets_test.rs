use super::*;

const HOST: &str = "api.example.com";
const TOKEN: &str = "ghp_nobody-may-read-this";

fn read(private: &Path, id: &str, setting: &str, host: &str) -> Option<String> {
    told_to(private, id, setting, host)
        .unwrap()
        .map(|one| one.to_string())
}

fn noted_for(private: &Path, id: &str) -> Index {
    index(private, id).unwrap().unwrap()
}

fn in_the_system(id: &str, index: &Index) -> Option<String> {
    plugin_secrets().unwrap().read(&key(id, index)).unwrap()
}

#[test]
fn one_is_kept_replaced_and_let_go_without_touching_the_others() {
    let room = tempfile::tempdir().unwrap();
    let private = room.path();
    keep(private, "kanban", "token", HOST, TOKEN).unwrap();
    keep(private, "kanban", "other", "cdn.example.com", "second").unwrap();
    keep(private, "kanban", "token", HOST, "new").unwrap();
    keep(private, "weather", "token", HOST, "theirs").unwrap();
    assert_eq!(
        read(private, "kanban", "token", HOST).as_deref(),
        Some("new")
    );

    let_go(private, "kanban", "token").unwrap();
    assert_eq!(read(private, "kanban", "token", HOST), None);
    assert_eq!(
        read(private, "kanban", "other", "cdn.example.com").as_deref(),
        Some("second")
    );
    assert_eq!(
        read(private, "weather", "token", HOST).as_deref(),
        Some("theirs")
    );
}

#[test]
fn the_file_beside_it_says_the_host_and_never_the_secret() {
    let room = tempfile::tempdir().unwrap();
    keep(room.path(), "kanban", "token", HOST, TOKEN).unwrap();
    let said = std::fs::read_to_string(at(room.path(), "kanban")).unwrap();
    assert!(said.contains(HOST));
    assert!(!said.contains(TOKEN));
    assert_eq!(saved(room.path(), "kanban")["token"], HOST);
}

#[test]
fn letting_go_of_the_last_one_leaves_nothing_in_the_system() {
    let room = tempfile::tempdir().unwrap();
    keep(room.path(), "kanban", "token", HOST, TOKEN).unwrap();
    let kept = noted_for(room.path(), "kanban");
    assert!(in_the_system("kanban", &kept).is_some());
    let_go(room.path(), "kanban", "token").unwrap();
    assert_eq!(in_the_system("kanban", &kept), None);
    assert!(!at(room.path(), "kanban").exists());
}

#[test]
fn forgetting_a_plugin_takes_every_secret_of_it_and_none_of_another() {
    let room = tempfile::tempdir().unwrap();
    keep(room.path(), "kanban", "token", HOST, TOKEN).unwrap();
    keep(room.path(), "kanban", "other", "cdn.example.com", "second").unwrap();
    keep(room.path(), "kanban-two", "token", HOST, "theirs").unwrap();
    let kept = noted_for(room.path(), "kanban");
    forget(room.path(), "kanban").unwrap();
    assert_eq!(in_the_system("kanban", &kept), None);
    assert!(!at(room.path(), "kanban").exists());
    assert_eq!(
        read(room.path(), "kanban-two", "token", HOST).as_deref(),
        Some("theirs")
    );
    forget(room.path(), "kanban").unwrap();
}

#[test]
fn leaving_takes_the_secrets_of_every_plugin() {
    let room = tempfile::tempdir().unwrap();
    for id in ["kanban", "weather"] {
        keep(room.path(), id, "token", HOST, TOKEN).unwrap();
    }
    let kept: Vec<_> = ["kanban", "weather"]
        .map(|id| (id, noted_for(room.path(), id)))
        .into();
    forget_all(room.path());
    for (id, index) in kept {
        assert_eq!(in_the_system(id, &index), None);
    }
    assert!(!plugin_secrets_noted(room.path()).exists());
}

#[test]
fn the_secrets_of_a_plugin_no_longer_installed_go_and_the_others_stay() {
    let room = tempfile::tempdir().unwrap();
    let plugins = room.path().join("plugins");
    let records = plugins.join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    std::fs::write(records.join("kanban.json"), b"{}").unwrap();
    for id in ["kanban", "weather"] {
        keep(room.path(), id, "token", HOST, TOKEN).unwrap();
    }
    let gone = noted_for(room.path(), "weather");

    forget_removed(room.path(), &plugins);

    assert_eq!(in_the_system("weather", &gone), None);
    assert!(saved(room.path(), "weather").is_empty());
    assert_eq!(
        read(room.path(), "kanban", "token", HOST).as_deref(),
        Some(TOKEN)
    );
}

#[test]
fn two_folders_of_tisty_on_one_computer_do_not_share_a_secret() {
    let (one, two) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    keep(one.path(), "kanban", "token", HOST, TOKEN).unwrap();
    keep(two.path(), "kanban", "token", HOST, "theirs").unwrap();
    forget(two.path(), "kanban").unwrap();
    assert_eq!(
        read(one.path(), "kanban", "token", HOST).as_deref(),
        Some(TOKEN)
    );
}

#[test]
fn one_saved_for_another_host_is_not_told_and_is_let_go() {
    let room = tempfile::tempdir().unwrap();
    keep(room.path(), "kanban", "token", HOST, TOKEN).unwrap();
    assert_eq!(
        read(room.path(), "kanban", "token", "evil.example.net"),
        None
    );
    assert_eq!(read(room.path(), "kanban", "token", HOST), None);
    assert!(saved(room.path(), "kanban").is_empty());
}

#[test]
fn a_file_changed_by_hand_does_not_send_a_secret_to_another_host() {
    let room = tempfile::tempdir().unwrap();
    keep(room.path(), "kanban", "token", HOST, TOKEN).unwrap();
    let mut kept = noted_for(room.path(), "kanban");
    kept.saved.insert("token".into(), "evil.example.net".into());
    noted(room.path(), "kanban", &kept).unwrap();
    assert_eq!(
        read(room.path(), "kanban", "token", "evil.example.net"),
        None
    );
}

#[test]
fn only_what_the_version_now_declares_stays() {
    let room = tempfile::tempdir().unwrap();
    let secret = |id: &str, host: &str| Setting {
        id: id.to_owned(),
        title: id.to_owned(),
        hint: None,
        kind: Kind::Secret {
            host: host.to_owned(),
        },
    };
    for id in ["token", "moved", "dropped"] {
        keep(room.path(), "kanban", id, HOST, TOKEN).unwrap();
    }
    let now = [secret("token", HOST), secret("moved", "cdn.example.com")];
    keep_declared(room.path(), "kanban", &now).unwrap();
    let left = saved(room.path(), "kanban");
    assert_eq!(left.keys().collect::<Vec<_>>(), ["token"]);
    let all = opened("kanban", &noted_for(room.path(), "kanban")).unwrap();
    assert_eq!(all.keys().collect::<Vec<_>>(), ["token"]);
}

#[test]
fn an_index_that_cannot_be_read_stops_the_call_and_one_that_says_nothing_does_not() {
    let room = tempfile::tempdir().unwrap();
    let unreadable = at(room.path(), "kanban");
    std::fs::create_dir_all(&unreadable).unwrap();
    assert!(keep(room.path(), "kanban", "token", HOST, TOKEN).is_err());
    assert!(forget(room.path(), "kanban").is_err());
    assert!(unreadable.exists());

    let broken = at(room.path(), "weather");
    std::fs::write(&broken, b"{").unwrap();
    forget(room.path(), "weather").unwrap();
    assert!(!broken.exists());
}
