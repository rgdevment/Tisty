//! What leaves by a way that is not Folio: the words alone, held to the same refusals.

#[allow(dead_code)]
mod common;

use common::{Home, a_picture};
use tisty_core::Op;
use tisty_core::model::DocId;
use tisty_core::policy::{self, Policy, Share};
use tisty_sharing::{Desk, StaysHere, Unshared, Words, words_alone};

fn home() -> (tempfile::TempDir, Home) {
    let tmp = tempfile::tempdir().unwrap();
    let mut home = Home::at(tmp.path());
    home.with_a_name();
    (tmp, home)
}

fn words(home: &Home, doc: DocId) -> Result<Words, Unshared> {
    let desk = Desk {
        paths: &home.paths,
        state: &home.state,
        also: None,
        turned: &|_| None,
        maker: None,
    };
    words_alone(&desk, doc)
}

#[test]
fn the_text_goes_with_its_title_and_nothing_that_names_this_machine() {
    let (_tmp, mut home) = home();
    let picture = home.attached("beach.png", &a_picture(8, 8, 1));
    let file = home.attached("plan.pdf", b"%PDF-1.4 plan");
    let other = home.wrote("# Other", None);
    let body = format!(
        "# Trip\n\nHello.\n\n![the beach]({picture})\n\n[the plan]({file})\n\n[other](tisty:doc/{other})\n"
    );
    let doc = home.wrote(&body, None);
    home.wrote("# A page", Some(doc));

    let said = words(&home, doc).unwrap();
    assert_eq!(said.title, "Trip");
    for kept in ["Hello.", "the beach", "the plan", "other"] {
        assert!(said.text.contains(kept), "{kept}: {}", said.text);
    }
    for left in [picture.as_str(), file.as_str(), &other.to_string()] {
        assert!(!said.text.contains(left), "{left}: {}", said.text);
    }
    assert_eq!((said.stays.pictures, said.stays.pages), (1, 1));
}

#[test]
fn a_plain_document_leaves_nothing_behind() {
    let (_tmp, mut home) = home();
    let doc = home.wrote("# Trip\n\nHello.\n", None);
    assert_eq!(words(&home, doc).unwrap().stays, StaysHere::default());
}

#[test]
fn another_language_of_it_stays_here() {
    let (_tmp, mut home) = home();
    let doc = home.wrote("---\nlang: en\n---\n\n# Trip\n", None);
    let viaje = home.wrote("---\nlang: es\n---\n\n# Viaje\n", None);
    home.joined(viaje, doc);
    assert_eq!(words(&home, doc).unwrap().stays.languages, 1);
}

#[test]
fn what_folio_would_not_take_does_not_leave_this_way_either() {
    let (_tmp, mut home) = home();
    let doc = home.wrote("# Trip\n", None);
    let page = home.wrote("# A page\n", Some(doc));
    assert!(matches!(words(&home, page), Err(Unshared::NotADocument)));
    home.commit(Op::DocLock { id: doc });
    assert!(matches!(words(&home, doc), Err(Unshared::Shut)));
    let away = home.wrote("# Away\n", None);
    home.commit(Op::DocArchive { id: away });
    assert!(matches!(words(&home, away), Err(Unshared::Away)));
}

#[test]
fn the_diary_and_ideas_never_leave_this_way_nor_what_the_person_keeps_here() {
    let (_tmp, mut home) = home();
    let book = home.wrote("---\ndiary: on\n---\n\n# Diario 2026\n", None);
    let sheet = home.wrote("---\nview: notes\nbrainstorm: on\n---\n\n# Ideas\n", None);
    let plain = home.wrote("# Trip\n", None);
    assert!(matches!(words(&home, book), Err(Unshared::Diary)));
    assert!(matches!(words(&home, sheet), Err(Unshared::Brainstorm)));
    assert!(words(&home, plain).is_ok());

    home.state.policies.kinds.insert(
        policy::DOC.into(),
        Policy {
            share: Some(Share::Never),
            ..Default::default()
        },
    );
    assert!(matches!(words(&home, plain), Err(Unshared::KeptHere)));
    assert!(matches!(words(&home, book), Err(Unshared::Diary)));
}
