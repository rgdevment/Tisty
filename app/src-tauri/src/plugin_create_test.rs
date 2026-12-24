use std::collections::BTreeMap;
use std::path::Path;

use serde_json::json;
use tisty_markdown::diagrams::{self, Seek};
use tisty_plugin::manifest::Reach;
use tisty_plugin::package::Package;
use tisty_plugin::record::{Grant, Installed, PACKAGES};
use tisty_plugin::trust::Provenance;

use super::*;

const SOURCE: &str = "a\nb\n";

fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    }
}

fn installed(cache: &Path, language: &str, granted: &[&str]) -> Installed {
    let manifest = json!({
        "id": "demo", "name": "Demo", "version": "1.0.0", "api": "1.0.0",
        "description": "Draws.", "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/demo", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"],
        "permissions": [{"id": "ui.blocks", "why": "It draws.", "required": true}],
        "contributes": {
            "blocks": [{"language": language, "title": "T", "entry": "block.html"}],
            "create": [{
                "id": "chart", "title": "Chart", "language": language,
                "starts": [{"id": "blank", "title": "Blank", "source": "starts/x.mmd"}]
            }]
        }
    });
    let files = BTreeMap::from([
        (
            "manifest.json".to_owned(),
            manifest.to_string().into_bytes(),
        ),
        ("block.html".to_owned(), b"<p>block</p>".to_vec()),
        ("starts/x.mmd".to_owned(), b"a\r\nb".to_vec()),
        ("starts/x.es.mmd".to_owned(), b"uno\n".to_vec()),
    ]);
    let folder = cache.join(PACKAGES).join("demo");
    for (name, bytes) in &files {
        let path = folder.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    let granted: Vec<Grant> = granted.iter().map(|one| grant(one)).collect();
    Installed {
        id: "demo".to_owned(),
        name: "Demo".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: Package::from_contents(files).unwrap().print(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

#[test]
fn a_start_is_given_as_its_source_and_as_the_block_that_holds_it() {
    let cache = tempfile::tempdir().unwrap();
    let record = installed(cache.path(), "demo:a", &[BLOCKS]);

    let said = started(cache.path(), &record, false, ("chart", "blank"), "en");
    let spoken = started(cache.path(), &record, false, ("chart", "blank"), "es");

    assert_eq!(
        said,
        Some(Started {
            source: SOURCE.to_owned(),
            fence: format!("```demo:a\n{SOURCE}```"),
        })
    );
    assert_eq!(spoken.unwrap().source, "uno\n");
}

#[test]
fn nothing_starts_without_ui_blocks_or_for_what_the_plugin_does_not_offer() {
    let cache = tempfile::tempdir().unwrap();
    let record = installed(cache.path(), "demo:a", &[BLOCKS]);

    for asked in [("other", "blank"), ("chart", "other")] {
        assert_eq!(
            started(cache.path(), &record, false, asked, "en"),
            None,
            "{asked:?}"
        );
    }
    let without = installed(cache.path(), "demo:a", &["docs.read"]);
    assert_eq!(
        started(cache.path(), &without, false, ("chart", "blank"), "en"),
        None
    );
}

#[test]
fn a_package_that_changed_since_it_was_approved_starts_nothing() {
    let cache = tempfile::tempdir().unwrap();
    let record = installed(cache.path(), "demo:a", &[BLOCKS]);
    std::fs::write(cache.path().join(PACKAGES).join("demo/starts/x.mmd"), "z\n").unwrap();

    assert_eq!(
        started(cache.path(), &record, false, ("chart", "blank"), "en"),
        None
    );
}

#[test]
fn mermaid_starts_only_for_the_plugin_that_draws_it() {
    let cache = tempfile::tempdir().unwrap();
    let record = installed(cache.path(), "mermaid", &[BLOCKS]);

    assert_eq!(
        started(cache.path(), &record, false, ("chart", "blank"), "en"),
        None
    );
    let drawn = started(cache.path(), &record, true, ("chart", "blank"), "en");
    assert_eq!(drawn.unwrap().fence, format!("```mermaid\n{SOURCE}```"));
}

#[test]
fn a_source_that_holds_backticks_is_read_back_as_one_block_with_exactly_that_source() {
    for source in [
        "a\n",
        "```\n",
        "```\nstill inside\n```\n",
        "```demo\nnested\n```\n",
        "a ``` b\n",
        "`````\n```\n",
        "\n\na\n",
    ] {
        let body = format!("# T\n\n{}\n\nafter\n", create::fenced("demo", source));

        let found = diagrams::sought_in(&body, Seek::Fence("demo"));

        let said: Vec<&str> = found.iter().map(|one| one.source.as_str()).collect();
        assert_eq!(said, [source], "{body}");
        assert_eq!(tisty_markdown::read(&body).blocks().len(), 3, "{body}");
    }
}
