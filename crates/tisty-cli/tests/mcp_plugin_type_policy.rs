// What the person decided for a plugin's type rules from the mark and the log alone, whatever became of the plugin.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::{Config, Paths};
use tisty_plugin::health::{Fault, HEALTH, Marks};
use tisty_plugin::package::Package;
use tisty_plugin::record::{Installed, PACKAGES, RECORDS};
use tisty_plugin::trust::Provenance;

use crate::person;

const KIND: &str = "kanban-board/minutes";
const PLUGIN: &str = "kanban-board";
const SECRET: &str = "monto cuarenta mil";

fn marked_as(kind: &str, body: &str) -> String {
    format!("---\nkind: {kind}\n---\n\n{body}")
}

fn refused(answer: &Value) -> bool {
    answer["isError"] == json!(true)
}

#[derive(Debug, Clone, Copy)]
enum Plugin {
    Installed,
    CommunityOff,
    Stopped,
    RecordRemoved,
    ByteChanged,
    NeverInstalled,
}

const EVERY_STATE: [Plugin; 6] = [
    Plugin::Installed,
    Plugin::CommunityOff,
    Plugin::Stopped,
    Plugin::RecordRemoved,
    Plugin::ByteChanged,
    Plugin::NeverInstalled,
];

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

    fn with(plugin: Plugin) -> Self {
        let served = Self::new();
        if !matches!(plugin, Plugin::NeverInstalled) {
            served.installs();
        }
        match plugin {
            Plugin::CommunityOff => served.community(false),
            Plugin::Stopped => {
                let mut marks = Marks::default();
                marks.stop(PLUGIN, Fault::Silent);
                std::fs::write(served.paths().plugins().join(HEALTH), marks.written()).unwrap();
            }
            Plugin::RecordRemoved => std::fs::remove_file(served.record_file()).unwrap(),
            Plugin::ByteChanged => {
                let at = served.package_dir().join("manifest.json");
                let mut bytes = std::fs::read(&at).unwrap();
                bytes.push(b' ');
                std::fs::write(at, bytes).unwrap();
            }
            Plugin::Installed | Plugin::NeverInstalled => {}
        }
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
    fn installs(&self) {
        let manifest = json!({
            "id": PLUGIN, "name": "Kanban", "version": "1.0.0", "api": "1.0.0",
            "description": "A board.",
            "author": {"name": "Ana", "url": "https://example.com"},
            "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
            "platforms": ["windows", "macos", "linux"], "permissions": [], "contributes": {},
            "documents": [{
                "kind": KIND,
                "marker": {"field": "kind", "value": KIND},
                "madeBy": "agents",
                "write": {"mode": "free", "signed": false, "rewrite": "yes", "attach": false},
            }],
        });
        let files = BTreeMap::from([(
            "manifest.json".to_owned(),
            manifest.to_string().into_bytes(),
        )]);
        let record = Installed {
            id: PLUGIN.to_owned(),
            name: "Kanban".to_owned(),
            version: "1.0.0".to_owned(),
            api: "1.0.0".to_owned(),
            print: Package::from_contents(files.clone()).unwrap().print(),
            provenance: Provenance::Loose,
            sealed_by: None,
            declared: Vec::new(),
            granted: Vec::new(),
            guides: BTreeMap::new(),
            linked: Vec::new(),
            stated: tisty_plugin::runs::Stated::default(),
        };
        std::fs::create_dir_all(self.package_dir()).unwrap();
        std::fs::write(
            self.package_dir().join("manifest.json"),
            &files["manifest.json"],
        )
        .unwrap();
        std::fs::create_dir_all(self.record_file().parent().unwrap()).unwrap();
        std::fs::write(self.record_file(), serde_json::to_vec(&record).unwrap()).unwrap();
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
}

#[cfg(all(tisty_flag = "plugins", tisty_flag = "community_plugins"))]
mod on {
    use super::*;

    // What the agent sees of the world: the document read, searched for, and met as a link.
    fn seen(served: &Served, marked: &str, hub: &str) -> [bool; 3] {
        let read = served.call("workspace_read", json!({ "doc": marked }));
        let found = served.call("workspace_search", json!({ "query": "Factura" }));
        let links = served.call(
            "workspace_read",
            json!({ "doc": hub, "view": "links", "links": "all" }),
        );
        [
            read.to_string().contains(SECRET),
            found.to_string().contains(marked),
            links.to_string().contains(marked) || links.to_string().contains("Factura"),
        ]
    }

    fn a_marked_document_and_one_that_links_to_it(served: &Served) -> (String, String) {
        let marked = served
            .person()
            .writes_doc(&marked_as(KIND, &format!("# Factura de luz\n\n{SECRET}\n")));
        let hub = served.person().writes_doc(&format!(
            "# Carpeta\n\nVer [la factura](tisty:doc/{marked}).\n"
        ));
        (marked, hub)
    }

    #[test]
    fn a_type_open_to_agents_is_read_searched_and_linked_as_any_document() {
        let served = Served::with(Plugin::Installed);
        let (marked, hub) = a_marked_document_and_one_that_links_to_it(&served);
        served
            .person()
            .sets_the_policy(KIND, json!({ "agents": "open", "share": "never" }));

        assert_eq!(seen(&served, &marked, &hub), [true, true, true]);
    }

    #[test]
    fn a_type_closed_to_agents_is_not_read_searched_nor_linked_whatever_became_of_its_plugin() {
        for plugin in EVERY_STATE {
            let served = Served::with(plugin);
            let (marked, hub) = a_marked_document_and_one_that_links_to_it(&served);
            served
                .person()
                .sets_the_policy(KIND, json!({ "agents": "closed" }));

            assert_eq!(
                seen(&served, &marked, &hub),
                [false, false, false],
                "{plugin:?}"
            );
            assert!(
                served.body(&marked).contains(SECRET),
                "{plugin:?}: the person's own file is as it was"
            );
        }
    }

    fn holds_the_secret(at: &std::path::Path) -> bool {
        std::fs::read_dir(at).is_ok_and(|inside| {
            inside.flatten().any(|one| {
                let path = one.path();
                holds_the_secret(&path)
                    || std::fs::read_to_string(&path).is_ok_and(|body| body.contains(SECRET))
            })
        })
    }

    // Exported to a folder of the agent's choosing: what it says, and whether anything of the document reached the disk.
    fn exported(served: &Served, marked: &str) -> (Value, bool) {
        let out = served.home.path().join("fuera");
        std::fs::create_dir_all(&out).unwrap();
        let said = served.call(
            "file_transfer",
            json!({ "action": "export_doc", "doc": marked, "path": out.to_string_lossy() }),
        );
        let wrote = holds_the_secret(&out);
        (said, wrote)
    }

    #[test]
    fn a_type_open_to_agents_is_exported_as_any_document() {
        let served = Served::with(Plugin::Installed);
        let (marked, _) = a_marked_document_and_one_that_links_to_it(&served);
        served
            .person()
            .sets_the_policy(KIND, json!({ "agents": "open" }));

        let (said, wrote) = exported(&served, &marked);
        assert!(!refused(&said) && wrote, "{said}");
    }

    #[test]
    fn a_type_closed_to_agents_is_not_exported_whatever_became_of_its_plugin() {
        for plugin in EVERY_STATE {
            let served = Served::with(plugin);
            let (marked, _) = a_marked_document_and_one_that_links_to_it(&served);
            served
                .person()
                .sets_the_policy(KIND, json!({ "agents": "closed" }));

            let (said, wrote) = exported(&served, &marked);
            assert!(refused(&said), "{plugin:?}: {said}");
            assert!(!wrote, "{plugin:?}: nothing of it reached the disk");
            assert!(!said.to_string().contains(SECRET), "{plugin:?}: {said}");
        }
    }

    #[test]
    fn an_agent_cannot_take_away_the_mark_of_a_type_the_person_chose_for_with_or_without_its_plugin()
     {
        for plugin in EVERY_STATE {
            let served = Served::with(plugin);
            let (marked, _) = a_marked_document_and_one_that_links_to_it(&served);
            served
                .person()
                .sets_the_policy(KIND, json!({ "agents": "open" }));
            let before = served.body(&marked);

            let rewritten = served.rewrites(&marked, "# Factura de luz\n\nsin marca\n");
            let patched = served.patches(&marked, &format!("kind: {KIND}\n"), "");

            assert!(refused(&rewritten), "{plugin:?}: {rewritten}");
            assert!(refused(&patched), "{plugin:?}: {patched}");
            assert_eq!(served.body(&marked), before, "{plugin:?}");
        }
    }

    #[test]
    fn an_agent_may_edit_around_the_mark_of_a_type_the_person_chose_for() {
        for plugin in EVERY_STATE {
            let served = Served::with(plugin);
            let (marked, _) = a_marked_document_and_one_that_links_to_it(&served);
            served
                .person()
                .sets_the_policy(KIND, json!({ "agents": "open" }));

            let patched = served.patches(&marked, SECRET, "monto sesenta mil");

            let shut = matches!(plugin, Plugin::ByteChanged);
            assert_eq!(refused(&patched), shut, "{plugin:?}: {patched}");
            assert_eq!(
                served.body(&marked).contains("sesenta"),
                !shut,
                "{plugin:?}"
            );
        }
    }

    #[test]
    fn an_agent_cannot_put_a_mark_that_leaves_the_document_more_open_than_it_was() {
        for plugin in EVERY_STATE {
            let served = Served::with(plugin);
            let plain = "# Acta\n\nuno\n";
            let file = served.person().writes_doc(plain);
            served
                .person()
                .sets_the_policy(tisty_core::policy::DOC, json!({ "share": "never" }));
            served.person().sets_the_policy(
                "kanban-board/wide",
                json!({ "share": "yes", "agents": "open" }),
            );

            let opened = served.rewrites(&file, &marked_as("kanban-board/wide", plain));

            assert!(refused(&opened), "{plugin:?}: {opened}");
            assert_eq!(served.body(&file), plain, "{plugin:?}");
        }
    }

    #[test]
    fn an_agent_may_put_a_mark_that_only_closes_something_a_plain_document_leaves_open() {
        for plugin in EVERY_STATE {
            let served = Served::with(plugin);
            let plain = "# Acta\n\nuno\n";
            let file = served.person().writes_doc(plain);
            served.person().sets_the_policy(
                "kanban-board/narrow",
                json!({ "share": "never", "agents": "open" }),
            );

            let closed = served.rewrites(&file, &marked_as("kanban-board/narrow", plain));

            let shut = matches!(plugin, Plugin::ByteChanged);
            assert_eq!(refused(&closed), shut, "{plugin:?}: {closed}");
            assert_eq!(
                served.body(&file).contains("kanban-board/narrow"),
                !shut,
                "{plugin:?}"
            );
        }
    }

    #[test]
    fn an_agent_may_put_a_mark_nobody_chose_for() {
        let served = Served::with(Plugin::NeverInstalled);
        let plain = "# Acta\n\nuno\n";
        let file = served.person().writes_doc(plain);
        served
            .person()
            .sets_the_policy(KIND, json!({ "agents": "closed" }));

        let marked = served.rewrites(&file, &marked_as("kanban-board/other", plain));

        assert!(!refused(&marked), "{marked}");
    }
}

#[cfg(not(tisty_flag = "plugins"))]
mod off {
    use super::*;

    #[test]
    fn a_choice_written_in_the_log_closes_the_document_even_in_a_build_without_the_flag() {
        let served = Served::new();
        let marked = served
            .person()
            .writes_doc(&marked_as(KIND, &format!("# Factura de luz\n\n{SECRET}\n")));
        let plain = served
            .person()
            .writes_doc(&format!("# Paseos\n\n{SECRET} tambien\n"));
        served
            .person()
            .sets_the_policy(KIND, json!({ "agents": "closed" }));

        let read = served.call("workspace_read", json!({ "doc": marked }));
        let found = served.call("workspace_search", json!({ "query": "Factura" }));
        let other = served.call("workspace_read", json!({ "doc": plain }));

        assert!(!read.to_string().contains(SECRET), "{read}");
        assert!(!found.to_string().contains(&marked), "{found}");
        assert!(other.to_string().contains(SECRET), "{other}");
    }
}
