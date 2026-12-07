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
