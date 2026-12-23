use std::collections::BTreeMap;

use serde_json::json;
use tisty_core::event::{DeviceId, DocAdd, FolderAdd, Held, Said, TaskAdd};
use tisty_core::{Op, Store};
use tisty_plugin::bundled::{self, Before, Settled};
use tisty_plugin::package::Package;
use ulid::Ulid;

use super::*;

const MAP: &str = "attachments/map-1a2b3c4d.png";

struct Library {
    store: Store,
    paths: Paths,
    device: DeviceId,
}

impl Library {
    fn new(tmp: &Path) -> Self {
        let paths = Paths::new(tmp.join("data"), tmp.join("config"));
        let device = DeviceId("dev_a".into());
        let store = Store::open(paths.store(), device.clone()).unwrap();
        Self {
            store,
            paths,
            device,
        }
    }

    fn did(&mut self, op: Op) {
        self.store.append(op).unwrap();
    }

    fn task(&mut self, title: &str, tag: &str) -> tisty_core::model::TaskId {
        let id = Ulid::generate();
        let mut d = TaskAdd::new(title, "a0");
        d.tags = vec![tisty_core::model::Tag::new(tag).unwrap()];
        self.did(Op::TaskAdd { id, d });
        id
    }

    fn folder(&mut self, name: &str, icon: Option<&str>) -> FolderId {
        let id = Ulid::generate();
        let d = FolderAdd {
            name: name.into(),
            order: "a0".into(),
            parent: None,
            icon: icon.map(str::to_owned),
            color: None,
            computer: None,
        };
        self.did(Op::FolderAdd { id, d });
        id
    }

    fn doc(&mut self, body: &str, beside: impl FnOnce(&mut DocAdd)) -> (Ulid, String) {
        let made = tisty_core::docs::create(&self.paths.docs(), &self.device, body).unwrap();
        let mut d = DocAdd {
            said: Some(Said::of(body)),
            file: made.id.clone(),
            order: "a0".into(),
            ..DocAdd::default()
        };
        beside(&mut d);
        let id = Ulid::generate();
        self.did(Op::DocAdd { id, d });
        (id, made.id)
    }

    fn read(&self) -> State {
        tisty_core::links::kept_up(&self.paths, tisty_core::links::Round::Starting).unwrap();
        State::replay(&tisty_core::store::read_all(self.paths.store()).unwrap())
    }
}

fn contents(folder: &Path, under: &str, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let path = format!("{under}{}", entry.file_name().into_string().unwrap());
        match entry.file_type().unwrap().is_dir() {
            true => contents(&entry.path(), &format!("{path}/"), into),
            false => {
                into.insert(path, std::fs::read(entry.path()).unwrap());
            }
        }
    }
}

fn as_installed() -> Installed {
    let plugins = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../core-plugins");
    let prints = bundled::prints_under(&plugins).unwrap();
    let prints: Vec<(&str, &str)> = prints
        .iter()
        .map(|(id, print)| (id.as_str(), print.as_str()))
        .collect();
    let mut files = BTreeMap::new();
    contents(&plugins.join("brain/package"), "", &mut files);
    let package = Package::from_contents(files).unwrap();
    match bundled::settle(&package, &prints, Before::Never) {
        Settled::Installed(record) => record,
        other => panic!("{other:?}"),
    }
}

fn native(state: &State, paths: &Paths) -> Value {
    let hidden = brainsty::kept_out(&paths.docs(), state);
    let near: Vec<String> = brainsty::touched_last(state, &hidden).into_iter().collect();
    let mut network = brainsty::network(paths, |id| !hidden.contains(id), &near).unwrap();
    network.dated(&brainsty::dates(state));
    json!(network)
}

// What Tisty's own view reads, written by hand as the API tells it, so nothing lost on the way goes unseen.
fn as_told(own: &Value) -> Value {
    let all = |name: &str| own[name].as_array().cloned().unwrap_or_default();
    let nodes: Vec<Value> = all("nodes")
        .iter()
        .map(|one| {
            let state = one["state"].as_str().map(|said| said.replace('_', "-"));
            json!({
                "id": one["id"], "kind": one["kind"], "title": one["title"],
                "group": one["group"], "state": state, "day": one["when"],
            })
        })
        .collect();
    let alike: Vec<Value> = all("alike")
        .iter()
        .map(|one| {
            let shared: Vec<&str> = one[3].as_str().unwrap().split_whitespace().collect();
            json!({
                "from": one[0], "to": one[1],
                "score": one[2].as_f64().unwrap() / 1_000.0, "shared": shared,
            })
        })
        .collect();
    json!({
        "nodes": nodes, "edges": own["edges"], "near": own["near"],
        "leftOut": own["left_out"], "alike": alike, "groups": [],
    })
}

fn names(network: &Value) -> Vec<&str> {
    let nodes = network["nodes"].as_array().unwrap();
    nodes
        .iter()
        .map(|one| one["id"].as_str().unwrap())
        .collect()
}

#[test]
fn the_brain_as_it_is_installed_draws_the_same_nodes_and_lines_as_the_native_view() {
    let tmp = tempfile::tempdir().unwrap();
    let mut library = Library::new(tmp.path());
    let open = library.task("Moving", "home");
    let done = library.task("Packed", "home");
    let hidden = library.task("Forgotten", "past");
    let (agents, shelf) = (
        library.folder("AGENTS", Some("robot")),
        library.folder("Shelf", None),
    );
    let (_, plain) = library.doc(&format!("# Plans\n\n![map]({MAP})\n"), |_| ());
    let cites = format!("See [plans](tisty:doc/{plain}).\n");
    let (locked, locked_file) = library.doc(&format!("# Locked\n\n{cites}"), |_| ());
    let (_, page) = library.doc(&format!("# Page\n\n{cites}"), |d| d.page_of = Some(locked));
    let (archived, archived_file) = library.doc(&format!("# Archived\n\n{cites}"), |_| ());
    let (_, shelved) = library.doc(&format!("# Shelved\n\n{cites}"), |d| d.folder = Some(shelf));
    let (_, words) = library.doc(&format!("# Words\n\n{cites}"), |d| d.task_of = Some(done));
    let (_, forgotten) = library.doc(&format!("# Gone\n\n{cites}"), |d| d.task_of = Some(hidden));
    let (_, rule) = library.doc(&format!("# Rule\n\n{cites}"), |d| d.folder = Some(agents));
    let (_, diary) = library.doc(
        &format!("---\ndiary: on\n---\n\n# Diary\n\n{cites}"),
        |_| (),
    );
    library.did(Op::AttachKept {
        d: Held::of(MAP.into(), "001a2b3c4d".repeat(7)[..64].into(), 4_096),
    });
    library.did(Op::TaskDone {
        id: done,
        filled: false,
    });
    library.did(Op::TaskHide { id: hidden });
    library.did(Op::DocLock { id: locked });
    library.did(Op::DocArchive { id: archived });
    library.did(Op::FolderArchive { id: shelf });
    let state = library.read();
    let own = native(&state, &library.paths);

    let theirs = answer_in(
        &state,
        &library.paths,
        &as_installed(),
        Method::LinksGetNetwork,
        &json!({}),
    )
    .unwrap();

    let shown = names(&own);
    let (open, done) = (open.to_string(), done.to_string());
    for one in [
        &open,
        &done,
        &plain,
        &locked_file,
        &page,
        &archived_file,
        &shelved,
        &rule,
    ] {
        assert!(shown.contains(&one.as_str()), "{one} in {shown:?}");
    }
    assert!(
        shown.contains(&"#home") && shown.contains(&MAP),
        "{shown:?}"
    );
    for one in [&hidden.to_string(), &words, &forgotten, &diary] {
        assert!(!shown.contains(&one.as_str()), "{one} in {shown:?}");
    }
    let at = |id: &str| json!(shown.iter().position(|one| *one == id).unwrap());
    let (task, cited) = (at(&done), at(&plain));
    let lines = own["edges"].as_array().unwrap();
    assert!(
        lines.iter().any(|line| line[0] == task && line[1] == cited),
        "a task stands for its own words: {lines:?}"
    );
    assert_eq!(names(&theirs), shown);
    assert_eq!(theirs, as_told(&own));
}
