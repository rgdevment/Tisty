use super::*;
use crate::event::{DeviceId, Event, TaskAdd};
use crate::{Op, Store};
use std::io::Read;
use ulid::Ulid;

fn add(title: &str) -> Op {
    Op::TaskAdd {
        id: Ulid::generate(),
        d: TaskAdd::new(title, "a0"),
    }
}

fn at(version: u32, title: &str, who: &str) -> Event {
    let mut event = Event::new(DeviceId(who.into()), jiff::Timestamp::now(), add(title));
    event.version = version;
    event
}

fn layered(title: &str, who: &str) -> Event {
    at(LAYERED_FROM, title, who)
}

fn older(title: &str, who: &str) -> Event {
    at(LAYERED_FROM - 1, title, who)
}

fn opened(data: &Path, who: &str) -> Store {
    Store::open(data.join(STORE), DeviceId(who.into())).unwrap()
}

fn seated(data: &Path, who: &str) -> Store {
    let mut store = opened(data, who);
    store.append_event(&older("before", who)).unwrap();
    store
}

fn zips(data: &Path) -> Vec<PathBuf> {
    copies_in(&data.join(KEPT_IN))
}

fn active(data: &Path, who: &str) -> PathBuf {
    data.join(STORE).join(who).join("active.tisty")
}

fn inside(zip: &Path, ending: &str) -> String {
    let mut archive = zip::ZipArchive::new(std::fs::File::open(zip).unwrap()).unwrap();
    let name = archive
        .file_names()
        .filter_map(|name| name.ok().map(|name| name.to_string()))
        .find(|name| name.ends_with(ending))
        .unwrap_or_else(|| panic!("no {ending} in the copy"));
    let mut body = String::new();
    archive
        .by_name(&name)
        .unwrap()
        .read_to_string(&mut body)
        .unwrap();
    body
}

fn tmp() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    (dir, data)
}

#[test]
fn the_first_write_in_the_new_schema_keeps_the_store_as_it_was() {
    let (_dir, data) = tmp();
    let mut store = seated(&data, "dev_a");
    let before = std::fs::read_to_string(active(&data, "dev_a")).unwrap();

    store.append_event(&layered("after", "dev_a")).unwrap();

    let kept = zips(&data);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(inside(&kept[0], "active.tisty"), before);
    let now = std::fs::read_to_string(active(&data, "dev_a")).unwrap();
    assert!(now.starts_with(&before) && now.len() > before.len());
}

#[test]
fn the_copy_is_made_once_whichever_device_writes_next() {
    let (_dir, data) = tmp();
    let mut first = seated(&data, "dev_a");
    let mut other = opened(&data, "dev_b");
    first.append_event(&layered("one", "dev_a")).unwrap();
    let made = kept(&data).unwrap();

    first.append_event(&layered("two", "dev_a")).unwrap();
    other.append_event(&layered("four", "dev_b")).unwrap();

    assert_eq!(zips(&data), vec![made.clone()]);
    assert_eq!(kept(&data), Some(made));
}

#[test]
fn an_empty_zip_in_the_kept_folder_is_no_copy_and_a_new_one_is_made() {
    let (_dir, data) = tmp();
    let mut store = seated(&data, "dev_a");
    let before = std::fs::read_to_string(active(&data, "dev_a")).unwrap();
    std::fs::create_dir_all(data.join(KEPT_IN)).unwrap();
    let empty = data.join(KEPT_IN).join("0000-empty.zip");
    std::fs::write(&empty, b"").unwrap();
    assert_eq!(kept(&data), None);

    store.append_event(&layered("after", "dev_a")).unwrap();

    let made = kept(&data).unwrap();
    assert_ne!(made, empty);
    assert_eq!(inside(&made, "active.tisty"), before);
}

#[test]
fn a_store_with_no_events_needs_no_copy() {
    let (_dir, data) = tmp();
    let mut store = opened(&data, "dev_a");

    store.append_event(&layered("first", "dev_a")).unwrap();

    assert!(zips(&data).is_empty());
    assert_eq!(kept(&data), None);
}

#[test]
fn a_store_where_another_device_already_wrote_the_new_schema_needs_no_copy() {
    let (_dir, data) = tmp();
    opened(&data, "dev_b")
        .append_event(&layered("theirs", "dev_b"))
        .unwrap();
    let mut ours = seated(&data, "dev_a");

    ours.append_event(&layered("ours", "dev_a")).unwrap();

    assert!(zips(&data).is_empty());
}

#[test]
fn a_copy_that_cannot_be_made_writes_nothing_and_a_later_write_goes_through() {
    let (_dir, data) = tmp();
    let mut store = seated(&data, "dev_a");
    let before = std::fs::read(active(&data, "dev_a")).unwrap();
    std::fs::write(data.join(KEPT_IN), b"in the way").unwrap();

    let refused = store.append_event(&layered("after", "dev_a"));

    assert!(
        matches!(refused, Err(Error::NotKeptBefore { .. })),
        "{refused:?}"
    );
    assert_eq!(std::fs::read(active(&data, "dev_a")).unwrap(), before);

    std::fs::remove_file(data.join(KEPT_IN)).unwrap();
    store.append_event(&layered("after", "dev_a")).unwrap();
    assert_eq!(zips(&data).len(), 1);
}

#[test]
fn a_store_outside_a_data_folder_refuses_the_new_schema_unless_it_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let mut empty = Store::open(dir.path(), DeviceId("dev_a".into())).unwrap();
    empty.append_event(&layered("fine", "dev_a")).unwrap();

    let other = tempfile::tempdir().unwrap();
    let mut held = Store::open(other.path(), DeviceId("dev_a".into())).unwrap();
    held.append_event(&older("before", "dev_a")).unwrap();
    let refused = held.append_event(&layered("after", "dev_a"));

    assert!(
        matches!(refused, Err(Error::NotKeptBefore { .. })),
        "{refused:?}"
    );
}

#[test]
fn two_devices_crossing_at_once_leave_one_copy() {
    let (_dir, data) = tmp();
    seated(&data, "dev_a");
    seated(&data, "dev_b");
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));

    let threads: Vec<_> = ["dev_a", "dev_b"]
        .into_iter()
        .map(|who| {
            let data = data.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let mut store = opened(&data, who);
                barrier.wait();
                store.append_event(&layered("x", who)).unwrap();
            })
        })
        .collect();
    for one in threads {
        one.join().unwrap();
    }

    assert_eq!(zips(&data).len(), 1);
}

#[test]
fn writes_before_the_new_schema_never_make_a_copy() {
    let (_dir, data) = tmp();
    let mut store = seated(&data, "dev_a");
    store.append_event(&older("more", "dev_a")).unwrap();
    opened(&data, "dev_b")
        .append_event(&older("theirs", "dev_b"))
        .unwrap();

    assert!(!data.join(KEPT_IN).exists());
}

#[test]
fn a_newer_machine_stops_every_write_and_leaves_reading_alone() {
    let (_dir, data) = tmp();
    let mut store = seated(&data, "dev_a");
    let before = std::fs::read(active(&data, "dev_a")).unwrap();

    saw_newer(&data, SCHEMA_VERSION + 1, "dev_b");
    let refused = store.append(add("blocked"));

    assert!(
        matches!(
            refused,
            Err(Error::BehindAPeer { ref device, version })
                if device == "dev_b" && version == SCHEMA_VERSION + 1
        ),
        "{refused:?}"
    );
    assert_eq!(std::fs::read(active(&data, "dev_a")).unwrap(), before);
    assert_eq!(store::read_all(data.join(STORE)).unwrap().len(), 1);

    none_newer(&data);
    store.append(add("lifted")).unwrap();
    assert_eq!(store::read_all(data.join(STORE)).unwrap().len(), 2);
}

#[test]
fn a_schema_no_newer_than_ours_or_a_move_fence_is_not_noted() {
    let (_dir, data) = tmp();

    saw_newer(&data, SCHEMA_VERSION, "dev_b");
    saw_newer(&data, 1, "dev_b");
    saw_newer(&data, crate::moving::FENCE_VERSION, "dev_b");

    assert!(!data.join(NEWER).exists());
}

#[test]
fn a_note_naming_our_own_schema_or_garbage_lets_writes_through_and_goes() {
    for body in [
        format!("{{\"v\":{SCHEMA_VERSION},\"by\":\"dev_b\"}}"),
        "not json at all".to_string(),
    ] {
        let (_dir, data) = tmp();
        let mut store = seated(&data, "dev_a");
        std::fs::write(data.join(NEWER), body).unwrap();

        store.append(add("fine")).unwrap();

        assert!(!data.join(NEWER).exists());
    }
}

#[test]
fn what_arrives_in_the_new_schema_makes_the_local_copy_first() {
    let (_dir, data) = tmp();
    seated(&data, "dev_a");

    before_arriving(&data.join(STORE)).unwrap();
    before_arriving(&data.join(STORE)).unwrap();

    assert_eq!(zips(&data).len(), 1);
}

#[test]
fn only_the_new_schema_counts_as_crossed_and_never_the_fence_of_a_move() {
    assert!(crossed_at(crate::event::LAYERED_FROM));
    assert!(crossed_at(crate::event::LAYERED_FROM + 1));
    assert!(!crossed_at(crate::event::LAYERED_FROM - 1));
    assert!(!crossed_at(crate::moving::FENCE_VERSION));
}

#[test]
fn a_copy_held_by_another_process_longer_than_the_wait_refuses_and_writes_nothing() {
    let (_dir, data) = tmp();
    let mut store = seated(&data, "dev_a");
    let before = std::fs::read_to_string(active(&data, "dev_a")).unwrap();
    let held_dir = data.join(KEPT_IN);
    std::fs::create_dir_all(&held_dir).unwrap();
    let holder = std::fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(held_dir.join(LOCK))
        .unwrap();
    holder.lock().unwrap();

    let refused = store.append_event(&layered("after", "dev_a"));

    assert!(matches!(refused, Err(Error::AlreadyRunning)), "{refused:?}");
    assert_eq!(
        std::fs::read_to_string(active(&data, "dev_a")).unwrap(),
        before
    );
    assert!(zips(&data).is_empty());

    drop(holder);
    store.append_event(&layered("after", "dev_a")).unwrap();
    assert_eq!(zips(&data).len(), 1);
}

#[test]
fn a_fresh_store_of_the_same_device_after_the_crossing_makes_no_second_copy() {
    let (_dir, data) = tmp();
    let mut store = seated(&data, "dev_a");
    store.append(add("crossing")).unwrap();
    let made = zips(&data);
    assert_eq!(made.len(), 1, "{made:?}");

    let mut again = opened(&data, "dev_a");
    again.append(add("after a restart")).unwrap();
    opened(&data, "dev_a").append(add("and again")).unwrap();

    assert_eq!(zips(&data), made);
}

#[test]
fn a_new_empty_segment_after_the_crossing_makes_no_second_copy() {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::Paths::new(dir.path().join("data"), dir.path().join("config"));
    let data = paths.data().to_path_buf();
    let who = DeviceId("dev_a".into());
    let key = crate::signing::mine(&paths, &who).expect("a key");
    seated(&data, "dev_a");
    let mut store = Store::open(paths.store(), who)
        .unwrap()
        .signing_with(Some(key));
    store.append(add("crossing")).unwrap();
    assert_eq!(zips(&data).len(), 1);

    assert!(store.rotate().unwrap());
    assert!(!active(&data, "dev_a").exists());

    let mut fresh = opened(&data, "dev_a");
    fresh.append(add("into the new segment")).unwrap();

    assert_eq!(zips(&data).len(), 1);
}

#[test]
fn the_kept_copy_restores_the_old_events_and_none_in_the_new_schema() {
    let (_dir, data) = tmp();
    let mut store = opened(&data, "dev_a");
    store.append_event(&older("alpha", "dev_a")).unwrap();
    store.append_event(&older("beta", "dev_a")).unwrap();
    store.append(add("crossing")).unwrap();
    let kept = zips(&data);
    assert_eq!(kept.len(), 1, "{kept:?}");

    let fresh = tempfile::tempdir().unwrap();
    let paths = crate::Paths::new(fresh.path().join("data"), fresh.path().join("config"));
    crate::backup::read(&paths, &kept[0]).unwrap();

    let restored = store::read_all(paths.store()).unwrap();
    let has = |title: &str| {
        restored
            .iter()
            .any(|one| serde_json::to_string(one).unwrap().contains(title))
    };
    assert!(has("alpha") && has("beta"));
    assert!(!has("crossing"));
    assert!(restored.iter().all(|one| one.version < LAYERED_FROM));
}

#[test]
fn a_store_ending_at_the_old_schema_in_one_folder_and_the_new_in_another_needs_no_copy() {
    for (old, new) in [("dev_a", "dev_b"), ("dev_b", "dev_a")] {
        let (_dir, data) = tmp();
        opened(&data, new)
            .append_event(&layered("theirs", new))
            .unwrap();
        seated(&data, old);
        let mut ours = seated(&data, "dev_c");

        ours.append(add("ours")).unwrap();

        assert!(zips(&data).is_empty(), "{old} old, {new} new");
    }
}

const BOOK: &str = "# Book\n\nThe first words.\n";

fn on_disk(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut found = std::collections::BTreeMap::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for one in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let at = one.path();
            let leaf = one.file_name().to_string_lossy().into_owned();
            if at.is_dir() {
                found.insert(at.clone(), Vec::new());
                folders.push(at);
            } else if leaf != NEWER && !crate::docs::a_lock(&leaf) {
                found.insert(at.clone(), std::fs::read(&at).unwrap());
            }
        }
    }
    found
}

// The same call has to go through once the note is gone, or its refusal proves nothing.
fn held_until_updated<T>(data: &Path, mut call: impl FnMut() -> Result<T>) -> T {
    let before = on_disk(data);
    saw_newer(data, SCHEMA_VERSION + 1, "dev_b");

    let refused = call().map(|_| ());

    assert!(
        matches!(
            refused,
            Err(Error::BehindAPeer { ref device, .. }) if device == "dev_b"
        ),
        "{refused:?}"
    );
    assert_eq!(on_disk(data), before, "a refused write changed the disk");
    assert!(data.join(NEWER).exists());

    none_newer(data);
    let made = call().unwrap();
    assert_ne!(on_disk(data), before, "the write does nothing even unheld");
    made
}

struct Shelf {
    _dir: tempfile::TempDir,
    data: PathBuf,
    root: PathBuf,
    id: String,
}

impl Shelf {
    fn new() -> Self {
        let (dir, data) = tmp();
        let root = data.join(DOCS);
        let by = crate::history::Writer::now(&data, None);
        let id = crate::docs::create_by(&root, &by, &DeviceId("dev_a".into()), BOOK)
            .unwrap()
            .id;
        Self {
            _dir: dir,
            data,
            root,
            id,
        }
    }

    fn by(&self) -> crate::history::Writer<'_> {
        crate::history::Writer::now(&self.data, None)
    }

    fn body(&self) -> String {
        crate::docs::read(&self.root, &self.id).unwrap()
    }

    fn print(&self) -> String {
        crate::docs::print_of_text(&self.body())
    }
}

#[test]
fn a_newer_machine_stops_a_document_from_being_created() {
    let on = Shelf::new();
    let who = DeviceId("dev_a".into());

    held_until_updated(&on.data, || {
        crate::docs::create(&on.root, &who, "# Another\n")
    });
}

#[test]
fn a_newer_machine_stops_a_document_somebody_begins() {
    let on = Shelf::new();
    let who = DeviceId("dev_a".into());

    held_until_updated(&on.data, || {
        crate::docs::create_by(&on.root, &on.by(), &who, "# Another\n")
    });
}

#[test]
fn a_newer_machine_stops_a_document_created_under_a_given_name() {
    let on = Shelf::new();

    let made = held_until_updated(&on.data, || {
        crate::docs::create_named(&on.root, "named-0001", "# Named\n")
    });
    assert!(made);
    let made = held_until_updated(&on.data, || {
        crate::docs::create_named_by(&on.root, &on.by(), "named-0002", "# Named\n")
    });
    assert!(made);
}

#[test]
fn a_newer_machine_stops_a_plain_write_of_a_body() {
    let on = Shelf::new();

    held_until_updated(&on.data, || {
        crate::docs::write(&on.root, &on.id, "# Book\n\nOther words.\n")
    });
}

#[test]
fn a_newer_machine_stops_a_signed_write_and_keeps_no_history_of_it() {
    let on = Shelf::new();
    let before = crate::history::versions(&on.data, &on.id).len();
    saw_newer(&on.data, SCHEMA_VERSION + 1, "dev_b");

    let refused = crate::docs::write_by(&on.root, &on.by(), &on.id, "# Book\n\nOther words.\n");

    assert!(
        matches!(refused, Err(Error::BehindAPeer { .. })),
        "{refused:?}"
    );
    assert_eq!(crate::history::versions(&on.data, &on.id).len(), before);
    none_newer(&on.data);
    held_until_updated(&on.data, || {
        crate::docs::write_by(&on.root, &on.by(), &on.id, "# Book\n\nOther words.\n")
    });
}

#[test]
fn a_newer_machine_stops_the_write_over_the_words_that_were_read() {
    let on = Shelf::new();
    let print = on.print();

    let landed = held_until_updated(&on.data, || {
        crate::docs::write_over(
            &on.root,
            &on.by(),
            &on.id,
            "# Book\n\nOther words.\n",
            &print,
        )
    });

    assert!(landed);
}

#[test]
fn a_newer_machine_stops_an_append() {
    let on = Shelf::new();

    held_until_updated(&on.data, || {
        crate::docs::append(&on.root, &on.by(), &on.id, "A last line.\n")
    });
}

#[test]
fn a_newer_machine_stops_a_rewrite_and_a_rewrite_for_good() {
    let on = Shelf::new();
    let print = on.print();
    let made = held_until_updated(&on.data, || {
        crate::docs::rewrite(&on.root, &on.by(), &on.id, "# Book\n\nAnew.\n", &print)
    });
    assert!(
        matches!(made, crate::docs::Rewrite::Made { .. }),
        "{made:?}"
    );

    let print = on.print();
    let made = held_until_updated(&on.data, || {
        crate::docs::rewrite_for_good(&on.root, &on.by(), &on.id, "# Book\n\nFor good.\n", &print)
    });
    assert!(
        matches!(made, crate::docs::Rewrite::Made { .. }),
        "{made:?}"
    );
}

#[test]
fn a_newer_machine_stops_the_edit_of_a_passage() {
    let on = Shelf::new();

    let made = held_until_updated(&on.data, || {
        crate::docs::edit(&on.root, &on.by(), &on.id, "first words", "second words")
    });

    assert!(matches!(made, crate::docs::Change::Made { .. }), "{made:?}");
}

#[test]
fn a_newer_machine_stops_an_amendment_whether_or_not_a_step_back_is_kept() {
    let on = Shelf::new();

    let made = held_until_updated(&on.data, || {
        crate::docs::amend(&on.root, &on.by(), &on.id, |was| {
            Some(format!("{was}One.\n"))
        })
    });
    assert!(made.is_some());
    let made = held_until_updated(&on.data, || {
        crate::docs::amend_unkept(&on.root, &on.by(), &on.id, |was| {
            Some(format!("{was}Two.\n"))
        })
    });
    assert!(made.is_some());
}

#[test]
fn a_newer_machine_stops_a_rewrite_that_waits_for_the_same_words() {
    let on = Shelf::new();
    let was = on.body();

    let made = held_until_updated(&on.data, || {
        crate::docs::rewrite_if(&on.root, &on.by(), &on.id, &was, "# Book\n\nAnew.\n")
    });

    assert!(made.is_some());
}

#[test]
fn a_newer_machine_stops_a_book_from_naming_and_relabelling_its_pages() {
    let on = Shelf::new();
    let page = crate::docs::create(&on.root, &DeviceId("dev_a".into()), "# Page\n")
        .unwrap()
        .id;

    let named = held_until_updated(&on.data, || {
        crate::docs::name_at_end(&on.root, &on.by(), &on.id, &[&page])
    });
    assert!(
        matches!(named, crate::docs::Naming::Wrote { .. }),
        "{named:?}"
    );
    let relabelled = held_until_updated(&on.data, || {
        crate::docs::relabel_page(&on.root, &on.by(), &on.id, &page, "Another name")
    });
    assert!(relabelled.is_some());
}

#[test]
fn a_newer_machine_stops_a_document_from_being_removed() {
    let on = Shelf::new();

    held_until_updated(&on.data, || crate::docs::remove(&on.root, &on.id));
}

#[test]
fn a_newer_machine_leaves_reading_a_document_alone() {
    let on = Shelf::new();
    saw_newer(&on.data, SCHEMA_VERSION + 1, "dev_b");

    assert_eq!(on.body(), BOOK);
    assert!(on.data.join(NEWER).exists());
}

#[test]
fn a_folder_of_documents_that_is_not_the_data_folders_own_is_not_held() {
    let (_dir, data) = tmp();
    saw_newer(&data, SCHEMA_VERSION + 1, "dev_b");
    let who = DeviceId("dev_a".into());

    for root in [data.join("pages"), data.join(".landing-1").join(DOCS)] {
        crate::docs::create(&root, &who, "# Free\n").unwrap();
    }
}

#[test]
fn a_newer_machine_stops_a_file_from_being_kept_or_set_aside() {
    let (dir, data) = tmp();
    let source = dir.path().join("notes.txt");
    std::fs::write(&source, "words").unwrap();

    let kept = held_until_updated(&data, || crate::attach::keep(&source, &data, 1_000_000));
    held_until_updated(&data, || crate::attach::set_aside(&data, &kept.at, 1));
}

#[test]
fn a_newer_machine_stops_a_parcel_from_landing() {
    let dir = tempfile::tempdir().unwrap();
    let paths = |name: &str| {
        crate::Paths::new(
            dir.path().join(name),
            dir.path().join(format!("{name}-config")),
        )
    };
    let theirs = paths("theirs");
    let who = DeviceId("dev_b".into());
    let made = crate::docs::create(&theirs.data().join(DOCS), &who, BOOK).unwrap();
    let mut state = crate::State::default();
    state.apply(&Event::new(
        who.clone(),
        jiff::Timestamp::now(),
        Op::DocAdd {
            id: Ulid::generate(),
            d: crate::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: made.id,
                order: "a0".into(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        },
    ));
    let boxed = dir.path().join("sent.tistyx");
    let along = crate::parcel::Along::default();
    crate::parcel::write(&theirs, &state, &[], &boxed, &along).unwrap();
    let ours = paths("ours");
    std::fs::create_dir_all(ours.data().join(DOCS)).unwrap();

    let (landed, _) = held_until_updated(ours.data(), || {
        crate::parcel::taken(
            &ours,
            &crate::State::default(),
            &DeviceId("dev_a".into()),
            &boxed,
            &along,
            None,
        )
    });

    assert_eq!(landed.docs, 1);
}

#[test]
fn a_newer_machine_stops_a_backup_from_being_restored() {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::Paths::new(dir.path().join("data"), dir.path().join("config"));
    let data = paths.data().to_path_buf();
    let root = data.join(DOCS);
    seated(&data, "dev_a");
    let id = crate::docs::create(&root, &DeviceId("dev_a".into()), BOOK)
        .unwrap()
        .id;
    let zip = dir.path().join("copy.zip");
    crate::backup::write(&data, &zip, dir.path(), None).unwrap();
    crate::docs::write(&root, &id, "# Book\n\nWritten after the copy.\n").unwrap();

    held_until_updated(&data, || crate::backup::read(&paths, &zip));

    assert_eq!(crate::docs::read(&root, &id).unwrap(), BOOK);
}
