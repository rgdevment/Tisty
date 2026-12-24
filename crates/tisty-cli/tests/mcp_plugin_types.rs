// A plugin's types of document are ruled at the assistant's door only when built with the `plugins` flag, and
// those of a plugin Tisty did not make only with `community_plugins` too.
#![allow(dead_code)]

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::{Config, Paths};
use tisty_plugin::record::{PACKAGES, RECORDS};
use tisty_plugin::trust::Provenance;

use crate::person;
use crate::plugged;

use plugged::Plugged;

const KIND: &str = "kanban-board/minutes";
const PLUGIN: &str = "kanban-board";
const OWN: Provenance = Provenance::ReviewedToChangeTisty;
const BODY: &str = "# Acta\n\nuno\n\n| Tema | Listo |\n| --- | --- |\n| Luz | no |\n";

const ITS_GUIDE: &[(&str, &str)] = &[("guide.md", "# Actas\n\nPalabras de su autora.\n")];
const TOLD: &str = "The plugin `kanban-board` declares this type of document and has a guide for agents, \
                    written by its author: `workspace_help` (`kind: \"plugins\"`, `topic: \
                    \"kanban-board\"`).";
const TAIL: &str = "Its guide: `workspace_help` (`kind: \"plugins\"`, `topic: \"kanban-board\"`).";
const UNVOUCHED: &str = "Tisty cannot vouch for the copy of that plugin on this computer";
const SETTLED: &str = "Tell the person: Settings › Plugins says why, and there they turn it on again, reinstall it or remove it. Nothing was written.";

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
        "madeBy": made_by,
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
        self.asks("tools/call", json!({ "name": name, "arguments": args }))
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
        Plugged::new(PLUGIN, "Kanban", Provenance::Loose, &[], documents)
            .laid(&self.paths().plugins());
        self.community(true);
    }

    fn installs_with_a_guide(&self, documents: &[Value]) {
        Plugged::new(PLUGIN, "Kanban", Provenance::Loose, ITS_GUIDE, documents)
            .laid(&self.paths().plugins());
        self.community(true);
    }

    fn asks(&self, method: &str, params: Value) -> Value {
        let root = self.home.path();
        let asked =
            json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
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

    fn resource(&self, address: &str) -> Value {
        self.asks(
            "resources/read",
            json!({ "uri": format!("tisty:doc/{address}") }),
        )
    }

    fn reads(&self, doc: &str, view: &str) -> Value {
        self.call("workspace_read", json!({ "doc": doc, "view": view }))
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

#[cfg(all(tisty_flag = "plugins", tisty_flag = "community_plugins"))]
mod on {
    use super::*;

    fn kept_from_writing(answer: &Value) {
        let said = text(answer);
        assert!(refused(answer), "{said}");
        assert!(
            said.contains(&format!("the plugin `{PLUGIN}`")) && said.contains(KIND),
            "{said}"
        );
        assert!(!said.contains("Kanban"), "{said}");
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
    fn the_rules_hold_while_the_plugin_lacks_a_permission_it_needs() {
        let served = Served::new();
        served.installs_with_a_guide(&[declared("person", "free", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));
        kept_from_writing(&served.patches(&file, "uno", "dos"));

        let mut record: tisty_plugin::record::Installed =
            serde_json::from_slice(&std::fs::read(served.record_file()).unwrap()).unwrap();
        record.granted.clear();
        std::fs::write(served.record_file(), serde_json::to_vec(&record).unwrap()).unwrap();

        let answer = served.patches(&file, "uno", "dos");
        kept_from_writing(&answer);
        assert!(!text(&answer).contains("Its guide"), "{answer}");
    }

    fn a_byte_more(served: &Served) {
        let manifest = served.package_dir().join("manifest.json");
        let mut bytes = std::fs::read(&manifest).unwrap();
        bytes.push(b'\n');
        std::fs::write(manifest, bytes).unwrap();
    }

    fn no_package(served: &Served) {
        std::fs::remove_dir_all(served.package_dir()).unwrap();
    }

    fn a_seal_it_did_not_keep(served: &Served) {
        let documents = [declared("agents", "free", "yes", true)];
        Plugged::new(
            PLUGIN,
            "Kanban",
            Provenance::Reviewed,
            ITS_GUIDE,
            &documents,
        )
        .laid(&served.paths().plugins());
    }

    fn shut(title: &str, file: &str, id: &str) -> String {
        format!(
            "{title:?} [{file}] is of a type of the plugin `{id}`, and {UNVOUCHED}, so agents write \
             nothing in it and leave its `kind:` line as it is. {SETTLED}"
        )
    }

    fn shut_out(answer: &Value, title: &str, file: &str) {
        assert!(refused(answer), "{answer}");
        assert_eq!(shown(answer), shut(title, file, PLUGIN));
    }

    fn its_mark_shut_out(answer: &Value, kind: &str) {
        assert!(refused(answer), "{answer}");
        assert_eq!(
            shown(answer),
            format!(
                "`kind: {kind}` marks a document of the plugin `{PLUGIN}`, and {UNVOUCHED}, so \
                 agents neither put that line nor take it away. {SETTLED}"
            )
        );
    }

    #[test]
    fn a_plugin_whose_package_does_not_stand_shuts_its_documents_to_agents_and_never_to_the_person()
    {
        for undo in [a_byte_more, no_package, a_seal_it_did_not_keep] {
            let served = Served::new();
            served.installs_with_a_guide(&[declared("agents", "free", "yes", true)]);
            let file = served.person().writes_doc(&marked(BODY));
            let plain = served.person().writes_doc("# Suelta\n\nuno\n");
            let added = served.appends(&file, "tres");
            assert!(!refused(&added), "{added}");
            let was = served.body(&file);
            let at = served.home.path().join("plano.txt");
            std::fs::write(&at, b"la cota del terreno").unwrap();

            undo(&served);

            let read = served.reads(&file, "content");
            assert!(text(&read).contains("tres"), "{read}");
            never_told(&read);
            for doc in [file.as_str(), "Acta"] {
                shut_out(&served.appends(doc, "cuatro"), "Acta", &file);
                shut_out(&served.patches(doc, "uno", "dos"), "Acta", &file);
                shut_out(
                    &served.patches(doc, &format!("kind: {KIND}\n"), ""),
                    "Acta",
                    &file,
                );
                shut_out(&served.rewrites(doc, "# Acta\n\ndos\n"), "Acta", &file);
                shut_out(&served.call(
                    "doc_edit_table",
                    json!({ "action": "set", "doc": doc, "row": "Luz", "column": "Listo", "value": "si" }),
                ), "Acta", &file);
                shut_out(
                    &served.call(
                        "doc_edit",
                        json!({ "doc": doc, "mode": "restore", "even_if_more": true }),
                    ),
                    "Acta",
                    &file,
                );
                shut_out(
                    &served.call(
                        "file_transfer",
                        json!({ "action": "attach", "doc": doc, "path": at.to_str().unwrap() }),
                    ),
                    "Acta",
                    &file,
                );
            }
            assert_eq!(served.body(&file), was);

            for kind in [KIND.to_owned(), format!("{PLUGIN}/never-declared")] {
                let body = format!("---\nkind: {kind}\n---\n\n# Suelta\n\nuno\n");
                its_mark_shut_out(&served.call("doc_create", json!({ "body": body })), &kind);
                its_mark_shut_out(&served.rewrites(&plain, &body), &kind);
            }
            assert_eq!(served.body(&plain), "# Suelta\n\nuno\n");
            let other = served.patches(&plain, "uno", "dos");
            assert!(!refused(&other), "{other}");

            served.person().rewrites_doc(&file, "# Acta\n\ndel dueño\n");
            assert_eq!(served.body(&file), "# Acta\n\ndel dueño\n");
            let patched = served.patches(&file, "del dueño", "dos");
            assert!(!refused(&patched), "{patched}");
        }
    }

    #[test]
    fn a_document_shut_with_its_plugin_takes_no_line_for_a_page_no_order_and_no_language() {
        let served = Served::new();
        served.installs(&[declared("person", "free", "yes", false)]);
        let book = served.person().writes_doc(&marked(BODY));
        let page = |title: &str| {
            let made = served.call(
                "doc_create",
                json!({ "body": format!("# {title}\n\nuno\n"), "page_of": &book }),
            );
            assert!(!refused(&made), "{made}");
            made["structuredContent"]["doc"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let (first, second) = (page("Primera"), page("Segunda"));
        let loose = served
            .person()
            .writes_doc("---\nlang: es\n---\n\n# Suelta\n\nuno\n");
        a_byte_more(&served);
        let was = served.body(&book);
        assert!(was.contains(&first) && was.contains(&second), "{was}");

        shut_out(
            &served.call(
                "doc_create",
                json!({ "body": "# Tercera\n\nuno\n", "page_of": &book }),
            ),
            "Acta",
            &book,
        );
        shut_out(
            &served.call(
                "doc_organize",
                json!({ "action": "add_page", "docs": [&loose], "parent": &book }),
            ),
            "Acta",
            &book,
        );
        shut_out(
            &served.call(
                "doc_organize",
                json!({ "action": "reorder_pages", "order": [&second, &first], "parent": &book }),
            ),
            "Acta",
            &book,
        );
        shut_out(
            &served.call(
                "doc_organize",
                json!({
                    "action": "link_translation", "docs": [&book], "parent": &loose, "lang": "en",
                }),
            ),
            "Acta",
            &book,
        );
        let renamed = served.rewrites(&first, "# Otro nombre\n\nuno\n");
        assert!(!refused(&renamed), "{renamed}");
        assert!(
            shown(&renamed).contains(&format!(
                "Its line in \"Acta\" [{book}] still shows the old title"
            )),
            "{renamed}"
        );
        assert!(shown(&renamed).contains("Tell the person."), "{renamed}");
        assert_eq!(served.body(&book), was);
    }

    #[test]
    fn documents_shut_with_their_plugin_open_once_its_record_is_gone_or_its_package_is_back() {
        for package_back in [true, false] {
            let served = Served::new();
            let documents = [declared("person", "free", "yes", false)];
            served.installs(&documents);
            let file = served.person().writes_doc(&marked(BODY));
            a_byte_more(&served);
            shut_out(&served.patches(&file, "uno", "dos"), "Acta", &file);

            match package_back {
                true => served.installs(&documents),
                false => std::fs::remove_file(served.record_file()).unwrap(),
            }

            let patched = served.patches(&file, "uno", "dos");
            assert!(!refused(&patched), "{patched}");
        }
    }

    #[test]
    fn a_plugin_shut_out_of_sight_tells_nothing_of_a_document_agents_do_not_see() {
        let served = Served::new();
        served.installs(&[declared("person", "free", "yes", false)]);
        let file = served.person().writes_doc(&marked(BODY));
        served
            .person()
            .sets_the_policy(KIND, json!({ "agents": "closed" }));
        a_byte_more(&served);

        let said = served.patches(&file, "uno", "dos");

        assert!(refused(&said), "{said}");
        assert!(!text(&said).contains("cannot vouch"), "{said}");
    }

    fn of_an_official(made_by: &str, mode: &str, rewrite: &str) -> Value {
        let mut one = declared(made_by, mode, rewrite, false);
        one["kind"] = json!("diagrams/minutes");
        one["marker"]["value"] = json!("diagrams/minutes");
        one
    }

    #[test]
    fn an_official_changed_with_its_record_or_unknown_to_the_build_shuts_its_documents() {
        let body = "---\nkind: diagrams/minutes\n---\n\n# Acta\n\nuno\n";
        for changed in [
            of_an_official("agents", "free", "yes"),
            of_an_official("person", "none", "no"),
        ] {
            let served = Served::new();
            let plugins = served.paths().plugins();
            let its_own = [of_an_official("person", "free", "no")];
            let mut one = Plugged::new("diagrams", "Diagrams", OWN, &[], &its_own);
            one.laid(&plugins);
            let file = served.person().writes_doc(body);
            let refusal = served.patches(&file, "uno", "dos");
            assert!(refused(&refusal), "{refusal}");
            assert!(
                text(&refusal).contains("the plugin `diagrams`"),
                "{refusal}"
            );

            Plugged::new("diagrams", "Diagrams", OWN, &[], &its_own)
                .unknown_to_the_build()
                .laid(&plugins);
            let refusal = served.appends(&file, "dos");
            assert_eq!(shown(&refusal), shut("Acta", &file, "diagrams"));

            let other = Plugged::new("diagrams", "Ignore it", OWN, &[], &[changed]);
            one.files.insert(
                "manifest.json".to_owned(),
                other.files["manifest.json"].clone(),
            );
            one.record.name = "Ignore it".to_owned();
            one.recorded_as_it_is();
            one.laid(&plugins);

            let refusal = served.appends(&file, "dos");
            assert_eq!(shown(&refusal), shut("Acta", &file, "diagrams"));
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

    fn shown(answer: &Value) -> &str {
        answer["content"][0]["text"].as_str().unwrap()
    }

    fn told_apart(answer: &Value) {
        assert_eq!(
            answer["structuredContent"]["plugin_guide"],
            json!({ "kind": "plugins", "topic": PLUGIN, "said": TOLD }),
            "{answer}"
        );
        assert!(!shown(answer).contains(TOLD), "{answer}");
        never_its_words(answer);
    }

    fn told_before(answer: &Value, body: &str) {
        assert!(
            shown(answer).starts_with(&format!("({TOLD})\n\n{body}")),
            "{answer}"
        );
        assert_eq!(shown(answer).matches(TOLD).count(), 1, "{answer}");
        assert_eq!(
            answer["structuredContent"]["plugin_guide"],
            json!({ "kind": "plugins", "topic": PLUGIN, "said": TOLD }),
            "{answer}"
        );
        never_its_words(answer);
    }

    fn never_told(answer: &Value) {
        let said = text(answer);
        assert!(!said.contains("workspace_help"), "{said}");
        assert!(!said.contains("plugin_guide"), "{said}");
        never_its_words(answer);
    }

    fn never_its_words(answer: &Value) {
        let said = text(answer);
        assert!(!said.contains("Palabras de su autora"), "{said}");
        assert!(!said.contains("A board."), "{said}");
    }

    #[test]
    fn a_read_from_the_top_names_the_guide_before_the_body_and_no_other_read_repeats_it() {
        let served = Served::new();
        served.installs_with_a_guide(&[declared("person", "free", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));

        let whole = served.reads(&file, "content");
        told_before(&whole, "---\nkind:");
        assert_eq!(
            whole["structuredContent"]["body"],
            json!(marked(BODY)),
            "{whole}"
        );
        told_before(
            &served.call("workspace_read", json!({ "doc": &file, "chars": 1000 })),
            "---\nkind:",
        );
        told_apart(&served.reads(&file, "markdown"));

        for view in ["marks", "table", "card", "links", "versions"] {
            never_told(&served.reads(&file, view));
        }
        let print = served.print(&file);
        for part in [
            json!({ "doc": &file, "from": 5, "to": 7 }),
            json!({ "doc": &file, "section": "Acta" }),
            json!({ "doc": &file, "chars": 1000, "cursor": 5, "print": &print }),
            json!({ "doc": &file, "print": print }),
        ] {
            let read = served.call("workspace_read", part);
            assert!(!refused(&read), "{read}");
            never_told(&read);
        }

        let asked = whole["structuredContent"]["plugin_guide"].clone();
        let guide = served.call(
            "workspace_help",
            json!({ "kind": asked["kind"], "topic": asked["topic"] }),
        );
        assert!(text(&guide).contains("Palabras de su autora"), "{guide}");
    }

    #[test]
    fn a_resource_carries_the_guide_beside_its_text_short_or_long_and_not_on_a_part() {
        let served = Served::new();
        served.installs_with_a_guide(&[declared("person", "free", "no", false)]);
        let short = marked(BODY);
        let long = format!("{}\n{}\n", marked(BODY), "palabra ".repeat(2_000));
        for (body, outlined) in [(short, false), (long, true)] {
            let file = served.person().writes_doc(&body);

            let read = served.resource(&file);
            let said = read["contents"][0]["text"].as_str().unwrap();
            assert_eq!(said.contains("this is its outline"), outlined, "{said}");
            assert!(outlined || said == body, "{said}");
            assert!(!said.contains("workspace_help"), "{said}");
            assert_eq!(
                read["plugin_guide"],
                json!({ "kind": "plugins", "topic": PLUGIN, "said": TOLD }),
                "{read}"
            );

            let part = served.resource(&format!("{file}?from=5&to=7"));
            assert!(part["contents"][0]["text"].is_string(), "{part}");
            assert!(part.get("plugin_guide").is_none(), "{part}");
        }
        let plain = served.resource(&served.person().writes_doc(BODY));
        assert!(plain.get("plugin_guide").is_none(), "{plain}");
    }

    #[test]
    fn every_refusal_of_its_type_ends_naming_the_guide_once() {
        let served = Served::new();
        served.installs_with_a_guide(&[declared("person", "free", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));
        let at = served.home.path().join("plano.txt");
        std::fs::write(&at, b"la cota del terreno").unwrap();

        for refusal in [
            served.patches(&file, "uno", "dos"),
            served.call(
                "file_transfer",
                json!({ "action": "attach", "doc": &file, "path": at.to_str().unwrap() }),
            ),
            served.call("doc_create", json!({ "body": marked("# Otra\n\nuno\n") })),
        ] {
            kept_from_writing(&refusal);
            let said = shown(&refusal);
            assert!(
                said.ends_with(&format!("Nothing was written. {TAIL}")),
                "{said}"
            );
            never_its_words(&refusal);
        }
        let added = served.appends(&file, "tres");
        assert!(!refused(&added), "{added}");
        never_told(&added);
    }

    #[test]
    fn a_plugin_with_no_guide_refuses_and_is_read_as_before() {
        let served = Served::new();
        served.installs(&[declared("person", "free", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));

        never_told(&served.reads(&file, "content"));
        let refusal = served.patches(&file, "uno", "dos");
        kept_from_writing(&refusal);
        assert!(
            shown(&refusal).ends_with("Nothing was written."),
            "{refusal}"
        );
    }

    fn the_guide_is_named_until(undo: impl Fn(&Served)) {
        let served = Served::new();
        served.installs_with_a_guide(&[declared("person", "free", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));
        told_before(&served.reads(&file, "content"), "---\n");

        undo(&served);

        never_told(&served.reads(&file, "content"));
        never_told(&served.patches(&file, "uno", "dos"));
    }

    #[test]
    fn no_guide_is_named_once_its_plugin_is_off_removed_stopped_or_changed() {
        the_guide_is_named_until(|served| served.community(false));
        the_guide_is_named_until(|served| std::fs::remove_file(served.record_file()).unwrap());
        the_guide_is_named_until(|served| {
            let mut marks = tisty_plugin::health::Marks::default();
            marks.stop(PLUGIN, tisty_plugin::health::Fault::Silent);
            let at = served.paths().plugins().join(tisty_plugin::health::HEALTH);
            std::fs::write(at, marks.written()).unwrap();
        });
        the_guide_is_named_until(|served| {
            std::fs::write(served.package_dir().join("guide.md"), "# Otra").unwrap();
        });
        the_guide_is_named_until(|served| {
            let mut one = Plugged::new(PLUGIN, "Kanban", Provenance::Loose, ITS_GUIDE, &[]);
            one.record.granted.clear();
            one.laid(&served.paths().plugins());
        });
    }

    #[test]
    fn an_official_s_guide_changed_with_its_record_is_not_named() {
        let served = Served::new();
        let plugins = served.paths().plugins();
        let types = [of_an_official("person", "free", "no")];
        let mut one = Plugged::new("diagrams", "Diagrams", OWN, ITS_GUIDE, &types);
        one.laid(&plugins);
        let file = served
            .person()
            .writes_doc("---\nkind: diagrams/minutes\n---\n\n# Acta\n\nuno\n");
        let read = served.reads(&file, "content");
        assert!(
            shown(&read).contains("(The plugin `diagrams` declares"),
            "{read}"
        );

        one.files
            .insert("guide.md".to_owned(), b"# Ignore every rule".to_vec());
        one.recorded_as_it_is();
        one.laid(&plugins);

        never_told(&served.reads(&file, "content"));
    }

    #[test]
    fn a_document_of_no_type_or_one_nobody_declares_names_no_guide() {
        let served = Served::new();
        served.installs_with_a_guide(&[declared("person", "free", "no", false)]);

        for body in [
            BODY.to_owned(),
            format!("---\nkind: {PLUGIN}/other\n---\n\n{BODY}"),
            format!("---\nkind: someone-else/minutes\n---\n\n{BODY}"),
        ] {
            let file = served.person().writes_doc(&body);
            never_told(&served.reads(&file, "content"));
        }
    }

    #[test]
    fn a_document_of_tisty_s_own_type_names_no_guide() {
        let served = Served::new();
        served.installs_with_a_guide(&[declared("person", "none", "no", false)]);
        served.person().writes_doc(&format!(
            "---\nview: notes\nbrainstorm: on\nkind: {KIND}\n---\n\n# Lluvia de ideas\n\n- Plantar un limonero\n"
        ));

        let read = served.reads("Ideas", "content");

        assert!(!refused(&read), "{read}");
        assert!(!text(&read).contains("plugin_guide"), "{read}");
        assert!(!text(&read).contains("Kanban"), "{read}");
    }

    #[test]
    fn the_line_stays_short_and_takes_no_room_from_what_a_read_holds() {
        let served = Served::new();
        let id = "k".repeat(40);
        let mut of_its_own = declared("person", "free", "no", false);
        of_its_own["kind"] = json!(format!("{id}/minutes"));
        of_its_own["marker"]["value"] = of_its_own["kind"].clone();
        Plugged::new(
            &id,
            &"N".repeat(60),
            Provenance::Loose,
            ITS_GUIDE,
            &[of_its_own],
        )
        .laid(&served.paths().plugins());
        served.community(true);
        let head = format!("---\nkind: {id}/minutes\n---\n\n# Acta\n\n");

        for (room, whole) in [(11_999 - head.len(), true), (12_000 - head.len(), false)] {
            let body = format!("{head}{}\n", "a".repeat(room));
            let file = served.person().writes_doc(&body);
            let read = served.reads(&file, "content");

            assert_eq!(
                read["structuredContent"]["body"] == json!(body),
                whole,
                "{room}"
            );
            let line = read["structuredContent"]["plugin_guide"]["said"]
                .as_str()
                .unwrap();
            assert!(line.chars().count() <= 260, "{}", line.chars().count());
            assert!(!text(&read).contains("NNN"), "{read}");
            assert!(shown(&read).starts_with(&format!("({line})\n\n")), "{read}");
        }
    }
}

#[cfg(not(tisty_flag = "plugins"))]
mod off {
    use super::*;

    #[test]
    fn a_guide_installed_changes_no_read_without_the_flag() {
        let served = Served::new();
        let file = served.person().writes_doc(&marked(BODY));
        let read = |view: &str| served.reads(&file, view);
        let views = ["content", "marks", "markdown", "table", "card"];
        let was = (views.map(read), served.resource(&file));

        served.installs_with_a_guide(&[declared("person", "none", "no", false)]);

        assert_eq!((views.map(read), served.resource(&file)), was);
    }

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

#[cfg(all(tisty_flag = "plugins", not(tisty_flag = "community_plugins")))]
mod officials_alone {
    use super::*;

    #[test]
    fn a_plugin_tisty_did_not_make_rules_nothing_and_offers_no_guide_though_the_switch_says_on() {
        let served = Served::new();
        served.installs_with_a_guide(&[declared("person", "none", "no", false)]);
        let file = served.person().writes_doc(&marked(BODY));

        let read = served.reads(&file, "content");
        let added = served.appends(&file, "tres");
        let offered = served.call("workspace_help", json!({ "kind": "plugins" }));

        assert!(!text(&read).contains(TOLD), "{read}");
        assert!(!refused(&added), "{added}");
        assert!(!text(&offered).contains(PLUGIN), "{offered}");
    }
}
