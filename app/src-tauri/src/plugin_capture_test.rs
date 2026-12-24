use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Barrier, Mutex};

use tisty_plugin::contributes::Contributes;
use tisty_plugin::locale::Said;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

use super::*;

const SOON: Duration = Duration::from_secs(5);
const SHORT: Duration = Duration::from_millis(60);

fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    }
}

fn record(id: &str, provenance: Provenance, granted: &[&str]) -> Installed {
    let granted: Vec<Grant> = granted.iter().map(|one| grant(one)).collect();
    Installed {
        id: id.to_owned(),
        name: format!("Name of {id}"),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        sealed_by: None,
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn mode(id: &str, most: Option<usize>) -> Capture {
    Capture {
        id: id.to_owned(),
        title: format!("Title {id}"),
        icon: "pencil".to_owned(),
        hint: "Say it".to_owned(),
        to: "the notebook".to_owned(),
        most,
    }
}

fn opened(id: &str, modes: Vec<Capture>) -> Opened {
    Opened {
        id: id.to_owned(),
        print: "abc".to_owned(),
        name: format!("Name of {id}"),
        provenance: "reviewed",
        contributes: Contributes {
            commands: vec![],
            views: vec![],
            bars: vec![],
            blocks: vec![],
            settings: vec![],
            sheets: vec![],
            captures: modes,
            create: vec![],
            trees: vec![],
            cards: vec![],
        },
        draws_mermaid: false,
        lent_everywhere: false,
        sleeps: false,
        together: false,
        off: Vec::new(),
        granted: vec![PERMISSION.to_owned()],
        locales: BTreeMap::new(),
        hears: vec![],
        theme: None,
        uses: vec![],
        files: BTreeMap::new(),
    }
}

// A community plugin that may take words in its mode `note`.
fn community(id: &str) -> (Installed, Opened) {
    (
        record(id, Provenance::Listed, &[PERMISSION]),
        opened(id, vec![mode("note", None)]),
    )
}

fn official() -> (Installed, Opened) {
    (
        record("diary", Provenance::ReviewedToChangeTisty, &[PERMISSION]),
        opened("diary", vec![mode("note", None)]),
    )
}

fn kept_in(all: &[(Installed, Opened)]) -> (Captures, Approved) {
    let captures = Captures::default();
    let approved = Approved::default();
    captures.keep(all.iter().map(|(record, opened)| (record, opened)));
    for (record, _) in all {
        assert!(approved.open(record.clone()));
    }
    (captures, approved)
}

fn plugins(modes: &[Modes]) -> Vec<&str> {
    modes.iter().map(|one| one.plugin.as_str()).collect()
}

fn refused(answer: Answer<()>) -> (&'static str, Option<String>) {
    let why = answer.unwrap_err();
    (why.code, why.name)
}

fn answering(captures: &Captures, how: Ended) -> impl FnOnce(Handed) -> bool + '_ {
    move |handed| {
        captures.answered(&handed.ticket, how);
        true
    }
}

fn nothing_waits(captures: &Captures) {
    assert!(captures.waiting.lock().unwrap().is_empty());
}

#[test]
fn only_plugins_open_and_allowed_are_offered_and_tisty_own_come_first() {
    let all = [community("zeta"), official(), community("alpha")];
    let (captures, approved) = kept_in(&all);

    assert_eq!(
        plugins(&captures.offered(&approved)),
        ["diary", "alpha", "zeta"]
    );
    assert!(captures.offered(&approved)[0].official);
    assert!(!captures.offered(&approved)[1].official);
}

#[test]
fn a_plugin_that_is_not_open_or_has_no_modes_is_not_offered() {
    let none = (
        record("bare", Provenance::Listed, &[PERMISSION]),
        opened("bare", vec![]),
    );
    let all = [community("alpha"), none];
    let captures = Captures::default();
    let approved = Approved::default();
    captures.keep(all.iter().map(|(record, opened)| (record, opened)));
    assert!(approved.open(all[1].0.clone()));

    assert!(captures.offered(&approved).is_empty());
}

#[test]
fn a_plugin_without_the_permission_or_above_its_ceiling_is_not_offered() {
    let without = (
        record("without", Provenance::Listed, &[]),
        opened("without", vec![mode("note", None)]),
    );
    // Risky is past what a loose plugin may hold, whatever its record says.
    let loose = (
        record("loose", Provenance::Loose, &[PERMISSION]),
        opened("loose", vec![mode("note", None)]),
    );
    let all = [community("alpha"), without, loose];
    let (captures, approved) = kept_in(&all);

    assert_eq!(plugins(&captures.offered(&approved)), ["alpha"]);
}

#[test]
fn it_stops_offering_as_soon_as_the_plugin_is_closed_or_loses_the_permission() {
    let all = [community("alpha"), community("beta")];
    let (captures, approved) = kept_in(&all);
    assert_eq!(plugins(&captures.offered(&approved)), ["alpha", "beta"]);

    approved.keep([all[1].0.clone()]);
    assert_eq!(plugins(&captures.offered(&approved)), ["beta"]);

    approved.renew(record("beta", Provenance::Listed, &[]));
    assert!(captures.offered(&approved).is_empty());
}

#[test]
fn a_fresh_reading_replaces_the_modes_kept_before() {
    let (captures, approved) = kept_in(&[community("alpha")]);

    let beta = [community("beta")];
    captures.keep(beta.iter().map(|(record, opened)| (record, opened)));
    assert!(approved.open(beta[0].0.clone()));

    assert_eq!(plugins(&captures.offered(&approved)), ["beta"]);
}

#[test]
fn what_is_offered_carries_the_name_the_modes_and_their_words_by_language() {
    let (record, mut opened) = community("alpha");
    let said = Said {
        name: Some("Cuaderno".to_owned()),
        captures: BTreeMap::from([(
            "note".to_owned(),
            tisty_plugin::locale::SaidCapture {
                title: Some("Nota".to_owned()),
                ..Default::default()
            },
        )]),
        ..Default::default()
    };
    opened.locales.insert("es".to_owned(), said);
    let (captures, approved) = kept_in(&[(record, opened)]);

    let offered = captures.offered(&approved);

    assert_eq!(offered[0].name, "Name of alpha");
    assert_eq!(offered[0].captures, vec![mode("note", None)]);
    assert_eq!(offered[0].locales["es"].name.as_deref(), Some("Cuaderno"));
    assert_eq!(
        offered[0].locales["es"].captures["note"].title.as_deref(),
        Some("Nota")
    );
    let json = serde_json::to_value(&offered[0]).unwrap();
    assert_eq!(json["official"], false);
    assert_eq!(json["locales"]["es"]["captures"]["note"]["title"], "Nota");
}

#[test]
fn words_kept_by_the_plugin_settle_as_kept() {
    let (captures, approved) = kept_in(&[community("alpha")]);
    let seen = Mutex::new(None);

    let answer = captures.deliver(&approved, "alpha", "note", "hello", SOON, |handed| {
        *seen.lock().unwrap() = Some(handed.clone());
        captures.answered(&handed.ticket, Ended::Kept);
        true
    });

    assert!(answer.is_ok());
    let handed = seen.into_inner().unwrap().unwrap();
    assert_eq!(
        (
            handed.plugin.as_str(),
            handed.mode.as_str(),
            handed.text.as_str()
        ),
        ("alpha", "note", "hello")
    );
    assert!(!handed.ticket.is_empty());
    nothing_waits(&captures);
}

#[test]
fn the_plugin_is_never_called_when_it_is_closed_not_allowed_or_above_its_ceiling() {
    // Risky is past what a loose plugin may hold, whatever its record says.
    let loose = (
        record("loose", Provenance::Loose, &[PERMISSION]),
        opened("loose", vec![mode("note", None)]),
    );
    let (captures, approved) = kept_in(&[community("alpha"), community("beta"), loose]);
    approved.renew(record("beta", Provenance::Listed, &[]));
    approved.keep([
        record("beta", Provenance::Listed, &[]),
        record("loose", Provenance::Loose, &[PERMISSION]),
    ]);
    let called = Cell::new(false);
    let go = |plugin: &str| {
        captures.deliver(&approved, plugin, "note", "hi", SOON, |_| {
            called.set(true);
            true
        })
    };

    // alpha was closed by the last `keep`; beta lost the permission; loose never could hold it.
    for plugin in ["alpha", "beta", "loose", "unknown"] {
        assert_eq!(refused(go(plugin)), ("captureOff", None), "{plugin}");
    }
    assert!(!called.get());
    nothing_waits(&captures);
}

#[test]
fn a_plugin_still_open_and_allowed_is_called() {
    let (captures, approved) = kept_in(&[community("alpha")]);
    let called = Cell::new(false);

    let answer = captures.deliver(&approved, "alpha", "note", "hi", SOON, |handed| {
        called.set(true);
        captures.answered(&handed.ticket, Ended::Kept);
        true
    });

    assert!(answer.is_ok());
    assert!(called.get());
}

#[test]
fn a_mode_of_another_plugin_is_not_taken_even_if_the_other_one_has_it() {
    let alpha = (
        record("alpha", Provenance::Listed, &[PERMISSION]),
        opened("alpha", vec![mode("note", None)]),
    );
    let beta = (
        record("beta", Provenance::Listed, &[PERMISSION]),
        opened("beta", vec![mode("only-beta", None)]),
    );
    let (captures, approved) = kept_in(&[alpha, beta]);
    let called = Cell::new(false);

    let answer = captures.deliver(&approved, "alpha", "only-beta", "hi", SOON, |_| {
        called.set(true);
        true
    });

    assert_eq!(refused(answer), ("captureOff", None));
    assert!(!called.get());
}

#[test]
fn empty_or_too_long_words_never_reach_the_plugin() {
    let (record, _) = community("alpha");
    let short = opened("alpha", vec![mode("note", Some(3))]);
    let (captures, approved) = kept_in(&[(record, short)]);
    let called = Cell::new(false);
    let go = |text: &str| {
        captures.deliver(&approved, "alpha", "note", text, SOON, |_| {
            called.set(true);
            true
        })
    };

    assert_eq!(refused(go("  ")), ("untitled", None));
    assert_eq!(refused(go("abcd")), ("captureTooLong", None));
    assert!(!called.get());
}

#[test]
fn a_refusal_with_a_reason_is_shown_under_the_plugin_name_with_that_reason() {
    let (captures, approved) = kept_in(&[community("alpha")]);

    let answer = captures.deliver(
        &approved,
        "alpha",
        "note",
        "hi",
        SOON,
        answering(&captures, Ended::Refused("The notebook is full".to_owned())),
    );

    assert_eq!(
        refused(answer),
        ("captureSaid", Some("The notebook is full".to_owned()))
    );
}

#[test]
fn a_reason_that_cannot_be_shown_counts_as_a_failure() {
    let (captures, approved) = kept_in(&[community("alpha")]);
    let long = "a".repeat(201);

    for said in ["one\ntwo", "", long.as_str(), "a\u{202e}b"] {
        let answer = captures.deliver(
            &approved,
            "alpha",
            "note",
            "hi",
            SOON,
            answering(&captures, Ended::Refused(said.to_owned())),
        );
        assert_eq!(refused(answer), ("captureFailed", None), "{said:?}");
    }
}

#[test]
fn a_plugin_that_says_off_or_failed_leaves_the_words_with_the_person() {
    let (captures, approved) = kept_in(&[community("alpha")]);

    let off = captures.deliver(
        &approved,
        "alpha",
        "note",
        "hi",
        SOON,
        answering(&captures, Ended::Off),
    );
    let failed = captures.deliver(
        &approved,
        "alpha",
        "note",
        "hi",
        SOON,
        answering(&captures, Ended::Failed),
    );

    assert_eq!(refused(off), ("captureOff", None));
    assert_eq!(refused(failed), ("captureFailed", None));
    nothing_waits(&captures);
}

#[test]
fn when_the_window_cannot_hand_the_words_over_nothing_is_waited_for() {
    let (captures, approved) = kept_in(&[community("alpha")]);
    let began = std::time::Instant::now();

    let answer = captures.deliver(&approved, "alpha", "note", "hi", SOON, |_| false);

    assert_eq!(refused(answer), ("captureOff", None));
    assert!(began.elapsed() < SOON);
    nothing_waits(&captures);
}

#[test]
fn no_answer_in_time_is_slow_and_a_late_one_breaks_nothing() {
    let (captures, approved) = kept_in(&[community("alpha")]);
    let ticket = Mutex::new(String::new());

    let answer = captures.deliver(&approved, "alpha", "note", "hi", SHORT, |handed| {
        *ticket.lock().unwrap() = handed.ticket;
        true
    });

    assert_eq!(refused(answer), ("captureSlow", None));
    nothing_waits(&captures);

    // Said after the wait is over: nobody listens, and nothing is left behind.
    captures.answered(&ticket.into_inner().unwrap(), Ended::Kept);
    captures.answered("not a ticket at all", Ended::Kept);
    nothing_waits(&captures);

    let next = captures.deliver(
        &approved,
        "alpha",
        "note",
        "again",
        SOON,
        answering(&captures, Ended::Kept),
    );
    assert!(next.is_ok());
}

#[test]
fn a_plugin_cut_off_before_it_answered_is_slow_and_not_a_failure() {
    let (captures, approved) = kept_in(&[community("alpha")]);

    let answer = captures.deliver(
        &approved,
        "alpha",
        "note",
        "hi",
        SOON,
        answering(&captures, Ended::Slow),
    );

    assert_eq!(refused(answer), ("captureSlow", None));
}

#[test]
fn an_answer_for_one_ticket_never_settles_another_delivery() {
    let (captures, approved) = kept_in(&[community("alpha")]);

    let answer = captures.deliver(&approved, "alpha", "note", "hi", SHORT, |_| {
        captures.answered("someone-else's-ticket", Ended::Kept);
        true
    });

    assert_eq!(refused(answer), ("captureSlow", None));
}

#[test]
fn two_deliveries_at_once_each_receive_their_own_answer() {
    let (captures, approved) = kept_in(&[community("alpha"), community("beta")]);
    let both_handed = Barrier::new(2);
    let tickets = Mutex::new(Vec::new());
    let deliver = |plugin: &'static str| {
        captures.deliver(&approved, plugin, "note", "hi", SOON, |handed| {
            tickets.lock().unwrap().push(handed.ticket.clone());
            // Neither answers before both are waiting.
            both_handed.wait();
            captures.answered(&handed.ticket, Ended::Refused(format!("said by {plugin}")));
            true
        })
    };

    let (one, other) = std::thread::scope(|scope| {
        let one = scope.spawn(|| deliver("alpha"));
        let other = scope.spawn(|| deliver("beta"));
        (one.join().unwrap(), other.join().unwrap())
    });

    assert_eq!(
        refused(one),
        ("captureSaid", Some("said by alpha".to_owned()))
    );
    assert_eq!(
        refused(other),
        ("captureSaid", Some("said by beta".to_owned()))
    );
    let tickets = tickets.into_inner().unwrap();
    assert_eq!(tickets.len(), 2);
    assert_ne!(tickets[0], tickets[1]);
    nothing_waits(&captures);
}

#[test]
fn the_window_words_of_an_ending_are_read_as_they_are_sent() {
    let read = |json: &str| serde_json::from_str::<Ended>(json).unwrap();

    assert_eq!(read(r#"{"how":"kept"}"#), Ended::Kept);
    assert_eq!(read(r#"{"how":"off"}"#), Ended::Off);
    assert_eq!(read(r#"{"how":"slow"}"#), Ended::Slow);
    assert_eq!(read(r#"{"how":"failed"}"#), Ended::Failed);
    assert_eq!(
        read(r#"{"how":"refused","said":"no"}"#),
        Ended::Refused("no".to_owned())
    );
    assert!(serde_json::from_str::<Ended>(r#"{"how":"maybe"}"#).is_err());
}

#[test]
fn the_words_on_their_way_are_sent_with_their_ticket_plugin_mode_and_text() {
    let handed = Handed {
        ticket: "t".to_owned(),
        plugin: "alpha".to_owned(),
        mode: "note".to_owned(),
        text: "hi".to_owned(),
    };

    assert_eq!(
        serde_json::to_value(&handed).unwrap(),
        serde_json::json!({"ticket":"t","plugin":"alpha","mode":"note","text":"hi"})
    );
}
