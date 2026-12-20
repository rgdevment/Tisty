use tisty_core::event::DeviceKind;
use tisty_core::{Config, DeviceId, Event, Paths, State, Store};

use super::*;

const AGENT: &str = "dev_agent";

fn cut_passed() -> Timestamp {
    policy::POLICY_FROM + jiff::SignedDuration::from_hours(1)
}

fn before_the_cut() -> Timestamp {
    policy::POLICY_FROM - jiff::SignedDuration::from_hours(24 * 30)
}

fn paths(tmp: &tempfile::TempDir) -> Paths {
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    paths
}

fn written(paths: &Paths, by: &str, at: Timestamp, op: Op) {
    Store::open(paths.store(), DeviceId(by.into()))
        .unwrap()
        .append_event(&Event::new(DeviceId(by.into()), at, op))
        .unwrap();
}

fn mine(paths: &Paths) -> String {
    Config::load_or_init(paths).unwrap().device_id.0
}

fn session_at(paths: Paths) -> Session {
    Session::at(paths).unwrap()
}

// The log runs past the cut, so what the session writes next is dated past it too.
fn past_the_cut() -> (tempfile::TempDir, Session) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let me = mine(&paths);
    written(&paths, &me, cut_passed(), Op::DiaryAgents { open: false });
    (tmp, session_at(paths))
}

fn replayed(session: &Session) -> State {
    let paths = &session.paths;
    State::replay(
        &Store::open(paths.store(), session.config.device_id.clone())
            .unwrap()
            .read_all()
            .unwrap(),
    )
}

#[test]
fn before_the_cut_ask_is_refused_says_when_and_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let mut session = session_at(paths(&tmp));
    let was = replayed(&session).asks;

    let refused = set(&mut session, "ask", before_the_cut()).unwrap_err();
    assert_eq!(refused.code, "policyNotYet");
    let told = read(&session, before_the_cut());
    assert_eq!(told.agents, "closed");
    assert_eq!(told.asks_from, Some(policy::POLICY_FROM.to_string()));
    assert_eq!(replayed(&session).policies, State::default().policies);
    assert_eq!(replayed(&session).asks, was);
    assert_eq!(read(&session, cut_passed()).asks_from, None);
}

#[test]
fn open_and_closed_write_the_diary_door_as_today_before_the_cut() {
    let tmp = tempfile::tempdir().unwrap();
    let mut session = session_at(paths(&tmp));
    set(&mut session, "open", before_the_cut()).unwrap();
    assert!(session.state.diary_open);
    assert_eq!(read(&session, before_the_cut()).agents, "open");
    set(&mut session, "closed", before_the_cut()).unwrap();
    assert!(!replayed(&session).diary_open);
    assert!(set(&mut session, "wide", before_the_cut()).is_err());
}

#[test]
fn ask_shuts_the_old_door_then_writes_the_policy_in_one_batch() {
    let (_tmp, mut session) = past_the_cut();
    set(&mut session, "open", cut_passed()).unwrap();
    set(&mut session, "ask", cut_passed()).unwrap();

    assert_eq!(read(&session, cut_passed()).agents, "ask");
    let whole = replayed(&session);
    assert!(
        !whole.diary_open,
        "a build that reads only the old door sees it shut"
    );
    assert_eq!(policy::of(&whole, policy::DIARY).agents, Agents::Ask);
    let told = Store::open(session.paths.store(), session.config.device_id.clone())
        .unwrap()
        .read_all()
        .unwrap();
    let last: Vec<&Op> = told.iter().rev().take(2).map(|one| &one.op).collect();
    assert!(matches!(last[0], Op::DocPolicy(_)), "{last:?}");
    assert!(
        matches!(last[1], Op::DiaryAgents { open: false }),
        "{last:?}"
    );
    assert_eq!(told[told.len() - 1].batch, told[told.len() - 2].batch);
    assert!(told[told.len() - 1].batch.is_some());

    crate::answers::diary::agents_turned(&mut session, false).unwrap();
    assert_eq!(
        read(&session, cut_passed()).agents,
        "closed",
        "the diary's own lock shuts an asking diary"
    );
}

#[test]
fn a_computer_still_behind_is_named_and_no_policy_is_written() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let me = mine(&paths);
    written(&paths, &me, cut_passed(), Op::DiaryAgents { open: false });
    written(
        &paths,
        "dev_laptop",
        cut_passed(),
        Op::DeviceJoin {
            d: DeviceId("dev_laptop".into()),
            k: Some(DeviceKind::Machine),
            p: None,
        },
    );
    let mut session = session_at(paths);
    assert_eq!(read(&session, cut_passed()).behind.len(), 1);
    let refused = set(&mut session, "ask", cut_passed()).unwrap_err();
    assert_eq!(refused.code, "policyBehind");
    assert_eq!(
        policy::of(&replayed(&session), policy::DIARY).agents,
        Agents::Closed
    );
}

fn asked_by_an_agent(paths: &Paths, doc: ulid::Ulid) -> ulid::Ulid {
    let id = ulid::Ulid::generate();
    let at = cut_passed() + jiff::SignedDuration::from_mins(1);
    written(
        paths,
        AGENT,
        at,
        Op::DeviceJoin {
            d: DeviceId(AGENT.into()),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    );
    written(
        paths,
        AGENT,
        at + jiff::SignedDuration::from_secs(1),
        Op::DocAsk(Asking {
            id,
            d: Step::Ask { doc },
        }),
    );
    id
}

#[test]
fn the_person_answers_an_ask_and_may_take_a_yes_back() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let me = mine(&paths);
    written(&paths, &me, cut_passed(), Op::DiaryAgents { open: false });
    let id = asked_by_an_agent(&paths, ulid::Ulid::generate());
    let mut session = session_at(paths);

    let waiting = read(&session, cut_passed()).asks;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].id, id.to_string());
    assert_eq!(waiting[0].answer, None);

    answer(&mut session, &id.to_string(), "always").unwrap();
    assert_eq!(read(&session, cut_passed()).asks[0].answer, Some("always"));
    answer(&mut session, &id.to_string(), "no").unwrap();
    assert!(
        read(&session, cut_passed()).asks.is_empty(),
        "a no leaves nothing to answer"
    );
    let whole = replayed(&session);
    assert_eq!(
        asks::let_in(&whole, &DeviceId(AGENT.into()), whole.asks.asked[&id].doc),
        None
    );

    assert_eq!(
        answer(&mut session, "not-an-id", "no").unwrap_err().code,
        "invalid"
    );
    assert_eq!(
        answer(&mut session, &ulid::Ulid::generate().to_string(), "no")
            .unwrap_err()
            .code,
        "askGone"
    );
    assert_eq!(
        answer(&mut session, &id.to_string(), "maybe")
            .unwrap_err()
            .code,
        "invalid"
    );
}

#[test]
fn a_yes_for_once_on_a_spent_ask_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let me = mine(&paths);
    written(&paths, &me, cut_passed(), Op::DiaryAgents { open: false });
    let id = asked_by_an_agent(&paths, ulid::Ulid::generate());
    let mut session = session_at(paths.clone());
    answer(&mut session, &id.to_string(), "once").unwrap();
    written(
        &paths,
        AGENT,
        cut_passed() + jiff::SignedDuration::from_mins(5),
        Op::DocAsk(Asking { id, d: Step::Spend }),
    );
    let mut session = session_at(paths);
    assert!(read(&session, cut_passed()).asks.is_empty());
    assert_eq!(
        answer(&mut session, &id.to_string(), "once")
            .unwrap_err()
            .code,
        "askGone"
    );
}

// What an agent of that computer is left with, as its door reads the log.
fn agent_finds(session: &Session, doc: ulid::Ulid) -> bool {
    let mut state = replayed(session);
    policy::out_of_sight_for(
        &session.paths.docs(),
        &mut state,
        Some(&DeviceId(AGENT.into())),
        &std::collections::BTreeSet::new(),
    );
    state.docs.contains_key(&doc)
}

#[test]
fn closing_an_asking_diary_takes_back_a_standing_yes_and_opening_it_needs_none() {
    for wanted in ["closed", "open"] {
        let tmp = tempfile::tempdir().unwrap();
        let paths = paths(&tmp);
        let me = mine(&paths);
        written(&paths, &me, cut_passed(), Op::DiaryAgents { open: false });
        let body = "---\ndiary: on\n---\n# Diario 2027\n";
        let made = tisty_core::docs::create(&paths.docs(), &DeviceId(me.clone()), body).unwrap();
        let book = ulid::Ulid::generate();
        written(
            &paths,
            &me,
            cut_passed() + jiff::SignedDuration::from_secs(1),
            Op::DocAdd {
                id: book,
                d: tisty_core::event::DocAdd {
                    file: made.id,
                    order: "a0".into(),
                    said: Some(tisty_core::event::Said::of(body)),
                    ..Default::default()
                },
            },
        );
        let id = asked_by_an_agent(&paths, book);
        let mut session = session_at(paths);

        set(&mut session, "ask", cut_passed()).unwrap();
        assert!(!agent_finds(&session, book), "asked and not answered");
        answer(&mut session, &id.to_string(), "always").unwrap();
        assert!(agent_finds(&session, book), "let in for good");

        set(&mut session, wanted, cut_passed()).unwrap();
        assert_eq!(read(&session, cut_passed()).agents, wanted);
        assert_eq!(
            policy::of(&replayed(&session), policy::DIARY).agents,
            if wanted == "open" {
                Agents::Open
            } else {
                Agents::Closed
            }
        );
        assert_eq!(agent_finds(&session, book), wanted == "open");
        if wanted == "open" {
            answer(&mut session, &id.to_string(), "no").unwrap();
            assert!(agent_finds(&session, book), "open asks nobody");
        }
    }
}
