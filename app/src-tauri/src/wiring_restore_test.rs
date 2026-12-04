use super::*;

const COMMAND: &str = "/opt/tisty";
const CLAUDE: &str = ".claude.json";
const SETTINGS: &str = ".claude/settings.json";

struct Room {
    home: tempfile::TempDir,
}

impl Room {
    fn new() -> Self {
        Room {
            home: tempfile::tempdir().unwrap(),
        }
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.home.path().join(rel)
    }

    fn put(&self, rel: &str, text: &str) {
        let at = self.at(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn read(&self, rel: &str) -> Option<String> {
        std::fs::read_to_string(self.at(rel)).ok()
    }

    fn here(&self) -> Place {
        Place {
            distro: None,
            os: places::Os::Linux,
            home: self.home.path().to_path_buf(),
            config: self.home.path().join(".config"),
            dsh: self.home.path().join(".dsh"),
            appdata: None,
            local: None,
            bins: Vec::new(),
            command: COMMAND.to_string(),
            open: true,
            packaged: false,
            mount: String::new(),
            copilot: None,
        }
    }

    fn client(id: &str) -> Client {
        catalog::all().into_iter().find(|it| it.id == id).unwrap()
    }

    fn wire(&self, id: &str) {
        let client = Room::client(id);
        let at = client.file(&self.here()).unwrap();
        wire_at(&client, &self.here(), &at).unwrap();
    }

    fn unwire(&self, id: &str) {
        let client = Room::client(id);
        let at = client.file(&self.here()).unwrap();
        unwire_at(&client, &self.here(), &at).unwrap();
    }

    fn hook(&self, id: &str) {
        hook_at(&Room::client(id), &self.here()).unwrap();
    }

    fn unhook(&self, id: &str) {
        unhook_at(&Room::client(id), &self.here()).unwrap();
    }

    fn copies(&self, rel: &str) -> [Option<String>; 2] {
        ["before-tisty", "before-tisty-last"].map(|end| self.read(&format!("{rel}.{end}")))
    }
}

#[test]
fn a_file_that_was_not_there_is_not_there_again_and_leaves_no_copy() {
    let room = Room::new();

    room.wire("claude-code");
    assert_eq!(room.copies(CLAUDE), [Some(String::new()), None]);
    room.unwire("claude-code");

    assert_eq!(room.read(CLAUDE), None);
    assert_eq!(room.copies(CLAUDE), [None, None]);
}

#[test]
fn an_empty_object_comes_back_byte_for_byte() {
    for was in ["{}", "{}\n", "{ }", "{\r\n}\r\n"] {
        let room = Room::new();
        room.put(CLAUDE, was);

        room.wire("claude-code");
        room.unwire("claude-code");

        assert_eq!(room.read(CLAUDE).as_deref(), Some(was), "{was:?}");
        assert_eq!(room.copies(CLAUDE), [None, None], "{was:?}");
    }
}

#[test]
fn an_empty_key_the_person_already_had_stays() {
    let was = "{\n  \"mcpServers\": {},\n  \"a\": 1\n}\n";
    let room = Room::new();
    room.put(CLAUDE, was);

    room.wire("claude-code");
    room.unwire("claude-code");

    assert_eq!(room.read(CLAUDE).as_deref(), Some(was));
}

#[test]
fn a_file_the_person_edited_in_between_loses_only_what_tisty_added() {
    let room = Room::new();
    room.put(CLAUDE, "{\n  \"a\": 1\n}\n");
    room.wire("claude-code");
    let wired = room.read(CLAUDE).unwrap();
    room.put(CLAUDE, &wired.replace("\"a\": 1", "\"a\": 1,\n  \"b\": 2"));

    room.unwire("claude-code");

    let now = room.read(CLAUDE).unwrap();
    let read: serde_json::Value = serde_json::from_str(&now).unwrap();
    assert_eq!(read, serde_json::json!({ "a": 1, "b": 2 }), "{now}");
    assert_eq!(room.copies(CLAUDE), [None, None]);
}

#[test]
fn an_empty_list_of_an_event_the_person_had_stays() {
    let was = "{\n  \"hooks\": {\n    \"Stop\": []\n  }\n}\n";
    let room = Room::new();
    room.put(SETTINGS, was);

    room.hook("claude-code");
    let hooked = room.read(SETTINGS).unwrap();
    assert!(
        hooked.contains("\"Stop\"") && hooked.contains(COMMAND),
        "{hooked}"
    );
    room.unhook("claude-code");

    assert_eq!(room.read(SETTINGS).as_deref(), Some(was));
    assert_eq!(room.copies(SETTINGS), [None, None]);
}

#[test]
fn hooks_tisty_added_go_with_their_key() {
    let was = "{\n  \"model\": \"opus\"\n}\n";
    let room = Room::new();
    room.put(SETTINGS, was);

    room.hook("claude-code");
    room.unhook("claude-code");

    assert_eq!(room.read(SETTINGS).as_deref(), Some(was));
    assert_eq!(room.copies(SETTINGS), [None, None]);
}

#[test]
fn copies_written_by_an_older_tisty_are_never_taken_for_a_missing_file() {
    let room = Room::new();
    room.wire("claude-code");
    std::fs::remove_file(room.at(&format!("{CLAUDE}.before-tisty"))).unwrap();

    room.unwire("claude-code");

    let now = room.read(CLAUDE).unwrap();
    assert!(
        now.contains("mcpServers") && !now.contains("tisty"),
        "{now}"
    );
}
