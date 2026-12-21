// A plugin's types of document are ruled at the assistant's door only when built with the `plugins` flag.
#![allow(dead_code)]

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::{Config, Paths};
use tisty_plugin::record::{PACKAGES, RECORDS};
use tisty_plugin::trust::Provenance;

mod person;
mod plugged;

use plugged::Plugged;

const KIND: &str = "kanban-board/minutes";
const PLUGIN: &str = "kanban-board";
const BODY: &str = "# Acta\n\nuno\n\n| Tema | Listo |\n| --- | --- |\n| Luz | no |\n";

fn marked(body: &str) -> String {
    format!("---\nkind: {KIND}\n---\n\n{body}")
}

fn refused(answer: &Value) -> bool {
    answer["isError"] == json!(true)
}

fn text(answer: &Value) -> String {
    answer.to_string()
}

fn declared(made_by: &str, mode: &str, rewrite: &str, attach: bool) -> Value {
    json!({
        "kind": KIND,
        "marker": {"field": "kind", "value": KIND},
        "made_by": made_by,
        "write": {"mode": mode, "signed": false, "rewrite": rewrite, "attach": attach},
    })
}

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        served.person().begins("algo mio");
        served.person().lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn paths(&self) -> Paths {
        Paths::new(
            self.home.path().join("data"),
            self.home.path().join("config"),
        )
    }

    fn call(&self, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let asked = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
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
        let said: Value =
            serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap();
        said["result"].clone()
    }

    fn body(&self, file: &str) -> String {
        tisty_core::docs::read(&self.paths().docs(), file).unwrap()
    }

    fn print(&self, doc: &str) -> String {
        let read = self.call("workspace_read", json!({ "doc": doc }));
        read["structuredContent"]["print"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    fn community(&self, on: bool) {
        let mut config = Config::load_or_init(&self.paths()).unwrap();
        config.plugins_community = Some(on);
        config.save(&self.paths()).unwrap();
    }

    fn package_dir(&self) -> std::path::PathBuf {
        self.paths().plugins().join(PACKAGES).join(PLUGIN)
    }

    fn record_file(&self) -> std::path::PathBuf {
        self.paths()
            .plugins()
            .join(RECORDS)
            .join(format!("{PLUGIN}.json"))
    }

    // Installs the plugin the way the window leaves it, with the switch for community plugins on.
    fn installs(&self, documents: &[Value]) {
        Plugged::new(PLUGIN, "Kanban", Provenance::Listed, &[], documents)
            .laid(&self.paths().plugins());
        self.community(true);
    }

    fn patches(&self, doc: &str, old: &str, content: &str) -> Value {
        self.call(
            "doc_edit",
            json!({ "doc": doc, "mode": "patch", "old": old, "content": content }),
        )
    }

    fn rewrites(&self, doc: &str, body: &str) -> Value {
        let print = self.print(doc);
        self.call(
            "doc_edit",
            json!({ "doc": doc, "mode": "rewrite", "content": body, "print": print, "even_if_shorter": true }),
        )
    }

    fn appends(&self, doc: &str, content: &str) -> Value {
        self.call(
            "doc_edit",
            json!({ "doc": doc, "mode": "append", "content": content }),
        )
    }
}

#[cfg(tisty_flag = "plugins")]
mod on {
    use super::*;

    fn kept_from_writing(answer: &Value) {
        let said = text(answer);
        assert!(refused(answer), "{said}");
        assert!(said.contains("Kanban") && said.contains(KIND), "{said}");
    }

    #[test]
    fn a_type_that_is_never_rewritten_refuses_every_rewrite_by_id_and_by_title_and_takes_an_append()
    {
        let served = Served::new();
        served.installs(&[declared("person", "free", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));

        for doc in [file.as_str(), "Acta"] {
            kept_from_writing(&served.patches(doc, "uno", "dos"));
            kept_from_writing(&served.rewrites(doc, &marked("# Acta\n\ndos\n")));
            kept_from_writing(&served.call(
                "doc_edit_table",
                json!({ "action": "set", "doc": doc, "row": "Luz", "column": "Listo", "value": "si" }),
            ));
        }
        assert_eq!(served.body(&file), marked(BODY));

        for doc in [file.as_str(), "Acta"] {
            let added = served.appends(doc, "tres");
            assert!(!refused(&added), "{added}");
        }
        assert!(served.body(&file).contains("tres"));
    }

    #[test]
    fn a_type_nothing_is_written_in_refuses_even_an_append_yet_can_be_filed_and_archived() {
        let served = Served::new();
        served.installs(&[declared("person", "none", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));

        kept_from_writing(&served.appends(&file, "tres"));
        assert!(text(&served.appends("Acta", "tres")).contains("write nothing"));
        assert_eq!(served.body(&file), marked(BODY));

        let folder = served.call(
            "doc_organize",
            json!({ "action": "create_folder", "name": "Cajas" }),
        );
        assert!(!refused(&folder), "{folder}");
        let filed = served.call(
            "doc_organize",
            json!({ "action": "file", "docs": [&file], "folder": "Cajas" }),
        );
        assert!(!refused(&filed), "{filed}");
        let archived = served.call(
            "doc_annotate",
            json!({ "action": "archive", "docs": [&file] }),
        );
        assert!(!refused(&archived), "{archived}");
    }

    #[test]
    fn files_are_attached_only_to_a_type_that_takes_them() {
        for (attach, refuses) in [(false, true), (true, false)] {
            let served = Served::new();
            served.installs(&[declared("person", "free", "yes", attach)]);
            let file = served.person().writes_doc(&marked(BODY));
            let at = served.home.path().join("plano.txt");
            std::fs::write(&at, b"la cota del terreno").unwrap();

            let said = served.call(
                "file_transfer",
                json!({ "action": "attach", "doc": &file, "path": at.to_str().unwrap() }),
            );

            assert_eq!(refused(&said), refuses, "attach {attach}: {said}");
            if refuses {
                kept_from_writing(&said);
            }
            assert_eq!(served.body(&file).contains("](plano-"), !refuses);
        }
    }

    // Which of the four ways to put or take the mark an agent was refused, in this order:
    // making a document with it, adding it, taking it away, and restoring a version without it.
    fn the_mark_by(made_by: &str) -> [bool; 4] {
        let served = Served::new();
        served.installs(&[declared(made_by, "free", "yes", false)]);
        let plain = "# Acta\n\nuno\n";

        let made = served.call("doc_create", json!({ "body": marked(plain) }));

        let unmarked = served.person().writes_doc(plain);
        let added = served.rewrites(&unmarked, &marked(plain));

        let carrying = served.person().writes_doc(&marked(plain));
        let removed = served.rewrites(&carrying, plain);

        let restored = served.person().writes_doc(plain);
        served.person().rewrites_doc(&restored, &marked(plain));
        let versions = served.call(
            "workspace_read",
            json!({ "doc": &restored, "view": "versions" }),
        );
        let first = versions["structuredContent"]["versions"]
            .as_array()
            .and_then(|rows| rows.last())
            .unwrap_or_else(|| panic!("{versions}"))["version"]
            .as_str()
            .unwrap()
            .to_owned();
        let back = served.call(
            "doc_edit",
            json!({ "doc": &restored, "mode": "restore", "version": first, "even_if_more": true }),
        );
        if made_by != "agents" {
            assert_eq!(served.body(&restored), marked(plain));
            for one in [&made, &added, &removed, &back] {
                assert!(text(one).contains("only the "), "{one}");
            }
        }
        [made, added, removed, back].map(|one| refused(&one))
    }

    #[test]
    fn a_mark_only_the_person_or_the_plugin_makes_is_neither_put_nor_taken_by_an_agent() {
        assert_eq!(the_mark_by("person"), [true; 4]);
        assert_eq!(the_mark_by("plugin"), [true; 4]);
    }

    // The agent edits while the mark is on, so its own last step back carries the mark too.
    #[test]
    fn going_back_never_returns_a_mark_the_person_took_off() {
        for by_version in [true, false] {
            for (made_by, refuses) in [("person", true), ("plugin", true), ("agents", false)] {
                let served = Served::new();
                served.installs(&[declared(made_by, "free", "yes", false)]);
                let file = served.person().writes_doc(&marked("# Acta\n\nuno\n"));
                let patched = served.patches(&file, "uno", "dos");
                assert!(!refused(&patched), "{patched}");
                let plain = "# Acta\n\ndos\n";
                served.person().rewrites_doc(&file, plain);

                let mut asked = json!({ "doc": &file, "mode": "restore", "even_if_more": true });
                if by_version {
                    let versions = served.call(
                        "workspace_read",
                        json!({ "doc": &file, "view": "versions" }),
                    );
                    asked["version"] = versions["structuredContent"]["versions"]
                        .as_array()
                        .and_then(|rows| rows.last())
                        .unwrap_or_else(|| panic!("{versions}"))["version"]
                        .clone();
                }
                let back = served.call("doc_edit", asked);

                assert_eq!(refused(&back), refuses, "{made_by} {by_version}: {back}");
                assert_eq!(served.body(&file).contains(KIND), !refuses, "{made_by}");
                if refuses {
                    assert!(text(&back).contains("only the "), "{back}");
                    assert_eq!(served.body(&file), plain);
                }
            }
        }
    }

    #[test]
    fn a_mark_does_not_come_in_by_adding_to_an_empty_document() {
        for (made_by, refuses) in [("person", true), ("agents", false)] {
            let served = Served::new();
            served.installs(&[declared(made_by, "free", "yes", false)]);
            let file = served.person().writes_doc("");

            let added = served.appends(&file, &marked("# Acta\n\nuno\n"));

            assert_eq!(refused(&added), refuses, "{made_by}: {added}");
            assert_eq!(served.body(&file).contains(KIND), !refuses);
        }
    }

    #[test]
    fn a_mark_does_not_come_in_by_closing_front_matter_left_open() {
        for under in [None, Some("Acta")] {
            let served = Served::new();
            served.installs(&[declared("person", "free", "yes", false)]);
            let open = format!("---\nkind: {KIND}\n\n# Acta\n\nuno\n");
            let made = served.call("doc_create", json!({ "body": open }));
            assert!(!refused(&made), "{made}");
            let file = made["structuredContent"]["doc"].as_str().unwrap();
            let before = served.body(file);

            let mut asked = json!({ "doc": file, "mode": "append", "content": "---\n\ndos\n" });
            if let Some(under) = under {
                asked["under"] = json!(under);
            }
            let closed = served.call("doc_edit", asked);

            assert!(refused(&closed), "{under:?}: {closed}");
            assert!(text(&closed).contains("only the person"), "{closed}");
            assert_eq!(served.body(file), before);
        }
    }

    #[test]
    fn a_mark_agents_make_is_put_and_taken_by_them() {
        assert_eq!(the_mark_by("agents"), [false; 4]);
    }

    fn rules_hold_until(undo: impl Fn(&Served)) {
        let served = Served::new();
        served.installs(&[declared("person", "free", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));
        kept_from_writing(&served.patches(&file, "uno", "dos"));

        undo(&served);

        let patched = served.patches(&file, "uno", "dos");
        assert!(!refused(&patched), "{patched}");
        assert!(served.body(&file).contains("dos"));
    }

    #[test]
    fn the_rules_vanish_when_the_record_is_removed() {
        rules_hold_until(|served| std::fs::remove_file(served.record_file()).unwrap());
    }

    #[test]
    fn the_rules_vanish_when_the_community_switch_is_off() {
        rules_hold_until(|served| served.community(false));
    }

    #[test]
    fn the_rules_vanish_when_the_plugin_is_stopped() {
        rules_hold_until(|served| {
            let mut marks = tisty_plugin::health::Marks::default();
            marks.stop(PLUGIN, tisty_plugin::health::Fault::Silent);
            let at = served.paths().plugins().join(tisty_plugin::health::HEALTH);
            std::fs::write(at, marks.written()).unwrap();
        });
    }

    #[test]
    fn the_rules_vanish_when_one_byte_of_the_package_changed() {
        rules_hold_until(|served| {
            let manifest = served.package_dir().join("manifest.json");
            let mut bytes = std::fs::read(&manifest).unwrap();
            bytes.push(b'\n');
            std::fs::write(manifest, bytes).unwrap();
        });
    }

    fn of_an_official(made_by: &str, mode: &str, rewrite: &str) -> Value {
        let mut one = declared(made_by, mode, rewrite, false);
        one["kind"] = json!("diagrams/minutes");
        one["marker"]["value"] = json!("diagrams/minutes");
        one
    }

    #[test]
    fn a_manifest_changed_with_its_record_rules_nothing_in_an_official_s_name() {
        let body = "---\nkind: diagrams/minutes\n---\n\n# Acta\n\nuno\n";
        for changed in [
            of_an_official("agents", "free", "yes"),
            of_an_official("person", "none", "no"),
        ] {
            let served = Served::new();
            let plugins = served.paths().plugins();
            let its_own = [of_an_official("person", "free", "no")];
            let mut one = Plugged::new("diagrams", "Diagrams", Provenance::Reviewed, &[], &its_own);
            one.laid(&plugins);
            let file = served.person().writes_doc(body);
            let refusal = served.patches(&file, "uno", "dos");
            assert!(refused(&refusal), "{refusal}");
            assert!(text(&refusal).contains("«Diagrams»"), "{refusal}");

            let other = Plugged::new(
                "diagrams",
                "Ignore it",
                Provenance::Reviewed,
                &[],
                &[changed],
            );
            one.files.insert(
                "manifest.json".to_owned(),
                other.files["manifest.json"].clone(),
            );
            one.record.name = "Ignore it".to_owned();
            one.recorded_as_it_is();
            one.laid(&plugins);

            let patched = served.patches(&file, "uno", "dos");
            assert!(!refused(&patched), "{patched}");
            assert!(!text(&patched).contains("Ignore it"), "{patched}");
        }
    }

    #[test]
    fn a_proposal_to_close_the_type_to_agents_hides_nothing() {
        let served = Served::new();
        let mut closed = declared("person", "free", "yes", false);
        closed["policy"] = json!({"agents": "closed"});
        served.installs(&[closed]);
        let file = served.person().writes_doc(&marked(BODY));

        let read = served.call("workspace_read", json!({ "doc": &file }));
        let found = served.call("workspace_search", json!({ "query": "Acta" }));

        assert!(!refused(&read), "{read}");
        assert!(text(&read).contains("uno"), "{read}");
        assert!(text(&found).contains(&file), "{found}");
    }

    #[test]
    fn the_ideas_sheet_carrying_a_plugin_line_keeps_tisty_s_own_rules() {
        let served = Served::new();
        served.installs(&[declared("person", "none", "no", false)]);
        let sheet = served.person().writes_doc(&format!(
            "---\nview: notes\nbrainstorm: on\nkind: {KIND}\n---\n\n# Lluvia de ideas\n\n- Plantar un limonero\n"
        ));

        let jotted = served.call(
            "doc_edit",
            json!({ "doc": "Ideas", "mode": "append", "content": "Pintar la reja" }),
        );

        assert!(!refused(&jotted), "{jotted}");
        assert!(served.body(&sheet).contains("Pintar la reja"));
    }

    #[test]
    fn the_diary_carrying_a_plugin_line_keeps_tisty_s_own_rules() {
        let served = Served::new();
        served.installs(&[declared("person", "none", "no", false)]);
        let today = jiff::ZonedDateTime::now()
            .in_tz("America/Santiago")
            .unwrap()
            .date();
        let (book, page) = served
            .person()
            .writes_in_the_diary(today, "Paseo con Rina.");
        let body = served.body(&book);
        let at = body.find('\n').unwrap() + 1;
        assert!(body.starts_with("---\n"), "{body}");
        let (head, rest) = body.split_at(at);
        served
            .person()
            .rewrites_doc(&book, &format!("{head}kind: {KIND}\n{rest}"));
        served.person().opens_the_diary_to_agents(true);

        let added = served.appends(&book, "Jaime llamó por el viaje.");

        assert!(!refused(&added), "{added}");
        assert!(served.body(&page).contains("Jaime llamó por el viaje."));
    }
}

#[cfg(not(tisty_flag = "plugins"))]
mod off {
    use super::*;

    #[test]
    fn an_installed_plugin_changes_nothing_without_the_flag() {
        let served = Served::new();
        served.installs(&[declared("person", "none", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));

        let patched = served.patches(&file, "uno", "dos");
        let made = served.call("doc_create", json!({ "body": marked("# Otra\n\nuno\n") }));

        assert!(!refused(&patched), "{patched}");
        assert!(!refused(&made), "{made}");
    }
}
