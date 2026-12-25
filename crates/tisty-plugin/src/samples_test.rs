use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::directory::{self, Directory, Entry, Index, Release, Shown};
use crate::keys::{self, Keys, Roots};
use crate::manifest;
use crate::package::Package;
use crate::sealed::{Key, Sealed, worded};
use crate::trust::{self, Level};

const KEPT: &str = include_str!("samples_test.json");

pub const UNTIL: u64 = 2_000_000_000;
pub const ISSUED: u64 = 1_800_000_000;

#[derive(Serialize, Deserialize)]
pub struct Samples {
    pub roots: Roots,
    pub community: Key,
    pub next: Key,
    pub officials: Key,
    pub next_officials: Key,
    pub ed25519: Key,
    pub signed: BTreeMap<String, Sealed>,
}

pub const ED25519: [&str; 3] = ["list-ed25519", "index-ed25519", "listed-ed25519"];

pub static SAMPLES: LazyLock<Samples> = LazyLock::new(|| serde_json::from_str(KEPT).unwrap());

pub fn sample(name: &str) -> &'static Sealed {
    &SAMPLES.signed[name]
}

pub fn seal(name: &str) -> Vec<u8> {
    serde_json::to_vec(sample(name)).unwrap()
}

pub fn index(keys: &str, directory: &str) -> Vec<u8> {
    serde_json::to_vec(&Index {
        keys: sample(keys).clone(),
        directory: sample(directory).clone(),
    })
    .unwrap()
}

pub fn list(name: &str) -> Keys {
    keys::opened(sample(name), &SAMPLES.roots).unwrap()
}

pub fn package(id: &str, version: &str, app: &[u8]) -> Package {
    let manifest = format!(
        r#"{{"id":"{id}","name":"Kanban","version":"{version}","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[],"contributes":{{}}}}"#
    );
    Package::from_contents(BTreeMap::from([
        ("manifest.json".to_owned(), manifest.into_bytes()),
        ("app.js".to_owned(), app.to_vec()),
    ]))
    .unwrap()
}

pub fn entry(id: &str) -> Entry {
    Entry {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        description: Some("A board for tasks".to_owned()),
        author: "Ana".to_owned(),
        categories: vec!["planning".to_owned()],
        keywords: vec!["board".to_owned()],
        locales: BTreeMap::new(),
        versions: vec![release("1.0.0")],
    }
}

pub fn release(version: &str) -> Release {
    Release {
        version: version.to_owned(),
        on: "2026-12-24".to_owned(),
        api: "1.0.0".to_owned(),
        tisty: ">=1.0.0".to_owned(),
        platforms: ["windows", "macos", "linux"].map(str::to_owned).to_vec(),
        permissions: vec![Shown {
            id: "store.own".to_owned(),
            required: true,
        }],
        zip: "https://example.com/kanban.zip".to_owned(),
        sha256: "a".repeat(64),
        size: 100,
        print: "b".repeat(64),
    }
}

pub fn directory(issued: u64) -> Directory {
    Directory {
        issued,
        entries: vec![entry("kanban-board")],
        withdrawn: Vec::new(),
        abouts: None,
    }
}

struct Made {
    at: tempfile::TempDir,
}

impl Made {
    fn minisign(&self, args: &[&str]) {
        let done = Command::new("minisign")
            .current_dir(self.at.path())
            .args(args)
            .output()
            .unwrap();
        assert!(done.status.success(), "{done:?}");
    }

    fn key(&self, name: &str, more: &[&str]) -> Key {
        let public = format!("{name}.pub");
        self.minisign(&[&["-G", "-f", "-W"], more, &["-p", &public, "-s", name]].concat());
        let said = std::fs::read_to_string(self.at.path().join(public)).unwrap();
        Key::new(said.lines().nth(1).unwrap())
    }

    fn sealed(&self, by: &str, body: String) -> Sealed {
        std::fs::write(self.at.path().join("body"), &body).unwrap();
        self.minisign(&[
            "-S", "-s", by, "-m", "body", "-x", "body.sig", "-t", "sample",
        ]);
        Sealed {
            signature: std::fs::read_to_string(self.at.path().join("body.sig")).unwrap(),
            body,
        }
    }
}

#[test]
#[ignore = "makes new keys, signs every sample with them and throws them away"]
fn makes_the_samples() {
    let made = Made {
        at: tempfile::tempdir().unwrap(),
    };
    let [main, spare, community, next, officials, next_officials] = [
        "main",
        "spare",
        "community",
        "next",
        "officials",
        "next-officials",
    ]
    .map(|name| made.key(name, &[]));
    let ed25519 = made.key("ed25519", &["-E"]);
    let roots = Roots { main, spare };
    let mut signed = BTreeMap::new();
    let mut keep = |name: &str, by: &str, body: Option<String>| {
        signed.insert(name.to_owned(), made.sealed(by, body.unwrap()));
    };

    let first = Keys {
        serial: 1,
        until: UNTIL,
        community: Some(community.clone()),
        officials: None,
        revoked: Vec::new(),
        packages: Vec::new(),
    };
    let rotated = Keys {
        serial: 2,
        community: Some(next.clone()),
        revoked: vec![community.clone()],
        ..first.clone()
    };
    let naming = |key: &Key| Keys {
        serial: 3,
        community: Some(key.clone()),
        ..first.clone()
    };
    keep("list", "main", keys::to_sign(&roots.main, &first));
    keep("rotated", "spare", keys::to_sign(&roots.spare, &rotated));
    keep(
        "another-first",
        "main",
        keys::to_sign(
            &roots.main,
            &Keys {
                until: UNTIL + 1,
                ..first.clone()
            },
        ),
    );
    keep(
        "naming-a-root",
        "main",
        keys::to_sign(&roots.main, &naming(&roots.main)),
    );
    keep(
        "naming-ed25519",
        "main",
        keys::to_sign(&roots.main, &naming(&ed25519)),
    );
    keep(
        "naming-officials",
        "main",
        keys::to_sign(
            &roots.main,
            &Keys {
                serial: 5,
                officials: Some(officials.clone()),
                ..first.clone()
            },
        ),
    );
    keep(
        "officials-rotated",
        "main",
        keys::to_sign(
            &roots.main,
            &Keys {
                serial: 6,
                officials: Some(next_officials.clone()),
                revoked: vec![officials.clone()],
                ..first.clone()
            },
        ),
    );
    keep("list-ed25519", "ed25519", keys::to_sign(&ed25519, &first));
    keep("not-a-root", "next", keys::to_sign(&roots.main, &rotated));
    let mut later = serde_json::to_value(&first).unwrap();
    later["serial"] = 4.into();
    later["themes"] = serde_json::json!({ "key": "x" });
    keep(
        "later",
        "main",
        worded("tisty.plugin.keys.v1", &roots.main, later),
    );

    let sealing_at = |by: &Key, level: Level, id: &str, version: &str| {
        let package = package(id, version, b"x");
        let said = manifest::read(package.manifest()).unwrap();
        trust::to_sign(by, level, &said, &package)
    };
    let sealing = |by: &Key, level: Level, id: &str| sealing_at(by, level, id, "1.0.0");
    keep(
        "listed",
        "community",
        sealing(&community, Level::Listed, "kanban-board"),
    );
    keep(
        "reviewed",
        "community",
        sealing(&community, Level::Reviewed, "kanban-board"),
    );
    keep(
        "posing",
        "community",
        sealing(&community, Level::Reviewed, "brainsty"),
    );
    keep(
        "own-listed",
        "officials",
        sealing(&officials, Level::Listed, "brainsty"),
    );
    keep(
        "own",
        "officials",
        sealing(&officials, Level::Reviewed, "brainsty"),
    );
    keep(
        "own-far-ahead",
        "officials",
        sealing_at(&officials, Level::Reviewed, "brainsty", "99.0.0"),
    );
    keep(
        "own-far-behind",
        "officials",
        sealing_at(&officials, Level::Reviewed, "brainsty", "0.0.1"),
    );
    keep(
        "own-later",
        "officials",
        sealing(&officials, Level::Reviewed, "tisty-notes"),
    );
    keep(
        "own-over-another",
        "officials",
        sealing(&officials, Level::Reviewed, "kanban-board"),
    );
    keep(
        "own-sealed-again",
        "next-officials",
        sealing(&next_officials, Level::Reviewed, "brainsty"),
    );
    keep(
        "listed-ed25519",
        "ed25519",
        sealing(&ed25519, Level::Listed, "kanban-board"),
    );
    keep(
        "not-its-own",
        "next",
        sealing(&community, Level::Listed, "kanban-board"),
    );
    keep(
        "sealed-again",
        "next",
        sealing(&next, Level::Listed, "kanban-board"),
    );

    let indexed = |by: &Key, issued| directory::to_sign(by, &directory(issued));
    keep("index", "community", indexed(&community, ISSUED));
    keep(
        "index-later",
        "community",
        indexed(&community, ISSUED + 100),
    );
    keep(
        "index-of-2100",
        "community",
        indexed(&community, 4_102_444_800),
    );
    keep("index-again", "next", indexed(&next, ISSUED + 50));

    keep("index-ed25519", "ed25519", indexed(&ed25519, ISSUED));

    let samples = Samples {
        roots,
        community,
        next,
        officials,
        next_officials,
        ed25519,
        signed,
    };
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/samples_test.json");
    let mut said = serde_json::to_string_pretty(&samples).unwrap();
    said.push('\n');
    std::fs::write(at, said).unwrap();
}
