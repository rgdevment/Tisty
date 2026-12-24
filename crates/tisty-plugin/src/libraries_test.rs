use serde_json::{Value, json};

use std::path::Path;

use super::*;
use crate::manifest::{self, Manifest};

const CODE: &[u8] = b"export default 1;";

const TABLE: &[Library] = &[
    Library {
        named: "mermaid@11",
        table: "# mermaid 11.4.0\n56332e0a55734bc2b73df56a2df8635ed5c5b24b6d7a456b41de7cab9a2f3814  mermaid.min.js\n",
        fence: Some("mermaid"),
    },
    Library {
        named: "katex@0",
        table: "# katex 0.19.1\n56332e0a55734bc2b73df56a2df8635ed5c5b24b6d7a456b41de7cab9a2f3814  katex.min.js\n",
        fence: None,
    },
];

fn asking(required: bool) -> Value {
    json!({"id": PERMISSION, "why": "It carries them.", "required": required})
}

fn made(extra: Value, permissions: Vec<Value>) -> Value {
    let mut manifest = json!({
        "id": "kanban-board", "name": "Kanban", "version": "1.0.0", "api": "1.0.0",
        "description": "A board.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"], "permissions": permissions, "contributes": {},
    });
    for (key, value) in extra.as_object().unwrap() {
        manifest[key] = value.clone();
    }
    manifest
}

fn read_in(extra: Value, permissions: Vec<Value>) -> Result<Manifest, Refusal> {
    manifest::read_with(made(extra, permissions).to_string().as_bytes(), TABLE)
}

fn bundling(entries: Value) -> Result<Manifest, Refusal> {
    read_in(json!({"bundles": entries}), vec![asking(true)])
}

fn drawing() -> Vec<Value> {
    vec![json!({"id": "ui.blocks", "why": "It draws them.", "required": true})]
}

fn drawn(mut extra: Value) -> Value {
    extra["contributes"] = json!({
        "blocks": [{"language": "mermaid", "title": "Diagram", "entry": "block.html"}]
    });
    extra
}

fn carrying(entries: Value) -> Result<Manifest, Refusal> {
    let mut asked = drawing();
    asked.push(asking(true));
    read_in(drawn(json!({"bundles": entries})), asked)
}

fn marked() -> Value {
    json!({"name": "marked", "version": "4.3.0", "license": "MIT"})
}

fn unfitting(field: &'static str) -> Refusal {
    Refusal::Unfitting {
        id: PERMISSION.to_owned(),
        field,
    }
}

#[test]
fn a_declared_shared_library_is_kept() {
    let manifest = read_in(drawn(json!({"uses": ["mermaid@11", "katex@0"]})), drawing()).unwrap();

    assert_eq!(manifest.uses, ["mermaid@11", "katex@0"]);
    assert!(manifest.bundles.is_empty());
}

#[test]
fn a_manifest_without_uses_and_bundles_has_none() {
    let manifest = read_in(json!({}), vec![]).unwrap();

    assert!(manifest.uses.is_empty());
    assert!(manifest.bundles.is_empty());
}

#[test]
fn a_library_tisty_does_not_bring_is_refused() {
    for named in ["mermaid@10", "mermaid", "d3@7", "Mermaid@11"] {
        assert_eq!(
            read_in(json!({"uses": [named]}), vec![]),
            Err(Refusal::UnknownLibrary(named.to_owned())),
            "{named:?}"
        );
    }
}

#[test]
fn a_library_declared_twice_is_refused() {
    assert_eq!(
        read_in(json!({"uses": ["mermaid@11", "mermaid@11"]}), vec![]),
        Err(Refusal::Repeated("mermaid@11".to_owned()))
    );
}

#[test]
fn more_than_twenty_uses_are_refused() {
    let many: Vec<String> = (0..21).map(|_| "mermaid@11".to_owned()).collect();

    assert_eq!(
        read_in(json!({"uses": many}), vec![]),
        Err(Refusal::BadField("uses"))
    );
}

#[test]
fn mermaid_is_the_one_library_tisty_brings_and_only_by_its_major() {
    let reading = |named: &str| {
        manifest::read(
            made(drawn(json!({"uses": [named]})), drawing())
                .to_string()
                .as_bytes(),
        )
        .map(|manifest| manifest.uses)
    };

    assert_eq!(reading("mermaid@12"), Ok(vec!["mermaid@12".to_owned()]));
    for other in ["mermaid@11", "mermaid@13", "mermaid", "react@19"] {
        assert_eq!(
            reading(other),
            Err(Refusal::UnknownLibrary(other.to_owned()))
        );
    }
}

#[test]
fn every_table_tisty_ships_says_its_version_and_a_print_for_each_plain_file() {
    for library in SHARED {
        let (first, files) = library.table.split_once('\n').unwrap();
        let version = first
            .strip_prefix(&format!("# {} ", library.package()))
            .unwrap();
        let major = Version::parse(version).unwrap().major;
        assert_eq!(library.named, format!("{}@{major}", library.package()));
        assert!(library.print_of("library.js").is_some());
        for line in files.lines() {
            let (print, file) = line.split_once("  ").unwrap();
            assert_eq!(print.len(), 64, "{line}");
            assert!(print.bytes().all(|one| one.is_ascii_hexdigit()), "{line}");
            assert!(
                file.bytes()
                    .all(|one| one.is_ascii_alphanumeric() || b"-_.".contains(&one)),
                "{line}"
            );
        }
    }
}

#[test]
fn bundling_with_the_permission_is_kept_as_said() {
    let manifest = bundling(json!([
        marked(),
        {"name": "@scope/pack", "version": "1.2.3", "license": "BSD-3-Clause"}
    ]))
    .unwrap();

    assert_eq!(
        manifest.bundles,
        [
            Bundled {
                name: "marked".to_owned(),
                version: Version::new(4, 3, 0),
                license: "MIT".to_owned(),
                modified: false,
            },
            Bundled {
                name: "@scope/pack".to_owned(),
                version: Version::new(1, 2, 3),
                license: "BSD-3-Clause".to_owned(),
                modified: false,
            },
        ]
    );
}

#[test]
fn bundling_without_asking_for_the_permission_is_refused() {
    assert_eq!(
        read_in(json!({"bundles": [marked()]}), vec![]),
        Err(Refusal::BundlesUnasked)
    );
}

#[test]
fn asking_for_the_permission_without_bundling_is_unfitting() {
    assert_eq!(
        read_in(json!({}), vec![asking(true)]),
        Err(unfitting("bundles"))
    );
    assert_eq!(bundling(json!([])), Err(unfitting("bundles")));
}

#[test]
fn asking_for_the_permission_as_optional_is_unfitting() {
    assert_eq!(
        read_in(json!({"bundles": [marked()]}), vec![asking(false)]),
        Err(unfitting("required"))
    );
}

#[test]
fn who_draws_the_blocks_of_a_library_is_lent_it_and_never_carries_it() {
    for version in ["11.0.0", "10.9.1", "1.0.0"] {
        assert_eq!(
            carrying(json!([{"name": "mermaid", "version": version, "license": "MIT"}])),
            Err(Refusal::BundlesShared("mermaid".to_owned())),
            "{version}"
        );
    }
}

#[test]
fn who_does_not_draw_the_blocks_of_a_library_carries_it_and_is_not_lent_it() {
    let own = json!([{"name": "mermaid", "version": "11.4.0", "license": "MIT"}]);
    assert_eq!(bundling(own).unwrap().bundles[0].name, "mermaid");

    let mut other = json!({"uses": ["mermaid@11"]});
    let refused = Err(Refusal::NotLent {
        library: "mermaid@11",
        fence: "mermaid",
    });
    assert_eq!(read_in(other.clone(), vec![]), refused);
    other["contributes"] = json!({
        "blocks": [{"language": "kanban-board:board", "title": "Board", "entry": "block.html"}]
    });
    assert_eq!(read_in(other, drawing()), refused);
}

#[test]
fn a_library_lent_for_no_fence_goes_to_anyone_and_nobody_carries_it() {
    assert!(read_in(json!({"uses": ["katex@0"]}), vec![]).is_ok());
    assert_eq!(
        bundling(json!([{"name": "katex", "version": "0.19.1", "license": "MIT"}])),
        Err(Refusal::BundlesShared("katex".to_owned()))
    );
}

#[test]
fn a_bundled_library_with_a_bad_name_is_refused() {
    for name in [
        "", " a", "a b", "A/b", "@scope", "@/x", "@scope/", "../x", "-a", ".a", "a/b", "a\u{7}",
    ] {
        assert_eq!(
            bundling(json!([{"name": name, "version": "1.0.0", "license": "MIT"}])),
            Err(Refusal::BadField("bundles.name")),
            "{name:?}"
        );
    }
    let long = "n".repeat(215);
    assert_eq!(
        bundling(json!([{"name": long, "version": "1.0.0", "license": "MIT"}])),
        Err(Refusal::BadField("bundles.name"))
    );
}

#[test]
fn a_bundled_library_with_a_bad_version_is_refused() {
    for version in ["1.0", "v1.0.0", "x", ""] {
        assert_eq!(
            bundling(json!([{"name": "marked", "version": version, "license": "MIT"}])),
            Err(Refusal::BadField("bundles.version")),
            "{version:?}"
        );
    }
}

#[test]
fn a_bundled_library_with_a_license_that_does_not_fit_is_refused() {
    assert_eq!(
        bundling(json!([{"name": "marked", "version": "1.0.0", "license": "Zlib"}])),
        Err(Refusal::BadLicense("Zlib".to_owned()))
    );
}

#[test]
fn a_bundled_library_missing_a_field_is_refused_naming_it() {
    for field in ["name", "version", "license"] {
        let mut one = marked();
        one.as_object_mut().unwrap().remove(field);
        assert_eq!(
            bundling(json!([one])),
            Err(Refusal::MissingField(format!("bundles.{field}"))),
            "{field}"
        );
    }
}

#[test]
fn a_bundled_library_with_a_field_tisty_does_not_know_is_unreadable() {
    let mut one = marked();
    one["homepage"] = json!("https://example.com");

    assert!(matches!(
        read_in(json!({"bundles": [one]}), vec![asking(true)]),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn the_same_package_in_two_versions_passes_and_in_one_version_twice_is_refused() {
    let two = json!([
        {"name": "marked", "version": "4.3.0", "license": "MIT"},
        {"name": "marked", "version": "5.0.0", "license": "MIT"}
    ]);
    assert_eq!(bundling(two).unwrap().bundles.len(), 2);

    assert_eq!(
        bundling(json!([marked(), marked()])),
        Err(Refusal::Repeated("marked".to_owned()))
    );
}

#[test]
fn more_than_two_hundred_bundled_libraries_are_refused() {
    let many: Vec<Value> = (0..201)
        .map(|n| json!({"name": format!("lib-{n}"), "version": "1.0.0", "license": "MIT"}))
        .collect();

    assert_eq!(bundling(json!(many)), Err(Refusal::BadField("bundles")));
}

#[test]
fn a_shared_library_modified_may_be_bundled() {
    let manifest = bundling(json!([
        {"name": "mermaid", "version": "11.4.0", "license": "MIT", "modified": true}
    ]))
    .unwrap();

    assert_eq!(manifest.bundles.len(), 1);
    assert!(manifest.bundles[0].modified);
}

#[test]
fn a_shared_library_not_modified_or_with_modified_false_is_still_refused() {
    for one in [
        json!({"name": "mermaid", "version": "11.4.0", "license": "MIT"}),
        json!({"name": "mermaid", "version": "11.4.0", "license": "MIT", "modified": false}),
    ] {
        assert_eq!(
            carrying(json!([one])),
            Err(Refusal::BundlesShared("mermaid".to_owned()))
        );
    }
}

#[test]
fn modified_without_the_permission_is_refused_as_unasked() {
    let one = json!({"name": "mermaid", "version": "11.4.0", "license": "MIT", "modified": true});

    assert_eq!(
        read_in(json!({"bundles": [one]}), vec![]),
        Err(Refusal::BundlesUnasked)
    );
}

#[test]
fn a_modified_library_keeps_the_licence_and_version_rules() {
    assert_eq!(
        bundling(json!([
            {"name": "mermaid", "version": "11.4.0", "license": "Zlib", "modified": true}
        ])),
        Err(Refusal::BadLicense("Zlib".to_owned()))
    );
    assert_eq!(
        bundling(json!([
            {"name": "mermaid", "version": "11", "license": "MIT", "modified": true}
        ])),
        Err(Refusal::BadField("bundles.version"))
    );
    assert_eq!(
        read_in(
            json!({"bundles": [
                {"name": "mermaid", "version": "11.4.0", "license": "MIT", "modified": true}
            ]}),
            vec![asking(false)]
        ),
        Err(unfitting("required"))
    );
}

#[test]
fn a_plugin_may_use_one_shared_library_and_bundle_another_modified() {
    let manifest = read_in(
        json!({
            "uses": ["katex@0"],
            "bundles": [
                {"name": "mermaid", "version": "11.4.0", "license": "MIT", "modified": true}
            ]
        }),
        vec![asking(true)],
    )
    .unwrap();

    assert_eq!(manifest.uses, ["katex@0"]);
    assert_eq!(manifest.bundles[0].name, "mermaid");
    assert!(manifest.bundles[0].modified);
}

fn copied(root: &Path, shared: &[Library], named: &str, file: &str) -> Option<Vec<u8>> {
    copy(|at| std::fs::read(root.join(at)).ok(), shared, named, file)
}

fn folder(file: &str, bytes: &[u8]) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("mermaid@11")).unwrap();
    std::fs::write(root.path().join("mermaid@11").join(file), bytes).unwrap();
    root
}

#[test]
fn a_copy_is_the_bytes_when_the_table_names_library_and_file_and_the_hash_matches() {
    let root = folder("mermaid.min.js", CODE);

    assert_eq!(
        copied(root.path(), TABLE, "mermaid@11", "mermaid.min.js"),
        Some(CODE.to_vec())
    );
}

#[test]
fn a_copy_is_nothing_for_a_library_or_file_the_table_does_not_name() {
    let root = folder("mermaid.min.js", CODE);
    std::fs::write(root.path().join("mermaid@11").join("extra.js"), CODE).unwrap();

    assert_eq!(copied(root.path(), TABLE, "d3@7", "mermaid.min.js"), None);
    assert_eq!(copied(root.path(), TABLE, "mermaid@11", "extra.js"), None);
    assert_eq!(
        copied(root.path(), &[], "mermaid@11", "mermaid.min.js"),
        None
    );
}

#[test]
fn a_copy_is_nothing_when_the_file_is_not_on_disk() {
    let root = tempfile::tempdir().unwrap();

    assert_eq!(
        copied(root.path(), TABLE, "mermaid@11", "mermaid.min.js"),
        None
    );
}

#[test]
fn a_tampered_copy_is_nothing() {
    let root = folder("mermaid.min.js", b"export default 2;");

    assert_eq!(
        copied(root.path(), TABLE, "mermaid@11", "mermaid.min.js"),
        None
    );
}

#[test]
fn a_path_climbing_out_of_the_library_is_nothing() {
    let root = folder("mermaid.min.js", CODE);
    std::fs::write(root.path().join("secret.js"), CODE).unwrap();

    for file in ["../secret.js", "../../secret.js", "..\\secret.js"] {
        assert_eq!(
            copied(root.path(), TABLE, "mermaid@11", file),
            None,
            "{file}"
        );
    }
}

#[test]
fn a_used_library_too_long_or_not_plain_is_refused_without_repeating_it() {
    for named in ["", "mermaid@11\u{202e}", &"x".repeat(LONGEST_NAME + 1)] {
        assert_eq!(
            read_in(json!({ "uses": [named] }), Vec::new()),
            Err(Refusal::BadField("uses")),
            "{named:?}"
        );
    }
}
