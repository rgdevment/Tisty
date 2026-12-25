use super::*;

fn drawing_manifest(id: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"Diagrams","version":"1.0.0","api":"1.0.0","description":"Draws.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/d","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
        "permissions":[{{"id":"ui.blocks","why":"It needs it.","required":true}}],
        "contributes":{{"blocks":[{{"language":"mermaid","title":"Diagram","entry":"board.html"}}]}}}}"#
    )
}

fn install(cache: &Path, id: &str, provenance: Provenance, claims: bool) {
    let text = if claims {
        drawing_manifest(id)
    } else {
        drawing_manifest(id).replace(
            r#""language":"mermaid""#,
            &format!(r#""language":"{id}:own""#),
        )
    };
    let files = BTreeMap::from([
        ("manifest.json".to_owned(), text.into_bytes()),
        ("board.html".to_owned(), b"<p>board</p>".to_vec()),
    ]);
    let folder = cache.join(PACKAGES).join(id);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in &files {
        std::fs::write(folder.join(name), bytes).unwrap();
    }
    let grant = tisty_plugin::record::Grant {
        id: "ui.blocks".to_owned(),
        required: true,
        reach: tisty_plugin::manifest::Reach::Everything,
        within: None,
    };
    let mut one = record(id, "1.0.0", provenance);
    one.print = Package::from_contents(files).unwrap().print();
    one.declared = vec![grant.clone()];
    one.granted = vec![grant];
    let records = cache.join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    std::fs::write(
        records.join(format!("{id}.json")),
        serde_json::to_vec(&one).unwrap(),
    )
    .unwrap();
}

fn room() -> (tempfile::TempDir, Mutex<Session>) {
    let room = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(room.path().join("data"), room.path().join("config"));
    (room, Mutex::new(Session::at(paths).unwrap()))
}

fn kept(session: &Mutex<Session>) -> Option<String> {
    held(session).config.plugins_mermaid.clone()
}

fn chosen(session: &Mutex<Session>, id: &str) -> Answer<()> {
    mermaid_chosen(session, Some(id.to_owned()), &|_, _| true)
}

#[test]
fn a_level_nothing_backs_is_refused_as_gone() {
    let (_room, session) = room();
    let cache = held(&session).paths.plugins();
    install(&cache, "diagrams-a", Provenance::Reviewed, true);

    let refusal =
        mermaid_chosen(&session, Some("diagrams-a".to_owned()), &backs_at(&cache)).unwrap_err();

    assert_eq!(refusal.code, "gone");
    assert_eq!(kept(&session), None);
}

#[test]
fn the_person_s_choice_of_a_plugin_that_can_draw_it_is_kept() {
    let (_room, session) = room();
    install(
        &held(&session).paths.plugins(),
        "diagrams-a",
        Provenance::Reviewed,
        true,
    );

    chosen(&session, "diagrams-a").unwrap();

    assert_eq!(kept(&session).as_deref(), Some("diagrams-a"));
}

#[test]
fn a_choice_can_move_from_one_plugin_to_another() {
    let (_room, session) = room();
    let cache = held(&session).paths.plugins();
    install(&cache, "diagrams-a", Provenance::Reviewed, true);
    install(&cache, "diagrams-b", Provenance::Reviewed, true);

    chosen(&session, "diagrams-a").unwrap();
    chosen(&session, "diagrams-b").unwrap();

    assert_eq!(kept(&session).as_deref(), Some("diagrams-b"));
}

#[test]
fn a_plugin_that_cannot_draw_it_is_refused_as_gone_and_the_choice_stays() {
    let (_room, session) = room();
    let cache = held(&session).paths.plugins();
    install(&cache, "diagrams-a", Provenance::Reviewed, true);
    install(&cache, "diagrams-low", Provenance::Loose, true);
    install(&cache, "diagrams-own", Provenance::Reviewed, false);
    chosen(&session, "diagrams-a").unwrap();

    for id in ["diagrams-low", "diagrams-own", "absent"] {
        let refusal = chosen(&session, id).unwrap_err();
        assert_eq!(refusal.code, "gone", "{id}");
    }
    assert_eq!(kept(&session).as_deref(), Some("diagrams-a"));
}

#[test]
fn a_plugin_installed_but_not_open_may_still_be_chosen() {
    let (_room, session) = room();
    install(
        &held(&session).paths.plugins(),
        "diagrams-a",
        Provenance::Reviewed,
        true,
    );
    held(&session)
        .keep(|config| config.plugins_community = Some(false))
        .unwrap();

    assert!(chosen(&session, "diagrams-a").is_ok());
}

#[test]
fn choosing_none_leaves_the_diagrams_to_tisty_again() {
    let (_room, session) = room();
    let cache = held(&session).paths.plugins();
    install(&cache, "diagrams-a", Provenance::Reviewed, true);
    chosen(&session, "diagrams-a").unwrap();

    mermaid_chosen(&session, None, &|_, _| true).unwrap();

    assert_eq!(kept(&session), None);
}
