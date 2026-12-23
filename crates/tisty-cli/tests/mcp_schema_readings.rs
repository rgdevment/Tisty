use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::person;

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        let person = served.person();
        person.begins("algo mio");
        person.lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn call(&self, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .arg("mcp")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut asks = child.stdin.take().unwrap();
            let hello = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                            "clientInfo": { "name": "test", "version": "1" } } });
            let said = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": { "name": name, "arguments": args } });
            writeln!(asks, "{hello}").unwrap();
            writeln!(asks, "{said}").unwrap();
        }
        let out = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|one| one["id"] == 2)
            .unwrap()
    }

    fn said(&self, name: &str, args: Value) -> String {
        let told = self.call(name, args);
        assert!(told["result"]["isError"].as_bool() != Some(true), "{told}");
        told_of(&told)
    }

    fn refused(&self, name: &str, args: Value) -> String {
        let told = self.call(name, args);
        assert_eq!(
            told["result"]["isError"].as_bool(),
            Some(true),
            "{name} went through: {told}"
        );
        told_of(&told)
    }

    fn wrote(&self, body: &str) -> String {
        self.call("doc_create", json!({ "body": body, "anyway": true }))["result"]
            ["structuredContent"]["doc"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn body_of(&self, doc: &str) -> String {
        self.call("workspace_read", json!({ "doc": doc }))["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    fn task(&self, args: Value) -> (Value, String) {
        let made = self.call("task_create", args);
        assert!(made["result"]["isError"].as_bool() != Some(true), "{made}");
        let id = made["result"]["structuredContent"]["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{made}"))
            .to_string();
        (made, id)
    }
}

fn told_of(said: &Value) -> String {
    said["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn tool_list(served: &Served) -> Value {
    let root = served.home.path();
    let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
        .arg("mcp")
        .env("TISTY_DATA", root.join("data"))
        .env("TISTY_CONFIG", root.join("config"))
        .env("TISTY_CACHE", root.join("cache"))
        .env("TZ", "America/Santiago")
        .env("NO_COLOR", "1")
        .env("LANG", "en_US.UTF-8")
        .env_remove("LC_ALL")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut asks = child.stdin.take().unwrap();
        let hello = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                        "clientInfo": { "name": "test", "version": "1" } } });
        let list = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} });
        writeln!(asks, "{hello}").unwrap();
        writeln!(asks, "{list}").unwrap();
    }
    let out = child.wait_with_output().unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|one| one["id"] == 2)
        .unwrap()["result"]["tools"]
        .clone()
}

fn schema_of<'a>(tools: &'a Value, name: &str) -> &'a Value {
    tools
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == name)
        .unwrap_or_else(|| panic!("no tool {name}"))
}

#[test]
fn reading_a_task_with_notes_or_page_as_fields_reads_the_journal_and_the_document() {
    let served = Served::new();
    let (_, task) = served.task(json!({ "title": "Plan", "for": "agent" }));
    served.said(
        "task_note",
        json!({ "task": &task, "action": "add", "body": "una nota viva" }),
    );

    let notes = served.call(
        "workspace_read",
        json!({ "task": &task, "fields": ["notes"] }),
    );
    assert!(
        notes["result"]["isError"].as_bool() != Some(true),
        "{notes}"
    );
    let shown = notes["result"]["structuredContent"].to_string();
    assert!(shown.contains("una nota viva"), "{notes}");
    assert!(
        told_of(&notes).contains("`fields: \"notes\"` as \"journal\""),
        "{notes}"
    );

    let page = served.call(
        "workspace_read",
        json!({ "task": &task, "fields": ["page"] }),
    );
    assert!(page["result"]["isError"].as_bool() != Some(true), "{page}");
    assert!(
        told_of(&page).contains("`fields: \"page\"` as \"document\""),
        "{page}"
    );
    let direct = served.call(
        "workspace_read",
        json!({ "task": &task, "fields": ["document"] }),
    );
    // Both name the same keys; only the note and the print, which moves with each read, differ.
    let bare = |said: &Value| {
        let mut kept = said["result"]["structuredContent"].clone();
        let fields = kept.as_object_mut().unwrap();
        for key in ["read_as", "print", "said"] {
            fields.remove(key);
        }
        kept
    };
    assert_eq!(bare(&page), bare(&direct), "{page} vs {direct}");
}

#[test]
fn help_without_a_kind_is_the_rules_index_and_a_bogus_kind_is_still_refused() {
    let served = Served::new();

    let bare = served.said("workspace_help", json!({}));
    let rules = served.said("workspace_help", json!({ "kind": "rules" }));
    assert!(!bare.is_empty());
    assert_eq!(bare, rules);

    let why = served.refused("workspace_help", json!({ "kind": "bogus" }));
    assert!(why.contains("kind"), "{why}");
}

#[test]
fn a_list_for_add_row_is_refused_naming_the_columns_and_writes_nothing() {
    let served = Served::new();
    let doc = served.wrote("# Compras\n\n| Producto | Precio |\n| --- | --- |\n| Arroz | 1290 |\n");
    let before = served.call("workspace_read", json!({ "doc": &doc }));

    let why = served.refused(
        "doc_edit_table",
        json!({ "action": "add_row", "doc": &doc, "values": ["a", "b"] }),
    );

    assert!(why.contains("This table's columns are:"), "{why}");
    assert!(why.contains("Producto") && why.contains("Precio"), "{why}");
    assert!(why.contains("{\"Producto\": \"...\"}"), "{why}");
    let after = served.call("workspace_read", json!({ "doc": &doc }));
    assert_eq!(
        before["result"]["structuredContent"], after["result"]["structuredContent"],
        "nothing was written"
    );

    served.said(
        "doc_edit_table",
        json!({ "action": "add_row", "doc": &doc, "values": { "Producto": "Aceite", "Precio": "990" } }),
    );
    assert!(served.body_of(&doc).contains("Aceite"));
}

#[test]
fn the_tool_list_announces_part_steps_and_tags_and_asks_no_kind_for_help() {
    let served = Served::new();
    let tools = tool_list(&served);

    let create = schema_of(&tools, "task_create");
    let parts = &create["inputSchema"]["properties"]["parts"]["items"]["properties"];
    assert!(
        parts.get("steps").is_some() && parts.get("tags").is_some(),
        "{parts}"
    );

    let help = schema_of(&tools, "workspace_help");
    let required = help["inputSchema"]["required"].as_array();
    assert!(
        required.is_none_or(|one| !one.iter().any(|name| name == "kind")),
        "{help}"
    );
}
