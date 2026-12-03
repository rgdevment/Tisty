fn arrived(
    one: &Machine,
    shared: &Path,
    id: &str,
    body: &str,
    wrote: tisty_core::history::Hand,
) -> Moved {
    theirs(shared, id, body);
    let at = shared.join("docs").join(format!("{id}.md"));
    let printed = std::collections::BTreeMap::from([(
        id.to_string(),
        super::papers::Answers {
            newest: tisty_core::docs::print_of(&at).unwrap(),
            wrote: Some(wrote),
            ..Default::default()
        },
    )]);
    super::papers::carry_papers_leaning_on(
        &one.data,
        shared,
        &[id.to_string()],
        &[],
        None,
        Some(&printed),
        &|_, _| false,
        &|_| false,
        false,
        false,
        true,
        false,
        &mut |_| {},
    )
    .unwrap()
}

#[test]
fn what_arrives_keeps_what_stood_here_by_the_cut_and_not_on_every_arrival() {
    let one = machine("dev_a");
    let shared = tempfile::tempdir().unwrap();
    let id = "dev_a-0001";
    paper(&one, id, "# antes\n");
    theirs(shared.path(), id, "# antes\n");
    carry_papers(&one.data, shared.path(), &[id.to_string()]).unwrap();
    let at = |minutes: i64| jiff::Timestamp::from_second(1_800_000_000 + minutes * 60).unwrap();
    let claude = Some("Claude Code".to_string());

    for (body, wrote) in [
        ("# uno\n", (at(0), None)),
        ("# uno y dos\n", (at(5), None)),
        ("# uno, dos y tres\n", (at(6), claude.clone())),
        ("# uno, dos, tres y cuatro\n", (at(50), claude.clone())),
        ("# y cinco\n", (at(51), claude)),
    ] {
        let done = arrived(&one, shared.path(), id, body, wrote);
        assert_eq!(done.brought, 1, "{body}");
    }

    let kept: std::collections::BTreeSet<String> = tisty_core::history::versions(&one.data, id)
        .into_iter()
        .map(|one| one.print)
        .collect();
    let told = tisty_core::docs::print_of_text;
    assert_eq!(
        kept,
        std::collections::BTreeSet::from([
            told("# antes\n"),
            told("# uno y dos\n"),
            told("# uno, dos y tres\n"),
        ]),
        "one version when nobody had told the history, one when another hand wrote, one after the quiet"
    );
    assert!(
        tisty_core::history::back(&one.data, id).is_none(),
        "a body the log answers for takes no step back"
    );
    assert!(
        !shared.path().join(tisty_core::history::FOLDER).exists(),
        "the history travelled to the meeting place"
    );
}

#[test]
fn keeping_theirs_leaves_what_was_here_in_its_history() {
    let one = machine("dev_a");
    let shared = tempfile::tempdir().unwrap();
    at_odds(&one, shared.path());

    settle(&one.data, shared.path(), "dev_a-0001", Keep::Theirs, None).unwrap();

    let kept = tisty_core::history::versions(&one.data, "dev_a-0001");
    assert_eq!(kept.len(), 1);
    assert_eq!(
        tisty_core::history::read(&one.data, "dev_a-0001", &kept[0].print).as_deref(),
        Some("# Minuta\n\nlo mio")
    );
    assert!(!shared.path().join(tisty_core::history::FOLDER).exists());
}

#[test]
fn a_clean_join_keeps_what_this_side_said_before_it() {
    let one = machine("dev_a");
    let shared = tempfile::tempdir().unwrap();
    let here = one.data.join(PAPERS);
    let there = shared.path().join(PAPERS);
    let mine = "# Kit\n\nla introduccion del mac\n\nel cuerpo\n\nel cierre\n";
    filed(&one, "uno-0001", "# Kit\n\nla introduccion\n\nel cuerpo\n\nel cierre\n");
    carry_papers(&one.data, shared.path(), &["uno-0001".into()]).unwrap();
    let person = tisty_core::history::Writer::now(&one.data, None);
    tisty_core::docs::write_by(&here, &person, "uno-0001", mine).unwrap();
    wrote_body(
        &there,
        "uno-0001",
        "# Kit\n\nla introduccion\n\nel cuerpo\n\nel cierre\n\nlo de windows\n",
    );

    let done = carry_papers(&one.data, shared.path(), &["uno-0001".into()]).unwrap();

    assert_eq!(done.joined, vec!["uno-0001".to_string()]);
    let kept: Vec<String> = tisty_core::history::versions(&one.data, "uno-0001")
        .into_iter()
        .map(|one| one.print)
        .collect();
    assert!(
        kept.contains(&tisty_core::docs::print_of_text(mine)),
        "the same person wrote here a moment before, and the join still has to keep it"
    );
}

#[test]
fn a_body_landing_where_none_stood_tells_its_writer_to_the_next_arrival() {
    let one = machine("dev_a");
    let shared = tempfile::tempdir().unwrap();
    let id = "dev_b-0001";
    let at = |minutes: i64| jiff::Timestamp::from_second(1_800_000_000 + minutes * 60).unwrap();
    let claude = Some("Claude Code".to_string());
    let kept = || -> Vec<String> {
        tisty_core::history::versions(&one.data, id)
            .into_iter()
            .map(|one| one.print)
            .collect()
    };

    let landed = arrived(&one, shared.path(), id, "# uno\n", (at(0), claude.clone()));
    assert_eq!(landed.brought, 1);
    arrived(&one, shared.path(), id, "# uno y dos\n", (at(5), claude));
    assert!(
        kept().is_empty(),
        "the same hand wrote again five minutes after the body landed, and a version was cut"
    );

    arrived(&one, shared.path(), id, "# y tres\n", (at(6), None));
    assert_eq!(
        kept(),
        vec![tisty_core::docs::print_of_text("# uno y dos\n")],
        "another hand wrote, and what stood here was not kept"
    );
}

const ID_BOTH: &str = "dev_a-0001";
const MINE_BOTH: &str = "# Minuta\n\nlo mio\n";
const THEIRS_BOTH: &str = "# Minuta\n\nlo suyo\n";

/// Both machines changed the same line since the last round, so no join exists.
fn at_odds_under(
    shut: &[String],
    says: impl FnOnce(&str, &str) -> Option<super::papers::Answers>,
) -> (Machine, tempfile::TempDir, Moved) {
    let one = machine("dev_a");
    let shared = tempfile::tempdir().unwrap();
    let alive = [ID_BOTH.to_string()];
    paper(&one, ID_BOTH, "# Minuta");
    carry_papers(&one.data, shared.path(), &alive).unwrap();
    let person = tisty_core::history::Writer::now(&one.data, None);
    tisty_core::docs::write_by(&one.data.join(PAPERS), &person, ID_BOTH, MINE_BOTH).unwrap();
    theirs(shared.path(), ID_BOTH, THEIRS_BOTH);
    let printed = says(
        &tisty_core::docs::print_of_text(MINE_BOTH),
        &tisty_core::docs::print_of_text(THEIRS_BOTH),
    )
    .map(|answers| std::collections::BTreeMap::from([(ID_BOTH.to_string(), answers)]));
    let done = super::papers::carry_papers_leaning_on(
        &one.data,
        shared.path(),
        &alive,
        shut,
        None,
        printed.as_ref(),
        &|_, _| false,
        &|_| false,
        false,
        false,
        true,
        false,
        &mut |_| {},
    )
    .unwrap();
    (one, shared, done)
}

fn newest_is(
    newest: &str,
    own: Option<&str>,
    others: &[&str],
) -> Option<super::papers::Answers> {
    Some(super::papers::Answers {
        newest: Some(newest.to_string()),
        own: own.map(str::to_string),
        others: others.iter().map(|one| one.to_string()).collect(),
        behind: false,
        wrote: None,
    })
}

fn kept_prints(one: &Machine) -> Vec<String> {
    tisty_core::history::versions(&one.data, ID_BOTH)
        .into_iter()
        .map(|one| one.print)
        .collect()
}

#[test]
fn two_versions_that_cannot_be_joined_go_to_the_newer_one_the_log_names_as_theirs() {
    let (one, _shared, done) =
        at_odds_under(&[], |mine, theirs| newest_is(theirs, Some(mine), &[]));

    assert_eq!(body(&one.data, ID_BOTH), THEIRS_BOTH);
    assert!(done.undecided.is_empty(), "it asked about a settled one");
    assert_eq!(done.arrived, vec![ID_BOTH.to_string()]);
    assert_eq!(done.brought, 1);
    assert!(
        kept_prints(&one).contains(&tisty_core::docs::print_of_text(MINE_BOTH)),
        "the version that lost was not kept, even within the quiet half hour"
    );
}

#[test]
fn ours_known_only_among_the_others_still_lets_the_newer_theirs_decide() {
    let (one, _shared, done) =
        at_odds_under(&[], |mine, theirs| newest_is(theirs, None, &[mine]));

    assert_eq!(body(&one.data, ID_BOTH), THEIRS_BOTH);
    assert!(done.undecided.is_empty());
    assert_eq!(done.arrived, vec![ID_BOTH.to_string()]);
    assert!(kept_prints(&one).contains(&tisty_core::docs::print_of_text(MINE_BOTH)));
}

#[test]
fn two_versions_that_cannot_be_joined_stay_ours_when_the_log_names_ours_the_newer() {
    let (one, shared, done) =
        at_odds_under(&[], |mine, theirs| newest_is(mine, None, &[theirs]));

    assert_eq!(body(&one.data, ID_BOTH), MINE_BOTH);
    assert!(done.undecided.is_empty());
    assert!(done.arrived.is_empty());
    assert!(
        kept_prints(&one).contains(&tisty_core::docs::print_of_text(THEIRS_BOTH)),
        "theirs, which lost, was not kept"
    );
    assert_eq!(
        tisty_core::docs::read_carried(&one.data, ID_BOTH).as_deref(),
        Some(THEIRS_BOTH),
        "their side is not the base this one grew from"
    );

    let next = carry_papers(&one.data, shared.path(), &[ID_BOTH.to_string()]).unwrap();

    assert!(next.undecided.is_empty());
    assert_eq!(next.sent, 1, "ours was not sent on the next round");
    assert_eq!(body(shared.path(), ID_BOTH), MINE_BOTH);
}

#[test]
fn without_a_log_two_versions_that_cannot_be_joined_are_still_put_to_the_person() {
    let (one, _shared, done) = at_odds_under(&[], |_, _| None);

    assert_eq!(done.undecided.len(), 1);
    assert_eq!(body(&one.data, ID_BOTH), MINE_BOTH);
    assert!(done.arrived.is_empty());
}

#[test]
fn a_log_missing_one_of_the_two_prints_leaves_the_question_to_the_person() {
    let (one, _shared, done) = at_odds_under(&[], |_, theirs| newest_is(theirs, None, &[]));
    assert_eq!(done.undecided.len(), 1, "ours unknown to the log");
    assert_eq!(body(&one.data, ID_BOTH), MINE_BOTH);

    let (one, _shared, done) = at_odds_under(&[], |mine, _| newest_is(mine, None, &[]));
    assert_eq!(done.undecided.len(), 1, "theirs unknown to the log");
    assert_eq!(body(&one.data, ID_BOTH), MINE_BOTH);
}

#[test]
fn a_log_whose_newest_is_a_third_print_leaves_the_question_to_the_person() {
    let (one, _shared, done) = at_odds_under(&[], |mine, theirs| {
        newest_is("una-tercera", Some(mine), &[theirs])
    });

    assert_eq!(done.undecided.len(), 1);
    assert_eq!(body(&one.data, ID_BOTH), MINE_BOTH);
}

#[test]
fn a_locked_document_is_put_to_the_person_even_when_the_log_names_the_newer() {
    let (one, _shared, done) = at_odds_under(&[ID_BOTH.to_string()], |mine, theirs| {
        newest_is(theirs, Some(mine), &[])
    });

    assert_eq!(done.undecided.len(), 1);
    assert_eq!(body(&one.data, ID_BOTH), MINE_BOTH);
}

#[test]
fn keeping_mine_leaves_theirs_in_the_history_and_the_folder_holding_mine() {
    let one = machine("dev_a");
    let shared = tempfile::tempdir().unwrap();
    at_odds(&one, shared.path());

    settle(&one.data, shared.path(), "dev_a-0001", Keep::Mine, None).unwrap();

    let kept = tisty_core::history::versions(&one.data, "dev_a-0001");
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].print, tisty_core::docs::print_of_text("# Minuta

lo suyo"));
    assert_eq!(
        tisty_core::history::read(&one.data, "dev_a-0001", &kept[0].print).as_deref(),
        Some("# Minuta

lo suyo")
    );
    assert_eq!(body(shared.path(), "dev_a-0001"), "# Minuta

lo mio");
}

#[test]
fn keeping_mine_when_both_are_identical_keeps_no_new_version() {
    let one = machine("dev_a");
    let shared = tempfile::tempdir().unwrap();
    at_odds(&one, shared.path());
    theirs(shared.path(), "dev_a-0001", "# Minuta

lo mio");

    settle(&one.data, shared.path(), "dev_a-0001", Keep::Mine, None).unwrap();

    assert!(tisty_core::history::versions(&one.data, "dev_a-0001").is_empty());
    assert_eq!(body(shared.path(), "dev_a-0001"), "# Minuta

lo mio");
}
