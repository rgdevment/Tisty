use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

struct Served {
    home: TempDir,
    claude: ulid::Ulid,
}

impl Served {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let person = person::Person::at(home.path());
        person.begins("algo mio");
        person.lets_the_agent_in();
        let (_, claude) = person.keeps_agents();
        Self { home, claude }
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn call(&self, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let asked = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args } })
            .to_string();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{asked}").unwrap();
        let out = child.wait_with_output().unwrap();
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap()
    }

    fn docs_on_disk(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.home.path().join("data").join("docs"))
            .map(|all| {
                all.map(|one| one.unwrap().file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    fn untouched_by<T>(&self, what: impl FnOnce() -> T) -> T {
        let state = self.person().state();
        let docs: Vec<_> = state.docs.keys().copied().collect();
        let folders: Vec<_> = state.folders.keys().copied().collect();
        let on_disk = self.docs_on_disk();
        let out = what();
        let after = self.person().state();
        assert_eq!(after.docs.keys().copied().collect::<Vec<_>>(), docs);
        assert_eq!(after.folders.keys().copied().collect::<Vec<_>>(), folders);
        assert_eq!(self.docs_on_disk(), on_disk);
        out
    }

    fn proposes(&self, body: &str, agent: Value) -> Value {
        self.call("doc_create", json!({ "body": body, "agent": agent }))
    }

    fn drafts(&self) -> usize {
        self.person().state().drafts.len()
    }
}

fn text_of(said: &Value) -> &str {
    said["result"]["content"][0]["text"].as_str().unwrap()
}

fn answer(said: &Value) -> &Value {
    assert_ne!(said["result"]["isError"], true, "{said}");
    &said["result"]["structuredContent"]
}

fn refused<'a>(said: &'a Value) -> &'a str {
    assert_eq!(said["result"]["isError"], true, "{said}");
    text_of(said)
}

fn rule(name: &str) -> Value {
    json!({ "kind": "rule", "name": name, "for": "here", "assistant": "claude" })
}

const SCRIPT: &str = "#!/bin/sh\necho checked\n";

fn hook_agent() -> Value {
    json!({
        "kind": "hook", "name": "guard.sh", "for": "here",
        "hook": { "event": "before-tool", "tools": "shell", "timeout": 30, "agents": ["claude"] },
    })
}

#[test]
fn a_proposed_rule_skill_hook_and_memory_each_leave_one_draft_and_no_document_folder_or_file() {
    let served = Served::new();
    let proposals = [
        ("# Style\nSmall functions.\n", rule("style")),
        (
            "---\nname: deploy\n---\nDeploy it.\n",
            json!({ "kind": "skill", "name": "deploy", "for": "global", "assistant": "global",
                    "files": [{ "path": "scripts/run.sh", "content": "echo hi\n" }] }),
        ),
        (SCRIPT, hook_agent()),
        (
            "Node 22 builds it.\n",
            json!({ "kind": "memory", "name": "tisty-memory", "for": "here", "assistant": "gemini" }),
        ),
    ];
    for (n, (body, agent)) in proposals.into_iter().enumerate() {
        let said = served.untouched_by(|| served.proposes(body, agent.clone()));
        let told = answer(&said);
        assert!(told["draft"].as_str().is_some(), "{said}");
        assert_eq!(told["waits"], true);
        assert_eq!(told["approved"], false);
        assert_eq!(served.drafts(), n + 1);
    }
    let skill = served
        .person()
        .state()
        .drafts
        .values()
        .find(|one| one.made.kind == "skill")
        .unwrap()
        .clone();
    let paths: Vec<_> = skill
        .made
        .files
        .iter()
        .map(|one| one.path.as_str())
        .collect();
    assert_eq!(paths, ["SKILL.md", "scripts/run.sh"]);
}

#[test]
fn proposing_the_same_kind_and_name_again_replaces_the_waiting_draft_and_the_identical_one_leaves_it()
 {
    let served = Served::new();
    let first = answer(&served.proposes("# Style\nOne.\n", rule("style"))).clone();
    assert_eq!(served.drafts(), 1);

    let same = answer(&served.proposes("# Style\nOne.\n", rule("style"))).clone();
    assert_eq!(served.drafts(), 1);
    assert_eq!(same["draft"], first["draft"]);
    assert_eq!(same["print"], first["print"]);

    let changed = answer(&served.proposes("# Style\nTwo.\n", rule("style"))).clone();
    assert_eq!(served.drafts(), 1);
    assert_ne!(changed["print"], first["print"]);
    let state = served.person().state();
    let kept = state.drafts.values().next().unwrap();
    assert_eq!(kept.print, changed["print"].as_str().unwrap());
    assert_eq!(kept.made.files[0].text, "# Style\nTwo.\n");
}

#[test]
fn a_name_an_agents_document_already_holds_is_refused_with_a_way_on_and_nothing_is_drafted() {
    let served = Served::new();
    let me = served.person().device();
    let held = format!(
        "---\nagent: [claude/rule/rules/style.md, on-{me}]\ntitle: claude · style\n---\n# Style\nBe nice.\n"
    );
    served.person().writes_doc_in(&held, served.claude);
    let said = served.untouched_by(|| served.proposes("# Style\nOther.\n", rule("style")));
    let text = refused(&said);
    assert!(text.contains("doc_edit"), "{text}");
    assert_eq!(served.drafts(), 0);
}

#[test]
fn a_seventeenth_waiting_draft_is_refused_and_replacing_one_still_works() {
    let served = Served::new();
    for n in 0..16 {
        answer(&served.proposes("# Rule\nText.\n", rule(&format!("rule-{n}"))));
    }
    assert_eq!(served.drafts(), 16);
    let said = served.proposes("# Rule\nText.\n", rule("rule-16"));
    let text = refused(&said);
    assert!(text.contains("16"), "{text}");
    assert_eq!(served.drafts(), 16);
    answer(&served.proposes("# Rule\nChanged.\n", rule("rule-3")));
    assert_eq!(served.drafts(), 16);
}

#[test]
fn keys_that_place_the_file_somewhere_are_refused_and_nothing_is_drafted() {
    let served = Served::new();
    let with_agent = |key: &str, value: Value| {
        let mut agent = rule("style");
        agent[key] = value;
        agent
    };
    let outer = served.call(
        "doc_create",
        json!({ "body": "# Style\n", "agent": rule("style"), "folder": served.claude.to_string() }),
    );
    refused(&outer);
    let page = served.call(
        "doc_create",
        json!({ "body": "# Style\n", "agent": rule("style"), "page_of": "x" }),
    );
    refused(&page);
    let level = served.proposes("# Style\n", with_agent("level", json!("global")));
    refused(&level);
    assert_eq!(served.drafts(), 0);
}

#[test]
fn a_body_with_an_agent_line_in_a_plain_create_is_still_refused() {
    let served = Served::new();
    let said = served.untouched_by(|| {
        served.call(
            "doc_create",
            json!({ "body": "---\nagent: claude/rule/CLAUDE.md\n---\n# Claude\n" }),
        )
    });
    assert!(refused(&said).contains("`agent:` line"));
    assert_eq!(served.drafts(), 0);
}

#[test]
fn a_draft_that_breaks_a_limit_is_refused_and_nothing_waits() {
    let served = Served::new();
    let cases = [
        served.proposes("# x\n", rule("tisty-mine")),
        served.proposes(
            "# x\n",
            json!({ "kind": "rule", "name": "style", "for": "global", "assistant": "claude" }),
        ),
        served.proposes(
            "# x\n",
            json!({ "kind": "rule", "name": "style", "for": "here", "assistant": "codex" }),
        ),
        served.proposes("echo \u{202E}x", hook_agent()),
        served.proposes(
            "token ghp_1234567890abcdefghijklmnopqrstuvwx\n",
            rule("style"),
        ),
    ];
    for said in &cases {
        refused(said);
    }
    assert_eq!(served.drafts(), 0);
}

#[test]
fn reading_a_draft_by_its_id_says_it_is_not_approved_and_gives_every_file() {
    let served = Served::new();
    let told = answer(&served.proposes(
        "---\nname: deploy\n---\nDeploy it.\n",
        json!({ "kind": "skill", "name": "deploy", "for": "here", "assistant": "claude",
                "files": [{ "path": "notes.md", "content": "Notes.\n" }] }),
    ))
    .clone();
    let id = told["draft"].as_str().unwrap();
    let read = served.call("workspace_read", json!({ "doc": id }));
    let shown = answer(&read);
    assert_eq!(shown["approved"], false);
    assert!(
        shown["read_as"].as_str().unwrap().contains("data"),
        "{shown}"
    );
    assert_eq!(shown["print"], told["print"]);
    let files = shown["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(files[0]["path"], "SKILL.md");
    assert_eq!(files[1]["text"], "Notes.\n");
}
