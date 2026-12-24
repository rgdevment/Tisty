use super::*;
use crate::record::Installed;

fn here(version: &str, system: Option<Platform>) -> Here {
    Here {
        version: Version::parse(version).unwrap(),
        system,
    }
}

fn running(range: &str) -> Stated {
    Stated {
        tisty: Some(VersionReq::parse(range).unwrap()),
        ..Stated::default()
    }
}

fn on(platforms: &[Platform]) -> Stated {
    Stated {
        platforms: platforms.to_vec(),
        ..Stated::default()
    }
}

fn why(id: &str, reach: Reach, said: &str) -> Why {
    Why {
        id: id.to_owned(),
        reach,
        why: said.to_owned(),
    }
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach,
        within: None,
    }
}

#[test]
fn the_first_tisty_and_every_later_one_fit_and_an_older_one_does_not() {
    let stated = running(">=1.61.0");

    for version in ["1.61.0", "1.61.1", "1.70.0", "1.999.0"] {
        assert_eq!(stated.fits(&here(version, None)), Ok(()), "{version}");
    }
    assert_eq!(
        stated.fits(&here("1.60.9", None)),
        Err(Refusal::OtherTisty("1.61.0".to_owned()))
    );
}

#[test]
fn a_first_tisty_said_short_is_the_whole_one() {
    assert_eq!(running(">=1.61").fits(&here("1.61.0", None)), Ok(()));
    assert_eq!(
        running(">=1.61").fits(&here("1.60.9", None)),
        Err(Refusal::OtherTisty("1.61.0".to_owned()))
    );
}

#[test]
fn an_end_kept_in_an_old_record_turns_nothing_off() {
    let stated = running(">=1.61.0, <1.70.0");

    assert_eq!(stated.fits(&here("1.70.0", None)), Ok(()));
    assert_eq!(
        stated.fits(&here("1.60.0", None)),
        Err(Refusal::OtherTisty("1.61.0".to_owned()))
    );
    for range in ["^1.61", "~1.61.0", "=1.61.0", "<1.61.0", "*"] {
        assert_eq!(
            running(range).fits(&here("1.70.0", None)),
            Ok(()),
            "{range}"
        );
    }
}

#[test]
fn a_pre_release_counts_as_its_release() {
    assert_eq!(running(">=1.61.0").fits(&here("1.61.0-rc.1", None)), Ok(()));
    assert!(
        running(">=1.62.0")
            .fits(&here("1.61.0-rc.1", None))
            .is_err()
    );
}

#[test]
fn a_first_tisty_may_be_a_pre_release() {
    let stated = running(">=1.61.0-rc.1");

    assert_eq!(stated.fits(&here("1.61.0-rc.1", None)), Ok(()));
    assert_eq!(stated.fits(&here("1.61.0", None)), Ok(()));
    assert!(stated.fits(&here("1.60.0", None)).is_err());
}

#[test]
fn an_unstamped_build_is_held_to_no_first_one() {
    assert_eq!(running(">=9.0.0").fits(&here("0.1.0", None)), Ok(()));
    assert!(running(">=9.0.0").fits(&here("0.1.1", None)).is_err());
}

#[test]
fn a_system_in_the_list_fits_and_one_out_of_it_does_not() {
    let stated = on(&[Platform::Windows, Platform::Linux]);

    assert_eq!(stated.fits(&here("1.0.0", Some(Platform::Linux))), Ok(()));
    assert_eq!(
        stated.fits(&here("1.0.0", Some(Platform::Macos))),
        Err(Refusal::OtherSystem("Windows, Linux".to_owned()))
    );
}

#[test]
fn an_unknown_system_is_refused_when_a_list_is_stated() {
    assert!(on(&[Platform::Windows]).fits(&here("1.0.0", None)).is_err());
}

#[test]
fn the_other_systems_are_named_the_way_a_person_says_them() {
    let stated = on(&[Platform::Windows, Platform::Macos]);

    assert_eq!(
        stated.fits(&here("1.0.0", Some(Platform::Linux))),
        Err(Refusal::OtherSystem("Windows, macOS".to_owned()))
    );
}

#[test]
fn a_record_that_stated_nothing_fits_anywhere() {
    let stated = Stated::default();

    assert_eq!(stated.fits(&here("0.0.1", None)), Ok(()));
    assert_eq!(stated.fits(&here("99.0.0", Some(Platform::Macos))), Ok(()));
}

#[test]
fn the_system_is_checked_before_the_version() {
    let stated = Stated {
        tisty: Some(VersionReq::parse(">=9.0.0").unwrap()),
        platforms: vec![Platform::Windows],
        whys: Vec::new(),
    };

    assert!(matches!(
        stated.fits(&here("1.0.0", Some(Platform::Linux))),
        Err(Refusal::OtherSystem(_))
    ));
}

#[test]
fn a_why_is_found_by_its_id_and_its_reach() {
    let stated = Stated {
        whys: vec![
            why(
                "tasks.read",
                Reach::List("Work".to_owned()),
                "For work notes.",
            ),
            why(
                "tasks.read",
                Reach::List("Home".to_owned()),
                "For house notes.",
            ),
            why("store.own", Reach::Everything, "To show tasks."),
        ],
        ..Stated::default()
    };

    assert_eq!(
        stated.why(&grant("tasks.read", Reach::List("Work".to_owned()))),
        Some("For work notes.")
    );
    assert_eq!(
        stated.why(&grant("tasks.read", Reach::List("Home".to_owned()))),
        Some("For house notes.")
    );
    assert_eq!(
        stated.why(&grant("store.own", Reach::Everything)),
        Some("To show tasks.")
    );
    assert_eq!(stated.why(&grant("tasks.read", Reach::Everything)), None);
    assert_eq!(
        stated.why(&grant("store.own", Reach::Folder("A".to_owned()))),
        None
    );
    assert_eq!(stated.why(&grant("docs.write", Reach::Everything)), None);
}

#[test]
fn a_stated_round_trips_through_json_and_leaves_out_what_is_empty() {
    let stated = Stated {
        tisty: Some(VersionReq::parse(">=1.0.0").unwrap()),
        platforms: vec![Platform::Macos, Platform::Linux],
        whys: vec![why("store.own", Reach::Everything, "To show tasks.")],
    };

    let text = serde_json::to_string(&stated).unwrap();

    assert!(text.contains(r#""platforms":["macos","linux"]"#), "{text}");
    assert_eq!(serde_json::from_str::<Stated>(&text).unwrap(), stated);
    assert_eq!(serde_json::to_string(&Stated::default()).unwrap(), "{}");
}

#[test]
fn a_record_written_before_tisty_kept_it_still_reads_and_is_ready() {
    let mut record = serde_json::to_value(Installed {
        id: "kanban-board".to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: crate::trust::Provenance::Loose,
        sealed_by: None,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: std::collections::BTreeMap::new(),
        linked: Vec::new(),
        stated: Stated::default(),
    })
    .unwrap();
    record.as_object_mut().unwrap().remove("stated");

    let read: Installed = serde_json::from_value(record).unwrap();

    assert_eq!(read.stated, Stated::default());
    assert_eq!(read.standing(&[(1, 0)]), crate::record::Standing::Ready);
}

#[test]
fn the_system_under_this_tisty_is_one_of_the_three() {
    assert!(Here::now().system.is_some());
    assert_eq!(Platform::named("bsd"), None);
}

#[test]
fn of_keeps_what_a_manifest_says() {
    let manifest = crate::manifest::read(
        br#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["linux","macos"],"contributes":{},"permissions":[{"id":"tasks.read","why":"For work.","required":true,"list":"Work"},{"id":"tasks.read","why":"For home.","required":false,"list":"Home"}]}"#,
    )
    .unwrap();

    let stated = Stated::of(&manifest);

    assert_eq!(stated.tisty, Some(VersionReq::parse(">=1.0.0").unwrap()));
    assert_eq!(stated.platforms, [Platform::Linux, Platform::Macos]);
    assert_eq!(
        stated.whys,
        [
            why("tasks.read", Reach::List("Work".to_owned()), "For work."),
            why("tasks.read", Reach::List("Home".to_owned()), "For home."),
        ]
    );
}
