use super::*;
use tisty_core::event::ListAdd;

const NAMED: &str = "Captura 2026-11-29 a las 10.00";

fn opened(room: &std::path::Path) -> Session {
    let paths = tisty_core::Paths::new(room.join("data"), room.join("config"));
    Session::at(paths).unwrap()
}

fn carried(said: serde_json::Value) -> Option<Carried> {
    Some(serde_json::from_value(said).unwrap())
}

fn viewed(said: serde_json::Value) -> Option<View> {
    Some(serde_json::from_value(said).unwrap())
}

fn filing(
    session: &mut Session,
    text: &str,
    view: Option<View>,
    carried: Option<Carried>,
) -> Answer<Task> {
    filed(session, text, "es", view, None, None, carried)
}

fn listed(session: &mut Session, name: &str) -> ulid::Ulid {
    let id = ulid::Ulid::generate();
    let d = ListAdd {
        name: name.into(),
        order: "a0".into(),
        color: None,
    };
    session.commit_all(vec![Op::ListAdd { id, d }]).unwrap();
    id
}

#[test]
fn a_verbatim_title_that_looks_like_a_date_stays_whole_and_takes_the_days_date() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());

    let task = filing(
        &mut session,
        NAMED,
        viewed(serde_json::json!({ "window": "today" })),
        carried(serde_json::json!({ "verbatim": true })),
    )
    .unwrap();

    assert_eq!(task.title, NAMED);
    assert_eq!(task.date.unwrap().at.date(), today());
}

#[test]
fn a_verbatim_title_keeps_the_list_of_the_view() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let list = listed(&mut session, "Casa");

    let task = filing(
        &mut session,
        NAMED,
        viewed(serde_json::json!({ "list": list.to_string() })),
        carried(serde_json::json!({ "verbatim": true })),
    )
    .unwrap();

    assert_eq!(task.title, NAMED);
    assert_eq!(task.list, Some(list));
}

#[test]
fn without_verbatim_the_same_text_is_read_and_loses_its_date_words() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());

    let task = filing(&mut session, NAMED, None, None).unwrap();

    assert_ne!(task.title, NAMED);
    assert!(task.date.is_some());
}

#[test]
fn a_description_lands_trimmed_and_survives_a_reopen() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());

    let task = filing(
        &mut session,
        "informe",
        None,
        carried(serde_json::json!({ "described": "  ![a.png](a.png)\n\n[b.pdf](b.pdf)\n " })),
    )
    .unwrap();

    let body = "![a.png](a.png)\n\n[b.pdf](b.pdf)";
    assert_eq!(task.description.as_deref(), Some(body));
    drop(session);
    let again = opened(room.path());
    let stored = again.state.tasks.get(&task.id).unwrap();
    assert_eq!(stored.description.as_deref(), Some(body));
}

#[test]
fn a_description_over_the_limit_is_refused_and_no_task_is_made() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let huge = "x".repeat(tisty_core::state::WORDS_AT_MOST + 1);

    let refused = filing(
        &mut session,
        "informe",
        None,
        carried(serde_json::json!({ "described": huge })),
    )
    .unwrap_err();

    assert_eq!(refused.code, "textTooLong");
    assert!(session.state.tasks.is_empty());
}

#[test]
fn a_blank_description_adds_none() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());

    let task = filing(
        &mut session,
        "informe",
        None,
        carried(serde_json::json!({ "described": "  \n " })),
    )
    .unwrap();

    assert_eq!(task.description, None);
}
