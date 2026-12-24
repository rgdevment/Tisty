use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::manifest;
use crate::trust::Provenance;
use crate::{Admission, admit};

fn a_start(id: &str, source: &str) -> Value {
    json!({"id": id, "title": "Blank", "source": source})
}

fn a_create(id: &str, language: &str, starts: Vec<Value>) -> Value {
    json!({"id": id, "title": "New drawing", "language": language, "starts": starts})
}

fn one_create() -> Value {
    a_create(
        "chart",
        "kanban-board:board",
        vec![a_start("blank", "starts/x.mmd")],
    )
}

fn manifest_bytes(creates: &[Value]) -> Vec<u8> {
    json!({
        "id": "kanban-board", "name": "Board", "version": "1.0.0", "api": "1.0.0",
        "description": "A board.", "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"],
        "permissions": [{"id": "ui.blocks", "why": "It draws.", "required": true}],
        "contributes": {
            "blocks": [{"language": "kanban-board:board", "title": "Board", "entry": "block.html"}],
            "create": creates
        }
    })
    .to_string()
    .into_bytes()
}

fn read_creates(creates: &[Value]) -> Result<Vec<Create>, Refusal> {
    manifest::read(&manifest_bytes(creates)).map(|one| one.contributes.create)
}

fn packed(files: &[(&str, &[u8])]) -> Package {
    let mut all = BTreeMap::from([
        ("manifest.json".to_owned(), manifest_bytes(&[one_create()])),
        ("block.html".to_owned(), b"<p>".to_vec()),
    ]);
    for (path, bytes) in files {
        all.insert((*path).to_owned(), bytes.to_vec());
    }
    Package::from_contents(all).unwrap()
}

fn admitted(files: &[(&str, &[u8])]) -> Result<Admission, Refusal> {
    admit(&packed(files), Provenance::Loose)
}

fn refused_start(files: &[(&str, &[u8])]) -> (String, &'static str) {
    match admitted(files) {
        Err(Refusal::BadStart { file, why }) => (file, why),
        other => panic!("{other:?}"),
    }
}

fn said_of(files: &[(&str, &[u8])], create: &str, start: &str, tongue: &str) -> Option<String> {
    let package = packed(files);
    let manifest = manifest::read(package.manifest()).unwrap();
    source_of(&manifest, package.starts(), create, start, tongue)
}

fn why_of(creates: &[Value]) -> (&'static str, &'static str) {
    match read_creates(creates) {
        Err(Refusal::BadContribution { kind, why, .. }) => (kind, why),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_create_is_read_with_its_block_its_folder_and_its_starts() {
    let mut said = one_create();
    said["folder"] = json!({"title": "Charts", "icon": "shapes", "hue": "purple"});

    let read = read_creates(&[said]).unwrap();

    assert_eq!(read[0].language, "kanban-board:board");
    let home = read[0].folder.as_ref().unwrap();
    assert_eq!(home.title, "Charts");
    assert_eq!(home.icon.as_deref(), Some("shapes"));
    assert_eq!(home.hue.as_deref(), Some("purple"));
    assert_eq!(read[0].starts[0].source, "starts/x.mmd");
}

#[test]
fn a_create_writes_only_a_block_the_plugin_declares() {
    let said = a_create(
        "chart",
        "kanban-board:other",
        vec![a_start("blank", "starts/x.mmd")],
    );

    assert_eq!(
        why_of(&[said]),
        ("create", "it writes a block the plugin does not declare")
    );
}

#[test]
fn a_create_needs_at_least_one_start() {
    assert_eq!(
        why_of(&[a_create("chart", "kanban-board:board", Vec::new())]),
        ("create", "it has nothing to start from")
    );
}

#[test]
fn more_creates_or_starts_than_allowed_are_refused() {
    let creates: Vec<Value> = (0..=MOST)
        .map(|n| {
            a_create(
                &format!("c{n}"),
                "kanban-board:board",
                vec![a_start("blank", "starts/x.mmd")],
            )
        })
        .collect();
    let starts: Vec<Value> = (0..=MOST_STARTS)
        .map(|n| a_start(&format!("s{n}"), "starts/x.mmd"))
        .collect();

    assert!(read_creates(&creates[..MOST]).is_ok());
    assert!(matches!(
        read_creates(&creates),
        Err(Refusal::TooManyContributions {
            kind: "create",
            most: MOST
        })
    ));
    assert!(
        read_creates(&[a_create(
            "chart",
            "kanban-board:board",
            starts[..MOST_STARTS].to_vec()
        )])
        .is_ok()
    );
    assert!(matches!(
        read_creates(&[a_create("chart", "kanban-board:board", starts)]),
        Err(Refusal::TooManyContributions {
            kind: "starts",
            most: MOST_STARTS
        })
    ));
}

#[test]
fn a_repeated_id_is_refused_among_creates_and_among_starts() {
    let twice = vec![
        a_start("blank", "starts/x.mmd"),
        a_start("blank", "starts/y.mmd"),
    ];

    assert_eq!(
        why_of(&[one_create(), one_create()]),
        ("create", "it is declared twice")
    );
    assert_eq!(
        why_of(&[a_create("chart", "kanban-board:board", twice)]),
        ("starts", "it is declared twice")
    );
}

#[test]
fn an_unknown_field_of_a_create_its_folder_or_a_start_is_unreadable() {
    let mut create = one_create();
    create["icon"] = json!("grid");
    let mut folder = one_create();
    folder["folder"] = json!({"title": "Charts", "colour": "red"});
    let mut start = one_create();
    start["starts"][0]["hint"] = json!("x");

    for said in [create, folder, start] {
        assert!(
            matches!(
                read_creates(std::slice::from_ref(&said)),
                Err(Refusal::Unreadable(_))
            ),
            "{said}"
        );
    }
}

#[test]
fn a_folder_whose_icon_or_hue_is_not_one_of_tisty_s_is_refused() {
    for field in ["icon", "hue"] {
        for said_as in ["Not A Name", "unicorn-of-mine"] {
            let mut said = one_create();
            said["folder"] = json!({"title": "Charts"});
            said["folder"][field] = json!(said_as);

            assert_eq!(
                why_of(&[said]),
                ("create", "its folder's icon or hue is not one of Tisty's")
            );
        }
    }
}

#[test]
fn every_icon_and_hue_of_tisty_is_one_a_folder_takes() {
    for icon in tisty_markdown::vocab::ICONS {
        let mut said = one_create();
        said["folder"] = json!({"title": "Charts", "icon": icon});
        assert!(read_creates(&[said]).is_ok(), "{icon}");
    }
    for hue in tisty_markdown::vocab::HUES {
        let mut said = one_create();
        said["folder"] = json!({"title": "Charts", "hue": hue});
        assert!(read_creates(&[said]).is_ok(), "{hue}");
    }
}

#[test]
fn a_source_sits_right_under_starts_with_a_plain_name() {
    for source in [
        "../x.mmd",
        "starts/../x.mmd",
        "starts/a/b.mmd",
        "starts/A.mmd",
        "starts/x",
        "starts/x.es.mmd",
        "/starts/x.mmd",
        "C:/starts/x.mmd",
        "starts\\x.mmd",
        "other/x.mmd",
    ] {
        let said = a_create(
            "chart",
            "kanban-board:board",
            vec![a_start("blank", source)],
        );

        assert_eq!(
            why_of(&[said]),
            (
                "starts",
                "its source is not a file of the package, right under starts/"
            ),
            "{source}"
        );
    }
}

#[test]
fn a_package_that_carries_its_starts_is_admitted() {
    let longest = vec![b'a'; LONGEST_START];

    assert!(admitted(&[("starts/x.mmd", b"graph TD\n")]).is_ok());
    assert!(admitted(&[("starts/x.mmd", &longest)]).is_ok());
}

#[test]
fn a_start_the_package_does_not_carry_is_refused_even_with_its_translation() {
    for files in [Vec::new(), vec![("starts/x.es.mmd", b"hola\n".as_slice())]] {
        assert!(matches!(
            admitted(&files),
            Err(Refusal::EntryMissing(file)) if file == "starts/x.mmd"
        ));
    }
}

#[test]
fn a_start_that_cannot_be_written_into_a_document_is_refused_in_any_language() {
    let long = vec![b'a'; LONGEST_START + 1];
    let cases: [(&[u8], &str); 7] = [
        (&[0xff, 0xfe], "not UTF-8"),
        ("a\u{202e}b".as_bytes(), "control or hidden characters"),
        ("a\u{200b}b".as_bytes(), "control or hidden characters"),
        (b"a\x01b", "control or hidden characters"),
        (&long, "too long"),
        (b"", "empty"),
        (b" \r\n\t\n", "empty"),
    ];
    for (bytes, why) in cases {
        assert_eq!(
            refused_start(&[("starts/x.mmd", bytes)]),
            ("starts/x.mmd".to_owned(), why)
        );
        assert_eq!(
            refused_start(&[("starts/x.mmd", b"a\n"), ("starts/x.es.mmd", bytes)]),
            ("starts/x.es.mmd".to_owned(), why)
        );
    }
}

#[test]
fn a_start_is_given_in_the_persons_language_and_else_as_the_base_file() {
    let files: [(&str, &[u8]); 2] = [("starts/x.mmd", b"hello\n"), ("starts/x.es.mmd", b"hola\n")];

    for (tongue, said) in [
        ("es", "hola\n"),
        ("en", "hello\n"),
        ("fr", "hello\n"),
        ("de", "hello\n"),
    ] {
        assert_eq!(
            said_of(&files, "chart", "blank", tongue).as_deref(),
            Some(said),
            "{tongue}"
        );
    }
    assert_eq!(said_of(&files, "other", "blank", "en"), None);
    assert_eq!(said_of(&files, "chart", "other", "en"), None);
}

#[test]
fn line_ends_become_newlines_and_exactly_one_closes_the_source() {
    for (bytes, said) in [
        (b"a\r\nb\rc".as_slice(), "a\nb\nc\n"),
        (b"a\n\n\n", "a\n"),
        (b"a\r\n\r\n", "a\n"),
        (b"\n\ta  ", "\n\ta  \n"),
    ] {
        assert_eq!(
            said_of(&[("starts/x.mmd", bytes)], "chart", "blank", "en").as_deref(),
            Some(said)
        );
    }
}

#[test]
fn a_fence_is_longer_than_any_run_of_backticks_it_holds() {
    for (source, fence) in [
        ("a\n", "```"),
        ("a ` b\n", "```"),
        ("```\n", "````"),
        ("a `````x\n", "``````"),
    ] {
        assert_eq!(
            fenced("kanban-board:board", source),
            format!("{fence}kanban-board:board\n{source}{fence}")
        );
    }
}

#[test]
fn a_folder_title_over_forty_characters_or_with_a_slash_is_refused() {
    let titled = |title: &str| {
        let mut said = one_create();
        said["folder"] = json!({"title": title});
        said
    };

    assert!(read_creates(&[titled(&"x".repeat(LONGEST_FOLDER))]).is_ok());
    for title in ["x".repeat(LONGEST_FOLDER + 1), "a/b".to_owned()] {
        assert_eq!(
            why_of(&[titled(&title)]),
            (
                "create",
                "its folder's title is over 40 characters or has a slash"
            ),
            "{title}"
        );
    }
}

#[test]
fn a_folder_title_is_held_to_the_length_of_a_folder_name() {
    assert_eq!(LONGEST_FOLDER, tisty_core::model::FOLDER_NAME_AT_MOST);
}
