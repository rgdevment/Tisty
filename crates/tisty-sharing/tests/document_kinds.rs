//! What the gate to Folio does today with the diary and the Ideas sheet, before any document policy reads it.

#[allow(dead_code)]
mod common;

use common::{Home, asked};
use tisty_core::Op;
use tisty_core::model::DocId;
use tisty_core::policy::{self, Policy, Share};
use tisty_sharing::{Asked, Desk, Told, Unshared, citable, gathered};

const DIARY: &str = "---\ndiary: on\n---\n\n# Diario 2026\n";
const IDEAS: &str = "---\nview: notes\nbrainstorm: on\n---\n\n# Ideas\n";
const BOTH: &str = "---\ndiary: on\nbrainstorm: on\n---\n\n# Las dos\n";

fn home() -> (tempfile::TempDir, Home) {
    let tmp = tempfile::tempdir().unwrap();
    let home = Home::at(tmp.path());
    (tmp, home)
}

fn desk(home: &Home) -> Desk<'_> {
    Desk {
        paths: &home.paths,
        state: &home.state,
        also: None,
        turned: &|_| None,
        maker: None,
    }
}

fn refused(home: &Home, id: DocId) -> Option<Unshared> {
    gathered(&desk(home), &asked(id)).err()
}

#[test]
fn the_diary_never_goes_whether_or_not_agents_may_read_it() {
    let (_tmp, mut home) = home();
    let book = home.wrote(DIARY, None);
    assert!(matches!(refused(&home, book), Some(Unshared::Diary)));
    home.commit(Op::DiaryAgents { open: true });
    assert!(home.state.diary_open);
    assert!(matches!(refused(&home, book), Some(Unshared::Diary)));
}

#[test]
fn a_month_of_the_diary_is_refused_as_a_page() {
    let (_tmp, mut home) = home();
    let book = home.wrote(DIARY, None);
    let month = home.wrote("# Diciembre\n", Some(book));
    assert!(matches!(
        refused(&home, month),
        Some(Unshared::NotADocument)
    ));
}

#[test]
fn the_ideas_sheet_never_goes() {
    let (_tmp, mut home) = home();
    let sheet = home.wrote(IDEAS, None);
    assert!(matches!(refused(&home, sheet), Some(Unshared::Brainstorm)));
}

#[test]
fn a_body_with_both_marks_is_refused_as_ideas_first() {
    let (_tmp, mut home) = home();
    let both = home.wrote(BOTH, None);
    let kept = &home.state.docs[&both];
    assert!(
        kept.diary && kept.brainstorm,
        "both marks are kept from the body"
    );
    assert!(matches!(refused(&home, both), Some(Unshared::Brainstorm)));
}

#[test]
fn a_plain_document_goes() {
    let (_tmp, mut home) = home();
    let plain = home.wrote("# Paseos\n", None);
    assert!(refused(&home, plain).is_none());
}

#[test]
fn the_diary_and_ideas_are_never_offered_to_go_along_with_a_document_that_names_them() {
    let (_tmp, mut home) = home();
    home.wrote(DIARY, None);
    home.wrote(IDEAS, None);
    let other = home.wrote("# Viajes\n", None);
    let doc = home.wrote(
        "# Paseos\n\n[[Diario 2026]], [[Ideas]] y [[Viajes]]\n",
        None,
    );
    let offered = citable(&desk(&home), doc).unwrap();
    assert_eq!(offered, vec![other], "only the plain document is offered");
}

#[test]
fn a_diary_or_ideas_ticked_to_go_along_is_left_behind_as_its_words() {
    let (_tmp, mut home) = home();
    let book = home.wrote(DIARY, None);
    let sheet = home.wrote(IDEAS, None);
    let doc = home.wrote("# Paseos\n", None);
    let ticked = Asked {
        cited: vec![book, sheet],
        ..asked(doc)
    };
    let gathered = gathered(&desk(&home), &ticked).unwrap();
    let left: Vec<&str> = gathered
        .told()
        .iter()
        .filter_map(|one| match one {
            Told::CitedLeftBehind { document } => Some(document.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(left, vec!["Diario 2026", "Ideas"]);
}

fn shares(home: &mut Home, kind: &str, share: Share) {
    home.state.policies.kinds.insert(
        kind.into(),
        Policy {
            share: Some(share),
            ..Default::default()
        },
    );
}

#[test]
fn documents_the_person_keeps_here_never_go_nor_go_along() {
    let (_tmp, mut home) = home();
    let plain = home.wrote("# Viajes\n", None);
    let doc = home.wrote("# Paseos\n\n[[Viajes]]\n", None);
    assert!(refused(&home, plain).is_none());
    assert_eq!(citable(&desk(&home), doc).unwrap(), vec![plain]);

    shares(&mut home, policy::DOC, Share::Never);

    assert!(matches!(refused(&home, plain), Some(Unshared::KeptHere)));
    assert!(matches!(
        citable(&desk(&home), doc),
        Err(Unshared::KeptHere)
    ));
}

#[test]
fn each_class_goes_by_its_own_word_on_sharing() {
    let (_tmp, mut home) = home();
    let book = home.wrote(DIARY, None);
    let sheet = home.wrote(IDEAS, None);

    shares(&mut home, policy::DOC, Share::Never);
    shares(&mut home, policy::IDEAS, Share::Yes);

    assert!(refused(&home, sheet).is_none(), "Ideas answers for itself");
    assert!(matches!(refused(&home, book), Some(Unshared::Diary)));
}

const TICKET: &str = "---\nkind: acme/ticket\n---\n\n# Un ticket\n";
const NOTE: &str = "---\nkind: acme/note\n---\n\n# Una nota\n";
const BOTH_TYPES: &str = "---\nkind: [acme/ticket, acme/note]\n---\n\n# Los dos\n";

#[test]
fn a_document_of_a_type_kept_here_never_goes_nor_goes_along() {
    let (_tmp, mut home) = home();
    let ticket = home.wrote(TICKET, None);
    let plain = home.wrote("# Paseos\n", None);
    let citing = home.wrote("# Viajes\n\n[[Un ticket]] y [[Paseos]]\n", None);
    assert!(refused(&home, ticket).is_none());

    shares(&mut home, "acme/ticket", Share::Never);

    assert!(matches!(refused(&home, ticket), Some(Unshared::KeptHere)));
    assert!(refused(&home, plain).is_none());
    assert!(refused(&home, citing).is_none());
    assert_eq!(citable(&desk(&home), citing).unwrap(), vec![plain]);
}

#[test]
fn a_type_nobody_chose_for_leaves_the_document_as_any_other() {
    let (_tmp, mut home) = home();
    let note = home.wrote(NOTE, None);
    shares(&mut home, "acme/ticket", Share::Never);
    assert!(refused(&home, note).is_none());

    shares(&mut home, policy::DOC, Share::Never);
    assert!(
        matches!(refused(&home, note), Some(Unshared::KeptHere)),
        "a mark with no choice is a common document"
    );
}

#[test]
fn the_most_closed_of_two_types_says_whether_a_document_goes() {
    let (_tmp, mut home) = home();
    let both = home.wrote(BOTH_TYPES, None);
    shares(&mut home, "acme/note", Share::Yes);
    assert!(refused(&home, both).is_none());

    shares(&mut home, "acme/ticket", Share::Never);
    assert!(matches!(refused(&home, both), Some(Unshared::KeptHere)));
}

#[test]
fn a_type_that_says_nothing_of_sharing_falls_to_what_rules_any_document() {
    let (_tmp, mut home) = home();
    let ticket = home.wrote(TICKET, None);
    shares(&mut home, policy::DOC, Share::Never);
    home.state.policies.kinds.insert(
        "acme/ticket".into(),
        Policy {
            agents: Some(policy::Agents::Closed),
            ..Default::default()
        },
    );
    assert!(matches!(refused(&home, ticket), Some(Unshared::KeptHere)));

    shares(&mut home, "acme/ticket", Share::Yes);
    assert!(refused(&home, ticket).is_none(), "its own word wins");
}

#[test]
fn a_page_of_a_type_kept_here_stays_out_of_what_is_gathered_and_the_person_is_told() {
    let (_tmp, mut home) = home();
    let doc = home.wrote("# Paseos\n", None);
    home.wrote("---\nkind: kanban/minutes\n---\n\n# Acta\n", Some(doc));
    let left = |home: &Home| {
        let gathered = gathered(&desk(home), &asked(doc)).unwrap();
        let told = gathered.told();
        told.iter()
            .any(|one| matches!(one, Told::PageLeftBehind { .. }))
    };
    assert!(!left(&home), "with no choice the page goes with it");

    shares(&mut home, "kanban/minutes", Share::Never);

    assert!(refused(&home, doc).is_none(), "the document itself goes");
    assert!(left(&home), "the page of a type kept here stays");
}
