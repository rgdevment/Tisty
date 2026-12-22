#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};
use tisty_plugin::RESERVED_IDS;
use tisty_plugin::manifest::{self, Reach};
use tisty_plugin::package::{Package, REVIEW};
use tisty_plugin::record::{Grant, Installed, PACKAGES, RECORDS};
use tisty_plugin::trust::{Level, Provenance, reviewed};
use tisty_share_proto::identity::{Root, ShareKey};

pub const TEST_ROOT_SEED: [u8; 32] = [0x54; 32];

pub type Files = BTreeMap<String, Vec<u8>>;

pub struct Plugged {
    pub files: Files,
    pub record: Installed,
}

fn granted(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    }
}

pub fn review(files: &Files, root: [u8; 32]) -> Vec<u8> {
    let package = Package::from_contents(files.clone()).unwrap();
    let manifest = manifest::read(package.manifest()).unwrap();
    let share = ShareKey::from_bytes(&[2; 32]);
    let since = jiff::Timestamp::from_second(1_000).unwrap();
    let certificate = Root::from_bytes(&root).certify(&share.public(), since);
    let review = reviewed(&share, &certificate, Level::Reviewed, &manifest, &package).unwrap();
    serde_json::to_vec(&review).unwrap()
}

impl Plugged {
    pub fn new(
        id: &str,
        name: &str,
        provenance: Provenance,
        guides: &[(&str, &str)],
        documents: &[Value],
    ) -> Self {
        let permissions = match guides.is_empty() {
            true => json!([]),
            false => json!([{"id": "mcp.guide", "required": true, "why": "It explains itself."}]),
        };
        let manifest = json!({
            "id": id, "name": name, "version": "1.0.0", "api": "1.0.0",
            "description": "A board.",
            "author": {"name": "Ana", "url": "https://example.com"},
            "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
            "platforms": ["windows", "macos", "linux"], "permissions": permissions,
            "contributes": {}, "documents": documents,
        });
        let mut files: Files = guides
            .iter()
            .map(|(file, text)| ((*file).to_owned(), text.as_bytes().to_vec()))
            .collect();
        files.insert(
            "manifest.json".to_owned(),
            manifest.to_string().into_bytes(),
        );
        if RESERVED_IDS.contains(&id) {
            files.insert(REVIEW.to_owned(), review(&files, TEST_ROOT_SEED));
        }
        let mut one = Self {
            files,
            record: Installed {
                id: id.to_owned(),
                name: name.to_owned(),
                version: "1.0.0".to_owned(),
                api: "1.0.0".to_owned(),
                print: String::new(),
                provenance,
                declared: Vec::new(),
                granted: Vec::new(),
                guides: BTreeMap::new(),
                linked: Vec::new(),
                stated: tisty_plugin::runs::Stated::default(),
            },
        };
        if !guides.is_empty() {
            one.record.declared = vec![granted("mcp.guide")];
            one.record.granted = vec![granted("mcp.guide")];
        }
        one.recorded_as_it_is();
        one
    }

    pub fn recorded_as_it_is(&mut self) {
        let package = Package::from_contents(self.files.clone()).unwrap();
        self.record.print = package.print();
        self.record.guides = package
            .guides()
            .keys()
            .map(|file| (file.clone(), package.files()[file].clone()))
            .collect();
    }

    pub fn laid(&self, plugins: &Path) {
        self.laid_as(plugins, &self.record.id);
    }

    pub fn laid_as(&self, plugins: &Path, stem: &str) {
        let records = plugins.join(RECORDS);
        std::fs::create_dir_all(&records).unwrap();
        std::fs::write(
            records.join(format!("{stem}.json")),
            serde_json::to_vec(&self.record).unwrap(),
        )
        .unwrap();
        let package = plugins.join(PACKAGES).join(&self.record.id);
        let _ = std::fs::remove_dir_all(&package);
        std::fs::create_dir_all(&package).unwrap();
        for (file, bytes) in &self.files {
            std::fs::write(package.join(file), bytes).unwrap();
        }
    }
}
