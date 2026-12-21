use super::*;
use tisty_core::{Op, Paths};
use tisty_share_proto::seed::Seed;

#[test]
fn the_overview_never_says_a_phrase_confirmed_that_this_machine_no_longer_keeps() {
    let kept = tempfile::tempdir().unwrap();
    let paths = Paths::new(kept.path().join("data"), kept.path().join("config"));
    let mut session = Session::at(paths).unwrap();
    let here = session.config.device_id.clone();
    session
        .commit(Op::DeviceJoin {
            d: here,
            k: Some(tisty_core::DeviceKind::Machine),
            p: None,
        })
        .unwrap();
    let seed = Seed::from_bytes(&[7; 32]);
    crate::identity::begun(&mut session, &seed).unwrap();
    session.config.phrase_confirmed = Some(seed.root().person().fingerprint());

    assert_eq!(standing(&Mutex::new(session)).phrase, "elsewhere");
}

fn shipped(tongue: &str) -> Option<std::path::PathBuf> {
    Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("resources/guide/{tongue}")))
}

fn sowing_in(paths: &Paths) -> (Session, super::super::guiding::Sowing) {
    let mut session = Session::at(paths.clone()).unwrap();
    match prepared(&mut session, None, &shipped).unwrap() {
        Prepared::Sow(sowing) => (session, sowing),
        Prepared::Found(_) => panic!("a new place has no guide yet"),
    }
}

// What the next start does with a guide still marked as on its way.
fn finished(paths: &Paths) -> Session {
    let mut session = Session::at(paths.clone()).unwrap();
    assert!(
        session.config.guide_sowing.is_some(),
        "the guide was marked as on its way"
    );
    if let Prepared::Sow(sowing) = prepared(&mut session, None, &shipped).unwrap() {
        let wrote = super::super::guiding::written(&sowing).unwrap();
        super::super::guiding::landed(&mut session, sowing, wrote).unwrap();
    }
    session
}

fn one_guide(session: &Session, paths: &Paths) {
    let guide: Vec<_> = session.state.docs.values().filter(|one| one.sown).collect();
    assert_eq!(
        guide.len(),
        14,
        "one guide, in both languages, with its pages"
    );
    assert_eq!(session.state.folders.len(), 1, "in one folder");
    let known: std::collections::BTreeSet<&str> = session
        .state
        .docs
        .values()
        .map(|one| one.file.as_str())
        .collect();
    let strays: Vec<String> = docs::names(&paths.docs())
        .into_iter()
        .filter(|one| !known.contains(one.as_str()))
        .collect();
    assert!(
        strays.is_empty(),
        "nothing in the documents the store never heard of: {strays:?}"
    );
    assert!(
        !paths.data().join(".sowing").exists(),
        "nothing left where it was written apart"
    );
    assert_eq!(
        session.config.guide_sowing, None,
        "the mark goes with the guide"
    );
    let cover = session.config.guide.as_deref().unwrap();
    assert!(known.contains(cover), "the guide kept is one of these");
}

fn place() -> (tempfile::TempDir, Paths) {
    let kept = tempfile::tempdir().unwrap();
    let paths = Paths::new(kept.path().join("data"), kept.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    (kept, paths)
}

#[test]
fn a_guide_cut_short_while_written_apart_is_written_once_at_the_next_start() {
    let (_kept, paths) = place();
    let (mut session, sowing) = sowing_in(&paths);
    // A page begun meanwhile takes a name of its own, and the next start leaves it where it is.
    let mine = super::super::papers::doc_made(&mut session, None, None, false).unwrap();
    super::super::guiding::written(&sowing).unwrap();
    drop((session, sowing));

    let session = finished(&paths);
    one_guide(&session, &paths);
    assert!(
        session
            .state
            .docs
            .values()
            .any(|one| one.file == mine.id && !one.sown),
        "the page begun meanwhile is still there"
    );
}

#[test]
fn a_guide_brought_in_and_never_told_is_taken_away_and_written_once_at_the_next_start() {
    let (_kept, paths) = place();
    let (session, sowing) = sowing_in(&paths);
    super::super::guiding::written(&sowing).unwrap();
    let names = session.config.guide_sowing.clone().unwrap();
    for name in &names {
        docs::bring_in(&paths.data().join(".sowing"), &paths.docs(), name).unwrap();
    }
    assert_eq!(
        docs::names(&paths.docs()).len(),
        names.len(),
        "in the documents, unknown to the store"
    );
    drop((session, sowing));

    let session = finished(&paths);
    one_guide(&session, &paths);
    assert!(
        names
            .iter()
            .all(|one| !session.state.docs.values().any(|doc| doc.file == *one)),
        "the names a closing cut short are spent, never told"
    );
}

#[test]
fn a_guide_told_before_its_mark_was_taken_away_is_kept_and_not_written_again() {
    let (_kept, paths) = place();
    let (mut session, sowing) = sowing_in(&paths);
    let wrote = super::super::guiding::written(&sowing).unwrap();
    super::super::guiding::landed(&mut session, sowing, wrote).unwrap();
    let names: Vec<String> = session
        .state
        .docs
        .values()
        .map(|one| one.file.clone())
        .collect();
    session
        .keep(|c| {
            c.guide_sowing = Some(names);
            c.guide = None;
        })
        .unwrap();
    drop(session);

    let session = finished(&paths);
    one_guide(&session, &paths);
}

#[test]
fn the_guide_written_apart_takes_no_name_a_page_begun_meanwhile_took() {
    let (_kept, paths) = place();
    let (mut session, sowing) = sowing_in(&paths);
    let mine = super::super::papers::doc_made(&mut session, None, None, false).unwrap();
    let names = session.config.guide_sowing.clone().unwrap();
    assert!(!names.contains(&mine.id), "{} is the guide's", mine.id);
    let wrote = super::super::guiding::written(&sowing).unwrap();
    super::super::guiding::landed(&mut session, sowing, wrote).unwrap();
    assert_eq!(session.state.docs.len(), 15);
    one_guide(&session, &paths);
}

#[test]
fn a_guide_owed_before_its_turn_came_is_written_at_the_next_start() {
    let (_kept, paths) = place();
    let mut session = Session::at(paths.clone()).unwrap();
    session.keep(|c| c.guide_sowing = Some(Vec::new())).unwrap();
    drop(session);

    let session = finished(&paths);
    one_guide(&session, &paths);
}

#[test]
fn a_restore_cancels_the_guide_on_its_way_and_leaves_the_welcome_answered() {
    let (_kept, paths) = place();
    let mut session = Session::at(paths.clone()).unwrap();
    session
        .keep(|c| {
            c.sync = Some(tisty_core::config::Sync::alone());
            c.sown = Some(true);
        })
        .unwrap();
    let mine = super::super::papers::doc_made(&mut session, None, None, false).unwrap();
    drop(session);
    let copy = tempfile::tempdir().unwrap();
    let zip = copy.path().join("tisty.zip");
    tisty_core::backup::write(paths.data(), &zip, copy.path(), None).unwrap();
    let (session, sowing) = sowing_in(&paths);
    super::super::guiding::written(&sowing).unwrap();
    assert!(paths.data().join(docs::SOWN_APART).exists());
    drop((session, sowing));

    tisty_core::backup::read(&paths, &zip).unwrap();

    let mut session = Session::at(paths.clone()).unwrap();
    assert!(
        session.config.welcomed(),
        "the welcome would come back at the next start"
    );
    assert_eq!(
        session.config.sync,
        Some(tisty_core::config::Sync::alone()),
        "staying alone was the choice and nothing shared needed stopping"
    );
    assert_eq!(
        session.config.guide_sowing, None,
        "the guide would be finished over the restored documents"
    );
    assert!(
        !session.state.docs.values().any(|one| one.sown),
        "a guide was sown over the restored documents"
    );
    assert!(!paths.data().join(docs::SOWN_APART).exists());
    assert!(
        session
            .state
            .docs
            .values()
            .any(|one| one.file == mine.id && !one.sown),
        "the person's document is gone"
    );
    session.sow_if_due();
    assert!(
        session.state.lists.is_empty() && session.state.folders.is_empty(),
        "the example lists came back over what was restored"
    );
}
