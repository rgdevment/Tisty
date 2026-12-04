use super::*;

const OLD: &str = "/old/tisty";
const NEW: &str = "/opt/tisty";
const ENDS: [&str; 2] = ["before-tisty", "before-tisty-last"];

struct Room {
    home: tempfile::TempDir,
}

impl Room {
    fn new() -> Self {
        Room {
            home: tempfile::tempdir().unwrap(),
        }
    }

    fn place(&self, command: &str, os: places::Os, packaged: bool) -> Place {
        let home = self.home.path().to_path_buf();
        Place {
            distro: None,
            os,
            home: home.clone(),
            config: home.join(".config"),
            dsh: home.join(".dsh"),
            appdata: Some(home.join("AppData/Roaming")),
            local: Some(home.join("AppData/Local")),
            bins: Vec::new(),
            command: command.to_string(),
            open: true,
            packaged,
            mount: String::new(),
            copilot: None,
        }
    }

    fn here(&self, command: &str) -> Place {
        self.place(command, places::Os::Linux, false)
    }

    fn put(at: &Path, text: &str) {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn copies(at: &Path) -> Vec<String> {
        let named = at.file_name().unwrap().to_string_lossy().into_owned();
        ENDS.iter()
            .filter(|end| at.with_file_name(format!("{named}.{end}")).exists())
            .map(|end| end.to_string())
            .collect()
    }
}

fn client(id: &str) -> Client {
    catalog::all().into_iter().find(|it| it.id == id).unwrap()
}

fn mend_out(one: &Client, place: &Place, at: &Path) -> (Option<Stuck>, Option<Stuck>) {
    let ask = Mend {
        connection: None,
        hooks: vec![OLD.to_string()],
        hooks_out: true,
    };
    mend_at(one, place, at, &ask)
}

#[test]
fn an_empty_event_list_the_person_had_survives_taking_stale_hooks_out_and_the_copies_go() {
    let was = "{\n  \"hooks\": {\n    \"Stop\": []\n  }\n}\n";
    let room = Room::new();
    let one = client("claude-code");
    let at = Hooked::of("claude-code")
        .unwrap()
        .file(&room.here(NEW))
        .unwrap();
    Room::put(&at, was);
    hook_at(&one, &room.here(OLD)).unwrap();
    let hooked = std::fs::read_to_string(&at).unwrap();
    assert!(
        hooked.contains(OLD) && hooked.contains("\"Stop\""),
        "{hooked}"
    );
    assert!(!Room::copies(&at).is_empty());

    let (connection, hooks) = mend_out(&one, &room.here(NEW), &at);

    assert!(connection.is_none() && hooks.is_none(), "{hooks:?}");
    assert_eq!(std::fs::read_to_string(&at).unwrap(), was);
    assert_eq!(Room::copies(&at), Vec::<String>::new());
}

#[test]
fn taking_stale_hooks_out_of_a_shared_file_keeps_the_copies_while_the_connection_is_there() {
    let was = "{\n  \"hooks\": {\n    \"AfterAgent\": []\n  }\n}\n";
    let room = Room::new();
    let one = client("gemini-cli");
    let at = one.file(&room.here(NEW)).unwrap();
    Room::put(&at, was);
    wire_at(&one, &room.here(NEW), &at).unwrap();
    hook_at(&one, &room.here(OLD)).unwrap();

    let (connection, hooks) = mend_out(&one, &room.here(NEW), &at);

    assert!(connection.is_none() && hooks.is_none(), "{hooks:?}");
    let now = std::fs::read_to_string(&at).unwrap();
    let read: serde_json::Value = serde_json::from_str(&now).unwrap();
    assert_eq!(
        read["hooks"],
        serde_json::json!({ "AfterAgent": [] }),
        "{now}"
    );
    assert!(one.holds(&now) && !now.contains(OLD), "{now}");
    assert_eq!(Room::copies(&at).len(), 2, "{:?}", Room::copies(&at));

    unwire_at(&one, &room.here(NEW), &at).unwrap();

    assert_eq!(std::fs::read_to_string(&at).unwrap(), was);
    assert_eq!(Room::copies(&at), Vec::<String>::new());
}

#[test]
fn an_empty_file_in_the_store_folder_is_never_removed_and_one_elsewhere_is() {
    for (packaged, os, stays) in [
        (true, places::Os::Windows, true),
        (false, places::Os::Windows, false),
    ] {
        let room = Room::new();
        let place = room.place(NEW, os, packaged);
        let one = client("claude-desktop");
        let at = one.file(&place).unwrap();
        assert!(at.starts_with(place.appdata.as_ref().unwrap()), "{at:?}");
        Room::put(&at, "");

        wire_at(&one, &place, &at).unwrap();
        unwire_at(&one, &place, &at).unwrap();

        let what = format!("packaged={packaged} os={os:?}");
        assert_eq!(at.exists(), stays, "{what}");
        if stays {
            assert_eq!(std::fs::read_to_string(&at).unwrap(), "", "{what}");
        }
        assert_eq!(Room::copies(&at), Vec::<String>::new(), "{what}");
    }
}

#[test]
fn an_empty_object_in_the_store_folder_comes_back_byte_for_byte() {
    let was = "{\r\n}\r\n";
    let room = Room::new();
    let place = room.place(NEW, places::Os::Windows, true);
    let one = client("claude-desktop");
    let at = one.file(&place).unwrap();
    Room::put(&at, was);

    wire_at(&one, &place, &at).unwrap();
    unwire_at(&one, &place, &at).unwrap();

    assert_eq!(std::fs::read_to_string(&at).unwrap(), was);
    assert_eq!(Room::copies(&at), Vec::<String>::new());
}

fn linked(real: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(real, link).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(real, link).unwrap();
}

#[test]
#[cfg_attr(
    windows,
    ignore = "a link needs a privilege Windows gives only to some accounts"
)]
fn a_link_to_an_empty_file_stays_a_link_to_an_empty_file() {
    let room = Room::new();
    let place = room.here(NEW);
    let one = client("claude-code");
    let at = one.file(&place).unwrap();
    let real = room.home.path().join("dotfiles/claude.json");
    Room::put(&real, "");
    linked(&real, &at);

    wire_at(&one, &place, &at).unwrap();
    assert!(std::fs::read_to_string(&real).unwrap().contains("tisty"));
    unwire_at(&one, &place, &at).unwrap();

    assert!(std::fs::symlink_metadata(&at).unwrap().is_symlink());
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "");
    assert_eq!(Room::copies(&at), Vec::<String>::new());
}
