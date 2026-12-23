use serde_json::json;

use super::*;
use crate::Op;
use crate::event::{DeviceKind, Event};
use crate::model::DocId;
use crate::policy::{Declared, TISTY, Word, out_of_sight};

const AFTER: i64 = 1_801_440_000_000 + 60_000;
const INVOICE: &str = "acme/invoice";
const NOTE: &str = "acme/note";
const OTHER: &str = "zeta/ticket";

fn ev(ms: i64, device: &str, op: Op) -> Event {
    Event::new(
        DeviceId(device.into()),
        jiff::Timestamp::from_millisecond(ms).unwrap(),
        op,
    )
}

fn decide(state: &mut State, at: i64, kind: &str, d: serde_json::Value) {
    state.apply(&ev(
        AFTER + at,
        "dev_here",
        Op::DocPolicy(Declared {
            kind: kind.into(),
            d: Word::from(d),
        }),
    ));
}

fn with_an_assistant() -> State {
    let mut state = State::default();
    state.apply(&ev(
        1,
        "dev_assistant",
        Op::DeviceJoin {
            d: DeviceId("dev_assistant".into()),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    ));
    state
}

fn marks(of: &[&str]) -> Option<Vec<String>> {
    Some(of.iter().map(|one| (*one).to_owned()).collect())
}

// The log says the marks, whatever this build would read from the body.
fn written(
    root: &std::path::Path,
    state: &mut State,
    body: &str,
    kinds: Option<Vec<String>>,
    page_of: Option<DocId>,
) -> DocId {
    let made = crate::docs::create(root, &DeviceId("dev_here".into()), body).unwrap();
    let id = ulid::Ulid::generate();
    state.apply(&ev(
        2,
        "dev_here",
        Op::DocAdd {
            id,
            d: crate::event::DocAdd {
                file: made.id,
                order: "a".into(),
                said: Some(Said {
                    kinds,
                    ..Said::of(body)
                }),
                page_of,
                ..Default::default()
            },
        },
    ));
    id
}

struct Desk {
    _room: tempfile::TempDir,
    root: std::path::PathBuf,
    state: State,
}

fn a_desk() -> Desk {
    let room = tempfile::tempdir().unwrap();
    Desk {
        root: room.path().to_path_buf(),
        _room: room,
        state: State::default(),
    }
}

impl Desk {
    fn add(&mut self, body: &str, kinds: Option<Vec<String>>, page_of: Option<DocId>) -> DocId {
        written(&self.root, &mut self.state, body, kinds, page_of)
    }

    fn held(&self, id: DocId) -> Effective {
        held(&self.root, &self.state, &self.state.docs[&id])
    }
}

fn front(kind: &str) -> String {
    format!("---\nkind: {kind}\n---\n\n# Un documento\n")
}

#[test]
fn a_document_the_log_marks_with_a_closed_type_is_held_closed_to_agents() {
    let mut desk = a_desk();
    decide(&mut desk.state, 0, INVOICE, json!({ "agents": "closed" }));
    let marked = desk.add("# Marcado\n", marks(&[INVOICE]), None);
    let plain = desk.add("# Común\n", marks(&[]), None);
    assert_eq!(desk.held(marked).agents, Agents::Closed);
    assert_eq!(desk.held(marked).sight(), Sight::Hidden);
    assert_eq!(desk.held(plain).agents, Agents::Open);
}

#[test]
fn a_mark_nobody_chose_for_counts_for_nothing_and_the_document_is_a_common_one() {
    let mut desk = a_desk();
    decide(&mut desk.state, 0, DOC, json!({ "share": "never" }));
    decide(&mut desk.state, 1, INVOICE, json!({ "agents": "closed" }));
    let id = desk.add("# Otro tipo\n", marks(&[OTHER]), None);
    assert_eq!(desk.held(id), of(&desk.state, DOC));
    assert_eq!(
        of_marks(&desk.state, &[OTHER.to_owned()]),
        of(&desk.state, DOC)
    );
    assert_eq!(desk.held(id).share, Share::Never);
}

#[test]
fn an_assistant_cannot_take_away_a_mark_the_person_chose_for_but_can_one_nobody_chose_for() {
    let mut state = with_an_assistant();
    let room = tempfile::tempdir().unwrap();
    decide(&mut state, 0, INVOICE, json!({ "agents": "closed" }));
    let id = written(
        room.path(),
        &mut state,
        "# Doc\n",
        marks(&[INVOICE, OTHER]),
        None,
    );
    let said = Said {
        kinds: marks(&[]),
        ..Said::of("# Doc\n")
    };
    state.apply(&ev(AFTER + 5, "dev_assistant", Op::DocSaid { id, d: said }));
    assert_eq!(state.docs[&id].kinds, marks(&[INVOICE]));

    // Taking the line away writes another body; the same one read back keeps the mark.
    let by_the_person = Said {
        kinds: marks(&[]),
        ..Said::of("# Doc, sin la línea\n")
    };
    state.apply(&ev(
        AFTER + 6,
        "dev_here",
        Op::DocSaid {
            id,
            d: by_the_person,
        },
    ));
    assert_eq!(
        state.docs[&id].kinds,
        marks(&[]),
        "the person's own hand may"
    );
}

#[test]
fn a_body_with_no_marks_said_by_an_older_build_keeps_the_known_ones_only_when_it_is_the_same_body()
{
    let mut state = State::default();
    let room = tempfile::tempdir().unwrap();
    let id = written(room.path(), &mut state, "# Doc\n", marks(&[INVOICE]), None);
    let kept = state.docs[&id].clone();
    let device = DeviceId("dev_here".into());

    let same = Said {
        kinds: None,
        ..Said::of("# Doc\n")
    };
    assert_eq!(marks_left(&state, &device, &kept, &same), marks(&[INVOICE]));

    let another = Said {
        kinds: None,
        print: Some("another body".into()),
        ..Said::of("# Doc\n")
    };
    assert_eq!(
        marks_left(&state, &device, &kept, &another),
        marks(&[INVOICE]),
        "a mark known is not lost to a build that never read it"
    );

    let none_known = Kept {
        kinds: marks(&[]),
        ..kept.clone()
    };
    assert_eq!(
        marks_left(&state, &device, &none_known, &another),
        None,
        "another body and no marks known is no longer known"
    );
    assert_eq!(
        marks_left(&state, &device, &none_known, &same),
        marks(&[]),
        "the same body still has none"
    );
}

#[test]
fn a_document_with_two_marks_is_held_to_the_most_closed_of_each_axis() {
    let mut desk = a_desk();
    decide(
        &mut desk.state,
        0,
        INVOICE,
        json!({ "agents": "open", "share": "never", "plugins": "visible", "indices": ["brain", "alike"], "notes": true }),
    );
    decide(
        &mut desk.state,
        1,
        NOTE,
        json!({ "agents": "ask", "share": "yes", "plugins": "own", "indices": ["alike", "review"], "notes": false }),
    );
    let id = desk.add("# Dos\n", marks(&[INVOICE, NOTE]), None);
    let held = desk.held(id);
    assert_eq!(held.agents, Agents::Ask);
    assert_eq!(held.share, Share::Never);
    assert_eq!(held.plugins, Plugins::Own);
    assert_eq!(
        held.indices,
        Indices {
            brain: false,
            alike: true,
            review: false,
            forgotten: false,
        }
    );
    assert!(!held.notes);
}

#[test]
fn an_axis_the_choice_leaves_unsaid_falls_to_what_rules_a_document() {
    let mut desk = a_desk();
    decide(&mut desk.state, 0, DOC, json!({ "agents": "closed" }));
    decide(&mut desk.state, 1, INVOICE, json!({ "share": "never" }));
    let id = desk.add("# Cerrado por doc\n", marks(&[INVOICE]), None);
    let held = desk.held(id);
    assert_eq!(held.agents, Agents::Closed, "still closed, as any document");
    assert_eq!(held.share, Share::Never);
}

#[test]
fn a_page_under_a_marked_document_is_closed_with_it_but_hanging_under_one_opens_nothing() {
    let mut desk = a_desk();
    decide(&mut desk.state, 0, INVOICE, json!({ "agents": "closed" }));
    decide(&mut desk.state, 1, NOTE, json!({ "agents": "open" }));
    let shut = desk.add("# Cerrado\n", marks(&[INVOICE]), None);
    let page = desk.add("# Página\n", marks(&[]), Some(shut));
    assert_eq!(desk.held(page).agents, Agents::Closed);

    let open = desk.add("# Abierto\n", marks(&[NOTE]), None);
    let under_open = desk.add("# Otra página\n", marks(&[]), Some(open));
    assert_eq!(desk.held(under_open), of(&desk.state, DOC));

    decide(&mut desk.state, 2, DOC, json!({ "agents": "closed" }));
    let under_open = desk.add("# Cerrada de nuevo\n", marks(&[]), Some(open));
    assert_eq!(
        desk.held(under_open).agents,
        Agents::Closed,
        "an open parent does not open a common page"
    );
    let marked_open_page = desk.add("# Marcada\n", marks(&[NOTE]), Some(shut));
    assert_eq!(
        desk.held(marked_open_page).agents,
        Agents::Closed,
        "an open mark under a closed document is closed"
    );
}

#[test]
fn the_diary_ideas_and_tistys_own_win_over_a_mark_that_would_open_them() {
    let mut desk = a_desk();
    decide(
        &mut desk.state,
        0,
        INVOICE,
        json!({ "agents": "open", "share": "yes", "notes": true, "indices": ["brain", "alike", "review", "forgotten"] }),
    );
    let diary = desk.add("---\ndiary: on\n---\n\n# Diario\n", marks(&[INVOICE]), None);
    let ideas = desk.add(
        "---\nbrainstorm: on\n---\n\n# Ideas\n",
        marks(&[INVOICE]),
        None,
    );
    let page = desk.add("# Tarea\n", marks(&[INVOICE]), None);
    desk.state.docs.get_mut(&page).unwrap().task_of = Some(ulid::Ulid::generate());
    assert_eq!(desk.held(diary), of(&desk.state, DIARY));
    assert_eq!(desk.held(diary).agents, Agents::Closed);
    assert_eq!(desk.held(ideas), of(&desk.state, IDEAS));
    assert_eq!(desk.held(ideas).share, Share::Never);
    assert_eq!(desk.held(page), of(&desk.state, TISTY));
}

#[test]
fn marks_the_log_never_said_are_read_from_the_body_only_when_a_choice_stands() {
    let mut desk = a_desk();
    let id = desk.add(&front(INVOICE), None, None);
    assert_eq!(
        desk.held(id),
        of(&desk.state, DOC),
        "no choice, nothing read"
    );

    decide(&mut desk.state, 0, NOTE, json!({ "agents": "closed" }));
    assert_eq!(
        desk.held(id),
        of(&desk.state, DOC),
        "a choice for another type leaves this body common"
    );
    decide(&mut desk.state, 1, INVOICE, json!({ "agents": "closed" }));
    assert_eq!(desk.held(id).agents, Agents::Closed, "its own body says it");
}

#[test]
fn what_nobody_read_yet_is_held_as_if_it_carried_every_type_chosen_for() {
    let mut desk = a_desk();
    let unread = desk.add("# Sin leer\n", None, None);
    let none = desk.add("# Sin marcas\n", marks(&[]), None);
    let one = desk.add("# Una\n", marks(&[NOTE]), None);
    let held_unread = |desk: &Desk, id: DocId| {
        let kept = &desk.state.docs[&id];
        super::held_unread(&desk.state, kept, DOC)
    };
    assert_eq!(held_unread(&desk, unread), of(&desk.state, DOC));

    decide(&mut desk.state, 0, INVOICE, json!({ "agents": "closed" }));
    decide(&mut desk.state, 1, NOTE, json!({ "agents": "open" }));
    assert_eq!(held_unread(&desk, unread).agents, Agents::Closed);
    assert_eq!(held_unread(&desk, none), of(&desk.state, DOC));
    assert_eq!(held_unread(&desk, one).agents, Agents::Open);
    assert_eq!(
        super::held_unread(&desk.state, &desk.state.docs[&unread], DIARY),
        of(&desk.state, DIARY),
        "a class of Tisty's own is never read as a mark"
    );
}

#[test]
fn a_document_is_kept_by_every_type_of_it_the_person_keeps_from_other_plugins() {
    let mut desk = a_desk();
    decide(&mut desk.state, 0, INVOICE, json!({ "plugins": "own" }));
    decide(&mut desk.state, 1, OTHER, json!({ "plugins": "own" }));
    decide(&mut desk.state, 2, NOTE, json!({ "plugins": "visible" }));
    let one = desk.add("# Una\n", marks(&[INVOICE]), None);
    let both = desk.add("# Dos\n", marks(&[INVOICE, OTHER]), None);
    let visible = desk.add("# Visible\n", marks(&[NOTE]), None);
    let plain = desk.add("# Común\n", marks(&[]), None);
    let unread = desk.add("# Sin leer\n", None, None);
    let page = desk.add("# Página\n", marks(&[]), Some(one));
    let kept = |id: DocId| desk.state.docs[&id].clone();
    let by = |id: DocId| kept_by(&desk.state, &kept(id), DOC);
    let of = |id: DocId| types_of(&desk.state, &kept(id), DOC);
    assert_eq!(by(one), [INVOICE]);
    let mut two = [INVOICE, OTHER];
    two.sort_unstable();
    assert_eq!(by(both), two);
    assert!(by(visible).is_empty());
    assert!(by(plain).is_empty());
    assert_eq!(by(unread), two, "unread, by all of them");
    assert_eq!(by(page), [INVOICE], "a page follows its document");
    assert_eq!(kept_by(&desk.state, &kept(plain), DIARY), [DIARY]);
    assert!(kept_by(&desk.state, &kept(plain), IDEAS).is_empty());

    assert_eq!(of(visible), [NOTE]);
    assert!(of(unread).is_empty(), "unread, of none it can name");
    assert_eq!(of(page), [INVOICE]);
    assert_eq!(types_of(&desk.state, &kept(one), DIARY), [DIARY]);
}

#[test]
fn a_document_of_a_closed_type_leaves_an_agent_s_view_and_a_common_one_stays() {
    let mut desk = a_desk();
    decide(&mut desk.state, 0, INVOICE, json!({ "agents": "closed" }));
    let marked = desk.add("# Marcado\n", marks(&[INVOICE]), None);
    let page = desk.add("# Su página\n", marks(&[]), Some(marked));
    let plain = desk.add("# Común\n", marks(&[]), None);
    out_of_sight(&desk.root, &mut desk.state);
    assert!(!desk.state.docs.contains_key(&marked));
    assert!(!desk.state.docs.contains_key(&page));
    assert!(desk.state.docs.contains_key(&plain));
}

#[test]
fn asking_about_any_document_is_known_from_the_types_chosen_for() {
    let mut state = State::default();
    assert!(!asks_about_any(&state));
    decide(&mut state, 0, INVOICE, json!({ "agents": "open" }));
    assert!(!asks_about_any(&state));
    decide(&mut state, 1, NOTE, json!({ "agents": "ask" }));
    assert!(asks_about_any(&state));
}

#[test]
fn a_type_looser_than_another_on_some_axis_is_told_so_and_a_tighter_one_is_not() {
    let mut state = State::default();
    decide(&mut state, 0, DOC, json!({ "agents": "closed" }));
    decide(&mut state, 1, INVOICE, json!({ "share": "never" }));
    decide(&mut state, 2, NOTE, json!({ "agents": "open" }));
    let invoice = of_marks(&state, &[INVOICE.to_owned()]);
    let note = of_marks(&state, &[NOTE.to_owned()]);
    let plain = of_marks(&state, &[]);
    assert!(!invoice.looser_than(plain), "share never is not more open");
    assert!(note.looser_than(plain));
    assert!(!plain.looser_than(note));
}

#[cfg(tisty_flag = "plugins")]
#[test]
fn a_body_read_with_the_flag_says_its_marks_even_when_there_are_none() {
    assert_eq!(Said::of("# Nada\n").kinds, marks(&[]));
    assert_eq!(Said::of(&front(INVOICE)).kinds, marks(&[INVOICE]));
}

#[cfg(not(tisty_flag = "plugins"))]
#[test]
fn a_body_read_without_the_flag_says_nothing_of_marks() {
    assert_eq!(Said::of(&front(INVOICE)).kinds, None);
}

#[test]
fn a_body_with_no_marks_is_news_only_once_a_type_was_chosen_for() {
    let mut desk = a_desk();
    let id = desk.add("# Nada\n", None, None);
    let none = Said {
        kinds: marks(&[]),
        ..Said::of("# Nada\n")
    };
    let some = Said {
        kinds: marks(&[INVOICE]),
        ..Said::of("# Nada\n")
    };
    let unread = Said {
        kinds: None,
        ..Said::of("# Nada\n")
    };
    assert!(!none.news_for(&desk.state.docs[&id]));
    assert!(some.news_for(&desk.state.docs[&id]));
    assert!(!settles(&desk.state, &desk.state.docs[&id], &none));

    decide(&mut desk.state, 0, INVOICE, json!({ "agents": "closed" }));
    assert!(settles(&desk.state, &desk.state.docs[&id], &none));
    assert!(!settles(&desk.state, &desk.state.docs[&id], &unread));

    let was = desk.state.docs[&id].wrote;
    desk.state.apply(&ev(
        AFTER + 5,
        "dev_here",
        Op::DocSaid {
            id,
            d: none.clone(),
        },
    ));
    let kept = &desk.state.docs[&id];
    assert_eq!(kept.kinds, marks(&[]));
    assert_eq!(
        kept.wrote, was,
        "its marks were read, not its words written"
    );
    assert!(!settles(&desk.state, kept, &none));
}

#[test]
fn the_same_body_read_back_by_the_person_keeps_a_chosen_mark_and_brings_no_news() {
    let mut state = with_an_assistant();
    let room = tempfile::tempdir().unwrap();
    decide(&mut state, 0, INVOICE, json!({ "agents": "closed" }));
    let id = written(room.path(), &mut state, "# Doc\n", marks(&[INVOICE]), None);
    let by_assistant = Said {
        kinds: marks(&[]),
        ..Said::of("# Doc\n")
    };
    state.apply(&ev(
        AFTER + 5,
        "dev_assistant",
        Op::DocSaid {
            id,
            d: by_assistant,
        },
    ));
    assert_eq!(state.docs[&id].kinds, marks(&[INVOICE]));

    let read_back = Said {
        kinds: marks(&[]),
        ..Said::of("# Doc\n")
    };
    assert!(!read_back.news_for(&state.docs[&id]));
    state.apply(&ev(AFTER + 6, "dev_here", Op::DocSaid { id, d: read_back }));
    assert_eq!(state.docs[&id].kinds, marks(&[INVOICE]));

    let edited = Said {
        kinds: marks(&[]),
        ..Said::of("# Doc editado\n")
    };
    assert!(edited.news_for(&state.docs[&id]));
    state.apply(&ev(AFTER + 7, "dev_here", Op::DocSaid { id, d: edited }));
    assert_eq!(state.docs[&id].kinds, marks(&[]), "the person edited it");
}
