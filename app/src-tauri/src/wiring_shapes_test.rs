use super::*;

#[cfg(windows)]
const HOST: (places::Os, &str, &str) = (
    places::Os::Windows,
    "C:\\New\\tisty.exe",
    "C:\\NoSuch\\tisty.exe",
);
#[cfg(not(windows))]
const HOST: (places::Os, &str, &str) = (places::Os::Linux, "/New/tisty", "/NoSuch/tisty");
const NEW: &str = HOST.1;
const OLD: &str = HOST.2;

fn in_json(said: &str) -> String {
    serde_json::to_string(said).unwrap()
}

fn client(id: &str) -> Client {
    catalog::all().into_iter().find(|it| it.id == id).unwrap()
}

fn place(home: &Path, command: &str) -> Place {
    Place {
        distro: None,
        os: HOST.0,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: Vec::new(),
        command: command.to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

struct Room {
    home: tempfile::TempDir,
}

impl Room {
    fn with(rel: &str, text: &str) -> Self {
        let room = Room {
            home: tempfile::tempdir().unwrap(),
        };
        room.put(rel, text.as_bytes());
        room
    }

    fn put(&self, rel: &str, bytes: &[u8]) {
        let at = self.home.path().join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, bytes).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.home.path().join(rel)).unwrap()
    }

    fn bytes(&self, rel: &str) -> Option<Vec<u8>> {
        std::fs::read(self.home.path().join(rel)).ok()
    }

    fn here(&self) -> Place {
        place(self.home.path(), NEW)
    }

    fn row(&self, id: &str) -> Seen {
        told(&client(id), &self.here(), None).unwrap()
    }

    fn at(&self, id: &str) -> PathBuf {
        client(id).file(&self.here()).unwrap()
    }

    fn wire(&self, id: &str) -> Result<(), Stuck> {
        wire_at(&client(id), &self.here(), &self.at(id))
    }

    fn unwire(&self, id: &str) -> Result<(), Stuck> {
        unwire_at(&client(id), &self.here(), &self.at(id))
    }

    fn hook(&self) -> Result<(), Stuck> {
        hook_at(&client("claude-code"), &self.here())
    }

    fn unhook(&self) -> Result<(), Stuck> {
        unhook_at(&client("claude-code"), &self.here())
    }

    fn mend(&self, id: &str, ask: Mend) -> (Option<Stuck>, Option<Stuck>) {
        mend_at(&client(id), &self.here(), &self.at(id), &ask)
    }

    fn listed(&self, rel: &str) -> Vec<String> {
        let mut all: Vec<String> = std::fs::read_dir(self.home.path().join(rel))
            .unwrap()
            .flatten()
            .map(|one| one.file_name().to_string_lossy().into_owned())
            .collect();
        all.sort();
        all
    }
}

fn connection() -> Mend {
    Mend {
        connection: Some(OLD.into()),
        ..Mend::default()
    }
}

fn hooks() -> Mend {
    Mend {
        hooks: vec![OLD.into()],
        ..Mend::default()
    }
}

const CODEX: &str = ".codex/config.toml";
const CLAUDE: &str = ".claude.json";
const SETTINGS: &str = ".claude/settings.json";

#[test]
fn every_way_codex_is_written_is_fixed_changing_the_program_alone() {
    let o = OLD;
    for (named, text) in [
        (
            "inline",
            format!(
                "# top\r\n[mcp_servers]\r\ntisty = {{ command = '{o}', args = [\"mcp\"] }} # mine\r\nother = {{ command = \"x\" }}\r\n"
            ),
        ),
        (
            "dotted",
            format!(
                "model = \"m\"\nmcp_servers.tisty.command = '{o}' # why\nmcp_servers.tisty.args = [ \"mcp\" , ] # tail\n# note\nmcp_servers.other.command = \"x\"\n"
            ),
        ),
        (
            "dotted in a table",
            format!(
                "[mcp_servers]\n# a\ntisty.command = '{o}'\n# b\ntisty.args = [\"mcp\"]\ntisty.env.X = \"1\"\n"
            ),
        ),
        (
            "several lines",
            format!(
                "[mcp_servers.tisty] # head\n# before\ncommand = '{o}'   # cmd\nargs = [\n  # first\n  \"mcp\", # the arg\n]\n\n# env\n[mcp_servers.tisty.env]\nA = \"1\"\n"
            ),
        ),
        (
            "a text that looks like it",
            format!(
                "note = \"\"\"\n[mcp_servers.tisty]\ncommand = 'fake'\n\"\"\"\n\n[mcp_servers.tisty]\ncommand = '{o}'\nargs = [\"mcp\"]\n"
            ),
        ),
        (
            "keys in quotes",
            format!("[mcp_servers.\"tisty\"]\n\"command\" = '{o}'\n'args' = [\"mcp\"]\n"),
        ),
        (
            "Windows ends",
            format!("[mcp_servers.tisty]\r\ncommand = '{o}'\r\nargs = [\r\n\"mcp\",\r\n]\r\n"),
        ),
        (
            "ends of both kinds",
            format!("a = 1\r\n[mcp_servers.tisty]\ncommand = '{o}'\r\nargs = [\"mcp\"]\n"),
        ),
        (
            "a mark at the start",
            format!("\u{feff}[mcp_servers.tisty]\ncommand = '{o}'\nargs = [\"mcp\"]\n"),
        ),
        (
            "no end to its last line",
            format!("[mcp_servers.tisty]\nargs=[\"mcp\"]\ncommand='{o}'"),
        ),
        (
            "a last table with no end",
            format!("[mcp_servers.tisty]\ncommand='{o}'\n[other]"),
        ),
        (
            "a subtable",
            format!(
                "[mcp_servers.tisty]\ncommand = '{o}'\n\n[mcp_servers.tisty.tools.read]\napproval_mode = \"approve\"\n"
            ),
        ),
        (
            "a text over two lines",
            format!("note = '''a\r\nb'''\r\n[mcp_servers.tisty]\r\ncommand = '{o}'\r\n"),
        ),
    ] {
        let room = Room::with(CODEX, &text);
        assert!(room.row("codex").gone, "{named}: {:?}", room.row("codex"));

        let (failed, _) = room.mend("codex", connection());

        assert!(failed.is_none(), "{named}: {failed:?}");
        let expected = text.replace(&format!("'{o}'"), "@");
        let now = room.read(CODEX);
        let now = now
            .replace(&in_json(NEW), "@")
            .replace(&format!("'{NEW}'"), "@");
        assert_eq!(now, expected, "{named}");
        assert!(room.row("codex").wired, "{named}");
    }
}

#[test]
fn codex_keeps_every_comment_when_tisty_is_taken_out() {
    for text in [
        "# top\nmodel = \"a\"\n\n[mcp_servers.tisty]\ncommand = 'C:\\New\\tisty.exe'\nargs = [\"mcp\"]\n\n# my other server\n[mcp_servers.other]\ncommand = \"x\"\n",
        "# MY CONFIG\n# second line\n[mcp_servers.tisty]\ncommand = 'C:\\New\\tisty.exe'\nargs = [\"mcp\"]\n\n[mcp_servers.tisty.tools.read]\napproval_mode = \"approve\"\n\n# mine\n[mcp_servers.other]\ncommand = \"x\"\n",
        "[mcp_servers.tisty]\ncommand = 'C:\\New\\tisty.exe'\nargs = [\"mcp\"]\n\n# TODO: add the postgres server\n# [mcp_servers.pg]\n# command = \"pg\"\n",
    ] {
        let room = Room::with(CODEX, text);

        room.unwire("codex").unwrap();

        let now = room.read(CODEX);
        assert!(!now.contains("tisty"), "{now}");
        assert!(now.parse::<::toml::Table>().is_ok(), "{now}");
        for note in text.lines().filter(|line| line.starts_with('#')) {
            assert!(now.contains(note), "«{note}» was lost:\n{now}");
        }
    }
}

const FILES_THAT_ARE_NOT_JSON: [(&str, &str); 6] = [
    (
        "cut short",
        "{ \"projects\": { \"C:/x\": { \"history\": [1,2",
    ),
    (
        "cut inside its hooks",
        "{ \"a\": 1, \"hooks\": { \"Stop\": [ ",
    ),
    (
        "a conflict",
        "{\n<<<<<<< HEAD\n  \"a\": 1,\n=======\n  \"a\": 2,\n>>>>>>> x\n  \"b\": {}\n}\n",
    ),
    (
        "a comma missing",
        "{\n  \"a\": 1\n  \"mcpServers\": { \"mine\": { \"command\": \"m\" } }\n}\n",
    ),
    (
        "another kind of JSON",
        "{\n  mcpServers: { mine: { command: 'm' } },\n}\n",
    ),
    ("two of them", "{ \"a\": 1 }\n{ \"b\": 2 }\n"),
];

#[test]
fn a_file_that_is_not_json_is_never_written() {
    for (named, text) in FILES_THAT_ARE_NOT_JSON {
        let room = Room::with(CLAUDE, text);
        room.put(SETTINGS, text.as_bytes());

        assert!(room.wire("claude-code").is_err(), "{named}");
        assert!(room.hook().is_err(), "{named}");

        assert_eq!(room.read(CLAUDE), text, "{named}");
        assert_eq!(room.read(SETTINGS), text, "{named}");
        assert_eq!(room.listed(".claude"), ["settings.json"], "{named}");
    }
}

fn utf16(text: &str, mark: bool) -> Vec<u8> {
    let mut all = if mark { vec![0xFF, 0xFE] } else { Vec::new() };
    all.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    all
}

#[test]
fn a_file_in_another_encoding_is_never_written() {
    for mark in [true, false] {
        let json = utf16("{ \"permissions\": { \"allow\": [\"Bash\"] } }", mark);
        let toml = utf16("model = \"x\"\n", mark);
        let room = Room::with("x", "");
        room.put(CLAUDE, &json);
        room.put(SETTINGS, &json);
        room.put(CODEX, &toml);

        assert!(room.wire("claude-code").is_err(), "{mark}");
        assert!(room.hook().is_err(), "{mark}");
        assert!(room.wire("codex").is_err(), "{mark}");

        let bytes = |rel: &str| std::fs::read(room.home.path().join(rel)).unwrap();
        assert_eq!(bytes(CLAUDE), json, "{mark}");
        assert_eq!(bytes(SETTINGS), json, "{mark}");
        assert_eq!(bytes(CODEX), toml, "{mark}");
    }
}

const FILES_THAT_STAY_WRITABLE: [(&str, &str); 9] = [
    ("empty", ""),
    ("spaces", "  \r\n \t"),
    ("plain", "{ \"a\": 1 }"),
    ("a mark at the start", "\u{feff}{\r\n  \"a\": 1\r\n}\r\n"),
    (
        "comments",
        "{\n  // mine: http://x//y\n  \"a\": \"http://x//y\", /* z */\n  \"b\": 2\n}\n",
    ),
    ("a comma at the end", "{\n  \"a\": [1, 2,],\n}\n"),
    ("half an emoji", "{ \"history\": \"\\ud83d\", \"a\": 1 }"),
    (
        "a number past any",
        "{ \"id\": 12345678901234567890123, \"e\": 1E400 }",
    ),
    ("no end to its last line", "{\n  \"a\": 1\n}"),
];

#[test]
fn what_could_be_written_before_still_can() {
    for (named, text) in FILES_THAT_STAY_WRITABLE {
        let room = Room::with(CLAUDE, text);
        room.put(SETTINGS, text.as_bytes());

        room.wire("claude-code")
            .unwrap_or_else(|why| panic!("{named}: {why:?}"));
        room.hook().unwrap_or_else(|why| panic!("{named}: {why:?}"));

        let seen = room.row("claude-code");
        assert!(seen.wired && seen.hooks.unwrap().on, "{named}");
        room.unhook().unwrap();
        room.unwire("claude-code").unwrap();
        let seen = room.row("claude-code");
        assert!(!seen.wired && !seen.hooks.unwrap().on, "{named}");
        let was = (!text.trim().is_empty()).then(|| text.as_bytes().to_vec());
        for rel in [CLAUDE, SETTINGS] {
            assert_eq!(room.bytes(rel), was, "{named}: {rel}");
            assert_eq!(room.bytes(&format!("{rel}.before-tisty")), None, "{named}");
            assert_eq!(
                room.bytes(&format!("{rel}.before-tisty-last")),
                None,
                "{named}"
            );
        }
    }
}

#[test]
fn codex_is_written_into_whatever_toml_it_had() {
    for text in [
        "",
        "model = \"x\"",
        "\u{feff}model = \"x\"\r\n",
        "a = 1\r\nb = 2\n",
    ] {
        let room = Room::with(CODEX, text);
        room.wire("codex").unwrap();
        assert!(room.row("codex").wired, "{text:?}");
    }
}

#[test]
fn a_hook_of_the_persons_stays_whatever_shape_it_is_in() {
    for text in [
        r#"{ "hooks": { "SessionStart": { "hooks": [ { "type": "command", "command": "mine.exe" } ] } } }"#,
        r#"{ "hooks": { "Stop": "echo mine" } }"#,
        r#"{ "hooks": { "SessionStart": null, "Stop": [] } }"#,
        r#"{ "hooks": [ { "mine": 1 } ] }"#,
        r#"{ "hooks": "mine" }"#,
        r#"{ "hooks": null }"#,
    ] {
        let room = Room::with(SETTINGS, text);
        assert!(room.hook().is_err(), "{text}");
        assert_eq!(room.read(SETTINGS), text);
    }
    let text = r#"{ "hooks": { "SessionStart": ["mine.exe", 3, null, {"hooks": "mine"}], "PreToolUse": [ { "hooks": [ { "command": "mine2" } ] } ] } }"#;
    let room = Room::with(SETTINGS, text);
    room.hook().unwrap();
    room.unhook().unwrap();
    let now: serde_json::Value = serde_json::from_str(&room.read(SETTINGS)).unwrap();
    let was: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(now["hooks"]["SessionStart"], was["hooks"]["SessionStart"]);
    assert_eq!(now["hooks"]["PreToolUse"], was["hooks"]["PreToolUse"]);
}

const MINE: &str = r#"{ "type": "command", "command": "C:\\mine\\my-own-hook.exe" }"#;
fn ours() -> String {
    let old = in_json(OLD);
    format!(
        "{{ \"type\": \"command\", \"command\": {old}, \"args\": [\"hook\", \"claude-code\", \"start\"], \"timeout\": 99 }}"
    )
}

#[test]
fn taking_the_hooks_out_leaves_every_comment_and_a_list_that_still_reads() {
    let ours = ours();
    for text in [
        format!(
            "{{\n  \"hooks\": {{\n    \"SessionStart\": [\n      {{ \"hooks\": [\n        {ours}, // tisty\n        // MY NOTE: keep this one\n        {MINE}\n      ] }}\n    ]\n  }}\n}}\n"
        ),
        format!(
            "{{\n  \"hooks\": {{\n    \"SessionStart\": [\n      {{ \"hooks\": [\n        {MINE}, // MY NOTE\n        {ours}\n      ] }}\n    ]\n  }}\n}}\n"
        ),
        format!(
            "{{\n  \"hooks\": {{\n    \"SessionStart\": [\n      // MY NOTE about session start\n      {{ \"hooks\": [ {ours} ] }}\n      // disabled: {MINE}\n    ]\n  }}\n}}\n"
        ),
        format!(
            "{{\n  \"hooks\": {{\n    \"SessionStart\": [\n      {{ \"hooks\": [\n        // MY NOTE\n        {ours}\n        /* and after */\n      ] }}\n    ]\n  }}\n}}\n"
        ),
    ] {
        let room = Room::with(SETTINGS, &text);

        room.unhook().unwrap();

        let now = room.read(SETTINGS);
        assert!(!now.contains("NoSuch"), "{now}");
        assert!(now.contains("MY NOTE"), "{now}");
        assert_eq!(
            text.contains("my-own-hook"),
            now.contains("my-own-hook"),
            "{now}"
        );
        assert_eq!(
            text.contains("and after"),
            now.contains("and after"),
            "{now}"
        );
        assert!(!json::commented(&now) || json::valid(&now), "{now}");
        let bare: String = now
            .lines()
            .map(|line| line.split("//").next().unwrap())
            .collect();
        let bare = bare.replace("/* and after */", "");
        assert!(
            serde_json::from_str::<serde_json::Value>(&bare).is_ok(),
            "no comma is left hanging: {now}"
        );
    }
}

#[test]
fn a_line_the_person_wrapped_stays_when_hooks_or_connection_are_taken_out() {
    let ours = ours();
    let wrapped = r#"{ "type": "command", "command": "my-logger && $HOME/bin/tisty hook claude-code start" }"#;
    let text = format!(
        "{{ \"hooks\": {{ \"SessionStart\": [ {{ \"hooks\": [ {wrapped}, {ours} ] }} ] }} }}"
    );
    let only =
        format!("{{ \"hooks\": {{ \"SessionStart\": [ {{ \"hooks\": [ {wrapped} ] }} ] }} }}");

    let room = Room::with(SETTINGS, &text);
    let seen = room.row("claude-code").hooks.unwrap();
    assert!(seen.on && seen.apart);
    room.unhook().unwrap();
    assert!(room.read(SETTINGS).contains("my-logger"));
    let seen = room.row("claude-code").hooks.unwrap();
    assert!(!seen.on && seen.apart);
    assert!(room.hook().is_err(), "a second one would run beside it");
    assert!(room.read(SETTINGS).contains("my-logger"));

    let room = Room::with(SETTINGS, &only);
    room.wire("claude-code").unwrap();
    room.unwire("claude-code").unwrap();
    assert_eq!(room.read(SETTINGS), only);
}

#[test]
fn nothing_is_taken_out_when_one_of_the_two_files_cannot_be_read() {
    let room = Room::with("x", "");
    room.wire("claude-code").unwrap();
    let was = room.read(CLAUDE);
    room.put(SETTINGS, &utf16("{}", true));

    assert!(matches!(room.unwire("claude-code"), Err(Stuck::Unread(_))));

    assert_eq!(room.read(CLAUDE), was);
}

#[test]
fn connection_and_hooks_in_one_file_are_taken_out_in_one_write() {
    let room = Room::with(".gemini/settings.json", "{\n  \"theme\": \"dark\"\n}\n");
    room.wire("gemini-cli").unwrap();
    hook_at(&client("gemini-cli"), &room.here()).unwrap();
    let was = room.read(".gemini/settings.json");

    assert!(was.contains("mcpServers") && was.contains("hooks"), "{was}");

    room.unwire("gemini-cli").unwrap();

    assert_eq!(
        room.read(".gemini/settings.json"),
        "{
  \"theme\": \"dark\"
}
"
    );
    assert_eq!(room.bytes(".gemini/settings.json.before-tisty"), None);
    assert_eq!(room.bytes(".gemini/settings.json.before-tisty-last"), None);
}

#[test]
fn an_entry_the_person_wrote_their_own_way_is_never_connected_over() {
    for (id, rel, text) in [
        (
            "codex",
            CODEX,
            "[mcp_servers.tisty]\ncommand = \"wsl.exe\"\nargs = [\"-d\", \"Ubuntu\", \"tisty\", \"mcp\"] # mine\n",
        ),
        (
            "claude-code",
            CLAUDE,
            "{ \"mcpServers\": { \"tisty\": { \"command\": \"wsl.exe\", \"args\": [\"tisty\", \"mcp\"] } } }",
        ),
        (
            "claude-code",
            CLAUDE,
            "{ \"mcpServers\": { \"tisty\": { \"url\": \"http://x\" } } }",
        ),
    ] {
        let room = Room::with(rel, text);
        assert!(matches!(room.wire(id), Err(Stuck::Moved(_))), "{text}");
        assert_eq!(room.read(rel), text);
    }
}

#[test]
fn an_entry_already_there_that_cannot_be_changed_is_never_told_to_be_pasted_again() {
    let text = format!(
        "{{ \"mcpServers\": {{ \"tisty\": {{ \"command\": \"{}\" }} }} \"a\": 1 }}",
        OLD.replace('\\', "\\\\")
    );
    let room = Room::with(CLAUDE, &text);

    let (failed, _) = room.mend("claude-code", connection());

    assert!(matches!(failed, Some(Stuck::Unfixable(_))), "{failed:?}");
    assert_eq!(room.read(CLAUDE), text);
}

#[test]
fn what_the_agent_wrote_meanwhile_is_never_written_over() {
    let room = Room::with(CLAUDE, "{ \"numStartups\": 2 }");
    let at = room.at("claude-code");

    for (file, was) in [(&at, "{ \"numStartups\": 1 }"), (&at, "")] {
        let late = files::laid(file, was, "{ \"tisty\": 1 }", false);
        assert!(matches!(late, Err(Stuck::Moved(_))), "{late:?}");
    }
    let moved = Writes::default().change(&at, "{ \"numStartups\": 1 }", "{ \"tisty\": 1 }", false);
    assert!(matches!(moved, Err(Stuck::Moved(_))), "{moved:?}");
    let aside = Writes::default().change(&at, "{ \"numStartups\": 1 }", "{ \"tisty\": 1 }", true);
    assert!(matches!(aside, Err(Stuck::Moved(_))), "{aside:?}");
    let removed = Writes::default().remove(&at, "{ \"numStartups\": 1 }");
    assert!(matches!(removed, Err(Stuck::Moved(_))), "{removed:?}");

    assert_eq!(room.read(CLAUDE), "{ \"numStartups\": 2 }");
    assert_eq!(
        room.listed("."),
        [".claude.json"],
        "nothing is left beside it"
    );
    let missing = room.home.path().join("gone.json");
    let gone = Writes::default().change(&missing, "{ \"was\": 1 }", "{}", false);
    assert!(matches!(gone, Err(Stuck::Moved(_))), "{gone:?}");
}

#[cfg(windows)]
#[test]
fn a_hook_claude_runs_through_a_shell_is_written_so_that_shell_reads_it() {
    for (was, new, now) in [
        (
            "C:/NoSuch/tisty.exe hook claude-code start",
            NEW,
            "C:/New/tisty.exe hook claude-code start",
        ),
        (
            "\"C:/NoSuch/tisty.exe\" hook claude-code start",
            NEW,
            "\"C:/New/tisty.exe\" hook claude-code start",
        ),
        (
            "'C:\\\\NoSuch\\\\tisty.exe' hook claude-code start",
            NEW,
            "\"C:/New/tisty.exe\" hook claude-code start",
        ),
        (
            "C:/NoSuch/tisty.exe hook claude-code start && echo hi",
            "C:\\Program Files\\Tisty\\tisty.exe",
            "\"C:/Program Files/Tisty/tisty.exe\" hook claude-code start && echo hi",
        ),
    ] {
        let line = |said: &str| {
            format!(
                "{{ \"hooks\": {{ \"SessionStart\": [ {{ \"hooks\": [ {{ \"type\": \"command\", \"command\": {} }} ] }} ] }} }}",
                serde_json::to_string(said).unwrap()
            )
        };
        let room = Room::with(SETTINGS, &line(&was.replace("\\\\", "\\")));
        let here = place(room.home.path(), new);
        let claude = client("claude-code");
        let said = told(&claude, &here, None).unwrap().hooks.unwrap().stray;
        assert_eq!(said.len(), 1, "{was}");
        let ask = Mend {
            hooks: vec![said[0].said.clone()],
            ..Mend::default()
        };

        let (_, failed) = mend_at(&claude, &here, &room.at("claude-code"), &ask);

        assert!(failed.is_none(), "{failed:?}");
        assert_eq!(room.read(SETTINGS), line(now));
    }
    let named = |said: &str| {
        format!(
            "{{ \"hooks\": {{ \"SessionStart\": [ {{ \"hooks\": [ {{ \"type\": \"command\", \"shell\": \"powershell\", \"command\": \"{said}\" }} ] }} ] }} }}"
        )
    };
    let room = Room::with(
        SETTINGS,
        &named("& 'C:\\\\NoSuch\\\\tisty.exe' hook claude-code start"),
    );
    let (_, failed) = room.mend("claude-code", hooks());
    assert!(failed.is_none(), "{failed:?}");
    assert_eq!(
        room.read(SETTINGS),
        named("& 'C:\\\\New\\\\tisty.exe' hook claude-code start")
    );
    let powershell = r#"{ "hooks": { "SessionStart": [ { "hooks": [ { "type": "command", "command": "& 'C:\\NoSuch\\tisty.exe' hook claude-code start" } ] } ] } }"#;
    let room = Room::with(SETTINGS, powershell);
    let seen = room.row("claude-code").hooks.unwrap();
    assert!(
        seen.apart && seen.stray.is_empty(),
        "bash runs no such line"
    );
    let (_, failed) = room.mend("claude-code", hooks());
    assert!(matches!(failed, Some(Stuck::Moved(_))));
    assert_eq!(room.read(SETTINGS), powershell);
}

#[test]
fn one_agents_file_still_matters_while_an_app_that_runs_it_is_here() {
    let room = Room::with("x", "");
    let mut here = room.here();
    here.os = places::Os::Windows;
    here.local = Some(room.home.path().join("Local"));
    for (id, app) in [
        ("claude-code", "Local/AnthropicClaude/claude.exe"),
        ("claude-code", "Local/Programs/Microsoft VS Code/Code.exe"),
        ("claude-code", "Local/Programs/cursor/Cursor.exe"),
        ("codex", "Local/Programs/Microsoft VS Code/Code.exe"),
        ("codex", "Local/Programs/cursor/Cursor.exe"),
    ] {
        let _ = std::fs::remove_dir_all(room.home.path().join("Local"));
        assert!(!client(id).installed(&here), "{id}");
        room.put(app, b"x");
        assert!(client(id).installed(&here), "{id} through {app}");
    }
}

#[test]
fn only_a_record_that_names_tistys_plugin_is_asked_about_further() {
    let room = Room::with("x", "");
    let homes = || Some(agents::Homes::with(room.home.path(), &[]));
    let claude = client("claude-code");
    let records = ".claude/plugins/installed_plugins.json";
    let user = r#"{"version":2,"plugins":{"tisty@mcp":[{"scope":"user"}]}}"#;
    let project = r#"{"version":2,"plugins":{"tisty@mcp":[{"scope":"project"}]}}"#;
    let off = "\u{feff}{ \"enabledPlugins\": { \"tisty@mcp\": false } }";
    for (named, installed, settings, brings) in [
        ("neither", None, None, Some(false)),
        (
            "settings with a comment",
            None,
            Some("{ // x\n \"a\": 1 }"),
            Some(false),
        ),
        ("settings blank", None, Some(" \n"), Some(false)),
        (
            "settings with a mark",
            None,
            Some("\u{feff}{}"),
            Some(false),
        ),
        ("settings unreadable", None, Some("<<<<"), Some(false)),
        (
            "no such plugin",
            Some(r#"{"plugins":{}}"#),
            Some("<<<<"),
            Some(false),
        ),
        ("of one project", Some(project), Some("<<<<"), Some(false)),
        ("of the person", Some(user), Some("{}"), Some(true)),
        (
            "of the person, settings with a comment",
            Some(user),
            Some("{ // mine\n \"a\": 1 }"),
            None,
        ),
        ("of the person, no settings", Some(user), None, Some(true)),
        (
            "turned off, with a mark",
            Some(user),
            Some(off),
            Some(false),
        ),
        (
            "of the person, settings blank",
            Some(user),
            Some(" \n"),
            Some(true),
        ),
        (
            "of the person, settings unreadable",
            Some(user),
            Some("<<<<"),
            None,
        ),
        ("records unreadable", Some("{"), Some("{}"), None),
    ] {
        let _ = std::fs::remove_dir_all(room.home.path().join(".claude"));
        if let Some(text) = installed {
            room.put(records, text.as_bytes());
        }
        if let Some(text) = settings {
            room.put(SETTINGS, text.as_bytes());
        }
        let said = match unplugged(&claude, homes()) {
            Ok(()) => Some(false),
            Err(Stuck::Plugged(Bringer::Plugin)) => Some(true),
            Err(Stuck::PluginUnread(Bringer::Plugin, _)) => None,
            Err(why) => panic!("{named}: {why:?}"),
        };
        assert_eq!(said, brings, "{named}");
        if let Some(brings) = brings {
            assert_eq!(
                homes().unwrap().plugin_brings_hooks().ok(),
                Some(brings),
                "{named}"
            );
        }
    }
}

#[test]
fn hooks_the_plugin_no_longer_brings_are_not_taken_out() {
    let ours = ours();
    let text = format!("{{ \"hooks\": {{ \"SessionStart\": [ {{ \"hooks\": [ {ours} ] }} ] }} }}");
    let room = Room::with(SETTINGS, &text);
    let homes = || Some(agents::Homes::with(room.home.path(), &[]));
    let claude = client("claude-code");
    let ask = Mend {
        hooks_out: true,
        ..hooks()
    };
    let mend = || {
        mend_guarded(
            &claude,
            &room.here(),
            &room.at("claude-code"),
            &ask,
            homes(),
        )
    };

    let (_, failed) = mend();
    assert!(
        matches!(failed, Some(Stuck::Unplugged(Bringer::Plugin))),
        "{failed:?}"
    );
    assert_eq!(room.read(SETTINGS), text);

    let user = r#"{"plugins":{"tisty@mcp":[{"scope":"user"}]}}"#;
    room.put(".claude/plugins/installed_plugins.json", user.as_bytes());
    let (_, failed) = mend();
    assert!(failed.is_none(), "{failed:?}");
    assert!(!room.read(SETTINGS).contains("NoSuch"));
}

const ANTIGRAVITY_HOOKS: &str = ".gemini/config/hooks.json";
const CODEX_HOOKS: &str = ".codex/hooks.json";

fn hook_of(id: &str, room: &Room) -> Result<(), Stuck> {
    hook_at(&client(id), &room.here())
}

fn unhook_of(id: &str, room: &Room) -> Result<(), Stuck> {
    unhook_at(&client(id), &room.here())
}

#[test]
fn a_hooks_file_of_codex_or_antigravity_that_is_not_json_is_never_written() {
    for (id, rel) in [("codex", CODEX_HOOKS), ("antigravity", ANTIGRAVITY_HOOKS)] {
        for (named, text) in FILES_THAT_ARE_NOT_JSON {
            let room = Room::with(rel, text);

            assert!(hook_of(id, &room).is_err(), "{id} {named}");
            let _ = unhook_of(id, &room);

            assert_eq!(room.read(rel), text, "{id} {named}");
        }
    }
}

#[test]
fn what_the_person_put_under_antigravitys_hook_name_stays_whatever_shape_it_is_in() {
    for text in [
        r#"{ "tisty": "mine" }"#,
        r#"{ "tisty": [ { "mine": 1 } ] }"#,
        r#"{ "tisty": null }"#,
        r#"{ "tisty": { "Stop": "echo mine" } }"#,
        r#"{ "tisty": { "SessionStart": { "type": "command", "command": "mine" } } }"#,
    ] {
        let room = Room::with(ANTIGRAVITY_HOOKS, text);

        assert!(hook_of("antigravity", &room).is_err(), "{text}");
        assert_eq!(room.read(ANTIGRAVITY_HOOKS), text);
    }
}

#[test]
fn antigravitys_other_hooks_keep_their_comments_and_odd_shapes_when_tisty_comes_and_goes() {
    let text = "{\n  // mine, keep\n  \"my-linter\": { \"Stop\": [ \"x\", 3, null ] },\n  \"other\": [ 1, 2, ],\n}\n";
    let room = Room::with(ANTIGRAVITY_HOOKS, text);

    hook_of("antigravity", &room).unwrap();
    assert!(room.row("antigravity").hooks.unwrap().on);
    unhook_of("antigravity", &room).unwrap();

    let now = room.read(ANTIGRAVITY_HOOKS);
    for word in [
        "// mine, keep",
        "\"my-linter\"",
        "\"x\", 3, null",
        "[ 1, 2, ]",
    ] {
        assert!(now.contains(word), "{word}: {now}");
    }
    assert!(!now.contains("hook antigravity"), "{now}");
}

#[test]
fn a_hook_of_the_persons_stays_in_codex_whatever_shape_it_is_in() {
    for text in [
        r#"{ "hooks": { "Stop": "echo mine" } }"#,
        r#"{ "hooks": [ { "mine": 1 } ] }"#,
        r#"{ "hooks": "mine" }"#,
    ] {
        let room = Room::with(CODEX_HOOKS, text);

        assert!(hook_of("codex", &room).is_err(), "{text}");
        assert_eq!(room.read(CODEX_HOOKS), text);
    }
    let text = "{\n  \"hooks\": {\n    // mine\n    \"SessionStart\": [ \"mine.exe\", 3, null, { \"hooks\": \"mine\" } ]\n  }\n}\n";
    let room = Room::with(CODEX_HOOKS, text);

    hook_of("codex", &room).unwrap();
    unhook_of("codex", &room).unwrap();

    let now: serde_json::Value =
        serde_json::from_str(&strip_comments(&room.read(CODEX_HOOKS))).unwrap();
    assert_eq!(now["hooks"]["SessionStart"][0], "mine.exe");
    assert!(room.read(CODEX_HOOKS).contains("// mine"));
}

fn strip_comments(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_command_windows_the_person_wrote_beside_codexs_hook_is_never_taken_out() {
    let text = r#"{ "hooks": { "SessionStart": [ { "hooks": [ { "type": "command", "command": "/opt/tisty hook codex start", "commandWindows": "my-wrapper.cmd" } ] } ] } }"#;
    let room = Room::with(CODEX_HOOKS, text);

    let seen = room.row("codex").hooks.unwrap();
    assert!(seen.apart && !seen.on, "{seen:?}");
    assert!(
        hook_of("codex", &room).is_err(),
        "a second one would run beside it"
    );
    unhook_of("codex", &room).unwrap();

    assert_eq!(room.read(CODEX_HOOKS), text);
}

const QWEN: &str = ".qwen/settings.json";
const FACTORY_MCP: &str = ".factory/mcp.json";
const FACTORY_HOOKS: &str = ".factory/hooks.json";

fn hooks_text(kind: hooks::Kind, was: &str) -> String {
    hooks::with(kind, was, &place(Path::new("/h"), NEW)).unwrap()
}

#[test]
fn disconnecting_qwen_takes_its_hooks_out_of_the_same_file() {
    let was = "{
  \"theme\": \"dark\",
  \"mcpServers\": {
    \"tisty\": { \"command\": \"/New/tisty\", \"args\": [\"mcp\"] },
    \"sereno\": { \"command\": \"sereno\" }
  }
}
";
    let both = hooks_text(hooks::Kind::Qwen, was);
    let room = Room::with(QWEN, &both);
    assert!(hooks::hooked(hooks::Kind::Qwen, &room.read(QWEN)));

    room.unwire("qwen").unwrap();

    let now: serde_json::Value = serde_json::from_str(&room.read(QWEN)).unwrap();
    assert_eq!(now["theme"], "dark");
    assert!(now["mcpServers"].get("tisty").is_none());
    assert_eq!(now["mcpServers"]["sereno"]["command"], "sereno");
    assert!(!hooks::hooked(hooks::Kind::Qwen, &room.read(QWEN)));
    assert!(!room.read(QWEN).contains("hook qwen"));
}

#[test]
fn disconnecting_qwen_keeps_the_persons_own_hooks_in_the_same_file() {
    let was = "{
  \"mcpServers\": { \"tisty\": { \"command\": \"/New/tisty\", \"args\": [\"mcp\"] } },
  \"hooks\": { \"Stop\": [ { \"hooks\": [ { \"type\": \"command\", \"command\": \"say hi\" } ] } ] }
}
";
    let room = Room::with(QWEN, &hooks_text(hooks::Kind::Qwen, was));

    room.unwire("qwen").unwrap();

    let now: serde_json::Value = serde_json::from_str(&room.read(QWEN)).unwrap();
    assert_eq!(now["hooks"]["Stop"].as_array().unwrap().len(), 1);
    assert_eq!(now["hooks"]["Stop"][0]["hooks"][0]["command"], "say hi");
    assert!(
        now.get("mcpServers")
            .is_none_or(|it| it.get("tisty").is_none())
    );
}

#[test]
fn disconnecting_factory_takes_its_hooks_out_of_hooks_json_beside_mcp_json() {
    let mcp = "{
  \"mcpServers\": {
    \"tisty\": { \"type\": \"stdio\", \"command\": \"/New/tisty\", \"args\": [\"mcp\"] }
  }
}
";
    let person = "{ \"hooks\": [ { \"type\": \"command\", \"command\": \"say hi\" } ] }";
    let turn = hooks_text(
        hooks::Kind::Factory,
        &format!(
            "{{
  \"hooksDisabled\": true,
  \"Notification\": [ {person} ]
}}
"
        ),
    );
    let room = Room::with(FACTORY_MCP, mcp);
    room.put(FACTORY_HOOKS, turn.as_bytes());

    room.unwire("factory").unwrap();

    assert!(!room.read(FACTORY_MCP).contains("\"tisty\":"));
    let now: serde_json::Value = serde_json::from_str(&room.read(FACTORY_HOOKS)).unwrap();
    assert_eq!(now["hooksDisabled"], true);
    assert_eq!(now["Notification"].as_array().unwrap().len(), 1);
    assert!(now.get("Stop").is_none() && now.get("PreToolUse").is_none());
}

use std::collections::BTreeSet;

const GEMINI_SETTINGS: &str = ".gemini/settings.json";
const EXTENSION: &str = ".gemini/extensions/tisty";

fn extension_with_hooks(room: &Room) {
    room.put(
        &format!("{EXTENSION}/gemini-extension.json"),
        br#"{"name":"tisty"}"#,
    );
    room.put(&format!("{EXTENSION}/hooks/hooks.json"), b"{}");
}

#[test]
fn hooks_the_extension_no_longer_brings_are_not_taken_out() {
    let room = Room::with(GEMINI_SETTINGS, "{}");
    let homes = || Some(agents::Homes::with(room.home.path(), &[]));
    let gemini = client("gemini-cli");
    hook_at(&gemini, &place(room.home.path(), OLD)).unwrap();
    let written = room.read(GEMINI_SETTINGS);
    assert!(room.row("gemini-cli").hooks.unwrap().on);
    let ask = Mend {
        hooks_out: true,
        ..hooks()
    };
    let mend = || mend_guarded(&gemini, &room.here(), &room.at("gemini-cli"), &ask, homes());

    let (_, failed) = mend();
    assert!(
        matches!(failed, Some(Stuck::Unplugged(Bringer::Extension))),
        "{failed:?}"
    );
    assert_eq!(room.read(GEMINI_SETTINGS), written);

    extension_with_hooks(&room);
    let (_, failed) = mend();
    assert!(failed.is_none(), "{failed:?}");
    assert_ne!(room.read(GEMINI_SETTINGS), written);
    assert!(!room.row("gemini-cli").hooks.unwrap().on);
}

#[test]
fn geminis_hooks_the_extension_brings_are_taken_out_only_when_its_records_can_be_read() {
    let room = Room::with(GEMINI_SETTINGS, "{}");
    let homes = || Some(agents::Homes::with(room.home.path(), &[]));
    let gemini = client("gemini-cli");
    hook_at(&gemini, &place(room.home.path(), OLD)).unwrap();
    extension_with_hooks(&room);
    room.put(
        ".gemini/extensions/extension-enablement.json",
        b"{ not read",
    );
    let written = room.read(GEMINI_SETTINGS);
    let ask = Mend {
        hooks_out: true,
        ..hooks()
    };

    let (_, failed) = mend_guarded(&gemini, &room.here(), &room.at("gemini-cli"), &ask, homes());

    assert!(
        matches!(failed, Some(Stuck::PluginUnread(Bringer::Extension, _))),
        "{failed:?}"
    );
    assert_eq!(room.read(GEMINI_SETTINGS), written);
}

#[test]
fn hooking_gemini_is_refused_while_the_extension_brings_them_and_allowed_once_it_does_not() {
    let room = Room::with(GEMINI_SETTINGS, "{}");
    let homes = || Some(agents::Homes::with(room.home.path(), &[]));
    let gemini = client("gemini-cli");
    extension_with_hooks(&room);

    assert!(matches!(
        unplugged(&gemini, homes()),
        Err(Stuck::Plugged(Bringer::Extension))
    ));
    assert!(!room.row("gemini-cli").hooks.unwrap().on);

    room.put(
        ".gemini/extensions/extension-enablement.json",
        extension_off_for_home(&room).as_bytes(),
    );
    assert!(unplugged(&gemini, homes()).is_ok());
    hook_at(&gemini, &place(room.home.path(), OLD)).unwrap();
    assert!(room.row("gemini-cli").hooks.unwrap().on);
}

fn extension_off_for_home(_room: &Room) -> String {
    "{\"tisty\":{\"overrides\":[\"!/*\"]}}".to_string()
}

#[test]
fn only_claude_and_gemini_have_hooks_a_plugin_or_an_extension_may_bring() {
    assert!(brings("claude-code"));
    assert!(brings("gemini-cli"));
    for id in [
        "cursor",
        "codex",
        "copilot",
        "antigravity",
        "devin",
        "",
        "claude",
    ] {
        assert!(!brings(id), "{id:?}");
    }
    assert_eq!(bringer("claude-code"), Some(Bringer::Plugin));
    assert_eq!(bringer("gemini-cli"), Some(Bringer::Extension));
    assert_eq!(bringer("cursor"), None);
}

#[test]
fn the_clients_whose_hooks_are_brought_are_told_one_by_one() {
    let room = Room::with("x", "");
    let both = || BTreeSet::from(["claude-code", "gemini-cli"]);
    let homes = || agents::Homes::with(room.home.path(), &[]);
    assert!(hooks_brought(&homes(), &both()).is_empty());

    room.put(
        ".claude/plugins/installed_plugins.json",
        br#"{"plugins":{"tisty@mcp":[{"scope":"user"}]}}"#,
    );
    assert_eq!(
        hooks_brought(&homes(), &both()),
        BTreeSet::from(["claude-code"])
    );

    extension_with_hooks(&room);
    assert_eq!(
        hooks_brought(&homes(), &both()),
        BTreeSet::from(["claude-code", "gemini-cli"])
    );

    room.put(".claude/plugins/installed_plugins.json", b"{ not read");
    assert_eq!(
        hooks_brought(&homes(), &both()),
        BTreeSet::from(["gemini-cli"]),
        "a record that cannot be read counts as not bringing them"
    );

    room.put(".claude/plugins/installed_plugins.json", b"{}");
    room.put(
        ".gemini/extensions/extension-enablement.json",
        b"{ not read",
    );
    assert!(hooks_brought(&homes(), &both()).is_empty());

    room.put(
        ".gemini/extensions/extension-enablement.json",
        extension_off_for_home(&room).as_bytes(),
    );
    assert!(hooks_brought(&homes(), &both()).is_empty());
}

#[test]
fn the_homes_ask_the_gemini_folder_they_were_told_about_for_the_extension() {
    let room = Room::with("x", "");
    let elsewhere = tempfile::tempdir().unwrap();
    let homes = agents::Homes::with(room.home.path(), &[("GEMINI_CLI_HOME", elsewhere.path())]);
    extension_with_hooks(&room);
    assert_eq!(
        homes.extension_brings_hooks(),
        Ok(false),
        "not in the home folder's own .gemini"
    );

    let moved = elsewhere
        .path()
        .join(".gemini")
        .join("extensions")
        .join("tisty");
    std::fs::create_dir_all(moved.join("hooks")).unwrap();
    std::fs::write(moved.join("gemini-extension.json"), r#"{"name":"tisty"}"#).unwrap();
    std::fs::write(moved.join("hooks").join("hooks.json"), "{}").unwrap();
    assert_eq!(homes.extension_brings_hooks(), Ok(true));
}

#[test]
fn only_the_readable_bringers_are_read_for_the_hooks_they_bring() {
    let room = Room::with("x", "");
    let homes = || agents::Homes::with(room.home.path(), &[]);
    room.put(
        ".claude/plugins/installed_plugins.json",
        br#"{"plugins":{"tisty@mcp":[{"scope":"user"}]}}"#,
    );
    extension_with_hooks(&room);

    assert!(hooks_brought(&homes(), &BTreeSet::new()).is_empty());
    assert_eq!(
        hooks_brought(&homes(), &BTreeSet::from(["gemini-cli"])),
        BTreeSet::from(["gemini-cli"])
    );
    assert_eq!(
        hooks_brought(&homes(), &BTreeSet::from(["claude-code"])),
        BTreeSet::from(["claude-code"])
    );
}

#[test]
fn only_claude_code_is_connected_by_its_plugin_and_every_bringer_is_listed() {
    assert!(plugin_connects("claude-code"));
    assert!(!plugin_connects("gemini-cli"));
    assert!(!plugin_connects("cursor"));
    assert_eq!(
        bringers().collect::<Vec<_>>(),
        vec!["claude-code", "gemini-cli"]
    );
}

const COPILOT_HOOKS: &str = ".copilot/hooks/tisty.json";

#[test]
fn copilots_hooks_folder_goes_with_its_file_when_tisty_made_it() {
    let room = Room {
        home: tempfile::tempdir().unwrap(),
    };
    let folder = room.home.path().join(".copilot").join("hooks");
    std::fs::create_dir(room.home.path().join(".copilot")).unwrap();

    hook_of("copilot", &room).unwrap();
    assert!(room.bytes(COPILOT_HOOKS).is_some());
    unhook_of("copilot", &room).unwrap();

    assert!(room.bytes(COPILOT_HOOKS).is_none());
    assert!(!folder.exists());
    assert!(room.home.path().join(".copilot").is_dir());
}

#[test]
fn copilots_hooks_folder_stays_when_it_was_there_before() {
    let room = Room::with(".copilot/hooks/mine.json", "{}");
    let folder = room.home.path().join(".copilot").join("hooks");

    hook_of("copilot", &room).unwrap();
    unhook_of("copilot", &room).unwrap();

    assert!(room.bytes(COPILOT_HOOKS).is_none());
    assert_eq!(room.listed(".copilot/hooks"), ["mine.json"]);
    assert!(folder.is_dir());
}

#[test]
fn copilots_hooks_folder_stays_when_it_was_there_empty() {
    let room = Room {
        home: tempfile::tempdir().unwrap(),
    };
    std::fs::create_dir_all(room.home.path().join(".copilot").join("hooks")).unwrap();

    hook_of("copilot", &room).unwrap();
    unhook_of("copilot", &room).unwrap();

    assert!(room.listed(".copilot/hooks").is_empty());
}

#[test]
fn opencodes_plugins_folder_goes_with_its_plugin_when_tisty_made_it() {
    let room = Room::with(".config/opencode/opencode.json", "{}");
    let folder = room
        .home
        .path()
        .join(".config")
        .join("opencode")
        .join("plugins");

    hook_of("opencode", &room).unwrap();
    assert!(room.bytes(".config/opencode/plugins/tisty.js").is_some());
    unhook_of("opencode", &room).unwrap();

    assert!(!folder.exists());
    assert_eq!(room.listed(".config/opencode"), ["opencode.json"]);
}
