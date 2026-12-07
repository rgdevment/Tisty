use crate::event::{DeviceId, DocAdd, Event, Gist};
use crate::model::DocId;
use crate::{Op, State};
use ulid::Ulid;

fn ev(ms: i64, op: Op) -> Event {
    Event::new(
        DeviceId("dev_agent".into()),
        jiff::Timestamp::from_millisecond(ms).unwrap(),
        op,
    )
}

fn added(file: &str, page_of: Option<DocId>) -> (DocId, Op) {
    let id = Ulid::generate();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: None,
        file: file.into(),
        order: "a0".into(),
        folder: None,
        page_of,
        task_of: None,
        edited: None,
    };
    (id, Op::DocAdd { id, d })
}

fn gist(id: DocId, summary: &str) -> Op {
    Op::DocGist {
        id,
        d: Gist {
            print: "print".into(),
            summary: summary.into(),
            notes: String::new(),
        },
    }
}

fn summary_of(state: &State, id: DocId) -> Option<&str> {
    state.agent_notes.get(&id).map(|one| one.summary.as_str())
}

#[test]
fn a_later_note_replaces_the_one_before_and_is_dated_by_its_event() {
    let (id, add) = added("dev_agent-0001", None);
    let state = State::replay(&[
        ev(1, add),
        ev(2, gist(id, "first")),
        ev(3, gist(id, "second")),
    ]);

    assert_eq!(summary_of(&state, id), Some("second"));
    assert_eq!(
        state.agent_notes[&id].at,
        jiff::Timestamp::from_millisecond(3).unwrap()
    );
}

#[test]
fn a_document_taken_away_takes_its_note_and_its_pages_notes_with_it() {
    let (book, add_book) = added("dev_agent-0001", None);
    let (page, add_page) = added("dev_agent-0002", Some(book));
    let state = State::replay(&[
        ev(1, add_book),
        ev(2, add_page),
        ev(3, gist(book, "the book")),
        ev(4, gist(page, "the page")),
        ev(5, Op::DocDelete { id: book }),
    ]);

    assert!(state.agent_notes.is_empty(), "{:?}", state.agent_notes);
}

#[test]
fn a_note_for_a_document_already_gone_or_never_here_is_dropped() {
    let (id, add) = added("dev_agent-0001", None);
    let state = State::replay(&[
        ev(1, add),
        ev(2, Op::DocDelete { id }),
        ev(3, gist(id, "late")),
        ev(4, gist(Ulid::generate(), "orphan")),
    ]);

    assert!(state.agent_notes.is_empty(), "{:?}", state.agent_notes);
}

fn step_page(file: &str, under: DocId, step: Ulid) -> DocAdd {
    DocAdd {
        file: file.into(),
        order: "a0".into(),
        page_of: Some(under),
        step_of: Some(step),
        ..DocAdd::default()
    }
}

#[test]
fn a_step_page_made_twice_is_one_page_and_the_second_making_undoes_nothing() {
    let (words, add_words) = added("dev_agent-0001", None);
    let page = Ulid::generate();
    let step = Ulid::generate();
    let state = State::replay(&[
        ev(1, add_words),
        ev(
            2,
            Op::DocAdd {
                id: page,
                d: step_page("dev_agent-0002", words, step),
            },
        ),
        ev(
            3,
            Op::DocAdd {
                id: page,
                d: step_page("dev_agent-0003", words, step),
            },
        ),
    ]);

    let kept = &state.docs[&page];
    assert_eq!(kept.file, "dev_agent-0002");
    assert_eq!(kept.step_of, Some(step));
    assert_eq!(kept.page_of, Some(words));
}

#[test]
fn a_step_page_made_for_words_already_deleted_is_shed_and_erased() {
    let (words, add_words) = added("dev_agent-0001", None);
    let page = Ulid::generate();
    let state = State::replay(&[
        ev(1, add_words),
        ev(2, Op::DocDelete { id: words }),
        ev(
            3,
            Op::DocAdd {
                id: page,
                d: step_page("dev_agent-0002", words, Ulid::generate()),
            },
        ),
    ]);

    assert!(!state.docs.contains_key(&page));
    assert!(state.is_erased(page));
    assert!(state.shed.contains("dev_agent-0002"));
}

#[test]
fn a_step_page_keeps_where_it_hangs_while_its_words_are_on_the_way_but_other_pages_do_not() {
    let words = Ulid::generate();
    let step_one = Ulid::generate();
    let plain = Ulid::generate();
    let (_, add_words) = added("dev_agent-0001", None);
    let page = Ulid::generate();
    let early = [
        ev(
            1,
            Op::DocAdd {
                id: page,
                d: step_page("dev_agent-0002", words, step_one),
            },
        ),
        ev(
            2,
            Op::DocAdd {
                id: plain,
                d: DocAdd {
                    file: "dev_agent-0003".into(),
                    order: "a1".into(),
                    page_of: Some(words),
                    ..DocAdd::default()
                },
            },
        ),
    ];
    let state = State::replay(&early);
    assert_eq!(state.docs[&page].page_of, Some(words));
    assert_eq!(state.docs[&plain].page_of, None);

    let Op::DocAdd { d, .. } = add_words else {
        unreachable!()
    };
    let mut log = early.to_vec();
    log.push(ev(3, Op::DocAdd { id: words, d }));
    let state = State::replay(&log);
    assert_eq!(state.docs[&page].page_of, Some(words));
}
