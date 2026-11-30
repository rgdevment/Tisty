use super::*;
use std::time::{Duration, Instant};

pub(super) fn session() -> (tempfile::TempDir, Session) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let session = Session::at(paths).unwrap();
    (tmp, session)
}

pub(super) fn filed(session: &mut Session, body: &str) -> String {
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, body).unwrap();
    session
        .commit(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: made.id.clone(),
                order: made.id.clone(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    made.id
}

#[test]
fn keeping_both_again_finds_the_copy_it_already_made_instead_of_another() {
    let (_tmp, mut session) = session();
    filed(&mut session, "# Idea\n\nlo mio\n");
    let copy = filed(&mut session, "# Idea (otra versión)\n\nlo suyo\n");
    let beside = (None, None, "a0".to_string());

    assert_eq!(
        twin_of(
            &session,
            Some(&beside),
            "# Idea (otra versión)\n\nlo suyo\n"
        ),
        Some(copy)
    );
    assert_eq!(
        twin_of(
            &session,
            Some(&beside),
            "# Idea (otra versión)\n\nalgo nuevo\n"
        ),
        None,
        "a different arrival was taken for one already kept"
    );
}

#[test]
fn a_copy_written_with_its_closing_line_is_still_the_same_arrival() {
    let (_tmp, mut session) = session();
    let copy = filed(&mut session, "# Idea (otra versión)\n\nlo suyo");
    let beside = (None, None, "a0".to_string());

    assert_eq!(
        twin_of(&session, Some(&beside), "# Idea (otra versión)\n\nlo suyo"),
        Some(copy)
    );
}

#[test]
fn a_settled_body_is_written_down_so_the_other_machine_has_a_history_that_answers_for_it() {
    let (_tmp, mut session) = session();
    let id = filed(&mut session, "# Idea\n\nlo viejo\n");
    session.retell(&id, "# Idea\n\nlo nuevo\n", None);
    let at = tisty_core::docs::resolve(&session.paths.docs(), &id).unwrap();
    std::fs::write(&at, "# Idea\n\nlo viejo\n").unwrap();

    told_as_settled(&mut session, &id);

    let kept = session
        .state
        .docs
        .values()
        .find(|one| one.file == id)
        .unwrap();
    assert_eq!(
        kept.print,
        tisty_core::event::Said::of("# Idea\n\nlo viejo\n").print
    );
}

#[test]
fn a_file_from_outside_tells_what_the_disk_knows_and_no_author() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("notas.md");
    std::fs::write(&at, "# Notas\n").unwrap();

    let told = super::outside_facts(&at).unwrap();

    assert_eq!(told.bytes, 8);
    assert!(told.wrote.is_some_and(|when| when > 0));
    assert_eq!(told.pages, 0);
    assert_eq!(told.author, None);
}

#[test]
fn a_file_from_outside_that_went_away_is_said_missing_by_its_path() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("gone.md");

    let refused = super::outside_facts(&at).map(|_| ()).unwrap_err();

    assert_eq!(refused.code, "noSuchDoc");
    assert_eq!(
        refused.name.as_deref(),
        Some(at.display().to_string().as_str())
    );
}

#[test]
fn a_document_that_is_there_and_will_not_read_is_never_said_to_be_gone() {
    let (_tmp, mut session) = session();
    let id = filed(&mut session, "# Idea\n");
    let at = tisty_core::docs::resolve(&session.paths.docs(), &id).unwrap();
    std::fs::write(&at, b"# Idea \xff\xfe\n").unwrap();
    let session = Mutex::new(session);

    let refused = read_minded(&session, id.clone()).unwrap_err();

    assert_eq!(refused.code, "cannotRead");
    assert_eq!(refused.name.as_deref(), Some(id.as_str()));
    std::fs::remove_file(&at).unwrap();
    assert_eq!(read_minded(&session, id).unwrap_err().code, "noSuchDoc");
}

fn arrived(session: &mut Session, by: &str, guest: bool) -> tisty_core::model::Kept {
    let made = tisty_core::docs::create(
        &session.paths.docs(),
        &session.config.device_id,
        "# De Ana\n",
    )
    .unwrap();
    session
        .commit(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                wrote: None,
                guest,
                sown: false,
                made: None,
                by: Some(by.into()),
                said: None,
                file: made.id.clone(),
                order: made.id.clone(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    session
        .state
        .docs
        .values()
        .find(|one| one.file == made.id)
        .unwrap()
        .clone()
}

#[test]
fn on_paper_my_documents_carry_my_name_and_a_guests_keeps_theirs() {
    let (_tmp, mut session) = session();
    let mine = filed(&mut session, "# Mío\n");
    for alias in ["ana", "mario"] {
        session
            .commit(Op::Signed {
                d: tisty_core::event::Signature {
                    alias: Some(alias.into()),
                    name: Some("Mario Hidalgo".into()),
                    ..Default::default()
                },
            })
            .unwrap();
    }
    let unsigned = session
        .state
        .docs
        .values()
        .find(|one| one.file == mine)
        .unwrap()
        .clone();
    let theirs = arrived(&mut session, "ana", true);
    let old_hand = arrived(&mut session, "ana", false);

    assert_eq!(
        signed_on_paper(&session.state, &unsigned).as_deref(),
        Some("Mario Hidalgo")
    );
    assert_eq!(
        signed_on_paper(&session.state, &theirs).as_deref(),
        Some("ana")
    );
    assert_eq!(
        signed_on_paper(&session.state, &old_hand).as_deref(),
        Some("Mario Hidalgo")
    );
    assert_eq!(edited_on_paper(&session.state, &theirs, "mario"), "mario");
    assert_eq!(
        edited_on_paper(&session.state, &old_hand, "mario"),
        "Mario Hidalgo"
    );
}

#[test]
fn on_paper_an_unsigned_guest_document_names_nobody() {
    let (_tmp, mut session) = session();
    session
        .commit(Op::Signed {
            d: tisty_core::event::Signature {
                alias: Some("mario".into()),
                name: Some("Mario Hidalgo".into()),
                ..Default::default()
            },
        })
        .unwrap();
    let mut theirs = arrived(&mut session, "ana", true);
    theirs.by = None;

    assert_eq!(signed_on_paper(&session.state, &theirs), None);
}

#[test]
fn editors_a_parcel_carried_show_only_the_ones_signed_for_their_folio_document() {
    let root = tisty_share_proto::seed::Seed::from_bytes(&[7; 32]).root();
    let key = tisty_share_proto::identity::ShareKey::from_bytes(&[3; 32]);
    let certificate = root.certify(&key.public(), "2026-11-10T12:00:00Z".parse().unwrap());
    let sign = |folio: &str, name: &str| {
        tisty_envelope::editors::signed(&key, &certificate, folio, false, name).unwrap()
    };
    let mut forged = sign("folio-1", "beto");
    forged.name = "otro".into();
    let edited = tisty_core::event::Edited {
        folio: "folio-1".into(),
        root: root.person().shown(),
        by: Some("ana".into()),
        editors: serde_json::to_value([sign("folio-1", "beto"), sign("folio-2", "carla"), forged])
            .unwrap(),
    };

    let facts = edited_facts(&edited, None).expect("a good entry was dropped");
    let said = serde_json::to_value(&facts).unwrap();

    assert_eq!(said["by"]["name"], "ana");
    let names: Vec<&str> = said["editors"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["name"].as_str())
        .collect();
    assert_eq!(names, vec!["beto"]);
}

#[test]
fn a_parcel_whose_entries_all_fail_names_nobody() {
    let edited = tisty_core::event::Edited {
        folio: "folio-1".into(),
        root: "R".into(),
        by: None,
        editors: serde_json::json!([]),
    };

    assert!(edited_facts(&edited, None).is_none());
}

#[cfg(windows)]
#[test]
fn a_document_another_program_holds_open_is_refused_in_words_not_as_an_os_error() {
    for os_error in [5, 32, 33] {
        let held = tisty_core::Error::Io(std::io::Error::from_raw_os_error(os_error));

        assert_eq!(unwritten(held).code, "documentHeldOpen");
    }
}

#[test]
fn a_document_whose_stored_title_is_blank_is_listed_with_none() {
    let (_tmp, mut session) = session();
    let file = filed(&mut session, "# Real\n");
    let id = *session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .map(|one| &one.id)
        .unwrap();
    for blank in [" ", "\u{3164}"] {
        session
            .commit(Op::DocSaid {
                id,
                d: tisty_core::event::Said {
                    title: blank.into(),
                    ..tisty_core::event::Said::of("# Real\n")
                },
            })
            .unwrap();
        let listed = gathered(&session);
        assert_eq!(
            listed
                .iter()
                .find(|one| one.id == id.to_string())
                .unwrap()
                .title,
            ""
        );
    }
}

fn saving(session: &Mutex<Session>, id: &str, body: &str) -> Answer<Kept> {
    saved(session, id.to_string(), body.to_string(), None, None, None)
}

#[test]
fn a_save_waiting_for_the_lock_leaves_the_session_free() {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let root = session.paths.docs();
    let session = Mutex::new(session);
    let theirs = tisty_core::docs::hold(&root).unwrap();

    let (waited, outcome) = std::thread::scope(|scope| {
        let waiting = scope.spawn(|| saving(&session, &page, "# Page\n\nedited\n"));
        std::thread::sleep(Duration::from_millis(150));

        let start = Instant::now();
        drop(held(&session));
        let waited = start.elapsed();

        drop(theirs);
        (waited, waiting.join().unwrap())
    });

    assert!(
        waited < Duration::from_millis(100),
        "the session was kept {waited:?} by a save waiting for the lock"
    );
    assert!(outcome.is_ok());
    assert_eq!(
        tisty_core::docs::read(&root, &page).unwrap(),
        "# Page\n\nedited\n"
    );
}

#[test]
fn a_save_that_cannot_get_the_lock_in_time_says_the_document_is_being_written() {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let root = session.paths.docs();
    let session = Mutex::new(session);
    let _theirs = tisty_core::docs::hold(&root).unwrap();

    let start = Instant::now();
    let refused = saving(&session, &page, "# Page\n\nedited\n");

    assert_eq!(refused.err().map(|e| e.code), Some("documentBeingWritten"));
    assert!(start.elapsed() < tisty_core::docs::LOCK_WAIT + Duration::from_millis(1_000));
    drop(held(&session));
}

#[test]
fn a_command_holding_the_session_that_asks_for_the_lock_is_not_kept_by_a_save_waiting_for_the_session()
 {
    let (_tmp, mut session) = session();
    let page = filed(&mut session, "# Page\n\nstart\n");
    let other = filed(&mut session, "# Other\n\nstart\n");
    let root = session.paths.docs();
    let session = Mutex::new(session);

    let theirs = tisty_core::docs::hold(&root).unwrap();
    let (by_hand, outcome) = std::thread::scope(|scope| {
        let saving = scope.spawn(|| saving(&session, &page, "# Page\n\nedited\n"));
        std::thread::sleep(Duration::from_millis(150));

        let mut now = held(&session);
        drop(theirs);
        std::thread::sleep(Duration::from_millis(150));

        let start = Instant::now();
        let by_hand = written_by_hand(
            &mut now,
            other.clone(),
            "# Other\n\nby hand\n".into(),
            None,
            None,
        );
        let took = start.elapsed();
        drop(now);
        ((by_hand, took), saving.join().unwrap())
    });

    assert!(by_hand.0.is_ok(), "{:?}", by_hand.0.err().map(|e| e.code));
    assert!(
        by_hand.1 < Duration::from_millis(500),
        "the command waited {:?} for a lock the save was holding",
        by_hand.1
    );
    assert!(outcome.is_ok());
    assert_eq!(
        tisty_core::docs::read(&root, &other).unwrap(),
        "# Other\n\nby hand\n"
    );
    assert_eq!(
        tisty_core::docs::read(&root, &page).unwrap(),
        "# Page\n\nedited\n"
    );
}

fn filed_under(
    session: &mut Session,
    body: &str,
    book: Option<ulid::Ulid>,
) -> (ulid::Ulid, String) {
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, body).unwrap();
    let id = ulid::Ulid::generate();
    session
        .commit(Op::DocAdd {
            id,
            d: tisty_core::event::DocAdd {
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: made.id.clone(),
                order: made.id.clone(),
                folder: None,
                page_of: book,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    (id, made.id)
}

#[test]
fn a_save_that_changes_a_page_s_heading_relabels_its_book_without_meeting_its_own_lock() {
    let (_tmp, mut session) = session();
    let (book_id, book) = filed_under(&mut session, "# Book\n\nintro\n", None);
    let (_, page) = filed_under(&mut session, "# Old name\n\ntext\n", Some(book_id));
    let root = session.paths.docs();
    tisty_core::docs::write(
        &root,
        &book,
        &format!("# Book\n\nintro\n\n![Old name](tisty:doc/{page})\n"),
    )
    .unwrap();
    let session = Mutex::new(session);

    let start = Instant::now();
    let kept = saving(&session, &page, "# New name\n\ntext\n").unwrap();

    assert_eq!(kept.title, "New name");
    assert!(start.elapsed() < Duration::from_millis(1_500));
    let book_now = tisty_core::docs::read(&root, &book).unwrap();
    assert!(
        book_now.contains(&format!("![New name](tisty:doc/{page})")),
        "{book_now}"
    );
    assert!(!book_now.contains("Old name"), "{book_now}");
}
