use super::*;

const SPANISH: &str = r#"{"name":"Tablero","description":"Un tablero.","permissions":{"store.own":"Lo necesita para guardar.","tasks.read":"Lee tus tareas."}}"#;

fn in_spanish(permissions: &[String]) -> tempfile::TempDir {
    let folder = loose(permissions);
    std::fs::create_dir_all(folder.path().join("locales")).unwrap();
    std::fs::write(folder.path().join("locales/es.json"), SPANISH).unwrap();
    folder
}

#[test]
fn a_card_carries_each_reason_in_the_languages_its_package_says_it() {
    let folder = in_spanish(&[
        perm("store.own", true),
        perm("tasks.read", false),
        perm("ui.open", false),
    ]);
    let cache = tempfile::tempdir().unwrap();

    let (looked, _) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["required"][0]["why"], "It needs it.");
    assert_eq!(
        card["required"][0]["whys"],
        serde_json::json!({ "es": "Lo necesita para guardar." })
    );
    assert_eq!(card["optional"][0]["whys"]["es"], "Lee tus tareas.");
    assert!(card["optional"][1].get("whys").is_none());
    assert_eq!(card["name"], "Kanban");
    assert_eq!(card["locales"]["es"]["name"], "Tablero");
    assert_eq!(card["locales"]["es"]["description"], "Un tablero.");
}

#[test]
fn what_was_left_off_keeps_its_reason_in_each_language_while_its_package_is_the_approved_one() {
    let folder = in_spanish(&[perm("store.own", true), perm("tasks.read", false)]);
    let cache = tempfile::tempdir().unwrap();
    let (_, judged) = looked_at(folder.path(), true, cache.path());
    let judged = judged.unwrap();
    let kept = chosen(&judged, "required", false, true, cache.path()).unwrap();
    written(cache.path(), &kept, &judged).unwrap();
    let row = || {
        let row = row_of(
            cache.path(),
            &kept,
            true,
            &tisty_plugin::safe::Launches::default(),
            &tisty_plugin::health::Marks::default(),
            true,
            &locales_of(cache.path(), &kept),
        );
        serde_json::to_value(row).unwrap()
    };

    assert_eq!(row()["off"][0]["whys"]["es"], "Lee tus tareas.");
    assert!(row()["granted"][0].get("whys").is_none());

    let words = cache.path().join(PACKAGES).join(ID).join("locales/es.json");
    std::fs::write(words, SPANISH.replace("Lee", "Borra")).unwrap();
    assert!(row()["off"][0].get("whys").is_none());
    assert_eq!(row()["off"][0]["why"], "It needs it.");
}

#[test]
fn a_paused_update_says_why_in_each_language_of_its_new_version() {
    let folder = in_spanish(&[perm("store.own", true), perm("tasks.read", false)]);
    let cache = tempfile::tempdir().unwrap();
    let (_, judged) = looked_at(folder.path(), true, cache.path());
    let paused = paused_with(Vec::new(), vec![grant("tasks.read", Reach::Everything)]);

    let shown = paused_update(&paused, judged.unwrap().admission.locales());

    let shown = serde_json::to_value(shown).unwrap();
    assert_eq!(shown["asks"][0]["whys"]["es"], "Lee tus tareas.");
}

#[test]
fn one_permission_asked_twice_never_shows_the_reason_of_the_other() {
    let narrowed = r#"{"id":"tasks.read","why":"It fills one.","required":false,"list":"Inbox"}"#;
    let folder = in_spanish(&[
        perm("store.own", true),
        perm("tasks.read", false),
        narrowed.to_owned(),
    ]);
    let cache = tempfile::tempdir().unwrap();
    let (looked, judged) = looked_at(folder.path(), true, cache.path());

    let card = said(&looked);
    assert_eq!(card["optional"][0]["whys"]["es"], "Lee tus tareas.");
    assert_eq!(card["optional"][1]["why"], "It fills one.");
    assert!(card["optional"][1].get("whys").is_none());

    let judged = judged.unwrap();
    let kept = chosen(&judged, "required", false, true, cache.path()).unwrap();
    let inbox = grant("tasks.read", Reach::List("Inbox".to_owned()));
    let left_off = offered(&inbox, &kept.stated, judged.admission.locales());
    let left_off = serde_json::to_value(left_off).unwrap();
    assert_eq!(left_off["why"], "It fills one.");
    assert!(left_off.get("whys").is_none());
}
