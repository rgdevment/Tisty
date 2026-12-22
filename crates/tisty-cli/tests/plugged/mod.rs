#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};
use tisty_plugin::RESERVED_IDS;
use tisty_plugin::manifest::Reach;
use tisty_plugin::package::Package;
use tisty_plugin::record::{Grant, Installed, PACKAGES, RECORDS};
use tisty_plugin::trust::Provenance;

pub type Files = BTreeMap<String, Vec<u8>>;

pub struct Plugged {
    pub files: Files,
    pub record: Installed,
    official: Option<String>,
}

fn granted(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    }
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
        let mut one = Self {
            files,
            record: Installed {
                id: id.to_owned(),
                name: name.to_owned(),
                version: "1.0.0".to_owned(),
                api: "1.0.0".to_owned(),
                print: String::new(),
                provenance,
                sealed_by: None,
                declared: Vec::new(),
                granted: Vec::new(),
                guides: BTreeMap::new(),
                linked: Vec::new(),
                stated: tisty_plugin::runs::Stated::default(),
            },
            official: None,
        };
        if !guides.is_empty() {
            one.record.declared = vec![granted("mcp.guide")];
            one.record.granted = vec![granted("mcp.guide")];
        }
        one.recorded_as_it_is();
        one.official = RESERVED_IDS.contains(&id).then(|| one.record.print.clone());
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

    pub fn unknown_to_the_build(mut self) -> Self {
        self.official = None;
        self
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
        let built_with: Vec<(&str, &str)> = self
            .official
            .iter()
            .map(|print| (&*self.record.id, &**print))
            .collect();
        std::fs::write(
            plugins.join("officials-of-a-test.json"),
            serde_json::to_vec(&built_with).unwrap(),
        )
        .unwrap();
    }
}
