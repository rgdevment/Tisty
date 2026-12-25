use std::collections::BTreeMap;

use super::*;
use crate::manifest;
use crate::trust::Provenance;
use crate::{Admission, admit};

const MANIFEST: &str = r#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
"description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
"permissions":[{"id":"ui.views","why":"It needs it.","required":true},{"id":"ui.commands","why":"It needs it.","required":true}],
"contributes":{"views":[{"id":"board","title":"Board","icon":"kanban","entry":"board.html"}],
"commands":[{"id":"sort","title":"Sort"}]},
"documents":[{"kind":"kanban-board/minutes","marker":{"field":"kind","value":"kanban-board/minutes"},
"madeBy":"person","write":{"mode":"free","signed":false,"rewrite":"yes","attach":false}}]}"#;

fn contents(locales: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), MANIFEST.as_bytes().to_vec());
    all.insert("board.html".to_owned(), b"<p>".to_vec());
    all.insert("index.html".to_owned(), b"<p>".to_vec());
    for (path, text) in locales {
        all.insert((*path).to_owned(), text.as_bytes().to_vec());
    }
    all
}

fn admitted(locales: &[(&str, &str)]) -> Result<Admission, Refusal> {
    let package = Package::from_contents(contents(locales)).unwrap();
    admit(&package, Provenance::Loose)
}

fn refused_why(locales: &[(&str, &str)]) -> &'static str {
    match admitted(locales) {
        Err(Refusal::BadLocale { why, .. }) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_plugin_is_named_in_the_tongue_asked_for_else_in_english_else_as_its_manifest_says() {
    let said = |name: Option<&str>| Said {
        name: name.map(str::to_owned),
        ..Said::default()
    };
    let mut locales = Locales::new();
    assert_eq!(named(&locales, "Board", "es"), "Board");

    locales.insert("en".to_owned(), said(Some("Kanban")));
    assert_eq!(named(&locales, "Board", "es"), "Kanban");

    locales.insert("es".to_owned(), said(Some("Tablero")));
    assert_eq!(named(&locales, "Board", "es"), "Tablero");
    assert_eq!(named(&locales, "Board", "fr"), "Kanban");

    locales.insert("es".to_owned(), said(None));
    assert_eq!(named(&locales, "Board", "es"), "Kanban");
}

#[test]
fn a_package_without_locales_has_none() {
    assert!(admitted(&[]).unwrap().locales().is_empty());
}

#[test]
fn each_language_tisty_speaks_is_read_with_its_name_and_titles() {
    let admission = admitted(&[
        (
            "locales/es.json",
            r#"{"name":"Tablero","views":{"board":"Tablero"},"commands":{"sort":"Ordenar"}}"#,
        ),
        (
            "locales/fr.json",
            r#"{"name":"Tableau","description":"Un tableau."}"#,
        ),
    ])
    .unwrap();

    let es = &admission.locales()["es"];
    assert_eq!(es.name.as_deref(), Some("Tablero"));
    assert_eq!(es.views["board"], "Tablero");
    assert_eq!(es.commands["sort"], "Ordenar");
    assert_eq!(
        admission.locales()["fr"].description.as_deref(),
        Some("Un tableau.")
    );
    assert_eq!(admission.locales().len(), 2);
}

#[test]
fn a_file_of_a_language_tisty_does_not_speak_is_left_to_the_plugin() {
    let admission = admitted(&[
        ("locales/de.json", "not json"),
        ("locales/es/app.json", "{}"),
    ])
    .unwrap();

    assert!(admission.locales().is_empty());
}

#[test]
fn a_title_for_something_the_manifest_does_not_add_is_refused() {
    for said in [
        r#"{"views":{"other":"X"}}"#,
        r#"{"commands":{"board":"X"}}"#,
        r#"{"bars":{"sort":"X"}}"#,
        r#"{"blocks":{"board":"X"}}"#,
    ] {
        assert_eq!(
            refused_why(&[("locales/es.json", said)]),
            "it titles something the manifest does not add",
            "{said}"
        );
    }
}

#[test]
fn its_keywords_and_what_it_is_about_come_in_the_tongue_asked_for_else_in_english_else_as_first_written()
 {
    let first = vec!["board".to_owned()];
    let said = |word: &str| Said {
        keywords: vec![word.to_owned()],
        about: Some(word.to_owned()),
        ..Said::default()
    };
    let mut locales = Locales::new();
    assert_eq!(keywords(&locales, &first, "es"), ["board"]);
    assert_eq!(about(&locales, Some("A board."), "es"), Some("A board."));
    assert_eq!(about(&locales, None, "es"), None);

    locales.insert("en".to_owned(), said("kanban"));
    locales.insert("es".to_owned(), said("tablero"));
    locales.insert("fr".to_owned(), Said::default());
    for (tongue, word) in [("es", "tablero"), ("fr", "kanban"), ("de", "kanban")] {
        assert_eq!(keywords(&locales, &first, tongue), [word]);
        assert_eq!(about(&locales, Some("A board."), tongue), Some(word));
    }
}

#[test]
fn a_language_words_what_it_is_found_by_and_what_it_is_about_under_the_same_rules() {
    let said = r#"{"keywords":["tablero"],"about":"Uno.\n\nDos."}"#;
    let admission = admitted(&[("locales/es.json", said)]).unwrap();
    let es = &admission.locales()["es"];
    assert_eq!(es.keywords, ["tablero"]);
    assert_eq!(es.about.as_deref(), Some("Uno.\n\nDos."));

    for said in [
        r#"{"keywords":["Tablero","tablero"]}"#,
        r#"{"about":"Uno.\tDos."}"#,
        r#"{"about":""}"#,
    ] {
        let read = admitted(&[("locales/es.json", said)]);
        assert!(matches!(read, Err(Refusal::BadLocale { .. })), "{said}");
    }
    let filed = refused_why(&[("locales/es.json", r#"{"categories":["agents"]}"#)]);
    assert_eq!(filed, "not the JSON Tisty reads");
}

#[test]
fn an_empty_long_or_hidden_text_is_refused() {
    let long = "x".repeat(61);
    for said in [
        r#"{"name":""}"#.to_owned(),
        r#"{"name":" Tablero"}"#.to_owned(),
        format!(r#"{{"name":"{long}"}}"#),
        "{\"name\":\"Tab\\u202elero\"}".to_owned(),
        format!(r#"{{"views":{{"board":"{long}"}}}}"#),
        format!(r#"{{"description":"{}"}}"#, "y".repeat(301)),
    ] {
        assert!(
            matches!(
                admitted(&[("locales/es.json", &said)]),
                Err(Refusal::BadLocale { .. })
            ),
            "{said}"
        );
    }
}

#[test]
fn a_field_tisty_does_not_read_or_broken_json_is_refused() {
    assert_eq!(
        refused_why(&[("locales/es.json", r#"{"name":"T","texts":{}}"#)]),
        "not the JSON Tisty reads"
    );
    assert_eq!(
        refused_why(&[("locales/en.json", "{")]),
        "not the JSON Tisty reads"
    );
}

#[test]
fn a_locale_past_its_size_is_refused() {
    let said = format!(
        r#"{{"name":"T","description":"{}"}}"#,
        " ".repeat(LONGEST_LOCALE)
    );

    assert_eq!(refused_why(&[("locales/es.json", &said)]), "too long");
}

#[test]
fn the_words_are_part_of_what_a_seal_covers() {
    let print = |said: &str| {
        Package::from_contents(contents(&[("locales/es.json", said)]))
            .unwrap()
            .print()
    };

    assert_ne!(print(r#"{"name":"Tablero"}"#), print(r#"{"name":"Otro"}"#));
}

#[test]
fn file_of_and_is_locale_agree_for_each_language() {
    for tongue in crate::guide::TONGUES {
        assert!(is_locale(&file_of(tongue)));
    }
    assert!(!is_locale("locales/xx.json"));
    assert!(!is_locale("es.json"));
    assert_eq!(FALLBACK, "en");
}

const WITH_BAR: &str = r#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
"description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
"permissions":[{"id":"ui.bars","why":"It needs it.","required":true},{"id":"ui.commands","why":"It needs it.","required":true}],
"contributes":{"commands":[{"id":"sort","title":"Sort"}],
"bars":[{"id":"go","title":"Go","where":"doc","command":"sort"}]}}"#;

#[test]
fn a_bar_title_is_read_for_a_bar_the_manifest_adds() {
    let mut all = contents(&[(
        "locales/es.json",
        r#"{"bars":{"go":"Ir"},"commands":{"sort":"Ordenar"}}"#,
    )]);
    all.insert("manifest.json".to_owned(), WITH_BAR.as_bytes().to_vec());
    let package = Package::from_contents(all).unwrap();

    let admission = admit(&package, Provenance::Loose).unwrap();

    assert_eq!(admission.locales()["es"].bars["go"], "Ir");
}

#[test]
fn a_locale_present_only_in_english_is_read_alone() {
    let admission = admitted(&[("locales/en.json", r#"{"name":"Board"}"#)]).unwrap();

    assert_eq!(admission.locales().keys().collect::<Vec<_>>(), ["en"]);
}

#[test]
fn an_empty_object_is_a_locale_that_says_nothing() {
    let admission = admitted(&[("locales/fr.json", "{}")]).unwrap();

    assert_eq!(admission.locales()["fr"], Said::default());
}

#[test]
fn a_byte_order_mark_or_a_wrong_type_is_not_the_json_tisty_reads() {
    for said in [
        "\u{feff}{}",
        r#"{"name":5}"#,
        r#"{"views":["board"]}"#,
        "null",
        "",
    ] {
        assert_eq!(
            refused_why(&[("locales/es.json", said)]),
            "not the JSON Tisty reads",
            "{said:?}"
        );
    }
}

#[test]
fn bytes_that_are_not_utf8_are_refused() {
    let mut all = contents(&[]);
    all.insert("locales/es.json".to_owned(), vec![b'{', 0xff, b'}']);
    let package = Package::from_contents(all).unwrap();

    let got = admit(&package, Provenance::Loose);

    assert!(matches!(got, Err(Refusal::BadLocale { .. })), "{got:?}");
}

#[test]
fn the_limits_count_characters_and_accept_their_exact_size() {
    let name = "ñ".repeat(LONGEST_NAME);
    let description = "é".repeat(LONGEST_DESCRIPTION);
    let title = "ü".repeat(LONGEST_TITLE);
    let said = format!(
        r#"{{"name":"{name}","description":"{description}","views":{{"board":"{title}"}}}}"#
    );

    let admission = admitted(&[("locales/es.json", &said)]).unwrap();

    assert_eq!(
        admission.locales()["es"].name.as_deref(),
        Some(name.as_str())
    );
}

#[test]
fn a_package_built_from_parts_cannot_carry_a_locale_it_did_not_read() {
    let mut files = BTreeMap::new();
    files.insert(
        "manifest.json".to_owned(),
        crate::package::sha256(MANIFEST.as_bytes()),
    );
    files.insert("board.html".to_owned(), crate::package::sha256(b"<p>"));
    files.insert("index.html".to_owned(), crate::package::sha256(b"<p>"));
    files.insert("locales/es.json".to_owned(), crate::package::sha256(b"{}"));
    let package = Package::from_parts(files, MANIFEST.as_bytes().to_vec()).unwrap();

    let got = admit(&package, Provenance::Loose);

    assert!(package.locales().is_empty());
    assert!(
        matches!(
            got,
            Err(Refusal::BadLocale {
                why: "not read with the package",
                ..
            })
        ),
        "{got:?}"
    );
}

#[test]
fn a_block_is_titled_by_the_language_its_fences_are_written_in() {
    let manifest = r#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
"description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
"permissions":[{"id":"ui.blocks","why":"It needs it.","required":true}],
"contributes":{"blocks":[{"language":"kanban-board:lane","title":"Lane","entry":"lane.html"}]}}"#;
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest.as_bytes().to_vec());
    all.insert("lane.html".to_owned(), b"<p>".to_vec());
    all.insert(
        "locales/es.json".to_owned(),
        br#"{"blocks":{"kanban-board:lane":"Carril"}}"#.to_vec(),
    );
    let package = Package::from_contents(all).unwrap();
    let admission = admit(&package, Provenance::Loose).unwrap();

    assert_eq!(
        admission.locales()["es"].blocks["kanban-board:lane"],
        "Carril"
    );
}

#[test]
fn a_setting_is_worded_only_as_its_manifest_declares_it() {
    let manifest = manifest::read(
        br#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
        "description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
        "permissions":[{"id":"settings.own","why":"It needs it.","required":true}],
        "contributes":{"settings":[{"id":"columns","kind":"choice","title":"Columns",
        "options":[{"id":"three","title":"Three"}]},{"id":"compact","kind":"toggle","title":"Compact"}]}}"#,
    )
    .unwrap();
    let said = one(
        "locales/es.json",
        r#"{"settings":{"columns":{"title":"Columnas","hint":"Cuántas","options":{"three":"Tres"}}}}"#.as_bytes(),
        &manifest,
    )
    .unwrap();
    assert_eq!(said.settings["columns"].options["three"], "Tres");
    for bad in [
        r#"{"settings":{"nobody":{"title":"Nadie"}}}"#,
        r#"{"settings":{"columns":{"options":{"seven":"Siete"}}}}"#,
        r#"{"settings":{"compact":{"options":{"three":"Tres"}}}}"#,
        r#"{"settings":{"columns":{"title":""}}}"#,
        r#"{"settings":{"columns":{"label":"x"}}}"#,
    ] {
        assert!(
            one("locales/es.json", bad.as_bytes(), &manifest).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn a_title_for_a_declared_document_kind_is_read() {
    let admission = admitted(&[(
        "locales/es.json",
        r#"{"documents":{"kanban-board/minutes":"Actas"}}"#,
    )])
    .unwrap();

    assert_eq!(
        admission.locales()["es"].documents["kanban-board/minutes"],
        "Actas"
    );
}

#[test]
fn a_title_for_an_undeclared_document_kind_is_refused() {
    assert_eq!(
        refused_why(&[(
            "locales/es.json",
            r#"{"documents":{"kanban-board/other":"X"}}"#
        )]),
        "it titles something the manifest does not add"
    );
}

#[test]
fn a_document_title_that_reorders_or_breaks_lines_is_refused() {
    for title in ["Ac\\u202etas", "Ac\\ntas"] {
        let said = format!(r#"{{"documents":{{"kanban-board/minutes":"{title}"}}}}"#);
        assert!(
            matches!(
                admitted(&[("locales/es.json", &said)]),
                Err(Refusal::BadLocale { .. })
            ),
            "{said}"
        );
    }
}

#[test]
fn a_capture_is_worded_only_as_its_manifest_adds_it() {
    let manifest = manifest::read(
        br#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
        "description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows"],
        "permissions":[{"id":"ui.capture","why":"It needs it.","required":true}],
        "contributes":{"captures":[{"id":"note","title":"Note","icon":"pencil","hint":"Say it","to":"the board"}]}}"#,
    )
    .unwrap();
    let said = one(
        "locales/es.json",
        r#"{"captures":{"note":{"title":"Nota","hint":"Dilo","to":"el tablero"}}}"#.as_bytes(),
        &manifest,
    )
    .unwrap();
    assert_eq!(said.captures["note"].title.as_deref(), Some("Nota"));
    assert_eq!(said.captures["note"].hint.as_deref(), Some("Dilo"));
    assert_eq!(said.captures["note"].to.as_deref(), Some("el tablero"));

    let long = format!(
        r#"{{"captures":{{"note":{{"title":"{}"}}}}}}"#,
        "a".repeat(500)
    );
    for bad in [
        r#"{"captures":{"nobody":{"title":"Nadie"}}}"#,
        r#"{"captures":{"note":{"title":""}}}"#,
        r#"{"captures":{"note":{"to":"dos\nlíneas"}}}"#,
        r#"{"captures":{"note":{"label":"x"}}}"#,
        long.as_str(),
    ] {
        assert!(
            one("locales/es.json", bad.as_bytes(), &manifest).is_err(),
            "{bad}"
        );
    }
}

const NEW: &str = r#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
"description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
"permissions":[{"id":"ui.blocks","why":"It needs it.","required":true}],
"contributes":{"blocks":[{"language":"kanban-board:board","title":"Board","entry":"board.html"}],
"create":[{"id":"chart","title":"Chart","language":"kanban-board:board","folder":{"title":"Charts"},
"starts":[{"id":"blank","title":"Blank","source":"starts/x.mmd"}]}]}}"#;

fn worded_new(said: &str) -> Result<Admission, Refusal> {
    let mut all = contents(&[("locales/es.json", said)]);
    all.insert("manifest.json".to_owned(), NEW.as_bytes().to_vec());
    all.insert("starts/x.mmd".to_owned(), b"a\n".to_vec());
    admit(&Package::from_contents(all).unwrap(), Provenance::Loose)
}

fn why_new(said: &str) -> &'static str {
    match worded_new(said) {
        Err(Refusal::BadLocale { why, .. }) => why,
        other => panic!("{said}: {other:?}"),
    }
}

#[test]
fn the_words_of_something_new_are_read_with_its_folder_and_its_starts() {
    let admission = worded_new(
        r#"{"create":{"chart":{"title":"Gráfico","folder":"Gráficos","starts":{"blank":"En blanco"}}}}"#,
    )
    .unwrap();

    let chart = &admission.locales()["es"].create["chart"];
    assert_eq!(chart.title.as_deref(), Some("Gráfico"));
    assert_eq!(chart.folder.as_deref(), Some("Gráficos"));
    assert_eq!(chart.starts["blank"], "En blanco");
}

#[test]
fn words_for_something_new_or_a_start_the_manifest_does_not_add_are_refused() {
    assert_eq!(
        why_new(r#"{"create":{"other":{"title":"X"}}}"#),
        "it words something new the manifest does not add"
    );
    assert_eq!(
        why_new(r#"{"create":{"chart":{"starts":{"other":"X"}}}}"#),
        "it titles something the manifest does not add"
    );
}

#[test]
fn empty_long_or_controlled_words_of_something_new_are_refused() {
    let long = "x".repeat(61);
    for said in [
        format!(r#"{{"create":{{"chart":{{"title":"{long}"}}}}}}"#),
        format!(r#"{{"create":{{"chart":{{"folder":"{long}"}}}}}}"#),
        format!(r#"{{"create":{{"chart":{{"starts":{{"blank":"{long}"}}}}}}}}"#),
        r#"{"create":{"chart":{"title":""}}}"#.to_owned(),
        r#"{"create":{"chart":{"folder":"a\nb"}}}"#.to_owned(),
        r#"{"create":{"chart":{"starts":{"blank":"a\u202eb"}}}}"#.to_owned(),
    ] {
        assert_eq!(
            why_new(&said),
            "the words of something new are empty, too long, carry control characters or name no folder",
            "{said}"
        );
    }
}

#[test]
fn a_folder_word_over_forty_characters_or_with_a_slash_is_refused() {
    let fits = "x".repeat(40);
    let long = "x".repeat(41);
    let said = |folder: &str| format!(r#"{{"create":{{"chart":{{"folder":"{folder}"}}}}}}"#);

    assert!(worded_new(&said(&fits)).is_ok());
    for folder in [long.as_str(), "a/b"] {
        assert_eq!(
            why_new(&said(folder)),
            "the words of something new are empty, too long, carry control characters or name no folder",
            "{folder}"
        );
    }
}

#[test]
fn a_reason_is_worded_only_for_an_option_that_gives_one() {
    let said = MANIFEST
        .replace(
            r#"{"id":"ui.commands","#,
            r#"{"id":"ui.bars","why":"It needs it.","required":true},{"id":"ui.commands","#,
        )
        .replace(
            r#""commands":[{"id":"sort","title":"Sort"}]"#,
            r#""commands":[{"id":"sort","title":"Sort"}],"bars":[
            {"id":"send","title":"Send","where":"doc","command":"sort","reason":"No board is open"},
            {"id":"plain","title":"Plain","where":"doc","command":"sort"}]"#,
        );
    let manifest = manifest::read(said.as_bytes()).unwrap();
    let worded = |id: &str| {
        let words = format!(r#"{{"reasons":{{"{id}":"No hay un tablero abierto"}}}}"#);
        one("locales/es.json", words.as_bytes(), &manifest)
    };
    assert_eq!(
        worded("send").unwrap().reasons["send"],
        "No hay un tablero abierto"
    );
    assert!(worded("plain").is_err());
    assert!(worded("other").is_err());
}

const ASKING: &str = r#"{"id":"ui.views","why":"It needs it.","required":true},{"id":"ui.commands","why":"It needs it.","required":true}"#;
const TWICE: &str = r#"{"id":"docs.read","why":"Reads.","required":true},{"id":"docs.read","folder":"diary","why":"Reads one.","required":false},{"id":"docs.read","root":"agents","why":"Reads theirs.","required":false},{"id":"docs.write","kind":"diary","why":"Writes.","required":false},{"id":"docs.write","folder":"agents","why":"Writes.","required":false},{"id":"docs.write","root":"agents","why":"Writes.","required":false},{"id":"tasks.read","list":"Inbox","why":"Lists.","required":false}"#;

fn asking_more(locales: &[(&str, &str)]) -> Result<Admission, Refusal> {
    let mut all = contents(locales);
    let text = MANIFEST.replace(ASKING, &format!("{ASKING},{TWICE}"));
    all.insert("manifest.json".to_owned(), text.into_bytes());
    admit(&Package::from_contents(all).unwrap(), Provenance::Reviewed)
}

#[test]
fn why_it_asks_is_said_in_each_language_that_says_it() {
    let admission = admitted(&[
        (
            "locales/es.json",
            r#"{"permissions":{"ui.views":"Lo necesita."}}"#,
        ),
        ("locales/fr.json", r#"{"name":"Tableau"}"#),
    ])
    .unwrap();

    let said = whys(admission.locales(), "ui.views", &Reach::Everything, true);
    assert_eq!(
        said,
        BTreeMap::from([("es".to_owned(), "Lo necesita.".to_owned())])
    );
    assert!(whys(admission.locales(), "ui.commands", &Reach::Everything, true).is_empty());
}

#[test]
fn a_permission_asked_twice_is_told_apart_by_what_narrows_it() {
    let admission = asking_more(&[(
        "locales/es.json",
        r#"{"permissions":{"docs.read":"Lee.","docs.read folder:diary":"Lee una.","docs.write kind:diary":"Escribe el diario.","tasks.read list:Inbox":"Lista."}}"#,
    )])
    .unwrap();

    let said = |id: &str, reach: Reach| {
        whys(
            admission.locales(),
            id,
            &reach,
            admission.manifest().asks_once(id),
        )
        .remove("es")
    };
    assert_eq!(said("docs.read", Reach::Everything).unwrap(), "Lee.");
    let diary = Reach::Folder("diary".to_owned());
    assert_eq!(said("docs.read", diary).unwrap(), "Lee una.");
    assert_eq!(said("docs.read", Reach::Root(Root::Agents)), None);
    assert_eq!(
        said("docs.write", Reach::Diary).unwrap(),
        "Escribe el diario."
    );
    let inbox = Reach::List("Inbox".to_owned());
    assert_eq!(said("tasks.read", inbox).unwrap(), "Lista.");
}

#[test]
fn no_two_permissions_of_a_manifest_share_their_words() {
    let admission = asking_more(&[]).unwrap();
    let asked = &admission.manifest().permissions;

    let names: std::collections::BTreeSet<String> = asked
        .iter()
        .map(|one| narrowed(one.rule.id, &one.reach).unwrap_or_else(|| one.rule.id.to_owned()))
        .collect();

    assert_eq!(names.len(), asked.len());
}

#[test]
fn a_reason_for_what_it_does_not_ask_or_that_does_not_fit_is_refused() {
    let long = "y".repeat(LONGEST_WHY + 1);
    for (key, text, why) in [
        (
            "tasks.read",
            "Lee.",
            "it says why of a permission the manifest does not ask for",
        ),
        (
            "ui.views folder:diary",
            "Lee.",
            "it says why of a permission the manifest does not ask for",
        ),
        (
            "ui.views",
            "",
            "why it asks for a permission is empty, too long or carries control characters",
        ),
        (
            "ui.views",
            &long,
            "why it asks for a permission is empty, too long or carries control characters",
        ),
        (
            "ui.views",
            "Lee\\u202e",
            "why it asks for a permission is empty, too long or carries control characters",
        ),
    ] {
        let said = format!(r#"{{"permissions":{{"{key}":"{text}"}}}}"#);
        assert_eq!(refused_why(&[("locales/es.json", &said)]), why, "{said}");
    }
}

#[test]
fn what_a_language_leaves_unsaid_is_named_and_english_is_never_missing() {
    let nothing = admitted(&[]).unwrap();
    assert_eq!(
        unsaid(nothing.manifest(), nothing.locales()),
        BTreeMap::from([
            ("es", vec!["ui.views".to_owned(), "ui.commands".to_owned()]),
            ("fr", vec!["ui.views".to_owned(), "ui.commands".to_owned()]),
        ])
    );

    let all = r#"{"permissions":{"ui.views":"Oui.","ui.commands":"Oui."}}"#;
    let twice = r#"{"permissions":{"ui.views":"Sí.","ui.commands":"Sí.","docs.read":"Sí.","docs.write kind:diary":"Sí.","tasks.read":"Sí."}}"#;
    let some = asking_more(&[("locales/es.json", twice), ("locales/fr.json", all)]).unwrap();
    assert_eq!(
        unsaid(some.manifest(), some.locales())["es"],
        [
            "docs.read folder:diary",
            "docs.read root:agents",
            "docs.write folder:agents",
            "docs.write root:agents"
        ]
    );
    let one = admitted(&[("locales/es.json", all), ("locales/fr.json", all)]).unwrap();
    assert!(unsaid(one.manifest(), one.locales()).is_empty());
}

#[test]
fn a_worded_title_takes_no_braces_but_the_document_in_a_block_window() {
    let said = MANIFEST
        .replace(
            r#"{"id":"ui.commands","#,
            r#"{"id":"ui.bars","why":"It needs it.","required":true},{"id":"ui.blocks","why":"It needs it.","required":true},{"id":"ui.commands","#,
        )
        .replace(
            r#""commands":[{"id":"sort","title":"Sort"}]"#,
            r#""commands":[{"id":"sort","title":"Sort"}],
            "blocks":[{"language":"kanban-board:board","title":"T","entry":"board.html","window":"board.html"}],
            "bars":[{"id":"plain","title":"Plain","where":"doc","command":"sort"},
            {"id":"send","title":"Send {document}","where":"block","command":"send"}]"#,
        );
    let manifest = manifest::read(said.as_bytes()).unwrap();
    let worded = |id: &str, title: &str| {
        let words = format!(r#"{{"bars":{{"{id}":"{title}"}}}}"#);
        one("locales/es.json", words.as_bytes(), &manifest)
    };

    assert!(worded("send", "Enviar {document}").is_ok());
    for (id, title) in [
        ("send", "Enviar {documento}"),
        ("send", "{document} y {document}"),
        ("plain", "Enviar {document}"),
    ] {
        assert!(
            matches!(
                worded(id, title),
                Err(Refusal::BadLocale {
                    why: "a title in bars has braces that are not {document} in a block's window",
                    ..
                })
            ),
            "{id} {title}"
        );
    }
}

const ROWS: &str = r#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
"description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
"permissions":[{"id":"ui.trees","why":"It needs it.","required":true}],
"contributes":{"trees":[{"id":"agents","root":"agents","sections":[{"id":"rules","title":"Rules"}],
"states":[{"id":"synced","title":"Up to date","tone":"ok"}],"notes":[{"id":"only","title":"Only {name}"}]}]}}"#;

fn worded_rows(said: &str) -> Result<Admission, Refusal> {
    let mut all = contents(&[("locales/es.json", said)]);
    all.insert("manifest.json".to_owned(), ROWS.as_bytes().to_vec());
    admit(&Package::from_contents(all).unwrap(), Provenance::Loose)
}

#[test]
fn the_words_of_the_rows_in_the_sidebar_are_read_in_each_language() {
    let admission = worded_rows(
        r#"{"trees":{"agents":{"sections":{"rules":"Reglas"},"states":{"synced":"Al día"},"notes":{"only":"Solo {name}"}}}}"#,
    )
    .unwrap();
    let words = &admission.locales()["es"].trees["agents"];
    assert_eq!(words.sections["rules"], "Reglas");
    assert_eq!(words.states["synced"], "Al día");
    assert_eq!(words.notes["only"], "Solo {name}");
}

#[test]
fn words_for_a_row_the_manifest_does_not_add_or_a_note_that_loses_its_name_are_refused() {
    for said in [
        r#"{"trees":{"other":{}}}"#,
        r#"{"trees":{"agents":{"sections":{"hooks":"Hooks"}}}}"#,
        r#"{"trees":{"agents":{"actions":{"new":"Nuevo"}}}}"#,
        r#"{"trees":{"agents":{"notes":{"only":"Solo"}}}}"#,
        r#"{"trees":{"agents":{"notes":{"only":"Solo {nombre}"}}}}"#,
        r#"{"trees":{"agents":{"states":{"synced":"a\nb"}}}}"#,
    ] {
        let got = worded_rows(said);
        assert!(
            matches!(got, Err(Refusal::BadLocale { .. })),
            "{said}: {got:?}"
        );
    }
}
