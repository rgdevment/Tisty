use super::{outside_tisty, read_any, shown_as, tistys_own};
use tisty_carrier::folio_limits::FolioMaker;

#[test]
fn a_file_tisty_already_keeps_is_never_brought_in_as_new() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let mut session = crate::Session::at(paths.clone()).unwrap();
    let synced = tmp.path().join("OneDrive").join("Tisty");
    std::fs::create_dir_all(synced.join("docs")).unwrap();
    session
        .keep(|config| {
            config.sync = Some(tisty_core::config::Sync::Folder(synced.clone()));
        })
        .unwrap();
    let kept = paths.docs().join("de-ana.md");
    std::fs::create_dir_all(paths.docs()).unwrap();
    std::fs::write(&kept, "# De Ana").unwrap();
    let mirrored = synced.join("docs").join("de-ana.md");
    std::fs::write(&mirrored, "# De Ana").unwrap();
    let outside = tmp.path().join("mio.md");
    std::fs::write(&outside, "# Mío").unwrap();
    let own = tistys_own(&session);

    for at in [&kept, &mirrored] {
        assert_eq!(
            outside_tisty(&own, at).unwrap_err().code,
            "importedFromTisty"
        );
    }
    assert!(outside_tisty(&own, &outside).is_ok());
}

#[test]
fn a_parcel_signed_with_a_name_like_the_makers_from_another_root_names_nobody() {
    let maker = FolioMaker {
        root: "R".repeat(43),
        name: Some("rgdevment".into()),
        domain: Some("rgdevment.dev".into()),
    };
    let other = "O".repeat(43);

    assert_eq!(
        shown_as(Some("rgdevrnent".into()), &other, Some(&maker)),
        None
    );
    assert_eq!(
        shown_as(Some("rgdevment".into()), &maker.root, Some(&maker)).as_deref(),
        Some("rgdevment")
    );
    assert_eq!(
        shown_as(Some("beto".into()), &other, Some(&maker)).as_deref(),
        Some("beto")
    );
    assert_eq!(
        shown_as(Some("rgdevment".into()), &other, None).as_deref(),
        Some("rgdevment")
    );
}

#[test]
fn a_page_tisty_exported_comes_back_with_its_title_body_and_day() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("plan.html");
    std::fs::write(
        &page,
        "<html><head><style>body { color: red }</style></head><body>         <h1>Plan de marzo</h1>         <p class=\"dateline\" data-day=\"2026-09-04\">4 de septiembre de 2026</p>         <p>El cuerpo del plan.</p></body></html>",
    )
    .unwrap();

    let (said, room) = read_any(&page).unwrap();

    assert!(room.is_none());
    assert!(said.contains("Plan de marzo"), "{said}");
    assert!(said.contains("El cuerpo del plan."), "{said}");
    assert!(said.contains("date: 2026-09-04"), "{said}");
    assert!(!said.contains("4 de septiembre de 2026"), "{said}");
}

#[test]
fn a_page_with_the_shorter_extension_is_read_too_and_markdown_still_is() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("nota.HTM");
    std::fs::write(&page, "<h1>Nota</h1><p>Texto</p>").unwrap();
    let plain = tmp.path().join("nota.md");
    std::fs::write(&plain, "# Nota").unwrap();

    assert!(read_any(&page).unwrap().0.contains("Texto"));
    assert_eq!(read_any(&plain).unwrap().0, "# Nota");
}
