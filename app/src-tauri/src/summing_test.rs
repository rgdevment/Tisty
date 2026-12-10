use super::held_up;
use tisty_core::event::DocAdd;
use tisty_core::model::TaskId;
use tisty_core::{DeviceId, Event, Op, Paths, State, Task};
use ulid::Ulid;

fn at(second: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_800_000_000 + second).unwrap()
}

fn home() -> (tempfile::TempDir, Paths) {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    (room, paths)
}

fn page(said: &str) -> String {
    let body = "---\ntask: x\n---\n\n## Pasos\n\n- [ ] Firmar\n\n## Notas\n";
    tisty_core::task_state::stated(body, said, "es")
}

fn kept(
    paths: &Paths,
    state: &mut State,
    title: &str,
    said: Option<&str>,
    whole: Option<TaskId>,
) -> TaskId {
    let mut task = Task::new(Ulid::generate(), title, "a0");
    task.part_of = whole;
    if let Some(said) = said {
        task.stated_at = Some(at(10));
        let file = tisty_core::task_docs::file_at(task.id, 1);
        tisty_core::docs::write(&paths.docs(), &file, &page(said)).unwrap();
        state.apply(&Event::new(
            DeviceId("dev_person".into()),
            at(0),
            Op::DocAdd {
                id: tisty_core::task_docs::id_at(task.id, 1),
                d: DocAdd {
                    file,
                    order: "a0".into(),
                    task_of: Some(task.id),
                    ..DocAdd::default()
                },
            },
        ));
    }
    let id = task.id;
    state.tasks.insert(id, task);
    id
}

fn shown<'a>(state: &'a State, ids: &[TaskId]) -> Vec<&'a Task> {
    ids.iter().map(|id| &state.tasks[id]).collect()
}

#[test]
fn a_shown_task_that_is_blocked_is_marked_and_one_that_is_not_is_left_out() {
    let (_room, paths) = home();
    let mut state = State::default();
    let stuck = kept(
        &paths,
        &mut state,
        "Stuck",
        Some("Bloqueado: falta la clave."),
        None,
    );
    let moving = kept(&paths, &mut state, "Moving", Some("Falta subir."), None);
    let bare = kept(&paths, &mut state, "Bare", None, None);

    let marks = held_up(&paths, &state, shown(&state, &[stuck, moving, bare]));

    assert_eq!(marks.len(), 1, "{marks:?}");
    assert_eq!(marks.get(&stuck.to_string()), Some(&true));
}

#[test]
fn a_blocked_part_of_a_shown_whole_is_marked_though_only_the_whole_is_shown() {
    let (_room, paths) = home();
    let mut state = State::default();
    let whole = kept(&paths, &mut state, "Whole", None, None);
    let stuck = kept(
        &paths,
        &mut state,
        "Part",
        Some("Blocked: on review."),
        Some(whole),
    );
    let free = kept(
        &paths,
        &mut state,
        "Free part",
        Some("Going fine."),
        Some(whole),
    );

    let marks = held_up(&paths, &state, shown(&state, &[whole]));

    assert_eq!(marks.get(&stuck.to_string()), Some(&true));
    assert!(!marks.contains_key(&free.to_string()));
    assert!(!marks.contains_key(&whole.to_string()));
}

#[test]
fn a_blocked_task_nobody_shows_is_not_marked() {
    let (_room, paths) = home();
    let mut state = State::default();
    let other = kept(&paths, &mut state, "Other", Some("Blocked: waiting."), None);
    let here = kept(&paths, &mut state, "Here", None, None);

    let marks = held_up(&paths, &state, shown(&state, &[here]));

    assert!(!marks.contains_key(&other.to_string()), "{marks:?}");
}

fn asking_to_reopen(state: &mut State, title: &str) -> TaskId {
    let (_room, paths) = home();
    let id = kept(&paths, state, title, None, None);
    let task = state.tasks.get_mut(&id).unwrap();
    task.status = tisty_core::model::Status::Done;
    task.reopen_asked = Some(tisty_core::model::Resolved {
        at: at(5),
        by: DeviceId("dev_agent".into()),
        entry: Ulid::generate(),
        via: None,
        drop: false,
        branch: None,
        pr: None,
    });
    id
}

fn column_of(state: &State, view: serde_json::Value) -> Vec<TaskId> {
    let view = serde_json::from_value(view).unwrap();
    let today = jiff::civil::date(2030, 1, 1);
    let (found, _) = super::a_column(state, Some(view), today).unwrap();
    found.into_iter().map(|task| task.id).collect()
}

#[test]
fn a_closed_task_with_a_pending_ask_shows_in_an_open_list() {
    let mut state = State::default();
    let asking = asking_to_reopen(&mut state, "Renew the permit");

    let shown = column_of(&state, serde_json::json!({}));

    assert!(shown.contains(&asking), "{shown:?}");
}

#[test]
fn a_closed_task_with_a_pending_ask_is_listed_once_in_the_archive_and_not_in_the_upcoming_view() {
    let mut state = State::default();
    let asking = asking_to_reopen(&mut state, "Renew the permit");

    let archive = column_of(&state, serde_json::json!({ "archive": true }));
    let upcoming = column_of(&state, serde_json::json!({ "window": "upcoming" }));

    assert_eq!(
        archive.iter().filter(|id| **id == asking).count(),
        1,
        "{archive:?}"
    );
    assert!(!upcoming.contains(&asking), "{upcoming:?}");
}

#[test]
fn a_closed_task_without_an_ask_stays_out_of_an_open_list() {
    let mut state = State::default();
    let plain = asking_to_reopen(&mut state, "Plain");
    state.tasks.get_mut(&plain).unwrap().reopen_asked = None;

    let shown = column_of(&state, serde_json::json!({}));

    assert!(!shown.contains(&plain), "{shown:?}");
}
