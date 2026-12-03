use super::*;
use tisty_core::event::{DocAdd, Op, Said, TaskAdd, Tongue};
use tisty_core::model::DocId;
use ulid::Ulid;

fn session() -> (tempfile::TempDir, Session) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let session = Session::at(paths).unwrap();
    (tmp, session)
}

fn task(session: &mut Session, title: &str, part_of: Option<TaskId>) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new(title, "a0");
    d.part_of = part_of;
    session.commit(Op::TaskAdd { id, d }).unwrap();
    id
}

fn doc(session: &mut Session, file: &str, mother: Option<TaskId>, page_of: Option<DocId>) -> DocId {
    let id = Ulid::generate();
    let text = match mother {
        Some(mother) => format!("---\nwith_task: {mother}\n---\n# {file}\n\nWords.\n"),
        None => format!("# {file}\n\nWords.\n"),
    };
    session
        .commit(Op::DocAdd {
            id,
            d: DocAdd {
                file: file.into(),
                order: "a0".into(),
                made: None,
                wrote: None,
                by: None,
                guest: false,
                sown: false,
                said: Some(Said::of(&text)),
                folder: None,
                page_of,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    id
}

fn close(session: &mut Session, id: TaskId) {
    session.commit(Op::TaskDone { id, filled: false }).unwrap();
}

fn titles(all: &[Mother]) -> Vec<&str> {
    all.iter().map(|one| one.title.as_str()).collect()
}

#[test]
fn only_open_tasks_of_their_own_are_offered_by_title() {
    let (_tmp, mut session) = session();
    let beta = task(&mut session, "beta", None);
    task(&mut session, "Alpha", None);
    let closed = task(&mut session, "closed", None);
    let dropped = task(&mut session, "dropped", None);
    task(&mut session, "part", Some(beta));
    close(&mut session, closed);
    session.commit(Op::TaskDrop { id: dropped }).unwrap();
    let free = doc(&mut session, "d-0001", None, None);

    let all = offered(&session.state, &session.state.docs[&free]);
    assert_eq!(titles(&all), ["Alpha", "beta"]);
    assert!(all.iter().all(|one| one.holds.is_none()));
}

#[test]
fn a_page_or_a_task_s_words_are_offered_no_mother() {
    let (_tmp, mut session) = session();
    task(&mut session, "Plan", None);
    let book = doc(&mut session, "d-0001", None, None);
    let page = doc(&mut session, "d-0002", None, Some(book));

    assert!(offered(&session.state, &session.state.docs[&page]).is_empty());
    assert_eq!(offered(&session.state, &session.state.docs[&book]).len(), 1);
}

#[test]
fn a_task_says_which_other_document_already_goes_with_it() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    task(&mut session, "Cook", None);
    let held = doc(&mut session, "d-0001", Some(plan), None);
    let asking = doc(&mut session, "d-0002", None, None);
    let held_title = session.state.docs[&held].title.clone().unwrap();

    let all = offered(&session.state, &session.state.docs[&asking]);
    let by = |title: &str| all.iter().find(|one| one.title == title).unwrap();
    assert_eq!(by("Plan").holds.as_deref(), Some(held_title.as_str()));
    assert_eq!(by("Cook").holds, None);
}

#[test]
fn the_document_itself_never_counts_as_the_one_holding_its_task() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let own = doc(&mut session, "d-0001", Some(plan), None);

    let all = offered(&session.state, &session.state.docs[&own]);
    assert_eq!(all[0].holds, None);
}

#[test]
fn a_translation_of_the_same_anchor_never_counts_as_holding_the_task() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let english = doc(&mut session, "d-0001", Some(plan), None);
    let spanish = doc(&mut session, "d-0002", None, None);
    session
        .commit(Op::DocTongue {
            id: spanish,
            d: Tongue { of: Some(english) },
        })
        .unwrap();

    for asking in [english, spanish] {
        let all = offered(&session.state, &session.state.docs[&asking]);
        assert_eq!(all[0].holds, None, "its own anchor is not another document");
    }
}

#[test]
fn a_document_without_a_title_is_named_by_its_file_when_it_holds_a_task() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let held = doc(&mut session, "d-0001", Some(plan), None);
    session.state.docs.get_mut(&held).unwrap().title = None;
    let asking = doc(&mut session, "d-0002", None, None);

    let all = offered(&session.state, &session.state.docs[&asking]);
    assert_eq!(all[0].holds.as_deref(), Some("d-0001"));
}

#[test]
fn the_files_going_with_a_task_come_oldest_first_and_once_per_language() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let other = task(&mut session, "Cook", None);
    let first = doc(&mut session, "d-0001", Some(plan), None);
    let spanish = doc(&mut session, "d-0002", None, None);
    session
        .commit(Op::DocTongue {
            id: spanish,
            d: Tongue { of: Some(first) },
        })
        .unwrap();
    doc(&mut session, "d-0003", Some(plan), None);
    doc(&mut session, "d-0004", Some(other), None);

    let mut files = going_with(&session.state, plan);
    files.sort();
    assert_eq!(files, ["d-0001", "d-0003"]);
    assert!(going_with(&session.state, Ulid::generate()).is_empty());
}

fn refused(answer: Answer<()>) -> &'static str {
    answer.unwrap_err().code
}

#[test]
fn a_document_gone_with_its_task_and_a_page_of_it_are_refused_as_gone_with_the_task() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let book = doc(&mut session, "d-0001", Some(plan), None);
    let page = doc(&mut session, "d-0002", None, Some(book));
    let free = doc(&mut session, "d-0003", None, None);

    assert!(crate::doc_out(&session.state, book).is_ok());
    assert!(session.droppable(book).is_ok());

    close(&mut session, plan);
    for id in [book, page] {
        assert_eq!(refused(crate::doc_out(&session.state, id)), "goneWithTask");
        assert_eq!(refused(session.droppable(id)), "goneWithTask");
    }
    assert!(crate::doc_out(&session.state, free).is_ok());
    assert!(session.droppable(free).is_ok());
    assert!(answers_gone(&session, page));
    assert!(!answers_gone(&session, free));

    session.commit(Op::TaskReopen { id: plan }).unwrap();
    assert!(crate::doc_out(&session.state, book).is_ok());
    assert!(session.droppable(page).is_ok());
}

fn answers_gone(session: &Session, id: DocId) -> bool {
    crate::answers::mothers::gone_with_task(&session.state, &session.state.docs[&id])
}
