use std::fs::File;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use super::moves::{seated, shower};
use super::*;
use crate::plugin_bridge::{Calls, until_free};

fn lock_of(at: PathBuf) -> File {
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(at)
        .unwrap();
    file.lock().unwrap();
    file
}

impl Room {
    fn docs_taken(&self) -> tisty_core::api::documents::docs::Alone {
        docs::hold(&self.paths().docs()).unwrap()
    }

    fn loose(&self) -> usize {
        let now = crate::held(&self.session);
        let alive: Vec<String> = now
            .state
            .docs
            .values()
            .map(|one| one.file.clone())
            .collect();
        docs::strayed(&now.paths.docs(), &alive).len()
    }

    fn store_taken(&self) -> File {
        let now = crate::held(&self.session);
        lock_of(
            now.paths
                .store()
                .join(&now.config.device_id.0)
                .join(".lock"),
        )
    }

    // As `plugin_call` makes a write, letting go of what is `held` after the first try.
    fn waiting<T>(&self, held: T, method: Method, args: &Value) -> (Result<Value, Refused>, usize) {
        let (calls, tries) = (Calls::default(), AtomicUsize::new(0));
        let held = Mutex::new(Some(held));
        let until = Some(Instant::now() + Duration::from_secs(20));
        let work = until_free(&calls, ("diary", "w"), until, |_| {
            tries.fetch_add(1, Ordering::Relaxed);
            let said = call(&self.session, &shower(), method, args, &|| false);
            held.lock().unwrap().take();
            async { said }
        });
        let said = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(work);
        let said = said.map(|done| done.said).map_err(|fault| fault.why);
        (said, tries.into_inner())
    }
}

fn entry(text: &str) -> Value {
    json!({"kind": "diary", "text": text})
}

fn times(body: &str, said: &str) -> usize {
    body.matches(said).count()
}

#[test]
fn an_entry_that_finds_the_documents_taken_is_written_once_when_they_are_let_go() {
    let room = seated();

    let (said, tries) = room.waiting(room.docs_taken(), Method::DocsAddEntry, &entry("Rained."));

    assert_eq!(tries, 2);
    assert_eq!(times(&room.text_of(&said.unwrap()), "Rained."), 1);
}

#[test]
fn an_entry_that_finds_the_store_taken_makes_one_page_and_one_entry() {
    let room = seated();
    let taken = room.store_taken();
    let before = room.count();

    let (said, tries) = room.waiting(taken, Method::DocsAddEntry, &entry("Rained."));

    assert_eq!(tries, 2);
    assert_eq!(times(&room.text_of(&said.unwrap()), "Rained."), 1);
    assert_eq!(room.count(), before + 2, "a book and its month");
    assert_eq!(room.loose(), 0, "a try told busy leaves no page of its own");
}

#[test]
fn a_document_that_finds_the_store_taken_is_made_once() {
    let room = seated();
    let taken = room.store_taken();
    let before = room.count();

    let (said, tries) = room.waiting(
        taken,
        Method::DocsCreate,
        &json!({"text": "# New\n\nbody\n"}),
    );

    assert!(said.is_ok());
    assert_eq!(tries, 2);
    assert_eq!(room.count(), before + 1);
}

#[test]
fn an_idea_moved_to_the_diary_with_the_documents_taken_arrives_once_and_leaves_once() {
    let room = seated();
    let who = shower();
    let sheet = room.jot(&who, "Ideas", "Second idea").unwrap();
    let sheet = room.doc_of(&sheet.said["id"]);
    let heading = tisty_core::api::links::brainstorm::ideas_on(&room.body(&sheet))[0]
        .heading
        .clone();
    let args = json!({
        "doc": sheet.file,
        "heading": heading,
        "print": tisty_core::docs::print_of_text(&room.body(&sheet)),
        "kind": "diary",
    });

    let (said, tries) = room.waiting(room.docs_taken(), Method::DocsMoveEntry, &args);

    let said = said.unwrap();
    assert_eq!(tries, 2);
    assert_eq!(said["removed"], true);
    assert_eq!(times(&room.text_of(&said), "Second idea"), 1);
    assert_eq!(times(&room.body(&sheet), "Second idea"), 0);
}

#[test]
fn a_task_that_finds_the_store_taken_is_told_busy_and_makes_nothing() {
    let room = seated();
    let agents = room.paths().store().join("dev_agent").join(".lock");
    let adds = |room: &Room| {
        crate::plugin_tasks::call(
            &room.session,
            &shower(),
            Method::TasksCreate,
            &json!({"title": "Buy paint"}),
            &|| false,
        )
        .map_err(|fault| fault.why)
    };

    let taken = lock_of(agents);
    assert_eq!(adds(&room).err(), Some(Refused::Busy));
    drop(taken);
    assert!(adds(&room).is_ok());

    let tasks = &crate::held(&room.session).state.tasks;
    assert_eq!(tasks.len(), 1);
}

// What an entry answers when its look back fails is the print of the sheet as it was before it.
#[test]
fn a_rewrite_over_the_print_from_before_an_entry_is_told_changed_and_writes_over_nothing() {
    let room = seated();
    let who = shower();
    let sheet = room.jot(&who, "Ideas", "First idea").unwrap();
    let sheet = room.doc_of(&sheet.said["id"]);
    let before = room.body(&sheet);
    room.jot(&who, "Ideas", "Second idea").unwrap();
    let after = room.body(&sheet);

    let args = json!({
        "id": sheet.file,
        "print": tisty_core::docs::print_of_text(&before),
        "text": before,
    });
    let said = room.run(&who, Method::DocsUpdate, args);

    assert_eq!(said.err(), Some(Refused::Changed));
    assert_eq!(room.body(&sheet), after);
}

#[cfg(windows)]
mod held_by_another_program {
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;

    // Read by all and replaced by none, and then not even read: a copy to the cloud and a scan hold them so.
    const SHARED: [u32; 2] = [1, 0];

    fn file_of(room: &Room, doc: &Doc) -> PathBuf {
        room.paths().docs().join(format!("{}.md", doc.file))
    }

    fn kept_open(at: PathBuf, share: u32) -> File {
        File::options()
            .read(true)
            .share_mode(share)
            .open(at)
            .unwrap()
    }

    #[test]
    fn every_write_on_its_document_waits_and_lands_once() {
        for share in SHARED {
            let room = seated();
            let doc = room.doc(OLD);
            let at = file_of(&room, &doc);
            let print = tisty_core::docs::print_of_text(OLD);

            let held = kept_open(at.clone(), share);
            let args = json!({"id": doc.file, "text": "Added."});
            let (said, tries) = room.waiting(held, Method::DocsAppend, &args);
            assert!(said.is_ok(), "{share}: {said:?}");
            assert_eq!(
                (tries, times(&room.body(&doc), "Added.")),
                (2, 1),
                "{share}"
            );

            room.person_writes(&doc, OLD);
            let held = kept_open(at, share);
            let args = json!({"id": doc.file, "print": print, "text": "# Whole\n"});
            let (said, tries) = room.waiting(held, Method::DocsUpdate, &args);
            assert!(said.is_ok(), "{share}: {said:?}");
            assert_eq!(
                (tries, room.body(&doc).as_str()),
                (2, "# Whole\n"),
                "{share}"
            );
        }
    }

    #[test]
    fn the_first_entry_of_a_month_is_named_in_its_book_though_the_book_was_held() {
        for share in SHARED {
            let room = seated();
            let today = crate::today();
            let before = today - jiff::Span::new().days(i64::from(today.day()));
            let year = {
                let mut now = crate::held(&room.session);
                let root = now.paths.docs();
                let day = match before.year() == today.year() {
                    true => before,
                    false => today + jiff::Span::new().months(1),
                };
                crate::answers::diary::opening(&mut now, &root, day)
                    .ok()
                    .unwrap()
                    .book
            };
            let book = room.doc_of(&json!(year));

            let held = kept_open(file_of(&room, &book), share);
            let (said, tries) = room.waiting(held, Method::DocsAddEntry, &entry("Rained."));

            let page = room.doc_of(&said.unwrap()["id"]);
            assert_eq!(tries, 2, "{share}");
            assert_eq!(times(&room.body(&book), &page.file), 1, "{share}");
            assert_eq!(times(&room.body(&page), "Rained."), 1, "{share}");
        }
    }

    #[test]
    fn an_idea_waits_for_its_sheet_and_makes_no_second_one() {
        for share in SHARED {
            let room = seated();
            let sheet = room.jot(&shower(), "Ideas", "First idea").unwrap();
            let sheet = room.doc_of(&sheet.said["id"]);
            let before = room.count();

            let held = kept_open(file_of(&room, &sheet), share);
            let args = json!({"kind": "ideas", "title": "Ideas", "text": "Second idea"});
            let (said, tries) = room.waiting(held, Method::DocsAddEntry, &args);

            assert_eq!(said.unwrap()["id"], json!(sheet.file), "{share}");
            assert_eq!((tries, room.count()), (2, before), "{share}");
            assert_eq!(times(&room.body(&sheet), "Second idea"), 1, "{share}");
        }
    }

    #[test]
    fn an_entry_waits_for_the_page_of_its_month_and_lands_once_in_its_order() {
        for share in SHARED {
            let room = seated();
            let who = shower();
            let page = room.diary(&who, "First.").unwrap();
            let page = room.doc_of(&page.said["id"]);

            let held = kept_open(file_of(&room, &page), share);
            let (said, tries) = room.waiting(held, Method::DocsAddEntry, &entry("Second."));
            assert!(said.is_ok(), "{share}: {said:?}");
            assert_eq!(tries, 2, "{share}");
            room.diary(&who, "Third.").unwrap();

            let body = room.body(&page);
            let at = |said: &str| body.find(said).unwrap();
            assert!(at("First.") < at("Second.") && at("Second.") < at("Third."));
            assert_eq!(times(&body, "Second."), 1);
        }
    }
}
