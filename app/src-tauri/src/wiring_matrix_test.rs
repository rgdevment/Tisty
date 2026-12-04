use std::collections::BTreeSet;

use proptest::prelude::*;
use serde_json::{Value, json};

use super::*;
use user_hooks::Hook;

const COMMAND: &str = "/opt/tisty";
const ENDS: [&str; 2] = ["before-tisty", "before-tisty-last"];

struct Room {
    home: tempfile::TempDir,
}

impl Room {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join("bin")).unwrap();
        for name in ["claude", "gemini"] {
            std::fs::write(home.path().join("bin").join(name), b"").unwrap();
        }
        Room { home }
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
            bins: vec![self.home.path().join("bin")],
            command: COMMAND.to_string(),
            open: true,
            packaged: false,
            mount: String::new(),
            copilot: None,
        }
    }
}

fn client(id: &str) -> Client {
    catalog::all().into_iter().find(|it| it.id == id).unwrap()
}

fn put(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn bytes(at: &Path) -> Option<Vec<u8>> {
    std::fs::read(at).ok()
}

fn read(at: &Path) -> String {
    std::fs::read_to_string(at).unwrap()
}

fn copies(at: &Path) -> Vec<String> {
    let named = at.file_name().unwrap().to_string_lossy().into_owned();
    ENDS.iter()
        .map(|end| at.with_file_name(format!("{named}.{end}")))
        .filter(|one| one.exists())
        .map(|one| one.display().to_string())
        .collect()
}

fn blank(text: &Option<String>) -> bool {
    text.as_ref().is_none_or(|it| it.trim().is_empty())
}

fn expected(prior: &Option<String>) -> Option<Vec<u8>> {
    match blank(prior) {
        true => None,
        false => prior.as_ref().map(|it| it.as_bytes().to_vec()),
    }
}

fn short(found: Option<Vec<u8>>) -> String {
    found.map_or("absent".to_string(), |it| {
        format!("{:?}", String::from_utf8_lossy(&it))
    })
}

fn forms(key: &str) -> Vec<(&'static str, Option<String>)> {
    let some = |text: String| Some(text);
    vec![
        ("absent", None),
        ("0 bytes", some(String::new())),
        ("blank", some("  \r\n\t\n".to_string())),
        ("{}", some("{}".to_string())),
        ("one line", some("{\"a\":1,\"b\":[1,2]}".to_string())),
        ("empty key", some(format!("{{\n  \"{key}\": {{}}\n}}\n"))),
        (
            "empty key and others",
            some(format!(
                "{{\n  \"a\": 1,\n  \"{key}\": {{}},\n  \"z\": 2\n}}\n"
            )),
        ),
        (
            "other servers",
            some(format!(
                "{{\n  \"{key}\": {{\n    \"other\": {{ \"command\": \"x\" }}\n  }}\n}}\n"
            )),
        ),
        (
            "comments",
            some(
                "// top\n{\n  /* c */ \"a\": 1, // tail\n  \"b\": \"http://x//y\"\n}\n".to_string(),
            ),
        ),
        (
            "trailing comma",
            some("{\n  \"a\": [1, 2,],\n}\n".to_string()),
        ),
        ("bom", some("\u{feff}{\n  \"a\": 1\n}\n".to_string())),
        ("crlf", some("{\r\n  \"a\": 1\r\n}\r\n".to_string())),
        (
            "tabs",
            some("{\n\t\"a\": 1,\n\t\"b\": {\n\t\t\"c\": 2\n\t}\n}\n".to_string()),
        ),
        ("no final newline", some("{\n  \"a\": 1\n}".to_string())),
    ]
}

#[derive(Default)]
struct Report {
    bad: Vec<String>,
    skipped: Vec<String>,
}

impl Report {
    fn check(&mut self, what: &str, at: &Path, prior: &Option<String>) {
        let now = bytes(at);
        if now != expected(prior) {
            self.bad.push(format!(
                "{what}: expected {} got {}",
                short(expected(prior)),
                short(now)
            ));
        }
        let left = copies(at);
        if !left.is_empty() {
            self.bad.push(format!("{what}: copies left {left:?}"));
        }
    }

    fn done(self, name: &str) {
        eprintln!("{name}: skipped {:#?}", self.skipped);
        assert!(self.bad.is_empty(), "{name}:\n{}", self.bad.join("\n"));
    }
}

fn trip(client: &Client, form: (&str, &Option<String>), hooked: bool, report: &mut Report) {
    let (named, prior) = form;
    let what = format!(
        "{} {named}{}",
        client.id,
        if hooked { " +hooks" } else { "" }
    );
    let room = Room::new();
    let place = room.here();
    let Some(at) = client.file(&place) else {
        return;
    };
    if let Some(text) = prior {
        put(&at, text);
    }
    if let Err(why) = wire_at(client, &place, &at) {
        report.skipped.push(format!("{what}: wire {why:?}"));
        return;
    }
    let mut beside = None;
    if hooked {
        match Hooked::of(&client.id) {
            None => return,
            Some(kind) => match hook_at(client, &place) {
                Ok(()) => beside = kind.file(&place),
                Err(why) => {
                    report.skipped.push(format!("{what}: hook {why:?}"));
                    return;
                }
            },
        }
    }
    if let Err(why) = unwire_at(client, &place, &at) {
        report.bad.push(format!("{what}: unwire {why:?}"));
        return;
    }
    report.check(&what, &at, prior);
    if let Some(other) = beside.filter(|other| *other != at) {
        report.check(&format!("{what} (hooks file)"), &other, &None);
    }
}

fn json_clients() -> Vec<Client> {
    catalog::all()
        .into_iter()
        .filter(|it| {
            matches!(
                it.shape,
                Shape::Plain | Shape::Stdio | Shape::Copilot | Shape::Opencode
            )
        })
        .collect()
}

#[test]
fn every_json_client_gets_its_file_back_whatever_the_file_was() {
    let mut report = Report::default();
    for one in json_clients() {
        for (named, prior) in forms(&one.key) {
            trip(&one, (named, &prior), false, &mut report);
        }
    }
    report.done("connect and disconnect");
}

#[test]
fn every_json_client_with_hooks_gets_its_files_back_whatever_the_file_was() {
    let mut report = Report::default();
    for one in json_clients() {
        for (named, prior) in forms(&one.key) {
            trip(&one, (named, &prior), true, &mut report);
        }
    }
    report.done("connect, hook and disconnect");
}

const CODEX_FORMS: [(&str, Option<&str>); 6] = [
    ("absent", None),
    ("0 bytes", Some("")),
    ("a key", Some("model = \"x\"\n")),
    ("bom and crlf", Some("\u{feff}model = \"x\"\r\n")),
    (
        "other table",
        Some("[mcp_servers.other]\ncommand = \"x\"\n"),
    ),
    (
        "other table and key",
        Some("model = \"x\"\n\n[mcp_servers.other]\ncommand = \"x\"\nargs = [\"a\"]\n"),
    ),
];

#[test]
fn codex_gets_its_toml_back_whatever_it_was() {
    let codex = client("codex");
    let mut report = Report::default();
    for (named, prior) in CODEX_FORMS {
        let prior = prior.map(str::to_string);
        trip(&codex, (named, &prior), false, &mut report);
    }
    report.done("codex toml");
}

#[test]
fn codex_gets_its_toml_and_its_hooks_file_back() {
    let codex = client("codex");
    let mut report = Report::default();
    for (named, prior) in CODEX_FORMS {
        let prior = prior.map(str::to_string);
        trip(&codex, (named, &prior), true, &mut report);
    }
    report.done("codex toml and hooks");
}

#[test]
fn codex_hooks_file_comes_back_through_hook_and_unhook() {
    let mut report = Report::default();
    let forms = [
        ("absent", None),
        ("0 bytes", Some("")),
        ("{}", Some("{}")),
        ("a key", Some("{\n  \"a\": 1\n}\n")),
        ("crlf", Some("{\r\n  \"a\": 1\r\n}\r\n")),
        ("version", Some("{\n  \"version\": 1\n}\n")),
    ];
    for (named, prior) in forms {
        let prior = prior.map(str::to_string);
        let room = Room::new();
        let place = room.here();
        let codex = client("codex");
        let at = Hooked::of("codex").unwrap().file(&place).unwrap();
        if let Some(text) = &prior {
            put(&at, text);
        }
        if let Err(why) = hook_at(&codex, &place) {
            report.skipped.push(format!("codex hooks {named}: {why:?}"));
            continue;
        }
        unhook_at(&codex, &place).unwrap();
        report.check(&format!("codex hooks {named}"), &at, &prior);
    }
    report.done("codex hooks file");
}

#[test]
fn the_files_only_tisty_writes_are_removed_and_leave_no_copy() {
    for id in ["copilot", "opencode"] {
        let room = Room::new();
        let place = room.here();
        let one = client(id);
        let at = Hooked::of(id).unwrap().file(&place).unwrap();

        hook_at(&one, &place).unwrap();
        assert!(at.is_file(), "{id}");
        unhook_at(&one, &place).unwrap();

        assert_eq!(bytes(&at), None, "{id}");
        assert_eq!(copies(&at), Vec::<String>::new(), "{id}");
    }
}

fn styled(doc: &Value, style: u8, end: bool, crlf: bool) -> String {
    let mut out = match style {
        0 => doc.to_string(),
        1 => serde_json::to_string_pretty(doc).unwrap(),
        _ => {
            let mut buf = Vec::new();
            let indent: &[u8] = if style == 2 { b"\t" } else { b"    " };
            let format = serde_json::ser::PrettyFormatter::with_indent(indent);
            let mut ser = serde_json::Serializer::with_formatter(&mut buf, format);
            serde::Serialize::serialize(doc, &mut ser).unwrap();
            String::from_utf8(buf).unwrap()
        }
    };
    if end {
        out.push('\n');
    }
    match crlf {
        true => out.replace('\n', "\r\n"),
        false => out,
    }
}

fn leaf() -> impl Strategy<Value = Value> {
    prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i32>().prop_map(Value::from),
        "[ -~]{0,8}".prop_map(Value::from),
        "\\PC{0,4}".prop_map(Value::from),
    ]
}

fn value() -> impl Strategy<Value = Value> {
    leaf().prop_recursive(3, 24, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::from),
            prop::collection::btree_map("k_[a-z]{1,5}", inner, 0..4)
                .prop_map(|map| Value::Object(map.into_iter().collect())),
        ]
    })
}

fn document() -> impl Strategy<Value = Value> {
    prop::collection::btree_map("k_[a-z]{1,5}", value(), 0..5)
        .prop_map(|map| Value::Object(map.into_iter().collect()))
}

const PROPERTY_CLIENTS: [&str; 12] = [
    "claude-code",
    "claude-desktop",
    "cursor",
    "windsurf",
    "gemini-cli",
    "qwen",
    "kimi",
    "zed",
    "kiro",
    "junie",
    "warp",
    "opencode",
];

fn container() -> impl Strategy<Value = Option<Value>> {
    prop_oneof![
        Just(None),
        Just(Some(json!({}))),
        Just(Some(json!({ "other": { "command": "x" } }))),
    ]
}

fn mine() -> impl Strategy<Value = Option<Value>> {
    prop_oneof![
        Just(None),
        Just(Some(json!({}))),
        Just(Some(json!({ "Stop": [] }))),
        Just(Some(json!({
            "Stop": [{ "hooks": [{ "type": "command", "command": "/usr/bin/mine" }] }]
        }))),
    ]
}

fn round(id: &str, text: &str, hooked: bool) {
    let room = Room::new();
    let place = room.here();
    let one = client(id);
    let at = one.file(&place).unwrap();
    put(&at, text);
    let beside = Hooked::of(id)
        .filter(|kind| hooked && matches!(kind, Hooked::Json(_)))
        .and_then(|kind| kind.file(&place));
    if let Some(other) = beside.as_ref().filter(|other| **other != at) {
        put(other, text);
    }

    wire_at(&one, &place, &at).unwrap();
    if beside.is_some() {
        hook_at(&one, &place).unwrap();
    }
    unwire_at(&one, &place, &at).unwrap();

    let prior = Some(text.to_string());
    let what = format!("{id} hooked={hooked} {text:?}");
    assert_eq!(bytes(&at), expected(&prior), "{what}");
    assert_eq!(copies(&at), Vec::<String>::new(), "{what}");
    if let Some(other) = beside.filter(|other| *other != at) {
        assert_eq!(bytes(&other), expected(&prior), "{what} (hooks file)");
        assert_eq!(copies(&other), Vec::<String>::new(), "{what} (hooks file)");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn disconnecting_after_connecting_returns_any_object_byte_for_byte(
        doc in document(),
        style in 0u8..4,
        end in any::<bool>(),
        crlf in any::<bool>(),
    ) {
        let text = styled(&doc, style, end, crlf);
        for id in PROPERTY_CLIENTS {
            round(id, &text, false);
        }
    }

    #[test]
    fn disconnecting_returns_any_object_with_a_container_and_hooks_of_the_person_byte_for_byte(
        doc in document(),
        held in container(),
        hooks in mine(),
        style in 0u8..4,
        end in any::<bool>(),
        crlf in any::<bool>(),
        hooked in any::<bool>(),
    ) {
        for id in PROPERTY_CLIENTS {
            let mut doc = doc.clone();
            let map = doc.as_object_mut().unwrap();
            if let Some(held) = &held {
                map.insert(client(id).key, held.clone());
            }
            if let Some(hooks) = &hooks {
                map.insert("hooks".to_string(), hooks.clone());
            }
            round(id, &styled(&doc, style, end, crlf), hooked);
        }
    }
}

fn claude_run(moment: &str, seconds: u64) -> Value {
    json!({
        "type": "command", "command": COMMAND,
        "args": ["hook", "claude-code", moment], "timeout": seconds
    })
}

fn gemini_run(moment: &str, seconds: u64) -> Value {
    json!({
        "name": format!("tisty-{moment}"), "type": "command",
        "command": format!("'{COMMAND}' hook gemini-cli {moment}"), "timeout": seconds * 1000
    })
}

fn claude_old_hooks() -> Value {
    json!({
        "SessionStart": [{ "hooks": [claude_run("start", 15)] }],
        "PostToolUse": [
            { "matcher": "Edit|Write|MultiEdit|NotebookEdit", "hooks": [claude_run("tool", 5)] },
            {
                "matcher": "^(mcp__(tisty|plugin_tisty_tisty)__|MCP:)",
                "hooks": [claude_run("tool", 5)]
            },
        ],
        "Stop": [{ "hooks": [claude_run("stop", 5)] }],
    })
}

fn gemini_old_hooks() -> Value {
    json!({
        "SessionStart": [{ "matcher": "*", "hooks": [gemini_run("start", 15)] }],
        "AfterTool": [
            { "matcher": "^(write_file|replace)$", "hooks": [gemini_run("tool", 5)] },
            { "matcher": "^mcp_tisty_", "hooks": [gemini_run("tool", 5)] },
        ],
        "AfterAgent": [{ "hooks": [gemini_run("stop", 5)] }],
    })
}

#[test]
fn a_refresh_does_not_move_the_hooks_key() {
    for (id, hooks) in [
        ("claude-code", claude_old_hooks()),
        ("gemini-cli", gemini_old_hooks()),
    ] {
        let room = Room::new();
        let place = Place {
            distro: Some("matrix".to_string()),
            ..room.here()
        };
        let one = client(id);
        let at = Hooked::of(id).unwrap().file(&place).unwrap();
        let was = format!(
            "{{\n  \"model\": \"opus\",\n  \"hooks\": {hooks},\n  \"theme\": \"dark\"\n}}\n"
        );
        put(&at, &was);
        let readable: BTreeSet<&str> = bringers().collect();

        assert!(refreshed_at(&one, &place, &readable), "{id}");

        let now = read(&at);
        assert_ne!(now, was, "{id}");
        let (model, key, theme) = (
            now.find("\"model\""),
            now.find("\"hooks\""),
            now.find("\"theme\""),
        );
        assert!(model < key && key < theme, "{id}: {now}");
    }
}

const GUARD: Hook = Hook {
    name: "guard.sh",
    event: tisty_core::agents::Event::BeforeTool,
    tools: tisty_core::agents::Tools::Shell,
    timeout: 5,
    wsl: None,
};

#[test]
fn a_hook_of_the_person_keeps_the_copies_and_the_key_until_it_goes_too() {
    let was = "{\n  \"model\": \"opus\"\n}\n";
    let room = Room::new();
    let place = room.here();
    let one = client("claude-code");
    let at = Hooked::of("claude-code").unwrap().file(&place).unwrap();
    put(&at, was);
    let ids = vec!["claude-code".to_string()];

    hook_at(&one, &place).unwrap();
    let done = user_hooks::register(&place, &GUARD, &ids).unwrap();
    assert_eq!(done[0].stuck, None, "{done:?}");
    unhook_at(&one, &place).unwrap();

    let now = read(&at);
    assert!(
        now.contains("\"hooks\"") && now.contains("guard.sh"),
        "{now}"
    );
    assert!(!now.contains("hook claude-code"), "{now}");
    assert!(
        copies(&at).iter().any(|it| it.ends_with(".before-tisty")),
        "{:?}",
        copies(&at)
    );

    user_hooks::unregister(&place, GUARD.name, &ids).unwrap();

    assert_eq!(bytes(&at), Some(was.as_bytes().to_vec()));
    assert_eq!(copies(&at), Vec::<String>::new());
}

#[test]
fn geminis_copies_stay_while_the_connection_is_there_and_go_with_it() {
    let was = "{\n  \"theme\": \"dark\"\n}\n";
    let room = Room::new();
    let place = room.here();
    let one = client("gemini-cli");
    let at = one.file(&place).unwrap();
    assert_eq!(
        Some(at.clone()),
        Hooked::of("gemini-cli").unwrap().file(&place)
    );
    put(&at, was);

    wire_at(&one, &place, &at).unwrap();
    hook_at(&one, &place).unwrap();
    unhook_at(&one, &place).unwrap();

    let now = read(&at);
    assert!(one.holds(&now) && !now.contains("hook gemini-cli"), "{now}");
    assert!(
        copies(&at).iter().any(|it| it.ends_with(".before-tisty")),
        "{:?}",
        copies(&at)
    );

    unwire_at(&one, &place, &at).unwrap();

    assert_eq!(bytes(&at), Some(was.as_bytes().to_vec()));
    assert_eq!(copies(&at), Vec::<String>::new());
}

const EMPTY_HOOKS: [(&str, &str); 4] = [
    ("only the key", "{\n  \"hooks\": {}\n}\n"),
    (
        "key between others",
        "{\n  \"a\": 1,\n  \"hooks\": {},\n  \"z\": 2\n}\n",
    ),
    (
        "both keys empty",
        "{\n  \"mcpServers\": {},\n  \"hooks\": {}\n}\n",
    ),
    ("one line", "{\"theme\":\"dark\",\"hooks\":{}}"),
];

#[test]
fn an_empty_hooks_key_in_the_file_gemini_and_qwen_share_stays_after_connecting_and_hooking() {
    for id in ["gemini-cli", "qwen"] {
        for (named, was) in EMPTY_HOOKS {
            let room = Room::new();
            let place = room.here();
            let one = client(id);
            let at = one.file(&place).unwrap();
            assert_eq!(
                Some(at.clone()),
                Hooked::of(id).unwrap().file(&place),
                "{id}"
            );
            put(&at, was);

            wire_at(&one, &place, &at).unwrap();
            hook_at(&one, &place).unwrap();
            let hooked = read(&at);
            assert!(hooked.contains(COMMAND), "{id} {named}: {hooked}");
            unwire_at(&one, &place, &at).unwrap();

            assert_eq!(bytes(&at), Some(was.as_bytes().to_vec()), "{id} {named}");
            assert_eq!(copies(&at), Vec::<String>::new(), "{id} {named}");
        }
    }
}

#[test]
fn an_empty_hooks_key_stays_after_hooking_and_unhooking_by_themselves() {
    for id in ["gemini-cli", "qwen", "claude-code"] {
        for (named, was) in EMPTY_HOOKS {
            let room = Room::new();
            let place = room.here();
            let one = client(id);
            let at = Hooked::of(id).unwrap().file(&place).unwrap();
            put(&at, was);

            hook_at(&one, &place).unwrap();
            unhook_at(&one, &place).unwrap();

            assert_eq!(bytes(&at), Some(was.as_bytes().to_vec()), "{id} {named}");
            assert_eq!(copies(&at), Vec::<String>::new(), "{id} {named}");
        }
    }
}

const VIBE_FORMS: [(&str, Option<&str>); 6] = [
    ("absent", None),
    ("0 bytes", Some("")),
    ("a key", Some("active_model = \"x\"\n")),
    ("bom and crlf", Some("\u{feff}active_model = \"x\"\r\n")),
    (
        "other server",
        Some("[[mcp_servers]]\nname = \"o\"\ncommand = \"o\"\n"),
    ),
    (
        "key and other server",
        Some(
            "active_model = \"x\"\n\n[[mcp_servers]]\nname = \"o\"\ncommand = \"o\"\nargs = [\"a\"]\n",
        ),
    ),
];

const PATCH_FORMS: [(&str, Option<&str>); 6] = [
    ("absent", None),
    ("0 bytes", Some("")),
    ("a comment", Some("# the patch layer\n")),
    ("empty sequence", Some("# the patch layer\n[]\n")),
    ("bom", Some("\u{feff}# the patch layer\n[]\n")),
    ("crlf", Some("# the patch layer\r\n[]\r\n")),
];

#[test]
fn mistral_vibes_toml_array_comes_back_whatever_it_was() {
    let vibe = client("vibe");
    assert_eq!(vibe.shape, Shape::TomlArray);
    let mut report = Report::default();
    for (named, prior) in VIBE_FORMS {
        let prior = prior.map(str::to_string);
        trip(&vibe, (named, &prior), false, &mut report);
    }
    report.done("vibe toml array");
}

#[test]
fn deepseeks_patch_layer_comes_back_whatever_it_was() {
    let dsh = client("deepseek-harness");
    assert_eq!(dsh.shape, Shape::Patch);
    let mut report = Report::default();
    for (named, prior) in PATCH_FORMS {
        let prior = prior.map(str::to_string);
        trip(&dsh, (named, &prior), false, &mut report);
    }
    report.done("deepseek patch");
}
